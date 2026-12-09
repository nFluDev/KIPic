#!/bin/sh
# Dağıtım paketi (macOS): sürüm derlemesi, yerel motor içinde; çıktı .app ve .dmg (ve
# güncelleme anahtarı varsa güncelleme paketi + latest.json).
#
# İmza (ilk bulunan):
#   1. APPLE_SIGNING_IDENTITY="Developer ID Application: …" (+ APPLE_ID, APPLE_PASSWORD,
#      APPLE_TEAM_ID ile notarize). Gatekeeper uyarısı çıkmaz.
#   2. KIPIC_CERT_P12 (base64) + KIPIC_CERT_PASSWORD: "KIPic Release" sürüm sertifikası
#      (CI sırrı; scripts/surum-sertifika.sh). Tauri geçici bir anahtar zincirine aktarır.
#   3. Bu Mac'in anahtar zincirinde "KIPic Release" varsa o.
#   4. Hiçbiri yoksa geçici imza ("-") ve uyarı: her sürümde Erişilebilirlik izni yeniden istenir.
# 2 ve 3 her sürümde aynı imza gereksinimini verir; güncellemeden sonra izin kalır.
# "KIPic Yerel" (npm run imza:kur) dağıtımda kullanılmaz: yalnız geliştirme içindir.
#
# Güncelleme: TAURI_SIGNING_PRIVATE_KEY (içerik ya da yol; _PATH da olur) ve parolası verilirse paket minisign ile
# imzalanır (.app.tar.gz + .sig) ve latest.json yazılır. Özel anahtar repoya girmez.
# Uygulamanın denetleyeceği adres derlemede KIPIC_UPDATE_URL ile verilir; indirme adresinin
# kökü KIPIC_RELEASE_URL (ör. https://github.com/<sahip>/<repo>/releases/download/v0.2.0).
#
# Kullanım: sh scripts/dagit.sh [x86_64-apple-darwin | aarch64-apple-darwin]
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PWD/node_modules/.bin:$PATH"
TARGET="${1:-$(rustc -vV | sed -n 's/^host: //p')}"
BIN="src-tauri/binaries/sd-server-$TARGET"
case "$TARGET" in
  x86_64-apple-darwin) [ -s "$BIN" ] || sh scripts/motor-derle.sh x86_64; ARCH=x64; PLATFORM=darwin-x86_64 ;;
  aarch64-apple-darwin) [ -s "$BIN" ] || sh scripts/motor-derle.sh arm64; ARCH=aarch64; PLATFORM=darwin-aarch64 ;;
  *) echo "Bu betik yalnız macOS paketi yapar ($TARGET). Windows: docs/DAGITIM.md" >&2; exit 1 ;;
esac

RELEASE="KIPic Release"
if [ -n "$APPLE_SIGNING_IDENTITY" ]; then
  echo "İmza: $APPLE_SIGNING_IDENTITY"
elif [ -n "$KIPIC_CERT_P12" ] && [ -n "$KIPIC_CERT_PASSWORD" ]; then
  export APPLE_CERTIFICATE="$KIPIC_CERT_P12" APPLE_CERTIFICATE_PASSWORD="$KIPIC_CERT_PASSWORD"
  export APPLE_SIGNING_IDENTITY="$RELEASE"
  echo "İmza: $RELEASE (CI sırrından)"
elif security find-certificate -c "$RELEASE" >/dev/null 2>&1; then
  export APPLE_SIGNING_IDENTITY="$RELEASE"
  echo "İmza: $RELEASE (anahtar zinciri)"
else
  export APPLE_SIGNING_IDENTITY="-"
  echo "UYARI: sürüm sertifikası yok, geçici imza. Bu paketle güncelleyen kullanıcı" >&2
  echo "       Erişilebilirlik iznini yeniden verir (scripts/surum-sertifika.sh, docs/DAGITIM.md)." >&2
fi

CONFIGS="--config src-tauri/dagitim-macos.json"
# tauri build yalnız TAURI_SIGNING_PRIVATE_KEY'i okur (içerik ya da dosya yolu).
if [ -z "$TAURI_SIGNING_PRIVATE_KEY" ] && [ -n "$TAURI_SIGNING_PRIVATE_KEY_PATH" ]; then
  export TAURI_SIGNING_PRIVATE_KEY="$TAURI_SIGNING_PRIVATE_KEY_PATH"
fi
if [ -n "$TAURI_SIGNING_PRIVATE_KEY" ]; then
  CONFIGS="$CONFIGS --config src-tauri/guncelleme.json"
  UPDATER=1
  [ -n "$KIPIC_UPDATE_URL" ] || echo "UYARI: KIPIC_UPDATE_URL yok; bu sürüm güncelleme denetlemez." >&2
else
  echo "Not: TAURI_SIGNING_PRIVATE_KEY yok; güncelleme paketi üretilmez." >&2
fi

# shellcheck disable=SC2086
tauri build --target "$TARGET" --bundles app $CONFIGS
OUT="src-tauri/target/$TARGET/release/bundle"
APP="$OUT/macos/KIPic.app"
codesign --verify --deep --strict "$APP"
echo "İmza gereksinimi: $(codesign -d -r- "$APP" 2>&1 | sed -n 's/^designated => //p')"

VERSION=$(sed -n 's/.*"version": "\(.*\)".*/\1/p' src-tauri/tauri.conf.json | head -1)
# .dmg: tasarımlı sürükle-bırak penceresi, Finder izni gerekmez (scripts/dmg.sh).
sh scripts/dmg.sh "$APP" "$OUT/dmg/KIPic_${VERSION}_${ARCH}.dmg"

if [ -n "$UPDATER" ]; then
  # Aynı adlı paket iki mimaride çakışmasın diye yeniden adlandırılır.
  PKG="KIPic_${VERSION}_${ARCH}.app.tar.gz"
  mv "$OUT/macos/KIPic.app.tar.gz" "$OUT/macos/$PKG"
  mv "$OUT/macos/KIPic.app.tar.gz.sig" "$OUT/macos/$PKG.sig"
  BASE="${KIPIC_RELEASE_URL:-https://example.invalid/KIPIC_RELEASE_URL-verilmedi}"
  python3 scripts/latest-json.py parca "$PLATFORM" "$BASE/$PKG" "$OUT/macos/$PKG.sig" "$OUT/macos/latest-$PLATFORM.json"
  python3 scripts/latest-json.py birlestir "$VERSION" "$OUT/macos/latest.json" "$OUT/macos/latest-$PLATFORM.json"
  echo "Güncelleme: $OUT/macos/$PKG (+ .sig), $OUT/macos/latest.json"
fi
