#!/usr/bin/env python3
"""Prüfkorpus für die Live-Übersetzung: übersetzen und bewerten.

Der Korpus stammt aus dem Prüfbericht Leichte Sprache vom 3.12.2026 (tests/pruefkorpus/).
Zu jedem Text gibt es Fallen (kritische Fehler aus dem Bericht) und Pflicht-Stellen. Das Programm zählt,
wie viele davon eine Übersetzung trifft. Es ersetzt keine Prüfung durch Menschen.

Übersetzen (braucht llama-server und die Modell-Datei, dauert auf 4 Kernen etwa 45 Minuten):
  python3 werkzeuge/pruefkorpus.py laufen --ziel /tmp/korpus --gguf Qwen3.5-4B-Q4_K_M.gguf --server /pfad/llama-server [--nur erlkoenig,nachtlied2]

Bewerten (eine oder zwei Mappen mit Ergebnissen von „ls-werkzeug uebersetzen“):
  python3 werkzeuge/pruefkorpus.py bewerten /tmp/korpus [--vorher /pfad/alte-laeufe] [--markdown bericht.md]

Mehrere Läufe zum selben Text heißen name_a.json, name_b.json und so weiter.
"""
import argparse, glob, json, os, re, subprocess, sys, time

WURZEL = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KORPUS = os.path.join(WURZEL, "tests", "pruefkorpus")
# Dateinamen der Läufe im Prüfbericht, die anders heißen als die Texte.
ANDERE_NAMEN = {"erlkoenig_unvollst": "erlkoenig_unvollstaendig", "erfunden_gedicht": "erfunden_titel_gedicht", "erfunden_prosa": "erfunden_titel"}


def erwartungen():
    with open(os.path.join(KORPUS, "erwartungen.json"), encoding="utf-8") as f:
        return json.load(f)["texte"]


def laufen(a):
    e = erwartungen()
    namen = a.nur.split(",") if a.nur else list(e)
    os.makedirs(a.ziel, exist_ok=True)
    werkzeug = a.werkzeug or os.path.join(WURZEL, "target", "release", "ls-werkzeug")
    for n in namen:
        start = time.time()
        print(f"{n} ({e[n]['art']}) …", end=" ", flush=True)
        with open(os.path.join(a.ziel, n + ".json"), "w", encoding="utf-8") as aus:
            r = subprocess.run([werkzeug, "uebersetzen", "--modell-ordner", os.path.join(WURZEL, "inhalte", "modell-basis"), "--modell", a.modell,
                                "--gguf", a.gguf, "--server", a.server, "--faeden", str(a.faeden), "--art", e[n]["art"], os.path.join(KORPUS, "texte", n + ".txt")],
                               stdout=aus, stderr=subprocess.DEVNULL)
        print("fertig" if r.returncode == 0 else f"Fehler {r.returncode}", f"{time.time() - start:.0f} s", flush=True)


def stuecke(lauf):
    a = lauf.get("auftrag", lauf)
    return [s.get("leicht", "") for s in a.get("stuecke", [])], a


def bewerte_lauf(name, lauf, e):
    teile, auftrag = stuecke(lauf)
    ganz = "\n\n".join(teile)
    funde = []
    for f in e.get("fallen", []):
        orte = [teile[f["teil"] - 1]] if f.get("teil") and f["teil"] <= len(teile) else [ganz]
        if any(re.search(f["muster"], o) for o in orte):
            funde.append("Falle: " + f["fehler"])
    for p in e.get("pflicht", []):
        if p.get("anteil"):
            anteil = sum(1 for t in teile if re.search(p["muster"], t)) / max(1, len(teile))
            if anteil < p["anteil"]:
                funde.append(f"Pflicht ({anteil:.0%}): " + p["fehler"])
            continue
        orte = [teile[p["teil"] - 1]] if p.get("teil") and p["teil"] <= len(teile) else [ganz]
        if not any(re.search(p["muster"], o) for o in orte):
            funde.append("Pflicht: " + p["fehler"])
    if e.get("warnung") and e["warnung"] not in auftrag.get("warnungen", []):
        funde.append("Warnung fehlt: " + e["warnung"])
    sekunden = sum(s.get("sekunden", 0) for s in auftrag.get("stuecke", []))
    hinweise = sum(len(s.get("hinweise", [])) for s in auftrag.get("stuecke", []))
    return {"funde": funde, "sekunden": sekunden, "hinweise": hinweise, "text": ganz}


