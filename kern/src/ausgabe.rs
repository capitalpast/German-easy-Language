//! Ergebnis speichern: als PDF oder als OpenDocument-Text (.odt).
//! Ohne fremde Bibliotheken: Das PDF nutzt die eingebaute Schrift Helvetica, das ODT ist ein kleines ZIP mit XML.
//! Aufbau: Titel, dann die Leichte Sprache. Wenn ein Original da ist: danach die Überschrift „Original“ und das Original.
use anyhow::Result;
use std::io::Write;

/// Ein Teil vom Dokument: Überschrift oder Absatz. Absätze dürfen Zeilen-Umbrüche (\n) enthalten.
enum Teil { Titel(String), Ueberschrift(String), Absatz(String), Klein(String) }

fn teile(titel: &str, leicht: &str, original: &str, hinweis: &str) -> Vec<Teil> {
    let absaetze = |t: &str| t.split("\n\n").map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect::<Vec<_>>();
    let mut v = vec![Teil::Titel(titel.to_string())];
    if !hinweis.trim().is_empty() { v.push(Teil::Klein(hinweis.trim().to_string())); }
    v.extend(absaetze(leicht).into_iter().map(Teil::Absatz));
    if !original.trim().is_empty() {
        v.push(Teil::Ueberschrift("Original".into()));
        v.extend(absaetze(original).into_iter().map(Teil::Absatz));
    }
    v
}

// ---------- OpenDocument ----------

fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// OpenDocument-Text. Öffnet sich in LibreOffice, OpenOffice und Word.
pub fn odt(titel: &str, leicht: &str, original: &str, hinweis: &str) -> Result<Vec<u8>> {
    let mut koerper = String::new();
    for t in teile(titel, leicht, original, hinweis) {
        let zeilen = |s: &str| s.lines().map(xml).collect::<Vec<_>>().join("<text:line-break/>");
        koerper += &match t {
            Teil::Titel(s) => format!(r#"<text:h text:style-name="Titel" text:outline-level="1">{}</text:h>"#, xml(&s)),
            Teil::Ueberschrift(s) => format!(r#"<text:h text:style-name="Ueber" text:outline-level="2">{}</text:h>"#, xml(&s)),
            Teil::Absatz(s) => format!(r#"<text:p text:style-name="Text">{}</text:p>"#, zeilen(&s)),
            Teil::Klein(s) => format!(r#"<text:p text:style-name="Klein">{}</text:p>"#, zeilen(&s)),
        };
    }
    let inhalt = format!(r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.2">
<office:automatic-styles>
<style:style style:name="Titel" style:family="paragraph"><style:paragraph-properties fo:margin-bottom="0.4cm"/><style:text-properties style:font-name="Arial" fo:font-family="Arial" fo:font-size="20pt" fo:font-weight="bold"/></style:style>
<style:style style:name="Ueber" style:family="paragraph"><style:paragraph-properties fo:margin-top="0.6cm" fo:margin-bottom="0.3cm"/><style:text-properties fo:font-family="Arial" fo:font-size="16pt" fo:font-weight="bold"/></style:style>
<style:style style:name="Text" style:family="paragraph"><style:paragraph-properties fo:line-height="150%" fo:margin-bottom="0.35cm"/><style:text-properties fo:font-family="Arial" fo:font-size="14pt"/></style:style>
<style:style style:name="Klein" style:family="paragraph"><style:paragraph-properties fo:margin-bottom="0.5cm"/><style:text-properties fo:font-family="Arial" fo:font-size="10pt" fo:color="#4a4a4a"/></style:style>
</office:automatic-styles>
<office:body><office:text>{koerper}</office:text></office:body>
</office:document-content>"##);
    let manifest = r#"<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2">
<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.text"/>
<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>
</manifest:manifest>"#;
    let mut puffer = std::io::Cursor::new(vec![]);
    {
        let mut z = zip::ZipWriter::new(&mut puffer);
        // „mimetype“ muss die erste Datei sein und darf nicht gepackt sein.
        z.start_file("mimetype", zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored))?;
        z.write_all(b"application/vnd.oasis.opendocument.text")?;
        let gepackt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        z.start_file("META-INF/manifest.xml", gepackt)?;
        z.write_all(manifest.as_bytes())?;
        z.start_file("content.xml", gepackt)?;
        z.write_all(inhalt.as_bytes())?;
        z.finish()?;
    }
    Ok(puffer.into_inner())
}

// ---------- PDF ----------

/// Breite der Zeichen in Helvetica (1/1000 der Schrift-Größe), Zeichen 32 bis 126.
const BREITE: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556,
    1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556,
    333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

/// Zeichen in den Windows-Zeichensatz (WinAnsi), den die eingebaute PDF-Schrift kennt. Unbekannte Zeichen werden „?“.
fn winansi(c: char) -> u8 {
    match c {
        '€' => 0x80, '‚' => 0x82, '„' => 0x84, '…' => 0x85, '‘' => 0x91, '’' => 0x92, '“' => 0x93, '”' => 0x94, '•' => 0x95, '–' => 0x96, '—' => 0x97,
        '\u{a0}' => b' ',
        c if (c as u32) < 0x80 || ((c as u32) >= 0xa0 && (c as u32) <= 0xff) => c as u8,
        _ => b'?',
    }
}
fn breite_zeichen(b: u8) -> u16 {
    match b {
        32..=126 => BREITE[(b - 32) as usize],
        0xe4 | 0xe0 | 0xe1 | 0xe2 => 556, 0xf6 | 0xf3 | 0xf2 | 0xf4 => 556, 0xfc | 0xfa | 0xf9 | 0xfb => 556, 0xe9 | 0xe8 | 0xea => 556,
        0xc4 | 0xc0 | 0xc1 => 667, 0xd6 | 0xd3 => 778, 0xdc | 0xda => 722, 0xdf => 611, 0xb7 => 278,
        0x84 | 0x93 | 0x94 | 0x91 | 0x92 | 0x82 => 333, 0x96 => 556, 0x97 => 1000, 0x85 => 1000, 0x80 => 556,
        _ => 556,
    }
}
fn breite(s: &[u8], groesse: f32, fett: bool) -> f32 {
    s.iter().map(|&b| breite_zeichen(b) as f32).sum::<f32>() * groesse / 1000.0 * if fett { 1.08 } else { 1.0 }
}
/// Bricht eine Zeile an Leerzeichen um, damit sie in `max` Punkte passt.
fn umbrechen(zeile: &[u8], groesse: f32, fett: bool, max: f32) -> Vec<Vec<u8>> {
    let mut aus = vec![];
    let mut jetzt: Vec<u8> = vec![];
    for wort in zeile.split(|&b| b == b' ').filter(|w| !w.is_empty()) {
        let mut probe = jetzt.clone();
        if !probe.is_empty() { probe.push(b' '); }
        probe.extend_from_slice(wort);
        if breite(&probe, groesse, fett) <= max || jetzt.is_empty() { jetzt = probe; } else { aus.push(std::mem::take(&mut jetzt)); jetzt = wort.to_vec(); }
    }
    if !jetzt.is_empty() || aus.is_empty() { aus.push(jetzt); }
    aus
}
fn pdf_text(s: &[u8]) -> String {
    let mut aus = String::new();
    for &b in s {
        match b { b'(' | b')' | b'\\' => { aus.push('\\'); aus.push(b as char); } 32..=126 => aus.push(b as char), _ => aus += &format!("\\{:03o}", b) }
    }
    aus
}

/// PDF in A4. Schrift Helvetica, Text 14 Punkt mit 1,5 Zeilen-Abstand. Mehrere Seiten, wenn nötig.
pub fn pdf(titel: &str, leicht: &str, original: &str, hinweis: &str) -> Vec<u8> {
    let (breite_seite, hoehe, rand) = (595.0_f32, 842.0_f32, 64.0_f32);
    let max = breite_seite - 2.0 * rand;
    let mut seiten: Vec<String> = vec![String::new()];
    let mut y = hoehe - rand;
    let zeile = |seiten: &mut Vec<String>, y: &mut f32, text: &[u8], groesse: f32, fett: bool, abstand: f32, grau: bool| {
        if *y - groesse < rand { seiten.push(String::new()); *y = hoehe - rand; }
        *y -= groesse;
        let s = seiten.last_mut().unwrap();
        *s += &format!("BT /{} {} Tf {} g {} {} Td ({}) Tj ET\n", if fett { "F2" } else { "F1" }, groesse, if grau { "0.3" } else { "0" }, rand, *y, pdf_text(text));
        *y -= abstand;
    };
    for t in teile(titel, leicht, original, hinweis) {
        let (text, groesse, fett, nach, grau) = match &t {
            Teil::Titel(s) => (s.as_str(), 20.0, true, 14.0, false),
            Teil::Ueberschrift(s) => { y -= 14.0; (s.as_str(), 16.0, true, 10.0, false) }
            Teil::Absatz(s) => (s.as_str(), 14.0, false, 10.0, false),
            Teil::Klein(s) => (s.as_str(), 10.0, false, 12.0, true),
        };
        for z in text.lines() {
            let bytes: Vec<u8> = z.chars().map(winansi).collect();
            for teil in umbrechen(&bytes, groesse, fett, max) { zeile(&mut seiten, &mut y, &teil, groesse, fett, groesse * 0.5, grau); }
        }
        y -= nach;
    }
    // Objekte: 1 Katalog, 2 Seiten-Liste, 3 und 4 Schriften, dann je Seite: Seite und Inhalt.
    let mut obj: Vec<String> = vec![];
    let n = seiten.len();
    let kinder: Vec<String> = (0..n).map(|i| format!("{} 0 R", 5 + 2 * i)).collect();
    obj.push("<< /Type /Catalog /Pages 2 0 R >>".into());
    obj.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kinder.join(" "), n));
    obj.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into());
    obj.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".into());
    for (i, inhalt) in seiten.iter().enumerate() {
        obj.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {breite_seite} {hoehe}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>", 6 + 2 * i));
        obj.push(format!("<< /Length {} >>\nstream\n{}endstream", inhalt.len(), inhalt));
    }
    let mut aus: Vec<u8> = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut stellen = vec![];
    for (i, o) in obj.iter().enumerate() {
        stellen.push(aus.len());
        aus.extend_from_slice(format!("{} 0 obj\n{}\nendobj\n", i + 1, o).as_bytes());
    }
    let xref = aus.len();
    aus.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", obj.len() + 1).as_bytes());
    for s in stellen { aus.extend_from_slice(format!("{s:010} 00000 n \n").as_bytes()); }
    aus.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", obj.len() + 1).as_bytes());
    aus
}

#[cfg(test)]
mod tests {
    use super::*;
    const LEICHT: &str = "Sie bekommen das Geld nur unter einer Bedingung.\nSie müssen alle Papiere bringen.\n\nDas ist wichtig: Größe, Straße, „Zitat“ – fertig.";
    #[test] fn odt_kann_man_wieder_lesen() {
        let d = odt("Mein Text", LEICHT, "Die Bewilligung <erfolgt> & mehr.", "Vom Computer geschrieben.").unwrap();
        let text = crate::dokument::text_aus_datei("x.odt", &d).unwrap();
        assert!(text.contains("Sie müssen alle Papiere bringen."));
        assert!(text.contains("Original") && text.contains("Die Bewilligung <erfolgt> & mehr."));
    }
    #[test] fn pdf_kann_man_wieder_lesen() {
        let lang = (0..80).map(|i| format!("Zeile {i}: Das ist ein langer Satz, der umgebrochen werden muss, weil er sehr lang ist.")).collect::<Vec<_>>().join("\n");
        let d = pdf("Mein Text", &format!("{LEICHT}\n\n{lang}"), "Original (mit Klammern) \\ und Umlauten: äöü", "");
        assert!(d.starts_with(b"%PDF")); assert!(!String::from_utf8_lossy(&d).contains("/Count 1 "), "mehrere Seiten");
        let text = crate::dokument::text_aus_datei("x.pdf", &d).unwrap();
        assert!(text.contains("Straße"), "{text}");
        assert!(text.contains("Zeile 79"));
    }
}
