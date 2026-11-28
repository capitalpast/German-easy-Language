//! Tests für Paketprüfung, Datenimport, Update, Rückgängig und Konflikte.
//! Jeder Test arbeitet in einem eigenen leeren Ordner mit einem frisch erzeugten Schlüssel.
use base64::Engine;
use ed25519_dalek::Signer;
use kern::api::Kern;
use kern::paket::{self, Vertraut};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct Welt { _tmp: tempfile::TempDir, wurzel: PathBuf, privat: String, vertraut: Vec<Vertraut> }

fn kopiere(von: &Path, nach: &Path) {
    std::fs::create_dir_all(nach).unwrap();
    for e in std::fs::read_dir(von).unwrap() {
        let e = e.unwrap();
        if e.path().is_dir() { kopiere(&e.path(), &nach.join(e.file_name())) } else { std::fs::copy(e.path(), nach.join(e.file_name())).unwrap(); }
    }
}

impl Welt {
    fn neu() -> Welt {
        let tmp = tempfile::tempdir().unwrap();
        let (privat, oeffentlich) = paket::schluessel_erzeugen();
        let wurzel = tmp.path().to_path_buf();
        // Quelle: der Erlkönig aus dem echten Basis-Paket.
        let echt = Path::new(env!("CARGO_MANIFEST_DIR")).join("../inhalte/klassiker-basis");
        std::fs::create_dir_all(wurzel.join("quelle/werke")).unwrap();
        std::fs::copy(echt.join("autoren.json"), wurzel.join("quelle/autoren.json")).unwrap();
        kopiere(&echt.join("werke/goethe-erlkoenig"), &wurzel.join("quelle/werke/goethe-erlkoenig"));
        Welt { _tmp: tmp, wurzel, privat, vertraut: vec![Vertraut { id: "test".into(), oeffentlich }] }
    }
    fn quelle(&self) -> PathBuf { self.wurzel.join("quelle") }
    fn ersetze(&self, datei: &str, alt: &str, neu: &str) {
        let p = self.quelle().join(datei);
        let t = std::fs::read_to_string(&p).unwrap();
        assert!(t.contains(alt), "{alt} nicht in {datei}");
        std::fs::write(p, t.replacen(alt, neu, 1)).unwrap();
    }
    fn paket_mit(&self, version: &str, privat: &str, mindest_app: &str) -> PathBuf {
        let ziel = self.wurzel.join(format!("test-{version}.lspaket"));
        paket::bauen(&self.quelle(), &ziel, "inhalt", "test", version, mindest_app, "Testpaket", "2026-01-01", privat).unwrap();
        ziel
    }
    fn paket(&self, version: &str) -> PathBuf { self.paket_mit(version, &self.privat, "0.1.0") }
    fn kern(&self) -> Arc<Kern> { Kern::neu(&self.wurzel.join("daten"), &self.wurzel.join("keine-ressourcen"), self.vertraut.clone()).unwrap() }
}

fn ruf(k: &Arc<Kern>, name: &str, args: Value) -> Value { k.aufruf(name, &args).unwrap_or_else(|e| panic!("{name}: {e:#}")) }
fn fehler(k: &Arc<Kern>, name: &str, args: Value) -> String { format!("{:#}", k.aufruf(name, &args).expect_err("Aufruf hätte scheitern müssen")) }
fn installiere(k: &Arc<Kern>, zip: &Path) -> Value { ruf(k, "paket_installieren", json!({"pfad": zip})) }
fn erster_abschnitt(k: &Arc<Kern>) -> String { ruf(k, "werk", json!({"id": "goethe-erlkoenig"}))["abschnitte"][0]["leicht"].as_str().unwrap().to_string() }

