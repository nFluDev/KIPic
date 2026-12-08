#!/bin/sh
# Apple Silicon: stable-diffusion.cpp'nin hazır sürümünden sd-server'ı paket için hazırlar.
# Sonuç: src-tauri/binaries/sd-server-aarch64-apple-darwin. (Bu makinede denenmedi: Intel.)
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
URL="https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1204-682da3a/sd-master-682da3a-bin-Darwin-macOS-26.7.2-arm64.zip"
SHA="a027e005cf2991ebe67d9f801cc07b30c078a5340b572b88ad7c19d1fae586da"
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
curl -fL --retry 3 -o "$dir/sd.zip" "$URL"
echo "$SHA  $dir/sd.zip" | shasum -a 256 -c -
unzip -q "$dir/sd.zip" -d "$dir/x"
BIN=$(find "$dir/x" -name sd-server -type f | head -n 1)
[ -n "$BIN" ] || { echo "Zip'te sd-server yok." >&2; exit 1; }
if otool -L "$BIN" | tail -n +2 | grep -v -e '^\s*/usr/lib/' -e '^\s*/System/Library/' | grep .; then
  echo "sd-server sistem dışı kütüphaneye bağlı; dağıtılamaz." >&2
  exit 1
fi
mkdir -p "$ROOT/src-tauri/binaries"
cp "$BIN" "$ROOT/src-tauri/binaries/sd-server-aarch64-apple-darwin"
chmod +x "$ROOT/src-tauri/binaries/sd-server-aarch64-apple-darwin"
echo "Hazır: src-tauri/binaries/sd-server-aarch64-apple-darwin"
