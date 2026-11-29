# Entwicklung

## Architektur in Kürze

```
app/ui (HTML, CSS, JS)  ──api(name, args)──►  Tauri-Befehl „aufruf“  ──►  kern::api::Kern::aufruf
                                          └►  POST /api/<name> (ls-server, nur Entwicklung und Tests)
```

- Die Oberfläche kennt genau eine Funktion: `api(name, argumente)`. In der Tauri-App geht sie über `invoke`, im Browser über den Entwicklungs-Server. Beide rufen dieselbe Rust-Funktion auf.
- Alle Aufrufe stehen in `kern/src/api.rs` in der Funktion `aufruf`.
- Inhalte liegen nie im Code. Die App liest sie aus Paketen in eine SQLite-Datenbank mit Volltextsuche (FTS5).

| Datei in `kern/src/` | Aufgabe |
|---|---|
| `paket.rs` | Paket bauen, signieren, prüfen, entpacken |
| `inhalt.rs` | Paketordner lesen, Datenbank aufbauen, Bücherei, Suche |
| `speicher.rs` | Datenordner, Versionen, Installieren, Bestätigen, Zurücknehmen |
| `nutzer.rs` | `nutzer.db`: Einstellungen, eigene Texte, eigene Änderungen, Konflikte |
| `regeln.rs` | Regelprüfung für Leichte Sprache ohne Sprachmodell |
| `modell.rs` | llama-server starten, Prompts bauen, Text in Stücken übersetzen, Nachbesserung |
| `sprache.rs` | Vorlesen mit den Stimmen des Betriebssystems |
| `api.rs` | Die eine Schnittstelle zur Oberfläche |

## Aufbau eines Inhaltspakets

Ein Paket ist eine ZIP-Datei mit der Endung `.lspaket`.

```
manifest.json          Name, Version, Typ, Liste aller Dateien mit SHA-256 und Größe
manifest.sig           Ed25519-Signatur über die Bytes von manifest.json (Base64)
autoren.json           [{ "id", "name", "geboren", "gestorben", "leicht" }]
werke/<werk-id>/
    werk.json          Metadaten, Quelle, Lizenz, Prüfstand
    original.md        Originaltext, in Abschnitte geteilt
    leicht.md          Übertragung, dieselben Abschnitte
    beigaben.md        ## inhaltsangabe, ## hintergrund, ## besonderheiten
    woerter.json       [{ "wort", "erklaerung", "symbol" }]
```

`manifest.json` und `manifest.sig` erzeugt `ls-werkzeug paket-bauen`. Im Quellordner (`inhalte/…`) gibt es sie nicht.

### manifest.json

```json
{ "format": 1, "typ": "inhalt", "name": "klassiker-basis", "version": "1.0.0", "mindest_app": "0.1.0",
  "erstellt": "2026-11-27", "beschreibung": "…",
  "dateien": [ { "pfad": "werke/goethe-erlkoenig/leicht.md", "sha256": "…", "groesse": 1234 } ] }
```

Beim Import prüft die App in dieser Reihenfolge: Signatur gegen die eingebauten Schlüssel (`kern/schluessel/vertraut.json`), Format und Typ, Mindest-Version der App, jeden Pfad (kein `..`, kein absoluter Pfad), Größe und SHA-256 jeder Datei, keine Datei außerhalb des Manifests. Erst wenn alles stimmt, wird etwas auf die Platte geschrieben.

### Abschnitte

`original.md` und `leicht.md` benutzen dieselben Marken. Darüber findet die Parallelansicht zusammengehörige Stellen.

```markdown
<!-- abschnitt: a01 | Strophe 1 -->
Es ist spät in der Nacht.
Ein Vater reitet auf einem Pferd.
```

