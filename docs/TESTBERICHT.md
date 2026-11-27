# Testbericht

Stand: 27.11.2026, Version 0.1.0. Alle Tests liefen unter Linux (Debian, 4 CPU-Kerne, 15 GB RAM, keine Grafikkarte).

**Was dieser Bericht nicht ersetzt:** eine Prüfung der Texte durch Fachleute und durch Menschen mit Lernschwierigkeiten sowie Tests mit echten Screenreadern auf Windows und macOS.
Alle Bewertungen der Sprachqualität in diesem Bericht stammen von der KI, die den Prototyp gebaut hat.

## 1. Update-Mechanismus und Datenimport

23 automatische Tests, alle bestanden. Aufruf: `cargo test -p kern`. Die 14 Tests in `kern/tests/pakete.rs` arbeiten jeweils in einem leeren Ordner mit einem frisch erzeugten Schlüssel.

| Geprüft | Ergebnis |
|---|---|
| Gültiges Paket wird importiert, Bücherei und Volltextsuche liefern die Inhalte | bestanden |
| Eine veränderte Datei im Paket (Prüfsumme falsch) | abgelehnt, nichts installiert |
| Paket mit fremdem Schlüssel signiert | abgelehnt |
| Manifest nachträglich geändert, Signatur beschädigt, Datei ist kein ZIP | abgelehnt |
| Zusätzliche Datei, die nicht im Manifest steht | abgelehnt |
| Gültig signiertes Paket mit Pfad `../../ausbruch.txt` | abgelehnt, keine Datei außerhalb geschrieben |
| Paket verlangt eine neuere App-Version | abgelehnt |
| Werk ohne Lizenzangabe | Import abgebrochen, alte Version bleibt aktiv |
| Status „geprüft“ ohne Prüfvermerk | Import abgebrochen |
| Update 1.0.0 → 1.1.0 | neue Texte sichtbar, Update „offen“, alte Version liegt weiter auf der Platte |
| Zweites Update, solange das erste offen ist | abgelehnt |
| Neustart der App bei offenem Update | Zustand bleibt erhalten |
| Rücknahme | alte Texte wieder da, vom Update bleibt nichts liegen |
| Bestätigung | alte Version wird gelöscht, Rücknahme danach nicht mehr möglich |
| Älteres Paket / dieselbe Version noch einmal | abgelehnt / ohne Wirkung |
| Eigener Text und Einstellungen nach Update und Rücknahme | unverändert |
| Eigene Änderung an einem Abschnitt, den das Update auch ändert | Konflikt gemeldet, beide Fassungen sichtbar, Wahl „eigene“ und „neu“ wirken |
| Eigene Änderung an einem Abschnitt, den das Update nicht ändert | bleibt ohne Rückfrage erhalten |
| Reste einer abgebrochenen Installation | beim nächsten Start entfernt |
| Online-Update von einem lokalen Testserver | geladen, geprüft, installiert. Paket mit fremder Signatur auch hier abgelehnt. Server nicht erreichbar: verständliche Meldung |
| Die 2 mitgelieferten Pakete | gültig signiert, beim ersten Start installiert, alle 8 Werke vollständig |

Zusätzlich im Browser durchgespielt (Playwright, echte Oberfläche): Abschnitt ändern, Update-Paket über das Datei-Feld einspielen, Konflikt-Dialog, „Meinen Text behalten“, „Zurück zu den alten Texten“, kaputte Datei, Suche, eigenen Text übersetzen und speichern. Alles lief wie erwartet.
Dabei gefunden und behoben: Ein schneller Seitenwechsel konnte eine frühere, langsamere Antwort über die neue Seite schreiben.

**Nicht getestet:** Stromausfall genau während des Umschaltens (nur der Zustand danach ist nachgestellt), sehr große Pakete, volle Festplatte, der Download echter Releases von GitHub.

## 2. Barrierefreiheit

Automatische Prüfung mit `tests/barrierefreiheit/pruefen.js` (axe-core 4.x und Playwright, Chromium). 49 Prüfungen, alle bestanden.

