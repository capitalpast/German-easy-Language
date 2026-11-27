//! Pakete: ZIP mit `manifest.json` (Dateiliste mit SHA-256) und `manifest.sig` (Ed25519 über die Bytes des Manifests).
use anyhow::{anyhow, bail, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io::{Read, Write}, path::{Component, Path, PathBuf}};

pub const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DateiEintrag { pub pfad: String, pub sha256: String, pub groesse: u64 }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Manifest {
    pub format: u32,
    /// "inhalt" oder "modell". Inhalts- und Modell-Updates laufen getrennt.
    pub typ: String,
    pub name: String,
    pub version: String,
    pub mindest_app: String,
    pub erstellt: String,
    #[serde(default)]
    pub beschreibung: String,
    pub dateien: Vec<DateiEintrag>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Vertraut { pub id: String, pub oeffentlich: String }

/// Zerlegt "1.2.3" in Zahlen. Fehlende Teile zählen als 0.
pub fn version_zahlen(v: &str) -> Result<(u64, u64, u64)> {
    let t: Vec<&str> = v.split('.').collect();
    if t.is_empty() || t.len() > 3 { bail!("Ungültige Versionsnummer: {v}") }
    let z = |i: usize| -> Result<u64> { t.get(i).map_or(Ok(0), |s| s.parse().map_err(|_| anyhow!("Ungültige Versionsnummer: {v}"))) };
    Ok((z(0)?, z(1)?, z(2)?))
}

pub fn sha256_hex(daten: &[u8]) -> String { hex::encode(Sha256::digest(daten)) }

pub fn schluessel_erzeugen() -> (String, String) {
    let sk = SigningKey::generate(&mut rand::rngs::OsRng);
    (B64.encode(sk.to_bytes()), B64.encode(sk.verifying_key().to_bytes()))
}

fn signier_schluessel(b64: &str) -> Result<SigningKey> {
    let b: [u8; 32] = B64.decode(b64.trim())?.try_into().map_err(|_| anyhow!("Privater Schlüssel hat die falsche Länge"))?;
    Ok(SigningKey::from_bytes(&b))
}

fn pruef_schluessel(b64: &str) -> Result<VerifyingKey> {
    let b: [u8; 32] = B64.decode(b64.trim())?.try_into().map_err(|_| anyhow!("Öffentlicher Schlüssel hat die falsche Länge"))?;
    Ok(VerifyingKey::from_bytes(&b)?)
}

/// Ein Pfad im Paket darf nur nach unten zeigen: kein "..", kein absoluter Pfad, kein Laufwerk.
fn sicherer_pfad(p: &str) -> Result<PathBuf> {
    let pfad = Path::new(p);
    if p.is_empty() || p.contains('\\') || !pfad.components().all(|c| matches!(c, Component::Normal(_))) {
        bail!("Unsicherer Pfad im Paket: {p}")
    }
    Ok(pfad.to_path_buf())
}

fn dateien_sammeln(wurzel: &Path, ordner: &Path, liste: &mut Vec<PathBuf>) -> Result<()> {
    let mut e: Vec<_> = fs::read_dir(ordner)?.collect::<std::io::Result<_>>()?;
    e.sort_by_key(|x| x.file_name());
    for x in e {
        let p = x.path();
        if p.is_dir() { dateien_sammeln(wurzel, &p, liste)? } else { liste.push(p.strip_prefix(wurzel)?.to_path_buf()) }
    }
    Ok(())
}

/// Baut aus einem Ordner ein signiertes Paket. `manifest.json` und `manifest.sig` im Ordner werden ignoriert.
pub fn bauen(quelle: &Path, ziel_zip: &Path, typ: &str, name: &str, version: &str, mindest_app: &str,
             beschreibung: &str, erstellt: &str, privat_b64: &str) -> Result<Manifest> {
    version_zahlen(version)?;
    let sk = signier_schluessel(privat_b64)?;
    let mut pfade = vec![];
    dateien_sammeln(quelle, quelle, &mut pfade)?;
    let mut dateien = vec![];
    let mut inhalte = vec![];
    for p in pfade {
        let rel = p.to_string_lossy().replace('\\', "/");
        if rel == "manifest.json" || rel == "manifest.sig" { continue }
        let daten = fs::read(quelle.join(&p))?;
        dateien.push(DateiEintrag { pfad: rel.clone(), sha256: sha256_hex(&daten), groesse: daten.len() as u64 });
        inhalte.push((rel, daten));
    }
    let manifest = Manifest { format: FORMAT, typ: typ.into(), name: name.into(), version: version.into(),
        mindest_app: mindest_app.into(), erstellt: erstellt.into(), beschreibung: beschreibung.into(), dateien };
    let m_bytes = serde_json::to_vec_pretty(&manifest)?;
    let sig = B64.encode(sk.sign(&m_bytes).to_bytes());
    let mut zip = zip::ZipWriter::new(fs::File::create(ziel_zip)?);
    let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("manifest.json", opt)?; zip.write_all(&m_bytes)?;
    zip.start_file("manifest.sig", opt)?; zip.write_all(sig.as_bytes())?;
    for (rel, daten) in inhalte { zip.start_file(rel, opt)?; zip.write_all(&daten)?; }
    zip.finish()?;
    Ok(manifest)
}

/// Prüft Signatur und alle Prüfsummen und entpackt erst danach nach `ziel`.
/// Bei jedem Fehler bleibt `ziel` leer. Gibt das Manifest und die Kennung des Schlüssels zurück.
/// Liest nur das Manifest, ohne Prüfung. Nur für die Frage „Welches Paket ist das?“. Installiert wird immer über `pruefen_und_entpacken`.
pub fn manifest_lesen(zip_pfad: &Path) -> Result<Manifest> {
    let mut zip = zip::ZipArchive::new(fs::File::open(zip_pfad)?)?;
    let mut b = vec![];
    zip.by_name("manifest.json")?.read_to_end(&mut b)?;
    Ok(serde_json::from_slice(&b)?)
}

pub fn pruefen_und_entpacken(zip_pfad: &Path, ziel: &Path, vertraut: &[Vertraut], app_version: &str) -> Result<(Manifest, String)> {
    let mut zip = zip::ZipArchive::new(fs::File::open(zip_pfad).context("Die Paket-Datei lässt sich nicht öffnen")?)
        .context("Die Datei ist kein gültiges ZIP-Paket")?;
    let lies = |zip: &mut zip::ZipArchive<fs::File>, n: &str| -> Result<Vec<u8>> {
        let mut f = zip.by_name(n).map_err(|_| anyhow!("Im Paket fehlt die Datei {n}"))?;
        let mut b = vec![]; f.read_to_end(&mut b)?; Ok(b)
    };
    let m_bytes = lies(&mut zip, "manifest.json")?;
    let sig_b = B64.decode(String::from_utf8(lies(&mut zip, "manifest.sig")?)?.trim()).context("Die Signatur ist beschädigt")?;
    let sig = Signature::from_slice(&sig_b).map_err(|_| anyhow!("Die Signatur ist beschädigt"))?;
    let schluessel = vertraut.iter().find(|v| pruef_schluessel(&v.oeffentlich).map(|k| k.verify(&m_bytes, &sig).is_ok()).unwrap_or(false))
        .ok_or_else(|| anyhow!("Die Signatur passt zu keinem vertrauten Schlüssel. Das Paket wird nicht installiert."))?;
    let manifest: Manifest = serde_json::from_slice(&m_bytes).context("Das Manifest ist fehlerhaft")?;
    if manifest.format != FORMAT { bail!("Unbekanntes Paketformat {}", manifest.format) }
    if manifest.typ != "inhalt" && manifest.typ != "modell" { bail!("Unbekannter Pakettyp {}", manifest.typ) }
    if manifest.name.is_empty() || !manifest.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.') { bail!("Ungültiger Paketname") }
    version_zahlen(&manifest.version)?;
    if version_zahlen(&manifest.mindest_app)? > version_zahlen(app_version)? {
        bail!("Das Paket braucht die App-Version {} oder neuer. Diese App hat die Version {}.", manifest.mindest_app, app_version)
    }
    // Erst alles im Speicher prüfen, dann schreiben.
    let mut erlaubt = std::collections::HashSet::from(["manifest.json".to_string(), "manifest.sig".to_string()]);
    let mut geprueft = vec![];
    for d in &manifest.dateien {
        let rel = sicherer_pfad(&d.pfad)?;
        let daten = lies(&mut zip, &d.pfad)?;
        if daten.len() as u64 != d.groesse || sha256_hex(&daten) != d.sha256 { bail!("Die Prüfsumme der Datei {} stimmt nicht. Das Paket ist beschädigt.", d.pfad) }
        erlaubt.insert(d.pfad.clone());
        geprueft.push((rel, daten));
    }
    for i in 0..zip.len() {
        let n = zip.by_index(i)?.name().to_string();
        if !n.ends_with('/') && !erlaubt.contains(&n) { bail!("Das Paket enthält die Datei {n}, die nicht im Manifest steht") }
    }
    fs::create_dir_all(ziel)?;
    for (rel, daten) in geprueft {
        let p = ziel.join(rel);
        if let Some(e) = p.parent() { fs::create_dir_all(e)? }
        fs::write(p, daten)?;
    }
    fs::write(ziel.join("manifest.json"), &m_bytes)?;
    Ok((manifest, schluessel.id.clone()))
}
