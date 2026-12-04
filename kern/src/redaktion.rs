//! Redaktion der Bibliothek: prüft die fertigen Übertragungen eines Inhalts-Ordners, bevor sie an die Nutzer gehen.
//!
//! Die Bibliothekstexte entstehen nicht in der App, sondern in der Redaktion. Der Prüfbericht vom 3.12.2026 fand darin
//! falsche Wörter („warten schön“ → „warten schon“), unerklärte alte Wörter („Strand“), Deutungen ohne Kennzeichnung und
//! Widersprüche zwischen Wörterliste und Beigaben. Die Regelprüfung meldete 0 Verstöße, weil sie nur die Form sieht.
//!
//! Diese Prüfung bündelt für jedes Werk:
//! 1. Aufbau: gleiche Abschnitte und gleich viele Zeilen-Gruppen in Original und Übertragung.
//! 2. Form: Regelprüfung für `leicht.md`, `beigaben.md` und die Erklärungen in `woerter.json`.
//! 3. Inhalt: die Inhalts-Prüfung (`treue`) Abschnitt für Abschnitt gegen das Original.
//! 4. Alte Wörter mit neuer Bedeutung („warten“, „Strand“, „Bande“): Hat die Redaktion sie bemerkt?
//! 5. Wörterliste: Steht jedes Wort im Original? Sonst kann die App es nicht markieren.
//! 6. Prüfakte (`inhalte/pruefakten/<paket>/<werk>.json`): Funde aus Gegenproben mit Fallen und Pflicht-Stellen,
//!    angesehene Hinweise und der Stand der letzten Gegenprobe.
//!
//! Was ein Mensch einmal angesehen und begründet hat, steht in der Prüfakte und gilt als „bekannt“.
//! Neu ist nur, was noch niemand angesehen hat. So bleibt die Liste kurz, und jede Änderung am Text fällt auf.
use crate::{inhalt, paket, regeln, treue};
use anyhow::{bail, Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Wie wichtig eine Meldung ist.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Stufe {
    /// Muss vor der Auslieferung behoben sein: Regelverstoß, Falle, fehlende Pflicht-Stelle, offener kritischer Fund, Aufbau.
    Fehler,
    /// Hat noch niemand angesehen. Bitte prüfen und dann beheben oder in der Prüfakte begründen.
    Neu,
    /// Steht als angesehen in der Prüfakte.
    Bekannt,
    /// Nur zur Information, zum Beispiel ein offener kleiner Fund.
    Info,
}

#[derive(Serialize, Clone, Debug)]
pub struct Meldung { pub stufe: Stufe, pub abschnitt: String, pub regel: String, pub stelle: String, pub text: String }

/// Ergebnis für ein Werk.
#[derive(Serialize, Clone, Debug, Default)]
pub struct WerkBericht {
    pub werk: String,
    pub titel: String,
    pub version: i64,
    pub status: String,
    /// Prüfsumme über `leicht.md`, `beigaben.md` und `woerter.json` (12 Zeichen).
    pub stand: String,
    pub letzte_gegenprobe: Option<Gegenprobe>,
    pub funde_behoben: usize,
    pub funde_offen: usize,
    pub funde_bleibt: usize,
    pub meldungen: Vec<Meldung>,
}
impl WerkBericht {
    pub fn anzahl(&self, s: Stufe) -> usize { self.meldungen.iter().filter(|m| m.stufe == s).count() }
}

/// Die Prüfakte eines Werks. Sie liegt außerhalb vom Paket-Ordner und wird nicht ausgeliefert.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Akte {
    pub werk: String,
    #[serde(default)] pub gegenproben: Vec<Gegenprobe>,
    #[serde(default)] pub funde: Vec<Fund>,
    #[serde(default)] pub angesehen: Vec<Angesehen>,
}

/// Eine Gegenprobe: Jemand hat die Übertragung Satz für Satz mit dem Original verglichen.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Gegenprobe {
    pub datum: String,
    pub wer: String,
    #[serde(default)] pub umfang: String,
    /// Stand der Texte bei dieser Gegenprobe (siehe `stand`). Ändert sich der Text danach, braucht es eine neue Gegenprobe.
    #[serde(default)] pub stand: String,
}

