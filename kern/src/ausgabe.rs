//! Ergebnis speichern: als PDF oder als OpenDocument-Text (.odt).
//! Beide nutzen die Schrift der App, Atkinson Hyperlegible Next. Sie ist in beide Dateien eingebettet.
//! Das PDF wird von Hand geschrieben, das ODT ist ein kleines ZIP mit XML.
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

/// Die Schrift-Dateien, die in jedes ODT kommen.
fn odt_schriften() -> [(&'static str, &'static [u8]); 2] {
    [("AtkinsonHyperlegibleNext-Regular.ttf", SCHRIFT), ("AtkinsonHyperlegibleNext-Bold.ttf", SCHRIFT_FETT)]
}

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
    // Die Schrift steckt im Dokument (Ordner „Fonts“). LibreOffice nutzt sie auch dann, wenn sie auf dem Computer fehlt.
    // Andere Programme nehmen sonst eine ähnliche serifenlose Schrift.
    let quellen: String = odt_schriften().iter().map(|(datei, _)| format!(r#"<svg:font-face-uri xlink:href="Fonts/{datei}" xlink:type="simple"><svg:font-face-format svg:string="truetype"/></svg:font-face-uri>"#)).collect();
    let schriften = format!(r#"<office:font-face-decls><style:font-face style:name="{SCHRIFT_NAME}" svg:font-family="&apos;{SCHRIFT_NAME}&apos;" style:font-family-generic="swiss" style:font-pitch="variable"><svg:font-face-src>{quellen}</svg:font-face-src></style:font-face></office:font-face-decls>"#);
    let inhalt = format!(r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" office:version="1.2">
{schriften}
<office:automatic-styles>
<style:style style:name="Titel" style:family="paragraph"><style:paragraph-properties fo:margin-bottom="0.4cm"/><style:text-properties style:font-name="{SCHRIFT_NAME}" fo:font-size="20pt" fo:font-weight="bold"/></style:style>
<style:style style:name="Ueber" style:family="paragraph"><style:paragraph-properties fo:margin-top="0.6cm" fo:margin-bottom="0.3cm"/><style:text-properties style:font-name="{SCHRIFT_NAME}" fo:font-size="16pt" fo:font-weight="bold"/></style:style>
<style:style style:name="Text" style:family="paragraph"><style:paragraph-properties fo:line-height="150%" fo:margin-bottom="0.35cm"/><style:text-properties style:font-name="{SCHRIFT_NAME}" fo:font-size="14pt"/></style:style>
<style:style style:name="Klein" style:family="paragraph"><style:paragraph-properties fo:margin-bottom="0.5cm"/><style:text-properties style:font-name="{SCHRIFT_NAME}" fo:font-size="10pt" fo:color="#4a4a4a"/></style:style>
</office:automatic-styles>
<office:body><office:text>{koerper}</office:text></office:body>
</office:document-content>"##);
    let dateien: String = odt_schriften().iter().map(|(datei, _)| format!(r#"<manifest:file-entry manifest:full-path="Fonts/{datei}" manifest:media-type="application/x-font-ttf"/>"#)).collect();
    let manifest = format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2">
<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.text"/>
<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>
{dateien}
</manifest:manifest>"#);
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
        for (datei, daten) in odt_schriften() {
            z.start_file(format!("Fonts/{datei}"), gepackt)?;
            z.write_all(daten)?;
        }
        z.finish()?;
    }
    Ok(puffer.into_inner())
}

// ---------- PDF ----------

/// Die Schrift der App: Atkinson Hyperlegible Next (SIL Open Font License 1.1, siehe kern/schrift/OFL.txt).
/// Sie steckt im Programm und wird in jedes PDF und ODT eingebettet. So sieht das Dokument überall gleich aus.
pub const SCHRIFT_NAME: &str = "Atkinson Hyperlegible Next";
const SCHRIFT: &[u8] = include_bytes!("../schrift/AtkinsonHyperlegibleNext-Regular.ttf");
const SCHRIFT_FETT: &[u8] = include_bytes!("../schrift/AtkinsonHyperlegibleNext-Bold.ttf");

/// Zeichen 0x80 bis 0x9f im Windows-Zeichensatz (WinAnsi). 0 heißt: nicht belegt.
const WINANSI_80: [u32; 32] = [
    0x20ac, 0, 0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021, 0x02c6, 0x2030, 0x0160, 0x2039, 0x0152, 0, 0x017d, 0,
    0, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x02dc, 0x2122, 0x0161, 0x203a, 0x0153, 0, 0x017e, 0x0178,
];

/// Zeichen in den Windows-Zeichensatz (WinAnsi), den die einfache PDF-Schrift nutzt. Unbekannte Zeichen werden „?“.
fn winansi(c: char) -> u8 {
    let u = c as u32;
    if u == 0xa0 { return b' '; }
    if u < 0x80 || (0xa0..=0xff).contains(&u) { return u as u8; }
    WINANSI_80.iter().position(|&w| w == u).map(|i| 0x80 + i as u8).unwrap_or(b'?')
}
fn unicode(b: u8) -> Option<char> {
    match b { 0x80..=0x9f => char::from_u32(WINANSI_80[(b - 0x80) as usize]).filter(|&c| c != '\0'), _ => Some(b as char) }
}

/// Maße einer Schrift für das PDF: Breite jedes Zeichens (1/1000 der Schrift-Größe) und Werte für die Beschreibung.
struct Masse { breite: [u16; 256], kasten: [i32; 4], oben: i32, unten: i32, gross: i32, name: String }

fn masse(daten: &[u8]) -> Masse {
    let f = ttf_parser::Face::parse(daten, 0).expect("Schrift-Datei ist kaputt");
    let em = f.units_per_em() as f32;
    let k = |v: i16| (v as f32 * 1000.0 / em).round() as i32;
    let leer = f.glyph_index(' ').and_then(|g| f.glyph_hor_advance(g)).unwrap_or(0);
    let mut breite = [0u16; 256];
    for b in 32..=255u8 {
        let g = unicode(b).and_then(|c| f.glyph_index(c)).or_else(|| f.glyph_index('?'));
        let w = g.and_then(|g| f.glyph_hor_advance(g)).unwrap_or(leer);
        breite[b as usize] = (w as f32 * 1000.0 / em).round() as u16;
    }
    let r = f.global_bounding_box();
    let name = f.names().into_iter().find(|n| n.name_id == ttf_parser::name_id::POST_SCRIPT_NAME).and_then(|n| n.to_string()).unwrap_or_else(|| "AtkinsonHyperlegibleNext".into());
    Masse { breite, kasten: [k(r.x_min), k(r.y_min), k(r.x_max), k(r.y_max)], oben: k(f.ascender()), unten: k(f.descender()), gross: k(f.capital_height().unwrap_or(f.ascender())), name }
}
fn alle_masse() -> &'static [Masse; 2] {
    static M: std::sync::OnceLock<[Masse; 2]> = std::sync::OnceLock::new();
    M.get_or_init(|| [masse(SCHRIFT), masse(SCHRIFT_FETT)])
}

fn breite(s: &[u8], groesse: f32, fett: bool) -> f32 {
    let m = &alle_masse()[fett as usize];
    s.iter().map(|&b| m.breite[b as usize] as f32).sum::<f32>() * groesse / 1000.0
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
fn packen(daten: &[u8]) -> Vec<u8> {
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::best());
    z.write_all(daten).expect("Packen im Speicher");
    z.finish().expect("Packen im Speicher")
}
/// Ein gepackter PDF-Datenstrom mit Kopf.
fn strom(kopf: &str, daten: &[u8]) -> Vec<u8> {
    let p = packen(daten);
    let mut v = format!("<< /Length {} /Filter /FlateDecode{kopf} >>\nstream\n", p.len()).into_bytes();
    v.extend_from_slice(&p);
    v.extend_from_slice(b"\nendstream");
    v
}

/// PDF in A4. Schrift Atkinson Hyperlegible Next (eingebettet), Text 14 Punkt mit 1,5 Zeilen-Abstand. Mehrere Seiten, wenn nötig.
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
    // Objekte: 1 Katalog, 2 Seiten-Liste, 3 und 4 Schriften, 5 bis 8 Beschreibung und Datei der Schriften,
    // 9 Angaben zum Dokument, dann je Seite: Seite und Inhalt.
    const ERSTE_SEITE: usize = 10;
    let mut obj: Vec<Vec<u8>> = vec![];
    let n = seiten.len();
    let kinder: Vec<String> = (0..n).map(|i| format!("{} 0 R", ERSTE_SEITE + 2 * i)).collect();
    obj.push(b"<< /Type /Catalog /Pages 2 0 R /Lang (de) >>".to_vec());
    obj.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kinder.join(" "), n).into_bytes());
    let m = alle_masse();
    for (i, mm) in m.iter().enumerate() {
        let breiten: Vec<String> = (32..=255).map(|b| mm.breite[b].to_string()).collect();
        obj.push(format!("<< /Type /Font /Subtype /TrueType /BaseFont /{} /FirstChar 32 /LastChar 255 /Widths [{}] /Encoding /WinAnsiEncoding /FontDescriptor {} 0 R >>",
            mm.name, breiten.join(" "), 5 + 2 * i).into_bytes());
    }
    for (i, (mm, datei)) in m.iter().zip([SCHRIFT, SCHRIFT_FETT]).enumerate() {
        let [x0, y0, x1, y1] = mm.kasten;
        obj.push(format!("<< /Type /FontDescriptor /FontName /{} /FontFamily ({SCHRIFT_NAME}) /Flags 32 /FontBBox [{x0} {y0} {x1} {y1}] /ItalicAngle 0 /Ascent {} /Descent {} /CapHeight {} /StemV {} /FontWeight {} /FontFile2 {} 0 R >>",
            mm.name, mm.oben, mm.unten, mm.gross, if i == 0 { 80 } else { 140 }, if i == 0 { 400 } else { 700 }, 6 + 2 * i).into_bytes());
        obj.push(strom(&format!(" /Length1 {}", datei.len()), datei));
    }
    obj.push(format!("<< /Title ({}) /Producer (Deutsch. Direkt.) >>", pdf_text(&titel.chars().map(winansi).collect::<Vec<_>>())).into_bytes());
    for (i, inhalt) in seiten.iter().enumerate() {
        obj.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {breite_seite} {hoehe}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>", ERSTE_SEITE + 1 + 2 * i).into_bytes());
        obj.push(strom("", inhalt.as_bytes()));
    }
    let mut aus: Vec<u8> = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut stellen = vec![];
    for (i, o) in obj.iter().enumerate() {
        stellen.push(aus.len());
        aus.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        aus.extend_from_slice(o);
        aus.extend_from_slice(b"\nendobj\n");
    }
    let xref = aus.len();
    aus.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", obj.len() + 1).as_bytes());
    for s in stellen { aus.extend_from_slice(format!("{s:010} 00000 n \n").as_bytes()); }
    aus.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R /Info 9 0 R >>\nstartxref\n{xref}\n%%EOF\n", obj.len() + 1).as_bytes());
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
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&d)).unwrap();
        assert!(zip.by_name("Fonts/AtkinsonHyperlegibleNext-Regular.ttf").is_ok(), "Schrift eingebettet");
        let mut inhalt = String::new();
        std::io::Read::read_to_string(&mut zip.by_name("content.xml").unwrap(), &mut inhalt).unwrap();
        assert!(inhalt.contains(r#"style:font-name="Atkinson Hyperlegible Next""#) && !inhalt.contains("Arial"));
    }
    #[test] fn pdf_kann_man_wieder_lesen() {
        let lang = (0..80).map(|i| format!("Zeile {i}: Das ist ein langer Satz, der umgebrochen werden muss, weil er sehr lang ist.")).collect::<Vec<_>>().join("\n");
        let d = pdf("Mein Text", &format!("{LEICHT}\n\n{lang}"), "Original (mit Klammern) \\ und Umlauten: äöü", "");
        assert!(d.starts_with(b"%PDF")); assert!(!String::from_utf8_lossy(&d).contains("/Count 1 "), "mehrere Seiten");
        let text = crate::dokument::text_aus_datei("x.pdf", &d).unwrap();
        assert!(text.contains("Straße"), "{text}");
        assert!(text.contains("Zeile 79"));
        assert!(text.contains("„Zitat“ – fertig"), "{text}");
        let roh = String::from_utf8_lossy(&d);
        assert!(roh.contains("/BaseFont /AtkinsonHyperlegibleNext-Regular") && roh.contains("/FontFile2") && !roh.contains("Helvetica"));
    }
}
