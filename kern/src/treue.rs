//! Inhalts-Prüfung ohne Sprachmodell: Stimmt die Übersetzung noch mit dem Original überein?
//! Die Regelprüfung (`regeln`) prüft nur die Form. Diese Prüfung sucht die Inhaltsfehler, die der Prüfbericht vom 3.12.2026
//! bei der Live-Übersetzung gefunden hat: falsche Sprecher, erfundene Personen, umgedrehte Aussagen, neues „vielleicht“,
//! fehlende Personen, alte Wörter aus dem Original und falsche Wort-Erklärungen vom Modell.
//! Sie arbeitet mit Mustern und Wort-Vergleichen. Sie findet nicht jeden Fehler. Ein Mensch muss das Ergebnis weiter prüfen.
use crate::regeln;
use regex::Regex;
use serde::Serialize;
use std::collections::HashSet;
use std::sync::OnceLock;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Befund {
    /// Kurzname, zum Beispiel "neue_person".
    pub regel: &'static str,
    /// Die Stelle in der Übersetzung.
    pub stelle: String,
    /// Erklärung für Menschen, in einfacher Sprache.
    pub hinweis: String,
    /// Auftrag an das Sprach-Modell für den zweiten Versuch.
    #[serde(skip)]
    pub auftrag: String,
    /// Ist der Fund sicher genug für einen zweiten Versuch? Sonst zeigt die App ihn nur als Hinweis.
    pub nachbessern: bool,
}

/// Was die Prüfung über das Original weiß.
#[derive(Default, Debug, Clone)]
pub struct Bezug<'a> {
    /// Das Stück aus dem Original, so wie das Modell es bekommen hat.
    pub original: &'a str,
    /// Der ganze Text. Personen aus anderen Stücken sind nicht erfunden.
    pub ganz: &'a str,
    /// Personen aus dem Schritt „Verstehen“ oder aus dem Theater-Stück: Name und Beschreibung.
    pub personen: Vec<(String, String)>,
    /// Wer laut Schritt „Verstehen“ in diesem Stück spricht. Leer: unbekannt.
    pub sprecher: Vec<String>,
    /// Theater-Stück: Diese Personen sprechen in diesem Stück. Ihre Namen sind fest.
    pub koepfe: Vec<String>,
}

/// Wörter für Personen. Wörter in einer Gruppe gelten als gleiche Person: „Knabe“ im Original darf „Junge“ in der Übersetzung sein.
const PERSONEN: &[&[&str]] = &[
    &["Kind", "Kinder", "Knabe", "Knaben", "Junge", "Jungen", "Sohn", "Söhne", "Bub", "Buben"],
    &["Mann", "Männer", "Herr", "Herren", "Kerl"],
    &["Frau", "Frauen", "Weib", "Weiber", "Dame", "Damen", "Gattin", "Ehefrau"],
    &["Mädchen", "Maid", "Jungfrau", "Mägdlein", "Tochter", "Töchter"],
    &["Vater", "Väter", "Papa"],
    &["Mutter", "Mütter", "Mama"],
    &["Bruder", "Brüder"],
    &["Schwester", "Schwestern"],
    &["König", "Könige", "Königin", "Fürst", "Fürsten", "Herrscher", "Tyrann", "Kaiser", "Prinz", "Prinzessin"],
    &["Ritter"],
    &["Gott", "Götter", "Göttin"],
    &["Teufel", "Satan", "Dämon"],
    &["Geist", "Geister", "Gespenst"],
    &["Dichter", "Dichterin"],
    &["Nachbar", "Nachbarn", "Nachbarin"],
    &["Freund", "Freunde", "Freundin"],
    &["Priester", "Pfarrer", "Pfaffe", "Pfaffen"],
    &["Diener", "Knecht", "Magd"],
    &["Bauer", "Bauern"],
    &["Soldat", "Soldaten"],
    &["Räuber", "Dieb", "Diebe"],
    &["Held", "Helden"],
    &["Löwe", "Löwen"],
    &["Wolf", "Wölfe"],
    &["Hexe", "Hexen"],
    &["Engel"],
];

/// Wörter, die heute rassistisch und verletzend sind. Sie stehen in manchen Klassikern. Es zählt der Anfang vom Wort.
const VERLETZEND: &[&str] = &["mohr", "hottentott", "neger", "zigeuner", "kaffer"];

/// Alte Schreibungen, die in Leichter Sprache nicht stehen sollen.
const ALTE_WOERTER: &[&str] = &["muß", "mußt", "daß", "laß", "seyn", "bey", "thun", "thut", "thor", "theil", "thür", "giebt", "gieng", "ward", "itzt", "jetzo", "ehrest",
    "that", "thaten", "gethan", "muth", "noth", "roth", "rath", "werth", "thal", "thräne", "thränen", "theuer", "eilfe", "zwölfe", "sechse"];
/// Wörter mit „ey“, die auch heute so geschrieben werden. Sonst ist „ey“ alte Schreibung („parteylich“, „bey“).
const EY_HEUTE: &[&str] = &["hey", "jockey", "hockey", "volleyball", "keyboard", "whiskey", "turkey"];

