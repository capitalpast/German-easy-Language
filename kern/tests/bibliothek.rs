//! Prüft die echte Bibliothek so, wie sie ausgeliefert wird.
//! Schlägt fehl, wenn ein Text geändert wurde, ohne die Gegenprobe neu einzutragen,
//! wenn ein behobener Fehler zurückkommt (Falle) oder wenn das Paket nicht zu den Quellen passt.
use kern::redaktion::{self, Stufe};
use std::path::Path;

fn wurzel() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/..")) }

#[test]
fn bibliothek_ist_streng_geprueft() {
    let quelle = wurzel().join("inhalte/klassiker-basis");
    let akten = wurzel().join("inhalte/pruefakten/klassiker-basis");
    let berichte = redaktion::bibliothek_pruefen(&quelle, &akten, None).unwrap();
    assert!(berichte.len() >= 9, "Zu wenige Werke: {}", berichte.len());
    let mut probleme = vec![];
    for b in &berichte {
        for m in b.meldungen.iter().filter(|m| matches!(m.stufe, Stufe::Fehler | Stufe::Neu)) {
            probleme.push(format!("{} {} [{}] {}", b.werk, m.abschnitt, m.regel, m.text));
        }
    }
    assert!(probleme.is_empty(), "Bitte mit `ls-werkzeug bibliothek-pruefen inhalte/klassiker-basis --streng` ansehen:\n{}", probleme.join("\n"));
}

#[test]
fn ausgeliefertes_paket_passt_zu_den_quellen() {
    let quelle = wurzel().join("inhalte/klassiker-basis");
    let pakete: Vec<_> = std::fs::read_dir(wurzel().join("app/src-tauri/ressourcen/pakete")).unwrap()
        .filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("klassiker-basis-"))).collect();
    assert_eq!(pakete.len(), 1, "Es soll genau ein Paket klassiker-basis geben: {pakete:?}");
    let unterschiede = redaktion::paket_vergleichen(&pakete[0], &quelle).unwrap();
    assert!(unterschiede.is_empty(), "Das Paket passt nicht zu den Quellen. Bitte neu bauen:\n{}", unterschiede.join("\n"));
}
