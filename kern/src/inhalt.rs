//! Inhaltsdaten: liest entpackte Pakete und baut daraus `inhalt.db` (SQLite mit FTS5).
//! Die Datenbank ist jederzeit aus den Paketen neu aufbaubar und enthält keine Nutzerdaten.
use anyhow::{anyhow, bail, Context, Result};
use rusqlite::{params, Connection};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};

pub const STATUS: [&str; 3] = ["maschinell", "geprueft", "zielgruppe"];

#[derive(Deserialize)]
struct Autor { id: String, name: String, geboren: Option<i64>, gestorben: Option<i64>, #[serde(default)] leicht: String }

#[derive(Deserialize)]
struct Quelle { name: String, url: String, lizenz: String, #[allow(dead_code)] #[serde(default)] vorlage: String, #[allow(dead_code)] #[serde(default)] abruf: String }

#[derive(Deserialize)]
struct Uebertragung { status: String, version: i64, lizenz: String, urheber: String, #[serde(default)] pruefungen: Vec<Value> }

#[derive(Deserialize)]
struct Werk {
    id: String, titel: String, autor: String, jahr: i64, epoche: String, gattung: String, schwierigkeit: i64,
    #[serde(default)] auszug: bool, #[serde(default)] auszug_hinweis: String,
    /// "frei": jeder kann den Text lesen. "lizenz": ganz lesen nur mit Lizenz-Schlüssel. Fehlt die Angabe, ist der Text frei.
    #[serde(default = "frei")] zugang: String,
    quelle: Value, uebertragung: Uebertragung,
}

fn frei() -> String { "frei".into() }

#[derive(Deserialize)]
struct Wort { wort: String, erklaerung: String, #[serde(default)] symbol: String }

/// Ein Abschnitt aus `original.md` oder `leicht.md`: `<!-- abschnitt: a01 | Strophe 1 -->` und der Text bis zur nächsten Marke.
pub fn abschnitte_lesen(text: &str) -> Result<Vec<(String, String, String)>> {
    let mut aus: Vec<(String, String, String)> = vec![];
    for zeile in text.lines() {
        let z = zeile.trim_end();
        if let Some(rest) = z.trim().strip_prefix("<!-- abschnitt:").and_then(|r| r.strip_suffix("-->")) {
            let mut t = rest.splitn(2, '|');
            let id = t.next().unwrap_or("").trim().to_string();
            if id.is_empty() || aus.iter().any(|a| a.0 == id) { bail!("Abschnittskennung fehlt oder ist doppelt: {z}") }
            aus.push((id, t.next().unwrap_or("").trim().to_string(), String::new()));
        } else if let Some(a) = aus.last_mut() {
            a.2.push_str(z); a.2.push('\n');
        } else if !z.trim().is_empty() {
            bail!("Text vor der ersten Abschnittsmarke: {z}")
        }
    }
    for a in &mut aus { a.2 = a.2.trim().to_string() }
    Ok(aus)
}

/// `beigaben.md`: Überschriften `## inhaltsangabe`, `## hintergrund`, `## besonderheiten`.
pub fn beigaben_lesen(text: &str) -> BTreeMap<String, String> {
    let mut aus = BTreeMap::new();
    let mut art = String::new();
    for z in text.lines() {
        if let Some(a) = z.strip_prefix("## ") { art = a.trim().to_lowercase(); aus.insert(art.clone(), String::new()); }
        else if let Some(t) = aus.get_mut(&art) { t.push_str(z.trim_end()); t.push('\n'); }
    }
    aus.into_iter().map(|(k, v)| (k, v.trim().to_string())).collect()
}

/// Entfernt die Marken für Wortgliederung und Hervorhebung. So findet die Suche auch „Erlkönig“ in „Erl·könig“.
pub fn ohne_marken(t: &str) -> String { t.replace('·', "").replace("**", "") }

const SCHEMA: &str = "
CREATE TABLE autoren(id TEXT PRIMARY KEY, name TEXT NOT NULL, geboren INTEGER, gestorben INTEGER, leicht TEXT NOT NULL);
CREATE TABLE werke(id TEXT PRIMARY KEY, titel TEXT NOT NULL, autor TEXT NOT NULL REFERENCES autoren(id), jahr INTEGER NOT NULL,
  epoche TEXT NOT NULL, gattung TEXT NOT NULL, schwierigkeit INTEGER NOT NULL, auszug INTEGER NOT NULL, auszug_hinweis TEXT NOT NULL,
  quelle TEXT NOT NULL, status TEXT NOT NULL, ue_version INTEGER NOT NULL, ue_lizenz TEXT NOT NULL, ue_urheber TEXT NOT NULL,
  pruefungen TEXT NOT NULL, paket TEXT NOT NULL, paket_version TEXT NOT NULL, zugang TEXT NOT NULL);
CREATE TABLE abschnitte(werk TEXT NOT NULL REFERENCES werke(id), id TEXT NOT NULL, pos INTEGER NOT NULL, label TEXT NOT NULL,
  original TEXT NOT NULL, leicht TEXT NOT NULL, PRIMARY KEY(werk, id));
CREATE TABLE beigaben(werk TEXT NOT NULL REFERENCES werke(id), art TEXT NOT NULL, text TEXT NOT NULL, PRIMARY KEY(werk, art));
CREATE TABLE woerter(werk TEXT NOT NULL REFERENCES werke(id), wort TEXT NOT NULL, erklaerung TEXT NOT NULL, symbol TEXT NOT NULL);
CREATE TABLE pakete(name TEXT PRIMARY KEY, version TEXT NOT NULL, typ TEXT NOT NULL, beschreibung TEXT NOT NULL, erstellt TEXT NOT NULL);
CREATE VIRTUAL TABLE suche USING fts5(werk UNINDEXED, abschnitt UNINDEXED, art UNINDEXED, text, tokenize='unicode61');
";

/// Liest einen entpackten Paketordner in die Datenbank. Fehlt Quelle oder Lizenz, bricht der Import ab.
fn paket_einlesen(db: &Connection, ordner: &Path) -> Result<()> {
    // Ein Quell-Ordner hat noch kein Manifest. Er lässt sich trotzdem prüfen.
    let m: crate::paket::Manifest = match fs::read(ordner.join("manifest.json")) {
        Ok(b) => serde_json::from_slice(&b).context("manifest.json")?,
        Err(_) => crate::paket::Manifest { format: crate::paket::FORMAT, typ: "inhalt".into(), name: "quell-ordner".into(), version: "0.0.0".into(),
            mindest_app: "0.0.0".into(), erstellt: String::new(), beschreibung: String::new(), dateien: vec![] },
    };
    db.execute("INSERT INTO pakete VALUES(?,?,?,?,?)", params![m.name, m.version, m.typ, m.beschreibung, m.erstellt])?;
    let a_pfad = ordner.join("autoren.json");
    if a_pfad.exists() {
        for a in serde_json::from_slice::<Vec<Autor>>(&fs::read(a_pfad)?).context("autoren.json")? {
            db.execute("INSERT OR REPLACE INTO autoren VALUES(?,?,?,?,?)", params![a.id, a.name, a.geboren, a.gestorben, a.leicht])?;
        }
    }
    let werke = ordner.join("werke");
    if !werke.is_dir() { return Ok(()) }
    let mut eintraege: Vec<_> = fs::read_dir(&werke)?.collect::<std::io::Result<_>>()?;
    eintraege.sort_by_key(|e| e.file_name());
    for e in eintraege {
        let o = e.path();
        if !o.is_dir() { continue }
        let name = o.file_name().unwrap().to_string_lossy().to_string();
        let lies = |n: &str| fs::read_to_string(o.join(n)).with_context(|| format!("Werk {name}: Datei {n} fehlt"));
        let w: Werk = serde_json::from_str(&lies("werk.json")?).with_context(|| format!("Werk {name}: werk.json"))?;
        let q: Quelle = serde_json::from_value(w.quelle.clone()).with_context(|| format!("Werk {name}: Quelle und Lizenz sind Pflicht"))?;
        if q.name.trim().is_empty() || q.url.trim().is_empty() || q.lizenz.trim().is_empty() { bail!("Werk {name}: Quelle und Lizenz sind Pflicht") }
        if !STATUS.contains(&w.uebertragung.status.as_str()) { bail!("Werk {name}: unbekannter Qualitätsstatus {}", w.uebertragung.status) }
        if w.uebertragung.status != "maschinell" && w.uebertragung.pruefungen.is_empty() { bail!("Werk {name}: Status {} braucht einen Prüfvermerk", w.uebertragung.status) }
        if w.uebertragung.lizenz.trim().is_empty() { bail!("Werk {name}: Lizenz der Übertragung fehlt") }
        if w.zugang != "frei" && w.zugang != "lizenz" { bail!("Werk {name}: unbekannter Zugang {}", w.zugang) }
        let original = abschnitte_lesen(&lies("original.md")?).with_context(|| format!("Werk {name}: original.md"))?;
        let leicht = abschnitte_lesen(&lies("leicht.md")?).with_context(|| format!("Werk {name}: leicht.md"))?;
        if original.is_empty() { bail!("Werk {name}: original.md ist leer") }
        for l in &leicht { if !original.iter().any(|o| o.0 == l.0) { bail!("Werk {name}: Abschnitt {} gibt es nur in leicht.md", l.0) } }
        db.execute("DELETE FROM abschnitte WHERE werk=?", [&w.id])?;
        db.execute("DELETE FROM beigaben WHERE werk=?", [&w.id])?;
        db.execute("DELETE FROM woerter WHERE werk=?", [&w.id])?;
        db.execute("DELETE FROM suche WHERE werk=?", [&w.id])?;
        db.execute("INSERT OR REPLACE INTO werke VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)", params![w.id, w.titel, w.autor, w.jahr, w.epoche, w.gattung,
            w.schwierigkeit, w.auszug, w.auszug_hinweis, w.quelle.to_string(), w.uebertragung.status, w.uebertragung.version,
            w.uebertragung.lizenz, w.uebertragung.urheber, Value::Array(w.uebertragung.pruefungen).to_string(), m.name, m.version, w.zugang])
            .with_context(|| format!("Werk {name}: Autor {} ist unbekannt", w.autor))?;
        db.execute("INSERT INTO suche VALUES(?,?,?,?)", params![w.id, "", "titel", w.titel])?;
        for (pos, (id, label, text)) in original.iter().enumerate() {
            let l = leicht.iter().find(|l| &l.0 == id).map(|l| l.2.clone()).unwrap_or_default();
            db.execute("INSERT INTO abschnitte VALUES(?,?,?,?,?,?)", params![w.id, id, pos as i64, label, text, l])?;
            db.execute("INSERT INTO suche VALUES(?,?,?,?)", params![w.id, id, "original", text])?;
            if !l.is_empty() { db.execute("INSERT INTO suche VALUES(?,?,?,?)", params![w.id, id, "leicht", ohne_marken(&l)])?; }
        }
        if let Ok(b) = lies("beigaben.md") {
            for (art, text) in beigaben_lesen(&b) {
                db.execute("INSERT INTO beigaben VALUES(?,?,?)", params![w.id, art, text])?;
                db.execute("INSERT INTO suche VALUES(?,?,?,?)", params![w.id, "", art, ohne_marken(&text)])?;
            }
        }
        if let Ok(j) = lies("woerter.json") {
            for x in serde_json::from_str::<Vec<Wort>>(&j).with_context(|| format!("Werk {name}: woerter.json"))? {
                db.execute("INSERT INTO woerter VALUES(?,?,?,?)", params![w.id, x.wort, x.erklaerung, x.symbol])?;
                db.execute("INSERT INTO suche VALUES(?,?,?,?)", params![w.id, "", "wort", format!("{} {}", x.wort, ohne_marken(&x.erklaerung))])?;
            }
        }
    }
    Ok(())
}

/// Baut eine neue `inhalt.db` aus den angegebenen Paketordnern. Schreibt zuerst in eine temporäre Datei.
pub fn db_aufbauen(paket_ordner: &[std::path::PathBuf], db_pfad: &Path) -> Result<()> {
    let tmp = db_pfad.with_extension("db.neu");
    let _ = fs::remove_file(&tmp);
    {
        let mut db = Connection::open(&tmp)?;
        db.execute_batch("PRAGMA foreign_keys=ON;")?;
        db.execute_batch(SCHEMA)?;
        let tx = db.transaction()?;
        for o in paket_ordner { paket_einlesen(&tx, o).with_context(|| format!("Paket in {}", o.display()))? }
        tx.commit()?;
    }
    fs::rename(&tmp, db_pfad)?;
    Ok(())
}

fn zeile_json(z: &rusqlite::Row, spalten: &[&str]) -> rusqlite::Result<Value> {
    let mut o = serde_json::Map::new();
    for (i, s) in spalten.iter().enumerate() {
        let v = match z.get_ref(i)? {
            rusqlite::types::ValueRef::Integer(n) => json!(n),
            rusqlite::types::ValueRef::Text(t) => json!(String::from_utf8_lossy(t)),
            rusqlite::types::ValueRef::Real(f) => json!(f),
            _ => Value::Null,
        };
        o.insert(s.to_string(), v);
    }
    Ok(Value::Object(o))
}

pub fn abfrage(db: &Connection, sql: &str, p: &[&dyn rusqlite::ToSql], spalten: &[&str]) -> Result<Vec<Value>> {
    let mut st = db.prepare(sql)?;
    let r = st.query_map(p, |z| zeile_json(z, spalten))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(r)
}

const WERK_SPALTEN: &[&str] = &["id", "titel", "autor", "autor_name", "jahr", "epoche", "gattung", "schwierigkeit", "auszug", "status", "zugang"];

/// Liste für die Bibliothek. `sortierung`: autor, epoche, gattung, schwierigkeit oder titel.
pub fn bibliothek(db: &Connection, sortierung: &str) -> Result<Vec<Value>> {
    let ordnung = match sortierung {
        "epoche" => "w.jahr, w.titel",
        "gattung" => "w.gattung, w.titel",
        "schwierigkeit" => "w.schwierigkeit, w.titel",
        "titel" => "w.titel",
        _ => "a.name, w.titel",
    };
    abfrage(db, &format!("SELECT w.id, w.titel, w.autor, a.name, w.jahr, w.epoche, w.gattung, w.schwierigkeit, w.auszug, w.status, w.zugang
        FROM werke w JOIN autoren a ON a.id = w.autor ORDER BY {ordnung} COLLATE NOCASE"), &[], WERK_SPALTEN)
}

/// Wie viele Abschnitte die Probe eines gesperrten Textes zeigt:
/// der Vorspann (Motto, Widmung, Zueignung, Vorrede) und danach der erste echte Abschnitt.
pub fn probe_laenge(abschnitte: &[Value]) -> usize {
    const VORSPANN: [&str; 5] = ["motto", "widmung", "zueignung", "vorrede", "vorwort"];
    let vorspann = abschnitte.iter().take_while(|a| {
        let l = a["label"].as_str().unwrap_or("").trim().to_lowercase();
        VORSPANN.iter().any(|v| l.starts_with(v))
    }).count();
    (vorspann + 1).min(abschnitte.len())
}

#[test]
fn probe_zeigt_erste_strophe_nach_dem_motto() {
    let ab = |l: &str| serde_json::json!({ "label": l });
    assert_eq!(probe_laenge(&[ab("Motto"), ab("Strophe 1"), ab("Strophe 2")]), 2);
    assert_eq!(probe_laenge(&[ab("Strophe 1"), ab("Strophe 2")]), 1);
    assert_eq!(probe_laenge(&[ab("Motto")]), 1);
    assert_eq!(probe_laenge(&[]), 0);
}

pub fn werk(db: &Connection, id: &str) -> Result<Value> {
    let mut w = abfrage(db, "SELECT w.id, w.titel, w.autor, a.name, w.jahr, w.epoche, w.gattung, w.schwierigkeit, w.auszug, w.status, w.zugang,
        w.auszug_hinweis, w.quelle, w.ue_version, w.ue_lizenz, w.ue_urheber, w.pruefungen, w.paket, w.paket_version, a.leicht, a.geboren, a.gestorben
        FROM werke w JOIN autoren a ON a.id = w.autor WHERE w.id = ?", &[&id],
        &[WERK_SPALTEN, &["auszug_hinweis", "quelle", "ue_version", "ue_lizenz", "ue_urheber", "pruefungen", "paket", "paket_version", "autor_leicht", "autor_geboren", "autor_gestorben"]].concat())?
        .pop().ok_or_else(|| anyhow!("Das Werk {id} gibt es nicht"))?;
    for k in ["quelle", "pruefungen"] {
        let roh = w[k].as_str().unwrap_or("null").to_string();
        w[k] = serde_json::from_str(&roh).unwrap_or(Value::Null);
    }
    w["abschnitte"] = json!(abfrage(db, "SELECT id, label, original, leicht FROM abschnitte WHERE werk = ? ORDER BY pos", &[&id], &["id", "label", "original", "leicht"])?);
    let mut b = serde_json::Map::new();
    for x in abfrage(db, "SELECT art, text FROM beigaben WHERE werk = ?", &[&id], &["art", "text"])? { b.insert(x["art"].as_str().unwrap().into(), x["text"].clone()); }
    w["beigaben"] = Value::Object(b);
    w["woerter"] = json!(abfrage(db, "SELECT wort, erklaerung, symbol FROM woerter WHERE werk = ? ORDER BY wort COLLATE NOCASE", &[&id], &["wort", "erklaerung", "symbol"])?);
    Ok(w)
}

/// Volltextsuche. Jedes Wort der Anfrage wird als Wortanfang gesucht.
pub fn suche(db: &Connection, anfrage: &str) -> Result<Vec<Value>> {
    let begriffe: Vec<String> = anfrage.split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty())
        .map(|s| format!("\"{}\"*", s.replace('"', ""))).collect();
    if begriffe.is_empty() { return Ok(vec![]) }
    abfrage(db, "SELECT s.werk, w.titel, a.name, s.abschnitt, s.art, snippet(suche, 3, '[', ']', ' … ', 12)
        FROM suche s JOIN werke w ON w.id = s.werk JOIN autoren a ON a.id = w.autor WHERE suche MATCH ? ORDER BY rank LIMIT 60",
        &[&begriffe.join(" ")], &["werk", "titel", "autor_name", "abschnitt", "art", "auszug"])
}

pub fn abschnitt_text(db: &Connection, werk: &str, abschnitt: &str) -> Result<Option<String>> {
    let mut st = db.prepare("SELECT leicht FROM abschnitte WHERE werk = ? AND id = ?")?;
    let mut r = st.query(params![werk, abschnitt])?;
    Ok(match r.next()? { Some(z) => Some(z.get(0)?), None => None })
}