const VERNEINUNG: &[&str] = &["nicht", "kein", "keine", "keinen", "keinem", "keiner", "keines", "nie", "niemals", "nichts", "niemand", "niemanden", "nirgends", "weder", "nimmer", "nein"];
/// Wörter für „unsicher“ oder „vielleicht“ im Original. Leichte Sprache schreibt dafür „vielleicht“ (Regel 7 im Auftrag).
const UNSICHER: &[&str] = &["vielleicht", "wohl", "kaum", "scheint", "scheinen", "schien", "mag", "mögen", "möglich", "könnte", "könnten", "dürfte", "würde", "würden",
    "wäre", "wären", "hätte", "hätten", "ob", "etwa", "wahrscheinlich", "vermutlich", "wenn", "falls", "sofern", "wann", "kann", "können"];
/// Häufige Wörter, die für den Vergleich von Sätzen nichts sagen.
const FUELLWOERTER: &[&str] = &["aber", "auch", "doch", "noch", "schon", "nur", "sehr", "mehr", "alle", "alles", "dann", "denn", "dass", "daß", "oder", "wie", "was", "wer", "warum",
    "eine", "einen", "einem", "einer", "eines", "der", "die", "das", "den", "dem", "des", "und", "mit", "von", "für", "auf", "aus", "bei", "bey", "nach", "über", "unter",
    "ist", "sind", "war", "waren", "hat", "haben", "hatte", "wird", "werden", "sein", "seyn", "bin", "bist", "ich", "mich", "mir", "dich", "dir", "wir", "uns", "ihr", "euch",
    "sie", "ihn", "ihm", "ihnen", "sich", "mein", "meine", "meinen", "meinem", "meiner", "dein", "deine", "deinen", "deinem", "sein", "seine", "seinen", "seinem", "seiner",
    "ihre", "ihren", "ihrem", "unser", "unsere", "diese", "dieser", "dieses", "diesem", "diesen", "jene", "jener", "hier", "dort", "jetzt", "nun", "immer", "wieder",
    "sagt", "sagte", "sagen", "fragt", "fragte", "fragen", "ruft", "antwortet", "spricht", "zum", "zur", "vom", "beim", "ins", "ans", "durch", "gegen", "ohne", "einmal",
    "etwas", "ganz", "viel", "viele", "so", "da", "wo", "als", "wenn", "weil", "dass", "ob"];

struct Muster { sprecher: Regex, wort: Regex, erklaerung: Regex, erklaerung_kopf: Regex, elision: Regex, anrede: Regex }
fn muster() -> &'static Muster {
    static M: OnceLock<Muster> = OnceLock::new();
    M.get_or_init(|| Muster {
        // „Der Vater sagt: …“, „Faust fragt leise: …“, „Erl·könig ruft zum Sohn: …“
        sprecher: Regex::new(r"^(?:(?:Der|Die|Das|Ein|Eine)\s+)?(\p{Lu}[\p{L}·'’-]*(?:\s+\p{Lu}[\p{L}·'’-]*)?)\s+(?:sagt|sagte|fragt|fragte|ruft|rief|antwortet|antwortete|spricht|sprach|schreit|flüstert|meint|erzählt|denkt|singt|bittet|lacht|weint|befiehlt|droht|klagt|jammert|betet|seufzt|schimpft|lockt|verspricht)\b[^:.!?]{0,40}:\s*(.*)$").unwrap(),
        wort: Regex::new(r"[\p{L}·’'-]+").unwrap(),
        // „Das Wort Reihn bedeutet …“, „Sünde bedeutet …“, „Warten heißt hier …“
        erklaerung: Regex::new(r"^(?:(?:Das|Ein) (?:Wort|Sprach-?·?[Bb]ild)|Der Begriff|Die Redewendung)?\s*„?(\p{L}[\p{L}·-]*)“?\s+(?:bedeutet|bedeuten|heißt|meint hier)\b").unwrap(),
        erklaerung_kopf: Regex::new(r"(?i)^(?:erklärung|erklärungen|wort-erklärung|worterklärung)[^:]{0,30}:").unwrap(),
        elision: Regex::new(r"\p{L}+[’'´]\p{L}*").unwrap(),
        // Anrede: „Mein Vater, …“, „…, Vater, …“, „O Zeus!“
        anrede: Regex::new(r"(?:^|[,–—!?:;]\s*|\b(?:[Mm]eine?|[Oo]|[Ll]iebe[rs]?)\s+)(\p{Lu}[\p{L}’']*)\s*[,!]").unwrap(),
    })
}

/// Vereinfacht ein Wort für den Vergleich: klein, alte Schreibung wie heute, ohne Endung.
pub fn stamm(wort: &str) -> String {
    let mut w = wort.to_lowercase().replace(['·', '-', '’', '\'', '´'], "").replace('ß', "ss").replace("ey", "ei").replace("ue", "ü").replace("ae", "ä").replace("oe", "ö");
    if w.starts_with("th") { w = format!("t{}", &w[2..]); }
    // Altes c wie heute: „Sacrament“ → „sakrament“, „Medicin“ → „medizin“. „ch“ und „sch“ bleiben.
    let z: Vec<char> = w.chars().collect();
    w = z.iter().enumerate().map(|(i, &c)| match (c, z.get(i + 1)) {
        ('c', Some('h')) | ('c', Some('k')) => c,
        ('c', Some('e' | 'i' | 'ä')) => 'z',
        ('c', _) => 'k',
        _ => c,
    }).collect();
    for endung in ["ern", "en", "er", "em", "es", "st", "e", "n", "s", "t"] {
        if w.chars().count() > endung.len() + 3 && w.ends_with(endung) { w.truncate(w.len() - endung.len()); break }
    }
    w
}
/// Zwei Stämme passen, wenn sie gleich sind, lang genug und am Anfang gleich,
/// oder wenn nur Selbstlaute fehlen („heil’gen“ und „heiligen“).
fn passt(a: &str, b: &str) -> bool {
    if a == b { return true }
    let (x, y): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if x.len() >= 5 && y.len() >= 5 && x[..5] == y[..5] { return true }
    let geruest = |v: &[char]| -> String { v.iter().filter(|c| !"aeiouäöüy".contains(**c)).collect() };
    let (gx, gy) = (geruest(&x), geruest(&y));
    gx.chars().count() >= 3 && gx == gy && x.len() >= 4 && y.len() >= 4
}