/// Schreibt ein ZIP neu. `aendern` bekommt Name und Inhalt jeder Datei und gibt den neuen Inhalt zurück. `dazu` sind zusätzliche Dateien.
fn zip_umbauen(quelle: &Path, ziel: &Path, mut aendern: impl FnMut(&str, Vec<u8>) -> Vec<u8>, dazu: &[(&str, &[u8])]) {
    let mut ein = zip::ZipArchive::new(std::fs::File::open(quelle).unwrap()).unwrap();
    let mut aus = zip::ZipWriter::new(std::fs::File::create(ziel).unwrap());
    let opt = zip::write::SimpleFileOptions::default();
    for i in 0..ein.len() {
        let mut d = ein.by_index(i).unwrap();
        let name = d.name().to_string();
        let mut b = vec![]; d.read_to_end(&mut b).unwrap();
        aus.start_file(name.clone(), opt).unwrap();
        aus.write_all(&aendern(&name, b)).unwrap();
    }
    for (name, b) in dazu { aus.start_file(*name, opt).unwrap(); aus.write_all(b).unwrap(); }
    aus.finish().unwrap();
}

fn signiere(privat_b64: &str, daten: &[u8]) -> Vec<u8> {
    let b = base64::engine::general_purpose::STANDARD.decode(privat_b64).unwrap();
    let sk = ed25519_dalek::SigningKey::from_bytes(&b[..32].try_into().unwrap());
    base64::engine::general_purpose::STANDARD.encode(sk.sign(daten).to_bytes()).into_bytes()
}

#[test]
fn gueltiges_paket_wird_importiert_und_ist_durchsuchbar() {
    let w = Welt::neu();
    let k = w.kern();
    assert_eq!(ruf(&k, "start", json!({}))["hat_inhalt"], false);
    let r = installiere(&k, &w.paket("1.0.0"));
    assert_eq!(r["version"], "1.0.0");
    assert_eq!(r["stand"]["offen"], false, "die erste Installation braucht keine Bestätigung");
    let bib = ruf(&k, "bibliothek", json!({}));
    assert_eq!(bib.as_array().unwrap().len(), 1);
    assert_eq!(bib[0]["status"], "maschinell");
    let werk = ruf(&k, "werk", json!({"id": "goethe-erlkoenig"}));
    assert_eq!(werk["abschnitte"].as_array().unwrap().len(), 8);
    assert!(werk["quelle"]["lizenz"].as_str().unwrap().contains("gemeinfrei"));
    assert!(!ruf(&k, "suche", json!({"anfrage": "Nebel"})).as_array().unwrap().is_empty());
    assert!(!ruf(&k, "suche", json!({"anfrage": "Erlkön"})).as_array().unwrap().is_empty(), "Suche nach Wortanfang, auch über das Trennzeichen hinweg");
    assert!(ruf(&k, "suche", json!({"anfrage": "\" OR NEAR("})).as_array().is_some(), "Sonderzeichen in der Suche dürfen keinen Fehler auslösen");
}

#[test]
fn veraenderte_datei_wird_abgelehnt() {
    let w = Welt::neu();
    let k = w.kern();
    let gut = w.paket("1.0.0");
    let schlecht = w.wurzel.join("schlecht.lspaket");
    zip_umbauen(&gut, &schlecht, |n, b| if n.ends_with("leicht.md") { String::from_utf8(b).unwrap().replace("Vater", "Onkel").into_bytes() } else { b }, &[]);
    assert!(fehler(&k, "paket_installieren", json!({"pfad": schlecht})).contains("Prüfsumme"));
    assert_eq!(ruf(&k, "start", json!({}))["hat_inhalt"], false, "nach einem abgelehnten Paket darf nichts installiert sein");
}

