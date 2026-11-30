//! Modell-Import ohne große Downloads: kleine Dateien mit echten SHA-256-Summen.
use kern::{modell::{self, Beschreibung}, paket::sha256_hex};
use serde_json::json;
use std::fs;

fn modell(daten: &[u8]) -> Beschreibung {
    serde_json::from_value(json!({
        "id": "test", "name": "Test-Modell", "datei": "test.gguf", "url": "",
        "sha256": sha256_hex(daten), "groesse": daten.len(), "lizenz": "MIT",
        "hersteller": "Test", "ram_gb": 0.0
    })).unwrap()
}

#[test]
fn import_kann_die_bereits_installierte_datei_erneut_waehlen() {
    let d = tempfile::tempdir().unwrap();
    let ziel = d.path().join("test.gguf");
    let daten = b"bereits installiertes Modell";
    fs::write(&ziel, daten).unwrap();
    modell::datei_importieren(&ziel, &ziel, &modell(daten)).unwrap();
    assert_eq!(fs::read(&ziel).unwrap(), daten);
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1);
}

#[test]
fn import_ueber_einen_hardlink_erhaelt_auch_die_quelle() {
    let d = tempfile::tempdir().unwrap();
    let quelle = d.path().join("quelle.gguf");
    let ziel = d.path().join("test.gguf");
    let daten = b"Dasselbe Modell unter zwei Namen";
    fs::write(&quelle, daten).unwrap();
    fs::hard_link(&quelle, &ziel).unwrap();
    modell::datei_importieren(&quelle, &ziel, &modell(daten)).unwrap();
    assert_eq!(fs::read(&quelle).unwrap(), daten);
    assert_eq!(fs::read(&ziel).unwrap(), daten);
}

#[test]
fn ungueltiger_import_erhaelt_das_installierte_modell() {
    let d = tempfile::tempdir().unwrap();
    let quelle = d.path().join("quelle.gguf");
    let ziel = d.path().join("test.gguf");
    fs::write(&quelle, b"beschaedigte Datei").unwrap();
    fs::write(&ziel, b"vorhandenes Modell").unwrap();
    let fehler = modell::datei_importieren(&quelle, &ziel, &modell(b"erwartetes Modell")).unwrap_err();
    assert!(fehler.to_string().contains("Prüf-Summe"));
    assert_eq!(fs::read(&ziel).unwrap(), b"vorhandenes Modell");
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 2, "keine temporaere Importdatei bleibt zurueck");
    fs::remove_file(&quelle).unwrap();
    assert!(modell::datei_importieren(&quelle, &ziel, &modell(b"erwartetes Modell")).is_err());
    assert_eq!(fs::read(&ziel).unwrap(), b"vorhandenes Modell");
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1);
}

#[test]
fn gueltiger_import_ersetzt_das_alte_modell_erst_nach_der_pruefung() {
    let d = tempfile::tempdir().unwrap();
    let quelle = d.path().join("quelle.gguf");
    let ziel = d.path().join("test.gguf");
    fs::write(&quelle, b"neues Modell").unwrap();
    fs::write(&ziel, b"altes Modell").unwrap();
    modell::datei_importieren(&quelle, &ziel, &modell(b"neues Modell")).unwrap();
    assert_eq!(fs::read(&ziel).unwrap(), b"neues Modell");
    assert_eq!(fs::read(&quelle).unwrap(), b"neues Modell");
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 2);
}

#[test]
fn ungueltige_teilnummern_und_ordner_sind_keine_modellteile() {
    let d = tempfile::tempdir().unwrap();
    let m = modell(b"Modell");
    let ordner = [d.path().to_path_buf()];
    for name in [
        "test.teil-0-von-0.gguf", "test.teil-0-von-2.gguf", "test.teil-3-von-2.gguf",
        "test.teil-1-von-999999999999999999999999999999999999.gguf",
        "test.teil-999999999999999999999999999999999999-von-2.gguf",
    ] {
        let p = d.path().join(name);
        fs::write(&p, b"Teil").unwrap();
        assert!(modell::teile_finden(&ordner, &m).is_none(), "{name}");
        fs::remove_file(p).unwrap();
    }
    fs::create_dir(d.path().join(modell::teil_name(&m, 1, 1))).unwrap();
    assert!(modell::teile_finden(&ordner, &m).is_none());
    // Ein unvollständiger zweiter Satz darf eine vollständige Sammlung nicht verdecken.
    fs::write(d.path().join("test.teil-3-von-999.gguf"), b"fremder Rest").unwrap();
    fs::write(d.path().join(modell::teil_name(&m, 1, 2)), b"a").unwrap();
    fs::write(d.path().join(modell::teil_name(&m, 2, 2)), b"b").unwrap();
    assert_eq!(modell::teile_finden(&ordner, &m).unwrap(), vec![
        d.path().join(modell::teil_name(&m, 1, 2)),
        d.path().join(modell::teil_name(&m, 2, 2)),
    ]);
}
