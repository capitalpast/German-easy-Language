//! Sorgfältig übersetzen: der Ablauf in 4 Schritten.
//!
//! 1. Vorbereiten (ohne Modell): Stücke bilden. Theater-Stücke erkennen: Die Namen vor den Reden stehen dann fest.
//! 2. Verstehen (Modell, ganzer Text): Art, Personen, Inhalt, und wer in welchem Stück spricht.
//! 3. Übertragen (Modell, Stück für Stück): mit dem Hintergrund aus Schritt 2 und dem Ende vom Stück davor.
//! 4. Prüfen und nachbessern: Regelprüfung (Form, `regeln`) und Inhalts-Prüfung (`treue`).
//!    Bei Funden bekommt das Modell 1 zweiten Versuch mit genauen Aufträgen. Was danach noch auffällt, zeigt die App als Hinweis.
//!
//! Warum: Der Prüfbericht vom 3.12.2026 fand in 9 von 11 Klassiker-Stellen kritische Inhaltsfehler. Ursachen waren vor allem:
//! Jedes Stück wurde ohne Zusammenhang übersetzt (Sprecher vertauscht, Personen erfunden), jeder Lauf war anders,
//! und die Regelprüfung sah nur die Form. Der Zufalls-Wert ist jetzt fest (siehe `modell::ZUFALLS_WERT`).
use crate::modell::{self, Server, Vorlagen};
use crate::regeln::{self, Bericht};
use crate::treue::{self, Befund, Bezug};
use anyhow::Result;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

/// Ein Stück zum Übersetzen.
#[derive(Clone, Debug, PartialEq)]
pub struct Teil {
    /// So zeigt die App das Original unter der Übersetzung.
    pub original: String,
    /// So bekommt das Modell das Stück. Beim Theater-Stück: „Faust: …“ vor jeder Rede.
    pub eingabe: String,
    /// Theater-Stück: Diese Personen sprechen in dem Stück, in der Reihen-Folge.
    pub koepfe: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Plan {
    /// gedicht, drama, geschichte, alltag oder prosa.
    pub art: String,
    pub teile: Vec<Teil>,
    /// Hinweise vor dem Übersetzen, zum Beispiel: Der Text ist nur ein Titel.
    pub warnungen: Vec<String>,
}

/// Was das Modell im Schritt „Verstehen“ über den ganzen Text sagt.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Verstaendnis {
    #[serde(default)] pub art: String,
    #[serde(default)] pub personen: Vec<Person>,
    #[serde(default)] pub inhalt: String,
    /// Für jedes Stück: Wer spricht? Fehlt beim Theater-Stück (die Namen stehen dort fest) und bei Stücken nach der Grenze für den Schritt.
    #[serde(default)] pub sprecher: Vec<Vec<String>>,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Person { pub name: String, #[serde(default)] pub wer: String }

/// Ein fertig übersetztes Stück.
#[derive(Serialize, Clone, Debug)]
pub struct Stueck {
    pub original: String,
    pub leicht: String,
    /// Regelprüfung (Form).
    pub bericht: Bericht,
    /// Inhalts-Prüfung: Was nach dem zweiten Versuch noch auffällt. Die App zeigt es als „Bitte prüfen“.
    pub hinweise: Vec<Befund>,
    /// Wort-Erklärungen vom Modell. Sie stehen nicht im Text, weil sie oft falsch sind. Die App zeigt sie getrennt.
    pub erklaerungen: Vec<String>,
    pub nachgebessert: bool,
    pub sekunden: f64,
}

/// Stand eines Übersetzungs-Auftrags. Die Oberfläche fragt ihn regelmäßig ab.
#[derive(Serialize, Clone, Debug, Default)]
pub struct Auftrag {
    pub zustand: String,
    /// vorbereiten, verstehen, uebertragen
    pub schritt: String,
    pub gesamt: usize,
    pub fertig: usize,
    pub stuecke: Vec<Stueck>,
    pub fehler: String,
    pub modell: String,
    /// gedicht, drama, geschichte, alltag oder prosa (so, wie die App den Text behandelt).
    pub art: String,
    pub verstaendnis: Option<Verstaendnis>,
    pub warnungen: Vec<String>,
}

/// So viele Wörter bekommt der Schritt „Verstehen“ höchstens. Mehr passt mit der Antwort nicht in den Speicher vom Modell (4096 Tokens).
const VERSTEHEN_WOERTER: usize = 1200;
/// Höchstens so viele Wörter hat ein Stück vom Theater-Stück.
const STUECK_WOERTER: usize = 70;

fn kopf_muster() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    // „Faust. Was ich kann!“, „MARGARETE: …“, „Mephistopheles (leise). …“, oder nur der Name in einer eigenen Zeile.
    R.get_or_init(|| Regex::new(r"^\s*(\p{Lu}\p{Ll}+(?:\s\p{Lu}\p{Ll}+)?|\p{Lu}{2,}(?:\s\p{Lu}{2,})?)\s*(?:\([^)]{0,60}\))?\s*[.:]\s*(.*)$").unwrap())
}
/// Wörter am Zeilen-Anfang, die kein Name sind.
const KEIN_NAME: &[&str] = &["Ja", "Nein", "Ach", "Oh", "O", "Und", "Aber", "Doch", "So", "Nun", "Da", "Gut", "Wohl", "Ha", "Wie", "Was", "Wer", "Warum", "Ende", "Szene",
    "Akt", "Aufzug", "Auftritt", "Kapitel", "Strophe", "Teil", "Hier", "Dort", "Jetzt", "Weh", "Halt", "Still", "Fort", "Komm", "Sieh", "Hört", "Hör", "Amen", "Gott"];