/// Ein Fund aus einer Gegenprobe oder aus einem Prüfbericht.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Fund {
    pub id: String,
    #[serde(default)] pub abschnitt: String,
    #[serde(default)] pub stelle: String,
    pub problem: String,
    /// "kritisch" (falscher oder erfundener Inhalt), "wichtig" (Regel, Verständnis), "gering" (Stil).
    pub schwere: String,
    /// "offen", "behoben" oder "bleibt" (bewusst so, mit Begründung in `loesung`).
    pub status: String,
    #[serde(default)] pub loesung: String,
    /// Diese Wörter dürfen nicht mehr im Text stehen. Sie sichern die Verbesserung gegen Rückfälle.
    #[serde(default)] pub falle: Vec<String>,
    /// Diese Wörter müssen im Text stehen.
    #[serde(default)] pub pflicht: Vec<String>,
    /// In welcher Datei Falle und Pflicht gelten. Standard: leicht.md. Auch: beigaben.md, woerter.json.
    #[serde(default = "leicht_md")] pub datei: String,
}
fn leicht_md() -> String { "leicht.md".into() }

/// Ein automatischer Hinweis, den ein Mensch angesehen hat und der so bleiben darf.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Angesehen {
    pub regel: String,
    #[serde(default)] pub abschnitt: String,
    /// Ein Teil der Stelle. Leer: gilt für alle Hinweise dieser Regel im Abschnitt.
    #[serde(default)] pub stelle: String,
    pub grund: String,
}

/// Alte Wörter, die heute etwas anderes bedeuten. Sie stehen im Original richtig, werden aber leicht falsch übertragen.
/// Gesucht wird das ganze Wort, klein geschrieben. Quelle der Liste: Prüfbericht (warten, Strand) und Funde der Redaktion.
pub const FALSCHE_FREUNDE: &[(&[&str], &str)] = &[
    (&["warten"], "„warten“ heißt in alten Texten oft: pflegen, sich kümmern"),
    (&["strand"], "„Strand“ heißt in alten Texten oft: Ufer von einem Fluss oder See"),
    (&["bande", "banden"], "„Bande“ heißt in alten Texten oft: Fesseln"),
    (&["matten"], "„Matten“ heißt in alten Texten: Wiesen"),
    (&["thor", "thore"], "„Thor“ kann heißen: Tor in der Stadt-Mauer oder ein dummer Mensch"),
    (&["hof"], "„Hof“ kann heißen: Bauernhof oder der Hof von einem Fürsten"),
    (&["weib", "weibe", "weiber"], "„Weib“ war früher ein neutrales Wort für: Frau"),
    (&["dirne", "dirnen"], "„Dirne“ hieß früher: junges Mädchen"),
    (&["geil"], "„geil“ hieß früher: üppig, kräftig"),
    (&["billig"], "„billig“ hieß früher oft: gerecht, angemessen"),
    (&["fromm", "frommen"], "„fromm“ hieß früher auch: tüchtig, brav"),
    (&["elend"], "„elend“ hieß früher auch: in der Fremde"),
    (&["list"], "„List“ heißt hier: ein schlauer, heimlicher Plan"),
    (&["arg", "arge", "arger", "argen"], "„arg“ heißt in alten Texten: böse"),
    (&["gift"], "„Gift“ hieß früher auch: Gabe, Geschenk"),
    (&["hochzeit"], "„Hochzeit“ hieß früher auch: großes Fest"),
    (&["schier"], "„schier“ heißt: fast, beinahe"),
    (&["gemein", "gemeine", "gemeinen"], "„gemein“ heißt in alten Texten und Gesetzen oft: allgemein, für alle"),
    (&["witz"], "„Witz“ hieß früher: Verstand, Klugheit"),
    (&["wollust"], "„Wollust“ hieß früher: große Freude, Lust am Leben"),
    (&["mode"], "„Mode“ heißt in alten Texten: Sitte, Brauch"),
    (&["mähr", "mähre", "mär"], "„Mähr“ heißt: Nachricht, Geschichte (nicht: altes Pferd)"),
];

fn wort_regex() -> &'static Regex {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| Regex::new(r"[\p{L}’']+").unwrap())
}

/// Text ohne Marken für den Vergleich mit Fallen und Pflicht-Stellen.
fn klar(t: &str) -> String { inhalt::ohne_marken(t).replace('\u{00AD}', "").split_whitespace().collect::<Vec<_>>().join(" ") }

/// Prüfsumme über die Dateien, die eine Gegenprobe ansieht.
pub fn stand(werk_ordner: &Path) -> Result<String> {
    let mut alles = vec![];
    for d in ["leicht.md", "beigaben.md", "woerter.json"] {
        let b = std::fs::read(werk_ordner.join(d)).with_context(|| format!("{} fehlt", werk_ordner.join(d).display()))?;
        // Zeilenenden wie unter Linux: Ein Checkout unter Windows soll denselben Stand ergeben.
        alles.extend(String::from_utf8_lossy(&b).replace("\r\n", "\n").into_bytes());
        alles.push(0);
    }
    Ok(paket::sha256_hex(&alles)[..12].to_string())
}