fn woerter(text: &str) -> Vec<String> { muster().wort.find_iter(text).map(|w| w.as_str().trim_matches(['-', '\'', '’']).to_string()).filter(|w| !w.is_empty()).collect() }

/// Inhalts-Wörter eines Satzes: ohne Füllwörter, Verneinung, Unsicherheit und Namen der Sprecher.
fn inhalt_staemme(satz: &str) -> HashSet<String> {
    woerter(satz).into_iter().filter(|w| {
        let k = w.to_lowercase();
        w.chars().count() >= 3 && !FUELLWOERTER.contains(&k.as_str()) && !VERNEINUNG.contains(&k.as_str()) && !UNSICHER.contains(&k.as_str())
    }).map(|w| stamm(&w)).collect()
}
fn hat_wort(satz: &str, liste: &[&str]) -> bool { woerter(satz).iter().any(|w| liste.contains(&w.to_lowercase().as_str())) }

/// Teilt eine Zeile der Übersetzung in Sprecher und Rede: „Der Vater sagt: Komm.“ → („Vater“, „Komm.“).
pub fn sprecher_zeile(zeile: &str) -> Option<(String, String)> {
    let c = muster().sprecher.captures(zeile.trim())?;
    let name = c[1].replace('·', "");
    // Pronomen und Wörter am Satz-Anfang sind keine Sprecher: „Vielleicht sagt das Gewissen: …“, „Dann ruft der Sohn: …“.
    if ["Er", "Sie", "Es", "Man", "Jemand", "Keiner", "Niemand", "Ich", "Du", "Wir", "Ihr", "Vielleicht", "Dann", "Da", "Jetzt", "Nun", "Aber",
        "Und", "Oder", "Auch", "Deshalb", "Darum", "Manchmal", "Hier", "Dort", "So", "Später", "Zuerst", "Endlich", "Plötzlich"].contains(&name.as_str()) { return None }
    Some((name, c[2].trim().to_string()))
}

/// Gruppe aus `PERSONEN` zu einem Wort.
fn gruppe(wort: &str) -> Option<&'static [&'static str]> {
    let s = stamm(wort);
    PERSONEN.iter().copied().find(|g| g.iter().any(|x| stamm(x) == s))
}
/// Kommt die Person (Name oder ein Wort aus derselben Gruppe, zum Beispiel Kind und Knabe) im Text vor?
/// Artikel und Zahl-Wörter am Namen zählen nicht („Der Alte“, „Zwei Wanderer“).
pub fn kommt_vor(name: &str, text: &str) -> bool {
    let kern: Vec<&str> = name.split_whitespace().filter(|w| !["der", "die", "das", "ein", "eine", "zwei", "drei", "viele"].contains(&w.to_lowercase().as_str())).collect();
    kern.is_empty() || bekannt(&kern.join(" "), &alle_staemme(text))
}

/// Kommt die Person (oder ein Wort aus ihrer Gruppe) in den bekannten Stämmen vor?
fn bekannt(name: &str, staemme: &HashSet<String>) -> bool {
    let teile: Vec<String> = name.split_whitespace().map(stamm).collect();
    if teile.iter().any(|t| staemme.iter().any(|s| passt(t, s))) { return true }
    match gruppe(name.split_whitespace().last().unwrap_or(name)) {
        Some(g) => g.iter().any(|x| { let sx = stamm(x); staemme.iter().any(|s| *s == sx) }),
        None => false,
    }
}
fn alle_staemme(text: &str) -> HashSet<String> { woerter(text).iter().map(|w| stamm(w)).collect() }

/// Nimmt Wort-Erklärungen des Modells aus dem Text („Das Wort … bedeutet …“, Abschnitt „Erklärung:“).
/// Der Prüfbericht fand: Mindestens 14 von 24 solchen Erklärungen waren falsch. Die App zeigt sie getrennt und als ungeprüft.
pub fn erklaerungen_trennen(text: &str) -> (String, Vec<String>) {
    let m = muster();
    let (mut bleibt, mut raus) = (vec![], vec![]);
    let mut im_block = false;
    for zeile in text.lines() {
        let z = zeile.trim();
        if z.is_empty() { im_block = false; bleibt.push(String::new()); continue }
        if m.erklaerung_kopf.is_match(z) {
            im_block = true;
            let rest = z.splitn(2, ':').nth(1).unwrap_or("").trim();
            if !rest.is_empty() { raus.push(rest.to_string()) }
            continue
        }
        let erklaert = m.erklaerung.captures(z).is_some_and(|c| !["Das", "Dies", "Es", "Er", "Sie", "Was", "Dann", "Hier", "Ich", "Du", "Wir", "Ihr", "Man", "Wer", "So"].contains(&&c[1]));
        if im_block || erklaert { raus.push(z.to_string()) } else { bleibt.push(z.to_string()) }
    }
    let mut t = bleibt.join("\n");
    while t.contains("\n\n\n") { t = t.replace("\n\n\n", "\n\n") }
    (t.trim().to_string(), raus)
}

