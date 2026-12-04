//! Übersetzen mit einem lokalen Sprachmodell.
//! Das Modell läuft als eigener Prozess (`llama-server` aus llama.cpp) und ist nur über 127.0.0.1 erreichbar.
//! Modelle und Prompt-Vorlagen sind Daten (Paket vom Typ „modell“), kein Code. So lässt sich ein Modell austauschen.
use crate::regeln;
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Beschreibung {
    pub id: String,
    pub name: String,
    /// Dateiname der GGUF-Datei im Ordner `modelle` des Datenordners.
    pub datei: String,
    pub url: String,
    pub sha256: String,
    pub groesse: u64,
    pub lizenz: String,
    pub hersteller: String,
    /// Arbeitsspeicher, den das Modell ungefähr braucht, in GB.
    pub ram_gb: f32,
    #[serde(default = "std_kontext")] pub kontext: u32,
    #[serde(default = "std_temperatur")] pub temperatur: f32,
    #[serde(default = "std_top_p")] pub top_p: f32,
    #[serde(default = "std_wiederholung")] pub wiederholung: f32,
    /// Zusätzliche Argumente für llama-server, zum Beispiel um den Denk-Modus abzuschalten.
    #[serde(default)] pub server_argumente: Vec<String>,
    #[serde(default)] pub empfohlen: bool,
    #[serde(default)] pub hinweis: String,
}
fn std_kontext() -> u32 { 4096 }
fn std_temperatur() -> f32 { 0.3 }
fn std_top_p() -> f32 { 0.9 }
fn std_wiederholung() -> f32 { 1.05 }

#[derive(Deserialize, Clone, Debug)]
pub struct Beispiel { pub art: String, pub original: String, pub leicht: String }

#[derive(Clone, Debug)]
pub struct Vorlagen { pub system: String, pub prosa: String, pub alltag: String, pub geschichte: String, pub gedicht: String, pub reparatur: String, pub glossar: String, pub beispiele: Vec<Beispiel>,
    /// Theater-Stück: Vor jeder Rede steht der Name. Neu in modell-basis 1.2.0.
    pub drama: String,
    /// Schritt „Verstehen“: Teil für das System und Auftrag, getrennt durch eine Zeile „---“. Neu in modell-basis 1.2.0.
    pub verstehen: String,
    /// Hintergrund für jedes Stück: Inhalt, Personen, Sprecher, Ende vom Stück davor. Neu in modell-basis 1.2.0.
    pub hintergrund: String }

pub fn beschreibungen(ordner: &Path) -> Result<Vec<Beschreibung>> {
    let pfad = ordner.join("modelle.json");
    serde_json::from_slice(&std::fs::read(&pfad).with_context(|| format!("{} fehlt", pfad.display()))?).with_context(|| format!("{} ist fehlerhaft", pfad.display()))
}

