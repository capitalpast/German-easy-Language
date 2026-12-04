//! Regelprüfung ohne Sprachmodell. Sie findet Stellen, die gegen Regeln für Leichte Sprache verstoßen können.
//! Quellen: Netzwerk Leichte Sprache (Regeln W, Z, S, G), DIN SPEC 33429:2025-03 (Abschnitt 5), BITV 2.0 Anlage 2.
//! Die Prüfung erkennt Muster. Sie kann nicht beurteilen, ob der Sinn stimmt oder ob die Zielgruppe den Text versteht.
use regex::Regex;
use serde::Serialize;
use std::sync::OnceLock;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Befund {
    /// Kurzname der Regel, zum Beispiel "satzlaenge".
    pub regel: &'static str,
    /// Fundstelle im Regelwerk.
    pub quelle: &'static str,
    /// "verstoss" (klare Regelverletzung) oder "hinweis" (bitte ansehen).
    pub stufe: &'static str,
    /// Zeilennummer ab 1.
    pub zeile: usize,
    pub stelle: String,
    /// Erklärung in Leichter Sprache.
    pub hinweis: &'static str,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct Bericht { pub befunde: Vec<Befund>, pub saetze: usize, pub woerter: usize, pub woerter_pro_satz: f64, pub laengster_satz: usize, pub verstoesse: usize, pub hinweise: usize }

/// Wörter pro Satz: Ab dieser Zahl gilt ein Satz als zu lang. DIN SPEC 33429 nennt 8 bis 10 Wörter im Durchschnitt.
pub const MAX_WOERTER: usize = 12;
/// Ab dieser Länge sollte ein Wort gegliedert oder ersetzt werden.
pub const LANGES_WORT: usize = 13;

struct Muster { nebensatz: Regex, relativ: Regex, konjunktiv: Regex, passiv: Regex, genitiv: Regex, praeteritum: Regex, abkuerzung: Regex,
    roemisch: Regex, zahlwort: Regex, sonderzeichen: Regex, anfuehrung: Regex, versalien: Regex, pronomen: Regex, satzende: Regex, wort: Regex, zitat: Regex }

fn muster() -> &'static Muster {
    static M: OnceLock<Muster> = OnceLock::new();
    M.get_or_init(|| {
        let r = |s: &str| Regex::new(s).unwrap();
        Muster {
            nebensatz: r(r"(?i)(?:^|,\s*|\s)(weil|wenn|ob|dass|daß|obwohl|damit|während|bevor|nachdem|sobald|solange|falls|sodass|indem|obgleich|wohingegen)\b"),
            relativ: r(r",\s*(der|die|das|den|dem|denen|deren|dessen|welche[rsnm]?|wo|was|mit de[mnr]|in de[mnr]|auf de[mnr]|für de[nr]|von de[mnr])\s"),
            konjunktiv: r(r"(?i)\b(hätte[nst]*|wäre[nst]*|würde[nst]*|könnte[nst]*|müsste[nst]*|dürfte[nst]*|käme[nst]*|gäbe[nst]*|ginge[nst]*|seie[nst]+|habest)\b"),
            passiv: r(r"(?i)\b(wird|werden|wurde|wurden|wirst|werdet)\b[^.!?]*?\b(ge\p{L}{2,}(?:t|en)|\p{L}{3,}iert|\p{L}*(?:be|ver|er|ent|zer)\p{L}{2,}(?:t|en))\s*(?:worden)?\s*[.!?:]?\s*$"),
            genitiv: r(r"\b(des|eines|meines|deines|seines|ihres|unseres|eures|jenes|dieses)\s+(\p{Lu}\p{L}+e?s)\b"),
            praeteritum: r(r"(?i)\b(ging(?:en)?|kam(?:en)?|sah(?:en)?|sprach(?:en)?|gab(?:en)?|nahm(?:en)?|stand(?:en)?|lief(?:en)?|rief(?:en)?|fiel(?:en)?|hielt(?:en)?|ließ(?:en)?|blieb(?:en)?|schrieb(?:en)?|fuhr(?:en)?|trug(?:en)?|fand(?:en)?|saß(?:en)?|lag(?:en)?|aß(?:en)?|trank(?:en)?|zog(?:en)?|begann(?:en)?|dachte[n]?|brachte[n]?|wusste[n]?|sagte[n]?|machte[n]?|fragte[n]?|antwortete[n]?|lebte[n]?|glaubte[n]?|hörte[n]?|schaute[n]?|ritt(?:en)?|starb(?:en)?|schlug(?:en)?|sprang(?:en)?|sank(?:en)?|warf(?:en)?|erschien(?:en)?|geschah(?:en)?)\b"),
            abkuerzung: r(r"(?i)(?:^|\s)(z\.\s?B\.|d\.\s?h\.|u\.\s?a\.|o\.\s?ä\.|u\.\s?ä\.|usw\.|bzw\.|etc\.|ca\.|evtl\.|ggf\.|vgl\.|inkl\.|Nr\.|bzgl\.|sog\.|s\.\s?o\.|s\.\s?u\.)"),
            roemisch: r(r"\b(?:[XVI]{2,}|[XVI]+\.)(?:\s|$|[,.])"),
            zahlwort: r(r"(?i)\b(zwei|drei|vier|fünf|sechs|sieben|acht|neun|zehn|elf|zwölf|zwanzig|dreißig|vierzig|fünfzig|hundert|tausend)\b"),
            sonderzeichen: r(r"[;()\[\]{}/&%§…—–]|\.\.\."),
            anfuehrung: r("[„“”\"»«]"),
            versalien: r(r"\b\p{Lu}{4,}\b"),
            pronomen: r(r"\b(er|ihm|ihn|ihnen)\b|(?:^|[.!?:]\s+)(Er|Ihm|Ihn)\b"),
            satzende: r(r"[.!?]+(?:\s+|$)"),
            wort: r(r"[\p{L}\p{N}·-]+"),
            zitat: r(r"„[^“]*(?:“|$)|^[^„“]*“"),
        }
    })
}