fn name_schoen(n: &str) -> String {
    if n.chars().all(|c| !c.is_lowercase()) {
        n.split_whitespace().map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_string() + &c.as_str().to_lowercase()).unwrap_or_default() }).collect::<Vec<_>>().join(" ")
    } else { n.to_string() }
}

/// Erkennt ein Theater-Stück: Vor den Reden stehen Namen („Faust. …“). Gibt die Reden zurück: (Name, Rede). Name leer: Bühnen-Anweisung.
pub fn theater_reden(text: &str) -> Option<Vec<(String, String)>> {
    let mut reden: Vec<(String, String)> = vec![];
    let mut koepfe = 0;
    for zeile in text.replace("\r\n", "\n").lines() {
        let z = zeile.trim();
        if z.is_empty() { continue }
        match kopf_muster().captures(z) {
            Some(c) if !KEIN_NAME.contains(&name_schoen(&c[1]).as_str()) && !["Ein", "Eine", "Der", "Die", "Das", "Im", "In", "Am", "Vor"].contains(&name_schoen(&c[1]).split(' ').next().unwrap_or("")) => {
                koepfe += 1;
                reden.push((name_schoen(&c[1]), c[2].trim().to_string()));
            }
            _ => match reden.last_mut() {
                // Eine Zeile ohne Namen gehört zur Rede davor. Vor der ersten Rede ist sie eine Bühnen-Anweisung.
                Some((_, r)) => { if !r.is_empty() { r.push(' ') } r.push_str(z) }
                None => reden.push((String::new(), z.to_string())),
            },
        }
    }
    let mut zaehler: std::collections::HashMap<String, usize> = Default::default();
    for (n, _) in &reden { if !n.is_empty() { *zaehler.entry(n.clone()).or_default() += 1 } }
    // Ein Name, der nur einmal ganz am Anfang steht, ist meist der Ort der Szene („Nacht.“, „Marthens Garten.“).
    if let Some((n, r)) = reden.first().cloned() {
        if !n.is_empty() && zaehler.get(&n) == Some(&1) { reden[0] = (String::new(), format!("{n}. {r}").trim().to_string()); koepfe -= 1; zaehler.remove(&n); }
    }
    let mehrfach = zaehler.values().filter(|&&k| k >= 2).count();
    // Mindestens 2 Personen sprechen mehrmals, und die meisten Absätze sind Reden.
    let absaetze = text.split("\n\n").filter(|a| !a.trim().is_empty()).count().max(1);
    if koepfe >= 3 && mehrfach >= 2 && koepfe * 2 >= absaetze.min(koepfe * 2) { Some(reden) } else { None }
}

