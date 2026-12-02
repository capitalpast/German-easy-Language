//! Entwicklungs-Server: liefert die Oberfläche aus und reicht Aufrufe an den Kern weiter.
//! Damit läuft die App ohne Tauri im Browser, zum Beispiel für automatische Tests. Er lauscht nur auf 127.0.0.1.
use anyhow::Result;
use std::path::PathBuf;

fn typ(pfad: &str) -> &'static str {
    match pfad.rsplit('.').next().unwrap_or("") { "html" => "text/html; charset=utf-8", "js" => "text/javascript; charset=utf-8", "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8", "svg" => "image/svg+xml", "png" => "image/png", "woff2" => "font/woff2", _ => "application/octet-stream" }
}

// Die API kann lokale Dateien schreiben. CORS allein verhindert keine fremden
// POST-Anfragen; auch DNS-Rebinding über einen fremden Host muss scheitern.
fn lokal(anfrage: &tiny_http::Request, port: u16) -> bool {
    let hosts: Vec<_> = anfrage.headers().iter().filter(|h| h.field.equiv("Host")).collect();
    if hosts.len() != 1 { return false }
    let host = hosts[0].value.as_str().to_ascii_lowercase();
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}")
        && !(port == 80 && (host == "127.0.0.1" || host == "localhost")) { return false }
    let origins: Vec<_> = anfrage.headers().iter().filter(|h| h.field.equiv("Origin")).collect();
    if origins.len() > 1 { return false }
    if origins.first().is_some_and(|h| !h.value.as_str().eq_ignore_ascii_case(&format!("http://{host}"))) { return false }
    anfrage.headers().iter().filter(|h| h.field.equiv("Sec-Fetch-Site"))
        .all(|h| matches!(h.value.as_str(), "same-origin" | "none"))
}

fn fehler(anfrage: tiny_http::Request, status: u16, text: &str) {
    let mut antwort = tiny_http::Response::from_string(serde_json::json!({"fehler": text}).to_string())
        .with_status_code(status)
        .with_header(tiny_http::Header::from_bytes("Content-Type", "application/json; charset=utf-8").unwrap());
    if status == 405 { antwort.add_header(tiny_http::Header::from_bytes("Allow", "POST").unwrap()); }
    let _ = anfrage.respond(antwort);
}

fn main() -> Result<()> {
    let arg = |n: &str, std: &str| { let a: Vec<String> = std::env::args().collect(); a.iter().position(|x| x == n).and_then(|i| a.get(i + 1).cloned()).unwrap_or(std.to_string()) };
    let (daten, ressourcen, ui, port) = (PathBuf::from(arg("--daten", "daten")), PathBuf::from(arg("--ressourcen", "app/src-tauri/ressourcen")), PathBuf::from(arg("--ui", "app/ui")), arg("--port", "4780"));
    let vertraut = match std::env::var("LS_VERTRAUT") { Ok(p) => serde_json::from_slice(&std::fs::read(p)?)?, Err(_) => kern::vertraute_schluessel() };
    let k = kern::api::Kern::neu(&daten, &ressourcen, vertraut)?;
    let server = tiny_http::Server::http(format!("127.0.0.1:{port}")).map_err(|e| anyhow::anyhow!("{e}"))?;
    let port = server.server_addr().to_ip().expect("TCP-Server").port();
    eprintln!("Oberfläche: http://127.0.0.1:{port}/");
    let server = std::sync::Arc::new(server);
    let mut faeden = vec![];
    for _ in 0..6 {
        let (server, k, ui) = (server.clone(), k.clone(), ui.clone());
        faeden.push(std::thread::spawn(move || loop {
            let Ok(mut anfrage) = server.recv() else { break };
            let url = anfrage.url().split('?').next().unwrap_or("/").to_string();
            let kopf = |t: &str| tiny_http::Header::from_bytes("Content-Type", t).unwrap();
            if let Some(name) = url.strip_prefix("/api/") {
                if !lokal(&anfrage, port) {
                    fehler(anfrage, 403, "Nur Anfragen aus der lokalen App sind erlaubt.");
                    continue;
                }
                if anfrage.method() != &tiny_http::Method::Post {
                    fehler(anfrage, 405, "Die API erwartet eine POST-Anfrage.");
                    continue;
                }
                let mut koerper = String::new();
                if anfrage.as_reader().read_to_string(&mut koerper).is_err() {
                    fehler(anfrage, 400, "Die Anfrage konnte nicht gelesen werden.");
                    continue;
                }
                let args = match serde_json::from_str(&koerper) {
                    Ok(args) => args,
                    Err(_) => {
                        fehler(anfrage, 400, "Die Anfrage enthält kein gültiges JSON.");
                        continue;
                    }
                };
                let (code, text) = match k.aufruf(name, &args) { Ok(v) => (200, v.to_string()), Err(e) => { eprintln!("{name}: {e:#}"); (400, serde_json::json!({"fehler": e.to_string()}).to_string()) } };
                let _ = anfrage.respond(tiny_http::Response::from_string(text).with_status_code(code).with_header(kopf("application/json; charset=utf-8")));
            } else {
                let rel = if url == "/" { "index.html" } else { url.trim_start_matches('/') };
                let sicher = !rel.split('/').any(|t| t == ".." || t.is_empty());
                match (sicher, std::fs::read(ui.join(rel))) {
                    (true, Ok(b)) => { let _ = anfrage.respond(tiny_http::Response::from_data(b).with_header(kopf(typ(rel)))); }
                    _ => { let _ = anfrage.respond(tiny_http::Response::from_string("Nicht gefunden").with_status_code(404)); }
                }
            }
        }));
    }
    for f in faeden { let _ = f.join(); }
    Ok(())
}