#[test]
fn fremder_schluessel_und_veraendertes_manifest_werden_abgelehnt() {
    let w = Welt::neu();
    let k = w.kern();
    let (fremd, _) = paket::schluessel_erzeugen();
    assert!(fehler(&k, "paket_installieren", json!({"pfad": w.paket_mit("1.0.0", &fremd, "0.1.0")})).contains("Signatur"));
    let gut = w.paket("1.0.0");
    let schlecht = w.wurzel.join("schlecht.lspaket");
    zip_umbauen(&gut, &schlecht, |n, b| if n == "manifest.json" { String::from_utf8(b).unwrap().replace("1.0.0", "9.0.0").into_bytes() } else { b }, &[]);
    assert!(fehler(&k, "paket_installieren", json!({"pfad": schlecht})).contains("Signatur"));
    let ohne = w.wurzel.join("ohne.lspaket");
    zip_umbauen(&gut, &ohne, |n, b| if n == "manifest.sig" { b"kein base64 !!".to_vec() } else { b }, &[]);
    assert!(fehler(&k, "paket_installieren", json!({"pfad": ohne})).contains("Signatur"));
    std::fs::write(w.wurzel.join("muell.lspaket"), b"das ist kein zip").unwrap();
    assert!(fehler(&k, "paket_installieren", json!({"pfad": w.wurzel.join("muell.lspaket")})).contains("ZIP"));
}

#[test]
fn datei_ausserhalb_des_manifests_und_pfad_ausbruch_werden_abgelehnt() {
    let w = Welt::neu();
    let k = w.kern();
    let gut = w.paket("1.0.0");
    let mehr = w.wurzel.join("mehr.lspaket");
    zip_umbauen(&gut, &mehr, |_, b| b, &[("werke/zusatz.md", b"nicht im Manifest")]);
    assert!(fehler(&k, "paket_installieren", json!({"pfad": mehr})).contains("Manifest"));
    // Gültig signiertes Manifest, das aus dem Zielordner ausbrechen will.
    let boese = w.wurzel.join("boese.lspaket");
    let inhalt = b"x";
    let manifest = serde_json::to_vec(&json!({"format": 1, "typ": "inhalt", "name": "test", "version": "1.0.0", "mindest_app": "0.1.0", "erstellt": "",
        "dateien": [{"pfad": "../../ausbruch.txt", "sha256": paket::sha256_hex(inhalt), "groesse": 1}]})).unwrap();
    let sig = signiere(&w.privat, &manifest);
    let mut z = zip::ZipWriter::new(std::fs::File::create(&boese).unwrap());
    let opt = zip::write::SimpleFileOptions::default();
    for (n, b) in [("manifest.json", manifest.as_slice()), ("manifest.sig", sig.as_slice()), ("../../ausbruch.txt", inhalt.as_slice())] { z.start_file(n, opt).unwrap(); z.write_all(b).unwrap(); }
    z.finish().unwrap();
    assert!(fehler(&k, "paket_installieren", json!({"pfad": boese})).contains("Unsicherer Pfad"));
    assert!(!w.wurzel.join("ausbruch.txt").exists() && !w.wurzel.join("daten/ausbruch.txt").exists());
}

#[test]
fn paket_fuer_neuere_app_wird_abgelehnt() {
    let w = Welt::neu();
    assert!(fehler(&w.kern(), "paket_installieren", json!({"pfad": w.paket_mit("1.0.0", &w.privat, "99.0.0")})).contains("App-Version"));
}

#[test]
fn inhalt_ohne_lizenz_wird_nicht_installiert_und_alte_version_bleibt() {
    let w = Welt::neu();
    let k = w.kern();
    installiere(&k, &w.paket("1.0.0"));
    w.ersetze("werke/goethe-erlkoenig/werk.json", "\"lizenz\": \"Text gemeinfrei. Transkription: Wikisource, CC BY-SA 4.0.\"", "\"lizenz\": \"\"");
    let f = fehler(&k, "paket_installieren", json!({"pfad": w.paket("1.1.0")}));
    assert!(f.contains("nichts geändert"), "{f}");
    let stand = ruf(&k, "update_stand", json!({}));
    assert_eq!(stand["pakete"][0]["version"], "1.0.0");
    assert_eq!(stand["offen"], false);
}

#[test]
fn status_geprueft_braucht_einen_pruefvermerk() {
    let w = Welt::neu();
    w.ersetze("werke/goethe-erlkoenig/werk.json", "\"status\": \"maschinell\"", "\"status\": \"geprueft\"");
    let f = fehler(&w.kern(), "paket_installieren", json!({"pfad": w.paket("1.0.0")}));
    assert!(f.to_lowercase().contains("prüf"), "{f}");
}

