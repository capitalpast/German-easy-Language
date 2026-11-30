//! Datenordner und Update-Ablauf.
//!
//! ```text
//! <wurzel>/aktuell.json            welche Version aktiv ist, welche vorher aktiv war, ob das Update bestätigt ist
//! <wurzel>/versionen/<n>/inhalt.db  Inhaltsdatenbank dieser Version
//! <wurzel>/versionen/<n>/pakete.json  welche Pakete in dieser Version stecken
//! <wurzel>/paketlager/<name>-<version>/  entpackte, geprüfte Pakete (werden nie verändert)
//! <wurzel>/nutzer.db               eigene Texte, eigene Änderungen, Einstellungen (Updates fassen sie nicht an)
//! ```
//! Ein Update baut eine neue Version neben der alten und schaltet erst ganz am Ende um.
//! Die alte Version bleibt liegen, bis das Update bestätigt ist.
use crate::{inhalt, paket::{self, Manifest, Vertraut}};
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Aktuell { pub aktiv: u64, pub vorher: Option<u64>, pub bestaetigt: bool }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PaketEintrag { pub name: String, pub version: String, pub typ: String, pub ordner: String }

#[derive(Serialize, Clone, Debug)]
pub struct InstallBericht { pub name: String, pub version: String, pub typ: String, pub vorher_version: Option<String>, pub schon_installiert: bool }

pub struct Speicher { pub wurzel: PathBuf, pub vertraut: Vec<Vertraut> }

fn atomar_schreiben(pfad: &Path, daten: &[u8]) -> Result<()> {
    let tmp = pfad.with_extension("tmp");
    fs::write(&tmp, daten)?;
    fs::rename(&tmp, pfad)?;
    Ok(())
}

impl Speicher {
    pub fn oeffnen(wurzel: &Path, vertraut: Vec<Vertraut>) -> Result<Self> {
        for o in ["versionen", "paketlager", "modelle"] { fs::create_dir_all(wurzel.join(o))? }
        let s = Speicher { wurzel: wurzel.to_path_buf(), vertraut };
        s.aufraeumen()?;
        s.inhalt_auffrischen()?;
        Ok(s)
    }

    pub fn aktuell(&self) -> Result<Aktuell> {
        match fs::read(self.wurzel.join("aktuell.json")) {
            Ok(b) => Ok(serde_json::from_slice(&b).context("aktuell.json ist beschädigt")?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Aktuell { aktiv: 0, vorher: None, bestaetigt: true }),
            Err(e) => Err(e).context("aktuell.json lässt sich nicht lesen"),
        }
    }

    fn version_ordner(&self, n: u64) -> PathBuf { self.wurzel.join("versionen").join(n.to_string()) }
    pub fn inhalt_db(&self) -> Result<Option<PathBuf>> {
        let a = self.aktuell()?;
        Ok(if a.aktiv == 0 { None } else { Some(self.version_ordner(a.aktiv).join("inhalt.db")) })
    }
    pub fn nutzer_db(&self) -> PathBuf { self.wurzel.join("nutzer.db") }

    pub fn pakete(&self, n: u64) -> Result<Vec<PaketEintrag>> {
        if n == 0 { return Ok(vec![]) }
        Ok(serde_json::from_slice(&fs::read(self.version_ordner(n).join("pakete.json"))?)?)
    }

    /// Baut `inhalt.db` der aktiven Version und einer vorherigen neu, wenn sie aus einer älteren App stammt (fehlende Spalten).
    /// Die Datenbank enthält keine Nutzerdaten und entsteht jederzeit neu aus den Paketen.
    pub fn inhalt_auffrischen(&self) -> Result<()> {
        let a = self.aktuell()?;
        for n in [Some(a.aktiv), a.vorher].into_iter().flatten().filter(|n| *n > 0) {
            let db = self.version_ordner(n).join("inhalt.db");
            if !db.exists() { continue }
            let aktuell = rusqlite::Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map(|c| c.prepare("SELECT zugang FROM werke LIMIT 1").is_ok()).unwrap_or(false);
            if aktuell { continue }
            let ordner: Vec<PathBuf> = self.pakete(n)?.iter().filter(|p| p.typ == "inhalt").map(|p| self.wurzel.join("paketlager").join(&p.ordner)).collect();
            inhalt::db_aufbauen(&ordner, &db).context("Die Inhalts-Datenbank ließ sich nicht neu aufbauen")?;
        }
        Ok(())
    }

    /// Entfernt Reste abgebrochener Vorgänge: Versionen und Paketordner, auf die nichts mehr verweist.
    fn aufraeumen(&self) -> Result<()> {
        let a = self.aktuell()?;
        let behalten: Vec<u64> = [Some(a.aktiv), a.vorher].into_iter().flatten().collect();
        let mut ordner_behalten = std::collections::HashSet::new();
        // Erst alle Verweise lesen. Bei einer beschädigten Paketliste dürfen wir
        // vorhandene Pakete nicht irrtümlich als unbenutzt löschen.
        for n in &behalten {
            for p in self.pakete(*n).with_context(|| format!("Die Paketliste der Version {n} lässt sich nicht lesen"))? {
                ordner_behalten.insert(p.ordner);
            }
        }
        for e in fs::read_dir(self.wurzel.join("versionen"))? {
            let e = e?;
            let n: Option<u64> = e.file_name().to_string_lossy().parse().ok();
            if n.map_or(true, |n| !behalten.contains(&n)) { let _ = fs::remove_dir_all(e.path()); }
        }
        for e in fs::read_dir(self.wurzel.join("paketlager"))? {
            let e = e?;
            if !ordner_behalten.contains(e.file_name().to_string_lossy().as_ref()) { let _ = fs::remove_dir_all(e.path()); }
        }
        Ok(())
    }

