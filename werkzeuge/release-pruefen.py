#!/usr/bin/env python3
"""Smoke-Test nach dem Veröffentlichen: Ist das, was Käufer und die App aus dem Internet holen, in Ordnung?

Prüft ohne Zugriff auf geheime Dateien:
  1. latest.json im Release „app-neueste“: Version, Link und Signatur des Windows-Installers.
     Die Signatur wird mit dem öffentlichen Update-Schlüssel aus app/src-tauri/tauri.conf.json geprüft,
     genau wie es die App beim Update tut. Passt sie nicht, bekommt niemand das Update.
  2. Die Teile des Sprach-Modells im Release „modell-…“: zusammen so groß wie in modelle.json angegeben.

Optional mit --lizenzen <ordner>: Prüft die Lizenz-Schlüssel-Listen für den Shop (lizenz-schluessel-nr-*.txt)
gegen den öffentlichen Lizenz-Schlüssel der App. Die Schlüssel selbst werden nie ausgegeben, nur Zahlen.

Braucht Python 3 und das Paket „cryptography“ (pip install cryptography).
Aufruf im Hauptordner des Repositorys:  python3 werkzeuge/release-pruefen.py [--lizenzen <ordner>]
"""
import base64, glob, hashlib, json, os, sys, urllib.request

REPO = "capitalpast/German-easy-Language"
BASIS = f"https://github.com/{REPO}/releases/download"
fehler = 0


def melde(ok, text):
    global fehler
    print(("  ok      " if ok else "  FEHLER  ") + text)
    if not ok:
        fehler += 1


def laden(url, groesse_nur=False):
    """Lädt eine Datei. Mit groesse_nur nur das erste Byte; die Größe steht dann in Content-Range.
    (HEAD geht bei Release-Dateien nicht: GitHub leitet auf eine Adresse weiter, die nur GET erlaubt.)"""
    kopf = {"User-Agent": "release-pruefen"}
    if groesse_nur:
        kopf["Range"] = "bytes=0-0"
    with urllib.request.urlopen(urllib.request.Request(url, headers=kopf), timeout=120) as antwort:
        if not groesse_nur:
            return antwort.read()
        bereich = antwort.headers.get("Content-Range", "")
        return int(bereich.rsplit("/", 1)[1]) if "/" in bereich else int(antwort.headers.get("Content-Length", "0"))


def ed25519(oeffentlich_roh):
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    return Ed25519PublicKey.from_public_bytes(oeffentlich_roh)


def update_pruefen():
    print("Update für die App (Release app-neueste)")
    conf = json.load(open("app/src-tauri/tauri.conf.json", encoding="utf-8"))
    pk = base64.b64decode(base64.b64decode(conf["plugins"]["updater"]["pubkey"]).decode().splitlines()[1])
    schluessel_id, pub = pk[2:10], ed25519(pk[10:])
    latest = json.loads(laden(f"{BASIS}/app-neueste/latest.json"))
    fenster = latest["platforms"]["windows-x86_64"]
    print(f"          Version {latest['version']} vom {latest['pub_date']}")
    melde(fenster["url"].endswith("/app-neueste/Deutsch-Direkt-Klassik-Setup-Windows.exe"), "Link in latest.json zeigt auf Deutsch-Direkt-Klassik-Setup-Windows.exe")
    installer = laden(fenster["url"])
    melde(len(installer) > 10_000_000, f"Installer geladen ({len(installer) / 1e6:.1f} MB)")
    # Die alten Namen bleiben für alte Links (z. B. Digistore24). Dort muss dieselbe Datei liegen.
    for alter_name in ("Deutsch-Direkt-Setup-Windows.exe", "Deutsch-Klassik-Setup-Windows.exe"):
        alt = laden(f"{BASIS}/app-neueste/{alter_name}", groesse_nur=True)
        melde(alt == len(installer), f"Alter Link {alter_name} liefert dieselbe Datei")
    zeilen = base64.b64decode(fenster["signature"]).decode().splitlines()
    sig = base64.b64decode(zeilen[1])
    melde(sig[2:10] == schluessel_id, "Signatur stammt vom Update-Schlüssel der App")
    try:
        nachricht = hashlib.blake2b(installer, digest_size=64).digest() if sig[:2] == b"ED" else installer
        pub.verify(sig[10:], nachricht)
        pub.verify(base64.b64decode(zeilen[3]), sig[10:] + zeilen[2].split(": ", 1)[1].encode())
        melde(True, "Signatur des Installers ist gültig")
    except Exception as e:
        melde(False, f"Signatur des Installers ist ungültig ({e})")


def modell_pruefen():
    print("Sprach-Modell in Teilen")
    modelle = json.load(open("inhalte/modell-basis/modelle.json", encoding="utf-8"))
    m = next(x for x in modelle if x.get("empfohlen"))
    name = m["datei"][: -len(".gguf")]
    url = lambda n, gesamt: f"{BASIS}/modell-{m['id']}/{name}.teil-{n}-von-{gesamt}.gguf"
    gesamt = None
    for g in range(2, 10):  # Wie viele Teile? Der erste Teil verrät es im Namen.
        try:
            laden(url(1, g), groesse_nur=True)
            gesamt = g
            break
        except Exception:
            continue
    melde(gesamt is not None, f"Teile im Release modell-{m['id']} gefunden ({gesamt or 0})")
    if gesamt:
        summe = sum(laden(url(n, gesamt), groesse_nur=True) for n in range(1, gesamt + 1))
        melde(summe == m["groesse"], f"Teile zusammen {summe} Bytes, erwartet {m['groesse']}")


def lizenzen_pruefen(ordner):
    print("Lizenz-Schlüssel für den Shop")
    pub = ed25519(base64.b64decode(open("kern/schluessel/lizenz-oeffentlich.txt").read().strip()))
    gesperrt = set(json.load(open("kern/schluessel/gesperrt.json")))
    nummern, kaputt = [], 0
    for datei in sorted(glob.glob(os.path.join(ordner, "lizenz-schluessel-nr-*.txt"))):
        for zeile in open(datei, encoding="utf-8"):
            z = "".join(zeile.split())
            if not z:
                continue
            try:
                assert z.startswith("KD1-")
                roh = base64.urlsafe_b64decode(z[4:] + "=" * (-len(z[4:]) % 4))
                assert len(roh) == 38 + 64 and roh[0] == 1 and roh[5] & 1
                pub.verify(roh[38:], roh[:38])
                nummern.append(int.from_bytes(roh[1:5], "big"))
            except Exception:
                kaputt += 1
    melde(len(nummern) > 0 and kaputt == 0, f"{len(nummern)} Schlüssel gültig, {kaputt} ungültig")
    melde(len(nummern) == len(set(nummern)), "Keine Nummer doppelt")
    melde(not (gesperrt & set(nummern)), "Kein gesperrter Schlüssel in den Listen")


if __name__ == "__main__":
    update_pruefen()
    modell_pruefen()
    if "--lizenzen" in sys.argv:
        lizenzen_pruefen(sys.argv[sys.argv.index("--lizenzen") + 1])
    print("\nAlles in Ordnung." if not fehler else f"\n{fehler} Fehler.")
    sys.exit(1 if fehler else 0)
