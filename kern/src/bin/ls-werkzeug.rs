//! Werkzeug für Redaktion und Entwicklung: Schlüssel erzeugen, Pakete bauen und prüfen, Texte gegen die Regeln prüfen, Modelle testen.
use anyhow::{anyhow, bail, Context, Result};
use kern::{ablauf, inhalt, lizenz, modell, paket, redaktion, regeln};
use std::path::{Path, PathBuf};

const HILFE: &str = "ls-werkzeug – Werkzeug für Pakete und Texte

  schluessel <privat-datei> <oeffentlich-datei>
      Erzeugt ein neues Schlüsselpaar. Die private Datei NIE weitergeben und NIE ins Repository legen.
  paket-bauen <ordner> <ziel.lspaket> --typ inhalt|modell --name N --version X.Y.Z --schluessel <privat-datei>
              [--mindest-app X.Y.Z] [--beschreibung TEXT] [--datum JJJJ-MM-TT]
      Prüft den Inhalt, baut das ZIP-Paket und signiert es.
  paket-pruefen <datei.lspaket> [--schluessel-liste vertraut.json]
      Prüft Signatur und Prüfsummen. Ohne Liste gelten die Schlüssel, die in der App eingebaut sind.
  inhalt-schluessel <datei>
      Erzeugt einen neuen Inhalts-Schlüssel für Bezahl-Pakete. Die Datei NIE weitergeben und NIE ins Repository legen.
  paket-verschluesseln <paket.lspaket> <ziel.lspaket> --inhalt <inhalt-schluessel-datei>
      Verschlüsselt ein fertiges, signiertes Paket. Die App öffnet es nur mit einem gültigen Lizenz-Schlüssel.
  lizenzen --schluessel <lizenz-privat-datei> --inhalt <inhalt-schluessel-datei> --von N --bis M
      Erzeugt Lizenz-Schlüssel mit den Nummern N bis M, einen pro Zeile. Diese Liste bekommt der Shop.
  inhalt-pruefen <ordner>
      Prüft einen Inhalts-Ordner: Aufbau, Quelle, Lizenz, Status. Baut dazu probeweise die Datenbank.
  regeln <ordner-oder-datei> [--alle]
      Prüft Übertragungen (leicht.md) gegen die Regeln für Leichte Sprache. --alle zeigt auch Hinweise.
  bibliothek-pruefen <inhalt-ordner> [--akten <ordner>] [--werk <id>] [--paket <datei.lspaket>] [--streng] [--alle] [--json]
      Prüft die fertigen Übertragungen vor der Auslieferung: Aufbau, Regeln (auch Wörterliste), Inhalt gegen das Original,
      alte Wörter mit neuer Bedeutung, Wörterliste und die Prüfakte (Fallen, Pflicht-Stellen, Stand der letzten Gegenprobe).
      Prüfakten: Standard ist inhalte/pruefakten/<name vom inhalt-ordner>/<werk-id>.json.
      --paket vergleicht ein gebautes Paket mit den Quellen. Fehler beenden mit Code 1, mit --streng auch neue Hinweise.
  gegenprobe-eintragen <inhalt-ordner> <werk-id> --wer NAME [--umfang TEXT] [--datum JJJJ-MM-TT] [--akten <ordner>]
      Trägt eine Gegenprobe (Satz für Satz mit dem Original verglichen) mit dem jetzigen Stand der Texte in die Prüfakte ein.
  uebersetzen --modell-ordner <ordner> --modell <id> --gguf <datei.gguf> --server <llama-server> --art prosa|alltag|geschichte|gedicht <text-datei>
      Übersetzt eine Textdatei mit einem lokalen Modell, in 4 Schritten wie die App: vorbereiten, verstehen, übertragen,
      prüfen und nachbessern. Zeigt Ergebnis, Verständnis, Regelprüfung, Inhalts-Hinweise und Zeit als JSON.
";

fn opt(args: &[String], name: &str) -> Option<String> { args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned()) }
fn muss(args: &[String], name: &str) -> Result<String> { opt(args, name).ok_or_else(|| anyhow!("Angabe fehlt: {name}")) }