pub fn akte_lesen(pfad: &Path) -> Result<Option<Akte>> {
    if !pfad.exists() { return Ok(None) }
    let a: Akte = serde_json::from_slice(&std::fs::read(pfad)?).with_context(|| format!("Prüfakte {} ist fehlerhaft", pfad.display()))?;
    Ok(Some(a))
}

/// Zeilen-Gruppen eines Abschnitts (durch Leerzeilen getrennt), wie die Parallelansicht der App sie bildet.
fn gruppen(t: &str) -> usize { t.split("\n\n").filter(|g| !g.trim().is_empty()).count() }

/// Kommt das Wort aus der Wörterliste so im Original vor, dass die App es markieren kann? Wie `wortMuster` in `app.js`.
fn wort_im_original(wort: &str, original: &str) -> bool {
    let roh = regex::escape(wort.trim()).replace(' ', r"\s+");
    let muster = format!(r"(?i)(?:^|[^\p{{L}}\p{{N}}])(?:{roh}(?:e|en|er|es|em|n|s)?)(?:[^\p{{L}}\p{{N}}]|$)");
    Regex::new(&muster).map(|r| r.is_match(original)).unwrap_or(false)
}

/// Regelprüfung wie `ls-werkzeug regeln`: Marken und Überschriften sind keine Sätze.
fn regel_verstoesse(text: &str) -> Vec<regeln::Befund> {
    let t: String = text.lines().map(|z| if z.trim_start().starts_with("<!--") || z.starts_with('#') { "" } else { z }).collect::<Vec<_>>().join("\n");
    regeln::pruefen(&t, &[]).befunde.into_iter().filter(|b| b.stufe == "verstoss").collect()
}

/// Theater-Stück: Ein Name allein in einer Zeilen-Gruppe („Rösselmann“) ist der Kopf der Rede danach.
/// Nur bei der Gattung „Drama“: In Gedichten gibt es auch kurze Zeilen mit großem Anfang („Von Opfersteuern“).
fn koepfe(original: &str, gattung: &str) -> Vec<String> {
    if gattung != "Drama" { return vec![] }
    original.split("\n\n").map(str::trim).filter(|g| !g.contains('\n') && !g.starts_with("<!--")).filter(|z| {
        let w: Vec<&str> = z.split_whitespace().collect();
        !w.is_empty() && w.len() <= 2 && w.iter().all(|x| x.chars().next().is_some_and(char::is_uppercase) && x.chars().all(|c| c.is_alphabetic() || c == '.'))
    }).map(|z| z.trim_end_matches('.').to_string()).filter(|n| n.chars().count() > 3 && n != "Chor").collect()
}

