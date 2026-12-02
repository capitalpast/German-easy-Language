//! Tauri-Hülle. Sie öffnet das Fenster und reicht Aufrufe der Oberfläche an den Kern weiter. Die Logik liegt im Paket `kern`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_updater::UpdaterExt;

/// Der Kern, oder die Meldung, warum er nicht startet (zum Beispiel beschädigte Daten).
/// Ohne Kern öffnet sich das Fenster trotzdem und zeigt diese Meldung. Vorher endete die App dann ohne jede Meldung.
struct Zustand(Result<Arc<kern::api::Kern>, String>);
impl Zustand {
    fn kern(&self) -> Result<&Arc<kern::api::Kern>, String> { self.0.as_ref().map_err(String::clone) }
}

/// Der eine Befehl für alles: Name und Argumente gehen unverändert an `Kern::aufruf`.
#[tauri::command(async)]
fn aufruf(zustand: tauri::State<'_, Zustand>, name: String, args: serde_json::Value) -> Result<serde_json::Value, String> {
    zustand.kern()?.aufruf(&name, &args).map_err(|e| { eprintln!("{name}: {e:#}"); e.to_string() }) // die Oberfläche zeigt nur die verständliche oberste Meldung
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

/// Öffnet einen Link nach außen: eine Internet-Seite im Browser (Kaufen) oder eine E-Mail im E-Mail-Programm (Kontakt).
/// Erlaubt sind nur https- und mailto-Links. So kann die Oberfläche keine anderen Programme oder Dateien starten.
#[tauri::command]
fn link_oeffnen(url: String) -> Result<(), String> {
    let erlaubt = (url.starts_with("https://") || url.starts_with("mailto:")) && url.len() < 2048 && !url.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"');
    if !erlaubt { return Err("Diesen Link kann die App nicht öffnen.".into()) }
    #[cfg(windows)]
    let mut befehl = {
        use std::os::windows::process::CommandExt;
        let mut b = std::process::Command::new("rundll32.exe");
        b.args(["url.dll,FileProtocolHandler", &url]).creation_flags(0x0800_0000); // CREATE_NO_WINDOW: kein schwarzes Fenster
        b
    };
    #[cfg(target_os = "macos")]
    let mut befehl = { let mut b = std::process::Command::new("open"); b.arg(&url); b };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut befehl = { let mut b = std::process::Command::new("xdg-open"); b.arg(&url); b };
    befehl.spawn().map(|_| ()).map_err(|e| { eprintln!("link_oeffnen: {e}"); "Der Link lässt sich nicht öffnen. Bitte schreiben Sie die Adresse in Ihren Browser.".to_string() })
}

/// Sucht im Internet nach einer neuen Fassung des Programms (Release „app-neueste“).
/// Gibt `null` zurück, wenn diese Fassung schon die neueste ist, sonst Version und Hinweise.
#[tauri::command]
async fn programm_update_suchen(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let update = app.updater().map_err(|e| e.to_string())?.check().await
        .map_err(|e| { eprintln!("programm_update_suchen: {e}"); "Die Suche nach einer neuen Fassung klappt nicht. Sind Sie mit dem Internet verbunden?".to_string() })?;
    Ok(match update {
        Some(u) => serde_json::json!({"version": u.version, "jetzt": u.current_version, "notizen": u.body}),
        None => serde_json::Value::Null,
    })
}

/// Lädt die neue Fassung, prüft ihre Signatur und spielt sie ein. Danach startet die App neu.
/// Ist die Signatur falsch, wird nichts eingespielt.
#[tauri::command]
async fn programm_update_einspielen(app: tauri::AppHandle, zustand: tauri::State<'_, Zustand>) -> Result<(), String> {
    let fehler = |e: tauri_plugin_updater::Error| { eprintln!("programm_update_einspielen: {e}"); "Die neue Fassung lässt sich nicht laden. Bitte versuchen Sie es später noch einmal.".to_string() };
    let Some(update) = app.updater().map_err(|e| e.to_string())?.check().await.map_err(fehler)? else { return Ok(()) };
    let bytes = update.download(|_, _| {}, || {}).await.map_err(fehler)?;
    // Vor dem Einspielen: Vorlesen beenden und das Sprach-Modell entladen. Sonst sperren laufende Teile ihre Dateien.
    kern::sprache::stopp();
    if let Ok(k) = zustand.kern() { let _ = k.aufruf("modell_entladen", &serde_json::Value::Null); }
    update.install(bytes).map_err(fehler)?; // Unter Windows beendet sich die App hier, der Installer startet sie danach neu.
    app.restart();
}

fn ressourcen(app: &tauri::App) -> PathBuf {
    if let Ok(p) = std::env::var("LS_RESSOURCEN") { return p.into() }
    let gebuendelt = app.path().resource_dir().map(|p| p.join("ressourcen")).unwrap_or_default();
    if gebuendelt.join("pakete").is_dir() { gebuendelt } else { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ressourcen") }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let daten = match std::env::var("LS_DATEN") { Ok(p) => PathBuf::from(p), Err(_) => app.path().app_data_dir()? };
            let kern = kern::api::Kern::neu(&daten, &ressourcen(app), kern::vertraute_schluessel()).map_err(|e| {
                eprintln!("Start: {e:#}");
                format!("{e:#}. Die Daten der App liegen hier: {}", daten.display())
            });
            app.manage(Zustand(kern));
            Ok(())
        })
        .on_window_event(|fenster, ereignis| {
            // Beim Schließen: Vorlesen beenden und das Sprach-Modell aus dem Speicher nehmen.
            if let tauri::WindowEvent::Destroyed = ereignis {
                kern::sprache::stopp();
                if let Some(Ok(k)) = fenster.try_state::<Zustand>().map(|z| z.kern().cloned()) { let _ = k.aufruf("modell_entladen", &serde_json::Value::Null); }
            }
        })
        .invoke_handler(tauri::generate_handler![aufruf, datei_waehlen, datei_speichern, link_oeffnen, programm_update_suchen, programm_update_einspielen])
        .run(tauri::generate_context!())
        .expect("Die App kann nicht starten");
}
