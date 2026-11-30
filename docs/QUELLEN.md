# Quellen und Regelwerke

## Regeln für Leichte Sprache

Die Übertragungen, die Prompt-Vorlagen und die Regelprüfung stützen sich auf:

- **Netzwerk Leichte Sprache: Die Regeln für Leichte Sprache** (2022). <https://www.netzwerk-leichte-sprache.de>
- **DIN SPEC 33429:2025-03, Empfehlungen für Deutsche Leichte Sprache.** Kostenlos beim DIN Media Verlag.
- **BITV 2.0, Anlage 2 Teil 2**: Vorgaben für Leichte Sprache. <https://www.gesetze-im-internet.de/bitv_2_0/>
- **Bundesministerium für Arbeit und Soziales: Leichte Sprache. Ein Ratgeber.**

Die Regelprüfung in `kern/src/regeln.rs` nennt bei jedem Befund die Fundstelle im Regelwerk.

## Künstliche Intelligenz und Leichte Sprache

Diese Texte haben die Kennzeichnung, den Prüf-Workflow und die Fragen für die Nachbearbeitung in der App bestimmt.
Sie liegen aus Lizenzgründen nicht im Repository.

- **KI-Kodex Leichte Sprache** (Juni 2025). Kernaussagen: KI-Texte brauchen immer menschliche Nachbearbeitung. Die Prüfung durch die Zielgruppe lässt sich nicht durch KI ersetzen.
- **Bundesfachstelle Barrierefreiheit: Handreichungen zu KI und Leichter Sprache** (2025). <https://www.bundesfachstelle-barrierefreiheit.de>
- **Stellungnahme „Leichte Sprache, Einfache Sprache und Künstliche Intelligenz“** (März 2026). <https://kompetent-barrierefrei.de/aktuelles/detail/stellungnahme-leichte-sprache-einfache-sprache-und-kuenstliche-intelligenz>
- **Verordnung (EU) 2024/1689 (KI-Verordnung), Artikel 50**: Kennzeichnung von KI-erzeugten Texten.

Was die App daraus macht:

| Forderung | Umsetzung |
|---|---|
| KI-Texte kennzeichnen | Schild „Vom Computer geschrieben“ an jedem Text, mit Erklärung in Leichter Sprache |
| Menschliche Nachbearbeitung ist Pflicht | Entwurf ist immer `maschinell`. Höhere Stufen nur mit Prüfvermerk |
| Prüfung durch die Zielgruppe ist nicht ersetzbar | eigene Stufe „Von Prüfern bestätigt“. Die Regelprüfung nennt sich nie „Prüfung auf Leichte Sprache“ |
| Leser wollen wissen, wer übersetzt hat | Bereich „Über den Text“: Wer hat den Text gemacht? Wer hat geprüft? |
| Fachbegriffe vorab festlegen | Schritt „Schwere Wörter“ vor dem Übersetzen |
| Nachbearbeitung braucht Kriterien | 8 Fragen für die Bearbeitung beim eigenen Text |

## Texte

Alle Originaltexte stammen von Wikisource (<https://de.wikisource.org>). Die genaue Seite, die Druckvorlage und das Abrufdatum stehen bei jedem Werk in `werk.json` und in der App unter „Über den Text“.

## Software

- Tauri 2 (MIT/Apache-2.0), SQLite (gemeinfrei), llama.cpp (MIT)
- Rust-Bibliotheken: siehe `Cargo.lock`

## Barrierefreiheit

- WCAG 2.2, Stufe AA als Ziel, <https://www.w3.org/TR/WCAG22/>
- EN 301 549, Abschnitt 11 (Software)

## Bild auf der Start-Seite

`app/ui/bilder/buecherwurm.jpg`: Carl Spitzweg, „Der Bücherwurm“, um 1850. Das Gemälde ist gemeinfrei (Public Domain).

## Schrift

Atkinson Hyperlegible Next, Braille Institute of America und die Atkinson Hyperlegible Next Project Authors,
<https://github.com/googlefonts/atkinson-hyperlegible-next>. Lizenz: SIL Open Font License 1.1 (Text in `OFL.txt` bei den Dateien).

- `app/ui/schrift/` und `docs/seite/schrift/`: die Schrift als WOFF2 (alle Stärken von 200 bis 800 in einer Datei, gerade und kursiv). App und Verkaufsseite laden sie von sich selbst, nicht aus dem Internet.
- `kern/schrift/`: die Stärken Regular (400) und Bold (700) als TTF, aus der variablen Schrift erzeugt. Sie werden in jedes gespeicherte PDF und ODT eingebettet.