/// Prüft ein Werk. `akte`: die Prüfakte, falls es eine gibt.
pub fn werk_pruefen(ordner: &Path, akte: Option<&Akte>) -> Result<WerkBericht> {
    let lies = |d: &str| std::fs::read_to_string(ordner.join(d)).map(|t| t.replace("\r\n", "\n")).with_context(|| format!("{} fehlt", ordner.join(d).display()));
    let werk: serde_json::Value = serde_json::from_str(&lies("werk.json")?).context("werk.json ist fehlerhaft")?;
    let (original, leicht, beigaben, woerter_roh) = (lies("original.md")?, lies("leicht.md")?, lies("beigaben.md")?, lies("woerter.json")?);
    let woerter: Vec<serde_json::Value> = serde_json::from_str(&woerter_roh).context("woerter.json ist fehlerhaft")?;
    let mut b = WerkBericht {
        werk: werk["id"].as_str().unwrap_or_default().to_string(),
        titel: werk["titel"].as_str().unwrap_or_default().to_string(),
        version: werk["uebertragung"]["version"].as_i64().unwrap_or(0),
        status: werk["uebertragung"]["status"].as_str().unwrap_or_default().to_string(),
        stand: stand(ordner)?,
        ..Default::default()
    };
    let mut m: Vec<Meldung> = vec![];
    fn neu(m: &mut Vec<Meldung>, stufe: Stufe, abschnitt: &str, regel: &str, stelle: &str, text: String) {
        m.push(Meldung { stufe, abschnitt: abschnitt.into(), regel: regel.into(), stelle: stelle.trim().chars().take(120).collect(), text });
    }
    macro_rules! melde { ($($a:expr),*) => { neu(&mut m, $($a),*) } }

    // 1. Aufbau
    let ao = inhalt::abschnitte_lesen(&original)?;
    let al = inhalt::abschnitte_lesen(&leicht)?;
    let ids_o: Vec<&str> = ao.iter().map(|a| a.0.as_str()).collect();
    let ids_l: Vec<&str> = al.iter().map(|a| a.0.as_str()).collect();
    if ids_o != ids_l {
        melde!(Stufe::Fehler, "", "aufbau", "", format!("Original und Übertragung haben verschiedene Abschnitte: {} / {}", ids_o.join(" "), ids_l.join(" ")));
    }
    for (id, _, o) in &ao {
        if let Some((_, _, l)) = al.iter().find(|a| a.0 == *id) {
            let (go, gl) = (gruppen(o), gruppen(l));
            if go != gl { melde!(Stufe::Fehler, id, "gruppen", "", format!("Das Original hat {go} Zeilen-Gruppen, die Übertragung {gl}. Die App zeigt den Abschnitt dann als einen Block.")) }
        }
    }

    // 2. Form: Regelprüfung auch für die Wörterliste (Prüfbericht B-10)
    for (datei, text) in [("leicht.md", leicht.clone()), ("beigaben.md", beigaben.clone())] {
        for f in regel_verstoesse(&text) { melde!(Stufe::Fehler, datei, &format!("regel:{}", f.regel), &f.stelle, format!("Zeile {}: {}", f.zeile, f.hinweis)) }
    }
    for w in &woerter {
        let erkl = w["erklaerung"].as_str().unwrap_or_default();
        for f in regel_verstoesse(erkl) { melde!(Stufe::Fehler, "woerter.json", &format!("regel:{}", f.regel), &f.stelle, format!("Erklärung zu „{}“: {}", w["wort"].as_str().unwrap_or_default(), f.hinweis)) }
    }

    // 3. Inhalt: Abschnitt für Abschnitt gegen das Original
    let k = koepfe(&original, werk["gattung"].as_str().unwrap_or_default());
    for (id, _, o) in &ao {
        let Some((_, _, l)) = al.iter().find(|a| a.0 == *id) else { continue };
        let hier: Vec<String> = k.iter().filter(|n| o.lines().any(|z| z.trim().trim_end_matches('.') == n.as_str())).cloned().collect();
        let bezug = treue::Bezug { original: o, ganz: &original, koepfe: hier, ..Default::default() };
        for f in treue::pruefen(l, &bezug) { melde!(Stufe::Neu, id, f.regel, &f.stelle, f.hinweis) }
    }

    // 4. Alte Wörter mit neuer Bedeutung, die nicht in der Wörterliste stehen
    let liste: Vec<String> = woerter.iter().filter_map(|w| w["wort"].as_str()).map(|w| w.to_lowercase()).collect();
    for (id, _, o) in &ao {
        let mut gesehen = vec![];
        for w in wort_regex().find_iter(o) {
            let klein = w.as_str().to_lowercase();
            if gesehen.contains(&klein) { continue }
            if let Some((_, erkl)) = FALSCHE_FREUNDE.iter().find(|(f, _)| f.contains(&klein.as_str())) {
                gesehen.push(klein.clone());
                if liste.iter().any(|x| x == &klein || wort_im_original(x, w.as_str())) { continue }
                melde!(Stufe::Neu, id, "bedeutung_alt", w.as_str(), format!("{erkl}. Stimmt die Übertragung? Gehört das Wort in die Wörterliste?"));
            }
        }
    }

    // 5. Wörterliste: Wort muss im Original stehen, Erklärung darf nicht leer sein
    for w in &woerter {
        let wort = w["wort"].as_str().unwrap_or_default();
        if w["erklaerung"].as_str().unwrap_or_default().trim().is_empty() { melde!(Stufe::Fehler, "woerter.json", "wort_leer", wort, format!("Zu „{wort}“ fehlt die Erklärung.")) }
        if !wort_im_original(wort, &original) {
            melde!(Stufe::Neu, "woerter.json", "wort_fehlt", wort, format!("„{wort}“ steht so nicht im Original. Die App kann das Wort dort nicht markieren."));
        }
    }

    // 6. Prüfakte
    let Some(a) = akte else {
        melde!(Stufe::Neu, "", "akte", "", "Es gibt noch keine Prüfakte. Niemand hat das Werk Satz für Satz mit dem Original verglichen.".into());
        b.meldungen = m;
        return Ok(b);
    };
    if a.werk != b.werk { bail!("Die Prüfakte gehört zu „{}“, nicht zu „{}“", a.werk, b.werk) }
    let dateien = [("leicht.md", klar(&leicht)), ("beigaben.md", klar(&beigaben)), ("woerter.json", klar(&woerter_roh))];
    for f in &a.funde {
        let text = dateien.iter().find(|(d, _)| *d == f.datei).map(|(_, t)| t.as_str());
        let Some(text) = text else { bail!("Fund {} in der Prüfakte von {}: unbekannte Datei „{}“", f.id, b.werk, f.datei) };
        match f.status.as_str() {
            "behoben" => b.funde_behoben += 1,
            "offen" => b.funde_offen += 1,
            "bleibt" => b.funde_bleibt += 1,
            s => bail!("Fund {} in der Prüfakte von {}: unbekannter Status „{s}“ (offen, behoben, bleibt)", f.id, b.werk),
        }
        if !["kritisch", "wichtig", "gering"].contains(&f.schwere.as_str()) { bail!("Fund {} in der Prüfakte von {}: unbekannte Schwere „{}“", f.id, b.werk, f.schwere) }
        for x in &f.falle {
            if text.to_lowercase().contains(&klar(x).to_lowercase()) {
                melde!(Stufe::Fehler, &f.abschnitt, "falle", x, format!("Fund {} ist wieder da: „{x}“ steht in {}. {}", f.id, f.datei, f.problem));
            }
        }
        for x in &f.pflicht {
            if !text.contains(&klar(x)) {
                melde!(Stufe::Fehler, &f.abschnitt, "pflicht", x, format!("Zu Fund {} muss in {} stehen: „{x}“. Die Verbesserung fehlt.", f.id, f.datei));
            }
        }
        match f.status.as_str() {
            "offen" if f.schwere == "kritisch" => melde!(Stufe::Fehler, &f.abschnitt, "fund_offen", &f.stelle, format!("Kritischer Fund {} ist offen: {}", f.id, f.problem)),
            "offen" => melde!(Stufe::Info, &f.abschnitt, "fund_offen", &f.stelle, format!("Fund {} ({}) ist offen: {}", f.id, f.schwere, f.problem)),
            "behoben" if f.falle.is_empty() && f.pflicht.is_empty() =>
                melde!(Stufe::Neu, &f.abschnitt, "fund_ohne_falle", &f.stelle, format!("Fund {} ist behoben, hat aber keine Falle und keine Pflicht-Stelle. So fällt ein Rückfall nicht auf.", f.id)),
            "bleibt" if f.loesung.trim().is_empty() => melde!(Stufe::Neu, &f.abschnitt, "fund_ohne_grund", &f.stelle, format!("Fund {} bleibt so, aber die Begründung fehlt.", f.id)),
            _ => {}
        }
    }
    // Angesehene Hinweise: aus „neu“ wird „bekannt“.
    let mut benutzt = vec![false; a.angesehen.len()];
    for x in m.iter_mut().filter(|x| x.stufe == Stufe::Neu) {
        if let Some(i) = a.angesehen.iter().position(|g| g.regel == x.regel && (g.abschnitt.is_empty() || g.abschnitt == x.abschnitt)
            && (g.stelle.is_empty() || klar(&x.stelle).contains(&klar(&g.stelle)) || klar(&x.text).contains(&klar(&g.stelle)))) {
            x.stufe = Stufe::Bekannt;
            x.text = format!("{} Angesehen: {}", x.text, a.angesehen[i].grund);
            benutzt[i] = true;
        }
    }
    for (g, _) in a.angesehen.iter().zip(&benutzt).filter(|(_, b)| !**b) {
        melde!(Stufe::Info, &g.abschnitt, "angesehen_veraltet", &g.stelle, format!("Dieser angesehene Hinweis ({}) kommt nicht mehr vor. Er kann aus der Prüfakte.", g.regel));
    }
    // Stand der letzten Gegenprobe
    b.letzte_gegenprobe = a.gegenproben.last().cloned();
    match &b.letzte_gegenprobe {
        None => melde!(Stufe::Neu, "", "gegenprobe", "", "In der Prüfakte steht noch keine Gegenprobe.".into()),
        Some(g) if g.stand != b.stand => melde!(Stufe::Neu, "", "gegenprobe", "",
            format!("Der Text hat sich seit der Gegenprobe vom {} geändert (Stand {} → {}). Bitte die Änderungen mit dem Original vergleichen und die Gegenprobe eintragen.", g.datum, g.stand, b.stand)),
        _ => {}
    }
    m.sort_by_key(|x| x.stufe);
    b.meldungen = m;
    Ok(b)
}

