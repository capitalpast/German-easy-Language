# Bezahl-Bibliothek: Lizenz-Schlüssel und Bezahl-Pakete

Eigene Texte übersetzen ist frei. Die volle Bibliothek schaltet ein Lizenz-Schlüssel frei.
Die App prüft den Schlüssel ohne Internet und ohne Konto.

## Was frei ist und was nicht

- Jedes Werk hat in `werk.json` die Angabe `"zugang": "frei"` oder `"zugang": "lizenz"`. Fehlt sie, ist das Werk frei.
- Ohne Lizenz zeigt ein Werk mit `"lizenz"` nur den ersten Abschnitt als Probe. Inhaltsangabe, Erklärungen und Wörter fehlen dann.
  Die Suche findet von gesperrten Werken nur den Titel.
- Im Basis-Paket sind „Erlkönig“, „Der Zauberlehrling“ und „Grundgesetz: Die Grundrechte“ frei. Die anderen 6 Werke sind Probe.

Wichtig: Das Basis-Paket liegt öffentlich im Repository und steht unter CC BY-SA 4.0. Die Sperre in der App ist dort nur eine Probe-Ansicht.
Neue Bezahl-Texte gehören **nicht** in dieses Repository, sondern in ein privates Repository und in verschlüsselte Pakete.

## Geheime Dateien

Diese Dateien liegen nur bei der Herausgeberin, nie im Repository:

| Datei | Wofür |
| --- | --- |
| `paket-schluessel.privat` | unterschreibt alle Pakete |
| `lizenz-schluessel.privat` | unterschreibt Lizenz-Schlüssel |
| `bibliothek-inhalt.schluessel` | verschlüsselt Bezahl-Pakete; steckt in jedem Lizenz-Schlüssel |

Öffentlich in der App: `kern/schluessel/vertraut.json`, `kern/schluessel/lizenz-oeffentlich.txt`, `kern/schluessel/gesperrt.json`.

## Lizenz-Schlüssel für den Shop erzeugen

```
ls-werkzeug lizenzen --schluessel lizenz-schluessel.privat --inhalt bibliothek-inhalt.schluessel --von 1 --bis 500 > lizenzen-1-500.txt
```

Jede Zeile ist ein Schlüssel (`KD1-…`, etwa 140 Zeichen). Die Liste bekommt der Shop. Er verschickt nach jedem Kauf einen Schlüssel.
Nummern nie doppelt vergeben: Die nächste Liste beginnt bei 501.

## Einen Schlüssel sperren

Taucht ein Schlüssel im Internet auf: seine Nummer in `kern/schluessel/gesperrt.json` eintragen, z. B. `[17]`, und eine neue App-Version bauen.

## Bezahl-Paket bauen

```
ls-werkzeug paket-bauen <ordner> bezahl.lspaket --typ inhalt --name bibliothek-1 --version 1.0.0 --schluessel paket-schluessel.privat
ls-werkzeug paket-verschluesseln bezahl.lspaket bibliothek-1-1.0.0.lspaket --inhalt bibliothek-inhalt.schluessel
```

In den Werken eines Bezahl-Pakets steht `"zugang": "lizenz"`. Das verschlüsselte Paket öffnet die App nur mit gültigem Lizenz-Schlüssel.
Danach prüft sie Signatur und Prüfsummen wie bei jedem Paket.

## Grenzen

Einen perfekten Kopier-Schutz gibt es nicht. Der Code ist offen (MIT). Wer viel Wissen hat, kann den Inhalts-Schlüssel aus einem Lizenz-Schlüssel lesen.
Nach der Installation liegen die Texte entschlüsselt im Daten-Ordner der App. Das Ziel ist: Kopieren ist unbequem, und ein weitergegebener Schlüssel lässt sich sperren.
Vor dem Verkauf sollte ein Anwalt für IT-Recht Lizenz-Text, AGB und Widerruf prüfen.

## Kostenlose Übersetzungen

Ohne Lizenz-Schlüssel kann man **10 eigene Texte** übersetzen (`Kern::FREIE_UEBERSETZUNGEN`).
Gezählt wird jede Übersetzung mit Ergebnis, auch eine abgebrochene, wenn schon ein Teil fertig ist.
Jeder gültige Lizenz-Schlüssel hebt die Grenze auf. Derselbe Schlüssel schaltet auch die Bibliothek frei.

Der Zähler steht in `nutzer.db` (Tabelle `zaehler`) mit einer Prüfsumme.
Wer die Zahl von Hand ändert, zerstört die Prüfsumme. Dann gilt der Zähler als voll.
**Ehrlich gesagt:** Ohne Server lässt sich das nicht sicher machen. Wer `nutzer.db` löscht oder die App mit neuem Datenordner
installiert, fängt wieder bei 10 an. Dabei verliert er aber auch seine eigenen Texte und Einstellungen.