- Jeder Satz steht in einer eigenen Zeile.
- `·` (Mediopunkt, U+00B7) gliedert lange Wörter: `Erl·könig`. Die App zeigt je nach Einstellung `Erl-König` oder `Erl·könig`.
- `**nicht**` setzt eine Verneinung fett.
- Zitate aus dem Original stehen in „…“. Die Regelprüfung überspringt sie.
- Leerzeilen in einem Abschnitt bilden Gruppen. Gruppe 1 in `original.md` gehört zu Gruppe 1 in `leicht.md` und so weiter. Die App zeigt jedes Gruppen-Paar in einer Zeile nebeneinander. Haben beide Dateien nicht gleich viele Gruppen, zeigt die App den Abschnitt als einen Block.

### werk.json

```json
{ "id": "goethe-erlkoenig", "titel": "Erlkönig", "autor": "goethe", "jahr": 1782,
  "epoche": "Sturm und Drang", "gattung": "Ballade", "schwierigkeit": 1, "auszug": false,
  "quelle": { "name": "Wikisource", "url": "…", "vorlage": "…", "abruf": "2026-11-27", "lizenz": "Text gemeinfrei. …" },
  "uebertragung": { "status": "maschinell", "version": 1, "lizenz": "CC BY-SA 4.0", "urheber": "…", "pruefungen": [] } }
```

Die App bricht den Import ab, wenn `quelle.url`, `quelle.lizenz` oder die Lizenz der Übertragung fehlen.

## Prüf-Workflow und Qualitäts-Kennzeichnung

`uebertragung.status` hat 3 Stufen:

| Status | Schild in der App | Bedingung |
|---|---|---|
| `maschinell` | Vom Computer geschrieben | Standard für jeden KI-Entwurf |
| `geprueft` | Von Menschen geprüft | mindestens ein Eintrag in `pruefungen` |
| `zielgruppe` | Von Prüfern bestätigt | mindestens ein Eintrag in `pruefungen` mit einer Prüfgruppe der Zielgruppe |

Eintrag in `pruefungen`: `{ "wer": "Name oder Büro", "rolle": "Übersetzerin | Prüfgruppe", "datum": "2027-01-15", "anmerkung": "…" }`.
Ein Paket mit Status `geprueft` oder `zielgruppe` ohne Prüfvermerk nimmt die App nicht an.

Empfohlener Ablauf für eine Redaktion:

1. Entwurf (Status `maschinell`), Regelprüfung mit `ls-werkzeug regeln` ohne Verstoß.
2. Nachbearbeitung durch eine Fachkraft für Leichte Sprache: Vollständigkeit, Richtigkeit, Zusammenhang. Danach `geprueft` mit Prüfvermerk.
3. Prüfung durch eine Prüfgruppe (DIN SPEC 33429, Abschnitt 8.5). Danach `zielgruppe` mit Prüfvermerk.
4. Version der Übertragung und des Pakets erhöhen, Paket signieren, verteilen.

## Neue Inhalte hinzufügen

1. Ordner `inhalte/klassiker-basis/werke/<neue-id>/` anlegen, die 5 Dateien nach dem Muster eines vorhandenen Werks schreiben. Nur gemeinfreie Quellen, Quelle und Lizenz eintragen.
2. Bei neuem Autor: Eintrag in `autoren.json`.
3. `cargo run -p kern --bin ls-werkzeug -- inhalt-pruefen inhalte/klassiker-basis`
4. `cargo run -p kern --bin ls-werkzeug -- regeln inhalte/klassiker-basis --alle`
5. Paket mit höherer Version bauen (siehe [BAUEN.md](BAUEN.md)).

Für eine eigene Sammlung einen eigenen Paketnamen wählen. Mehrere Inhaltspakete können nebeneinander installiert sein.

## Updates, Rückgängig, Konflikte

Datenordner:

```
aktuell.json            { "aktiv": 3, "vorher": 2, "bestaetigt": false }
versionen/3/inhalt.db   Datenbank der aktiven Version
versionen/3/pakete.json welche Pakete zu dieser Version gehören
paketlager/<name>-<version>/   entpackte, geprüfte Pakete
nutzer.db               Nutzerdaten, wird von Updates nie angefasst
```