/// Zerlegt eine Zeile in Sätze. Punkte nach Zahlen („am 3. Tag“) beenden keinen Satz.
pub fn saetze(zeile: &str) -> Vec<String> {
    let m = muster();
    let mut aus = vec![];
    let mut start = 0;
    for t in m.satzende.find_iter(zeile) {
        let davor = &zeile[start..t.start()];
        let danach = &zeile[t.end()..];
        let zahl_davor = davor.chars().last().map_or(false, |c| c.is_ascii_digit()) && t.as_str().starts_with('.');
        if danach.is_empty() || (!zahl_davor && danach.chars().next().map_or(false, |c| c.is_uppercase() || c == '„' || c == '*')) {
            aus.push(zeile[start..t.end()].trim().to_string());
            start = t.end();
        }
    }
    if !zeile[start..].trim().is_empty() { aus.push(zeile[start..].trim().to_string()) }
    aus
}

pub fn wortzahl(satz: &str) -> usize { muster().wort.find_iter(satz).count() }

/// Schreibt jeden Satz in eine eigene Zeile (Netzwerk G5, DIN 5.3.2, BITV).
pub fn ein_satz_pro_zeile(text: &str) -> String {
    text.lines().flat_map(|z| if z.trim().is_empty() { vec![String::new()] } else { saetze(z.trim()) }).collect::<Vec<_>>().join("\n")
}

