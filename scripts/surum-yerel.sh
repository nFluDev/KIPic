#!/bin/sh
# CI olmadan sürüm: bu Mac'te macOS Intel + Apple Silicon paketleri, güncelleme paketleri ve
# latest.json; hepsi vX.Y.Z GitHub sürümüne TASLAK olarak yüklenir. Yayımlamak elle:
#   gh release edit vX.Y.Z --draft=false --latest
# Önce: sürüm numarası (tauri.conf.json, package.json, Cargo.toml) commit'li, etiket gönderilmiş.
# Gerekenler: "KIPic Release" anahtar zincirinde (scripts/surum-sertifika.sh),
#             ~/.tauri/kipic-guncelleme.key, gh oturumu.
# Sürümde başka platformun parçası varsa (ör. Windows) latest.json'da korunur.
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/.*"version": "\(.*\)".*/\1/p' src-tauri/tauri.conf.json | head -1)
TAG="v$VERSION"
REPO=$(gh repo view --json nameWithOwner -q .nameWithOwner)
git rev-parse -q --verify "refs/tags/$TAG" >/dev/null || { echo "Etiket yok: $TAG (git tag $TAG && git push origin $TAG)" >&2; exit 1; }
[ "$(git rev-parse "$TAG^{commit}")" = "$(git rev-parse HEAD)" ] || { echo "HEAD $TAG değil; önce: git checkout $TAG" >&2; exit 1; }
[ -z "$(git status --porcelain --untracked-files=no)" ] || { echo "Commit'lenmemiş değişiklik var." >&2; exit 1; }
security find-certificate -c "KIPic Release" >/dev/null 2>&1 || { echo "\"KIPic Release\" yok; izinler düşerdi." >&2; exit 1; }

export KIPIC_UPDATE_URL="https://github.com/$REPO/releases/latest/download/latest.json"
export KIPIC_RELEASE_URL="https://github.com/$REPO/releases/download/$TAG"
export TAURI_SIGNING_PRIVATE_KEY="${TAURI_SIGNING_PRIVATE_KEY:-$HOME/.tauri/kipic-guncelleme.key}"
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}"

OUT="src-tauri/target/surum/$TAG"
rm -rf "$OUT"
mkdir -p "$OUT/parca"
for TARGET in x86_64-apple-darwin aarch64-apple-darwin; do
  sh scripts/dagit.sh "$TARGET"
  B="src-tauri/target/$TARGET/release/bundle"
  cp "$B"/dmg/KIPic_"$VERSION"_*.dmg "$B"/macos/KIPic_"$VERSION"_*.app.tar.gz "$B"/macos/KIPic_"$VERSION"_*.app.tar.gz.sig "$OUT/"
  cp "$B"/macos/latest-darwin-*.json "$OUT/parca/"
done

# Sürüm varsa içindeki latest.json'un platformları (ör. Windows) korunur.
if gh release view "$TAG" >/dev/null 2>&1; then
  gh release download "$TAG" -p latest.json -O "$OUT/parca/onceki.json" 2>/dev/null || true
else
  gh release create "$TAG" --draft --title "KIPic $TAG" --notes ""
fi
# shellcheck disable=SC2046
python3 scripts/latest-json.py birlestir "$VERSION" "$OUT/latest.json" $(ls "$OUT"/parca/onceki.json 2>/dev/null) "$OUT"/parca/latest-darwin-*.json
gh release upload "$TAG" "$OUT"/*.dmg "$OUT"/*.app.tar.gz "$OUT"/*.sig "$OUT/latest.json" --clobber
echo "Taslak: $(gh release view "$TAG" --json url -q .url)"
echo "Denetle, sonra: gh release edit $TAG --draft=false --latest"