| Geprüft | Ergebnis |
|---|---|
| axe-core, WCAG 2.2 Stufe A und AA, auf 5 Seiten in 3 Farbschemata | kein Befund |
| Kontrast nach Stufe AAA (mindestens 7:1 für Text) in allen 3 Farbschemata | kein Befund |
| Hinweis-Dialog beim ersten Start: Fokus im Dialog, mit Eingabe-Taste bestätigbar | bestanden |
| Tastatur: Sprung-Link, alle Bedienelemente mit Tab erreichbar, sichtbarer Fokus-Rahmen | bestanden |
| Nach Seitenwechsel: Fokus auf dem Inhalt, Fenstertitel nennt die Seite | bestanden |
| Schrift 300 % bei 1280 und 800 Pixel Breite: kein waagrechtes Scrollen | bestanden |
| Bedienelemente mindestens 24 × 24 Pixel (WCAG 2.5.8) | bestanden, Knöpfe sind mindestens 44 Pixel hoch |
| Überschriften-Ordnung, Sprache, Bereiche (header, nav, main), Ansage-Bereich | bestanden |
| Vorlesen: Satz wird hervorgehoben, Escape beendet, Trennzeichen werden nicht gesprochen | bestanden |

Die erste Prüfung fand 3 echte Barrieren. Sie sind behoben:

1. Im Bereich „Text lesen“ fehlte eine Überschriften-Stufe (h1, dann h3).
2. Bei Schrift 300 % in einem 800 Pixel breiten Fenster ragten Suchfeld und Datei-Feld über den Rand.
3. Bei Schrift 300 % ragten die Karten der Bücherei über den Rand.

**Grenzen dieser Prüfung.** Automatische Werkzeuge finden erfahrungsgemäß nur einen Teil der Barrieren. Offen sind:

- Kein Test mit einem echten Screenreader (NVDA, JAWS, VoiceOver, Orca). Die Auszeichnung ist dafür vorbereitet, aber nicht von einem Menschen gehört worden.
- Die Stimmen von Windows (SAPI) und macOS (`say`) sind angebunden, aber nicht getestet. Unter Linux liest espeak-ng vor. Die Stimme klingt künstlich.
- Kein Test im Kontrastmodus von Windows, kein Test mit Bildschirmlupe oder Spracheingabe.
- Keine Prüfung mit Nutzerinnen und Nutzern. Ob die Oberfläche für die Zielgruppe verständlich ist, kann nur die Zielgruppe sagen.
- Es gibt keine Bilder zu den Texten. Die Regelwerke empfehlen Bilder.

## 3. Tests mit echten Texten

### 3.1 Die 8 Übertragungen in der Bücherei

Regelprüfung: `ls-werkzeug regeln inhalte/klassiker-basis --alle`

| Werk | Sätze | Wörter pro Satz | längster Satz | Verstöße | Hinweise |
|---|---|---|---|---|---|
| Erlkönig | 56 | 5,4 | 10 | 0 | 1 |
| Der Zauberlehrling | 91 | 5,4 | 10 | 0 | 0 |
| Prometheus | 62 | 5,7 | 10 | 0 | 0 |
| Faust, Nacht (Auszug) | 41 | 5,6 | 10 | 0 | 0 |
| Die Bürgschaft | 170 | 5,4 | 10 | 0 | 1 |
| Das Lied von der Glocke (Auszug) | 45 | 5,8 | 10 | 0 | 0 |
| An die Freude (Auszug) | 47 | 5,8 | 11 | 0 | 0 |
| Wilhelm Tell, Rütli-Schwur | 25 | 6,2 | 12 | 0 | 0 |

Die DIN SPEC 33429 nennt 8 bis 10 Wörter als Richtwert für den Durchschnitt. Die Entwürfe liegen darunter.

Die erste Prüfung fand 5 echte Verstöße in den Beigaben (ein Zahlwort, 2 zu lange Sätze, 2 Sätze in einer Zeile, Auslassungspunkte). Sie sind behoben.
Die Prüfung meldete außerdem „Ich habe“ fälschlich als Konjunktiv. Der Fehler lag im Prüfprogramm und ist behoben.

