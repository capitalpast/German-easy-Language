# Promobilder

Elf Werbebilder für die App (Store, Webseite, soziale Medien).

| Nr. | Datei | Thema |
|---|---|---|
| 1 | [01-leicht-gelesen.png](01-leicht-gelesen.png) | Leicht gelesen |
| 2 | [02-zeile-fuer-zeile.png](02-zeile-fuer-zeile.png) | Zeile für Zeile |
| 3 | [03-zum-anhoeren.png](03-zum-anhoeren.png) | Zum Anhören |
| 4 | [04-ihr-text.png](04-ihr-text.png) | Ihr Text |
| 5 | [05-querformat.png](05-querformat.png) | Querformat |
| 6 | [06-eigener-text.png](06-eigener-text.png) | Eigener Text |
| 7 | [07-ohne-internet.png](07-ohne-internet.png) | Ohne Internet |
| 8 | [08-klassiker.png](08-klassiker.png) | Klassiker |
| 9 | [09-grundgesetz.png](09-grundgesetz.png) | Grundgesetz |
| 10 | [10-nur-text.png](10-nur-text.png) | Nur Leichte Sprache, groß |
| 11 | [11-speichern.png](11-speichern.png) | Speichern |

Im Ordner [alt-inter](alt-inter/) liegt eine ältere zweite Fassung derselben Reihe. Sie zeigt noch die alte Oberfläche der App.

## Neu machen

Die Bilder 2, 3, 4, 5, 6, 8, 10 und 11 zeigen die echte App. Nach einer Änderung an der Oberfläche macht dieses Skript sie neu,
dazu die App-Bilder der Verkaufsseite (`docs/seite/bilder`) und der README (`docs/bilder`):

```
cargo run -p kern --bin ls-server -- --daten /tmp/ls-promo-daten
node werkzeuge/promo/bilder.js
```

Das Skript braucht Playwright. Sprach-Modell und Stimme werden nachgemacht. Bitte nur mit Testdaten benutzen, weil das Skript Einstellungen ändert.
Die Bilder 1, 7 und 9 sind reine Text-Bilder ohne App.
