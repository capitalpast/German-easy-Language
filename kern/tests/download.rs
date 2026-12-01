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
