#!/bin/sh
# KIPic.app derleyip açar. Sürüm sertifikası "KIPic Release" varsa onunla: kurulu sürümle aynı
# imza gereksinimi, böylece geliştirme paketi ile kurulu uygulama arasında Erişilebilirlik izni
# düşmez. Yoksa "KIPic Yerel" (izin derlemeler arasında kalır), o da yoksa geçici imza.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PWD/node_modules/.bin:$PATH"
for name in "KIPic Release" "KIPic Yerel"; do
  if security find-certificate -c "$name" >/dev/null 2>&1; then
    export APPLE_SIGNING_IDENTITY="$name"
    break
  fi
done
tauri build --debug --bundles app
[ "$1" = "--acma" ] || open src-tauri/target/debug/bundle/macos/KIPic.app