/// Schritt 1: Stücke bilden.
pub fn planen(text: &str, textsorte: &str) -> Plan {
    let mut warnungen = vec![];
    let woerter = regeln::wortzahl(text);
    let autor = ["goethe", "schiller", "lessing", "heine", "kleist", "hölderlin", "fontane", "eichendorff", "büchner", "storm", "kafka", "rilke", "droste", "mörike", "uhland"]
        .iter().any(|a| text.to_lowercase().contains(a));
    if woerter < 20 && (autor || !text.contains(['.', '!', '?'])) { warnungen.push("nur_titel".to_string()) }

    if textsorte != "alltag" {
        if let Some(reden) = theater_reden(text) {
            let mut teile: Vec<Teil> = vec![];
            let mut stueck: Vec<(String, String)> = vec![];
            let mut n = 0;
            let fertig = |stueck: &mut Vec<(String, String)>, teile: &mut Vec<Teil>| {
                if stueck.is_empty() { return }
                let eingabe = stueck.iter().map(|(k, r)| if k.is_empty() { r.clone() } else { format!("{k}: {r}") }).collect::<Vec<_>>().join("\n");
                let original = stueck.iter().map(|(k, r)| if k.is_empty() { r.clone() } else { format!("{k}. {r}") }).collect::<Vec<_>>().join("\n\n");
                let mut koepfe: Vec<String> = vec![];
                for (k, _) in stueck.iter() { if !k.is_empty() && !koepfe.contains(k) { koepfe.push(k.clone()) } }
                teile.push(Teil { original, eingabe, koepfe });
                stueck.clear();
            };
            for (name, rede) in reden {
                // Lange Reden an Satz-Grenzen teilen. Jedes Teil behält den Namen.
                let mut teil_reden = vec![];
                let mut aktuell = String::new();
                for s in regeln::saetze(&rede) {
                    if !aktuell.is_empty() && regeln::wortzahl(&aktuell) + regeln::wortzahl(&s) > STUECK_WOERTER { teil_reden.push(std::mem::take(&mut aktuell)) }
                    if !aktuell.is_empty() { aktuell.push(' ') }
                    aktuell.push_str(&s);
                }
                if !aktuell.is_empty() || teil_reden.is_empty() { teil_reden.push(aktuell) }
                for r in teil_reden {
                    let w = regeln::wortzahl(&r);
                    if n > 0 && n + w > STUECK_WOERTER { fertig(&mut stueck, &mut teile); n = 0 }
                    stueck.push((name.clone(), r)); n += w;
                }
            }
            fertig(&mut stueck, &mut teile);
            return Plan { art: "drama".into(), teile, warnungen };
        }
    }
    let art = match textsorte { "gedicht" | "alltag" | "geschichte" => textsorte, _ => "prosa" }.to_string();
    let teile = modell::segmente(text, textsorte).into_iter().map(|s| Teil { original: s.clone(), eingabe: s, koepfe: vec![] }).collect();
    Plan { art, teile, warnungen }
}