pub fn vorlagen_laden(ordner: &Path) -> Result<Vorlagen> {
    let v = ordner.join("vorlagen");
    // Zeilenenden immer als \n: Unter Windows kann Git die Dateien mit \r\n auschecken. Dann fänden die Leerzeilen
    // zwischen den Absätzen von hintergrund.md und die Trenn-Zeile „---“ in verstehen.md nicht mehr.
    let lf = |t: String| t.replace("\r\n", "\n");
    let lies = |n: &str| std::fs::read_to_string(v.join(n)).map(lf).with_context(|| format!("Vorlage {n} fehlt"));
    // Ältere Modell-Pakete haben keine eigenen Vorlagen für Alltag und Geschichte. Dann gelten die eingebauten.
    let oder = |n: &str, eingebaut: &str| lf(std::fs::read_to_string(v.join(n)).unwrap_or_else(|_| eingebaut.to_string()));
    let t = Vorlagen { system: lies("system.md")?, prosa: lies("prosa.md")?,
        alltag: oder("alltag.md", include_str!("../../inhalte/modell-basis/vorlagen/alltag.md")),
        geschichte: oder("geschichte.md", include_str!("../../inhalte/modell-basis/vorlagen/geschichte.md")), gedicht: lies("gedicht.md")?, reparatur: lies("reparatur.md")?,
        glossar: lies("glossar.md")?, beispiele: serde_json::from_str(&lies("beispiele.json")?).context("beispiele.json ist fehlerhaft")?,
        drama: oder("drama.md", include_str!("../../inhalte/modell-basis/vorlagen/drama.md")),
        verstehen: oder("verstehen.md", include_str!("../../inhalte/modell-basis/vorlagen/verstehen.md")),
        hintergrund: oder("hintergrund.md", include_str!("../../inhalte/modell-basis/vorlagen/hintergrund.md")) };
    for (name, text, marke) in [("prosa.md", &t.prosa, "{{text}}"), ("alltag.md", &t.alltag, "{{text}}"), ("geschichte.md", &t.geschichte, "{{text}}"), ("gedicht.md", &t.gedicht, "{{text}}"),
        ("drama.md", &t.drama, "{{text}}"), ("verstehen.md", &t.verstehen, "{{text}}"), ("reparatur.md", &t.reparatur, "{{probleme}}")] {
        if !text.contains(marke) { bail!("In der Vorlage {name} fehlt der Platzhalter {marke}") }
    }
    Ok(t)
}

/// Sucht das Programm llama-server: Umgebungsvariable, neben der App, im Datenordner, im PATH.
pub fn server_programm(orte: &[PathBuf]) -> Option<PathBuf> {
    let name = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
    if let Ok(p) = std::env::var("LS_LLAMA_SERVER") { if Path::new(&p).is_file() { return Some(p.into()) } }
    for o in orte { for k in [o.join(name), o.join("bin").join(name), o.join("llama").join(name)] { if k.is_file() { return Some(k) } } }
    std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(name)).find(|k| k.is_file()))
}

pub struct Server { kind: Child, pub port: u16, pub modell: Beschreibung }

impl Server {
    pub fn starten(programm: &Path, gguf: &Path, modell: &Beschreibung, faeden: usize) -> Result<Server> {
        if !gguf.is_file() { bail!("Die Modell-Datei {} fehlt.", gguf.display()) }
        // Freien Port vom Betriebssystem holen. Der Server lauscht nur auf dem eigenen Rechner.
        let port = std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        let mut c = Command::new(programm);
        c.arg("-m").arg(gguf).args(["--host", "127.0.0.1", "--port", &port.to_string(), "-c", &modell.kontext.to_string(), "-np", "1", "-t", &faeden.max(1).to_string(), "--no-webui"])
            .args(&modell.server_argumente).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        if let Some(o) = programm.parent() { c.env("LD_LIBRARY_PATH", o).env("DYLD_LIBRARY_PATH", o); }
        #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
        let mut s = Server { kind: c.spawn().with_context(|| format!("{} lässt sich nicht starten", programm.display()))?, port, modell: modell.clone() };
        crate::kinder::binden(&s.kind);
        let start = Instant::now();
        loop {
            if let Some(ende) = s.kind.try_wait()? { bail!("Das Sprach-Modell ist beim Start abgestürzt ({ende}). Vielleicht reicht der Arbeits-Speicher nicht.") }
            if let Ok(a) = ureq::get(&format!("http://127.0.0.1:{port}/health")).timeout(Duration::from_secs(2)).call() { if a.status() == 200 { return Ok(s) } }
            if start.elapsed() > Duration::from_secs(180) { bail!("Das Sprach-Modell braucht zu lange zum Starten.") }
            std::thread::sleep(Duration::from_millis(300));
        }
    }

    /// Schickt ein Gespräch an das Modell und gibt die Antwort zurück.
    pub fn frage(&self, nachrichten: &[Value], max_tokens: u32) -> Result<String> { self.frage_mit(nachrichten, max_tokens, None, None) }

