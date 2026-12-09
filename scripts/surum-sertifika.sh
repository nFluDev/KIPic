#!/bin/sh
# macOS sürüm sertifikası: her sürüm aynı kendinden imzalı sertifikayla imzalanır, böylece
# imzanın "belirlenmiş gereksinimi" (designated requirement) sürümden sürüme aynı kalır ve
# güncellemeden sonra Erişilebilirlik izni düşmez. Apple bu sertifikayı tanımaz: Gatekeeper
# uyarısı ilk kurulumda yine çıkar (docs/DAGITIM.md).
#
# BİR KEZ çalıştırılır. Sertifika kaybolursa yenisi farklı bir gereksinim üretir ve
# kullanıcılar izni bir kez daha verir; yedeği sakla.
#
# Çıktı (repo dışında, yalnız sende): ~/.kipic/surum.p12 ve ~/.kipic/surum.parola
# CI sırları: KIPIC_CERT_P12 (p12'nin base64'ü), KIPIC_CERT_PASSWORD (parola).
set -e
NAME="KIPic Release"
DIR="$HOME/.kipic"
if [ -e "$DIR/surum.p12" ]; then
  echo "Zaten var: $DIR/surum.p12 (yeniden üretilmez; izinler düşerdi)." >&2
  exit 1
fi
umask 077
mkdir -p "$DIR"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat > "$work/cfg" <<CFG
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
# 20 yıl: süresi dolan sertifika yenilenince gereksinim değişir.
/usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 7300 -config "$work/cfg" \
  -keyout "$work/key.pem" -out "$work/cert.pem" 2>/dev/null
pass=$(/usr/bin/openssl rand -hex 24)
/usr/bin/openssl pkcs12 -export -name "$NAME" -inkey "$work/key.pem" -in "$work/cert.pem" \
  -out "$DIR/surum.p12" -passout "pass:$pass"
printf '%s' "$pass" > "$DIR/surum.parola"
# Bu Mac'te de imzalayabilsin (npm run dagit).
security import "$DIR/surum.p12" -k "$HOME/Library/Keychains/login.keychain-db" -P "$pass" -T /usr/bin/codesign
echo "\"$NAME\" oluşturuldu: $DIR/surum.p12"
echo "CI sırları:"
echo "  KIPIC_CERT_P12      = base64 -i $DIR/surum.p12 | pbcopy"
echo "  KIPIC_CERT_PASSWORD = cat $DIR/surum.parola | pbcopy"
