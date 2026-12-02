//! Nutzerdaten in `nutzer.db`: Einstellungen, eigene Texte und eigene Änderungen an Bibliothekstexten.
//! Kein Update schreibt in diese Datei.
use crate::{inhalt, paket::sha256_hex};
use anyhow::{anyhow, Result};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::path::Path;

pub fn oeffnen(pfad: &Path) -> Result<Connection> {
    let db = Connection::open(pfad)?;
    db.execute_batch("
        CREATE TABLE IF NOT EXISTS einstellungen(schluessel TEXT PRIMARY KEY, wert TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS eigene_texte(id INTEGER PRIMARY KEY, titel TEXT NOT NULL, textsorte TEXT NOT NULL,
          original TEXT NOT NULL, leicht TEXT NOT NULL, glossar TEXT NOT NULL, status TEXT NOT NULL, modell TEXT NOT NULL,
          pruefer TEXT NOT NULL, erstellt TEXT NOT NULL, geaendert TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS eigene_aenderungen(werk TEXT NOT NULL, abschnitt TEXT NOT NULL, text TEXT NOT NULL,
          basis_hash TEXT NOT NULL, geaendert TEXT NOT NULL, PRIMARY KEY(werk, abschnitt));
        CREATE TABLE IF NOT EXISTS zaehler(name TEXT PRIMARY KEY, wert INTEGER NOT NULL, pruef TEXT NOT NULL);
    ")?;
    Ok(db)
}

/// Zähler mit Prüfsumme, zum Beispiel für die kostenlosen Übersetzungen.
/// Wer die Zahl in der Datei ändert, zerstört die Prüfsumme. Dann gilt der Zähler als voll.
/// Das ist kein perfekter Schutz: Wer `nutzer.db` löscht, fängt neu an, verliert aber auch seine eigenen Texte.
const ZAEHLER_SALZ: &str = "klassik-direkt/zaehler/v1/7f3c91e2";
fn zaehler_pruef(name: &str, wert: i64) -> String { sha256_hex(format!("{ZAEHLER_SALZ}|{name}|{wert}").as_bytes()) }

/// Stand eines Zählers. `None`, wenn jemand die Zahl verändert hat.
pub fn zaehler(db: &Connection, name: &str) -> Result<Option<i64>> {
    let z: Option<(i64, String)> = db.query_row("SELECT wert, pruef FROM zaehler WHERE name = ?", [name], |z| Ok((z.get(0)?, z.get(1)?))).ok();
    Ok(match z { None => Some(0), Some((w, p)) if p == zaehler_pruef(name, w) && w >= 0 => Some(w), _ => None })
}

pub fn zaehler_setzen(db: &Connection, name: &str, wert: i64) -> Result<()> {
    db.execute("INSERT INTO zaehler VALUES(?,?,?) ON CONFLICT(name) DO UPDATE SET wert = excluded.wert, pruef = excluded.pruef",
        params![name, wert, zaehler_pruef(name, wert)])?;
    Ok(())
}

fn jetzt(db: &Connection) -> Result<String> { Ok(db.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ','now')", [], |z| z.get(0))?) }

pub fn einstellungen(db: &Connection) -> Result<Value> {
    let mut o = serde_json::Map::new();
    let mut st = db.prepare("SELECT schluessel, wert FROM einstellungen")?;
    for z in st.query_map([], |z| Ok((z.get::<_, String>(0)?, z.get::<_, String>(1)?)))? {
        let (k, v) = z?;
        o.insert(k, serde_json::from_str(&v).unwrap_or(Value::Null));
    }
    Ok(Value::Object(o))
}

pub fn einstellungen_speichern(db: &Connection, werte: &Value) -> Result<()> {
    for (k, v) in werte.as_object().ok_or_else(|| anyhow!("Einstellungen müssen ein Objekt sein"))? {
        db.execute("INSERT INTO einstellungen VALUES(?,?) ON CONFLICT(schluessel) DO UPDATE SET wert = excluded.wert", params![k, v.to_string()])?;
    }
    Ok(())
}

// ---- eigene Änderungen an Bibliothekstexten ----

/// Speichert eine eigene Fassung. `basis` ist der Pakettext, auf dem die Änderung beruht.
pub fn aenderung_speichern(db: &Connection, werk: &str, abschnitt: &str, text: &str, basis: &str) -> Result<()> {
    db.execute("INSERT INTO eigene_aenderungen VALUES(?,?,?,?,?) ON CONFLICT(werk, abschnitt) DO UPDATE SET text = excluded.text, geaendert = excluded.geaendert",
        params![werk, abschnitt, text, sha256_hex(basis.as_bytes()), jetzt(db)?])?;
    Ok(())
}

pub fn aenderung_loeschen(db: &Connection, werk: &str, abschnitt: &str) -> Result<()> {
    db.execute("DELETE FROM eigene_aenderungen WHERE werk = ? AND abschnitt = ?", params![werk, abschnitt])?;
    Ok(())
}

pub fn aenderungen(db: &Connection, werk: &str) -> Result<Vec<(String, String, String)>> {
    let mut st = db.prepare("SELECT abschnitt, text, basis_hash FROM eigene_aenderungen WHERE werk = ?")?;
    let r = st.query_map([werk], |z| Ok((z.get(0)?, z.get(1)?, z.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
    Ok(r)
}

/// Konflikte: eigene Änderungen, deren Pakettext sich seit der Änderung geändert hat (oder ganz entfallen ist).
pub fn konflikte(nutzer: &Connection, inhalt_db: &Connection) -> Result<Vec<Value>> {
    let mut st = nutzer.prepare("SELECT e.werk, e.abschnitt, e.text, e.basis_hash FROM eigene_aenderungen e ORDER BY e.werk, e.abschnitt")?;
    let zeilen: Vec<(String, String, String, String)> = st.query_map([], |z| Ok((z.get(0)?, z.get(1)?, z.get(2)?, z.get(3)?)))?.collect::<rusqlite::Result<_>>()?;
    let mut aus = vec![];
    for (werk, abschnitt, text, basis) in zeilen {
        let neu = inhalt::abschnitt_text(inhalt_db, &werk, &abschnitt)?;
        if neu.as_ref().map(|n| sha256_hex(n.as_bytes())) != Some(basis) {
            let titel: Option<String> = inhalt_db.query_row("SELECT titel FROM werke WHERE id = ?", [&werk], |z| z.get(0)).ok();
            aus.push(json!({"werk": werk, "titel": titel, "abschnitt": abschnitt, "eigene": text, "neu": neu}));
        }
    }
    Ok(aus)
}

/// `wahl`: "eigene" behält die eigene Fassung, "neu" nimmt die Fassung aus dem Paket.
pub fn konflikt_loesen(nutzer: &Connection, inhalt_db: &Connection, werk: &str, abschnitt: &str, wahl: &str) -> Result<()> {
    match (wahl, inhalt::abschnitt_text(inhalt_db, werk, abschnitt)?) {
        ("eigene", Some(neu)) => { nutzer.execute("UPDATE eigene_aenderungen SET basis_hash = ? WHERE werk = ? AND abschnitt = ?", params![sha256_hex(neu.as_bytes()), werk, abschnitt])?; }
        ("neu", _) | ("eigene", None) => aenderung_loeschen(nutzer, werk, abschnitt)?,
        _ => return Err(anyhow!("Unbekannte Wahl: {wahl}")),
    }
    Ok(())
}

// ---- eigene Texte ----

const TEXT_SPALTEN: &[&str] = &["id", "titel", "textsorte", "original", "leicht", "glossar", "status", "modell", "pruefer", "erstellt", "geaendert"];

pub fn eigene_liste(db: &Connection) -> Result<Vec<Value>> {
    inhalt::abfrage(db, "SELECT id, titel, textsorte, status, geaendert, substr(leicht, 1, 180) AS vorschau FROM eigene_texte ORDER BY geaendert DESC, id DESC", &[], &["id", "titel", "textsorte", "status", "geaendert", "vorschau"])
}

pub fn eigener_text(db: &Connection, id: i64) -> Result<Value> {
    inhalt::abfrage(db, "SELECT id, titel, textsorte, original, leicht, glossar, status, modell, pruefer, erstellt, geaendert FROM eigene_texte WHERE id = ?", &[&id], TEXT_SPALTEN)?
        .pop().ok_or_else(|| anyhow!("Diesen Text gibt es nicht"))
}

/// Legt einen eigenen Text an oder ändert ihn. Der Status „geprüft“ braucht den Namen oder die Rolle der prüfenden Person.
pub fn eigener_speichern(db: &Connection, t: &Value) -> Result<i64> {
    let s = |k: &str| t[k].as_str().unwrap_or("").to_string();
    let status = if s("status").is_empty() { "maschinell".to_string() } else { s("status") };
    if !["maschinell", "bearbeitet", "geprueft"].contains(&status.as_str()) { return Err(anyhow!("Unbekannter Status: {status}")) }
    if status == "geprueft" && s("pruefer").trim().is_empty() { return Err(anyhow!("Bitte schreiben Sie dazu, wer den Text geprüft hat.")) }
    let titel = if s("titel").trim().is_empty() { "Ohne Titel".to_string() } else { s("titel") };
    let j = jetzt(db)?;
    match t["id"].as_i64() {
        Some(id) => {
            let n = db.execute("UPDATE eigene_texte SET titel=?, textsorte=?, original=?, leicht=?, glossar=?, status=?, modell=?, pruefer=?, geaendert=? WHERE id=?",
                params![titel, s("textsorte"), s("original"), s("leicht"), s("glossar"), status, s("modell"), s("pruefer"), j, id])?;
            if n == 0 { return Err(anyhow!("Diesen Text gibt es nicht")) }
            Ok(id)
        }
        None => {
            db.execute("INSERT INTO eigene_texte(titel, textsorte, original, leicht, glossar, status, modell, pruefer, erstellt, geaendert) VALUES(?,?,?,?,?,?,?,?,?,?)",
                params![titel, s("textsorte"), s("original"), s("leicht"), s("glossar"), status, s("modell"), s("pruefer"), j, j])?;
            Ok(db.last_insert_rowid())
        }
    }
}

pub fn eigener_loeschen(db: &Connection, id: i64) -> Result<()> { db.execute("DELETE FROM eigene_texte WHERE id = ?", [id])?; Ok(()) }
