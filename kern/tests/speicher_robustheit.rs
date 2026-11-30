//! Bei unlesbaren Verwaltungsdaten muss die Bereinigung vorhandene Dateien erhalten.
use kern::speicher::Speicher;
use serde_json::json;
use std::{fs, path::Path};

fn bestand(wurzel: &Path) {
    for n in [1, 2, 3] {
        fs::create_dir_all(wurzel.join(format!("versionen/{n}"))).unwrap();
        fs::create_dir_all(wurzel.join(format!("paketlager/test-{n}"))).unwrap();
        fs::write(wurzel.join(format!("paketlager/test-{n}/inhalt.txt")), format!("Text {n}")).unwrap();
        fs::write(wurzel.join(format!("versionen/{n}/pakete.json")), serde_json::to_vec(&json!([
            {"name": "test", "version": format!("{n}.0.0"), "typ": "inhalt", "ordner": format!("test-{n}")}
        ])).unwrap()).unwrap();
    }
}

fn bestand_ist_erhalten(wurzel: &Path) {
    for n in [1, 2, 3] {
        assert!(wurzel.join(format!("versionen/{n}")).is_dir(), "Version {n} wurde gelöscht");
        assert_eq!(fs::read_to_string(wurzel.join(format!("paketlager/test-{n}/inhalt.txt"))).unwrap(), format!("Text {n}"));
    }
}

#[test]
fn leerer_datenordner_bleibt_eine_gueltige_erstinstallation() {
    let tmp = tempfile::tempdir().unwrap();
    let speicher = Speicher::oeffnen(tmp.path(), vec![]).unwrap();
    let aktuell = speicher.aktuell().unwrap();
    assert_eq!(aktuell.aktiv, 0);
    assert!(aktuell.bestaetigt);
    assert_eq!(speicher.inhalt_db().unwrap(), None);
}

#[test]
fn nicht_lesbare_aktuell_datei_loest_keine_bereinigung_aus() {
    let tmp = tempfile::tempdir().unwrap();
    bestand(tmp.path());
    // Ein Verzeichnis erzeugt unabhängig von Benutzerrechten einen Lesefehler.
    fs::create_dir(tmp.path().join("aktuell.json")).unwrap();
    let fehler = Speicher::oeffnen(tmp.path(), vec![]).err().expect("Lesefehler muss gemeldet werden");
    assert!(fehler.to_string().contains("aktuell.json"));
    bestand_ist_erhalten(tmp.path());
}

#[test]
fn beschaedigte_aktive_paketliste_erhaelt_alle_dateien() {
    let tmp = tempfile::tempdir().unwrap();
    bestand(tmp.path());
    fs::write(tmp.path().join("aktuell.json"), br#"{"aktiv":2,"vorher":1,"bestaetigt":false}"#).unwrap();
    fs::write(tmp.path().join("versionen/2/pakete.json"), b"{ungueltig").unwrap();
    let fehler = Speicher::oeffnen(tmp.path(), vec![]).err().expect("Defekte Paketliste muss gemeldet werden");
    assert!(fehler.to_string().contains("Version 2"));
    bestand_ist_erhalten(tmp.path());
}

#[test]
fn fehlende_vorherige_paketliste_erhaelt_auch_nicht_referenzierte_dateien() {
    let tmp = tempfile::tempdir().unwrap();
    bestand(tmp.path());
    fs::write(tmp.path().join("aktuell.json"), br#"{"aktiv":2,"vorher":1,"bestaetigt":false}"#).unwrap();
    fs::remove_file(tmp.path().join("versionen/1/pakete.json")).unwrap();
    let fehler = Speicher::oeffnen(tmp.path(), vec![]).err().expect("Fehlende Paketliste muss gemeldet werden");
    assert!(fehler.to_string().contains("Version 1"));
    // Auch die normalerweise zu löschende Version 3 bleibt unangetastet:
    // Die Bereinigung darf erst nach dem Lesen aller Paketlisten beginnen.
    bestand_ist_erhalten(tmp.path());
}
