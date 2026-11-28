#!/usr/bin/env bash
# Holt das Programm Piper für Windows (x64) und legt es nach app/src-tauri/ressourcen/bin/piper.
# Mit Piper liest die App mit natürlichen Stimmen vor, ohne Internet. Die Stimmen selbst lädt man in der App.
# Die Datei hat eine feste Prüf-Summe. Aufruf: werkzeuge/piper-holen.sh
set -euo pipefail
URL=https://github.com/rhasspy/piper/releases/download/2023.11.14-2/piper_windows_amd64.zip
SHA=f3c58906402b24f3a96d92145f58acba6d86c9b5db896d207f78dc80811efcea
ZIEL=app/src-tauri/ressourcen/bin
TMP=piper-tmp
rm -rf "$TMP" "$ZIEL/piper"
mkdir -p "$TMP" "$ZIEL"
curl -fsSL --retry 4 -o "$TMP/piper.zip" "$URL"
echo "$SHA  $TMP/piper.zip" | sha256sum -c -
(cd "$TMP" && 7z x -y piper.zip > /dev/null)
mv "$TMP/piper" "$ZIEL/piper"
# Nicht gebraucht: Modell nur für Arabisch, Dateien zum Bauen.
rm -rf "$ZIEL/piper/libtashkeel_model.ort" "$ZIEL/piper/pkgconfig"
test -f "$ZIEL/piper/piper.exe"
test -d "$ZIEL/piper/espeak-ng-data"
du -sh "$ZIEL/piper"