/// Schema für die Antwort im Schritt „Verstehen“, als JSON-Text. Die Reihen-Folge der Felder ist Absicht (siehe `Server::frage_mit`).
fn schema_verstehen(teile: usize, mit_sprechern: bool) -> String {
    let sprecher = if mit_sprechern {
        format!(r#","sprecher":{{"type":"array","minItems":{teile},"maxItems":{teile},"items":{{"type":"array","maxItems":4,"items":{{"type":"string","maxLength":40}}}}}}"#)
    } else { String::new() };
    let pflicht = if mit_sprechern { r#"["art","personen","inhalt","sprecher"]"# } else { r#"["art","personen","inhalt"]"# };
    format!(r#"{{"type":"object","properties":{{"art":{{"type":"string","enum":["Ballade","Gedicht","Theater-Stück","Brief","Erzählung","Sach-Text"]}},"personen":{{"type":"array","maxItems":8,"items":{{"type":"object","properties":{{"name":{{"type":"string","maxLength":40}},"wer":{{"type":"string","maxLength":80}}}},"required":["name","wer"]}}}},"inhalt":{{"type":"string","maxLength":500}}{sprecher}}},"required":{pflicht}}}"#)
}

/// Schritt 2: Das Modell liest den ganzen Text und sagt kurz, worum es geht und wer spricht.
/// Kein Ergebnis (zum Beispiel kaputtes JSON): Die Übersetzung läuft trotzdem, nur ohne diesen Hintergrund.
pub fn verstehen(s: &Server, v: &Vorlagen, plan: &Plan) -> Option<Verstaendnis> {
    if plan.teile.len() < 2 || plan.art == "alltag" { return None }
    let mut eingabe = vec![];
    let mut woerter = 0;
    for (i, t) in plan.teile.iter().enumerate() {
        woerter += regeln::wortzahl(&t.eingabe);
        if i > 0 && woerter > VERSTEHEN_WOERTER { break }
        eingabe.push(format!("[Teil {}]\n{}", i + 1, t.eingabe));
    }
    let mit_sprechern = plan.art != "drama";
    let (system, auftrag) = v.verstehen.split_once("\n---\n").unwrap_or(("", v.verstehen.as_str()));
    let mut nachrichten = vec![];
    if !system.trim().is_empty() { nachrichten.push(json!({"role": "system", "content": system.trim()})) }
    nachrichten.push(json!({"role": "user", "content": auftrag.replace("{{text}}", &eingabe.join("\n\n")).trim()}));
    let antwort = s.frage_mit(&nachrichten, 700, Some(0.0), Some(&schema_verstehen(eingabe.len(), mit_sprechern))).ok()?;
    let mut vs: Verstaendnis = serde_json::from_str(antwort.trim()).ok()?;
    vs.personen.retain(|p| !p.name.trim().is_empty());
    for p in vs.personen.iter_mut() { p.name = p.name.trim().to_string(); p.wer = p.wer.trim().trim_end_matches('.').to_string(); }
    // Ist die Antwort an der Längen-Grenze abgeschnitten, bleibt nur, was bis zum letzten ganzen Satz steht.
    vs.inhalt = modell::bis_satzende(vs.inhalt.trim());
    if !mit_sprechern { vs.sprecher.clear() }
    Some(vs)
}

/// Personen für Hintergrund und Prüfung: aus dem Schritt „Verstehen“, beim Theater-Stück auch alle Namen vor den Reden.
fn personen(plan: &Plan, vs: Option<&Verstaendnis>) -> Vec<(String, String)> {
    let mut p: Vec<(String, String)> = vs.map(|v| v.personen.iter().map(|x| (x.name.clone(), x.wer.clone())).collect()).unwrap_or_default();
    for t in &plan.teile { for k in &t.koepfe { if !p.iter().any(|(n, _)| n == k) { p.push((k.clone(), String::new())) } } }
    p
}

/// Der Original-Text bis einschließlich Stück i.
fn bis_hier(plan: &Plan, i: usize) -> String { plan.teile[..=i].iter().map(|t| t.original.as_str()).collect::<Vec<_>>().join("\n") }

fn sprecher_im_teil(plan: &Plan, i: usize, vs: Option<&Verstaendnis>) -> Vec<String> {
    if !plan.teile[i].koepfe.is_empty() { return plan.teile[i].koepfe.clone() }
    // Nur Personen, die bis hier im Original schon vorkommen. Sonst trägt ein Irrtum aus Schritt 2 eine Person nach vorn,
    // die erst später auftritt (Bürgschaft: „Philostratus“ spricht schon in Strophe 4).
    let bis = bis_hier(plan, i);
    vs.and_then(|v| v.sprecher.get(i)).map(|l| l.iter().map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty() && !x.to_lowercase().starts_with("erzähler") && treue::kommt_vor(x, &bis)).collect()).unwrap_or_default()
}

/// Personen für den Hintergrund von Stück i: die hier oder im Stück davor vorkommen, und die, die hier sprechen.
/// Mehr nicht. Sonst setzt das Modell eine Person aus der Liste dort ein, wo das Original nur „er“ oder „seinen Herrn“ sagt
/// (Werther, Ende: „Der Bediente sieht Lotte auf dem Boden liegen.“).
fn personen_hier(plan: &Plan, i: usize, vs: Option<&Verstaendnis>) -> Vec<(String, String)> {
    let nah = plan.teile[i.saturating_sub(1)..=i].iter().map(|t| t.original.as_str()).collect::<Vec<_>>().join("\n");
    let sprecher = sprecher_im_teil(plan, i, vs);
    personen(plan, vs).into_iter().filter(|(n, _)| treue::kommt_vor(n, &nah) || sprecher.contains(n)).collect()
}

/// Der Hintergrund für ein Stück, aus der Vorlage `hintergrund.md`.
/// Ein Absatz der Vorlage fällt weg, wenn ein Platzhalter darin leer ist.
pub fn hintergrund(v: &Vorlagen, plan: &Plan, i: usize, vs: Option<&Verstaendnis>, vorher: &str) -> String {
    let p = personen_hier(plan, i, vs);
    if plan.teile.len() < 2 && p.is_empty() { return String::new() }
    // Nur die Namen, ohne die Beschreibung aus Schritt 2. Eine falsche Beschreibung („Der Alte: der ermordete Herr“,
    // „Philostratus: der Freund von Möros“) zieht sich sonst durch alle Stücke. Die App zeigt die Beschreibung im Ergebnis.
    let personen_text = p.iter().map(|(n, _)| format!("- {n}")).collect::<Vec<_>>().join("\n");
    let vorher_text = vorher.lines().filter(|z| !z.trim().is_empty()).collect::<Vec<_>>();
    let werte = [
        ("{{nr}}", (i + 1).to_string()), ("{{gesamt}}", plan.teile.len().to_string()),
        ("{{art}}", vs.map(|x| x.art.clone()).unwrap_or_default()), ("{{inhalt}}", vs.map(|x| x.inhalt.clone()).unwrap_or_default()),
        ("{{personen}}", personen_text), ("{{sprecher}}", sprecher_im_teil(plan, i, vs).join(", dann ")),
        ("{{vorher}}", vorher_text[vorher_text.len().saturating_sub(4)..].join("\n")),
    ];
    let absaetze: Vec<String> = v.hintergrund.trim().split("\n\n").filter_map(|a| {
        let mut a = a.to_string();
        for (marke, wert) in &werte {
            if a.contains(marke) { if wert.trim().is_empty() { return None } a = a.replace(marke, wert.trim()) }
        }
        Some(a)
    }).collect();
    format!("{}\n\n", absaetze.join("\n\n"))
}

/// Manchmal schreibt das Modell Zeilen vom Stück davor noch einmal ab (sie stehen im Hintergrund).
/// Stehen 2 oder mehr der letzten Zeilen vom Stück davor wörtlich in der Antwort, fallen sie weg
/// (Glocke, Teil 2: „Das Feuer lässt die Fessel fallen.“ und „Die freie Tochter der Natur kommt.“ zweimal).
/// Eine einzelne gleiche Zeile bleibt: Das kann ein Kehrreim sein.
fn ohne_wiederholung(text: &str, vorher: &str) -> String {
    let alt: Vec<&str> = vorher.lines().map(str::trim).filter(|z| !z.is_empty()).collect();
    let alt = &alt[alt.len().saturating_sub(4)..];
    let doppelt = |z: &str| alt.contains(&z.trim());
    let zeilen: Vec<&str> = text.lines().collect();
    let anzahl = zeilen.iter().filter(|z| doppelt(z)).count();
    if anzahl < 2 || anzahl == zeilen.iter().filter(|z| !z.trim().is_empty()).count() { return text.to_string() }
    let rest: Vec<&str> = zeilen.into_iter().filter(|z| !doppelt(z)).collect();
    rest.join("\n").trim_matches('\n').replace("\n\n\n", "\n\n")
}

/// Schritt 3 und 4 für ein Stück: übertragen, prüfen, vielleicht nachbessern.
fn stueck(s: &Server, v: &Vorlagen, plan: &Plan, i: usize, vs: Option<&Verstaendnis>, vorher: &str, ganz: &str, glossar: &[(String, String)]) -> Result<Stueck> {
    let start = Instant::now();
    let teil = &plan.teile[i];
    let max_tokens = (regeln::wortzahl(&teil.eingabe) as u32 * 12).clamp(300, 1400); // Leichte Sprache ist oft doppelt so lang wie das Original
    let mut gespraech = modell::nachrichten(v, &plan.art, &teil.eingabe, glossar, &hintergrund(v, plan, i, vs, vorher));
    let roh = ohne_wiederholung(&modell::aufraeumen(&s.frage(&gespraech, max_tokens)?), vorher);
    let (mut leicht, mut erklaerungen) = treue::erklaerungen_trennen(&roh);
    let bezug = Bezug { original: &teil.eingabe, ganz, personen: personen(plan, vs), sprecher: sprecher_im_teil(plan, i, vs).into_iter().filter(|_| teil.koepfe.is_empty()).collect(),
        koepfe: teil.koepfe.clone() };
    let mut bericht = regeln::pruefen(&leicht, glossar);
    let mut hinweise = treue::pruefen(&leicht, &bezug);
    let mut nachgebessert = false;
    let inhalt_fehler = treue::zum_nachbessern(&hinweise);
    if (bericht.verstoesse > 0 || inhalt_fehler > 0) && !leicht.is_empty() {
        // Zuerst die Inhaltsfehler, dann die Form. Höchstens 8 Aufträge, sonst verliert das kleine Modell den Überblick.
        let mut probleme: Vec<String> = hinweise.iter().filter(|h| h.nachbessern).map(|h| format!("- {}", h.auftrag)).collect();
        probleme.extend(bericht.befunde.iter().filter(|b| b.stufe == "verstoss").map(|b| format!("- „{}“: {}", b.stelle, b.hinweis)));
        probleme.truncate(8);
        gespraech.push(json!({"role": "assistant", "content": roh}));
        gespraech.push(json!({"role": "user", "content": v.reparatur.replace("{{original}}", &teil.eingabe).replace("{{leicht}}", &leicht).replace("{{probleme}}", &probleme.join("\n"))}));
        if let Ok(a) = s.frage(&gespraech, max_tokens) {
            let (neu, neu_erkl) = treue::erklaerungen_trennen(&ohne_wiederholung(&modell::aufraeumen(&a), vorher));
            let neu_bericht = regeln::pruefen(&neu, glossar);
            let neu_hinweise = treue::pruefen(&neu, &bezug);
            let neu_fehler = treue::zum_nachbessern(&neu_hinweise);
            // Nur übernehmen, wenn es wirklich besser ist und nichts Wesentliches verloren ging.
            let besser = neu_fehler < inhalt_fehler || (neu_fehler == inhalt_fehler && neu_bericht.verstoesse < bericht.verstoesse);
            if !neu.is_empty() && besser && neu_bericht.woerter * 10 >= bericht.woerter * 6 {
                leicht = neu; erklaerungen = neu_erkl; bericht = neu_bericht; hinweise = neu_hinweise; nachgebessert = true;
            }
        }
    }
    Ok(Stueck { original: teil.original.clone(), leicht, bericht, hinweise, erklaerungen, nachgebessert, sekunden: (start.elapsed().as_secs_f64() * 10.0).round() / 10.0 })
}

/// Übersetzt einen Text mit allen 4 Schritten. `melden` bekommt nach jedem Schritt den Zwischenstand. `abbruch` beendet die Arbeit nach dem laufenden Stück.
pub fn text_uebersetzen(s: &Server, v: &Vorlagen, textsorte: &str, text: &str, glossar: &[(String, String)], abbruch: &AtomicBool, mut melden: impl FnMut(&Auftrag)) -> Auftrag {
    let plan = planen(text, textsorte);
    let mut a = Auftrag { zustand: "laeuft".into(), schritt: "verstehen".into(), gesamt: plan.teile.len(), modell: s.modell.id.clone(), art: plan.art.clone(),
        warnungen: plan.warnungen.clone(), ..Default::default() };
    melden(&a);
    let vs = verstehen(s, v, &plan);
    a.verstaendnis = vs.clone();
    a.schritt = "uebertragen".into();
    melden(&a);
    let mut vorher = String::new();
    for i in 0..plan.teile.len() {
        if abbruch.load(Ordering::Relaxed) { a.zustand = "abgebrochen".into(); melden(&a); return a }
        match stueck(s, v, &plan, i, vs.as_ref(), &vorher, text, glossar) {
            Ok(st) => { vorher = st.leicht.clone(); a.stuecke.push(st); a.fertig += 1; melden(&a) }
            Err(e) => { a.zustand = "fehler".into(); a.fehler = format!("{e:#}"); melden(&a); return a }
        }
    }
    a.zustand = "fertig".into(); a.schritt = "fertig".into(); melden(&a);
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    const GRETCHEN: &str = "Margarete. Versprich mir, Heinrich!\n\nFaust. Was ich kann!\n\nMargarete. Nun sag’, wie hast du’s mit der Religion? Du bist ein herzlich guter Mann, allein ich glaub’, du hält’st nicht viel davon.\n\nFaust. Laß das, mein Kind! du fühlst, ich bin dir gut.\n\nMargarete. Das ist nicht recht, man muß d’ran glauben!\n\nFaust. Muß man?";

    #[test] fn theater_stueck_wird_erkannt() {
        let r = theater_reden(GRETCHEN).unwrap();
        assert_eq!(r.len(), 6);
        assert_eq!(r[0], ("Margarete".to_string(), "Versprich mir, Heinrich!".to_string()));
        let p = planen(GRETCHEN, "geschichte");
        assert_eq!(p.art, "drama");
        assert!(p.teile[0].eingabe.starts_with("Margarete: Versprich mir, Heinrich!\nFaust: Was ich kann!"), "{:?}", p.teile[0]);
        assert_eq!(p.teile[0].koepfe, vec!["Margarete", "Faust"]);
        // Namen in Groß-Buchstaben und Namen in eigener Zeile.
        let r = theater_reden("FAUST.\nWer bist du?\nMEPHISTOPHELES.\nEin Teil von jener Kraft.\nFAUST.\nWas ist gemeint?\nMEPHISTOPHELES.\nIch bin der Geist.").unwrap();
        assert_eq!(r[1], ("Mephistopheles".to_string(), "Ein Teil von jener Kraft.".to_string()));
    }
    #[test] fn gedicht_und_prosa_sind_kein_theater() {
        let erl = "Wer reitet so spät durch Nacht und Wind?\nEs ist der Vater mit seinem Kind;\n\nMein Sohn, was birgst du so bang dein Gesicht? —\nSiehst, Vater, du den Erlkönig nicht?";
        assert!(theater_reden(erl).is_none());
        assert_eq!(planen(erl, "gedicht").art, "gedicht");
        let brief = "Ach. Wie froh bin ich, daß ich weg bin! Bester Freund, was ist das Herz des Menschen!\n\nNein. Ich weiß, du verzeihst mir’s.";
        assert!(theater_reden(brief).is_none());
        // Eine Bühnen-Anweisung am Anfang gehört dazu, ist aber keine Rede.
        let r = theater_reden(&format!("Ein Garten.\n{GRETCHEN}")).unwrap();
        assert_eq!(r[0].0, "");
    }
    #[test] fn schema_ist_gueltiges_json_in_fester_reihenfolge() {
        let s = schema_verstehen(3, true);
        let v: Value = serde_json::from_str(&s).unwrap();
        assert_eq!(v["properties"]["sprecher"]["minItems"], 3);
        let (a, p, i, sp) = (s.find("\"art\"").unwrap(), s.find("\"personen\"").unwrap(), s.find("\"inhalt\"").unwrap(), s.find("\"sprecher\"").unwrap());
        assert!(a < p && p < i && i < sp);
        assert!(serde_json::from_str::<Value>(&schema_verstehen(2, false)).unwrap()["properties"].get("sprecher").is_none());
    }
    #[test] fn nur_ein_titel_gibt_eine_warnung() {
        assert_eq!(planen("Johann Wolfgang von Goethe\nDie Nachtigall am Brunnen\n(Ballade, 1784)", "gedicht").warnungen, vec!["nur_titel"]);
        assert!(planen("Ueber allen Gipfeln\nIst Ruh’,\nIn allen Wipfeln\nSpürest du\nKaum einen Hauch;\nDie Vögelein schweigen im Walde.\nWarte nur, balde\nRuhest du auch.", "gedicht").warnungen.is_empty());
    }
    #[test] fn wiederholte_zeilen_vom_stueck_davor_fallen_weg() {
        let vorher = "Das Feuer wird gefährlich.\nDas Feuer lässt die Fessel fallen.\nDie freie Tochter der Natur kommt.";
        // So kam es im Prüfkorpus: 1 neue Zeile, dann 2 Zeilen vom Stück davor, dann der eigentliche Text.
        assert_eq!(ohne_wiederholung("Das Feuer ist jetzt sehr gefährlich.\nDas Feuer lässt die Fessel fallen.\nDie freie Tochter der Natur kommt.\n\nEin Warnruf kommt.\nDas Feuer wächst.", vorher),
            "Das Feuer ist jetzt sehr gefährlich.\n\nEin Warnruf kommt.\nDas Feuer wächst.");
        // 1 gleiche Zeile bleibt (Kehrreim). Besteht die Antwort nur aus Wiederholung, bleibt sie, damit die Prüfung sie meldet.
        assert_eq!(ohne_wiederholung("Ein Warnruf kommt.\nDie freie Tochter der Natur kommt.", vorher), "Ein Warnruf kommt.\nDie freie Tochter der Natur kommt.");
        assert_eq!(ohne_wiederholung("Das Feuer lässt die Fessel fallen.\nDie freie Tochter der Natur kommt.", vorher), "Das Feuer lässt die Fessel fallen.\nDie freie Tochter der Natur kommt.");
    }
    #[test] fn vorlagen_mit_windows_zeilenenden() {
        // Unter Windows checkt Git die Vorlagen mit \r\n aus. Der Hintergrund muss trotzdem in Absätze zerfallen.
        let quelle = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../inhalte/modell-basis/vorlagen");
        let ziel = std::env::temp_dir().join(format!("ls-crlf-{}", std::process::id()));
        std::fs::create_dir_all(ziel.join("vorlagen")).unwrap();
        for e in std::fs::read_dir(&quelle).unwrap() {
            let e = e.unwrap();
            let t = std::fs::read_to_string(e.path()).unwrap().replace("\r\n", "\n").replace('\n', "\r\n");
            std::fs::write(ziel.join("vorlagen").join(e.file_name()), t).unwrap();
        }
        let v = modell::vorlagen_laden(&ziel).unwrap();
        std::fs::remove_dir_all(&ziel).ok();
        assert!(!v.hintergrund.contains('\r') && !v.verstehen.contains('\r') && !v.system.contains('\r'));
        let plan = planen("Der Vater reitet.\nNoch eine Zeile.\n\nDer Erlkönig ruft.\nUnd noch eine.", "gedicht");
        let vs = Verstaendnis { personen: vec![Person { name: "Vater".into(), wer: String::new() }], inhalt: "Ein Vater reitet.".into(), ..Default::default() };
        let h = hintergrund(&v, &plan, 0, Some(&vs), "");
        assert!(h.contains("- Vater\n") && !h.contains("So endet der Teil davor"), "{h}");
    }
    #[test] fn hintergrund_laesst_leere_teile_weg() {
        let ordner = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../inhalte/modell-basis");
        let v = modell::vorlagen_laden(&ordner).unwrap();
        let plan = planen("Der Vater reitet durch die Nacht.\nNoch eine Zeile.\n\nDer Erlkönig ruft das Kind.\nUnd noch eine.", "gedicht");
        assert_eq!(plan.teile.len(), 2);
        let vs = Verstaendnis { art: "Ballade".into(), personen: vec![Person { name: "Vater".into(), wer: "Der Vater vom Kind".into() }, Person { name: "Erlkönig".into(), wer: "Ein Geist".into() }],
            inhalt: "Ein Vater reitet.".into(), sprecher: vec![vec!["Erzähler".into()], vec!["Erlkönig".into(), "Kind".into()]] };
        let h1 = hintergrund(&v, &plan, 0, Some(&vs), "");
        assert!(h1.contains("Das ist Teil 1 von 2.") && h1.contains("- Vater\n") && h1.contains("Ein Vater reitet."), "{h1}");
        assert!(!h1.contains("In diesem Teil spricht") && !h1.contains("So endet der Teil davor") && !h1.contains("{{"), "{h1}");
        // Der Erlkönig kommt erst in Teil 2 vor. In Teil 1 steht er noch nicht im Hintergrund.
        assert!(!h1.contains("Erlkönig"), "{h1}");
        let h2 = hintergrund(&v, &plan, 1, Some(&vs), "Der Vater sagt: Das ist Nebel.\nDer Sohn hat Angst.");
        assert!(h2.contains("In diesem Teil spricht: Erlkönig, dann Kind.") && h2.contains("Der Sohn hat Angst.\n") && h2.contains("- Erlkönig\n") && !h2.contains("Geist"), "{h2}");
        // Eine Person, die nur in einem früheren Stück vorkommt und hier nicht spricht, steht nicht im Hintergrund.
        let plan3 = planen("Der Vater reitet durch die Nacht.\nNoch eine Zeile.\n\nDer Erlkönig ruft das Kind.\nUnd noch eine.\n\nDer Wind weht.\nNoch eine Zeile.", "gedicht");
        let vs3 = Verstaendnis { sprecher: vec![vec![], vec![], vec!["Kind".into()]], ..vs.clone() };
        let h3 = hintergrund(&v, &plan3, 2, Some(&vs3), "");
        assert!(h3.contains("- Erlkönig\n") && !h3.contains("- Vater"), "{h3}");
        // Ein Sprecher, der bis hier nicht vorkommt, fällt weg (Bürgschaft: „Philostratus“ in Strophe 4).
        let vs2 = Verstaendnis { sprecher: vec![vec![], vec!["Philostratus".into(), "Kind".into()]], ..vs.clone() };
        assert!(hintergrund(&v, &plan, 1, Some(&vs2), "").contains("In diesem Teil spricht: Kind."));
        // Ohne Verstehen und mit nur 1 Stück: kein Hintergrund.
        let eins = planen("Nur ein kurzer Absatz mit einigen Wörtern darin.", "prosa");
        assert_eq!(hintergrund(&v, &eins, 0, None, ""), "");
    }
}
