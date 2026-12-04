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
| `regeln.rs` | Regelprüfung für Leichte Sprache ohne Sprachmodell (Form) |
| `treue.rs` | Inhalts-Prüfung ohne Sprachmodell: Übersetzung gegen das Original (Sprecher, erfundene Personen, Verneinung, …) |
| `ablauf.rs` | Übersetzen in 4 Schritten: vorbereiten, verstehen, übertragen, prüfen und nachbessern |
| `modell.rs` | llama-server starten, Vorlagen laden, Prompts bauen, Antworten aufräumen, Stücke bilden |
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
2. Gegenprobe mit Prüfakte, siehe [Bibliothek verbessern](#bibliothek-verbessern-prüfakten-und-gegenprobe). `ls-werkzeug bibliothek-pruefen --streng` ohne Fehler und ohne neue Hinweise.
3. Nachbearbeitung durch eine Fachkraft für Leichte Sprache: Vollständigkeit, Richtigkeit, Zusammenhang. Danach `geprueft` mit Prüfvermerk.
4. Prüfung durch eine Prüfgruppe (DIN SPEC 33429, Abschnitt 8.5). Danach `zielgruppe` mit Prüfvermerk.
5. Version der Übertragung und des Pakets erhöhen, Paket signieren, verteilen.

## Bibliothek verbessern: Prüfakten und Gegenprobe

Die Texte in der Bibliothek kommen fertig zu den Nutzern. Fehler darin sieht jeder. Darum gibt es für jedes Werk eine **Prüfakte** und einen festen Ablauf. Das Werkzeug dafür ist `ls-werkzeug bibliothek-pruefen`.

### Prüfakte

`inhalte/pruefakten/klassiker-basis/<werk-id>.json`. Sie liegt **außerhalb** vom Paket-Ordner und wird nicht ausgeliefert.

```json
{
  "werk": "goethe-erlkoenig",
  "gegenproben": [ { "datum": "2026-12-04", "wer": "Name", "umfang": "Alle Abschnitte …", "stand": "5953acee9b6a" } ],
  "funde": [ { "id": "B-1", "abschnitt": "a05", "stelle": "Zitat aus dem Original", "problem": "…", "schwere": "kritisch|wichtig|gering",
               "status": "offen|behoben|bleibt", "loesung": "…", "falle": ["alter falscher Text"], "pflicht": ["neuer richtiger Text"], "datei": "leicht.md" } ],
  "angesehen": [ { "regel": "neue_person", "abschnitt": "", "stelle": "Pfarrer", "grund": "Rösselmann ist der Pfarrer." } ]
}
```

- **Fund**: ein Problem, das ein Mensch (oder eine Gegenprobe) gefunden hat. `falle` sind Texte, die nie wieder in der Datei stehen dürfen. `pflicht` sind Texte, die drin bleiben müssen. So kommt ein behobener Fehler bei der nächsten Überarbeitung nicht zurück. `datei` ist `leicht.md` (Standard), `beigaben.md` oder `woerter.json`.
- **Angesehen**: ein automatischer Hinweis, den jemand geprüft hat und der so bleiben darf. Mit Grund. `abschnitt` leer gilt für alle Abschnitte. `stelle` ist ein Stück aus der Fundstelle oder dem Hinweis-Text.
- **Gegenprobe**: Jemand hat das ganze Werk Satz für Satz mit dem Original verglichen. `stand` ist ein Fingerabdruck (SHA-256) von `leicht.md`, `beigaben.md` und `woerter.json`. Ändert sich ein Text danach, ist die Gegenprobe veraltet.

### Was `bibliothek-pruefen` prüft

| Stufe | Bedeutung | Beispiele |
|---|---|---|
| Fehler | darf nicht ausgeliefert werden | Abschnitte oder Zeilen-Gruppen passen nicht zum Original, Regel-Verstoß in `leicht.md`, `beigaben.md` **oder** in den Erklärungen der Wörterliste, eine Falle steht wieder im Text, eine Pflicht-Stelle fehlt, ein offener kritischer Fund |
| Neu | muss jemand ansehen | Inhalts-Hinweise aus `treue.rs` (Person erfunden, Nein fehlt, zu kurz …), alte Wörter mit anderer Bedeutung („warten“, „Strand“, „List“, „Hochzeit“ …) ohne Eintrag in der Wörterliste, keine Prüfakte, keine oder veraltete Gegenprobe |
| bekannt | angesehen, mit Grund in der Prüfakte | |
| info | offene Funde, die nicht kritisch sind; angesehene Hinweise, die nicht mehr vorkommen | |

```bash
ls-werkzeug bibliothek-pruefen inhalte/klassiker-basis                    # Übersicht
ls-werkzeug bibliothek-pruefen inhalte/klassiker-basis --werk goethe-erlkoenig --alle
ls-werkzeug bibliothek-pruefen inhalte/klassiker-basis --streng            # vor dem Ausliefern: auch „Neu“ ist ein Fehler
ls-werkzeug bibliothek-pruefen inhalte/klassiker-basis --paket app/src-tauri/ressourcen/pakete/klassiker-basis-1.6.0.lspaket
ls-werkzeug gegenprobe-eintragen inhalte/klassiker-basis goethe-erlkoenig --wer "Name" --umfang "Alle Abschnitte"
```

Der Test `kern/tests/bibliothek.rs` macht die strenge Prüfung und den Paket-Vergleich bei jedem `cargo test -p kern`, also auch in der CI.

### Ablauf für eine Überarbeitung

1. **Lesen**: `bibliothek-pruefen --werk <id> --alle`. Hinweise, Funde und alte Wörter ansehen.
2. **Gegenprobe**: Das ganze Werk Satz für Satz neben dem Original lesen (`leicht.md`, `beigaben.md`, `woerter.json`). Fragen: Steht etwas drin, das im Original nicht steht? Fehlt etwas Wichtiges? Ist ein Nein dazugekommen oder verloren? Stimmt die Bedeutung alter Wörter? Wer spricht? Jedes Problem wird ein Fund in der Prüfakte.
3. **Verbessern**: Text ändern. Für jeden behobenen Fund `falle` (alter Fehler) und `pflicht` (neue richtige Stelle) eintragen. Was bewusst so bleibt: Status `bleibt` mit Grund.
4. **Hinweise klären**: Jeden übrigen Hinweis entweder beheben oder mit Grund unter `angesehen` eintragen.
5. **Gegenprobe eintragen**: `gegenprobe-eintragen`. Danach `bibliothek-pruefen --streng` ohne Fehler und ohne neue Hinweise.
6. **Ausliefern**: In `werk.json` `uebertragung.version` erhöhen und `urheber` ehrlich anpassen. Paket mit höherer Version bauen und signieren (siehe [BAUEN.md](BAUEN.md)), das alte Paket in `app/src-tauri/ressourcen/pakete/` ersetzen, `bibliothek-pruefen --paket <neues Paket>` und `cargo test -p kern`. Nach dem Merge auf den Haupt-Zweig legt `.github/workflows/pakete.yml` das Paket in den Release „pakete“. Die App bietet es dann als Update an.
7. **Menschen**: Eine Gegenprobe durch die KI ersetzt nicht die Prüfung durch eine Fachkraft und eine Prüfgruppe (Schritt 3 und 4 oben). Erst danach den Status ändern.

## Neue Inhalte hinzufügen

1. Ordner `inhalte/klassiker-basis/werke/<neue-id>/` anlegen, die 5 Dateien nach dem Muster eines vorhandenen Werks schreiben. Nur gemeinfreie Quellen, Quelle und Lizenz eintragen.
2. Bei neuem Autor: Eintrag in `autoren.json`.
3. `cargo run -p kern --bin ls-werkzeug -- inhalt-pruefen inhalte/klassiker-basis`
4. `cargo run -p kern --bin ls-werkzeug -- regeln inhalte/klassiker-basis --alle`
5. Prüfakte anlegen und Gegenprobe machen (siehe oben), bis `bibliothek-pruefen --streng` durchläuft.
6. Paket mit höherer Version bauen (siehe [BAUEN.md](BAUEN.md)).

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

Die Prompt-Vorlagen liegen in `inhalte/modell-basis/vorlagen/`: `system.md` (Regeln), `prosa.md`, `alltag.md`, `geschichte.md`, `gedicht.md`, `drama.md` (Theater-Stück), `verstehen.md` (Schritt „Verstehen“: Teil für das System, Zeile `---`, Auftrag), `hintergrund.md` (Hintergrund vor jedem Stück; ein Absatz mit leerem Platzhalter fällt weg), `reparatur.md` (zweiter Versuch mit den Funden von Regel- und Inhalts-Prüfung), `glossar.md`, `beispiele.json` (Beispiel-Paare, `art`: gedicht, drama oder andere). Sie gelten für alle Modelle. Fehlt eine neuere Vorlage in einem alten Paket, nimmt die App die eingebaute.

Ein anderes Laufzeitprogramm als llama.cpp ließe sich anbinden, indem `modell::Server` ersetzt wird. Es muss nur eine Chat-Anfrage beantworten.

## Übersetzen in 4 Schritten

„Text vereinfachen“ und `ls-werkzeug uebersetzen` benutzen denselben Ablauf (`kern/src/ablauf.rs`).
Er ist die Antwort auf den Prüfbericht vom 3.12.2026: Dort war die Live-Übersetzung in 9 von 11 Klassiker-Stellen inhaltlich falsch.
Die Ursachen waren vor allem: Jedes Stück wurde ohne Zusammenhang übersetzt, jeder Lauf ergab etwas anderes, und die Regelprüfung sah nur die Form.

| Schritt | Mit Modell? | Was passiert | Gegen welchen Fehler (Fund im Bericht) |
|---|---|---|---|
| 1. Vorbereiten | nein | Stücke bilden. Theater-Stücke erkennen (`Faust. …`, `MARGARETE: …`): Die Namen vor den Reden stehen fest, jedes Stück bekommt sie als `Name: Rede`. Nur ein Titel eingegeben? Dann Warnung. | Sprecher vertauscht (L-7), Personen mit wechselnden Namen, erfundener Titel (L-14) |
| 2. Verstehen | ja, 1 Anfrage | Das Modell liest den ganzen Text (bis 1200 Wörter) und antwortet als JSON nach festem Schema: Art, Personen, Inhalt, und wer in welchem Stück spricht. Temperatur 0. | Stücke ohne Zusammenhang (S-1), Sprecher (L-1), Personifikation wird Person (L-8, L-10) |
| 3. Übertragen | ja, 1 Anfrage je Stück | Vor jedem Auftrag steht ein Hintergrund (`hintergrund.md`): Inhalt, die Namen der Personen aus diesem und dem Stück davor, wer hier spricht, die letzten Zeilen vom Stück davor. Die Beschreibungen der Personen aus Schritt 2 stehen nicht darin: Ist eine falsch, zieht sich der Fehler sonst durch alle Stücke (Werther, Schluss: „Der Alte“ als „der ermordete Herr“). Ein Sprecher, der bis hier im Original nicht vorkommt, fällt weg. Schreibt das Modell 2 oder mehr der letzten Zeilen vom Stück davor wörtlich noch einmal, fallen sie weg. Theater-Stücke haben eine eigene Vorlage (`drama.md`) mit eigenem Beispiel. | wie oben, Zusammenhang bei langen Texten (L-13) |
| 4. Prüfen und nachbessern | 1 Anfrage, nur bei Funden | Regelprüfung (`regeln.rs`) und Inhalts-Prüfung (`treue.rs`). Gibt es sichere Funde, bekommt das Modell 1 zweiten Versuch mit genauen Aufträgen. Übernommen wird er nur, wenn es weniger Funde gibt. Was übrig bleibt, zeigt die App als „Bitte prüfen“. Wort-Erklärungen des Modells („Unrecht bedeutet …“, „Schwimmen heißt …“) kommen aus dem Text heraus und stehen getrennt. | Regelprüfung blind für Inhalt (S-2), falsche Erklärungen (S-3) |

Der Zufalls-Wert ist fest (`modell::ZUFALLS_WERT`). Der gleiche Text gibt auf dem gleichen Computer das gleiche Ergebnis (S-4).

Die Inhalts-Prüfung (`treue.rs`) arbeitet ohne Modell, mit Mustern und Wort-Vergleichen:

| Regel | Findet | Zweiter Versuch? |
|---|---|---|
| `sprecher_anrede` | Jemand redet sich selbst an: „Der Sohn sagt: Mein Sohn, …“, „Lotte ruft: Lotte.“ | ja |
| `anrede_handelt` | Wer im Original nur angeredet wird, macht in der Übersetzung etwas: „Mein Vater, mein Vater, jetzt faßt er mich an!“ wird „Mein Vater fasst mich an.“ | ja |
| `sprecher_name` | Theater-Stück: Hier spricht jemand anderes als die Namen vor den Reden | ja |
| `sprecher_fremd` | Es spricht eine Person, die im Original nicht vorkommt. Steht das Original in der Ich-Form (Brief), bekommt der zweite Versuch den Auftrag, bei „ich“ zu bleiben. | ja |
| `sprecher_pruefen` | Laut Schritt „Verstehen“ spricht hier jemand anderes | nein, nur Hinweis (auch Schritt 2 irrt sich) |
| `neue_person` | Ein Wort für eine Person (Frau, Dame, Löwe, …), das im Original keine Entsprechung hat | ja |
| `person_fehlt` | Eine Person aus dem Original-Stück fehlt in der Übersetzung | ja |
| `verneinung_neu`, `verneinung_fehlt` | Ein Nein ist dazugekommen oder weggefallen (Vergleich mit dem ähnlichsten Satz im Original) | ja |
| `vielleicht_neu` | „vielleicht“, wo das Original sicher spricht | ja |
| `alte_woerter` | Alte Wörter und Schreibungen aus dem Original („muß“, „d’ran“) | ja |
| `zu_kurz` | Die Übersetzung ist weniger als halb so lang wie das Original | ja |
| `verletzend` | Rassistische Wörter aus dem Original | nein, nur Hinweis: Ein Mensch muss sie einordnen |

Die Inhalts-Prüfung findet nicht jeden Fehler. „Nichts gefunden“ heißt nicht „richtig“. Das sagt die App auch so.

**Prüfkorpus.** `tests/pruefkorpus/` enthält die Texte aus dem Prüfbericht und `erwartungen.json`: zu jedem Text die kritischen Fehler aus dem Bericht als Fallen und Pflicht-Stellen.
Wer Vorlagen, Beispiele oder den Ablauf ändert, lässt den Korpus vorher und nachher laufen und vergleicht:

```bash
python3 werkzeuge/pruefkorpus.py laufen --ziel /tmp/korpus-neu --gguf /pfad/Qwen3.5-4B-Q4_K_M.gguf --server /pfad/llama-server
python3 werkzeuge/pruefkorpus.py bewerten /tmp/korpus-neu --vorher /tmp/korpus-alt
```

Der ganze Korpus dauert auf 4 Kernen ohne Grafikkarte etwa 45 Minuten. Die Fallen zeigen nur, ob die bekannten Fehler wiederkommen. Neue Fehler findet nur ein Mensch, der die Ergebnisse mit dem Original liest.

## Eine weitere Sprache für die Oberfläche

1. `app/ui/sprachen/de-LS.json` kopieren, zum Beispiel nach `en.json`, und übersetzen.
2. Einstellung `sprache` auf `en` setzen. Eine Auswahl in der Oberfläche gibt es im Prototyp noch nicht.

Die Fehlermeldungen aus dem Kern und die Hinweise der Regelprüfung sind noch fest auf Deutsch.

## Datenschutz im Code

- Die App öffnet nur in 2 Fällen eine Verbindung ins Internet, beide nach einem Knopfdruck: „Im Internet nach neuen Paketen suchen“ und „Modell aus dem Internet laden“. Gesendet wird nur die Anfrage nach der Datei.
- Das Sprachmodell läuft als eigener Prozess und lauscht nur auf `127.0.0.1` an einem zufälligen Port.
- Die Oberfläche lädt keine fremden Skripte, Schriften oder Bilder. Die Content-Security-Policy in `tauri.conf.json` erzwingt das.
