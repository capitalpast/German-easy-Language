//! Text aus Dateien holen, die Nutzer in das Übersetzungs-Feld ziehen: PDF, Word (.docx), OpenDocument (.odt) und reiner Text.
use anyhow::{anyhow, bail, Result};
use regex::Regex;
use std::io::Read;

/// Holt den Text aus einer Datei. Die Art erkennt die Funktion an der Endung und am Inhalt.
pub fn text_aus_datei(name: &str, daten: &[u8]) -> Result<String> {
    let endung = name.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default();
    let roh = if daten.starts_with(b"%PDF") || endung == "pdf" {
        pdf(daten)?
    } else if daten.starts_with(b"PK") && (endung == "docx" || endung == "docm" || endung == "dotx") {
        docx(daten)?
    } else if daten.starts_with(b"PK") && (endung == "odt" || endung == "ott") {
        odt(daten)?
    } else if endung == "doc" {
        bail!("Alte Word-Dateien (.doc) kann die App nicht lesen. Bitte speichern Sie die Datei in Word neu als .docx oder als PDF.")
    } else if daten.starts_with(b"PK") || daten.contains(&0) {
        bail!("Dateien mit der Endung .{endung} kann die App nicht lesen. Die App liest: Text-Dateien, PDF, Word (.docx) und OpenDocument (.odt).")
    } else if endung == "rtf" || daten.starts_with(b"{\\rtf") {
        bail!("RTF-Dateien kann die App nicht lesen. Bitte speichern Sie die Datei als .docx, als PDF oder als Text-Datei.")
    } else {
        // Reiner Text: UTF-8, sonst Windows-Zeichensatz (ältere Text-Dateien aus Windows).
        match std::str::from_utf8(daten.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(daten)) {
            Ok(s) => s.to_string(),
            Err(_) => daten.iter().map(|&b| windows_1252(b)).collect(),
        }
    };
    let text = saeubern(&roh);
    if text.chars().filter(|c| c.is_alphabetic()).count() < 3 {
        if endung == "pdf" { bail!("In dieser PDF-Datei ist kein Text. Vielleicht ist die Datei ein Scan. Ein Scan ist ein Foto von Papier. Scans kann die App noch nicht lesen.") }
        bail!("In dieser Datei ist kein Text.")
    }
    Ok(text)
}

/// Zeilen säubern, Absätze behalten: höchstens 1 Leerzeile hintereinander.
fn saeubern(roh: &str) -> String {
    let mut text = String::new();
    let mut leer = 0;
    for zeile in roh.lines().map(str::trim) {
        if zeile.is_empty() { leer += 1; continue }
        if !text.is_empty() { text.push_str(if leer > 0 { "\n\n" } else { "\n" }) }
        text.push_str(zeile);
        leer = 0;
    }
    text
}

/// Liest den Text einer PDF Seite für Seite. Eine kaputte Seite stoppt nicht die ganze Datei:
/// Scheitert der genaue Leser auf einer Seite, versucht es ein einfacher Leser. Gelingt auch das nicht, fehlt nur diese Seite.
/// PDFs mit Kopier-Schutz ohne Passwort (z. B. aus Scan-Programmen) werden vorher entschlüsselt.
fn pdf(daten: &[u8]) -> Result<String> {
    use pdf_extract::{Document, PlainTextOutput};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let mut doc = Document::load_mem(daten).map_err(|_| anyhow!("Diese PDF-Datei ist beschädigt. Die App kann sie nicht öffnen."))?;
    if doc.is_encrypted() && doc.decrypt("").is_err() {
        bail!("Diese PDF-Datei ist mit einem Passwort geschützt. Die App kann sie nicht öffnen.")
    }
    let seiten: Vec<u32> = doc.get_pages().keys().copied().collect();
    let mut text = String::new();
    for nr in seiten {
        let genau = catch_unwind(AssertUnwindSafe(|| {
            let mut s = String::new();
            pdf_extract::output_doc_page(&doc, &mut PlainTextOutput::new(&mut s), nr).ok().map(|_| s)
        })).ok().flatten();
        let seite = genau.or_else(|| catch_unwind(AssertUnwindSafe(|| doc.extract_text(&[nr]).ok())).ok().flatten()).unwrap_or_default();
        text.push_str(&seite);
        text.push('\n');
    }
    Ok(text)
}

