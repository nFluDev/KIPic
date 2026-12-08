#!/bin/sh
# KIPic.app derleyip açar. "KIPic Yerel" sertifikası varsa onunla (izinler
# kalıcı), yoksa geçici imzayla.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PWD/node_modules/.bin:$PATH"
if security find-certificate -c "KIPic Yerel" >/dev/null 2>&1; then
  export APPLE_SIGNING_IDENTITY="KIPic Yerel"
fi
tauri build --debug --bundles app
[ "$1" = "--acma" ] || open src-tauri/target/debug/bundle/macos/KIPic.app
