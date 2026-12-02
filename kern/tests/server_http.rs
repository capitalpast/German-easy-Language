//! Echte HTTP-Anfragen: fremde Webseiten dürfen die lokale App nicht steuern.
use std::{io::{Read, Write, BufRead, BufReader}, net::TcpStream, process::{Child, Command, Stdio}, time::Duration};

struct Server { child: Child, port: u16, _daten: tempfile::TempDir }
impl Drop for Server {
    fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); }
}
impl Server {
    fn starten() -> Self {
        let daten = tempfile::tempdir().unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_ls-server"))
            .current_dir(root).args(["--port", "0", "--daten"])
            .arg(daten.path()).stderr(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
        let mut server = Self { child, port: 0, _daten: daten };
        let stderr = server.child.stderr.take().unwrap();
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut line = String::new();
            let result = BufReader::new(stderr).read_line(&mut line).map(|_| line);
            let _ = sender.send(result);
        });
        let line = receiver.recv_timeout(Duration::from_secs(10)).expect("Serverstart dauert zu lange").unwrap();
        server.port = line.trim().strip_prefix("Oberfläche: http://127.0.0.1:")
            .and_then(|s| s.strip_suffix('/')).expect(&line).parse().unwrap();
        assert_ne!(server.port, 0);
        server
    }
    fn request(&self, method: &str, path: &str, host: &str, headers: &str, body: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        write!(stream, "{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nContent-Length: {}\r\n{headers}\r\n{body}", body.len()).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let status = response.split_whitespace().nth(1).unwrap().parse().unwrap();
        let body = response.split_once("\r\n\r\n").unwrap().1.to_string();
        (status, body)
    }
}

#[test]
fn lokale_api_weist_fremde_urspruenge_und_get_ab() {
    let server = Server::starten();
    let host = format!("127.0.0.1:{}", server.port);
    let same_origin = format!("Origin: http://{host}\r\n");
    let change = r#"{"werte":{"schrift":177}}"#;
    for origin in ["https://fremde-seite.example", "null", "http://127.0.0.1:1"] {
        assert_eq!(server.request("POST", "/api/einstellungen_speichern", &host,
            &format!("Origin: {origin}\r\nContent-Type: text/plain\r\n"), change).0, 403);
    }
    // DNS-Rebinding: auch ohne Origin muss der Host lokal sein.
    assert_eq!(server.request("POST", "/api/einstellungen_speichern", "fremde-seite.example", "", change).0, 403);
    assert_eq!(server.request("POST", "/api/einstellungen_speichern", &host, "Sec-Fetch-Site: cross-site\r\n", change).0, 403);
    assert_eq!(server.request("GET", "/api/einstellungen_speichern", &host, "", change).0, 405);
    let (_, body) = server.request("POST", "/api/start", &host, "", "{}");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["einstellungen"]["schrift"], 100);
    assert_eq!(server.request("POST", "/api/einstellungen_speichern", &host, &same_origin, change).0, 200);
    let (_, body) = server.request("POST", "/api/start", &host, "", "{}");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["einstellungen"]["schrift"], 177);
    assert_eq!(server.request("GET", "/", &host, "", "").0, 200);
    // Ein normaler Link von einer fremden Seite darf die Oberfläche weiterhin öffnen.
    assert_eq!(server.request("GET", "/", &host, "Sec-Fetch-Site: cross-site\r\n", "").0, 200);
    let localhost = format!("localhost:{}", server.port);
    assert_eq!(server.request("POST", "/api/start", &localhost, &format!("Origin: http://{localhost}\r\n"), "{}").0, 200);
}

#[test]
fn ungueltiges_json_wird_nicht_als_api_aufruf_ausgefuehrt() {
    let server = Server::starten();
    let host = format!("127.0.0.1:{}", server.port);
    for body in ["{kaputt", "", "{\"a\":1} {}"] {
        let (status, response) = server.request("POST", "/api/start", &host, "", body);
        assert_eq!(status, 400);
        assert!(serde_json::from_str::<serde_json::Value>(&response).unwrap()["fehler"].is_string());
    }
    assert_eq!(server.request("POST", "/api/start", &host, "", "{}").0, 200);
}