    /// Wie `frage`. `temperatur`: anders als in der Modell-Beschreibung. `schema`: Die Antwort muss JSON nach diesem Schema sein.
    /// Das Schema kommt als fertiger JSON-Text. So bleibt die Reihen-Folge der Felder, und das Modell schreibt sie in dieser Reihen-Folge.
    /// Das ist wichtig: Erst die Personen, dann der Inhalt, dann die Sprecher gibt deutlich bessere Antworten.
    /// Der Zufalls-Wert ist fest. So gibt der gleiche Text auf dem gleichen Computer das gleiche Ergebnis (Prüfbericht, Fund S-4).
    pub fn frage_mit(&self, nachrichten: &[Value], max_tokens: u32, temperatur: Option<f32>, schema: Option<&str>) -> Result<String> {
        let m = &self.modell;
        let anfrage = json!({"messages": nachrichten, "max_tokens": max_tokens, "temperature": temperatur.unwrap_or(m.temperatur), "top_p": m.top_p,
            "repeat_penalty": m.wiederholung, "stream": false, "cache_prompt": true, "seed": ZUFALLS_WERT});
        let mut text = anfrage.to_string();
        if let Some(sch) = schema {
            text.pop(); // die schließende Klammer
            text.push_str(&format!(r#","response_format":{{"type":"json_schema","json_schema":{{"name":"antwort","schema":{sch}}}}}}}"#));
        }
        let antwort: Value = ureq::post(&format!("http://127.0.0.1:{}/v1/chat/completions", self.port)).timeout(Duration::from_secs(900))
            .set("Content-Type", "application/json").send_string(&text)
            .map_err(|e| anyhow!("Das Sprach-Modell antwortet nicht: {e}"))?.into_json()?;
        let text = antwort["choices"][0]["message"]["content"].as_str().map(str::to_string).ok_or_else(|| anyhow!("Unerwartete Antwort vom Sprach-Modell"))?;
        // Ist die Grenze für die Länge erreicht, endet die Antwort oft mitten im Satz. Dann bleibt nur, was bis zum letzten Satz-Ende steht.
        Ok(if antwort["choices"][0]["finish_reason"] == "length" { bis_satzende(&text) } else { text })
    }
}
/// Fester Zufalls-Wert für das Sprach-Modell.
pub const ZUFALLS_WERT: u32 = 42;
impl Drop for Server { fn drop(&mut self) { let _ = self.kind.kill(); let _ = self.kind.wait(); } }

/// Schneidet einen abgebrochenen Text nach dem letzten Satz-Zeichen ab.
pub fn bis_satzende(text: &str) -> String {
    match text.rfind(['.', '!', '?', '“', '"']) { Some(i) => text[..i + text[i..].chars().next().unwrap().len_utf8()].to_string(), None => text.to_string() }
}

/// Teilt einen Text in Stücke, die das Modell einzeln übersetzt.
/// Gedicht: Strophen (Leerzeile). Prosa: Absätze, lange Absätze an Satzgrenzen in Stücke von höchstens etwa 70 Wörtern.
pub fn segmente(text: &str, textsorte: &str) -> Vec<String> {
    let absaetze: Vec<String> = text.replace("\r\n", "\n").split("\n\n").map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect();
    if textsorte == "gedicht" {
        // Sehr lange Strophen (oder Gedichte ohne Leerzeilen) in Gruppen von 8 Versen teilen.
        return absaetze.iter().flat_map(|a| { let z: Vec<&str> = a.lines().collect();
            if z.len() <= 12 { vec![a.clone()] } else { z.chunks(8).map(|c| c.join("\n")).collect() } }).collect();
    }
    let mut aus = vec![];
    for a in absaetze {
        let flach = a.split_whitespace().collect::<Vec<_>>().join(" ");
        let (mut stueck, mut n) = (String::new(), 0);
        for s in regeln::saetze(&flach) {
            let w = regeln::wortzahl(&s);
            if n > 0 && n + w > 70 { aus.push(std::mem::take(&mut stueck)); n = 0; }
            if !stueck.is_empty() { stueck.push(' ') }
            stueck.push_str(&s); n += w;
        }
        if !stueck.is_empty() { aus.push(stueck) }
    }
    // Kurze Absätze (Anrede, Gruß, Überschrift) sind allein kein gutes Stück für das Sprach-Modell.
    // Sie kommen zum Absatz davor oder danach, solange das Stück höchstens 70 Wörter hat. Die Leerzeile bleibt.
    let mut zusammen: Vec<String> = vec![];
    for a in aus {
        let w = regeln::wortzahl(&a);
        if let Some(letztes) = zusammen.last_mut() {
            let l = regeln::wortzahl(letztes);
            if (w < KURZER_ABSATZ || l < KURZER_ABSATZ) && l + w <= 70 { letztes.push_str("\n\n"); letztes.push_str(&a); continue }
        }
        zusammen.push(a);
    }
    zusammen
}
/// Absätze mit weniger Wörtern kommen beim Übersetzen zu einem Nachbar-Absatz.
const KURZER_ABSATZ: usize = 15;

/// Räumt die Antwort des Modells auf: keine Auszeichnung, keine Einleitung, ein Satz pro Zeile, Mediopunkt als Trennzeichen.
pub fn aufraeumen(antwort: &str) -> String {
    let mut t = antwort.to_string();
    if let Some(i) = t.find("</think>") { t = t[i + 8..].to_string() }
    let zeilen: Vec<String> = t.lines().map(|z| {
        let z = z.trim().trim_start_matches(|c| c == '#' || c == '>' || c == '•').trim();
        let z = z.strip_prefix("- ").or_else(|| z.strip_prefix("* ")).unwrap_or(z);
        z.replace("**", "").replace('*', "").replace('`', "").replace(['„', '“', '”', '"', '»', '«'], "").replace(" – ", ". ").replace(" — ", ". ")
    }).collect();
    let mut zeilen: Vec<String> = zeilen.into_iter().filter(|z| {
        let k = z.to_lowercase();
        !(k.ends_with(':') && (k.contains("leichte sprache") || k.contains("leichter sprache") || k.contains("übersetzung") || k.contains("hier ist")))
            // Manchmal schreibt das Modell den Hintergrund ab. Der gehört nicht in die Übersetzung.
            && !k.starts_with("hintergrund") && !k.starts_with("ende vom hintergrund") && !k.starts_with("der ganze text ist")
            && !((k.starts_with("das ist teil ") || k.starts_with("dies ist teil ")) && k.contains(" von "))
    }).collect();
    while zeilen.first().map_or(false, |z| z.is_empty()) { zeilen.remove(0); }
    while zeilen.last().map_or(false, |z| z.is_empty()) { zeilen.pop(); }
    mediopunkt(&regeln::ein_satz_pro_zeile(&zeilen.join("\n")))
}

/// Macht aus dem Binde-Strich in zusammengesetzten Wörtern den internen Mediopunkt: „Erl-König“ wird „Erl·könig“.
/// Wörter mit Einzelbuchstaben, Abkürzungen, Zahlen und Namen aus mehreren Namen („E-Mail“, „EU-Land“) bleiben unverändert.
pub fn mediopunkt(text: &str) -> String {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let r = R.get_or_init(|| regex::Regex::new(r"(\p{L}+)-(\p{Lu})(\p{Ll}+)").unwrap());
    let mut t = text.to_string();
    for _ in 0..4 { // mehrfach, weil sich Treffer in „A-B-C“ überlappen
        let neu = r.replace_all(&t, |c: &regex::Captures| {
            let links = &c[1];
            if links.chars().count() < 2 || links.chars().all(|x| x.is_uppercase()) { c[0].to_string() }
            else { format!("{}·{}{}", links, c[2].to_lowercase(), &c[3]) }
        }).to_string();
        if neu == t { break } t = neu;
    }
    t
}

fn glossar_text(v: &Vorlagen, glossar: &[(String, String)]) -> String {
    if glossar.is_empty() { return String::new() }
    let paare = glossar.iter().map(|(s, l)| format!("- statt „{s}“ schreibe: {l}")).collect::<Vec<_>>().join("\n");
    v.glossar.replace("{{paare}}", &paare)
}

fn auftrag(v: &Vorlagen, textsorte: &str, text: &str, glossar: &str) -> String {
    let vorlage = match textsorte { "gedicht" => &v.gedicht, "alltag" => &v.alltag, "geschichte" => &v.geschichte, "drama" => &v.drama, _ => &v.prosa };
    vorlage.replace("{{glossar}}", glossar).replace("{{text}}", text).trim().to_string()
}

/// Baut das Gespräch für ein Stück Text: Regeln, Beispiele, dann der Auftrag.
/// `hintergrund`: steht vor dem Auftrag (Inhalt, Personen, Sprecher, Stück davor). Leer: kein Hintergrund.
pub fn nachrichten(v: &Vorlagen, textsorte: &str, text: &str, glossar: &[(String, String)], hintergrund: &str) -> Vec<Value> {
    // Art des Auftrags: gedicht, alltag, geschichte, drama (Theater-Stück). Alles andere ist prosa.
    let art = match textsorte { "gedicht" | "alltag" | "geschichte" | "drama" => textsorte, _ => "prosa" };
    // Beispiele: Gedichte bekommen Gedicht-Beispiele, Theater-Stücke Theater-Beispiele, alle anderen Texte die übrigen Beispiele.
    let gruppe = |a: &str| match a { "gedicht" | "drama" => a.to_string(), _ => "sonst".to_string() };
    let mut n = vec![json!({"role": "system", "content": v.system.trim()})];
    for b in v.beispiele.iter().filter(|b| gruppe(&b.art) == gruppe(art)) {
        n.push(json!({"role": "user", "content": auftrag(v, art, &b.original, "")}));
        n.push(json!({"role": "assistant", "content": b.leicht}));
    }
    n.push(json!({"role": "user", "content": format!("{}{}", hintergrund, auftrag(v, art, text, &glossar_text(v, glossar)))}));
    n
}

/// Prüft die SHA-256-Summe einer Modell-Datei gegen die Beschreibung.
/// Name eines Teils, wenn ein Modell in Teile geteilt ist (GitHub erlaubt höchstens 2 GB pro Datei).
/// Beispiel: Qwen3.5-4B-Q4_K_M.gguf → Qwen3.5-4B-Q4_K_M.teil-1-von-2.gguf
pub fn teil_name(m: &Beschreibung, nr: usize, anzahl: usize) -> String {
    format!("{}.teil-{nr}-von-{anzahl}.gguf", m.datei.trim_end_matches(".gguf"))
}

/// Sucht alle Teile eines Modells in den Ordnern. Gibt die Teile in der richtigen Reihenfolge zurück, aber nur, wenn alle da sind.
pub fn teile_finden(ordner: &[PathBuf], m: &Beschreibung) -> Option<Vec<PathBuf>> {
    use std::collections::BTreeMap;

    let muster = regex::Regex::new(&format!(r"^{}\.teil-(\d+)-von-(\d+)\.gguf$", regex::escape(m.datei.trim_end_matches(".gguf")))).ok()?;
    for o in ordner {
        let Ok(eintraege) = std::fs::read_dir(o) else { continue };
        let mut saetze: BTreeMap<usize, BTreeMap<usize, PathBuf>> = BTreeMap::new();
        for e in eintraege.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(c) = muster.captures(&name) {
                let (Ok(nr), Ok(anzahl)) = (c[1].parse::<usize>(), c[2].parse::<usize>()) else { continue };
                if (1..=anzahl).contains(&nr) && e.path().is_file() {
                    saetze.entry(anzahl).or_default().insert(nr, e.path());
                }
            }
        }
        for (anzahl, teile) in saetze.into_iter().rev() {
            if teile.len() == anzahl {
                return Some(teile.into_values().collect());
            }
        }
    }
    None
}

pub fn datei_pruefen(pfad: &Path, m: &Beschreibung) -> Result<()> {
    use sha2::{Digest, Sha256};
    let mut d = std::fs::File::open(pfad)?;
    let mut h = Sha256::new();
    std::io::copy(&mut d, &mut h)?;
    let ist = hex::encode(h.finalize());
    if ist != m.sha256.to_lowercase() { bail!("Die Datei passt nicht zum Modell {}. Die Prüf-Summe ist falsch.", m.name) }
    Ok(())
}

/// Erst vollständig kopieren und prüfen, dann das installierte Modell ersetzen.
/// So bleiben Quelle und vorhandenes Modell auch bei einem fehlgeschlagenen Import erhalten.
pub fn datei_importieren(quelle: &Path, ziel: &Path, m: &Beschreibung) -> Result<()> {
    let quelle = quelle.canonicalize()?;
    if ziel.canonicalize().is_ok_and(|pfad| pfad == quelle) {
        return datei_pruefen(&quelle, m);
    }

    let ordner = ziel.parent().context("Der Modell-Ordner fehlt.")?;
    let mut tmp = tempfile::NamedTempFile::new_in(ordner)?;
    std::io::copy(&mut std::fs::File::open(quelle)?, tmp.as_file_mut())?;
    tmp.as_file().sync_all()?;
    datei_pruefen(tmp.path(), m)?;
    tmp.persist(ziel)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn abgebrochener_text_endet_am_satz() {
        assert_eq!(bis_satzende("Sprache ist wichtig.\nHeimat ist der Ort, wo man geboren"), "Sprache ist wichtig.");
        assert_eq!(bis_satzende("Er sagt: „Komm.“\nUnd dann"), "Er sagt: „Komm.“");
        assert_eq!(bis_satzende("ohne Ende"), "ohne Ende");
    }
    #[test] fn teile_werden_gefunden() {
        let m: Beschreibung = serde_json::from_value(json!({"id": "x", "name": "X", "hersteller": "", "lizenz": "", "datei": "X-Q4.gguf", "url": "", "sha256": "", "groesse": 1, "ram_gb": 1.0, "kontext": 1, "temperatur": 0.1})).unwrap();
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(teil_name(&m, 2, 2)), "b").unwrap();
        assert!(teile_finden(&[d.path().to_path_buf()], &m).is_none(), "ein Teil fehlt noch");
        std::fs::write(d.path().join(teil_name(&m, 1, 2)), "a").unwrap();
        let t = teile_finden(&[d.path().to_path_buf()], &m).unwrap();
        assert_eq!(t.iter().map(|p| p.file_name().unwrap().to_string_lossy().to_string()).collect::<Vec<_>>(), vec!["X-Q4.teil-1-von-2.gguf", "X-Q4.teil-2-von-2.gguf"]);
    }
    #[test] fn textarten_bekommen_eigene_vorlagen() {
        let ordner = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../inhalte/modell-basis");
        let v = vorlagen_laden(&ordner).unwrap();
        let letzter = |art: &str| nachrichten(&v, art, "Hallo.", &[], "").last().unwrap()["content"].as_str().unwrap().to_string();
        assert!(letzter("alltag").contains("Was muss der Leser tun"));
        assert!(letzter("geschichte").contains("Reihen-Folge"));
        assert!(letzter("gedicht").contains("Gedicht-Teil"));
        assert!(letzter("prosa").starts_with("Übersetze"));
        assert!(letzter("drama").contains("Theater-Stück"));
        // Gedichte bekommen nur Gedicht-Beispiele, Theater-Stücke nur Theater-Beispiele, die anderen Arten nur die übrigen.
        assert_eq!(nachrichten(&v, "alltag", "x", &[], "").len(), 1 + 2 * 2 + 1);
        assert_eq!(nachrichten(&v, "gedicht", "x", &[], "").len(), 1 + 2 * 2 + 1);
        assert_eq!(nachrichten(&v, "drama", "x", &[], "").len(), 1 + 1 * 2 + 1);
        // Der Hintergrund steht vor dem Auftrag.
        assert!(nachrichten(&v, "gedicht", "x", &[], "Hintergrund\n\n").last().unwrap()["content"].as_str().unwrap().starts_with("Hintergrund\n\nDas ist ein Teil"));
        // Ein altes Modell-Paket ohne die neuen Dateien nimmt die eingebauten Vorlagen.
        let alt = std::env::temp_dir().join(format!("ls-alt-vorlagen-{}", std::process::id()));
        std::fs::create_dir_all(alt.join("vorlagen")).unwrap();
        for n in ["system.md", "prosa.md", "gedicht.md", "reparatur.md", "glossar.md", "beispiele.json"] { std::fs::copy(ordner.join("vorlagen").join(n), alt.join("vorlagen").join(n)).unwrap(); }
        let alt_v = vorlagen_laden(&alt).unwrap();
        assert!(alt_v.alltag.contains("{{text}}") && alt_v.drama.contains("{{text}}") && alt_v.verstehen.contains("---"));
    }
    #[test] fn segmente_gedicht_und_prosa() {
        assert_eq!(segmente("a\nb\n\nc\nd", "gedicht"), vec!["a\nb", "c\nd"]);
        let lang = "Der Mann geht nach Hause und isst dort sein Brot. ".repeat(20);
        let s = segmente(&lang, "prosa");
        assert!(s.len() >= 3 && s.iter().all(|x| regeln::wortzahl(x) <= 70), "{s:?}");
    }
    #[test] fn segmente_kurze_absaetze_kommen_zum_nachbarn() {
        let brief = "Sehr geehrte Frau Muster,\n\nbezugnehmend auf Ihren Antrag vom 12. Oktober teilen wir Ihnen mit, dass noch Unterlagen fehlen. Bitte reichen Sie eine Kopie Ihres Mietvertrags ein.\n\nMit freundlichen Grüßen\nIhr Jobcenter";
        let s = segmente(brief, "prosa");
        assert_eq!(s.len(), 1, "{s:?}");
        assert!(s[0].starts_with("Sehr geehrte Frau Muster,\n\nbezugnehmend") && s[0].ends_with("\n\nMit freundlichen Grüßen Ihr Jobcenter"), "{s:?}");
        // Lange Absätze bleiben eigene Stücke.
        let lang = "Der Mann geht nach Hause und isst dort sein Brot. ".repeat(4);
        assert_eq!(segmente(&format!("{lang}\n\n{lang}"), "prosa").len(), 2);
    }
    #[test] fn aufraeumen_entfernt_beiwerk() {
        let a = aufraeumen("Hier ist die Übersetzung in Leichter Sprache:\n\n**Der Vater** reitet. Der Erl-König kommt.\n- Der Sohn hat „Angst“.");
        assert_eq!(a, "Der Vater reitet.\nDer Erl·könig kommt.\nDer Sohn hat Angst.");
        // Abgeschriebener Hintergrund fällt weg.
        assert_eq!(aufraeumen("Das ist Teil 2 von 3.\nDer ganze Text ist ein Theater-Stück.\nFaust sagt: Ich ehre sie."), "Faust sagt: Ich ehre sie.");
    }
    #[test] fn mediopunkt_laesst_abkuerzungen() {
        assert_eq!(mediopunkt("Die E-Mail vom EU-Land und der Nacht-Wind-Hauch"), "Die E-Mail vom EU-Land und der Nacht·wind·hauch");
    }
}