/// Alle Werke eines Inhalts-Ordners. `akten`: Ordner mit den Prüfakten (`<werk-id>.json`).
pub fn bibliothek_pruefen(inhalt_ordner: &Path, akten: &Path, nur: Option<&str>) -> Result<Vec<WerkBericht>> {
    let werke = inhalt_ordner.join("werke");
    let mut ids: Vec<String> = std::fs::read_dir(&werke).with_context(|| format!("{} fehlt", werke.display()))?
        .filter_map(|e| e.ok()).filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().to_string()).collect();
    ids.sort();
    if let Some(n) = nur { if !ids.iter().any(|i| i == n) { bail!("Das Werk „{n}“ gibt es in {} nicht", werke.display()) } ids.retain(|i| i == n) }
    ids.iter().map(|id| {
        let akte = akte_lesen(&akten.join(format!("{id}.json")))?;
        werk_pruefen(&werke.join(id), akte.as_ref()).with_context(|| format!("Werk {id}"))
    }).collect()
}

/// Passt ein gebautes Paket zu den Quellen? So kommt beim Nutzer genau das an, was geprüft wurde.
pub fn paket_vergleichen(paket_datei: &Path, quelle: &Path) -> Result<Vec<String>> {
    let m = paket::manifest_lesen(paket_datei).context("Das Paket lässt sich nicht lesen")?;
    let mut aus = vec![];
    let mut quell_dateien = vec![];
    fn sammeln(w: &Path, o: &Path, l: &mut Vec<String>) -> Result<()> {
        for e in std::fs::read_dir(o)? { let p = e?.path();
            if p.is_dir() { sammeln(w, &p, l)? } else { l.push(p.strip_prefix(w)?.to_string_lossy().replace('\\', "/")) } }
        Ok(())
    }
    sammeln(quelle, quelle, &mut quell_dateien)?;
    let mut zip = zip::ZipArchive::new(std::fs::File::open(paket_datei)?).context("Das Paket lässt sich nicht öffnen")?;
    // Git macht unter Windows oft \r\n aus \n. Das ist kein anderer Inhalt.
    let ohne_cr = |b: &[u8]| -> Vec<u8> { let mut v = Vec::with_capacity(b.len()); for (i, &c) in b.iter().enumerate() { if !(c == b'\r' && b.get(i + 1) == Some(&b'\n')) { v.push(c) } } v };
    for d in &m.dateien {
        match std::fs::read(quelle.join(&d.pfad)) {
            Err(_) => aus.push(format!("{} steht im Paket, aber nicht mehr in den Quellen", d.pfad)),
            Ok(b) if paket::sha256_hex(&b) != d.sha256 => {
                let mut im_paket = vec![];
                let gleich = zip.by_name(&d.pfad).ok().and_then(|mut f| std::io::Read::read_to_end(&mut f, &mut im_paket).ok()).is_some()
                    && ohne_cr(&im_paket) == ohne_cr(&b);
                if !gleich { aus.push(format!("{} ist in den Quellen anders als im Paket {} {}", d.pfad, m.name, m.version)) }
            }
            _ => {}
        }
    }
    for q in quell_dateien.iter().filter(|q| !["manifest.json", "manifest.sig"].contains(&q.as_str())) {
        if !m.dateien.iter().any(|d| &d.pfad == q) { aus.push(format!("{q} ist neu in den Quellen und fehlt im Paket {} {}", m.name, m.version)) }
    }
    Ok(aus)
}