fn aus_zip(daten: &[u8], datei: &str) -> Result<String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(daten)).map_err(|_| anyhow!("Die Datei ist beschädigt."))?;
    let mut s = String::new();
    z.by_name(datei).map_err(|_| anyhow!("Die Datei ist beschädigt."))?.take(200 << 20).read_to_string(&mut s)?;
    Ok(s)
}

fn entitaeten(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// Word: Absätze sind <w:p>, Text steht in <w:t>.
fn docx(daten: &[u8]) -> Result<String> {
    let xml = aus_zip(daten, "word/document.xml")?;
    let absatz = Regex::new(r"(?s)<w:p[ >].*?</w:p>|<w:p/>").unwrap();
    let teil = Regex::new(r"(?s)<w:t(?: [^>]*)?>(.*?)</w:t>|<w:tab/>|<w:br/>|<w:cr/>").unwrap();
    let mut aus = vec![];
    for p in absatz.find_iter(&xml) {
        let mut zeile = String::new();
        for c in teil.captures_iter(p.as_str()) {
            match c.get(1) { Some(t) => zeile.push_str(&entitaeten(t.as_str())), None => zeile.push(if c[0].contains("tab") { ' ' } else { '\n' }) }
        }
        aus.push(zeile);
    }
    Ok(aus.join("\n\n"))
}

/// OpenDocument: Absätze sind <text:p> und <text:h>.
fn odt(daten: &[u8]) -> Result<String> {
    let xml = aus_zip(daten, "content.xml")?;
    let absatz = Regex::new(r"(?s)<text:(p|h)[ >].*?</text:(p|h)>").unwrap();
    let marke = Regex::new(r"<[^>]+>").unwrap();
    let aus: Vec<String> = absatz.find_iter(&xml).map(|p| {
        let s = p.as_str().replace("<text:line-break/>", "\n").replace("<text:tab/>", " ").replace("<text:s/>", " ");
        entitaeten(&marke.replace_all(&s, ""))
    }).collect();
    Ok(aus.join("\n\n"))
}

fn windows_1252(b: u8) -> char {
    const OBEN: [char; 32] = ['€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ'];
    if (0x80..0xa0).contains(&b) { OBEN[(b - 0x80) as usize] } else { b as char }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn zip_mit(datei: &str, inhalt: &str) -> Vec<u8> {
        let mut puffer = std::io::Cursor::new(vec![]);
        let mut z = zip::ZipWriter::new(&mut puffer);
        z.start_file(datei, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut z, inhalt.as_bytes()).unwrap();
        z.finish().unwrap();
        puffer.into_inner()
    }
    #[test] fn word_datei() {
        let xml = r#"<w:document><w:body><w:p><w:r><w:t>Sehr geehrte</w:t></w:r><w:r><w:t xml:space="preserve"> Frau M&amp;M,</w:t></w:r></w:p><w:p/><w:p><w:r><w:t>Danke.</w:t></w:r></w:p></w:body></w:document>"#;
        assert_eq!(text_aus_datei("brief.docx", &zip_mit("word/document.xml", xml)).unwrap(), "Sehr geehrte Frau M&M,\n\nDanke.");
    }
    #[test] fn opendocument_datei() {
        let xml = r#"<office:text><text:h text:outline-level="1">Titel</text:h><text:p text:style-name="P1">Ein<text:s/>Satz.</text:p></office:text>"#;
        assert_eq!(text_aus_datei("brief.odt", &zip_mit("content.xml", xml)).unwrap(), "Titel\n\nEin Satz.");
    }
    #[test] fn text_in_windows_zeichensatz() {
        assert_eq!(text_aus_datei("alt.txt", b"Gr\xfc\xdfe aus K\xf6ln").unwrap(), "Grüße aus Köln");
    }
    #[test] fn unbekannte_und_alte_dateien() {
        assert!(text_aus_datei("x.doc", b"\xd0\xcf\x11\xe0").unwrap_err().to_string().contains(".docx"));
        assert!(text_aus_datei("bild.png", b"\x89PNG\x00\x00").unwrap_err().to_string().contains(".png"));
    }
}