fn regeln_ordner(pfad: &Path, alle: bool) -> Result<usize> {
    let mut dateien = vec![];
    if pfad.is_file() { dateien.push(pfad.to_path_buf()) } else {
        let mut stapel = vec![pfad.to_path_buf()];
        while let Some(o) = stapel.pop() { for e in std::fs::read_dir(&o)? { let p = e?.path();
            if p.is_dir() { stapel.push(p) } else if p.file_name().map_or(false, |n| n == "leicht.md" || n == "beigaben.md") { dateien.push(p) } } }
    }
    dateien.sort();
    let mut verstoesse = 0;
    for d in dateien {
        let roh = std::fs::read_to_string(&d)?;
        // Marken und Überschriften sind keine Sätze.
        let text: String = roh.lines().map(|z| if z.trim_start().starts_with("<!--") || z.starts_with('#') { "" } else { z }).collect::<Vec<_>>().join("\n");
        let b = regeln::pruefen(&text, &[]);
        verstoesse += b.verstoesse;
        println!("{}: {} Sätze, {} Wörter pro Satz, längster Satz {} Wörter, {} Verstöße, {} Hinweise", d.display(), b.saetze, b.woerter_pro_satz, b.laengster_satz, b.verstoesse, b.hinweise);
        for f in b.befunde.iter().filter(|f| alle || f.stufe == "verstoss") { println!("  Zeile {} [{} | {}] {}: „{}“", f.zeile, f.regel, f.quelle, f.stufe, f.stelle) }
    }
    Ok(verstoesse)
}

/// Ordner mit den Prüfakten: `--akten` oder `inhalte/pruefakten/<name vom inhalt-ordner>` neben dem Inhalts-Ordner.
fn akten_ordner(args: &[String], quelle: &Path) -> PathBuf {
    opt(args, "--akten").map(PathBuf::from).unwrap_or_else(|| {
        let name = quelle.canonicalize().ok().and_then(|p| p.file_name().map(|n| n.to_owned())).unwrap_or_default();
        quelle.join("..").join("pruefakten").join(name)
    })
}