**Bewertung gegen die Regeln, mit Schwächen.** „0 Verstöße“ heißt nur: Die prüfbaren Formregeln sind eingehalten. Diese Schwächen findet kein Programm:

| Schwäche | Beispiel aus den Entwürfen | Warum das ein Problem ist |
|---|---|---|
| Abstrakte Begriffe bleiben schwer | An die Freude: „Freude, du bist wie ein schönes Licht von den Göttern.“ | Ein Vergleich bleibt ein Sprachbild. Die Regeln verlangen, Sprachbilder zu erklären oder zu vermeiden. Hier ist das Bild nur vereinfacht. |
| Erzähl-Ebene ist schwer | An die Freude: „Das Gedicht tut so: Die Freude ist eine Göttin.“ | Dass ein Gedicht „so tut als ob“, ist selbst ein schwieriger Gedanke. Eine Prüfgruppe muss zeigen, ob das verstanden wird. |
| Der Entwurf deutet | Erlkönig: „Der Erlkönig ist ein böser Geist aus alten Geschichten.“ | Das steht nicht im Original. Es ist eine Erklärung des Übersetzers. Sie ist nicht als Erklärung gekennzeichnet. Bei Goethe bleibt offen, ob es den Erlkönig gibt. |
| Wörtliche Rede ohne Anführungszeichen | Prometheus: „Prometheus sagt: Zeus, mach ruhig Wolken an deinem Himmel.“ | Wo die Rede endet, zeigt nur der Zusammenhang. Bei langen Reden (Prometheus, Faust) kann das verwirren. |
| Hintergrundwissen wird vorausgesetzt | Glocke: „Am Anfang steht ein Satz in der Sprache Latein.“ | Was Latein ist, wird nicht erklärt. |
| Präteritum | Beigaben: „erschienen“, „fanden“ | Die DIN SPEC empfiehlt Perfekt. 2 Stellen stehen noch im Präteritum (als Hinweis gemeldet). |
| Passiv | Bürgschaft: „Dann wird der Mann ans Kreuz geschlagen.“ | Wer es tut, fehlt. Als Hinweis gemeldet, noch nicht geändert. |
| Die Form geht verloren | alle Gedichte | Reim, Rhythmus und Klang fehlen in der Übertragung ganz. Der Bereich „Was ist besonders?“ beschreibt sie nur. Das Vorlesen des Originals gleicht das teilweise aus. |
| Länge | Die Bürgschaft: 170 Sätze | Für geübte Leser der Zielgruppe machbar, für andere zu lang. Es fehlen Zwischenüberschriften und Bilder. |
| Lange Wörter | „Fürstenbrüder“ (Beigabe) | Nicht gegliedert. |

**Gesamturteil:** Die Entwürfe sind eine brauchbare Arbeitsgrundlage für eine Redaktion. Sie sind **keine geprüfte Leichte Sprache**. Die App kennzeichnet sie deshalb als „Vom Computer geschrieben“.

### 3.2 Lokale Modelle im Vergleich

3 Modelle, jeweils Q4_K_M, über llama.cpp, 4 Fäden, ohne Grafikkarte. 5 Testtexte aus `tests/texte/` (zusammen 237 Wörter, 6 Stücke): 2 Gedicht-Anfänge (Erlkönig, Bürgschaft), 2 Prosa-Stellen (Werther, Sterntaler), 1 Behördentext.
Dieselben Prompts für alle Modelle. Die vollständigen Ausgaben liegen als JSON vor (im Projekt unter `modellvergleich/`).

