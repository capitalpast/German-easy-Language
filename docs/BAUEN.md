# Bauen und Einrichten

## Voraussetzungen

- Rust (stabil, getestet mit 1.97)
- Für die Desktop-App die Voraussetzungen von Tauri 2: <https://tauri.app/start/prerequisites/>
  - Linux (Debian/Ubuntu): `sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`
  - Windows: WebView2 (in Windows 10/11 enthalten) und die Microsoft C++ Build Tools
  - macOS: Xcode Command Line Tools
- Zum Vorlesen unter Linux: `sudo apt install espeak-ng`. Windows und macOS bringen Stimmen mit.

Node.js wird nicht gebraucht. Die Oberfläche hat keinen Build-Schritt.

## Tests

```bash
cargo test -p kern                                         # 23 Tests: Pakete, Import, Update, Rücknahme, Konflikte, Regeln
cargo run -p kern --bin ls-werkzeug -- regeln inhalte      # prüft alle Übertragungen gegen die Regeln
```

## Im Browser starten (Entwicklung)

```bash
cargo run -p kern --bin ls-server -- --daten ./daten
```

Dann <http://127.0.0.1:4780/> öffnen. Der Server lauscht nur auf dem eigenen Rechner.
Beim ersten Start installiert er die Pakete aus `app/src-tauri/ressourcen/pakete/`.

## Desktop-App bauen

```bash
cargo install tauri-cli --version "^2" --locked
cd app/src-tauri
cargo tauri dev          # zum Ausprobieren
cargo tauri build        # Installationspaket in target/release/bundle/
```

Nur das Programm ohne Installationspaket: `cargo build --release -p klassiker-leicht`.

## Fertige Installationsdateien von GitHub

Der Ablauf `.github/workflows/build.yml` testet und baut die App bei jedem Push für Windows, macOS und Linux.
Die Installationsdateien hängen danach als „Artifacts“ am Lauf: auf GitHub unter **Actions**, den neuesten Lauf öffnen, unten bei **Artifacts** herunterladen.
Für Windows legt der Ablauf `llama-server` aus den Releases von llama.cpp bei (`werkzeuge/llama-holen.sh`). Für macOS und Linux noch nicht.

**Getestet ist:** Tests und Build laufen auf GitHub für alle 3 Systeme durch. Gestartet und bedient wurde die App nur unter Linux.
**Nicht getestet ist:** der Start der fertigen Installation unter Windows und macOS. Die Installationsdateien sind nicht von einem Hersteller signiert. Windows und macOS zeigen deshalb beim ersten Start eine Warnung.

## Sprachmodell einrichten (für „Text vereinfachen“)

Die Bibliothek, das Vorlesen und die Updates brauchen kein Sprachmodell.

1. **llama-server besorgen.** Das Programm kommt aus dem Projekt llama.cpp (MIT-Lizenz): <https://github.com/ggml-org/llama.cpp/releases>.
   Die App sucht es in dieser Reihenfolge:
   - Pfad in der Umgebungsvariable `LS_LLAMA_SERVER`
   - `app/src-tauri/ressourcen/bin/` (wird dann mit der App ausgeliefert)
   - Ordner `bin/` im Datenordner der App
   - im `PATH`

   Legen Sie unter Windows und macOS auch die mitgelieferten Bibliotheken (`.dll`, `.dylib`) in denselben Ordner.
2. **Modell besorgen.** In der App unter Einstellungen, Sprach-Modell:
   - „Aus dem Internet laden“ lädt die Datei und prüft die SHA-256-Summe, oder
   - „Von Datei oder USB-Stick einspielen“ prüft die Summe und kopiert die Datei, oder
   - die `.gguf`-Datei von Hand in den dort angezeigten Ordner legen.

Empfohlen für Laptops mit 8 GB RAM ohne Grafikkarte: Qwen3.5 4B (Q4_K_M, 2,7 GB). Vergleich siehe [TESTBERICHT.md](TESTBERICHT.md).

## Wo liegen die Daten?

| System | Ordner |
|---|---|
| Windows | `%APPDATA%\de.klassiker-leicht.app` |
| macOS | `~/Library/Application Support/de.klassiker-leicht.app` |
| Linux | `~/.local/share/de.klassiker-leicht.app` |

Darin: `nutzer.db` (Einstellungen, eigene Texte, eigene Änderungen; wird von Updates nie angefasst), `versionen/` und `paketlager/` (Inhalte, aus Paketen wiederherstellbar), `modelle/` (Sprachmodelle).
Mit der Umgebungsvariable `LS_DATEN` lässt sich ein anderer Ordner wählen.

## Pakete bauen und signieren

```bash
# einmalig: Schlüsselpaar erzeugen. Die private Datei gehört NICHT ins Repository.
cargo run -p kern --bin ls-werkzeug -- schluessel ~/geheim/paket-schluessel.privat oeffentlich.txt
# den öffentlichen Schlüssel in kern/schluessel/vertraut.json eintragen, dann App neu bauen

cargo run -p kern --bin ls-werkzeug -- paket-bauen inhalte/klassiker-basis klassiker-basis-1.1.0.lspaket \
    --typ inhalt --name klassiker-basis --version 1.1.0 --schluessel ~/geheim/paket-schluessel.privat
cargo run -p kern --bin ls-werkzeug -- paket-pruefen klassiker-basis-1.1.0.lspaket
# Inhalts-Pakete: vorher streng prüfen und das fertige Paket mit den Quellen vergleichen
cargo run -p kern --bin ls-werkzeug -- bibliothek-pruefen inhalte/klassiker-basis --streng --paket klassiker-basis-1.1.0.lspaket
```

Für Texte aus der Bibliothek gilt der Ablauf in [ENTWICKLUNG.md](ENTWICKLUNG.md#bibliothek-verbessern-prüfakten-und-gegenprobe).

## Updates über das Internet bereitstellen

Die App liest ein Verzeichnis `index.json` und lädt die dort genannten Pakete. Voreingestellt ist
`https://github.com/capitalpast/German-easy-Language/releases/latest/download/index.json`.

1. Auf GitHub ein Release anlegen.
2. Die `.lspaket`-Dateien und diese `index.json` als Dateien an das Release hängen:

```json
{ "pakete": [
  { "name": "klassiker-basis", "version": "1.1.0", "typ": "inhalt", "url": "klassiker-basis-1.1.0.lspaket", "beschreibung": "2 neue Gedichte" }
] }
```

Ein späterer eigener Server muss nur diese Dateien ausliefern. Die Adresse steht in der Einstellung `update_quelle`.
Die App vertraut dem Server nicht: Jedes geladene Paket durchläuft dieselbe Signatur- und Prüfsummenprüfung wie ein Paket vom USB-Stick.