- Ein Update baut die neue Version **neben** der alten. Das Umschalten ist der letzte Schritt und besteht aus dem Ersetzen von `aktuell.json`. Fällt vorher der Strom aus, gilt die alte Version weiter. Reste räumt die App beim nächsten Start weg.
- Nach dem Update ist `bestaetigt` falsch. Die alte Version bleibt liegen, bis der Nutzer „Neues Paket behalten“ wählt. „Zurück zu den alten Texten“ schaltet zurück.
- Solange ein Update offen ist, nimmt die App kein weiteres an.
- Eigene Änderungen speichert die App mit dem SHA-256 des Pakettexts, auf dem sie beruhen. Hat der Abschnitt nach einem Update einen anderen Pakettext, ist das ein Konflikt. Die App zeigt beide Fassungen und fragt.

## Ein neues Sprachmodell hinzufügen

Modelle sind Daten im Paket `modell-basis` (`inhalte/modell-basis/`). Code muss dafür nicht geändert werden.

1. Eine GGUF-Datei wählen, die llama.cpp laden kann. Für das Zielgerät (8 GB RAM, keine Grafikkarte) höchstens etwa 3 GB.
2. SHA-256 und Größe bestimmen: `sha256sum modell.gguf` und `stat -c %s modell.gguf`.
3. Eintrag in `inhalte/modell-basis/modelle.json` ergänzen:

```json
{ "id": "mein-modell", "name": "Mein Modell", "hersteller": "…", "lizenz": "Apache-2.0",
  "datei": "mein-modell-Q4_K_M.gguf", "url": "https://…/mein-modell-Q4_K_M.gguf",
  "sha256": "…", "groesse": 2500000000, "ram_gb": 4.0,
  "kontext": 4096, "temperatur": 0.3, "top_p": 0.9, "wiederholung": 1.05,
  "server_argumente": [], "empfohlen": false }
```

   `server_argumente` gehen unverändert an `llama-server`. Modelle mit Denk-Modus brauchen `["--reasoning", "off"]`, sonst schreiben sie erst lange Überlegungen.
4. Modell testen, ohne die App zu starten:

```bash
cargo run -p kern --bin ls-werkzeug -- uebersetzen --modell-ordner inhalte/modell-basis --modell mein-modell \
    --gguf /pfad/mein-modell-Q4_K_M.gguf --server /pfad/llama-server --art gedicht tests/texte/gedicht-erlkoenig.txt
```

   Die Ausgabe enthält Übersetzung, Regelprüfung und Zeit je Stück. Zum Vergleich alle 5 Texte in `tests/texte/` laufen lassen.
5. Paket `modell-basis` mit höherer Version bauen und verteilen. Modell-Updates laufen getrennt von Inhalts-Updates (`--typ modell`).

Die Prompt-Vorlagen liegen in `inhalte/modell-basis/vorlagen/`: `system.md` (Regeln), `prosa.md`, `gedicht.md`, `reparatur.md` (zweiter Versuch mit den Fundstellen der Regelprüfung), `glossar.md`, `beispiele.json` (Beispiel-Paare). Sie gelten für alle Modelle.

Ein anderes Laufzeitprogramm als llama.cpp ließe sich anbinden, indem `modell::Server` ersetzt wird. Es muss nur eine Chat-Anfrage beantworten.

## Eine weitere Sprache für die Oberfläche

1. `app/ui/sprachen/de-LS.json` kopieren, zum Beispiel nach `en.json`, und übersetzen.
2. Einstellung `sprache` auf `en` setzen. Eine Auswahl in der Oberfläche gibt es im Prototyp noch nicht.

Die Fehlermeldungen aus dem Kern und die Hinweise der Regelprüfung sind noch fest auf Deutsch.

## Datenschutz im Code

- Die App öffnet nur in 2 Fällen eine Verbindung ins Internet, beide nach einem Knopfdruck: „Im Internet nach neuen Paketen suchen“ und „Modell aus dem Internet laden“. Gesendet wird nur die Anfrage nach der Datei.
- Das Sprachmodell läuft als eigener Prozess und lauscht nur auf `127.0.0.1` an einem zufälligen Port.
- Die Oberfläche lädt keine fremden Skripte, Schriften oder Bilder. Die Content-Security-Policy in `tauri.conf.json` erzwingt das.