| | Qwen3.5 4B | Ministral 3 3B | Phi-4 mini |
|---|---|---|---|
| Lizenz | Apache-2.0 | Apache-2.0 | MIT |
| Dateigröße | 2,7 GB | 2,1 GB | 2,5 GB |
| Arbeitsspeicher etwa | 4,5 GB | 3,5 GB | 4 GB |
| Modell laden (zweiter Start) | 2 bis 3 s | 2 s | 2 bis 3 s |
| Zeit für alle 5 Texte | 260 s | 122 s | 234 s |
| Zeit pro Stück | 18 bis 71 s | 10 bis 36 s | 16 bis 99 s |
| Regelverstöße nach Prüfprogramm | 3 | 1 | 16 |
| Wörter pro Satz | 5,8 bis 10,2 | 4,8 bis 6,4 | 5,8 bis 9,3 |
| Stücke mit groben Inhaltsfehlern (eigene Bewertung) | 2 von 6 | 3 von 6 | 4 von 6 |
| Bleibt bei der Aufgabe | ja | meist, baut aber Listen und Leerzeilen | nein, schreibt bei 1 Text eigene Erklär-Abschnitte |

Die Zeiten gelten für die Testmaschine. Auf einem älteren Laptop mit 8 GB RAM ist mit dem Doppelten bis Dreifachen zu rechnen. Das ist nicht gemessen.

**Empfehlung: Qwen3.5 4B** als Standard. Es hält die Regeln ähnlich gut ein wie Ministral, macht weniger Inhaltsfehler und bleibt am engsten am Original. **Ministral 3 3B** ist die Wahl für schwache Rechner: halbe Zeit, kleinste Datei, kürzeste Sätze, aber mehr Verwechslungen. **Phi-4 mini** ist für diese Aufgabe nicht geeignet.

Die Stichprobe ist klein (5 Texte, 1 Lauf mit Zufall). Sie zeigt Tendenzen, keine gesicherten Rangfolgen.

### 3.3 Beispiele mit Schwächen

**Beispiel 1: Erfundener Inhalt (Qwen3.5 4B, Erlkönig, Strophe 2)**

> Original: Mein Sohn, was birgst du so bang dein Gesicht? – / Siehst, Vater, du den Erlkönig nicht? / Den Erlenkönig mit Kron’ und Schweif? – / Mein Sohn, es ist ein Nebelstreif. –

> Modell: Der Vater fragt: Siehst du den Erlen·könig nicht? / Der Vater zeigt einen Baum mit einer Krone. / Der Vater zeigt einen Baum mit einem Schwanz. / Der Vater sagt: Es ist nur ein Nebel·zug.

Fehler: Die Frage des Sohnes wird dem Vater zugeschrieben. Aus „Erlenkönig mit Kron’ und Schweif“ wird ein Baum mit Schwanz. Das ist frei erfunden. Die Regelprüfung meldet **0 Verstöße**.
Zum Vergleich der Entwurf in der Bücherei: „Der Sohn sagt: Vater, siehst du den Erl·könig? Der Erl·könig hat eine Krone und einen langen Umhang.“

**Beispiel 2: Sprachbild wörtlich genommen (Qwen3.5 4B, Werther)**

> Original: Bester Freund, was ist das Herz des Menschen!

> Modell: Der Mann sagt: Das Herz ist das wichtigste Organ im Körper.

Fehler: Gemeint ist das Gefühl, nicht das Organ. Außerdem macht das Modell aus dem Brief in der Ich-Form einen Bericht über „den Mann“ und benutzt 2 dass-Sätze (als Verstoß gemeldet).

**Beispiel 3: Sprecher vertauscht (Ministral 3 3B, Erlkönig und Werther)**

> Modell: Der Sohn sagt zum Vater: Es ist nur ein Wolken·stück.

> Modell: Mein bester Freund sagt: Ich bin froh.

Fehler: Den Satz vom Nebel sagt der Vater. Im Werther spricht nur der Briefschreiber. Wer spricht, ist in Leichter Sprache besonders wichtig. Genau hier irren sich alle 3 Modelle.

**Beispiel 4: Das Modell verlässt die Aufgabe (Phi-4 mini, Behördentext)**

> Modell: Papiere sind z.B. / Einkommensscheine. / […] Erklärung des schwierigen Wortes/der Redewendung: Unterbegriff: Unterbegriff ist eine Phrase, die einen Teil eines Ganzen beschreibt […] Es ist wie ein Putz, der besagt, dass etwas nur passieren kann, wenn etwas anderes passiert.

