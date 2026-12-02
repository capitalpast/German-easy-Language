#!/usr/bin/env bash
# Holt llama-server für Windows (CPU, x64) aus den Releases von llama.cpp und legt es nach app/src-tauri/ressourcen/bin.
# Braucht das Programm gh und die Umgebungsvariable GH_TOKEN. Aufruf: werkzeuge/llama-holen.sh
# Mit LLAMA_TAG (z. B. LLAMA_TAG=b12774) nimmt das Skript genau diese Fassung. So baut jeder Lauf mit derselben,
# geprüften Fassung von llama-server. Ohne LLAMA_TAG nimmt es die neueste.
set -euo pipefail
REPO=ggml-org/llama.cpp
ZIEL=app/src-tauri/ressourcen/bin
TMP=llama-tmp
mkdir -p "$TMP" "$ZIEL"

waehle() { gh release view "$1" --repo "$REPO" --json assets -q '.assets[].name' 2>/dev/null | grep -i 'win' | grep -i 'cpu' | grep -i 'x64' | grep -i '\.zip$' | head -1 || true; }

# Kandidaten: zuerst der Tag aus nightly-tag.txt im neuesten Release, dann die letzten Releases der Reihe nach.
# Mit LLAMA_TAG nur dieser eine Tag.
KANDIDATEN=""
if [ -n "${LLAMA_TAG:-}" ]; then
  KANDIDATEN="$LLAMA_TAG"
  echo "Feste Fassung: $LLAMA_TAG"
elif gh release download --repo "$REPO" --pattern 'nightly-tag.txt' --dir "$TMP" --clobber 2>/dev/null; then
  KANDIDATEN="$(tr -d '\r\n ' < "$TMP/nightly-tag.txt")"
  echo "nightly-tag.txt nennt: $KANDIDATEN"
fi
if [ -z "${LLAMA_TAG:-}" ]; then
  KANDIDATEN="$KANDIDATEN $(gh release list --repo "$REPO" --limit 30 --json tagName -q '.[].tagName' | tr '\r\n' '  ')"
fi

for TAG in $KANDIDATEN; do
  DATEI="$(waehle "$TAG")"
  if [ -n "$DATEI" ]; then
    echo "Nehme $DATEI aus Release $TAG"
    gh release download "$TAG" --repo "$REPO" --pattern "$DATEI" --dir "$TMP" --clobber
    (cd "$TMP" && 7z x -y "$DATEI" > /dev/null)
    find "$TMP" -name 'llama-server.exe' -exec cp {} "$ZIEL/" \;
    find "$TMP" -name '*.dll' -exec cp {} "$ZIEL/" \;
    echo "$TAG" > "$ZIEL/llama-version.txt"
    ls -la "$ZIEL"
    test -f "$ZIEL/llama-server.exe"
    exit 0
  fi
done
echo "Kein passendes Windows-Paket von llama.cpp gefunden. Geprüfte Releases: $KANDIDATEN" >&2
gh release list --repo "$REPO" --limit 10 >&2 || true
exit 1
