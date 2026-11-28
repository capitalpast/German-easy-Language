//! Lizenz-Schlüssel für die Bezahl-Bibliothek und verschlüsselte Bezahl-Pakete.
//!
//! Ein Lizenz-Schlüssel ist ein Text wie `KD1-…`. Darin stehen:
//! eine laufende Nummer, die freigeschalteten Teile und der Inhalts-Schlüssel für die Bezahl-Pakete.
//! Alles ist mit dem privaten Lizenz-Schlüssel (Ed25519) unterschrieben. Die App prüft die Unterschrift ohne Internet.
//!
//! Ein Bezahl-Paket ist ein normales signiertes `.lspaket`, verschlüsselt mit XChaCha20-Poly1305.
//! Ohne den Inhalts-Schlüssel aus einer gültigen Lizenz lässt es sich nicht öffnen.
//! Einen perfekten Kopier-Schutz gibt es nicht: Das Ziel ist, Kopieren unbequem und sichtbar zu machen.
use anyhow::{anyhow, bail, Context, Result};
use base64::{engine::general_purpose::{STANDARD as B64, URL_SAFE_NO_PAD as B64URL}, Engine};
use chacha20poly1305::{aead::{Aead, KeyInit}, XChaCha20Poly1305, XNonce};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::RngCore;

const PRAEFIX: &str = "KD1-";
const VERSION: u8 = 1;
/// Länge der unterschriebenen Daten: Version, Nummer (4 Byte), Teile (1 Byte), Inhalts-Schlüssel (32 Byte).
const DATEN_LAENGE: usize = 1 + 4 + 1 + 32;
/// Am Anfang jedes verschlüsselten Pakets.
pub const MAGIE: &[u8; 8] = b"KDLSV1\0\0";

/// Teile, die eine Lizenz freischalten kann (Bits).
pub const TEIL_BIBLIOTHEK: u8 = 1;

#[derive(Clone, Debug, PartialEq)]
pub struct Lizenz { pub nr: u32, pub teile: u8, pub inhalt: [u8; 32] }

impl Lizenz {
    pub fn bibliothek(&self) -> bool { self.teile & TEIL_BIBLIOTHEK != 0 }
}

/// Öffentlicher Lizenz-Schlüssel der App (Datei `kern/schluessel/lizenz-oeffentlich.txt`).
pub fn oeffentlicher_schluessel() -> &'static str { include_str!("../schluessel/lizenz-oeffentlich.txt").trim() }

/// Gesperrte Nummern (Datei `kern/schluessel/gesperrt.json`). Ein Schlüssel, der im Internet auftaucht, kommt hier hinein.
pub fn gesperrte_nummern() -> Vec<u32> {
    serde_json::from_str(include_str!("../schluessel/gesperrt.json")).expect("gesperrt.json ist fehlerhaft")
}

fn verifizierer(b64: &str) -> Result<VerifyingKey> {
    let b: [u8; 32] = B64.decode(b64.trim())?.try_into().map_err(|_| anyhow!("Öffentlicher Schlüssel hat die falsche Länge"))?;
    Ok(VerifyingKey::from_bytes(&b)?)
}

/// Erzeugt einen Lizenz-Schlüssel. Nur für das Werkzeug: Es braucht den privaten Lizenz-Schlüssel.
pub fn erzeugen(privat_b64: &str, nr: u32, teile: u8, inhalt: &[u8; 32]) -> Result<String> {
    let b: [u8; 32] = B64.decode(privat_b64.trim())?.try_into().map_err(|_| anyhow!("Privater Schlüssel hat die falsche Länge"))?;
    let sk = SigningKey::from_bytes(&b);
    let mut daten = Vec::with_capacity(DATEN_LAENGE + 64);
    daten.push(VERSION);
    daten.extend_from_slice(&nr.to_be_bytes());
    daten.push(teile);
    daten.extend_from_slice(inhalt);
    let sig = sk.sign(&daten);
    daten.extend_from_slice(&sig.to_bytes());
    Ok(format!("{PRAEFIX}{}", B64URL.encode(daten)))
}

/// Prüft einen Lizenz-Schlüssel. Leerzeichen und Zeilenumbrüche aus einer E-Mail stören nicht.
pub fn pruefen(text: &str, oeffentlich_b64: &str, gesperrt: &[u32]) -> Result<Lizenz> {
    let sauber: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let rest = sauber.strip_prefix(PRAEFIX).ok_or_else(|| anyhow!("Das ist kein Lizenz-Schlüssel. Ein Lizenz-Schlüssel beginnt mit {PRAEFIX}"))?;
    let roh = B64URL.decode(rest).map_err(|_| anyhow!("Der Lizenz-Schlüssel ist unvollständig. Bitte kopieren Sie ihn noch einmal ganz."))?;
    if roh.len() != DATEN_LAENGE + 64 { bail!("Der Lizenz-Schlüssel ist unvollständig. Bitte kopieren Sie ihn noch einmal ganz.") }
    let (daten, sig) = roh.split_at(DATEN_LAENGE);
    let sig = Signature::from_slice(sig).map_err(|_| anyhow!("Der Lizenz-Schlüssel ist beschädigt."))?;
    verifizierer(oeffentlich_b64)?.verify(daten, &sig).map_err(|_| anyhow!("Dieser Lizenz-Schlüssel ist nicht gültig."))?;
    if daten[0] != VERSION { bail!("Dieser Lizenz-Schlüssel ist für eine neuere App. Bitte machen Sie ein Update.") }
    let nr = u32::from_be_bytes(daten[1..5].try_into().unwrap());
    if gesperrt.contains(&nr) { bail!("Dieser Lizenz-Schlüssel ist gesperrt.") }
    Ok(Lizenz { nr, teile: daten[5], inhalt: daten[6..].try_into().unwrap() })
}

