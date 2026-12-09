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
  - Apple Silicon: aynı betik `sh scripts/motor-derle.sh arm64` ile bu Intel Mac'te çapraz derler (statik,
    macOS 12+, armv8.2+dotprod+fp16). Resmi hazır zip kullanılmaz: sd-server ayrı bir dylib'e bağlı ve macOS 26'da derlenmiş.
    Apple Silicon bir makinede çalıştırılarak denenmedi.
  - Motor yalnız `npm run dagit`'te pakete girer (`src-tauri/dagitim-macos.json`); geliştirme
    derlemeleri motoru `~/Library/Application Support/com.kipic.desktop/engine/` altında arar.
- En düşük sistem: macOS 12.

### İmza
`scripts/dagit.sh` sırayla şunlara bakar: `APPLE_SIGNING_IDENTITY` (Developer ID) › `KIPIC_CERT_P12` +
`KIPIC_CERT_PASSWORD` (CI sırrı) › anahtar zincirinde "KIPic Release" › geçici imza (uyarıyla).

**Sürüm sertifikası "KIPic Release"** (`sh scripts/surum-sertifika.sh`, bir kez; 2026-12-09'da oluşturuldu,
yaprak özeti `3df006c0…13bb4b`, 2046'ya kadar geçerli):
- Kendinden imzalı, 20 yıllık kod imzalama sertifikası. `.p12` ve parolası `~/.kipic/` altında, repoya girmez;
  CI'a `KIPIC_CERT_P12` (base64) ve `KIPIC_CERT_PASSWORD` sırrı olarak verilir. Yedeğini sakla.
- macOS Erişilebilirlik iznini uygulamanın kimliğine ve imzanın "belirlenmiş gereksinimine" (designated
  requirement, DR) bağlar. Geçici imzada DR derlemenin özetidir (`cdhash H"…"`), her sürümde değişir ve izin düşer.
  Aynı sertifikayla DR `identifier "com.kipic.desktop" and certificate leaf = H"…"` olur, sürümden sürüme aynı
  kalır: güncellemeden sonra izin yerinde durur. Ölçüm (2026-12-09, aynı yöntemle "KIPic Yerel" sertifikası, iki ardışık
  derleme; ikincide ikili farklı):
  ```
  1. designated => identifier "com.kipic.desktop" and certificate leaf = H"5b402a57…3c35e3"   CDHash=3f8e94d9…
  2. designated => identifier "com.kipic.desktop" and certificate leaf = H"5b402a57…3c35e3"   CDHash=149bb8b5…
  geçici imza: designated => cdhash H"80eb2d96…"   (her derlemede değişir)
  ```
- Sertifika kaybolur ya da yenilenirse DR değişir; kullanıcılar izni bir kez daha verir.
- **Gatekeeper için hiçbir şey değiştirmez.** Apple bu sertifikayı tanımaz; ilk kurulumda aşağıdaki uyarı yine çıkar.
  Güncelleme uygulamanın içinden indirildiği için karantina işareti almaz, sonraki sürümlerde uyarı çıkmaz.

**Geçici imza** (`-`). Apple bunu tanımaz; indiren kişi ilk açılışta:
  1. DMG'yi açar, KIPic'i Uygulamalar'a sürükler, açar.
  2. "Apple, KIPic'in … doğrulayamadı" uyarısında Bitti'ye basar.
  3. Sistem Ayarları › Gizlilik ve Güvenlik › en altta "Yine de Aç".
- Apple geliştirici hesabı varsa: `APPLE_SIGNING_IDENTITY="Developer ID Application: …"` ile imzalanır;
  `APPLE_ID`, `APPLE_PASSWORD` (uygulamaya özel parola), `APPLE_TEAM_ID` de verilirse Tauri notarize eder
  ve uyarı çıkmaz.
- "KIPic Yerel" sertifikası (`npm run imza:kur`) yalnız bu Mac için; dağıtımda kullanılmaz. `npm run app:paket`
  "KIPic Release" varsa onu tercih eder: geliştirme paketi ile kurulu sürümün imza gereksinimi aynı olur,
  ikisi arasında geçince Erişilebilirlik izni düşmez.
- DMG yalnız Developer ID ile imzalanır; kendinden imzalı sertifikanın DMG imzası bir şey kazandırmaz.
- Geçici imzada Erişilebilirlik izni her sürümde yeniden verilir (imza her derlemede değişir).
  Listede eski KIPic kalırsa: `tccutil reset Accessibility com.kipic.desktop`.

### Güncelleme
`tauri-plugin-updater` (minisign imzalı paket, `latest.json`).
- **Anahtar:** `tauri signer generate` ile üretildi. Genel anahtar `src-tauri/tauri.conf.json` › `plugins.updater.pubkey`.
  Özel anahtar repoya girmez: geliştiricide `~/.tauri/kipic-guncelleme.key`, CI'da `TAURI_SIGNING_PRIVATE_KEY`
  (+ `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`; bu anahtar parolasız üretildi, sır tanımlı değil, boş geçer). Kaybolursa yayımlanmış sürümler yeni paketleri kabul etmez;
  yedeğini sakla. `requireSignedVersion` açık: imza sürüm numarasına bağlı (eski bir paketi yeni sürüm diye sunmak olmaz);
  `tauri build` bunu kendisi yazar (denendi: `trusted comment: … version:0.1.0`).
- **Adres:** derlemede `KIPIC_UPDATE_URL` (ör. `https://github.com/<sahip>/<repo>/releases/latest/download/latest.json`).
  Verilmezse uygulama hiç denetlemez (geliştirme derlemeleri böyle).
- **Uygulama:** açılıştan 90 sn sonra, sonra saatte bir bakar; son denetimden 24 saat geçmediyse ağa çıkmaz
  (`update.json`'da yalnız son denetim zamanı). Yeni sürüm varsa menü çubuğu menüsünün başında
  "Güncelleme var · 0.x.y". Tıklanınca indirir (satırda yüzde), kurar, yeniden başlar; hata olursa satır
  "yeniden dene" olur ve panel açıksa bildirim çıkar. Sormadan kurulmaz.
- **Paket:** `TAURI_SIGNING_PRIVATE_KEY` (anahtarın içeriği ya da dosya yolu; `tauri build` `_PATH`'i okumaz) verilince `dagit.sh` `src-tauri/guncelleme.json` ile `createUpdaterArtifacts`
  açar: `KIPic_<sürüm>_<mimari>.app.tar.gz` + `.sig` ve `latest.json` (`scripts/latest-json.py`). İndirme kökü
  `KIPIC_RELEASE_URL`.
- **Sürüm akışı (CI):** `.github/workflows/surum.yml`, `v*` etiketiyle: macOS Intel + Apple Silicon, Windows NSIS;
  parçalar tek `latest.json` olur ve hepsi **taslak** GitHub sürümüne yüklenir. Taslak yayımlanınca
  `releases/latest/download/latest.json` yeni sürümü gösterir. Repo: github.com/nFluDev/KIPic (MIT).
  Intel motoru CI'da derlenir (~20-30 dk), `scripts/motor-*.sh` değişmedikçe önbellekten gelir.
- **Yeni sürüm:** `tauri.conf.json`, `package.json`, `Cargo.toml` sürümünü artır, commit, `git tag vX.Y.Z`,
  `git push origin main vX.Y.Z`. CI çalışıyorsa taslağı o açar; çalışmıyorsa (hesap faturalama kilidi, 2026-12-09)
  `npm run surum` bu Mac'te iki macOS paketini derleyip taslağa yükler (sürümdeki Windows parçası latest.json'da korunur).
  Taslağı denetle (`gh release view vX.Y.Z`), sonra `gh release edit vX.Y.Z --draft=false --latest`.
- **Windows:** güncelleme NSIS kurulum dosyasının kendisi (`*-setup.exe` + `.sig`); eklenti kurucuyu
  sessiz (passive) çalıştırır ve uygulama kapanıp yeniden açılır. Yalnız `cargo check` ile derlendi.
- Tek kopya kilidi (`tauri-plugin-single-instance`) yeniden başlatmadan önce bırakılır; sistemle başlat kaydı
  aynı yolu gösterdiği için değişmez (`login::refresh` yalnız yol farklıysa yazar).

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