def lies_mappe(mappe, e):
    """Ordnet die JSON-Dateien einer Mappe den Texten zu: name.json, name_a.json, …"""
    laeufe = {}
    for pfad in sorted(glob.glob(os.path.join(mappe, "*.json"))):
        stamm = os.path.splitext(os.path.basename(pfad))[0]
        name = ANDERE_NAMEN.get(stamm) or (stamm if stamm in e else None)
        if not name:
            passend = [n for n in e if stamm.startswith(n + "_") and len(stamm) - len(n) <= 2]
            name = max(passend, key=len) if passend else None
        if not name:
            continue
        try:
            with open(pfad, encoding="utf-8") as f:
                laeufe.setdefault(name, []).append(json.load(f))
        except (json.JSONDecodeError, OSError):
            print(f"Übersprungen (kein Ergebnis): {pfad}", file=sys.stderr)
    return laeufe


def bewerten(a):
    e = erwartungen()
    nachher = lies_mappe(a.mappe, e)
    vorher = lies_mappe(a.vorher, e) if a.vorher else {}
    zeilen = ["| Text | Befund im Bericht | " + ("Vorher: Läufe, Treffer | " if vorher else "") + "Nachher: Läufe, Treffer | Zeit " + ("vorher → nachher" if vorher else "") + " |",
              "|---|---|" + ("---|" if vorher else "") + "---|---|"]
    summe_v = summe_n = 0
    details = []
    for name, ew in e.items():
        if name not in nachher and name not in vorher:
            continue
        bv = [bewerte_lauf(name, l, ew) for l in vorher.get(name, [])]
        bn = [bewerte_lauf(name, l, ew) for l in nachher.get(name, [])]
        fv = sum(len(b["funde"]) for b in bv); fn = sum(len(b["funde"]) for b in bn)
        summe_v += fv / max(1, len(bv)) if bv else 0
        summe_n += fn / max(1, len(bn)) if bn else 0
        zeit = lambda bs: f"{sum(b['sekunden'] for b in bs) / len(bs):.0f} s" if bs else "–"
        treffer = lambda bs, f: f"{len(bs)}, {f / len(bs):.1g}".replace(".0", "") if bs else "–"
        zeilen.append(f"| {ew['titel']} | {ew['befund']} | " + (f"{treffer(bv, fv)} | " if vorher else "") + f"{treffer(bn, fn)} | "
                      + (f"{zeit(bv)} → {zeit(bn)}" if vorher else zeit(bn)) + " |")
        for art, bs in (("vorher", bv), ("nachher", bn)):
            for i, b in enumerate(bs):
                for f in b["funde"]:
                    details.append(f"- {ew['titel']}, {art}, Lauf {i + 1}: {f}")
    zeilen.append(f"| **Summe (Treffer je Lauf)** | | " + (f"**{summe_v:.1f}** | " if vorher else "") + f"**{summe_n:.1f}** | |")
    text = "\n".join(zeilen) + "\n\nGetroffene Fallen und fehlende Pflicht-Stellen:\n\n" + ("\n".join(details) or "- keine")
    print(text)
    if a.markdown:
        with open(a.markdown, "w", encoding="utf-8") as f:
            f.write(text + "\n")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    u = p.add_subparsers(dest="befehl", required=True)
    l = u.add_parser("laufen"); l.add_argument("--ziel", required=True); l.add_argument("--gguf", required=True); l.add_argument("--server", required=True)
    l.add_argument("--modell", default="qwen3.5-4b"); l.add_argument("--faeden", type=int, default=4); l.add_argument("--nur"); l.add_argument("--werkzeug")
    b = u.add_parser("bewerten"); b.add_argument("mappe"); b.add_argument("--vorher"); b.add_argument("--markdown")
    a = p.parse_args()
    laufen(a) if a.befehl == "laufen" else bewerten(a)
