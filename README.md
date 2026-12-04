# Deutsch. Direkt. – Deutsch für Alle, leicht & einfach

Eine App, die klassische Texte von Goethe und Schiller in Leichter Sprache zugänglich macht.
Sie läuft ohne Internet, ohne Konto und ohne Tracking. Eigene Texte verlassen das Gerät nie.

Klassische Texte in Leichter Sprache. **Stand: Prototyp (MVP), Version 0.1.0.** Getestet unter Linux. Für Windows und macOS entstehen Installationsdateien auf GitHub, sie sind dort aber noch nicht von Hand getestet.

> **Wichtig:** Alle Übertragungen in diesem Repository sind KI-Entwürfe. Kein Mensch hat sie geprüft.
> Nach den Regelwerken ist ein Text erst dann Leichte Sprache, wenn Menschen mit Lernschwierigkeiten ihn geprüft haben.
> Die App zeigt deshalb bei jedem Text ein Schild mit dem Prüfstand.

## Was die App kann

- **Bibliothek** mit 9 Texten (Erlkönig, Zauberlehrling, Prometheus, Faust-Monolog, Bürgschaft, Glocke, An die Freude, Rütli-Schwur, Grundrechte aus dem Grundgesetz), Suche im Volltext, Sortierung.
- **Parallelansicht**: Original und Leichte Sprache nebeneinander, nur Leichte Sprache (groß) oder nur das Original. Ein Klick hebt zusammengehörige Abschnitte hervor.
- Zu jedem Text: Inhaltsangabe, „Was ist besonders?“, Hintergrund, Worterklärungen, Quelle und Lizenz. Bei offenen Worterklärungen sind die schweren Wörter im Original markiert; ein Klick zeigt die Erklärung.
- **Vorlesen** Satz für Satz mit Hervorhebung: mit den natürlichen Piper-Stimmen Michael, Julia und Aylin (einmal laden, dann ohne Internet; Programm liegt dem Windows-Installer bei) oder mit den Stimmen des Betriebssystems. Vorlese-Art sachlich, erzählend oder dichterisch.
- **Eigenen Text übersetzen** mit einem lokalen Sprachmodell (llama.cpp), in 4 Schritten: erst den ganzen Text verstehen, dann Stück für Stück mit Zusammenhang übertragen, gegen das Original prüfen und nachbessern. Mit Wörter-Liste, Regelprüfung, Inhalts-Prüfung („Bitte prüfen“) und Fragen für die Nachbearbeitung.
- **Barrierefreiheit**: Schrift 100 bis 300 %, 3 Farbschemata, Zeilenabstand, Tastaturbedienung, Bedienung mit Screenreader vorbereitet.
- **Updates** über signierte Pakete: von Datei/USB-Stick oder aus dem Internet. Die alte Fassung bleibt, bis das Update bestätigt ist. Eigene Änderungen bleiben erhalten, bei Konflikten fragt die App.

## Herunterladen (Windows)

