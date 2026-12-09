#!/bin/sh
# Dağıtım paketi (macOS): sürüm derlemesi, yerel motor içinde; çıktı .app ve .dmg.
#
# İmza: APPLE_SIGNING_IDENTITY="Developer ID Application: …" verilirse onunla imzalanır;
# APPLE_ID, APPLE_PASSWORD (uygulamaya özel parola) ve APPLE_TEAM_ID da verilirse Tauri
# notarize eder. Verilmezse geçici imza ("-"): indiren kişi ilk açılışta Gatekeeper
# uyarısını Sistem Ayarları > Gizlilik ve Güvenlik > "Yine de Aç" ile geçer (docs/DAGITIM.md).
# "KIPic Yerel" sertifikası burada kullanılmaz: yalnız bu Mac'te geçerli.
#
# Kullanım: sh scripts/dagit.sh [x86_64-apple-darwin | aarch64-apple-darwin]
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PWD/node_modules/.bin:$PATH"
TARGET="${1:-$(rustc -vV | sed -n 's/^host: //p')}"
BIN="src-tauri/binaries/sd-server-$TARGET"
case "$TARGET" in
  x86_64-apple-darwin) [ -s "$BIN" ] || sh scripts/motor-derle.sh ;;
  aarch64-apple-darwin) [ -s "$BIN" ] || sh scripts/motor-indir.sh ;;
  *) echo "Bu betik yalnız macOS paketi yapar ($TARGET). Windows: docs/DAGITIM.md" >&2; exit 1 ;;
esac
[ -n "$APPLE_SIGNING_IDENTITY" ] || export APPLE_SIGNING_IDENTITY="-"
tauri build --target "$TARGET" --bundles app --config src-tauri/dagitim-macos.json
OUT="src-tauri/target/$TARGET/release/bundle"
codesign --verify --deep --strict "$OUT/macos/KIPic.app"
# .dmg: tasarımlı sürükle-bırak penceresi, Finder izni gerekmez (scripts/dmg.sh).
VERSION=$(sed -n 's/.*"version": "\(.*\)".*/\1/p' src-tauri/tauri.conf.json | head -1)
case "$TARGET" in x86_64-*) ARCH=x64 ;; aarch64-*) ARCH=aarch64 ;; esac
sh scripts/dmg.sh "$OUT/macos/KIPic.app" "$OUT/dmg/KIPic_${VERSION}_${ARCH}.dmg"
