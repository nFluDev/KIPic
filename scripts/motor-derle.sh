#!/bin/sh
# stable-diffusion.cpp'yi Intel Mac için Metal'le derler (hazır sürümü yok).
# Sonuç: ~/Library/Application Support/com.kipic.desktop/engine/{sd-cli,sd-server}
set -e
TAG="${1:-master-1204-682da3a}"
SRC="$HOME/Library/Caches/com.kipic.desktop/sd-src"
OUT="$HOME/Library/Application Support/com.kipic.desktop/engine"
if [ ! -d "$SRC/.git" ]; then
  git clone --depth 1 --branch "$TAG" --recurse-submodules --shallow-submodules \
    https://github.com/leejet/stable-diffusion.cpp "$SRC"
fi
# Hazır derlenmiş dağıtıma uygun olsun diye makineye özel komutlar kapalı (AVX2 2013+ Mac'lerde var).
cmake -S "$SRC" -B "$SRC/build" -G Ninja -DCMAKE_BUILD_TYPE=Release \
  -DSD_METAL=ON -DGGML_METAL_EMBED_LIBRARY=ON -DSD_BUILD_SHARED_LIBS=OFF \
  -DGGML_NATIVE=OFF -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON \
  -DCMAKE_OSX_DEPLOYMENT_TARGET=12.0
cmake --build "$SRC/build" --config Release -j "$(sysctl -n hw.ncpu)"
mkdir -p "$OUT"
cp "$SRC/build/bin/sd-cli" "$SRC/build/bin/sd-server" "$OUT/"
echo "Hazır: $OUT"