1. **App:** [Deutsch-Direkt-Klassik-Setup-Windows.exe](https://github.com/capitalpast/German-easy-Language/releases/download/app-neueste/Deutsch-Direkt-Klassik-Setup-Windows.exe) aus dem Release `app-neueste`.
2. **Sprach-Modell** (nur für „Eigenen Text übersetzen“): alle Teile aus dem Release `modell-qwen3.5-4b` in den Ordner *Downloads* laden.
   Die App findet die Teile beim ersten Übersetzen selbst und baut das Modell ein. Ohne die Teile bietet die App an, das Modell selbst aus dem Internet zu laden.

## Schnell ausprobieren (ohne Tauri, im Browser)

```bash
cargo run -p kern --bin ls-server -- --daten ./daten
# dann http://127.0.0.1:4780/ öffnen
```

Als Desktop-App: siehe [docs/BAUEN.md](docs/BAUEN.md).

## Aufbau

| Ordner | Inhalt |
|---|---|
| `kern/` | Rust-Bibliothek mit der ganzen Logik: Datenbank, Pakete, Updates, Regelprüfung, Modellanbindung, Vorlesen. Dazu `ls-werkzeug` (Pakete bauen und prüfen) und `ls-server` (Entwicklungs-Server). |
| `app/ui/` | Oberfläche: HTML, CSS, JavaScript ohne Build-Schritt. Alle Texte in `sprachen/de-LS.json`. |
| `app/src-tauri/` | Tauri-2-Hülle. Reicht Aufrufe nur an den Kern durch. `ressourcen/pakete/` enthält die mitgelieferten Pakete. |
| `inhalte/klassiker-basis/` | Die 9 Werke als Daten (Markdown und JSON). Quelle des Pakets `klassiker-basis`. |
| `inhalte/pruefakten/` | Prüfakten zu den Werken: Befunde, Gegenproben, angesehene Hinweise. Werden nicht ausgeliefert. |
| `inhalte/modell-basis/` | Modell-Liste und Prompt-Vorlagen als Daten. Quelle des Pakets `modell-basis`. |
| `tests/texte/` | Testtexte für den Modellvergleich. |
| `docs/` | Anleitungen und Testbericht. |

## Dokumentation

- [Anleitung in Leichter Sprache](docs/ANLEITUNG-LEICHTE-SPRACHE.md) für Nutzerinnen und Nutzer
- [Bauen und Einrichten](docs/BAUEN.md)
- [Entwicklung](docs/ENTWICKLUNG.md): Paketformat, neue Inhalte, neues Modell, neue Sprache, Prüf-Workflow, Bibliothek verbessern (Prüfakten und Gegenprobe)
- [Testbericht](docs/TESTBERICHT.md): Tests, Barrierefreiheit, Qualität der Übersetzungen mit Beispielen
- [Quellen und Regelwerke](docs/QUELLEN.md)

## Was fehlt

Siehe Abschnitt „Offene Punkte“ im [Testbericht](docs/TESTBERICHT.md). Die wichtigsten:

1. Prüfung der Übertragungen durch Fachleute und durch eine Prüfgruppe der Zielgruppe.
2. Build und Test unter Windows und macOS, Test mit echten Screenreadern (NVDA, VoiceOver).
3. `llama-server` liegt nur der Windows-Installation bei, siehe [docs/BAUEN.md](docs/BAUEN.md).
4. Bilder zu den Texten. Leichte Sprache braucht Bilder, der Prototyp hat nur Symbole bei den Worterklärungen.

## Lizenzen

- Code: MIT, siehe [LICENSE](LICENSE).
- Bezahl-Bibliothek: Lizenz-Schlüssel und verschlüsselte Pakete, siehe [docs/BEZAHL-BIBLIOTHEK.md](docs/BEZAHL-BIBLIOTHEK.md).
- Inhalte: siehe [inhalte/LIZENZ.md](inhalte/LIZENZ.md). Originale gemeinfrei, Übertragungen CC BY-SA 4.0.
- Sprachmodelle gehören nicht zum Repository. Ihre Lizenzen stehen in `inhalte/modell-basis/modelle.json`.

## Abweichungen vom Konzept

- **Oberfläche ohne Svelte.** Das Konzept nannte Svelte. Der Prototyp nutzt reines HTML, CSS und JavaScript ohne Build-Schritt. Das spart Node.js beim Bauen und macht die Oberfläche leichter prüfbar. Ein Wechsel auf Svelte bleibt möglich, weil die Oberfläche nur über `api(name, args)` mit dem Kern spricht.
- **„Prometheus“ statt „Werther“.** Für den Werther war keine frei abrufbare, sauber belegte Textfassung erreichbar. Stattdessen ist Goethes „Prometheus“ dabei.
- **Wort-Trennung.** Die DIN SPEC 33429:2025-03 erlaubt Bindestrich und Mediopunkt. Die App speichert die Trennstelle neutral und zeigt sie nach Einstellung an.

## Bilder

![Bibliothek mit der Werkliste und Spitzwegs Gemälde „Der Bücherwurm“](docs/bilder/buecherei.png)

![Parallelansicht: Original und Leichte Sprache](docs/bilder/parallelansicht.png)

![Starker Kontrast und große Schrift](docs/bilder/kontrast-gross.png)

![Text vereinfachen: links Ihr Text, rechts der Entwurf in Leichter Sprache](docs/bilder/eigener-text.png)
