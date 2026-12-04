//! Die eine Schnittstelle zwischen Oberfläche und Kern: `Kern::aufruf(name, argumente)`.
//! Die Tauri-App und der Entwicklungs-Server reichen Aufrufe nur durch. So verhält sich beides gleich.
use crate::{ablauf, inhalt, lizenz, modell, nutzer, paket, piper, regeln, speicher::{Speicher, APP_VERSION}, sprache};
use anyhow::{anyhow, bail, Context, Result};
use base64::Engine;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub const UPDATE_QUELLE: &str = "https://github.com/capitalpast/German-easy-Language/releases/download/pakete/index.json";

/// Ein Übersetzungs-Auftrag. `abbruch`: endet nach dem laufenden Stück. `verworfen`: Niemand sieht das Ergebnis
/// (die Seite wurde verlassen). Dann zählt der Auftrag nicht als kostenlose Übersetzung.
struct Lauf { stand: Arc<Mutex<ablauf::Auftrag>>, abbruch: Arc<AtomicBool>, verworfen: Arc<AtomicBool> }

/// Große Downloads (Sprach-Modell, Stimme, Paket): Kommen so lange keine Daten, bricht das Laden mit einer Meldung ab.
/// Ohne diese Grenze wartet die App bei einer abgerissenen Verbindung endlos. Ein neuer Versuch ginge dann erst nach einem Neustart.
pub const DOWNLOAD_STILLE: std::time::Duration = std::time::Duration::from_secs(60);
pub fn download(url: &str, stille: std::time::Duration) -> ureq::Request {
    ureq::AgentBuilder::new().timeout_read(stille).build().get(url)
}
/// Download ab Byte `ab` (Weiter-Laden nach einem Abbruch). Gibt die Antwort und die Stelle zurück, ab der sie wirklich liefert.
/// 0 heißt: von vorn, weil der Server kein Weiter-Laden kann oder die Stelle nicht passt.
pub fn download_ab(url: &str, ab: u64, stille: std::time::Duration) -> Result<(ureq::Response, u64), ureq::Error> {
    if ab == 0 { return Ok((download(url, stille).call()?, 0)) }
    match download(url, stille).set("Range", &format!("bytes={ab}-")).call() {
        Ok(r) if r.status() == 206 && r.header("Content-Range").is_some_and(|c| c.starts_with(&format!("bytes {ab}-"))) => Ok((r, ab)),
        Ok(r) if r.status() == 200 => Ok((r, 0)),
        // 416: Die Stelle liegt hinter dem Ende. Oder eine Antwort mit falscher Stelle. Dann von vorn.
        Ok(_) | Err(ureq::Error::Status(416, _)) => Ok((download(url, stille).call()?, 0)),
        Err(e) => Err(e),
    }
}
/// Öffnet die Quelle für ein Modell ab Byte `ab`. Gibt den Leser und die Stelle zurück, ab der er wirklich liest (0: von vorn).
type Oeffnen = Box<dyn FnOnce(u64) -> Result<(Box<dyn std::io::Read + Send>, u64)> + Send>;
/// Fehler beim Lesen eines Downloads, verständlich gesagt.
fn abgerissen(e: std::io::Error) -> anyhow::Error { anyhow!("Die Verbindung zum Internet ist abgerissen. Bitte versuchen Sie es noch einmal. ({e})") }

pub struct Kern {
    pub speicher: Speicher,
    /// Ordner mit den mitgelieferten Paketen (`pakete/*.lspaket`) und vielleicht `bin/llama-server`.
    pub ressourcen: PathBuf,
    server: Mutex<Option<modell::Server>>,
    laeufe: Mutex<HashMap<u64, Lauf>>,
    naechster: AtomicU64,
    laden: Arc<Mutex<Value>>,
    stimme_laden: Arc<Mutex<Value>>,
}

fn s<'a>(a: &'a Value, k: &str) -> Result<&'a str> { a[k].as_str().ok_or_else(|| anyhow!("Angabe fehlt: {k}")) }

fn glossar_paare(g: &Value) -> Vec<(String, String)> {
    g.as_array().map(|l| l.iter().filter_map(|e| {
        let (a, b) = (e["schwer"].as_str()?.trim(), e["leicht"].as_str()?.trim());
        if a.is_empty() || b.is_empty() { None } else { Some((a.to_string(), b.to_string())) }
    }).collect()).unwrap_or_default()
}

impl Kern {
    /// Öffnet den Datenordner. Beim ersten Start werden die mitgelieferten Pakete installiert.
    pub fn neu(daten: &Path, ressourcen: &Path, vertraut: Vec<paket::Vertraut>) -> Result<Arc<Kern>> {
        let speicher = Speicher::oeffnen(daten, vertraut)?;
        let k = Kern { speicher, ressourcen: ressourcen.to_path_buf(), server: Mutex::new(None), laeufe: Mutex::new(HashMap::new()),
            naechster: AtomicU64::new(1), laden: Arc::new(Mutex::new(json!({"zustand": "ruht"}))), stimme_laden: Arc::new(Mutex::new(json!({"zustand": "ruht"}))) };
        k.mitgeliefertes_installieren()?;
        Ok(Arc::new(k))
    }