fn bibliothek_zeigen(berichte: &[redaktion::WerkBericht], paket_fehler: &[String], alle: bool) {
    use redaktion::Stufe;
    let wort = |s: Stufe| match s { Stufe::Fehler => "FEHLER ", Stufe::Neu => "NEU    ", Stufe::Bekannt => "bekannt", Stufe::Info => "info   " };
    for b in berichte {
        let gp = match &b.letzte_gegenprobe { Some(g) => format!("letzte Gegenprobe {} ({})", g.datum, g.wer), None => "noch keine Gegenprobe".into() };
        println!("{} – {} · Übertragung Version {} ({}) · Stand {} · {}", b.werk, b.titel, b.version, b.status, b.stand, gp);
        println!("  Funde: {} behoben, {} offen, {} bleiben bewusst so · Meldungen: {} Fehler, {} neu, {} bekannt",
            b.funde_behoben, b.funde_offen, b.funde_bleibt, b.anzahl(Stufe::Fehler), b.anzahl(Stufe::Neu), b.anzahl(Stufe::Bekannt));
        for m in b.meldungen.iter().filter(|m| alle || !matches!(m.stufe, Stufe::Bekannt)) {
            let wo = if m.abschnitt.is_empty() { String::new() } else { format!("{} ", m.abschnitt) };
            println!("  {} {wo}[{}] {}", wort(m.stufe), m.regel, m.text);
        }
    }
    for f in paket_fehler { println!("PAKET   {f}") }
    let summe = |s| berichte.iter().map(|b| b.anzahl(s)).sum::<usize>();
    println!("\nSumme: {} Werke, {} Fehler, {} neue Hinweise, {} bekannte Hinweise{}, {} Funde behoben, {} offen{}",
        berichte.len(), summe(Stufe::Fehler) + paket_fehler.len(), summe(Stufe::Neu), summe(Stufe::Bekannt), if alle { "" } else { " (mit --alle zeigen)" },
        berichte.iter().map(|b| b.funde_behoben).sum::<usize>(), berichte.iter().map(|b| b.funde_offen).sum::<usize>(),
        if paket_fehler.is_empty() { "" } else { ". Das Paket passt nicht zu den Quellen: neu bauen" });
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("schluessel") => {
            let (privat, oeffentlich) = (PathBuf::from(args.get(1).context("privat-datei fehlt")?), PathBuf::from(args.get(2).context("oeffentlich-datei fehlt")?));
            if privat.exists() { bail!("{} gibt es schon. Ein vorhandener Schlüssel wird nicht überschrieben.", privat.display()) }
            let (p, o) = paket::schluessel_erzeugen();
            std::fs::write(&privat, &p)?;
            #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&privat, std::fs::Permissions::from_mode(0o600))?; }
            std::fs::write(&oeffentlich, &o)?;
            println!("Öffentlicher Schlüssel: {o}\nTragen Sie ihn in kern/schluessel/vertraut.json ein.");
        }
        Some("paket-bauen") => {
            let (quelle, ziel) = (PathBuf::from(args.get(1).context("ordner fehlt")?), PathBuf::from(args.get(2).context("ziel fehlt")?));
            let typ = muss(&args, "--typ")?;
            if typ == "inhalt" { let tmp = std::env::temp_dir().join(format!("ls-pruef-{}.db", std::process::id())); let r = inhalt::db_aufbauen(&[quelle.clone()], &tmp); let _ = std::fs::remove_file(&tmp); r.context("Der Inhalt ist fehlerhaft")?; }
            if typ == "modell" { modell::beschreibungen(&quelle)?; modell::vorlagen_laden(&quelle)?; }
            let privat = std::fs::read_to_string(muss(&args, "--schluessel")?).context("Schlüssel-Datei")?;
            let m = paket::bauen(&quelle, &ziel, &typ, &muss(&args, "--name")?, &muss(&args, "--version")?, &opt(&args, "--mindest-app").unwrap_or("0.1.0".into()),
                &opt(&args, "--beschreibung").unwrap_or_default(), &opt(&args, "--datum").unwrap_or_default(), privat.trim())?;
            println!("{} {}: {} Dateien, {}", m.name, m.version, m.dateien.len(), ziel.display());
        }
        Some("inhalt-schluessel") => {
            let ziel = PathBuf::from(args.get(1).context("datei fehlt")?);
            if ziel.exists() { bail!("{} gibt es schon. Ein vorhandener Schlüssel wird nicht überschrieben.", ziel.display()) }
            std::fs::write(&ziel, lizenz::inhalt_schluessel_erzeugen())?;
            #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&ziel, std::fs::Permissions::from_mode(0o600))?; }
            println!("Inhalts-Schlüssel gespeichert: {}", ziel.display());
        }
        Some("paket-verschluesseln") => {
            let (quelle, ziel) = (PathBuf::from(args.get(1).context("paket fehlt")?), PathBuf::from(args.get(2).context("ziel fehlt")?));
            let inhalt = lizenz::inhalt_schluessel_lesen(&std::fs::read_to_string(muss(&args, "--inhalt")?)?)?;
            let daten = std::fs::read(&quelle)?;
            if lizenz::ist_verschluesselt(&daten) { bail!("Das Paket ist schon verschlüsselt.") }
            paket::manifest_lesen(&quelle).context("Das ist kein gültiges Paket")?;
            std::fs::write(&ziel, lizenz::verschluesseln(&daten, &inhalt)?)?;
            println!("Verschlüsselt: {}", ziel.display());
        }
        Some("lizenzen") => {
            let privat = std::fs::read_to_string(muss(&args, "--schluessel")?).context("Lizenz-Schlüssel-Datei")?;
            let inhalt = lizenz::inhalt_schluessel_lesen(&std::fs::read_to_string(muss(&args, "--inhalt")?)?)?;
            let (von, bis): (u32, u32) = (muss(&args, "--von")?.parse()?, muss(&args, "--bis")?.parse()?);
            if von == 0 || bis < von { bail!("--von muss 1 oder mehr sein und --bis mindestens so groß wie --von") }
            for nr in von..=bis { println!("{}", lizenz::erzeugen(&privat, nr, lizenz::TEIL_BIBLIOTHEK, &inhalt)?) }
        }
        Some("paket-pruefen") => {
            let vertraut = match opt(&args, "--schluessel-liste") { Some(p) => serde_json::from_slice(&std::fs::read(p)?)?, None => kern::vertraute_schluessel() };
            let tmp = std::env::temp_dir().join(format!("ls-pruef-{}", std::process::id()));
            let r = paket::pruefen_und_entpacken(Path::new(args.get(1).context("datei fehlt")?), &tmp, &vertraut, kern::speicher::APP_VERSION);
            let _ = std::fs::remove_dir_all(&tmp);
            let (m, s) = r?;
            println!("Gültig. {} {} ({}), {} Dateien, signiert mit Schlüssel „{}“.", m.name, m.version, m.typ, m.dateien.len(), s);
        }
        Some("inhalt-pruefen") => {
            let tmp = std::env::temp_dir().join(format!("ls-pruef-{}.db", std::process::id()));
            let r = inhalt::db_aufbauen(&[PathBuf::from(args.get(1).context("ordner fehlt")?)], &tmp);
            let _ = std::fs::remove_file(&tmp);
            r?; println!("Der Inhalt ist in Ordnung.");
        }
        Some("regeln") => {
            let n = regeln_ordner(Path::new(args.get(1).context("pfad fehlt")?), args.iter().any(|a| a == "--alle"))?;
            if n > 0 { std::process::exit(1) }
        }
        Some("bibliothek-pruefen") => {
            let quelle = PathBuf::from(args.get(1).context("inhalt-ordner fehlt")?);
            let akten = akten_ordner(&args, &quelle);
            let berichte = redaktion::bibliothek_pruefen(&quelle, &akten, opt(&args, "--werk").as_deref())?;
            let paket_fehler = match opt(&args, "--paket") { Some(p) => redaktion::paket_vergleichen(Path::new(&p), &quelle)?, None => vec![] };
            if args.iter().any(|a| a == "--json") {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({"werke": berichte, "paket": paket_fehler}))?);
            } else {
                bibliothek_zeigen(&berichte, &paket_fehler, args.iter().any(|a| a == "--alle"));
            }
            let fehler: usize = berichte.iter().map(|b| b.anzahl(redaktion::Stufe::Fehler)).sum::<usize>() + paket_fehler.len();
            let neu: usize = berichte.iter().map(|b| b.anzahl(redaktion::Stufe::Neu)).sum();
            if fehler > 0 || (neu > 0 && args.iter().any(|a| a == "--streng")) { std::process::exit(1) }
        }
        Some("gegenprobe-eintragen") => {
            let quelle = PathBuf::from(args.get(1).context("inhalt-ordner fehlt")?);
            let id = args.get(2).context("werk-id fehlt")?;
            let ordner = quelle.join("werke").join(id);
            if !ordner.is_dir() { bail!("Das Werk „{id}“ gibt es in {} nicht", quelle.display()) }
            let akte = akten_ordner(&args, &quelle).join(format!("{id}.json"));
            let g = redaktion::gegenprobe_eintragen(&ordner, &akte, &opt(&args, "--datum").unwrap_or_else(redaktion::heute), &muss(&args, "--wer")?, &opt(&args, "--umfang").unwrap_or_default())?;
            println!("Gegenprobe eingetragen: {id}, {} ({}), Stand {} → {}", g.datum, g.wer, g.stand, akte.display());
        }
        Some("uebersetzen") => {
            let ordner = PathBuf::from(muss(&args, "--modell-ordner")?);
            let id = muss(&args, "--modell")?;
            let m = modell::beschreibungen(&ordner)?.into_iter().find(|m| m.id == id).ok_or_else(|| anyhow!("Modell {id} ist nicht beschrieben"))?;
            let v = modell::vorlagen_laden(&ordner)?;
            let text = std::fs::read_to_string(args.last().unwrap())?;
            let faeden = opt(&args, "--faeden").and_then(|f| f.parse().ok()).unwrap_or(4);
            let start = std::time::Instant::now();
            let s = modell::Server::starten(Path::new(&muss(&args, "--server")?), Path::new(&muss(&args, "--gguf")?), &m, faeden)?;
            let ladezeit = start.elapsed().as_secs_f64();
            let a = ablauf::text_uebersetzen(&s, &v, &opt(&args, "--art").unwrap_or("prosa".into()), &text, &[], &Default::default(), |z| eprintln!("{} {}/{}", z.schritt, z.fertig, z.gesamt));
            println!("{}", serde_json::to_string_pretty(&serde_json::json!({"ladezeit": ladezeit, "auftrag": a}))?);
        }
        _ => print!("{HILFE}"),
    }
    Ok(())
}