/// Prüft einen Text. `glossar`: Paare (schweres Wort, gewünschtes Wort). Das schwere Wort soll im Text nicht mehr vorkommen.
pub fn pruefen(text: &str, glossar: &[(String, String)]) -> Bericht {
    let m = muster();
    let mut b = Bericht::default();
    let mut melde = |regel, quelle, stufe, zeile: usize, stelle: &str, hinweis| {
        b.befunde.push(Befund { regel, quelle, stufe, zeile, stelle: stelle.trim().chars().take(80).collect(), hinweis });
    };
    let mut summe = 0;
    let (mut n_saetze, mut laengster) = (0, 0);
    for (i, roh) in text.lines().enumerate() {
        let nr = i + 1;
        let zeile = roh.replace("**", "");
        let klar = zeile.replace('·', "");
        if klar.trim().is_empty() { continue }
        if let Some(t) = m.anfuehrung.find(&klar) { melde("anfuehrungszeichen", "DIN 5.3.9", "hinweis", nr, t.as_str(), "Anführungs-Zeichen sind nur bei Zitaten und wörtlicher Rede erlaubt.") }
        // Zitate aus dem Original müssen die Regeln nicht einhalten. Geprüft wird nur der Text um das Zitat herum.
        let klar = m.zitat.replace_all(&klar, "Zitat").to_string();
        let s = saetze(klar.trim());
        if s.len() > 1 { melde("satz_pro_zeile", "Netzwerk G5, DIN 5.3.2", "verstoss", nr, &klar, "In dieser Zeile stehen mehrere Sätze. Jeder Satz braucht eine eigene Zeile.") }
        for satz in &s {
            let w = wortzahl(satz);
            n_saetze += 1; summe += w; laengster = laengster.max(w);
            if w > MAX_WOERTER { melde("satzlaenge", "Netzwerk S1, DIN 5.3.1", "verstoss", nr, satz, "Der Satz ist zu lang. Machen Sie 2 Sätze daraus.") }
            if let Some(t) = m.passiv.find(satz) { melde("passiv", "Netzwerk W8, DIN 5.3.6", "hinweis", nr, t.as_str(), "Das ist vielleicht Passiv. Schreiben Sie: Wer macht etwas?") }
        }
        if let Some(t) = m.nebensatz.captures(&klar) { melde("nebensatz", "Netzwerk S4, DIN 5.3.1", "verstoss", nr, &t[1], "Hier beginnt ein Neben-Satz. Machen Sie 2 Haupt-Sätze daraus.") }
        if let Some(t) = m.relativ.find(&klar) { melde("nebensatz", "Netzwerk S4, DIN 5.3.1", "hinweis", nr, t.as_str(), "Hier beginnt vielleicht ein Neben-Satz. Machen Sie 2 Haupt-Sätze daraus.") }
        // „Würde“ groß ist das Nomen (die Würde vom Menschen), kein Konjunktiv. Ausnahme: am Satz-Anfang vor einem Pronomen („Würde ich …“).
        let nomen = |t: &regex::Match| t.as_str() == "Würde" && (t.start() > 0 || !klar[t.end()..].trim_start().split(|c: char| !c.is_alphabetic()).next()
            .is_some_and(|w| ["ich", "du", "er", "sie", "es", "wir", "ihr", "man"].contains(&w)));
        if let Some(t) = m.konjunktiv.find_iter(&klar).find(|t| !nomen(t)) { melde("konjunktiv", "Netzwerk W10, DIN 5.3.7", "verstoss", nr, t.as_str(), "Das ist Konjunktiv. Schreiben Sie zum Beispiel: vielleicht.") }
        if let Some(t) = m.genitiv.find(&klar) { melde("genitiv", "Netzwerk W9, DIN 5.3.4", "hinweis", nr, t.as_str(), "Das ist Genitiv. Schreiben Sie besser: von dem, von der.") }
        if let Some(t) = m.praeteritum.find(&klar) { melde("praeteritum", "DIN 5.3.8", "hinweis", nr, t.as_str(), "Das ist die Zeit-Form Präteritum. Schreiben Sie besser Präsens oder Perfekt.") }
        if let Some(t) = m.abkuerzung.captures(&klar) { melde("abkuerzung", "Netzwerk W6, DIN 5.2.8", "verstoss", nr, &t[1], "Schreiben Sie die Abkürzung aus.") }
        if let Some(t) = m.roemisch.find(&klar) { melde("roemische_zahl", "Netzwerk Z1, DIN 5.2.12", "verstoss", nr, t.as_str(), "Schreiben Sie die Zahl mit Ziffern: 1, 2, 3.") }
        if let Some(t) = m.zahlwort.find(&klar) { melde("zahlwort", "Netzwerk Z4, DIN 5.2.12", "verstoss", nr, t.as_str(), "Schreiben Sie die Zahl als Ziffer.") }
        if let Some(t) = m.sonderzeichen.find(&klar) { melde("sonderzeichen", "Netzwerk Z9, DIN 5.3.9", "verstoss", nr, t.as_str(), "Vermeiden Sie dieses Zeichen.") }
        if let Some(t) = m.versalien.find(&klar) { melde("grossbuchstaben", "DIN 5.2.7", "hinweis", nr, t.as_str(), "Schreiben Sie Wörter nicht ganz in Groß-Buchstaben.") }
        if let Some(t) = m.pronomen.find(&klar) { melde("pronomen", "DIN 5.4.9", "hinweis", nr, t.as_str(), "Hier steht ein Pronomen. Schreiben Sie besser noch einmal das Haupt-Wort.") }
        for w in m.wort.find_iter(&zeile) {
            let wort = w.as_str();
            if !wort.contains('·') && !wort.contains('-') && wort.chars().filter(|c| c.is_alphabetic()).count() >= LANGES_WORT {
                melde("langes_wort", "Netzwerk W5, DIN 5.2.9", "hinweis", nr, wort, "Das Wort ist lang. Nehmen Sie ein kürzeres Wort. Oder gliedern Sie das Wort.");
            }
        }
        let klein = klar.to_lowercase();
        for (schwer, leicht) in glossar {
            let s = schwer.trim().to_lowercase();
            if !s.is_empty() && s != leicht.trim().to_lowercase() && klein.contains(&s) && !klein.contains(&leicht.trim().to_lowercase()) {
                melde("glossar", "Netzwerk W4, DIN 5.2.3", "verstoss", nr, schwer, "Dieses Wort steht in Ihrer Wörter-Liste. Benutzen Sie das Wort aus der Liste.");
            }
        }
    }
    b.saetze = n_saetze; b.woerter = summe; b.laengster_satz = laengster;
    b.woerter_pro_satz = if n_saetze > 0 { (summe as f64 / n_saetze as f64 * 10.0).round() / 10.0 } else { 0.0 };
    b.verstoesse = b.befunde.iter().filter(|x| x.stufe == "verstoss").count();
    b.hinweise = b.befunde.len() - b.verstoesse;
    b
}