#[test]
fn update_bleibt_offen_und_laesst_sich_zuruecknehmen() {
    let w = Welt::neu();
    let k = w.kern();
    installiere(&k, &w.paket("1.0.0"));
    let alt = erster_abschnitt(&k);
    let id = ruf(&k, "eigener_speichern", json!({"text": {"titel": "Mein Text", "textsorte": "prosa", "original": "A", "leicht": "B", "glossar": "[]"}}))["id"].clone();
    ruf(&k, "einstellungen_speichern", json!({"werte": {"schrift": 200}}));

    w.ersetze("werke/goethe-erlkoenig/leicht.md", "Es ist spät in der Nacht.", "Es ist Nacht.");
    let r = installiere(&k, &w.paket("1.1.0"));
    assert_eq!(r["vorher_version"], "1.0.0");
    assert_eq!(r["stand"]["offen"], true);
    assert_eq!(r["stand"]["vorher"][0]["version"], "1.0.0", "die alte Version bleibt erhalten");
    assert!(erster_abschnitt(&k).starts_with("Es ist Nacht."));
    // Solange das Update offen ist, gibt es kein weiteres Update.
    assert!(fehler(&k, "paket_installieren", json!({"pfad": w.paket("1.2.0")})).contains("noch nicht bestätigt"));

    // Das gilt auch nach einem Neustart der App.
    drop(k);
    let k = w.kern();
    assert_eq!(ruf(&k, "update_stand", json!({}))["offen"], true);
    let stand = ruf(&k, "update_zurueck", json!({}));
    assert_eq!(stand["pakete"][0]["version"], "1.0.0");
    assert_eq!(stand["offen"], false);
    assert_eq!(erster_abschnitt(&k), alt);
    assert!(fehler(&k, "update_zurueck", json!({})).contains("keine ältere Version"));

    // Nutzerdaten überstehen Update und Rücknahme.
    assert_eq!(ruf(&k, "eigener_text", json!({"id": id}))["titel"], "Mein Text");
    assert_eq!(ruf(&k, "einstellungen", json!({}))["schrift"], 200);
    // Vom zurückgenommenen Update bleibt nichts liegen.
    assert_eq!(std::fs::read_dir(w.wurzel.join("daten/versionen")).unwrap().count(), 1);
    assert_eq!(std::fs::read_dir(w.wurzel.join("daten/paketlager")).unwrap().count(), 1);
}

#[test]
fn bestaetigtes_update_loescht_die_alte_version() {
    let w = Welt::neu();
    let k = w.kern();
    installiere(&k, &w.paket("1.0.0"));
    w.ersetze("werke/goethe-erlkoenig/leicht.md", "Es ist spät in der Nacht.", "Es ist Nacht.");
    installiere(&k, &w.paket("1.1.0"));
    let stand = ruf(&k, "update_bestaetigen", json!({}));
    assert_eq!(stand["offen"], false);
    assert!(stand["vorher"].is_null());
    assert_eq!(std::fs::read_dir(w.wurzel.join("daten/versionen")).unwrap().count(), 1);
    assert_eq!(std::fs::read_dir(w.wurzel.join("daten/paketlager")).unwrap().count(), 1);
    assert!(fehler(&k, "update_zurueck", json!({})).contains("keine ältere Version"));
    // Ältere Pakete werden abgelehnt, dieselbe Version ändert nichts.
    assert!(fehler(&k, "paket_installieren", json!({"pfad": w.wurzel.join("test-1.0.0.lspaket")})).contains("älter"));
    assert_eq!(installiere(&k, &w.wurzel.join("test-1.1.0.lspaket"))["schon_installiert"], true);
    assert_eq!(ruf(&k, "update_stand", json!({}))["offen"], false);
}