pub fn ist_verschluesselt(daten: &[u8]) -> bool { daten.starts_with(MAGIE) }

/// Verschlüsselt ein fertiges Paket mit dem Inhalts-Schlüssel.
pub fn verschluesseln(paket: &[u8], inhalt: &[u8; 32]) -> Result<Vec<u8>> {
    let mut nonce = [0u8; 24];
    rand::rngs::OsRng.fill_bytes(&mut nonce);
    let geheim = XChaCha20Poly1305::new(inhalt.into()).encrypt(XNonce::from_slice(&nonce), paket).map_err(|_| anyhow!("Verschlüsseln ging nicht"))?;
    let mut aus = Vec::with_capacity(8 + 24 + geheim.len());
    aus.extend_from_slice(MAGIE);
    aus.extend_from_slice(&nonce);
    aus.extend_from_slice(&geheim);
    Ok(aus)
}

/// Entschlüsselt ein Bezahl-Paket. Danach wird es wie jedes Paket über Signatur und Prüfsummen geprüft.
pub fn entschluesseln(daten: &[u8], inhalt: &[u8; 32]) -> Result<Vec<u8>> {
    if !ist_verschluesselt(daten) || daten.len() < 8 + 24 + 16 { bail!("Das ist kein Bezahl-Paket.") }
    let (nonce, geheim) = daten[8..].split_at(24);
    XChaCha20Poly1305::new(inhalt.into()).decrypt(XNonce::from_slice(nonce), geheim)
        .map_err(|_| anyhow!("Dieses Bezahl-Paket passt nicht zu Ihrem Lizenz-Schlüssel."))
}

/// Erzeugt einen neuen zufälligen Inhalts-Schlüssel (Base64).
pub fn inhalt_schluessel_erzeugen() -> String {
    let mut k = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut k);
    B64.encode(k)
}

pub fn inhalt_schluessel_lesen(b64: &str) -> Result<[u8; 32]> {
    B64.decode(b64.trim()).context("Inhalts-Schlüssel ist kein Base64")?.try_into().map_err(|_| anyhow!("Inhalts-Schlüssel hat die falsche Länge"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn schluessel_hin_und_zurueck() {
        let (privat, oeffentlich) = crate::paket::schluessel_erzeugen();
        let inhalt = inhalt_schluessel_lesen(&inhalt_schluessel_erzeugen()).unwrap();
        let k = erzeugen(&privat, 17, TEIL_BIBLIOTHEK, &inhalt).unwrap();
        assert!(k.starts_with("KD1-"));
        // Zeilenumbruch wie in einer E-Mail stört nicht.
        let mit_umbruch = format!("{}\n  {}", &k[..60], &k[60..]);
        let l = pruefen(&mit_umbruch, &oeffentlich, &[]).unwrap();
        assert_eq!((l.nr, l.bibliothek(), l.inhalt), (17, true, inhalt));
        // Gesperrt, falscher Schlüssel, verändert, abgeschnitten.
        assert!(pruefen(&k, &oeffentlich, &[17]).unwrap_err().to_string().contains("gesperrt"));
        let (_, anderer) = crate::paket::schluessel_erzeugen();
        assert!(pruefen(&k, &anderer, &[]).is_err());
        let mut b: Vec<char> = k.chars().collect(); b[10] = if b[10] == 'A' { 'B' } else { 'A' };
        assert!(pruefen(&b.into_iter().collect::<String>(), &oeffentlich, &[]).is_err());
        assert!(pruefen(&k[..50], &oeffentlich, &[]).is_err());
        assert!(pruefen("hallo", &oeffentlich, &[]).is_err());
    }

    #[test] fn paket_ver_und_entschluesseln() {
        let inhalt = inhalt_schluessel_lesen(&inhalt_schluessel_erzeugen()).unwrap();
        let v = verschluesseln(b"PK\x03\x04 ein Paket", &inhalt).unwrap();
        assert!(ist_verschluesselt(&v));
        assert_eq!(entschluesseln(&v, &inhalt).unwrap(), b"PK\x03\x04 ein Paket");
        let falsch = inhalt_schluessel_lesen(&inhalt_schluessel_erzeugen()).unwrap();
        assert!(entschluesseln(&v, &falsch).is_err());
    }

    #[test] fn eingebauter_schluessel_ist_gueltig() {
        verifizierer(oeffentlicher_schluessel()).unwrap();
        gesperrte_nummern();
    }
}