/// Wörter aus Briefen vom Amt, die für viele Menschen schwer sind. Es zählt der Anfang vom Wort: „beantrag“ findet auch „beantragten“.
const AMTS_WOERTER: &[&str] = &["bezugnehmend", "bezüglich", "diesbezüglich", "gemäß", "ordnungsgemäß", "binnen", "sofern", "hiermit", "gegebenenfalls",
    "umgehend", "unverzüglich", "zwecks", "seitens", "mittels", "frist", "bescheid", "beantrag", "antragsteller", "bewillig", "leistung", "anspruch",
    "widerspruch", "rechtsbehelf", "unterlagen", "nachweis", "einreich", "obliegen", "mitwirkung", "zuständig", "vollmacht", "erstattung", "verpflicht",
    "säumnis", "mahnung", "nachzahlung", "vorliegend", "entsprechend", "anlage"];

/// Wörter, die vermutlich schwer sind. Vorschlag für die Wörter-Liste vor dem Übersetzen. Schwer sind:
/// sehr lange Wörter, lange Nomen (zusammen-gesetzte Wörter wie „Kontoauszüge“), Nomen auf -ung, -heit, -keit, -schaft und -nis,
/// Wörter mit Fremdwort-Endungen und Wörter aus Briefen vom Amt (zum Beispiel „bezugnehmend“).
pub fn schwere_woerter(text: &str) -> Vec<String> {
    static F: OnceLock<[Regex; 2]> = OnceLock::new();
    let [fremd, nomen] = F.get_or_init(|| [Regex::new(r"(?i)(ismus|ität|ation|ieren|iert|ierung|ell|ös|ant|enz|anz|logie|ment|iv)$").unwrap(),
        Regex::new(r"(?i)(ung|ungen|heit|heiten|keit|keiten|schaft|schaften|nis|nisse)$").unwrap()]);
    let mut aus: Vec<String> = vec![];
    for w in muster().wort.find_iter(text) {
        let wort = w.as_str().trim_matches('-');
        let n = wort.chars().filter(|c| c.is_alphabetic()).count();
        let klein = wort.to_lowercase();
        let gross = wort.chars().next().is_some_and(char::is_uppercase);
        let schwer = n >= LANGES_WORT || (gross && n >= 11) || (n >= 9 && nomen.is_match(wort)) || (n >= 8 && fremd.is_match(wort))
            || AMTS_WOERTER.iter().any(|a| klein.starts_with(a));
        if schwer && !aus.iter().any(|x| x.to_lowercase() == klein) { aus.push(wort.to_string()) }
    }
    aus.truncate(30);
    aus
}

#[cfg(test)]
mod tests {
    use super::*;
    fn regeln(t: &str) -> Vec<&'static str> { pruefen(t, &[]).befunde.iter().map(|b| b.regel).collect() }