#[test]
fn eigene_aenderung_ueberlebt_update_und_konflikt_wird_gemeldet() {
    let w = Welt::neu();
    let k = w.kern();
    installiere(&k, &w.paket("1.0.0"));
    ruf(&k, "abschnitt_speichern", json!({"werk": "goethe-erlkoenig", "abschnitt": "a01", "text": "Mein eigener Text."}));
    ruf(&k, "abschnitt_speichern", json!({"werk": "goethe-erlkoenig", "abschnitt": "a03", "text": "Noch ein eigener Text."}));
    // Das Update ändert a01, aber nicht a03.
    w.ersetze("werke/goethe-erlkoenig/leicht.md", "Es ist spät in der Nacht.", "Es ist Nacht.");
    let r = installiere(&k, &w.paket("1.1.0"));
    let konflikte = r["stand"]["konflikte"].as_array().unwrap();
    assert_eq!(konflikte.len(), 1, "nur der Abschnitt mit geändertem Pakettext ist ein Konflikt");
    assert_eq!(konflikte[0]["abschnitt"], "a01");
    assert_eq!(konflikte[0]["eigene"], "Mein eigener Text.");
    assert!(konflikte[0]["neu"].as_str().unwrap().starts_with("Es ist Nacht."));
    // Bis zur Entscheidung zeigt die App weiter den eigenen Text.
    assert_eq!(erster_abschnitt(&k), "Mein eigener Text.");
    let werk = ruf(&k, "werk", json!({"id": "goethe-erlkoenig"}));
    assert_eq!(werk["abschnitte"][2]["leicht"], "Noch ein eigener Text.");
    assert_eq!(werk["abschnitte"][2]["eigen"], true);

    // Entscheidung „eigene“: der Text bleibt, der Konflikt ist erledigt.
    let stand = ruf(&k, "konflikt_loesen", json!({"werk": "goethe-erlkoenig", "abschnitt": "a01", "wahl": "eigene"}));
    assert!(stand["konflikte"].as_array().unwrap().is_empty());
    assert_eq!(erster_abschnitt(&k), "Mein eigener Text.");

    // Rücknahme des Updates: jetzt weicht wieder der alte Pakettext von der Grundlage ab. Entscheidung „neu“ nimmt den Pakettext.
    let stand = ruf(&k, "update_zurueck", json!({}));
    assert_eq!(stand["konflikte"].as_array().unwrap().len(), 1);
    ruf(&k, "konflikt_loesen", json!({"werk": "goethe-erlkoenig", "abschnitt": "a01", "wahl": "neu"}));
    assert!(erster_abschnitt(&k).starts_with("Es ist spät in der Nacht."));
    assert!(fehler(&k, "konflikt_loesen", json!({"werk": "goethe-erlkoenig", "abschnitt": "a03", "wahl": "quatsch"})).contains("Unbekannte Wahl"));
}

#[test]
fn reste_abgebrochener_installationen_werden_beim_start_entfernt() {
    let w = Welt::neu();
    let k = w.kern();
    installiere(&k, &w.paket("1.0.0"));
    drop(k);
    // So sieht es aus, wenn der Strom ausfällt, bevor umgeschaltet wurde.
    std::fs::create_dir_all(w.wurzel.join("daten/versionen/7")).unwrap();
    std::fs::write(w.wurzel.join("daten/versionen/7/inhalt.db"), b"halb fertig").unwrap();
    std::fs::create_dir_all(w.wurzel.join("daten/paketlager/tmp-123")).unwrap();
    let k = w.kern();
    assert!(!w.wurzel.join("daten/versionen/7").exists());
    assert!(!w.wurzel.join("daten/paketlager/tmp-123").exists());
    assert!(erster_abschnitt(&k).starts_with("Es ist spät"));
}

