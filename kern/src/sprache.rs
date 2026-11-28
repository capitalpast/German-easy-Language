//! Vorlesen ohne Internet mit den Stimmen des Betriebssystems.
//! Windows: System.Speech (SAPI). macOS: `say`. Linux: espeak-ng oder spd-say.
//! Der Text geht über die Standard-Eingabe an das Programm, nie über die Befehlszeile einer Shell.
use anyhow::{anyhow, bail, Result};
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

static LAUFEND: Mutex<Option<Child>> = Mutex::new(None);

fn gibt_es(programm: &str) -> bool {
    std::env::var_os("PATH").map_or(false, |p| std::env::split_paths(&p).any(|d| d.join(programm).is_file()))
}

/// Befehl für diese Plattform. `tempo`: 0.5 (langsam) bis 2.0 (schnell), 1.0 ist normal.
fn befehl(tempo: f64) -> Result<Command> {
    let tempo = tempo.clamp(0.5, 2.0);
    if cfg!(target_os = "windows") {
        // Rate bei SAPI: -10 bis 10.
        let rate = ((tempo - 1.0) * 8.0).round() as i32;
        let skript = format!("Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
            $v = $s.GetInstalledVoices() | Where-Object {{ $_.VoiceInfo.Culture.Name -like 'de*' }} | Select-Object -First 1; \
            if ($v) {{ $s.SelectVoice($v.VoiceInfo.Name) }}; $s.Rate = {rate}; \
            [Console]::InputEncoding = [System.Text.Encoding]::UTF8; $s.Speak([Console]::In.ReadToEnd())");
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command", &skript]);
        #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
        Ok(c)
    } else if cfg!(target_os = "macos") {
        let mut c = Command::new("say");
        c.args(["-v", "Anna", "-r", &((175.0 * tempo).round() as i32).to_string(), "-f", "-"]);
        Ok(c)
    } else if gibt_es("espeak-ng") {
        let mut c = Command::new("espeak-ng");
        c.args(["-v", "de", "-s", &((150.0 * tempo).round() as i32).to_string(), "--stdin"]);
        Ok(c)
    } else if gibt_es("spd-say") {
        let mut c = Command::new("spd-say");
        c.args(["-l", "de", "-w", "-r", &(((tempo - 1.0) * 100.0).round() as i32).to_string(), "-e"]);
        Ok(c)
    } else {
        bail!("Auf diesem Computer gibt es kein Programm zum Vorlesen. Bitte installieren Sie espeak-ng.")
    }
}

pub fn verfuegbar() -> bool { befehl(1.0).is_ok() }

/// Liest einen Text vor und wartet, bis er zu Ende gesprochen ist. Gibt `false` zurück, wenn das Vorlesen gestoppt wurde.
pub fn sprechen(text: &str, tempo: f64) -> Result<bool> {
    stopp();
    let klar = crate::inhalt::ohne_marken(text);
    let mut kind = befehl(tempo)?.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
        .map_err(|e| anyhow!("Das Vorlesen lässt sich nicht starten: {e}"))?;
    crate::kinder::binden(&kind);
    if let Some(mut ein) = kind.stdin.take() { let _ = ein.write_all(klar.as_bytes()); }
    let id = kind.id();
    *LAUFEND.lock().unwrap() = Some(kind);
    // Warten, ohne die Sperre zu halten. So kann `stopp` das Programm jederzeit beenden.
    loop {
        std::thread::sleep(std::time::Duration::from_millis(60));
        let mut l = LAUFEND.lock().unwrap();
        match l.as_mut() {
            Some(k) if k.id() == id => { if let Some(status) = k.try_wait()? { *l = None; return Ok(status.success()) } }
            _ => return Ok(false),
        }
    }
}

pub fn stopp() {
    if let Some(mut k) = LAUFEND.lock().unwrap().take() { let _ = k.kill(); let _ = k.wait(); }
}
