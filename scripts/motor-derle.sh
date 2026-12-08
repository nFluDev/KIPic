#!/bin/sh
# stable-diffusion.cpp'yi Intel Mac için derler (hazır sürümü yok).
# Sonuç: src-tauri/binaries/sd-server-x86_64-apple-darwin (KIPic.app'e paketlenir).
# `--yerel` ile ayrıca ~/Library/Application Support/com.kipic.desktop/engine/ altına kopyalar.
#
# Dağıtıma uygun: OpenSSL kapalı (motor yalnız 127.0.0.1'de dinler; Homebrew'a bağlanmasın),
# makineye özel komutlar kapalı (AVX2 2013+ Mac'lerde var), macOS 12+.
set -e
TAG="master-1204-682da3a"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$HOME/Library/Caches/com.kipic.desktop/sd-src"
OUT="$ROOT/src-tauri/binaries"
if [ ! -d "$SRC/.git" ]; then
  git clone --depth 1 --branch "$TAG" --recurse-submodules --shallow-submodules \
    https://github.com/leejet/stable-diffusion.cpp "$SRC"
fi
cmake -S "$SRC" -B "$SRC/build" -G Ninja -DCMAKE_BUILD_TYPE=Release \
  -DSD_METAL=ON -DGGML_METAL_EMBED_LIBRARY=ON -DSD_BUILD_SHARED_LIBS=OFF \
  -DSD_OPENSSL=OFF -DSD_BUILD_BORINGSSL=OFF \
  -DGGML_NATIVE=OFF -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON \
  -DCMAKE_OSX_ARCHITECTURES=x86_64 -DCMAKE_OSX_DEPLOYMENT_TARGET=12.0
cmake --build "$SRC/build" --config Release --target sd-server -j "$(sysctl -n hw.ncpu)"
BIN="$SRC/build/bin/sd-server"
# Sistem dışı bir kütüphaneye bağlıysa (ör. Homebrew) dağıtılamaz.
if otool -L "$BIN" | tail -n +2 | grep -v -e '^\s*/usr/lib/' -e '^\s*/System/Library/' | grep .; then
  echo "sd-server sistem dışı kütüphaneye bağlı; dağıtılamaz." >&2
  exit 1
fi
mkdir -p "$OUT"
cp "$BIN" "$OUT/sd-server-x86_64-apple-darwin"
strip -x "$OUT/sd-server-x86_64-apple-darwin"
echo "Hazır: $OUT/sd-server-x86_64-apple-darwin"
if [ "$1" = "--yerel" ]; then
  LOCAL="$HOME/Library/Application Support/com.kipic.desktop/engine"
  mkdir -p "$LOCAL"
  cp "$OUT/sd-server-x86_64-apple-darwin" "$LOCAL/sd-server"
  echo "Yerel: $LOCAL/sd-server"
fi
