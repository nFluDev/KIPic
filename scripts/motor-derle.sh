#!/bin/sh
# stable-diffusion.cpp'yi macOS için kaynaktan derler: Intel'in hazır sürümü yok, Apple Silicon'un
# hazır sürümü ayrı bir dylib'e bağlı ve macOS 26'da derlenmiş. Bir Mac'ten iki mimari de derlenir.
# Kullanım: sh scripts/motor-derle.sh [x86_64 | arm64] [--yerel]   (varsayılan x86_64)
# Sonuç: src-tauri/binaries/sd-server-<hedef> (KIPic.app'e paketlenir).
# `--yerel` ile ayrıca ~/Library/Application Support/com.kipic.desktop/engine/ altına kopyalar.
#
# Dağıtıma uygun: OpenSSL kapalı (motor yalnız 127.0.0.1'de dinler; Homebrew'a bağlanmasın),
# makineye özel komutlar kapalı (AVX2 2013+ Mac'lerde var), macOS 12+.
set -e
ARCH=x86_64
case "$1" in x86_64|arm64) ARCH="$1"; shift ;; esac
if [ "$ARCH" = arm64 ]; then
  TRIPLE=aarch64-apple-darwin
  # Bütün Apple Silicon (M1+) bunları destekler; NATIVE kapalıyken ggml en düşük armv8'e düşerdi.
  CPU_FLAGS="-DGGML_CPU_ARM_ARCH=armv8.2-a+dotprod+fp16"
else
  TRIPLE=x86_64-apple-darwin
  CPU_FLAGS="-DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON"
fi
TAG="master-1204-682da3a"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$HOME/Library/Caches/com.kipic.desktop/sd-src"
OUT="$ROOT/src-tauri/binaries"
if [ ! -d "$SRC/.git" ]; then
  git clone --depth 1 --branch "$TAG" --recurse-submodules --shallow-submodules \
    https://github.com/leejet/stable-diffusion.cpp "$SRC"
fi
BUILD="$SRC/build-$ARCH"
# shellcheck disable=SC2086
cmake -S "$SRC" -B "$BUILD" -G Ninja -DCMAKE_BUILD_TYPE=Release \
  -DSD_METAL=ON -DGGML_METAL_EMBED_LIBRARY=ON -DSD_BUILD_SHARED_LIBS=OFF \
  -DSD_OPENSSL=OFF -DSD_BUILD_BORINGSSL=OFF \
  -DGGML_NATIVE=OFF $CPU_FLAGS \
  -DCMAKE_OSX_ARCHITECTURES=$ARCH -DCMAKE_OSX_DEPLOYMENT_TARGET=12.0
cmake --build "$BUILD" --config Release --target sd-server -j "$(sysctl -n hw.ncpu)"
BIN="$BUILD/bin/sd-server"
# Sistem dışı bir kütüphaneye bağlıysa (ör. Homebrew) dağıtılamaz.
if otool -L "$BIN" | tail -n +2 | grep -v -e '^\s*/usr/lib/' -e '^\s*/System/Library/' | grep .; then
  echo "sd-server sistem dışı kütüphaneye bağlı; dağıtılamaz." >&2
  exit 1
fi
mkdir -p "$OUT"
cp "$BIN" "$OUT/sd-server-$TRIPLE"
strip -x "$OUT/sd-server-$TRIPLE"
echo "Hazır: $OUT/sd-server-$TRIPLE ($(lipo -archs "$OUT/sd-server-$TRIPLE"))"
if [ "$1" = "--yerel" ]; then
  LOCAL="$HOME/Library/Application Support/com.kipic.desktop/engine"
  mkdir -p "$LOCAL"
  cp "$OUT/sd-server-$TRIPLE" "$LOCAL/sd-server"
  echo "Yerel: $LOCAL/sd-server"
fi
