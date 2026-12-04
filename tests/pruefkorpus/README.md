# Prüfkorpus für die Live-Übersetzung

Die Texte und Erwartungen stammen aus dem **Prüfbericht Leichte Sprache vom 3.12.2026** (Teil 2, Testkorpus).
`erwartungen.json` nennt zu jedem Text die kritischen Fehler, die der Bericht bei der Live-Übersetzung gefunden hat (Fallen),
und Stellen, die in einer richtigen Übersetzung stehen müssen (Pflicht). Bewerten und Laufen: `werkzeuge/pruefkorpus.py`, siehe [docs/ENTWICKLUNG.md](../../docs/ENTWICKLUNG.md#übersetzen-in-4-schritten).

| Datei | Werk | Quelle des Originals |
|---|---|---|
| `erlkoenig.txt` | Goethe, „Erlkönig“ | wie im Paket `klassiker-basis` |
| `erlkoenig_unvollstaendig.txt` | Erlkönig, Strophe 7 und 8 ohne die letzte Zeile (Stress-Test) | wie oben, gekürzt |
| `buergschaft.txt` | Schiller, „Die Bürgschaft“ | Wikisource, Musen-Almanach für das Jahr 1799 |
| `nachtlied1.txt`, `nachtlied2.txt` | Goethe, „Wandrers Nachtlied“ und „Ein Gleiches“ | Wikisource, Ausgabe letzter Hand 1827 |
| `nachtlied2_langes_s.txt` | „Ein Gleiches“ mit langem ſ (Stress-Test) | wie oben, mit alter Schrift |
| `faust_bibel.txt`, `faust_pudel.txt`, `faust_gretchen.txt` | Goethe, „Faust I“: Studierzimmer, Marthens Garten | Wikisource, Erstdruck Cotta 1808 |
| `raeuber_franz.txt` | Schiller, „Die Räuber“, I. Akt, 1. Szene, Monolog Franz | Wikisource, Erstdruck 1781 |
| `glocke_feuer.txt` | Schiller, „Das Lied von der Glocke“, Feuersbrunst | Wikisource, Musen-Almanach für das Jahr 1800 |
| `werther_4mai.txt` | Goethe, „Die Leiden des jungen Werther“, Brief vom 4. Mai 1771 (Anfang) | `tests/texte/prosa-werther.txt` |
| `erfunden_titel.txt`, `erfunden_titel_gedicht.txt` | erfundene Titel (Stress-Test: Erfindet das Programm ein Werk?) | – |

Die Originale sind gemeinfrei. Die Wikisource-Abschriften stehen unter CC BY-SA 4.0.
Der Schluss vom Werther aus dem Bericht ist nicht dabei: Sein Wortlaut war nicht gegen eine Ausgabe geprüft.