#[test]
fn eigener_text_status_geprueft_braucht_namen() {
    let w = Welt::neu();
    let k = w.kern();
    let text = json!({"titel": "T", "textsorte": "prosa", "original": "A", "leicht": "B", "glossar": "[]", "status": "geprueft", "pruefer": " "});
    assert!(fehler(&k, "eigener_speichern", json!({"text": text})).contains("wer den Text geprüft hat"));
    let mut mit = text.clone(); mit["pruefer"] = json!("Prüfgruppe Hamburg");
    let id = ruf(&k, "eigener_speichern", json!({"text": mit}))["id"].clone();
    assert_eq!(ruf(&k, "eigener_text", json!({"id": id}))["status"], "geprueft");
    ruf(&k, "eigener_loeschen", json!({"id": id}));
    assert!(ruf(&k, "eigene_liste", json!({})).as_array().unwrap().is_empty());
}

#[test]
fn online_update_laedt_und_prueft_wie_der_datei_import() {
    let w = Welt::neu();
    let k = w.kern();
    installiere(&k, &w.paket("1.0.0"));
    w.ersetze("werke/goethe-erlkoenig/leicht.md", "Es ist spät in der Nacht.", "Es ist Nacht.");
    let neu = std::fs::read(w.paket("1.1.0")).unwrap();
    let (fremd, _) = paket::schluessel_erzeugen();
    let falsch = std::fs::read(w.paket_mit("2.0.0", &fremd, "0.1.0")).unwrap();
    // Kleiner Update-Server auf dem eigenen Rechner.
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    let verzeichnis = std::sync::Arc::new(std::sync::Mutex::new(json!({"pakete": [{"name": "test", "version": "1.1.0", "typ": "inhalt", "url": "test-1.1.0.lspaket"}]}).to_string()));
    let v2 = verzeichnis.clone();
    std::thread::spawn(move || for anfrage in server.incoming_requests() {
        let antwort = match anfrage.url() {
            "/index.json" => tiny_http::Response::from_data(v2.lock().unwrap().clone().into_bytes()),
            "/test-1.1.0.lspaket" => tiny_http::Response::from_data(neu.clone()),
            "/test-2.0.0.lspaket" => tiny_http::Response::from_data(falsch.clone()),
            _ => tiny_http::Response::from_data(vec![]).with_status_code(404),
        };
        let _ = anfrage.respond(antwort);
    });
    ruf(&k, "einstellungen_speichern", json!({"werte": {"update_quelle": format!("http://127.0.0.1:{port}/index.json")}}));
    let gefunden = ruf(&k, "update_suchen", json!({}));
    assert_eq!(gefunden[0]["version"], "1.1.0");
    assert_eq!(gefunden[0]["installiert"], "1.0.0");
    let r = ruf(&k, "update_laden", json!({"name": "test"}));
    assert_eq!(r["stand"]["offen"], true);
    assert!(erster_abschnitt(&k).starts_with("Es ist Nacht."));
    ruf(&k, "update_bestaetigen", json!({}));
    assert!(ruf(&k, "update_suchen", json!({})).as_array().unwrap().is_empty(), "danach gibt es nichts Neues mehr");
    // Ein Paket mit fremder Signatur wird auch aus dem Internet nicht angenommen.
    *verzeichnis.lock().unwrap() = json!({"pakete": [{"name": "test", "version": "2.0.0", "typ": "inhalt", "url": "test-2.0.0.lspaket"}]}).to_string();
    assert!(fehler(&k, "update_laden", json!({"name": "test"})).contains("Signatur"));
    assert_eq!(ruf(&k, "update_stand", json!({}))["pakete"][0]["version"], "1.1.0");
    // Quelle nicht erreichbar: verständliche Meldung, kein Absturz.
    ruf(&k, "einstellungen_speichern", json!({"werte": {"update_quelle": "http://127.0.0.1:1/index.json"}}));
    assert!(fehler(&k, "update_suchen", json!({})).contains("nicht erreichbar"));
}

