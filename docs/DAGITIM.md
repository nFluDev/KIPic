# Dağıtım

## macOS
```sh
npm run dagit                          # bu Mac'in mimarisi
sh scripts/dagit.sh aarch64-apple-darwin  # Apple Silicon (rustup target add aarch64-apple-darwin)
```
Çıktı: `src-tauri/target/<hedef>/release/bundle/dmg/KIPic_<sürüm>_<mimari>.dmg` ve yanında `macos/KIPic.app`.

- `.dmg`'yi `scripts/dmg.sh` üretir (dmgbuild + Pillow, ilk seferde `.dmg-araclar/` altına kurulur, internet ister).
  Finder/AppleScript izni gerekmez. Pencere: arka plan `scripts/dmg-arkaplan.py`, düzen `scripts/dmg-ayar.py`.
- Kurulmadan (DMG'den ya da Downloads'tan) açılan kopya uyarı gösterip kapanır; kurulu kopya açıkken ikinci kopya açılmaz.
- Uygulama Dock'a girmez (`LSUIElement`), yalnız menü çubuğunda yaşar.

- Yerel motor (`sd-server`) paketin içinde gelir (`KIPic.app/Contents/MacOS/sd-server`).
  - Intel: `scripts/motor-derle.sh` kaynaktan derler (ilk sefer ~20 dk), OpenSSL kapalı, macOS 12+.
    Betik sistem dışı bir kütüphaneye (ör. Homebrew) bağlanan ikiliyi reddeder.
  - Apple Silicon: `scripts/motor-indir.sh` resmi hazır sürümü indirir, sha256'yı sınar. Denenmedi.
  - Motor yalnız `npm run dagit`'te pakete girer (`src-tauri/dagitim-macos.json`); geliştirme
    derlemeleri motoru `~/Library/Application Support/com.kipic.desktop/engine/` altında arar.
- En düşük sistem: macOS 12.

### İmza
- Varsayılan geçici imza (`-`). Apple bunu tanımaz; indiren kişi ilk açılışta:
  1. DMG'yi açar, KIPic'i Uygulamalar'a sürükler, açar.
  2. "Apple, KIPic'in … doğrulayamadı" uyarısında Bitti'ye basar.
  3. Sistem Ayarları › Gizlilik ve Güvenlik › en altta "Yine de Aç".
- Apple geliştirici hesabı varsa: `APPLE_SIGNING_IDENTITY="Developer ID Application: …"` ile imzalanır;
  `APPLE_ID`, `APPLE_PASSWORD` (uygulamaya özel parola), `APPLE_TEAM_ID` de verilirse Tauri notarize eder
  ve uyarı çıkmaz.
- "KIPic Yerel" sertifikası (`npm run imza:kur`) yalnız bu Mac için; dağıtımda kullanılmaz.
- Geçici imzada Erişilebilirlik izni her sürümde yeniden verilir (imza her derlemede değişir).
  Listede eski KIPic kalırsa: `tccutil reset Accessibility com.kipic.desktop`.

### Sistemle başlat
LaunchAgent (`~/Library/LaunchAgents/KIPic.plist`), `--autostart` bayrağıyla; panel görünmez.
- DMG'den ya da karantinadaki geçici kopyadan (App Translocation) açılmışken açılamaz:
  "Önce KIPic'i Uygulamalar klasörüne taşı" der.
- Uygulamalar'dan açılışta kayıt başka bir yolu gösteriyorsa (taşındı, eski derleme) düzeltilir.
  Geliştirme derlemeleri kayda dokunmaz.
- SMAppService'e geçilmedi: Tauri eklentisi desteklemiyor ve açılış bayrağı geçirilemiyor
  (oturum açılışında panelin gizli kalması bayrağa bağlı).

## Windows
Bu makinede derlenemez. İki yol:
- GitHub'da "Windows paketi" iş akışı (`.github/workflows/windows.yml`, elle başlatılır), çıktı iş
  akışının eklerinde.
- Windows'ta: `npm ci` sonra `npx tauri build`.

Çıktı: `src-tauri/target/release/bundle/nsis/KIPic_<sürüm>_x64-setup.exe`.
- Kullanıcı başına kurulum (yönetici izni istemez), 8 dilde kurulum ekranı.
- WebView2 yoksa kurulum indirir.
- İmzasız: SmartScreen "Windows bilgisayarınızı korudu" der; "Ek bilgi" › "Yine de çalıştır".
- Yerel motor pakette yok; ilk modelle iner (Vulkan sürümü).
- Sistemle başlat: `HKCU\…\Run\KIPic`. Kaldırma bu kaydı siler (`src-tauri/windows/kaldir.nsh`, denenmedi).

Hiçbiri denenmedi; yalnız `cargo check --target x86_64-pc-windows-msvc` (llvm-rc taklidiyle) geçti.
