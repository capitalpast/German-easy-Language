//! Große Downloads (Sprach-Modell, Stimme, Paket): Reißt die Verbindung ab und kommen keine Daten mehr,
//! endet das Laden mit einem Fehler. Vorher wartete die App endlos, ein neuer Versuch ging erst nach einem Neustart.
use std::io::{Read, Write};
use std::time::{Duration, Instant};

#[test]
fn stille_verbindung_endet_mit_fehler_statt_endlos_zu_warten() {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}/modell.gguf", server.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut verbindung, _) = server.accept().unwrap();
        let mut anfrage = [0u8; 2048];
        let _ = verbindung.read(&mut anfrage);
        // Der Server verspricht 1 MB, schickt ein paar Bytes und dann nichts mehr. Die Verbindung bleibt offen.
        verbindung.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\n\r\nerste Bytes").unwrap();
        verbindung.flush().unwrap();
        std::thread::sleep(Duration::from_secs(20));
    });
    let start = Instant::now();
    let antwort = kern::api::download(&adresse, Duration::from_millis(500)).call().unwrap();
    let mut daten = vec![];
    assert!(antwort.into_reader().read_to_end(&mut daten).is_err(), "Ohne Daten muss das Lesen mit einem Fehler enden");
    assert_eq!(daten, b"erste Bytes");
    assert!(start.elapsed() < Duration::from_secs(5), "Abbruch nach der Grenze, nicht erst viel später: {:?}", start.elapsed());
}

#[test]
fn die_grenze_fuer_stille_ist_eine_minute() {
    assert_eq!(kern::api::DOWNLOAD_STILLE, Duration::from_secs(60));
}

/// Kleiner Test-Server: beantwortet eine Anfrage. `weiter`: Er kann ab einer Stelle liefern (Antwort 206), sonst immer alles (200).
fn server(weiter: bool) -> (String, std::sync::mpsc::Receiver<String>) {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}/modell.gguf", server.local_addr().unwrap());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let daten = b"0123456789";
        let (mut verbindung, _) = server.accept().unwrap();
        let mut anfrage = [0u8; 4096];
        let n = verbindung.read(&mut anfrage).unwrap();
        let anfrage = String::from_utf8_lossy(&anfrage[..n]).to_string();
        let ab = anfrage.lines().find_map(|z| z.to_lowercase().strip_prefix("range: bytes=").map(|r| r.trim_end_matches('-').parse::<usize>().unwrap()));
        let antwort = match ab {
            Some(ab) if weiter => format!("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {ab}-9/10\r\nContent-Length: {}\r\n\r\n{}", 10 - ab, String::from_utf8_lossy(&daten[ab..])),
            _ => format!("HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n{}", String::from_utf8_lossy(daten)),
        };
        verbindung.write_all(antwort.as_bytes()).unwrap();
        tx.send(anfrage).unwrap();
    });
    (adresse, rx)
}

#[test]
fn weiter_laden_ab_der_stelle_des_abbruchs() {
    let (adresse, anfrage) = server(true);
    let (antwort, ab) = kern::api::download_ab(&adresse, 4, Duration::from_secs(5)).unwrap();
    let mut daten = String::new();
    antwort.into_reader().read_to_string(&mut daten).unwrap();
    assert_eq!((ab, daten.as_str()), (4, "456789"));
    assert!(anfrage.recv().unwrap().to_lowercase().contains("range: bytes=4-"));
}

#[test]
fn ohne_weiter_laden_beim_server_von_vorn() {
    let (adresse, _) = server(false);
    let (antwort, ab) = kern::api::download_ab(&adresse, 4, Duration::from_secs(5)).unwrap();
    let mut daten = String::new();
    antwort.into_reader().read_to_string(&mut daten).unwrap();
    assert_eq!((ab, daten.as_str()), (0, "0123456789"));
}