/// Alle Inhalts-Prüfungen für ein übersetztes Stück.
pub fn pruefen(leicht: &str, b: &Bezug) -> Vec<Befund> {
    let mut aus: Vec<Befund> = vec![];
    let mut melde = |regel, stelle: &str, hinweis: String, auftrag: String, nachbessern| {
        if !aus.iter().any(|x: &Befund| x.regel == regel && x.hinweis == hinweis) {
            aus.push(Befund { regel, stelle: stelle.trim().chars().take(100).collect(), hinweis, auftrag, nachbessern })
        }
    };
    let zeilen: Vec<&str> = leicht.lines().map(str::trim).filter(|z| !z.is_empty()).collect();
    // Erzählt im Original eine Person von sich selbst (Brief, Tage-Buch)? Dann soll die Übersetzung bei „ich“ bleiben.
    let ich_form = if woerter(b.original).iter().filter(|w| ["ich", "mich", "mir", "mein", "meine", "meinem", "meinen", "meiner"].contains(&w.to_lowercase().as_str())).count() >= 2 {
        " Erzählt im Original eine Person mit „ich“? Dann schreibe auch mit „ich“. Schreibe keinen Namen davor."
    } else { "" };
    let ganz_staemme = alle_staemme(&format!("{} {}", b.ganz, b.original));
    let mut personen_staemme: HashSet<String> = HashSet::new();
    for (n, w) in &b.personen { personen_staemme.extend(alle_staemme(n)); personen_staemme.extend(alle_staemme(w)); }
    for k in &b.koepfe { personen_staemme.extend(alle_staemme(k)); }
    let mut bekannt_staemme = ganz_staemme.clone();
    bekannt_staemme.extend(personen_staemme.iter().cloned());

    // 1. Sprecher: Wer spricht in der Übersetzung?
    let mut sprecher_gefunden: Vec<String> = vec![];
    for (i, z) in zeilen.iter().enumerate() {
        let Some((name, rede_zeile)) = sprecher_zeile(z) else { continue };
        sprecher_gefunden.push(name.clone());
        // Die Rede steht in derselben Zeile oder in den Zeilen danach (bis zum nächsten Sprecher).
        let rede = if rede_zeile.is_empty() {
            zeilen[i + 1..].iter().take_while(|x| sprecher_zeile(x).is_none()).take(4).copied().collect::<Vec<_>>().join(" ")
        } else { rede_zeile };
        // a) Jemand redet sich selbst an: „Der Sohn sagt: Mein Sohn, …“
        let namen_gruppe: Vec<String> = match gruppe(name.split_whitespace().last().unwrap_or(&name)) {
            Some(g) => g.iter().map(|x| x.to_string()).collect(),
            None => vec![name.clone()],
        };
        let rede_klein = format!(" {} ", rede.to_lowercase().replace(['!', '?', '.', ','], " , "));
        if namen_gruppe.iter().any(|n| { let n = n.to_lowercase();
            ["mein ", "meine ", "lieber ", "liebe ", "o ", "oh "].iter().any(|v| rede_klein.contains(&format!(" {v}{n} ")))
                || rede.to_lowercase().starts_with(&format!("{n},")) || rede.to_lowercase().starts_with(&format!("{n}!"))
                // „Lotte ruft: Lotte.“ (Werther ruft Lotte.)
                || rede.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase() == n }) {
            melde("sprecher_anrede", z, format!("Hier spricht „{name}“. Aber „{name}“ redet sich selbst an. Wahrscheinlich spricht hier eine andere Person."),
                format!("In der Zeile „{z}“ redet {name} sich selbst an. Das kann nicht stimmen. Prüfe im Original: Wer spricht diesen Satz? Wer „mein Sohn“ sagt, ist nicht der Sohn."), true);
        }
        // b) Theater-Stück: Nur die Personen aus dem Stück sprechen, mit ihrem Namen.
        if !b.koepfe.is_empty() {
            // „Der Pfarrer Rösselmann sagt:“ passt zum Kopf „Rösselmann“.
            if !b.koepfe.iter().any(|k| passt(&stamm(k), &stamm(&name)) || stamm(k) == stamm(&name) || name.split_whitespace().any(|t| stamm(t) == stamm(k))) {
                let liste = b.koepfe.join(", ");
                melde("sprecher_name", z, format!("Hier spricht „{name}“. Im Theater-Stück sprechen hier: {liste}."),
                    format!("In der Zeile „{z}“ spricht „{name}“. In diesem Teil vom Theater-Stück sprechen nur: {liste}. Schreibe genau diese Namen."), true);
            }
        // c) Sonst: Die Person muss im Original vorkommen.
        } else if !bekannt(&name, &bekannt_staemme) && !["Erzähler", "Erzählerin"].contains(&name.as_str()) {
            melde("sprecher_fremd", z, format!("Hier spricht „{name}“. Im Original kommt {name} nicht vor."),
                format!("In der Zeile „{z}“ spricht „{name}“. Im Original gibt es keine Person {name}. Prüfe: Wer spricht hier wirklich?{ich_form}"), true);
        // d) Laut Schritt „Verstehen“ sprechen hier andere Personen. Nur ein Hinweis: Auch der Schritt „Verstehen“ kann sich irren.
        } else if !b.sprecher.is_empty() && b.personen.iter().any(|(p, _)| stamm(p) == stamm(&name))
            && !b.sprecher.iter().any(|s| passt(&stamm(s), &stamm(&name)) || stamm(s) == stamm(&name)) {
            melde("sprecher_pruefen", z, format!("Hier spricht „{name}“. Bitte prüfen: Spricht hier wirklich „{name}“?"), String::new(), false);
        }
    }

    // 2. Erfundene Personen: „Die Frau gab ihm keine Hilfe.“ (Im Original ist „sie“ die Natur.)
    for z in &zeilen {
        for w in woerter(z) {
            if !w.chars().next().is_some_and(char::is_uppercase) { continue }
            let Some(g) = gruppe(&w) else { continue };
            if g.iter().any(|x| { let sx = stamm(x); bekannt_staemme.contains(&sx) }) { continue }
            if b.koepfe.iter().chain(b.personen.iter().map(|(n, _)| n)).any(|n| stamm(n) == stamm(&w)) { continue }
            melde("neue_person", z, format!("Hier steht „{w}“. Im Original kommt keine solche Person vor. Vielleicht hat das Programm eine Person erfunden."),
                format!("In der Zeile „{z}“ steht „{w}“. Im Original gibt es keine solche Person. Erfinde keine Person. Wen oder was meint das Original hier? Ein „sie“ kann auch die Natur oder ein Ding sein. Nenne Personen mit ihrem Namen.{ich_form}"), true);
        }
    }

    // 2b. Im Original angeredet, in der Übersetzung der Täter (Prüfbericht L-2):
    //     „Mein Vater, mein Vater, jetzt faßt er mich an!“ wird „Mein Vater fasst mich an.“
    //     Nur wenn die Person im Stück immer nur angeredet wird und im Satz „er“ oder „sie“ handelt.
    let orig_woerter = woerter(b.original);
    for satz in regeln::saetze(&b.original.split_whitespace().collect::<Vec<_>>().join(" ")) {
        let satz_woerter = woerter(&satz);
        if !satz_woerter.iter().any(|w| w == "er" || w == "sie") { continue }
        for c in muster().anrede.captures_iter(&satz) {
            let name = c[1].to_string();
            let sn = stamm(&name);
            let alle = orig_woerter.iter().filter(|w| stamm(w) == sn).count();
            let angeredet = muster().anrede.captures_iter(b.original).filter(|x| stamm(&x[1]) == sn).count();
            if alle == 0 || angeredet < alle { continue }
            let tun: Vec<String> = satz_woerter.iter().filter(|w| w.chars().next().is_some_and(char::is_lowercase) && w.chars().count() > 2
                && !FUELLWOERTER.contains(&w.to_lowercase().as_str()) && !["mein", "meine", "mich", "mir", "dich", "dir", "sie", "jetzt"].contains(&w.as_str())).map(|w| stamm(w)).collect();
            for z in &zeilen {
                let zw = woerter(z);
                for paar in zw.windows(2) {
                    if stamm(&paar[0]) == sn && z.contains(&format!("{} {}", paar[0], paar[1])) && tun.iter().any(|t| passt(t, &stamm(&paar[1]))) {
                        melde("anrede_handelt", z, format!("Hier macht „{name}“ etwas. Im Original wird {name} nur angeredet: „{satz}“ Bitte prüfen: Wer macht es wirklich?"),
                            format!("In der Zeile „{z}“ macht {name} etwas. Im Original wird {name} nur angeredet: „{satz}“ Die Handlung macht eine andere Person („er“ oder „sie“). Prüfe im Original, wer das ist, und schreibe den Namen."), true);
                    }
                }
            }
        }
    }

    // 3. Personen aus dem Original fehlen: „Der Nebel hat einen Helm“ statt „Der Erl·könig hat eine Krone“.
    let leicht_staemme = alle_staemme(leicht);
    let orig_staemme = alle_staemme(b.original);
    let mut namen: Vec<String> = b.personen.iter().map(|(n, _)| n.clone()).collect();
    namen.extend(b.koepfe.iter().cloned());
    for n in namen.iter().filter(|n| !n.is_empty() && !["Erzähler", "Erzählerin", "Ich", "Ich-Erzähler"].contains(&n.as_str())) {
        if bekannt(n, &orig_staemme) && !bekannt(n, &leicht_staemme) {
            melde("person_fehlt", n, format!("Im Original kommt {n} vor. In der Übersetzung fehlt {n}."),
                format!("Im Original kommt {n} vor. In deiner Übersetzung fehlt {n}. Lasse nichts Wichtiges weg."), true);
        }
    }

    // 4. Verneinung und „vielleicht“: Satz für Satz mit dem ähnlichsten Satz im Original vergleichen.
    let orig_saetze: Vec<String> = regeln::saetze(&b.original.split_whitespace().collect::<Vec<_>>().join(" ")).into_iter()
        .flat_map(|s| s.split([';', ':']).map(|x| x.trim().to_string()).collect::<Vec<_>>()).filter(|s| !s.is_empty()).collect();
    let orig_inhalt: Vec<HashSet<String>> = orig_saetze.iter().map(|s| inhalt_staemme(s)).collect();
    let leicht_saetze: Vec<String> = zeilen.iter().flat_map(|z| regeln::saetze(z)).map(|s| match sprecher_zeile(&s) { Some((_, r)) if !r.is_empty() => r, _ => s }).collect();
    let aehnlichste = |satz: &str| -> Vec<usize> {
        let c = inhalt_staemme(satz);
        let punkte: Vec<usize> = orig_inhalt.iter().map(|o| c.iter().filter(|x| o.iter().any(|y| passt(x, y))).count()).collect();
        let best = punkte.iter().copied().max().unwrap_or(0);
        if best < 2 { return vec![] }
        (0..punkte.len()).filter(|&i| punkte[i] == best).collect()
    };
    for s in &leicht_saetze {
        let treffer = aehnlichste(s);
        if treffer.is_empty() { continue }
        if hat_wort(s, VERNEINUNG) && !treffer.iter().any(|&i| hat_wort(&orig_saetze[i], VERNEINUNG) || orig_saetze[i].to_lowercase().contains("ohne")) {
            let o = &orig_saetze[treffer[0]];
            melde("verneinung_neu", s, format!("Hier steht ein Nein. Im Original steht an der Stelle kein Nein: „{o}“. Hat sich der Sinn umgedreht?"),
                format!("Der Satz „{s}“ sagt Nein. Im Original steht an dieser Stelle kein Nein: „{o}“. Prüfe den Sinn. Eine Frage im Original ist keine Antwort."), true);
        }
        if hat_wort(s, &["vielleicht"]) && !treffer.iter().any(|&i| hat_wort(&orig_saetze[i], UNSICHER)) {
            let o = &orig_saetze[treffer[0]];
            melde("vielleicht_neu", s, format!("Hier steht „vielleicht“. Im Original ist die Stelle sicher: „{o}“."),
                format!("Der Satz „{s}“ sagt „vielleicht“. Im Original ist das sicher gesagt: „{o}“. Schreibe es so sicher wie im Original."), true);
        }
    }
    // Umgekehrt: Ein Nein aus dem Original fehlt in der Übersetzung.
    let leicht_inhalt: Vec<HashSet<String>> = leicht_saetze.iter().map(|s| inhalt_staemme(s)).collect();
    for (i, o) in orig_saetze.iter().enumerate() {
        if !hat_wort(o, VERNEINUNG) || orig_inhalt[i].len() < 2 { continue }
        let punkte: Vec<usize> = leicht_inhalt.iter().map(|l| orig_inhalt[i].iter().filter(|x| l.iter().any(|y| passt(x, y))).count()).collect();
        let best = punkte.iter().copied().max().unwrap_or(0);
        if best < 2 { continue }
        let neben = |j: usize| -> bool { (j.saturating_sub(1)..=(j + 1).min(leicht_saetze.len() - 1)).any(|k| { let l = leicht_saetze[k].to_lowercase();
            hat_wort(&leicht_saetze[k], VERNEINUNG) || l.contains("ohne") || l.contains(" un") || l.contains("kaum") || l.contains("wenig") }) };
        if !(0..punkte.len()).filter(|&j| punkte[j] == best).any(neben) {
            melde("verneinung_fehlt", o, format!("Im Original steht hier ein Nein: „{o}“. In der Übersetzung fehlt das Nein."),
                format!("Im Original steht ein Nein: „{o}“. In deiner Übersetzung fehlt dieses Nein. Prüfe den Sinn."), true);
        }
    }

    // 5. Alte Wörter und Schreibungen aus dem Original.
    // Klein geschriebene Wörter mit „ey“ („parteylich“, „frey“). Groß geschriebene nicht: Das können Namen sein („Meyer“).
    let mut alt: Vec<String> = woerter(leicht).into_iter().filter(|w| { let k = w.to_lowercase();
        ALTE_WOERTER.contains(&k.as_str()) || (k == *w && k.contains("ey") && !EY_HEUTE.iter().any(|h| k.contains(h))) }).collect();
    alt.extend(muster().elision.find_iter(leicht).map(|m| m.as_str().to_string()));
    alt.dedup();
    if !alt.is_empty() {
        let liste = alt.iter().take(5).map(|w| format!("„{w}“")).collect::<Vec<_>>().join(", ");
        melde("alte_woerter", &alt[0], format!("Hier stehen noch alte Wörter aus dem Original: {liste}."),
            format!("Diese Wörter sind alt oder schwer: {liste}. Schreibe sie in einfachem, heutigem Deutsch."), true);
    }

    // 6. Viel kürzer als das Original: Fehlt etwas?
    let (wo, wl) = (regeln::wortzahl(b.original), regeln::wortzahl(leicht));
    if wo >= 20 && wl * 2 < wo {
        melde("zu_kurz", "", "Die Übersetzung ist viel kürzer als das Original. Vielleicht fehlt etwas.".into(),
            "Deine Übersetzung ist viel kürzer als das Original. Lasse nichts Wichtiges weg.".into(), true);
    }

    // 7. Verletzende Wörter: Ein Mensch muss sie einordnen. Das Modell kann das nicht gut.
    for w in woerter(leicht) {
        let k = w.to_lowercase();
        if VERLETZEND.iter().any(|v| k.contains(v)) {
            melde("verletzend", &w, format!("„{w}“ ist ein altes Wort. Es ist heute rassistisch und verletzend. Bitte erklären Sie das den Lesern."), String::new(), false);
        }
    }
    let _ = &sprecher_gefunden;
    aus
}