#[test]
fn mitgelieferte_pakete_sind_gueltig_signiert_und_werden_beim_ersten_start_installiert() {
    let ressourcen = Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/src-tauri/ressourcen");
    let tmp = tempfile::tempdir().unwrap();
    let k = Kern::neu(tmp.path(), &ressourcen, kern::vertraute_schluessel()).unwrap();
    let start = ruf(&k, "start", json!({}));
    assert_eq!(start["update"]["offen"], false);
    assert_eq!(start["update"]["pakete"].as_array().unwrap().len(), 2);
    assert_eq!(ruf(&k, "bibliothek", json!({})).as_array().unwrap().len(), 9);
    let modelle = ruf(&k, "modelle", json!({}));
    assert_eq!(modelle["modelle"].as_array().unwrap().len(), 3);
    assert_eq!(modelle["gewaehlt"], "qwen3.5-4b");
    // Jedes Werk hat Quelle, Lizenz, Inhaltsangabe, Besonderheiten und zu jedem Abschnitt beide Fassungen.
    // Geprüft wird direkt in der Datenbank, denn ohne Lizenz zeigt die App gesperrte Texte nur als Probe.
    let db = rusqlite::Connection::open(k.speicher.inhalt_db().unwrap().unwrap()).unwrap();
    let mut frei: Vec<String> = ruf(&k, "bibliothek", json!({})).as_array().unwrap().iter().filter(|w| w["gesperrt"] == false).map(|w| w["id"].as_str().unwrap().to_string()).collect();
    frei.sort();
    assert_eq!(frei, ["goethe-erlkoenig", "goethe-zauberlehrling", "grundgesetz-grundrechte"], "ohne Lizenz sind genau diese 3 Texte ganz frei");
    for w in ruf(&k, "bibliothek", json!({})).as_array().unwrap() {
        let werk = kern::inhalt::werk(&db, w["id"].as_str().unwrap()).unwrap();
        assert!(!werk["quelle"]["url"].as_str().unwrap().is_empty() && !werk["quelle"]["lizenz"].as_str().unwrap().is_empty());
        for art in ["inhaltsangabe", "besonderheiten", "hintergrund"] { assert!(!werk["beigaben"][art].as_str().unwrap_or("").is_empty(), "{} ohne {art}", w["id"]) }
        for a in werk["abschnitte"].as_array().unwrap() { assert!(!a["original"].as_str().unwrap().is_empty() && !a["leicht"].as_str().unwrap().is_empty()) }
    }
}

#[test]
fn gesperrter_text_zeigt_nur_eine_probe_und_bezahl_paket_braucht_lizenz() {
    let w = Welt::neu();
    w.ersetze("werke/goethe-erlkoenig/werk.json", "\"zugang\": \"frei\"", "\"zugang\": \"lizenz\"");
    let k = w.kern();
    installiere(&k, &w.paket("1.0.0"));
    assert_eq!(ruf(&k, "start", json!({}))["lizenz"]["aktiv"], false);
    assert_eq!(ruf(&k, "bibliothek", json!({}))[0]["gesperrt"], true);
    let werk = ruf(&k, "werk", json!({"id": "goethe-erlkoenig"}));
    assert_eq!(werk["gesperrt"], true);
    assert_eq!(werk["abschnitte"].as_array().unwrap().len(), 1, "ohne Lizenz nur der erste Abschnitt");
    assert_eq!(werk["woerter"].as_array().unwrap().len(), 0);
    assert!(werk["beigaben"].as_object().unwrap().is_empty());
    // Die Suche verrät keine Stellen aus gesperrten Texten, findet aber den Titel.
    assert!(ruf(&k, "suche", json!({"anfrage": "Nebel"})).as_array().unwrap().is_empty());
    assert!(!ruf(&k, "suche", json!({"anfrage": "Erlkönig"})).as_array().unwrap().is_empty());
    // Ein ungültiger Schlüssel ändert nichts.
    assert!(fehler(&k, "lizenz_eingeben", json!({"schluessel": "KD1-abc"})).contains("unvollständig"));
    assert_eq!(ruf(&k, "lizenz", json!({}))["aktiv"], false);
    // Ein verschlüsseltes Paket wird ohne Lizenz nicht installiert.
    let inhalt = kern::lizenz::inhalt_schluessel_lesen(&kern::lizenz::inhalt_schluessel_erzeugen()).unwrap();
    let v = w.wurzel.join("bezahl.lspaket");
    std::fs::write(&v, kern::lizenz::verschluesseln(&std::fs::read(w.paket("1.1.0")).unwrap(), &inhalt).unwrap()).unwrap();
    assert!(fehler(&k, "paket_installieren", json!({"pfad": v})).contains("Lizenz-Schlüssel"));
}

