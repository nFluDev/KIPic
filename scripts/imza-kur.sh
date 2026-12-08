#!/bin/sh
# macOS: yalnız bu bilgisayarda geçerli bir imza sertifikası oluşturur. İmza
# derlemeden derlemeye aynı kaldığı için Erişilebilirlik izni düşmez.
# Bir kez çalıştırılır; kaldırmak için Anahtar Zinciri Erişimi'nde "KIPic Yerel".
set -e
NAME="KIPic Yerel"
if security find-certificate -c "$NAME" >/dev/null 2>&1; then
  echo "\"$NAME\" zaten var."
  exit 0
fi
umask 077
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cat > "$dir/cfg" <<CFG
[req]
distinguished_name = dn
x509_extensions = ext
prompt = no
[dn]
CN = $NAME
[ext]
basicConstraints = critical, CA:false
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
CFG
# Sistemin openssl'i: ürettiği p12 dosyasını `security` okuyabilir.
/usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -config "$dir/cfg" \
  -keyout "$dir/key.pem" -out "$dir/cert.pem" 2>/dev/null
# Yalnız dosyadan anahtar zincirine aktarım için geçici parola.
pass=$(/usr/bin/openssl rand -hex 16)
/usr/bin/openssl pkcs12 -export -name "$NAME" -inkey "$dir/key.pem" -in "$dir/cert.pem" \
  -out "$dir/id.p12" -passout "pass:$pass"
security import "$dir/id.p12" -k "$HOME/Library/Keychains/login.keychain-db" -P "$pass" -T /usr/bin/codesign
echo "\"$NAME\" eklendi."
