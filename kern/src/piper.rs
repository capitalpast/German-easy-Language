//! Natürliche Stimmen ohne Internet mit Piper (https://github.com/rhasspy/piper).
//! Das Programm liegt der App bei (`ressourcen/bin/piper/`). Die Stimmen lädt man einmal in den Datenordner (`stimmen/`).
//! Jede Datei hat eine feste Prüf-Summe. Eine falsche Datei wird nicht benutzt.
//! Der Text geht über die Standard-Eingabe an das Programm, nie über die Befehlszeile einer Shell.
use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Serialize, Clone, Copy)]
pub struct Stimme {
    pub id: &'static str,
    pub name: &'static str,
    /// "maennlich" oder "weiblich"
    pub art: &'static str,
    /// Pfad unter `de/de_DE/` bei den Piper-Stimmen.
    #[serde(skip)] pub pfad: &'static str,
    #[serde(skip)] pub sha_onnx: &'static str,
    #[serde(skip)] pub sha_json: &'static str,
    pub groesse: u64,
}

pub const STIMMEN: [Stimme; 3] = [
    Stimme { id: "de_DE-thorsten-medium", name: "Michael", art: "maennlich", pfad: "thorsten/medium",
        sha_onnx: "7e64762d8e5118bb578f2eea6207e1a35a8e0c30595010b666f983fc87bb7819",
        sha_json: "974adee790533adb273a1ac88f49027d2a1b8f0f2cf4905954a4791e79264e85", groesse: 63_201_294 },
    Stimme { id: "de_DE-kerstin-low", name: "Julia", art: "weiblich", pfad: "kerstin/low",
        sha_onnx: "d352a7641892cebf2903859af94e9ba81a141110215fe3943bcda7f7da401b7a",
        sha_json: "56e708556b7b9b7a53c4f8957e021421e69f11a600962bba554cffbe72cf2d47", groesse: 63_104_526 },
    Stimme { id: "de_DE-ramona-low", name: "Aylin", art: "weiblich", pfad: "ramona/low",
        sha_onnx: "a1068592532aad8c49bf3d1a01b8749c11d7dba726689ee28ad64e7b627ae4c5",
        sha_json: "64906ab7a050ac685fa3dcea044baa798f67ed77be164f9c668a69298c6487d2", groesse: 63_104_526 },
];

pub const QUELLE: &str = "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/de/de_DE";

/// Für Tests lässt sich die Quelle mit `LS_STIMMEN_QUELLE` ändern.
fn quelle() -> String { std::env::var("LS_STIMMEN_QUELLE").unwrap_or_else(|_| QUELLE.to_string()) }

pub fn finden(id: &str) -> Result<&'static Stimme> {
    STIMMEN.iter().find(|s| s.id == id).ok_or_else(|| anyhow!("Diese Stimme gibt es nicht: {id}"))
}

impl Stimme {
    pub fn url_onnx(&self) -> String { format!("{}/{}/{}.onnx", quelle(), self.pfad, self.id) }
    pub fn url_json(&self) -> String { format!("{}/{}/{}.onnx.json", quelle(), self.pfad, self.id) }
    pub fn datei(&self, ordner: &Path) -> PathBuf { ordner.join(format!("{}.onnx", self.id)) }
    pub fn datei_json(&self, ordner: &Path) -> PathBuf { ordner.join(format!("{}.onnx.json", self.id)) }
    /// Beide Dateien sind da. Die Prüf-Summe wurde beim Laden geprüft.
    pub fn vorhanden(&self, ordner: &Path) -> bool { self.datei(ordner).is_file() && self.datei_json(ordner).is_file() }
}

pub fn sha256(pfad: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut d = std::fs::File::open(pfad)?;
    let mut h = Sha256::new();
    std::io::copy(&mut d, &mut h)?;
    Ok(hex::encode(h.finalize()))
}

/// Sucht das Programm `piper` bei der App, im Datenordner oder im PATH.
pub fn programm(orte: &[PathBuf]) -> Option<PathBuf> {
    let name = if cfg!(windows) { "piper.exe" } else { "piper" };
    if let Ok(p) = std::env::var("LS_PIPER") { if Path::new(&p).is_file() { return Some(p.into()) } }
    for o in orte { for k in [o.join("bin").join("piper").join(name), o.join("piper").join(name)] { if k.is_file() { return Some(k) } } }
    std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(name)).find(|k| k.is_file()))
}

/// Macht aus einem Text eine WAV-Datei. `tempo`: 0.5 bis 2.0, 1.0 ist normal.
pub fn sprich_wav(programm: &Path, modell: &Path, arbeit: &Path, text: &str, tempo: f64) -> Result<Vec<u8>> {
    // Piper liest Zeile für Zeile. Ein Abschnitt soll eine Aufnahme sein.
    let klar: String = crate::inhalt::ohne_marken(text).split_whitespace().collect::<Vec<_>>().join(" ");
    if klar.is_empty() { bail!("Es gibt keinen Text zum Vorlesen.") }
    std::fs::create_dir_all(arbeit)?;
    static NR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let aus = arbeit.join(format!("satz-{}-{}.wav", std::process::id(), NR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let laenge = 1.0 / tempo.clamp(0.5, 2.0);
    let mut c = Command::new(programm);
    c.arg("--model").arg(modell).arg("--output_file").arg(&aus).args(["--length_scale", &format!("{laenge:.3}"), "--sentence_silence", "0.1"]);
    if let Some(o) = programm.parent() { c.current_dir(o); let d = o.join("espeak-ng-data"); if d.is_dir() { c.arg("--espeak_data").arg(d); } }
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    let mut kind = c.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()
        .map_err(|e| anyhow!("Die Stimme lässt sich nicht starten: {e}"))?;
    crate::kinder::binden(&kind);
    if let Some(mut ein) = kind.stdin.take() { ein.write_all(klar.as_bytes())?; ein.write_all(b"\n")?; }
    let ergebnis = kind.wait_with_output()?;
    let wav = std::fs::read(&aus);
    let _ = std::fs::remove_file(&aus);
    if !ergebnis.status.success() {
        let f = String::from_utf8_lossy(&ergebnis.stderr);
        bail!("Die Stimme konnte den Text nicht sprechen. {}", f.lines().filter(|z| z.contains("error")).last().unwrap_or(""))
    }
    let wav = wav.map_err(|_| anyhow!("Die Stimme hat keine Aufnahme gemacht."))?;
    if wav.len() < 44 || &wav[..4] != b"RIFF" { bail!("Die Aufnahme der Stimme ist fehlerhaft.") }
    Ok(wav)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stimmen_sind_eindeutig_und_vollstaendig() {
        for (i, s) in STIMMEN.iter().enumerate() {
            assert_eq!(s.sha_onnx.len(), 64); assert_eq!(s.sha_json.len(), 64);
            assert!(s.url_onnx().ends_with(&format!("/{}.onnx", s.id)));
            assert!(STIMMEN.iter().skip(i + 1).all(|t| t.id != s.id));
        }
        assert!(finden("gibt-es-nicht").is_err());
        assert_eq!(finden("de_DE-thorsten-medium").unwrap().art, "maennlich");
    }
}
