# Promobilder

Elf Werbebilder für die App (Store, Webseite, soziale Medien). Jedes Bild gibt es zweimal:

- **hell** (Beige mit Dunkelgrün) in diesem Ordner,
- **dunkel** (Anthrazit mit Rosé) im Ordner [dunkel](dunkel/), mit demselben Datei-Namen.

Die Farben und die App-Ausschnitte kommen aus dem hellen und dem dunklen Farbschema der App.

| Nr. | Datei | Thema |
|---|---|---|
| 1 | [01-leicht-gelesen.png](01-leicht-gelesen.png) | Leicht gelesen |
| 2 | [02-zeile-fuer-zeile.png](02-zeile-fuer-zeile.png) | Zeile für Zeile |
| 3 | [03-zum-anhoeren.png](03-zum-anhoeren.png) | Zum Anhören |
| 4 | [04-ihr-text.png](04-ihr-text.png) | Ihr Text |
| 5 | [05-querformat.png](05-querformat.png) | Querformat |
| 6 | [06-eigener-text.png](06-eigener-text.png) | Eigener Text |
| 7 | [07-ohne-internet.png](07-ohne-internet.png) | Offline nach der Einrichtung |
| 8 | [08-klassiker.png](08-klassiker.png) | Klassiker |
| 9 | [09-grundgesetz.png](09-grundgesetz.png) | Grundgesetz |
| 10 | [10-nur-text.png](10-nur-text.png) | Nur Leichte Sprache, groß |
| 11 | [11-speichern.png](11-speichern.png) | Speichern |

Im Ordner [alt-inter](alt-inter/) liegt eine ältere zweite Fassung derselben Reihe. Sie zeigt noch die alte Oberfläche der App.

## Neu machen

Der Generator erstellt alle elf Motive, hell und dunkel. Die Motive 1, 7 und 9 bestehen aus Text. Die übrigen zeigen Ausschnitte der App. Im selben Lauf entstehen die drei Bildschirmfotos der Verkaufsseite (`docs/seite/bilder`) und die vier Bilder für die README (`docs/bilder`).

Einmalig Playwright und Chromium installieren. Die Befehle im Projektverzeichnis ausführen:

```sh
cd tests/barrierefreiheit
npm install --no-package-lock
npx playwright install chromium
cd ../..
```

Den Entwicklungsserver mit einem eigenen Testdatenordner starten. Der Generator ändert dort die Einstellungen, etwa Schriftgröße und zuletzt benutzte Werke.

```sh
cargo run -p kern --bin ls-server -- --daten target/promo-testdaten
```

Den Server laufen lassen und in einem zweiten Terminal im Projektverzeichnis die Bilder erzeugen:

```sh
node werkzeuge/promo/bilder.js
```

Der Generator nutzt Playwright aus `tests/barrierefreiheit` und verbindet sich mit `http://127.0.0.1:4780`. Bei einem anderen Port die Serveradresse als Argument übergeben. Mit `--nur-promo` entstehen nur die Promobilder, ohne die Bilder für Verkaufsseite und README. Beispieldaten simulieren Sprachausgabe und Übersetzung; ein Sprachmodell ist für die Aufnahmen nicht nötig.

Das Vorschau-Bild für WhatsApp, Facebook und Co. (`docs/seite/bilder/vorschau.jpg`) braucht keinen Server. Es zeigt ein Beispiel-Fenster wie die Lese-Ansicht der App. Das Fenster steht in `werkzeuge/promo/vorschau.js`, sein Stil in `docs/seite/stil.css`. Nach jeder Änderung daran neu erzeugen:

```sh
node werkzeuge/promo/vorschau.js
```