    fn mitgeliefertes_installieren(&self) -> Result<()> {
        let Ok(liste) = std::fs::read_dir(self.ressourcen.join("pakete")) else { return Ok(()) };
        let mut dateien: Vec<PathBuf> = liste.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().map_or(false, |e| e == "lspaket")).collect();
        dateien.sort();
        for d in dateien {
            let a = self.speicher.aktuell()?;
            if !a.bestaetigt { break }
            let vorhanden = self.speicher.pakete(a.aktiv)?;
            let Some(m) = paket::manifest_lesen(&d).ok() else { continue };
            // Schon da in gleicher oder neuerer Version: nichts tun. Ältere Version: die mitgelieferte neuere installieren.
            let neuer = |v: &str| paket::version_zahlen(&m.version).ok() > paket::version_zahlen(v).ok();
            if vorhanden.iter().any(|p| p.name == m.name && !neuer(&p.version)) { continue }
            self.speicher.installieren(&d).with_context(|| format!("Mitgeliefertes Paket {}", d.display()))?;
            self.speicher.bestaetigen()?;
        }
        Ok(())
    }

    fn inhalt(&self) -> Result<Connection> {
        let p = self.speicher.inhalt_db()?.ok_or_else(|| anyhow!("Es sind noch keine Texte installiert."))?;
        Ok(Connection::open_with_flags(p, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?)
    }
    fn nutzer(&self) -> Result<Connection> { nutzer::oeffnen(&self.speicher.nutzer_db()) }

    fn einstellungen(&self) -> Result<Value> {
        let mut e = json!({"schrift": 100, "kontrast": "hell", "trennung": "bindestrich", "ansicht": "nebeneinander", "tempo": 1.0,
            "zeilenabstand": 1.5, "modell": "", "stimme": "", "vorleseart": "sachlich", "rolle": "", "update_quelle": UPDATE_QUELLE, "sprache": "de-LS", "warnung_gelesen": false});
        if let Value::Object(g) = nutzer::einstellungen(&self.nutzer()?)? { for (k, v) in g { e[k] = v; } }
        Ok(e)
    }

    fn lizenz_datei(&self) -> PathBuf { self.speicher.wurzel.join("lizenz.txt") }
    /// Die gespeicherte Lizenz, wenn sie gültig ist.
    fn lizenz(&self) -> Option<lizenz::Lizenz> {
        let text = std::fs::read_to_string(self.lizenz_datei()).ok()?;
        lizenz::pruefen(&text, lizenz::oeffentlicher_schluessel(), &lizenz::gesperrte_nummern()).ok()
    }
    fn lizenz_stand(&self) -> Value {
        match self.lizenz() { Some(l) => json!({"aktiv": l.bibliothek(), "nr": l.nr}), None => json!({"aktiv": false}) }
    }
    /// Kostenlose Übersetzungen ohne Lizenz. Mit Lizenz gibt es keine Grenze.
    pub const FREIE_UEBERSETZUNGEN: i64 = 10;
    fn uebersetzungen(&self) -> Result<Value> {
        let genutzt = nutzer::zaehler(&self.nutzer()?, "uebersetzungen")?.unwrap_or(Self::FREIE_UEBERSETZUNGEN);
        let unbegrenzt = self.bibliothek_frei();
        Ok(json!({"grenze": Self::FREIE_UEBERSETZUNGEN, "genutzt": genutzt, "rest": (Self::FREIE_UEBERSETZUNGEN - genutzt).max(0), "unbegrenzt": unbegrenzt}))
    }
    fn uebersetzung_zaehlen(&self) -> Result<()> {
        let db = self.nutzer()?;
        let n = nutzer::zaehler(&db, "uebersetzungen")?.unwrap_or(Self::FREIE_UEBERSETZUNGEN);
        nutzer::zaehler_setzen(&db, "uebersetzungen", n + 1)
    }
    fn bibliothek_frei(&self) -> bool { self.lizenz().map_or(false, |l| l.bibliothek()) }
    /// Ohne Lizenz zeigt ein gesperrter Text nur den ersten Abschnitt als Probe.
    fn gesperrt(&self, w: &Value) -> bool { w["zugang"].as_str() == Some("lizenz") && !self.bibliothek_frei() }

    fn modell_ordner(&self) -> Result<PathBuf> {
        self.speicher.paket_ordner("modell")?.pop().ok_or_else(|| anyhow!("Es ist kein Modell-Paket installiert."))
    }
    fn gguf_pfad(&self, m: &modell::Beschreibung) -> PathBuf { self.speicher.wurzel.join("modelle").join(&m.datei) }
    fn programm(&self) -> Option<PathBuf> { modell::server_programm(&[self.ressourcen.clone(), self.speicher.wurzel.clone()]) }

    fn modelle(&self) -> Result<Value> {
        let liste = modell::beschreibungen(&self.modell_ordner()?)?;
        let gewaehlt = self.gewaehltes_modell(&liste).map(|m| m.id.clone()).unwrap_or_default();
        let l: Vec<Value> = liste.iter().map(|m| { let mut v = serde_json::to_value(m).unwrap(); v["vorhanden"] = json!(self.gguf_pfad(m).is_file()); v }).collect();
        Ok(json!({"modelle": l, "gewaehlt": gewaehlt, "programm": self.programm().is_some(), "ordner": self.speicher.wurzel.join("modelle"), "laden": *self.laden.lock().unwrap()}))
    }

    /// Das eingestellte Modell. Ohne Einstellung: das empfohlene, wenn es da ist, sonst irgendeins, das da ist.
    fn gewaehltes_modell<'a>(&self, liste: &'a [modell::Beschreibung]) -> Option<&'a modell::Beschreibung> {
        let id = self.einstellungen().ok().and_then(|e| e["modell"].as_str().map(str::to_string)).unwrap_or_default();
        liste.iter().find(|m| m.id == id)
            .or_else(|| liste.iter().find(|m| m.empfohlen && self.gguf_pfad(m).is_file()))
            .or_else(|| liste.iter().find(|m| self.gguf_pfad(m).is_file()))
            .or_else(|| liste.iter().find(|m| m.empfohlen)).or(liste.first())
    }

    fn uebersetzen_start(self: &Arc<Self>, a: &Value) -> Result<Value> {
        let text = s(a, "text")?.trim().to_string();
        if text.is_empty() { bail!("Bitte schreiben Sie zuerst einen Text.") }
        // Ein abgebrochener Auftrag sperrt nicht: Er endet nach dem laufenden Stück, der neue wartet so lange auf das Sprach-Modell.
        if self.laeufe.lock().unwrap().values().any(|l| !l.abbruch.load(Ordering::Relaxed) && l.stand.lock().unwrap().zustand == "laeuft") { bail!("Das Programm übersetzt gerade einen anderen Text.") }
        let stand_frei = self.uebersetzungen()?;
        if !stand_frei["unbegrenzt"].as_bool().unwrap_or(false) && stand_frei["rest"].as_i64().unwrap_or(0) <= 0 {
            bail!("Ihre {} kostenlosen Übersetzungen sind aufgebraucht. Mit einem Lizenz-Schlüssel übersetzen Sie so viel Sie wollen.", Self::FREIE_UEBERSETZUNGEN)
        }
        let textsorte = a["textsorte"].as_str().unwrap_or("prosa").to_string();
        let glossar = glossar_paare(&a["glossar"]);
        let ordner = self.modell_ordner()?;
        let liste = modell::beschreibungen(&ordner)?;
        let m = self.gewaehltes_modell(&liste).ok_or_else(|| anyhow!("Es ist kein Sprach-Modell beschrieben."))?.clone();
        let gguf = self.gguf_pfad(&m);
        if !gguf.is_file() { bail!("Das Sprach-Modell {} ist noch nicht auf diesem Computer.", m.name) }
        let programm = self.programm().ok_or_else(|| anyhow!("Das Programm llama-server fehlt."))?;
        let vorlagen = modell::vorlagen_laden(&ordner)?;
        let id = self.naechster.fetch_add(1, Ordering::Relaxed);
        let plan = ablauf::planen(&text, &textsorte);
        let stand = Arc::new(Mutex::new(ablauf::Auftrag { zustand: "laeuft".into(), schritt: "vorbereiten".into(), gesamt: plan.teile.len(), modell: m.id.clone(),
            art: plan.art, warnungen: plan.warnungen, ..Default::default() }));
        let (abbruch, verworfen) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        self.laeufe.lock().unwrap().insert(id, Lauf { stand: stand.clone(), abbruch: abbruch.clone(), verworfen: verworfen.clone() });
        let kern = self.clone();
        std::thread::spawn(move || {
            let mut platz = kern.server.lock().unwrap();
            // Schon abgebrochen, während ein anderer Auftrag das Modell hatte? Dann gar nicht erst anfangen.
            if abbruch.load(Ordering::Relaxed) { stand.lock().unwrap().zustand = "abgebrochen".into(); return }
            if platz.as_ref().map_or(true, |sv| sv.modell.id != m.id) {
                *platz = None; // altes Modell beenden, bevor das neue Speicher belegt
                let kerne = std::thread::available_parallelism().map_or(4, |n| n.get());
                let faeden = (if kerne > 4 { kerne / 2 } else { kerne }).min(8); // mehr Fäden als echte Kerne bremsen llama.cpp stark
                match modell::Server::starten(&programm, &gguf, &m, faeden) {
                    Ok(sv) => *platz = Some(sv),
                    Err(e) => { let mut st = stand.lock().unwrap(); st.zustand = "fehler".into(); st.fehler = format!("{e:#}"); return }
                }
            }
            let ende = ablauf::text_uebersetzen(platz.as_ref().unwrap(), &vorlagen, &textsorte, &text, &glossar, &abbruch, |z| *stand.lock().unwrap() = z.clone());
            if ende.zustand == "fehler" { *platz = None }
            // Gezählt wird jede Übersetzung mit Ergebnis. Auch abgebrochene, wenn schon ein Teil fertig ist.
            // Verworfene Aufträge zählen nicht: Die Seite wurde verlassen, niemand sieht das Ergebnis.
            if ende.fertig > 0 && !verworfen.load(Ordering::Relaxed) { let _ = kern.uebersetzung_zaehlen(); }
        });
        Ok(json!({"auftrag": id}))
    }

    fn modell_laden(self: &Arc<Self>, a: &Value) -> Result<Value> {
        let liste = modell::beschreibungen(&self.modell_ordner()?)?;
        let m = liste.iter().find(|m| m.id == a["id"].as_str().unwrap_or("")).ok_or_else(|| anyhow!("Dieses Modell gibt es nicht."))?.clone();
        let url = m.url.clone();
        self.einbauen(m, "internet", Box::new(move |ab| {
            let (antwort, ab) = download_ab(&url, ab, DOWNLOAD_STILLE).map_err(|e| anyhow!("Das Laden klappt nicht: {e}"))?;
            Ok((Box::new(antwort.into_reader()) as Box<dyn std::io::Read + Send>, ab))
        }))
    }

    /// Ordner, in denen die App nach Modell-Teilen sucht: Downloads, Schreibtisch und der Ordner der App.
    fn such_ordner(&self) -> Vec<PathBuf> {
        let mut v = vec![];
        if let Some(heim) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from) {
            v.push(heim.join("Downloads")); v.push(heim.join("Desktop")); v.push(heim.join("Schreibtisch"));
        }
        if let Some(o) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) { v.push(o) }
        v
    }

    /// Ein Modell, das noch fehlt, dessen Teile aber schon heruntergeladen sind.
    fn modell_teile(&self, ordner: &[PathBuf]) -> Result<Option<(modell::Beschreibung, Vec<PathBuf>)>> {
        let liste = modell::beschreibungen(&self.modell_ordner()?)?;
        let gewaehlt = self.gewaehltes_modell(&liste).map(|m| m.id.clone());
        let mut fehlend: Vec<&modell::Beschreibung> = liste.iter().filter(|m| !self.gguf_pfad(m).is_file()).collect();
        fehlend.sort_by_key(|m| Some(&m.id) != gewaehlt.as_ref()); // das gewählte Modell zuerst
        Ok(fehlend.into_iter().find_map(|m| modell::teile_finden(ordner, m).map(|t| (m.clone(), t))))
    }

    fn teile_einbauen(self: &Arc<Self>, m: modell::Beschreibung, teile: Vec<PathBuf>) -> Result<Value> {
        let id = m.id.clone();
        self.einbauen(m, "teile", Box::new(move |_| {
            let mut r: Box<dyn std::io::Read + Send> = Box::new(std::io::empty());
            for t in &teile { r = Box::new(std::io::Read::chain(r, std::fs::File::open(t).with_context(|| format!("Die Datei {} lässt sich nicht öffnen.", t.display()))?)) }
            Ok((r, 0))
        }))?;
        Ok(json!({"ok": true, "id": id}))
    }

    /// Schreibt ein Modell im Hintergrund in den Modell-Ordner: aus dem Internet oder aus Teilen. Danach wird die Prüf-Summe geprüft.
    /// Aus dem Internet: Reißt die Verbindung ab, bleibt die halbe Datei liegen. Beim nächsten Versuch lädt die App dort weiter.
    /// Nur wenn die Prüf-Summe falsch ist, ist die halbe Datei weg. Dann beginnt der nächste Versuch von vorn.
    fn einbauen(self: &Arc<Self>, m: modell::Beschreibung, quelle: &str, oeffnen: Oeffnen) -> Result<Value> {
        if matches!(self.laden.lock().unwrap()["zustand"].as_str(), Some("laeuft") | Some("pruefen")) { bail!("Es wird schon ein Modell geladen.") }
        let (kern, ziel, internet) = (self.clone(), self.gguf_pfad(&m), quelle == "internet");
        let teil = ziel.with_extension("teil");
        let da = if internet { std::fs::metadata(&teil).map_or(0, |d| d.len()) } else { 0 };
        *self.laden.lock().unwrap() = json!({"zustand": "laeuft", "id": m.id, "quelle": quelle, "geladen": da, "gesamt": m.groesse});
        std::thread::spawn(move || {
            let mut pruefung_falsch = false;
            let ergebnis = (|| -> Result<()> {
                if let Some(o) = ziel.parent() { std::fs::create_dir_all(o)? }
                // Schon ganz da (zum Beispiel: Abbruch beim Prüfen)? Dann nur noch prüfen.
                let (mut ein, ab) = if m.groesse > 0 && da >= m.groesse { (Box::new(std::io::empty()) as Box<dyn std::io::Read + Send>, da) } else { oeffnen(da)? };
                let mut aus = std::fs::OpenOptions::new().create(true).write(true).truncate(ab == 0).open(&teil)?;
                aus.set_len(ab)?;
                std::io::Seek::seek(&mut aus, std::io::SeekFrom::Start(ab))?;
                let mut puffer = vec![0u8; 1 << 20];
                let mut summe = ab;
                kern.laden.lock().unwrap()["geladen"] = json!(summe);
                loop {
                    let n = std::io::Read::read(&mut ein, &mut puffer).map_err(|e| if internet { anyhow!("Die Verbindung zum Internet ist abgerissen. Bitte versuchen Sie es noch einmal. Die App lädt dann dort weiter, wo sie aufgehört hat. ({e})") } else { e.into() })?;
                    if n == 0 { break }
                    std::io::Write::write_all(&mut aus, &puffer[..n])?;
                    summe += n as u64;
                    kern.laden.lock().unwrap()["geladen"] = json!(summe);
                }
                drop(aus);
                kern.laden.lock().unwrap()["zustand"] = json!("pruefen");
                if let Err(e) = modell::datei_pruefen(&teil, &m) { pruefung_falsch = true; return Err(e) }
                std::fs::rename(&teil, &ziel)?;
                Ok(())
            })();
            if ergebnis.is_err() && (!internet || pruefung_falsch) { let _ = std::fs::remove_file(&teil); }
            *kern.laden.lock().unwrap() = match ergebnis { Ok(()) => json!({"zustand": "fertig", "id": m.id}), Err(e) => json!({"zustand": "fehler", "id": m.id, "fehler": format!("{e:#}")}) };
        });
        Ok(json!({"ok": true}))
    }

    fn stimmen_ordner(&self) -> PathBuf { self.speicher.wurzel.join("stimmen") }
    fn piper_programm(&self) -> Option<PathBuf> { piper::programm(&[self.ressourcen.clone(), self.speicher.wurzel.clone()]) }

    fn stimmen(&self) -> Value {
        let o = self.stimmen_ordner();
        let l: Vec<Value> = piper::STIMMEN.iter().map(|s| { let mut v = serde_json::to_value(s).unwrap(); v["vorhanden"] = json!(s.vorhanden(&o)); v }).collect();
        json!({"stimmen": l, "programm": self.piper_programm().is_some(), "laden": *self.stimme_laden.lock().unwrap()})
    }

    /// Lädt eine Stimme im Hintergrund. Den Stand liefert `stimmen` unter `laden`.
    fn stimme_laden(self: &Arc<Self>, id: &str) -> Result<Value> {
        let s = *piper::finden(id)?;
        if matches!(self.stimme_laden.lock().unwrap()["zustand"].as_str(), Some("laeuft") | Some("pruefen")) { bail!("Es wird schon eine Stimme geladen.") }
        *self.stimme_laden.lock().unwrap() = json!({"zustand": "laeuft", "id": s.id, "geladen": 0, "gesamt": s.groesse});
        let (kern, ordner) = (self.clone(), self.stimmen_ordner());
        std::thread::spawn(move || {
            let teile = [(s.url_json(), s.datei_json(&ordner), s.sha_json), (s.url_onnx(), s.datei(&ordner), s.sha_onnx)];
            let ergebnis = (|| -> Result<()> {
                std::fs::create_dir_all(&ordner)?;
                for (url, ziel, sha) in &teile {
                    let teil = ziel.with_extension("teil");
                    let r = (|| -> Result<()> {
                        let antwort = download(url, DOWNLOAD_STILLE).call().map_err(|e| anyhow!("Die Stimme lässt sich nicht laden. Sind Sie mit dem Internet verbunden? ({e})"))?;
                        let mut ein = std::io::Read::take(antwort.into_reader(), 300 << 20);
                        let mut aus = std::fs::File::create(&teil)?;
                        let mut puffer = vec![0u8; 1 << 20];
                        let start = kern.stimme_laden.lock().unwrap()["geladen"].as_u64().unwrap_or(0);
                        let mut summe = 0u64;
                        loop {
                            let n = std::io::Read::read(&mut ein, &mut puffer).map_err(abgerissen)?;
                            if n == 0 { break }
                            std::io::Write::write_all(&mut aus, &puffer[..n])?;
                            summe += n as u64;
                            kern.stimme_laden.lock().unwrap()["geladen"] = json!(start + summe);
                        }
                        drop(aus);
                        kern.stimme_laden.lock().unwrap()["zustand"] = json!("pruefen");
                        if piper::sha256(&teil)? != *sha { bail!("Die Datei passt nicht zur Stimme {}. Die Prüf-Summe ist falsch.", s.name) }
                        kern.stimme_laden.lock().unwrap()["zustand"] = json!("laeuft");
                        std::fs::rename(&teil, ziel)?;
                        Ok(())
                    })();
                    if r.is_err() { let _ = std::fs::remove_file(&teil); }
                    r?;
                }
                Ok(())
            })();
            if ergebnis.is_err() { for (_, z, _) in &teile { let _ = std::fs::remove_file(z); } }
            *kern.stimme_laden.lock().unwrap() = match ergebnis { Ok(()) => json!({"zustand": "fertig", "id": s.id}), Err(e) => json!({"zustand": "fehler", "id": s.id, "fehler": format!("{e:#}")}) };
        });
        Ok(json!({"ok": true}))
    }

    fn piper_sprich(&self, a: &Value) -> Result<Value> {
        let st = piper::finden(s(a, "stimme")?)?;
        let o = self.stimmen_ordner();
        if !st.vorhanden(&o) { bail!("Die Stimme {} ist noch nicht geladen.", st.name) }
        let p = self.piper_programm().ok_or_else(|| anyhow!("Das Programm für die Stimmen fehlt. Bitte installieren Sie die App neu."))?;
        let wav = piper::sprich_wav(&p, &st.datei(&o), &o.join("arbeit"), s(a, "text")?, a["tempo"].as_f64().unwrap_or(1.0))?;
        Ok(json!({"wav": base64::engine::general_purpose::STANDARD.encode(wav)}))
    }

    fn update_stand(&self) -> Result<Value> {
        let a = self.speicher.aktuell()?;
        let konflikte = match self.inhalt() { Ok(db) => nutzer::konflikte(&self.nutzer()?, &db)?, Err(_) => vec![] };
        Ok(json!({"pakete": self.speicher.pakete(a.aktiv)?, "offen": !a.bestaetigt,
            "vorher": match a.vorher { Some(n) => json!(self.speicher.pakete(n)?), None => Value::Null }, "konflikte": konflikte, "app_version": APP_VERSION}))
    }

    fn installieren(&self, zip: &Path) -> Result<Value> {
        // Ein Bezahl-Paket ist verschlüsselt. Mit gültiger Lizenz wird es entschlüsselt und dann wie jedes Paket geprüft.
        let daten = std::fs::read(zip).context("Die Paket-Datei lässt sich nicht öffnen")?;
        let entschluesselt = if lizenz::ist_verschluesselt(&daten) {
            let l = self.lizenz().ok_or_else(|| anyhow!("Das ist ein Paket aus der Bezahl-Bibliothek. Bitte geben Sie zuerst Ihren Lizenz-Schlüssel ein."))?;
            let tmp = self.speicher.wurzel.join(format!("entschluesselt-{}.lspaket", std::process::id()));
            std::fs::write(&tmp, lizenz::entschluesseln(&daten, &l.inhalt)?)?;
            Some(tmp)
        } else { None };
        let r = self.speicher.installieren(entschluesselt.as_deref().unwrap_or(zip));
        if let Some(t) = &entschluesselt { let _ = std::fs::remove_file(t); }
        let bericht = r?;
        let mut v = serde_json::to_value(&bericht)?;
        v["stand"] = self.update_stand()?;
        Ok(v)
    }

    /// Liest das Verzeichnis der Update-Quelle: `{"pakete":[{"name","version","typ","url","beschreibung"}]}`.
    fn update_suchen(&self) -> Result<Vec<Value>> {
        let mut quelle = self.einstellungen()?["update_quelle"].as_str().unwrap_or(UPDATE_QUELLE).to_string();
        if quelle.contains("/releases/latest/download/") { quelle = UPDATE_QUELLE.to_string() } // alte Adresse aus Version 0.1.0
        let verzeichnis: Value = ureq::get(&quelle).timeout(std::time::Duration::from_secs(20)).call()
            .map_err(|e| anyhow!("Die Update-Quelle ist nicht erreichbar. Sind Sie mit dem Internet verbunden? ({e})"))?.into_json()?;
        let da = self.speicher.pakete(self.speicher.aktuell()?.aktiv)?;
        let mut aus = vec![];
        for p in verzeichnis["pakete"].as_array().cloned().unwrap_or_default() {
            let (Some(name), Some(version), Some(url)) = (p["name"].as_str(), p["version"].as_str(), p["url"].as_str()) else { continue };
            let Ok(neu) = paket::version_zahlen(version) else { continue };
            let alt = da.iter().find(|x| x.name == name);
            if alt.map_or(true, |x| paket::version_zahlen(&x.version).map_or(true, |v| v < neu)) {
                // Relative Adressen gelten ab dem Ort des Verzeichnisses.
                let voll = if url.contains("://") { url.to_string() } else { format!("{}/{}", quelle.rsplit_once('/').map_or("", |x| x.0), url) };
                aus.push(json!({"name": name, "version": version, "typ": p["typ"], "beschreibung": p["beschreibung"], "url": voll, "installiert": alt.map(|x| x.version.clone())}));
            }
        }
        Ok(aus)
    }

    fn update_laden(&self, name: &str) -> Result<Value> {
        let p = self.update_suchen()?.into_iter().find(|p| p["name"] == name).ok_or_else(|| anyhow!("Für {name} gibt es kein neues Paket."))?;
        let tmp = self.speicher.wurzel.join(format!("download-{}.lspaket", std::process::id()));
        let ergebnis = (|| -> Result<Value> {
            let antwort = download(p["url"].as_str().unwrap_or_default(), DOWNLOAD_STILLE).call().map_err(|e| anyhow!("Das Laden klappt nicht: {e}"))?;
            let mut aus = std::fs::File::create(&tmp)?;
            let mut ein = std::io::Read::take(antwort.into_reader(), 500 << 20);
            let mut puffer = vec![0u8; 1 << 16];
            loop {
                let n = std::io::Read::read(&mut ein, &mut puffer).map_err(abgerissen)?;
                if n == 0 { break }
                std::io::Write::write_all(&mut aus, &puffer[..n])?;
            }
            drop(aus);
            self.installieren(&tmp) // Signatur und Prüfsummen werden wie beim Import von einer Datei geprüft
        })();
        let _ = std::fs::remove_file(&tmp);
        ergebnis
    }

    pub fn aufruf(self: &Arc<Self>, name: &str, a: &Value) -> Result<Value> {
        Ok(match name {
            "start" => json!({"app_version": APP_VERSION, "einstellungen": self.einstellungen()?, "update": self.update_stand()?,
                "hat_inhalt": self.speicher.inhalt_db()?.is_some(), "vorlesen": sprache::verfuegbar(), "lizenz": self.lizenz_stand(),
                "uebersetzungen": self.uebersetzungen()?, "stimmen": self.stimmen()}),
            "bibliothek" => {
                let mut liste = inhalt::bibliothek(&self.inhalt()?, a["sortierung"].as_str().unwrap_or("titel"))?;
                for w in &mut liste { w["gesperrt"] = json!(self.gesperrt(w)) }
                json!(liste)
            }
            "werk" => {
                let id = s(a, "id")?;
                let mut w = inhalt::werk(&self.inhalt()?, id)?;
                let gesperrt = self.gesperrt(&w);
                w["gesperrt"] = json!(gesperrt);
                if gesperrt {
                    // Probe: der erste echte Abschnitt (erste Strophe oder erster Absatz).
                    // Ein Vorspann davor (Motto, Widmung …) bleibt dabei. Erklärungen und Wörter gibt es mit der Lizenz.
                    if let Some(l) = w["abschnitte"].as_array_mut() { let n = inhalt::probe_laenge(l); l.truncate(n) }
                    w["beigaben"] = json!({});
                    w["woerter"] = json!([]);
                }
                let eigene: HashMap<String, String> = nutzer::aenderungen(&self.nutzer()?, id)?.into_iter().map(|(ab, t, _)| (ab, t)).collect();
                for ab in w["abschnitte"].as_array_mut().unwrap() {
                    let eigen = eigene.get(ab["id"].as_str().unwrap_or(""));
                    ab["leicht_paket"] = ab["leicht"].clone();
                    ab["eigen"] = json!(eigen.is_some());
                    if let Some(t) = eigen { ab["leicht"] = json!(t) }
                }
                w
            }
            "suche" => {
                // Gesperrte Texte findet die Suche nur über den Titel. So verrät sie keine Stellen aus der Bezahl-Bibliothek.
                let db = self.inhalt()?;
                let gesperrt: Vec<String> = inhalt::bibliothek(&db, "titel")?.into_iter().filter(|w| self.gesperrt(w)).filter_map(|w| w["id"].as_str().map(str::to_string)).collect();
                json!(inhalt::suche(&db, s(a, "anfrage")?)?.into_iter().filter(|t| t["art"] == "titel" || !gesperrt.iter().any(|g| t["werk"] == g.as_str())).collect::<Vec<_>>())
            }
            "abschnitt_speichern" => {
                let (werk, ab, text) = (s(a, "werk")?, s(a, "abschnitt")?, s(a, "text")?.trim());
                let basis = inhalt::abschnitt_text(&self.inhalt()?, werk, ab)?.ok_or_else(|| anyhow!("Diesen Abschnitt gibt es nicht."))?;
                let db = self.nutzer()?;
                if text.is_empty() || text == basis.trim() { nutzer::aenderung_loeschen(&db, werk, ab)? } else { nutzer::aenderung_speichern(&db, werk, ab, text, &basis)? }
                json!({"ok": true})
            }
            "lizenz" => self.lizenz_stand(),
            "uebersetzungen" => self.uebersetzungen()?,
            "lizenz_eingeben" => {
                let text = s(a, "schluessel")?;
                let l = lizenz::pruefen(text, lizenz::oeffentlicher_schluessel(), &lizenz::gesperrte_nummern())?;
                if !l.bibliothek() { bail!("Dieser Lizenz-Schlüssel schaltet die Bibliothek nicht frei.") }
                std::fs::write(self.lizenz_datei(), text.trim())?;
                self.lizenz_stand()
            }
            "lizenz_entfernen" => { let _ = std::fs::remove_file(self.lizenz_datei()); self.lizenz_stand() }
            "abschnitt_zuruecksetzen" => { nutzer::aenderung_loeschen(&self.nutzer()?, s(a, "werk")?, s(a, "abschnitt")?)?; json!({"ok": true}) }
            "einstellungen" => self.einstellungen()?,
            "einstellungen_speichern" => { nutzer::einstellungen_speichern(&self.nutzer()?, &a["werte"])?; self.einstellungen()? }
            "eigene_liste" => json!(nutzer::eigene_liste(&self.nutzer()?)?),
            "eigener_text" => nutzer::eigener_text(&self.nutzer()?, a["id"].as_i64().ok_or_else(|| anyhow!("Angabe fehlt: id"))?)?,
            "eigener_speichern" => json!({"id": nutzer::eigener_speichern(&self.nutzer()?, &a["text"])?}),
            "eigener_loeschen" => { nutzer::eigener_loeschen(&self.nutzer()?, a["id"].as_i64().ok_or_else(|| anyhow!("Angabe fehlt: id"))?)?; json!({"ok": true}) }
            "regeln_pruefen" => serde_json::to_value(regeln::pruefen(s(a, "text")?, &glossar_paare(&a["glossar"])))?,
            "schwere_woerter" => json!(regeln::schwere_woerter(s(a, "text")?)),
            "modelle" => self.modelle()?,
            "modell_laden" => self.modell_laden(a)?,
            "modell_teile" => match self.modell_teile(&self.such_ordner())? {
                Some((m, teile)) => json!({"id": m.id, "name": m.name, "teile": teile.len(), "ordner": teile[0].parent()}),
                None => json!({"id": null}),
            },
            "modell_teile_einbauen" => match self.modell_teile(&self.such_ordner())? {
                Some((m, teile)) => self.teile_einbauen(m, teile)?,
                None => bail!("Die Teile des Sprach-Modells sind nicht da. Bitte laden Sie alle Teile herunter."),
            },
            "modell_importieren" => {
                let liste = modell::beschreibungen(&self.modell_ordner()?)?;
                let pfad = Path::new(s(a, "pfad")?);
                // Ein Teil gewählt? Dann alle Teile aus diesem Ordner zusammensetzen.
                if pfad.file_name().map_or(false, |n| n.to_string_lossy().contains(".teil-")) {
                    let ordner = vec![pfad.parent().map(Path::to_path_buf).unwrap_or_default()];
                    return match self.modell_teile(&ordner)? {
                        Some((m, teile)) => self.teile_einbauen(m, teile),
                        None => bail!("Es fehlen Teile des Sprach-Modells. Bitte legen Sie alle Teile in denselben Ordner."),
                    };
                }
                let dateiname = pfad.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let m = liste.iter().find(|m| Some(m.id.as_str()) == a["id"].as_str()).or_else(|| liste.iter().find(|m| m.datei == dateiname))
                    .ok_or_else(|| anyhow!("Die Datei {dateiname} gehört zu keinem bekannten Modell."))?;
                modell::datei_importieren(pfad, &self.gguf_pfad(m), m)?;
                json!({"id": m.id})
            }
            "modell_entladen" => { *self.server.lock().unwrap() = None; json!({"ok": true}) }
            "uebersetzen_start" => self.uebersetzen_start(a)?,
            "uebersetzen_stand" => {
                let l = self.laeufe.lock().unwrap();
                let lauf = l.get(&a["auftrag"].as_u64().unwrap_or(0)).ok_or_else(|| anyhow!("Diesen Auftrag gibt es nicht."))?;
                let v = serde_json::to_value(&*lauf.stand.lock().unwrap())?; v
            }
            "uebersetzen_abbrechen" => {
                if let Some(l) = self.laeufe.lock().unwrap().get(&a["auftrag"].as_u64().unwrap_or(0)) {
                    if a["verwerfen"].as_bool() == Some(true) { l.verworfen.store(true, Ordering::Relaxed) }
                    l.abbruch.store(true, Ordering::Relaxed)
                }
                json!({"ok": true})
            }
            "paket_installieren" => self.installieren(Path::new(s(a, "pfad")?))?,
            "paket_installieren_daten" => {
                let daten = base64::engine::general_purpose::STANDARD.decode(s(a, "base64")?).context("Die Datei ist beschädigt.")?;
                let tmp = self.speicher.wurzel.join(format!("import-{}.lspaket", std::process::id()));
                std::fs::write(&tmp, daten)?;
                let r = self.installieren(&tmp);
                let _ = std::fs::remove_file(&tmp);
                r?
            }
            "datei_text" | "pdf_text" => {
                let daten = base64::engine::general_purpose::STANDARD.decode(s(a, "base64")?).context("Die Datei ist beschädigt.")?;
                json!({"text": crate::dokument::text_aus_datei(a["name"].as_str().unwrap_or("datei.pdf"), &daten)?})
            }
            // Ergebnis als PDF oder OpenDocument. Mit „pfad“ schreibt der Kern die Datei dorthin, sonst kommt sie als base64 zurück.
            "dokument_bauen" => {
                let (titel, leicht, original, hinweis) = (s(a, "titel")?, s(a, "leicht")?, a["original"].as_str().unwrap_or(""), a["hinweis"].as_str().unwrap_or(""));
                let daten = match s(a, "art")? {
                    "pdf" => crate::ausgabe::pdf(titel, leicht, original, hinweis),
                    "odt" => crate::ausgabe::odt(titel, leicht, original, hinweis)?,
                    x => bail!("Unbekannte Art: {x}"),
                };
                match a["pfad"].as_str() {
                    Some(p) if !p.is_empty() => { std::fs::write(p, &daten).with_context(|| format!("Die Datei kann nicht gespeichert werden: {p}"))?; json!({"pfad": p}) }
                    _ => json!({"base64": base64::engine::general_purpose::STANDARD.encode(&daten)}),
                }
            }
            "update_stand" => self.update_stand()?,
            "update_bestaetigen" => { self.speicher.bestaetigen()?; self.update_stand()? }
            "update_zurueck" => { self.speicher.zuruecknehmen()?; self.update_stand()? }
            "konflikt_loesen" => { nutzer::konflikt_loesen(&self.nutzer()?, &self.inhalt()?, s(a, "werk")?, s(a, "abschnitt")?, s(a, "wahl")?)?; self.update_stand()? }
            "update_suchen" => json!(self.update_suchen()?),
            "update_laden" => self.update_laden(s(a, "name")?)?,
            "sprich" => json!({"fertig": sprache::sprechen(s(a, "text")?, a["tempo"].as_f64().unwrap_or(1.0))?}),
            "sprich_stopp" => { sprache::stopp(); json!({"ok": true}) }
            "stimmen" => self.stimmen(),
            "stimme_laden" => self.stimme_laden(s(a, "id")?)?,
            "stimme_entfernen" => {
                let st = piper::finden(s(a, "id")?)?;
                let o = self.stimmen_ordner();
                for d in [st.datei(&o), st.datei_json(&o)] { if d.is_file() { std::fs::remove_file(d)? } }
                self.stimmen()
            }
            "piper_sprich" => self.piper_sprich(a)?,
            _ => bail!("Unbekannter Aufruf: {name}"),
        })
    }
}