/// Trägt eine Gegenprobe mit dem aktuellen Stand in die Prüfakte ein. Legt die Akte an, wenn es sie noch nicht gibt.
pub fn gegenprobe_eintragen(werk_ordner: &Path, akte_pfad: &Path, datum: &str, wer: &str, umfang: &str) -> Result<Gegenprobe> {
    let id = werk_ordner.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut a = akte_lesen(akte_pfad)?.unwrap_or(Akte { werk: id, ..Default::default() });
    let g = Gegenprobe { datum: datum.into(), wer: wer.into(), umfang: umfang.into(), stand: stand(werk_ordner)? };
    a.gegenproben.push(g.clone());
    if let Some(o) = akte_pfad.parent() { std::fs::create_dir_all(o)? }
    std::fs::write(akte_pfad, serde_json::to_string_pretty(&a)? + "\n")?;
    Ok(g)
}

/// Heutiges Datum als JJJJ-MM-TT (UTC), ohne zusätzliche Bibliothek.
pub fn heute() -> String {
    let tage = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0) as i64;
    // Umrechnung nach Howard Hinnant, „days_from_civil“ rückwärts.
    let z = tage + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if mo <= 2 { 1 } else { 0 };
    format!("{y:04}-{mo:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn werk(ordner: &Path, original: &str, leicht: &str, woerter: &str) {
        std::fs::create_dir_all(ordner).unwrap();
        std::fs::write(ordner.join("werk.json"), r#"{"id":"probe","titel":"Probe","uebertragung":{"status":"maschinell","version":1}}"#).unwrap();
        std::fs::write(ordner.join("original.md"), original).unwrap();
        std::fs::write(ordner.join("leicht.md"), leicht).unwrap();
        std::fs::write(ordner.join("beigaben.md"), "## inhaltsangabe\nEin Kind reitet.\n").unwrap();
        std::fs::write(ordner.join("woerter.json"), woerter).unwrap();
    }
    const ORIGINAL: &str = "<!-- abschnitt: a01 | Strophe 1 -->\nMeine Töchter sollen dich warten schön;\n\nManch bunte Blumen sind an dem Strand.\n";
    const LEICHT_ALT: &str = "<!-- abschnitt: a01 -->\nMeine Töchter warten schon auf dich.\n\nAm Strand sind viele bunte Blumen.\n";
    const LEICHT_NEU: &str = "<!-- abschnitt: a01 -->\nMeine Töchter sollen gut für dich sorgen.\n\nAm Ufer vom Fluss sind viele bunte Blumen.\n";

    fn akte() -> Akte {
        serde_json::from_value(serde_json::json!({ "werk": "probe", "funde": [
            { "id": "B-1", "abschnitt": "a01", "problem": "warten = pflegen", "schwere": "kritisch", "status": "behoben",
              "falle": ["warten schon"], "pflicht": ["gut für dich sorgen"] } ],
            "angesehen": [ { "regel": "bedeutung_alt", "abschnitt": "a01", "stelle": "Strand", "grund": "Übertragung sagt: Ufer vom Fluss." } ] })).unwrap()
    }

    #[test]
    fn alte_bedeutung_wird_gemeldet_wenn_sie_nicht_in_der_woerterliste_steht() {
        let t = tempfile::tempdir().unwrap();
        werk(t.path(), ORIGINAL, LEICHT_ALT, "[]");
        let b = werk_pruefen(t.path(), None).unwrap();
        let alt: Vec<&str> = b.meldungen.iter().filter(|m| m.regel == "bedeutung_alt").map(|m| m.stelle.as_str()).collect();
        assert_eq!(alt, ["warten", "Strand"]);
        werk(t.path(), ORIGINAL, LEICHT_ALT, r#"[{"wort":"warten","erklaerung":"Warten bedeutet hier: pflegen."},{"wort":"Strand","erklaerung":"Strand bedeutet hier: Ufer."}]"#);
        assert!(werk_pruefen(t.path(), None).unwrap().meldungen.iter().all(|m| m.regel != "bedeutung_alt"));
    }

    #[test]
    fn falle_und_pflicht_halten_die_verbesserung_fest() {
        let t = tempfile::tempdir().unwrap();
        werk(t.path(), ORIGINAL, LEICHT_ALT, "[]");
        let b = werk_pruefen(t.path(), Some(&akte())).unwrap();
        assert!(b.meldungen.iter().any(|m| m.regel == "falle" && m.stufe == Stufe::Fehler), "{:?}", b.meldungen);
        assert!(b.meldungen.iter().any(|m| m.regel == "pflicht" && m.stufe == Stufe::Fehler));
        werk(t.path(), ORIGINAL, LEICHT_NEU, "[]");
        let b = werk_pruefen(t.path(), Some(&akte())).unwrap();
        assert_eq!(b.anzahl(Stufe::Fehler), 0, "{:?}", b.meldungen);
        assert_eq!(b.funde_behoben, 1);
        // Der angesehene Hinweis zu „Strand“ ist bekannt, „warten“ ist neu.
        let strand = b.meldungen.iter().find(|m| m.regel == "bedeutung_alt" && m.stelle == "Strand").unwrap();
        assert_eq!(strand.stufe, Stufe::Bekannt);
        assert_eq!(b.meldungen.iter().find(|m| m.regel == "bedeutung_alt" && m.stelle == "warten").unwrap().stufe, Stufe::Neu);
    }

    #[test]
    fn offener_kritischer_fund_ist_ein_fehler() {
        let t = tempfile::tempdir().unwrap();
        werk(t.path(), ORIGINAL, LEICHT_NEU, "[]");
        let mut a = akte();
        a.funde[0].status = "offen".into();
        let b = werk_pruefen(t.path(), Some(&a)).unwrap();
        assert!(b.meldungen.iter().any(|m| m.regel == "fund_offen" && m.stufe == Stufe::Fehler));
    }

    #[test]
    fn geaenderter_text_braucht_eine_neue_gegenprobe() {
        let t = tempfile::tempdir().unwrap();
        let ordner = t.path().join("probe");
        werk(&ordner, ORIGINAL, LEICHT_NEU, "[]");
        let pfad = t.path().join("akten/probe.json");
        std::fs::create_dir_all(pfad.parent().unwrap()).unwrap();
        std::fs::write(&pfad, serde_json::to_string(&akte()).unwrap()).unwrap();
        gegenprobe_eintragen(&ordner, &pfad, "2026-12-04", "Test", "ganz").unwrap();
        let a = akte_lesen(&pfad).unwrap().unwrap();
        assert!(werk_pruefen(&ordner, Some(&a)).unwrap().meldungen.iter().all(|m| m.regel != "gegenprobe"));
        std::fs::write(ordner.join("leicht.md"), LEICHT_NEU.replace("bunte", "schöne")).unwrap();
        assert!(werk_pruefen(&ordner, Some(&a)).unwrap().meldungen.iter().any(|m| m.regel == "gegenprobe" && m.stufe == Stufe::Neu));
    }

    #[test]
    fn aufbau_und_regeln_der_woerterliste() {
        let t = tempfile::tempdir().unwrap();
        // Andere Zahl von Zeilen-Gruppen; Wenn-Satz in der Wörterliste (Prüfbericht B-10); Wort fehlt im Original.
        werk(t.path(), ORIGINAL, "<!-- abschnitt: a01 -->\nMeine Töchter sollen gut für dich sorgen.\nAm Ufer sind Blumen.\n",
            r#"[{"wort":"Bürgschaft","erklaerung":"Der Freund stirbt, wenn Möros nicht zurück·kommt."}]"#);
        let b = werk_pruefen(t.path(), None).unwrap();
        assert!(b.meldungen.iter().any(|m| m.regel == "gruppen" && m.stufe == Stufe::Fehler));
        assert!(b.meldungen.iter().any(|m| m.regel == "regel:nebensatz" && m.abschnitt == "woerter.json"));
        assert!(b.meldungen.iter().any(|m| m.regel == "wort_fehlt"));
    }

    #[test]
    fn woerter_wie_in_der_app_markiert() {
        assert!(wort_im_original("ächzend", "Er hält in Armen das ächzende Kind"));
        assert!(wort_im_original("Erlkönig", "Siehst, Vater, du den Erlkönig nicht?"));
        assert!(!wort_im_original("Bürgschaft", "Ich lasse den Freund dir als Bürgen"));
        assert!(!wort_im_original("List", "Er lächelt listig"));
    }

    #[test]
    fn heute_ist_ein_datum() {
        let h = heute();
        assert_eq!(h.len(), 10);
        assert!(h.starts_with("20"));
    }

    #[test]
    fn paket_vergleich_ohne_zeilenenden() {
        let t = tempfile::tempdir().unwrap();
        let (quelle, ziel) = (t.path().join("quelle"), t.path().join("probe.lspaket"));
        werk(&quelle.join("werke/probe"), ORIGINAL, LEICHT_NEU, "[]\n");
        let (privat, _) = paket::schluessel_erzeugen();
        paket::bauen(&quelle, &ziel, "inhalt", "probe", "1.0.0", "0.1.0", "", "2026-12-04", &privat).unwrap();
        assert!(paket_vergleichen(&ziel, &quelle).unwrap().is_empty());
        // Wie nach einem Checkout unter Windows: \r\n statt \n. Das ist derselbe Inhalt.
        std::fs::write(quelle.join("werke/probe/leicht.md"), LEICHT_NEU.replace('\n', "\r\n")).unwrap();
        assert!(paket_vergleichen(&ziel, &quelle).unwrap().is_empty());
        // Ein anderer Text ist ein Unterschied, eine neue Datei auch.
        std::fs::write(quelle.join("werke/probe/leicht.md"), LEICHT_ALT).unwrap();
        std::fs::write(quelle.join("werke/probe/neu.md"), "neu").unwrap();
        let u = paket_vergleichen(&ziel, &quelle).unwrap();
        assert_eq!(u.len(), 2, "{u:?}");
        assert!(u[0].contains("leicht.md") && u[1].contains("neu.md"), "{u:?}");
    }
}