    /// Prüft ein Paket und installiert es als neue Version. Die alte Version bleibt bis zur Bestätigung erhalten.
    pub fn installieren(&self, zip: &Path) -> Result<InstallBericht> {
        let a = self.aktuell()?;
        if !a.bestaetigt { bail!("Das letzte Update ist noch nicht bestätigt. Bitte zuerst bestätigen oder zurücknehmen.") }
        let lager = self.wurzel.join("paketlager");
        let tmp = lager.join(format!("tmp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let ergebnis = self.installieren_innen(zip, &a, &tmp);
        let _ = fs::remove_dir_all(&tmp);
        ergebnis
    }

    fn installieren_innen(&self, zip: &Path, a: &Aktuell, tmp: &Path) -> Result<InstallBericht> {
        let (m, _schluessel): (Manifest, String) = paket::pruefen_und_entpacken(zip, tmp, &self.vertraut, APP_VERSION)?;
        let mut liste = self.pakete(a.aktiv)?;
        let alt = liste.iter().find(|p| p.name == m.name).cloned();
        let mut bericht = InstallBericht { name: m.name.clone(), version: m.version.clone(), typ: m.typ.clone(),
            vorher_version: alt.as_ref().map(|p| p.version.clone()), schon_installiert: false };
        if let Some(alt) = &alt {
            let (neu_v, alt_v) = (paket::version_zahlen(&m.version)?, paket::version_zahlen(&alt.version)?);
            if neu_v == alt_v { bericht.schon_installiert = true; return Ok(bericht) }
            if neu_v < alt_v { bail!("Das Paket {} ist älter (Version {}) als die installierte Version {}.", m.name, m.version, alt.version) }
        }
        let ordner = format!("{}-{}", m.name, m.version);
        let ziel = self.wurzel.join("paketlager").join(&ordner);
        let _ = fs::remove_dir_all(&ziel);
        fs::rename(tmp, &ziel)?;
        liste.retain(|p| p.name != m.name);
        liste.push(PaketEintrag { name: m.name.clone(), version: m.version.clone(), typ: m.typ.clone(), ordner });
        let neu = a.aktiv.max(a.vorher.unwrap_or(0)) + 1;
        let v_ordner = self.version_ordner(neu);
        let _ = fs::remove_dir_all(&v_ordner);
        fs::create_dir_all(&v_ordner)?;
        let bau = (|| -> Result<()> {
            let inhalts_ordner: Vec<PathBuf> = liste.iter().filter(|p| p.typ == "inhalt").map(|p| self.wurzel.join("paketlager").join(&p.ordner)).collect();
            inhalt::db_aufbauen(&inhalts_ordner, &v_ordner.join("inhalt.db"))?;
            fs::write(v_ordner.join("pakete.json"), serde_json::to_vec_pretty(&liste)?)?;
            Ok(())
        })();
        if let Err(e) = bau {
            let _ = fs::remove_dir_all(&v_ordner);
            let _ = fs::remove_dir_all(&ziel);
            return Err(e.context("Das Paket ist gültig signiert, aber sein Inhalt ist fehlerhaft. Es wurde nichts geändert."));
        }
        // Umschalten ist der letzte Schritt. Bricht vorher etwas ab, gilt weiter die alte Version.
        let erstinstallation = a.aktiv == 0;
        atomar_schreiben(&self.wurzel.join("aktuell.json"), &serde_json::to_vec_pretty(&Aktuell {
            aktiv: neu, vorher: if erstinstallation { None } else { Some(a.aktiv) }, bestaetigt: erstinstallation })?)?;
        Ok(bericht)
    }

    /// Ordner der aktiven Pakete eines Typs („inhalt“ oder „modell“).
    pub fn paket_ordner(&self, typ: &str) -> Result<Vec<PathBuf>> {
        Ok(self.pakete(self.aktuell()?.aktiv)?.iter().filter(|p| p.typ == typ).map(|p| self.wurzel.join("paketlager").join(&p.ordner)).collect())
    }

    /// Der Nutzer behält das Update. Erst jetzt wird die alte Version gelöscht.
    pub fn bestaetigen(&self) -> Result<()> {
        let mut a = self.aktuell()?;
        a.vorher = None; a.bestaetigt = true;
        atomar_schreiben(&self.wurzel.join("aktuell.json"), &serde_json::to_vec_pretty(&a)?)?;
        self.aufraeumen()
    }

    /// Zurück zur vorherigen Version.
    pub fn zuruecknehmen(&self) -> Result<()> {
        let a = self.aktuell()?;
        let vorher = a.vorher.ok_or_else(|| anyhow!("Es gibt keine ältere Version mehr."))?;
        atomar_schreiben(&self.wurzel.join("aktuell.json"), &serde_json::to_vec_pretty(&Aktuell { aktiv: vorher, vorher: None, bestaetigt: true })?)?;
        self.aufraeumen()
    }
}
