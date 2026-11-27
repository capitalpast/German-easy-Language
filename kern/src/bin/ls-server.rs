//! Entwicklungs-Server: liefert die Oberfläche aus und reicht Aufrufe an den Kern weiter.
//! Damit läuft die App ohne Tauri im Browser, zum Beispiel für automatische Tests. Er lauscht nur auf 127.0.0.1.
use anyhow::Result;
use std::path::PathBuf;

fn typ(pfad: &str) -> &'static str {
    match pfad.rsplit('.').next().unwrap_or("") { "html" => "text/html; charset=utf-8", "js" => "text/javascript; charset=utf-8", "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8", "svg" => "image/svg+xml", "png" => "image/png", "woff2" => "font/woff2", _ => "application/octet-stream" }
}

fn main() -> Result<()> {
    let arg = |n: &str, std: &str| { let a: Vec<String> = std::env::args().collect(); a.iter().position(|x| x == n).and_then(|i| a.get(i + 1).cloned()).unwrap_or(std.to_string()) };
    let (daten, ressourcen, ui, port) = (PathBuf::from(arg("--daten", "daten")), PathBuf::from(arg("--ressourcen", "app/src-tauri/ressourcen")), PathBuf::from(arg("--ui", "app/ui")), arg("--port", "4780"));
    let vertraut = match std::env::var("LS_VERTRAUT") { Ok(p) => serde_json::from_slice(&std::fs::read(p)?)?, Err(_) => kern::vertraute_schluessel() };
    let k = kern::api::Kern::neu(&daten, &ressourcen, vertraut)?;
    let server = tiny_http::Server::http(format!("127.0.0.1:{port}")).map_err(|e| anyhow::anyhow!("{e}"))?;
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
                let mut koerper = String::new();
                let _ = anfrage.as_reader().read_to_string(&mut koerper);
                let args = serde_json::from_str(&koerper).unwrap_or(serde_json::Value::Null);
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