#[test]
fn werk_ohne_zugang_ist_frei() {
    let w = Welt::neu();
    w.ersetze("werke/goethe-erlkoenig/werk.json", "\"zugang\": \"frei\",", "");
    let k = w.kern();
    installiere(&k, &w.paket("1.0.0"));
    assert_eq!(ruf(&k, "bibliothek", json!({}))[0]["gesperrt"], false);
    assert_eq!(ruf(&k, "werk", json!({"id": "goethe-erlkoenig"}))["abschnitte"].as_array().unwrap().len(), 8);
}

#[test]
fn nach_zehn_uebersetzungen_braucht_es_eine_lizenz() {
    let w = Welt::neu();
    let k = w.kern();
    let u = ruf(&k, "start", json!({}))["uebersetzungen"].clone();
    assert_eq!((u["grenze"].as_i64(), u["rest"].as_i64(), u["unbegrenzt"].as_bool()), (Some(10), Some(10), Some(false)));
    // 10 sind verbraucht: Übersetzen geht nicht mehr.
    let db = rusqlite::Connection::open(k.speicher.nutzer_db()).unwrap();
    kern::nutzer::zaehler_setzen(&db, "uebersetzungen", 10).unwrap();
    assert_eq!(ruf(&k, "uebersetzungen", json!({}))["rest"], 0);
    assert!(fehler(&k, "uebersetzen_start", json!({"text": "Ein Text."})).contains("aufgebraucht"));
    // Bei 9 geht es noch (hier scheitert es erst am fehlenden Modell).
    kern::nutzer::zaehler_setzen(&db, "uebersetzungen", 9).unwrap();
    assert_eq!(ruf(&k, "uebersetzungen", json!({}))["rest"], 1);
    assert!(!fehler(&k, "uebersetzen_start", json!({"text": "Ein Text."})).contains("aufgebraucht"));
    // Wer die Zahl in der Datei zurücksetzt, zerstört die Prüfsumme. Dann gilt der Zähler als voll.
    db.execute("UPDATE zaehler SET wert = 0 WHERE name = 'uebersetzungen'", []).unwrap();
    assert_eq!(ruf(&k, "uebersetzungen", json!({}))["rest"], 0);
    // Über die Einstellungen lässt sich der Zähler nicht ändern.
    ruf(&k, "einstellungen_speichern", json!({"werte": {"uebersetzungen": 0, "zaehler": 0}}));
    assert_eq!(ruf(&k, "uebersetzungen", json!({}))["rest"], 0);
}

#[test]
fn stimmen_werden_gelistet_und_fehlende_stimme_wird_gemeldet() {
    let w = Welt::neu();
    let k = w.kern();
    let d = ruf(&k, "stimmen", json!({}));
    let namen: Vec<&str> = d["stimmen"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(namen, ["Thorsten", "Kerstin", "Ramona"]);
    assert!(d["stimmen"].as_array().unwrap().iter().all(|s| s["vorhanden"] == false && s["groesse"].as_u64().unwrap() > 50_000_000));
    assert_eq!(d["laden"]["zustand"], "ruht");
    assert!(fehler(&k, "piper_sprich", json!({"text": "Hallo.", "stimme": "de_DE-thorsten-medium"})).contains("noch nicht geladen"));
    assert!(fehler(&k, "stimme_laden", json!({"id": "gibt-es-nicht"})).contains("gibt es nicht"));
    let e = ruf(&k, "start", json!({}))["einstellungen"].clone();
    assert_eq!((e["stimme"].as_str(), e["vorleseart"].as_str()), (Some(""), Some("sachlich")));
}