    #[test] fn schwere_woerter_im_brief_vom_amt() {
        let brief = "Sehr geehrte Frau Muster,\n\nbezugnehmend auf Ihren Antrag vom 12. Oktober teilen wir Ihnen mit, dass für die Bewilligung der beantragten Leistung noch Unterlagen fehlen. Bitte reichen Sie eine Kopie Ihres Mietvertrags sowie die Kontoauszüge der letzten drei Monate bis zum 15. November ein.\n\nMit freundlichen Grüßen\nIhr Jobcenter";
        let w = schwere_woerter(brief);
        for x in ["bezugnehmend", "Bewilligung", "beantragten", "Leistung", "Unterlagen", "Mietvertrags", "Kontoauszüge"] { assert!(w.iter().any(|y| y == x), "{x} fehlt in {w:?}") }
        for x in ["Frau", "Muster", "Oktober", "November", "freundlichen", "Jobcenter", "Antrag"] { assert!(!w.iter().any(|y| y == x), "{x} ist nicht schwer: {w:?}") }
    }
    #[test] fn schwere_woerter_einfacher_text() {
        assert!(schwere_woerter("Der Vater reitet auf einem Pferd. Das Kind hat Angst.").is_empty());
    }
    #[test] fn guter_text_hat_keine_verstoesse() {
        let b = pruefen("Der Vater reitet auf einem Pferd.\nDer Vater hält den Sohn fest.\nAm 3. Tag kommt der Vater an.", &[]);
        assert_eq!(b.verstoesse, 0, "{:?}", b.befunde);
        assert_eq!(b.saetze, 3);
    }
    #[test] fn erkennt_lange_saetze_und_mehrere_saetze() {
        assert!(regeln("Der Mann geht heute mit seinem guten alten Freund in die große Stadt am Fluss einkaufen.").contains(&"satzlaenge"));
        assert!(regeln("Der Mann geht. Die Frau bleibt.").contains(&"satz_pro_zeile"));
    }
    #[test] fn erkennt_grammatik() {
        assert!(regeln("Der Mann bleibt, weil es regnet.").contains(&"nebensatz"));
        assert!(regeln("Wenn es regnet, bleibt der Mann.").contains(&"nebensatz"));
        assert!(regeln("Morgen könnte es regnen.").contains(&"konjunktiv"));
        assert!(regeln("Das Haus des Lehrers ist groß.").contains(&"genitiv"));
        assert!(regeln("Morgen wird der Beirat gewählt.").contains(&"passiv"));
        assert!(regeln("Der Mann ging nach Hause.").contains(&"praeteritum"));
        assert!(!regeln("Morgen wird es kalt.").contains(&"passiv"));
        assert!(!regeln("Ich habe viel gelernt.").contains(&"konjunktiv"));
        assert!(!regeln("Jeder Mensch hat eine Würde.").contains(&"konjunktiv"));
        assert!(regeln("Würde er kommen?").contains(&"konjunktiv"));
        assert!(!regeln("Würde bedeutet: Jeder Mensch ist wertvoll.").contains(&"konjunktiv"));
        assert_eq!(pruefen("Faust sagt: „Dass ich erkenne, was die Welt im Innersten zusammenhält.“", &[]).verstoesse, 0);
    }
    #[test] fn erkennt_zeichen_und_zahlen() {
        assert!(regeln("Das ist z. B. ein Haus.").contains(&"abkuerzung"));
        assert!(regeln("Der Mann hat fünf Äpfel.").contains(&"zahlwort"));
        assert!(regeln("Das ist Kapitel IV.").contains(&"roemische_zahl"));
        assert!(regeln("Der Mann (ein Bauer) kommt.").contains(&"sonderzeichen"));
        assert!(regeln("Das Bundesgleichstellungsgesetz ist neu.").contains(&"langes_wort"));
        assert!(!regeln("Das Bundes·gleichstellungs·gesetz ist neu.").contains(&"langes_wort"));
    }
    #[test] fn glossar_wird_durchgesetzt() {
        let g = vec![("Nachen".to_string(), "Boot".to_string())];
        assert!(pruefen("Der Nachen kommt.", &g).befunde.iter().any(|b| b.regel == "glossar"));
        assert!(!pruefen("Das Boot kommt.", &g).befunde.iter().any(|b| b.regel == "glossar"));
    }
    #[test] fn ein_satz_pro_zeile_trennt() {
        assert_eq!(ein_satz_pro_zeile("Der Mann geht. Die Frau bleibt am 3. Tag."), "Der Mann geht.\nDie Frau bleibt am 3. Tag.");
    }
}
