#!/bin/sh
# Sürükle-bırak penceresi tasarlanmış .dmg (Finder/AppleScript izni gerekmez).
# Kullanım: sh scripts/dmg.sh <KIPic.app> <çıktı.dmg>
# Araçlar (dmgbuild, Pillow) ilk seferde .dmg-araclar/ altına kurulur.
set -e
cd "$(dirname "$0")/.."
APP="$1"; OUT="$2"
[ -d "$APP" ] && [ -n "$OUT" ] || { echo "Kullanım: sh scripts/dmg.sh <KIPic.app> <çıktı.dmg>" >&2; exit 1; }
VENV=.dmg-araclar/venv
if [ ! -x "$VENV/bin/dmgbuild" ]; then
  python3 -m venv "$VENV"
  "$VENV/bin/pip" install -q dmgbuild pillow
fi
WORK=.dmg-araclar/out
mkdir -p "$WORK"
"$VENV/bin/python" scripts/dmg-arkaplan.py "$WORK"
# 1x + 2x tek TIFF: retina ekranda keskin.
tiffutil -cathidpicheck "$WORK/arkaplan.png" "$WORK/arkaplan@2x.png" -out "$WORK/arkaplan.tiff" 2>/dev/null
mkdir -p "$(dirname "$OUT")"
rm -f "$OUT"
KIPIC_APP="$APP" KIPIC_BG="$WORK/arkaplan.tiff" KIPIC_ICON="src-tauri/icons/icon.icns" \
  "$VENV/bin/dmgbuild" -s scripts/dmg-ayar.py KIPic "$OUT"
# Developer ID varsa dmg de imzalanır. Kendinden imzalı sürüm sertifikasının DMG imzası bir şey
# kazandırmaz (Gatekeeper tanımaz) ve CI'da Tauri'nin geçici anahtar zinciri bu noktada silinmiştir.
if [ "${APPLE_SIGNING_IDENTITY#Developer ID}" != "$APPLE_SIGNING_IDENTITY" ]; then
  codesign --force --sign "$APPLE_SIGNING_IDENTITY" "$OUT"
fi
ls -lh "$OUT"