Fehler: Abkürzung, erfundenes Wort „Einkommensscheine“, danach lange Erklärungen in schwerer Sprache mit einem sinnlosen Vergleich. Die Regelprüfung meldet hier 14 Verstöße. Der zweite Versuch hat es nicht verbessert.

**Beispiel 5: Bedingung bleibt ein Nebensatz (alle Modelle, Behördentext)**

> Qwen: Wenn sie die Papiere nicht bringt, bekommt sie kein Geld.

Fehler: Wenn-Sätze sind in Leichter Sprache zu vermeiden. Kein Modell hat die Bedingung in 2 Hauptsätze aufgelöst, auch nicht im zweiten Versuch. Richtig wäre zum Beispiel: „Vielleicht bringen Sie die Papiere nicht. Dann bekommen Sie kein Geld.“
Dazu kommt bei Qwen ein Sinnfehler: „Das Schreiben ist angekommen. Die Frist beginnt jetzt.“ ist richtig gemeint, aber das Modell spricht die Leserin einmal mit „Sie“ an und meint dann mit „sie“ die Antragstellerin.

**Beispiel 6: Etwas hinzugefügt (Qwen3.5 4B, Sterntaler, Lauf in der Oberfläche)**

> Modell: Das Mädchen war sehr arm. / Das Mädchen hatte kein Geld.

„Kein Geld“ steht nicht im Original. Das ist hier harmlos, zeigt aber die Neigung der Modelle, Lücken zu füllen. Die Vorgabe aus der Wörter-Liste (Kämmerchen → Zimmer) hat das Modell eingehalten.

**Was gut funktioniert:** einfache erzählende Prosa (Sterntaler bei Qwen und Ministral), kurze Sätze, Wiederholung des Hauptworts statt Pronomen, Zahlen als Ziffern, die Vorgaben aus der Wörter-Liste.

### 3.4 Folgerungen für die App

1. Die Regelprüfung findet Formfehler zuverlässig. **Inhaltsfehler findet sie nicht.** Beispiel 1 hat 0 Verstöße und ist falsch. Die App sagt das deshalb ausdrücklich im Ergebnis („Das Programm weiß nicht: Stimmt der Inhalt?“).
2. Ohne menschliche Nachbearbeitung ist kein Ergebnis der lokalen Modelle verwendbar. Das deckt sich mit den Fachquellen in [QUELLEN.md](QUELLEN.md). Die App setzt jeden Entwurf auf „Vom Computer geschrieben“ und zeigt Original und Übersetzung zum Vergleich.
3. Gedichte sind für kleine Modelle deutlich schwerer als Prosa. Für die Bücherei sind redaktionell erstellte Übertragungen nötig. Das lokale Modell ist ein Hilfsmittel für eigene Texte.
4. Der zweite Versuch mit den Fundstellen der Regelprüfung hat in 3 von 18 Stücken etwas verbessert. Wenn-Sätze löst er nicht auf.

## 4. Offene Punkte

| Punkt | Bedeutung |
|---|---|
| Übertragungen durch Fachleute nachbearbeiten und durch eine Prüfgruppe prüfen lassen | Voraussetzung, um die Texte „Leichte Sprache“ nennen zu dürfen |
| Build und Test unter Windows und macOS | Zielplattformen des Projekts, bisher nur vorbereitet |
| Test mit Screenreadern und mit Menschen aus der Zielgruppe | automatische Prüfung reicht nicht |
| `llama-server` mit ausliefern und je System paketieren | derzeit von Hand einzurichten |
| Bilder zu den Texten | von den Regelwerken empfohlen |
| Bessere Stimmen (zum Beispiel Piper) | espeak-ng klingt künstlich |
| Abbruch beim Übersetzen wirkt erst nach dem laufenden Stück | bis zu etwa 1 Minute Wartezeit |
| Auswahl der Oberflächen-Sprache, Meldungen des Kerns übersetzbar machen | Mehrsprachigkeit ist vorbereitet, aber nur Deutsch vorhanden |
| Android | im Konzept für später vorgesehen |
| Größere Auswertung der Modelle mit mehr Texten und festen Zufallswerten | die Stichprobe ist klein |
