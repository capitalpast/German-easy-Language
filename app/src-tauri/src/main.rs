//! Tauri-Hülle. Sie öffnet das Fenster und reicht Aufrufe der Oberfläche an den Kern weiter. Die Logik liegt im Paket `kern`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

struct Zustand(Arc<kern::api::Kern>);

/// Der eine Befehl für alles: Name und Argumente gehen unverändert an `Kern::aufruf`.
#[tauri::command(async)]
fn aufruf(zustand: tauri::State<'_, Zustand>, name: String, args: serde_json::Value) -> Result<serde_json::Value, String> {
    zustand.0.aufruf(&name, &args).map_err(|e| { eprintln!("{name}: {e:#}"); e.to_string() }) // die Oberfläche zeigt nur die verständliche oberste Meldung
}

/// Öffnet den Datei-Dialog des Betriebssystems. Nötig für große Modell-Dateien, die nicht durch die Oberfläche gereicht werden können.
#[tauri::command(async)]
fn datei_waehlen(app: tauri::AppHandle, art: String) -> Option<String> {
    let dialog = app.dialog().file();
    let dialog = if art == "modell" { dialog.add_filter("Sprach-Modell", &["gguf"]) } else { dialog.add_filter("Paket", &["lspaket", "zip"]) };
    dialog.blocking_pick_file().and_then(|d| d.into_path().ok()).map(|p| p.to_string_lossy().to_string())
}

/// „Speichern unter“ des Betriebssystems für das Ergebnis (PDF oder OpenDocument). Gibt den gewählten Pfad zurück.
#[tauri::command(async)]
fn datei_speichern(app: tauri::AppHandle, name: String, art: String) -> Option<String> {
    let dialog = app.dialog().file().set_file_name(&name);
    let dialog = if art == "pdf" { dialog.add_filter("PDF", &["pdf"]) } else { dialog.add_filter("OpenDocument-Text", &["odt"]) };
    dialog.blocking_save_file().and_then(|d| d.into_path().ok()).map(|p| p.to_string_lossy().to_string())
}

fn ressourcen(app: &tauri::App) -> PathBuf {
    if let Ok(p) = std::env::var("LS_RESSOURCEN") { return p.into() }
    let gebuendelt = app.path().resource_dir().map(|p| p.join("ressourcen")).unwrap_or_default();
    if gebuendelt.join("pakete").is_dir() { gebuendelt } else { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ressourcen") }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let daten = match std::env::var("LS_DATEN") { Ok(p) => PathBuf::from(p), Err(_) => app.path().app_data_dir()? };
            let kern = kern::api::Kern::neu(&daten, &ressourcen(app), kern::vertraute_schluessel()).map_err(|e| format!("{e:#}"))?;
            app.manage(Zustand(kern));
            Ok(())
        })
        .on_window_event(|fenster, ereignis| {
            // Beim Schließen: Vorlesen beenden und das Sprach-Modell aus dem Speicher nehmen.
            if let tauri::WindowEvent::Destroyed = ereignis {
                kern::sprache::stopp();
                if let Some(z) = fenster.try_state::<Zustand>() { let _ = z.0.aufruf("modell_entladen", &serde_json::Value::Null); }
            }
        })
        .invoke_handler(tauri::generate_handler![aufruf, datei_waehlen, datei_speichern])
        .run(tauri::generate_context!())
        .expect("Die App kann nicht starten");
}
