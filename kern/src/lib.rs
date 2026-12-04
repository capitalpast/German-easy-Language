//! Kern der App. Die Oberfläche spricht nur über `api::Kern::aufruf` mit diesem Code.
pub mod dokument;
pub mod ablauf;
pub mod api;
pub mod ausgabe;
pub mod inhalt;
pub mod kinder;
pub mod lizenz;
pub mod modell;
pub mod nutzer;
pub mod paket;
pub mod piper;
pub mod redaktion;
pub mod regeln;
pub mod speicher;
pub mod treue;
pub mod sprache;

/// Öffentliche Schlüssel, deren Pakete die App annimmt (Datei `kern/schluessel/vertraut.json`).
pub fn vertraute_schluessel() -> Vec<paket::Vertraut> {
    serde_json::from_str(include_str!("../schluessel/vertraut.json")).expect("vertraut.json ist fehlerhaft")
}