/// Wie viele Funde sind sicher genug für einen zweiten Versuch?
pub fn zum_nachbessern(befunde: &[Befund]) -> usize { befunde.iter().filter(|b| b.nachbessern).count() }

#[cfg(test)]
mod tests {
    use super::*;
    fn regeln_von(leicht: &str, b: &Bezug) -> Vec<&'static str> { pruefen(leicht, b).iter().map(|x| x.regel).collect() }
    const ERL7: &str = "„Ich liebe dich, mich reizt deine schöne Gestalt;\nUnd bist du nicht willig, so brauch’ ich Gewalt.“ —\nMein Vater, mein Vater, jetzt faßt er mich an!\nErlkönig hat mir ein Leids getan! —";
    fn erl() -> Vec<(String, String)> { vec![("Vater".into(), "Der Vater des Kindes".into()), ("Kind".into(), "Der Sohn".into()), ("Erlkönig".into(), "Ein Geist".into())] }

    #[test] fn sprecher_redet_sich_selbst_an() {
        let b = Bezug { original: "Mein Sohn, was birgst du so bang dein Gesicht?", ganz: "", personen: erl(), ..Default::default() };
        assert!(regeln_von("Der Sohn sagt: Mein Sohn, warum hast du Angst?", &b).contains(&"sprecher_anrede"));
        assert!(!regeln_von("Der Vater sagt: Mein Sohn, warum hast du Angst?", &b).contains(&"sprecher_anrede"));
        // Die Rede in der Zeile danach (wie in der Bibliothek).
        assert!(regeln_von("Der Vater fragt:\nMein Vater, hörst du nicht?", &b).contains(&"sprecher_anrede"));
        // Werther, Ende: „Lotte! Lotte, lebe wohl!“ sagt Werther, nicht Lotte.
        let w = Bezug { original: "Sie sind geladen – Es schlägt zwölfe! So sei es denn! – Lotte! Lotte, lebe wohl! lebe wohl!", ganz: "", personen: vec![("Lotte".into(), "".into())], ..Default::default() };
        assert!(regeln_von("Lotte sagt: Es ist 12 Uhr.\nLotte ruft: Lotte.", &w).contains(&"sprecher_anrede"));
    }
    #[test] fn brief_in_ich_form_bekommt_den_hinweis() {
        let b = Bezug { original: "Wie froh bin ich, daß ich weg bin! Bester Freund, was ist das Herz des Menschen!", ganz: "", ..Default::default() };
        let f = pruefen("Der Mann sagt: Ich bin froh.", &b);
        assert!(f.iter().any(|x| x.regel == "sprecher_fremd" && x.auftrag.contains("mit „ich“")));
    }
    #[test] fn erlkoenig_strophe_7_falscher_sprecher_wird_gemeldet() {
        // Fehler aus dem Prüfbericht: Die Worte vom Erlkönig spricht der Vater.
        let b = Bezug { original: ERL7, ganz: ERL7, personen: erl(), sprecher: vec!["Erlkönig".into(), "Kind".into()], ..Default::default() };
        let r = regeln_von("Der Vater sagt: Ich liebe dich.\nDer Vater sagt: Wenn du nicht willst, brauche ich Gewalt.\nDer Vater fasst den Knaben an.", &b);
        assert!(r.contains(&"sprecher_pruefen"), "{r:?}");
        let gut = regeln_von("Der Erl·könig sagt: Ich liebe dich.\nDer Erl·könig sagt: Ich will dich mit Gewalt holen.\nDas Kind ruft: Vater, der Erl·könig fasst mich an!", &b);
        assert!(!gut.contains(&"sprecher_pruefen") && !gut.contains(&"person_fehlt"), "{gut:?}");
    }
    #[test] fn erfundene_person_wird_gemeldet() {
        // Fehler aus dem Prüfbericht (Räuber): „sie“ ist die Natur, das Modell macht daraus „Die Frau“.
        let orig = "Nein! Nein! Ich thu ihr Unrecht. Gab sie uns doch Erfindungs-Geist mit, setzte uns nackt und armselig ans Ufer dieses grossen Ozeans Welt.";
        let b = Bezug { original: orig, ganz: orig, personen: vec![("Franz".into(), "der jüngere Sohn".into())], ..Default::default() };
        assert!(regeln_von("Die Frau gab ihm keine Hilfe.\nSie setzte ihn am Ufer des Ozeans.", &b).contains(&"neue_person"));
        assert!(!regeln_von("Die Natur hat uns Ideen gegeben.\nDie Natur hat uns nackt an das Meer gesetzt.", &b).contains(&"neue_person"));
        // Andere Wörter für dieselbe Person sind erlaubt: Knabe im Original, Junge in der Übersetzung.
        let k = Bezug { original: "Willst, feiner Knabe, du mit mir gehn?", ganz: "Willst, feiner Knabe, du mit mir gehn?", ..Default::default() };
        assert!(!regeln_von("Der Erl·könig fragt den Jungen: Kommst du mit?", &k).contains(&"neue_person"));
    }
    #[test] fn umgedrehte_aussage_wird_gemeldet() {
        // Fehler aus dem Prüfbericht (Gretchenfrage): Aus der offenen Frage wird „Ich glaube nicht an Gott“.
        let orig = "Faust: Mein Liebchen, wer darf sagen, ich glaub’ an Gott? Magst Priester oder Weise fragen, und ihre Antwort scheint nur Spott über den Frager zu seyn.\nMargarete: So glaubst du nicht?";
        let b = Bezug { original: orig, ganz: orig, koepfe: vec!["Faust".into(), "Margarete".into()], ..Default::default() };
        let r = regeln_von("Faust sagt: Ich glaube nicht an Gott.\nMargarete fragt: Glaubst du wirklich nicht?", &b);
        assert!(r.contains(&"verneinung_neu"), "{r:?}");
        let gut = regeln_von("Faust fragt: Wer darf sagen: Ich glaube an Gott?\nMargarete fragt: Du glaubst also nicht?", &b);
        assert!(!gut.contains(&"verneinung_neu"), "{gut:?}");
        // Theater-Stück: Andere Namen als im Stück werden gemeldet.
        assert!(regeln_von("Der Mann sagt: Ich glaube an Gott.\nMargarete fragt: Glaubst du nicht?", &b).contains(&"sprecher_name"));
    }
    #[test] fn fehlendes_nein_und_neues_vielleicht() {
        let orig = "Du ehrst auch nicht die heil’gen Sacramente.";
        let b = Bezug { original: orig, ganz: orig, ..Default::default() };
        assert!(regeln_von("Du ehrst die heiligen Sakramente.", &b).contains(&"verneinung_fehlt"));
        assert!(!regeln_von("Du ehrst die heiligen Sakramente nicht.", &b).contains(&"verneinung_fehlt"));
        let r = "Warum bin ich nicht der erste aus Mutterleib gekrochen?";
        let b = Bezug { original: r, ganz: r, ..Default::default() };
        assert!(regeln_von("Vielleicht ist Franz nicht der erste aus dem Mutterleib gekrochen.", &b).contains(&"vielleicht_neu"));
    }
    #[test] fn fehlende_person_und_alte_woerter() {
        let orig = "Siehst, Vater, du den Erlkönig nicht? Den Erlenkönig mit Kron’ und Schweif?";
        let b = Bezug { original: orig, ganz: orig, personen: erl(), ..Default::default() };
        assert!(regeln_von("Der Nebel hat einen Helm und einen Schwanz.", &b).contains(&"person_fehlt"));
        assert!(!regeln_von("Der Sohn fragt: Vater, siehst du den Erl·könig?", &b).contains(&"person_fehlt"));
        assert!(regeln_von("Margarete sagt: Man muß d’ran glauben!", &Bezug::default()).contains(&"alte_woerter"));
        assert!(regeln_von("Faust schreibt: Im Anfang war die That.", &Bezug::default()).contains(&"alte_woerter"));
        assert!(regeln_von("Franz fragt: Warum war die Natur so parteylich?", &Bezug::default()).contains(&"alte_woerter"));
        assert!(!regeln_von("Herr Meyer spielt Hockey.", &Bezug::default()).contains(&"alte_woerter"));
    }
    #[test] fn erklaerungen_werden_getrennt() {
        let (t, e) = erklaerungen_trennen("Der Erl·könig singt.\nDas Wort Reihn bedeutet eine Reihe.\nSünde bedeutet etwas Schönes.\nDas bedeutet: Gute Nacht.\n\nErklärung:\nWarten heißt hier auf jemanden warten.");
        assert_eq!(t, "Der Erl·könig singt.\nDas bedeutet: Gute Nacht.");
        assert_eq!(e, vec!["Das Wort Reihn bedeutet eine Reihe.", "Sünde bedeutet etwas Schönes.", "Warten heißt hier auf jemanden warten."]);
        // Aus dem Prüfkorpus (Räuber): „Schwimmen heißt im Wasser laufen.“ Ein Name mit „heißt“ bleibt im Text.
        let (t, e) = erklaerungen_trennen("Franz sagt: Schwimme, wer schwimmen kann.\nSchwimmen heißt im Wasser laufen.\nDer König heißt Franz.\nDas heißt: Er ist allein.");
        assert_eq!(t, "Franz sagt: Schwimme, wer schwimmen kann.\nDer König heißt Franz.\nDas heißt: Er ist allein.");
        assert_eq!(e, vec!["Schwimmen heißt im Wasser laufen."]);
    }
    #[test] fn angeredet_aber_taeter() {
        let b = Bezug { original: ERL7, ganz: ERL7, personen: erl(), ..Default::default() };
        assert!(regeln_von("Das Kind sagt: Mein Vater fasst mich an.", &b).contains(&"anrede_handelt"));
        assert!(!regeln_von("Das Kind ruft: Mein Vater, der Erl·könig fasst mich an!", &b).contains(&"anrede_handelt"));
        // Strophe 6: Der Vater sieht wirklich etwas („ich seh es genau“). Im Satz mit der Anrede handelt nicht „er“.
        let s6 = "Mein Vater, mein Vater, und siehst du nicht dort\nErlkönigs Töchter am düstern Ort? –\nMein Sohn, mein Sohn, ich seh es genau:\nEs scheinen die alten Weiden so grau. –";
        let b6 = Bezug { original: s6, ganz: s6, personen: erl(), ..Default::default() };
        assert!(!regeln_von("Der Vater sieht das genau.", &b6).contains(&"anrede_handelt"));
    }
    #[test] fn person_kommt_vor_ohne_artikel() {
        assert!(kommt_vor("Kind", "Er hat den Knaben wohl in dem Arm"));
        assert!(!kommt_vor("Der Alte", "Er findet seinen Herrn an der Erde, die Pistole und Blut."));
        assert!(kommt_vor("Der Alte", "Der Alte folgte der Leiche."));
        assert!(!kommt_vor("Philostratus", "Zu Dionys, dem Tyrannen, schlich Möros, den Dolch im Gewande."));
    }
    #[test] fn verletzende_woerter_als_hinweis() {
        let f = pruefen("Franz fragt: Warum habe ich Hottentotten-Augen?", &Bezug { original: "Diese Hottentotten Augen?", ganz: "", ..Default::default() });
        assert!(f.iter().any(|x| x.regel == "verletzend" && !x.nachbessern));
    }
}
