# KIPic planı

Kısayolla açılan küçük pencere: metni yaz, 1-4 görsel üret, tıkla, sohbet kutusuna fotoğraf olarak yapıştır. Enter'a basılmaz.

## Kararlar
- Tauri 2 + Rust; arayüz çatısız TypeScript + Vite.
- Hedef: macOS ve Windows.
- Kısayol: `Cmd+Shift+P` / `Win+Shift+P`, değiştirilebilir. En az bir Ctrl, Shift veya Cmd/Win gerekir; yalnız Shift + yazı tuşu kabul edilmez.
- Tema: açık, koyu, otomatik.
- Görsel kartı: sağ üstte kopyala, en sağda indir; karta tıklamak yapıştırır.
- Kaynaklar öncelik sırasıyla denenir: büyük yerel, küçük yerel, Cloudflare, diğer API (gelişmiş).
- Yerelde istem seçilen dilden İngilizceye çevrilir.
- Ücret yok: gömülü anahtar yok, herkes kendi anahtarını girer.

## Aşamalar
| Faz | İçerik | Model | Effort | Durum |
|---|---|---|---|---|
| 0 | Altyapı ve minimal animasyonlu panel | Sonnet 5.5 | medium | bitti |
| 1 | Yapıştır, kopyala, indir; odak dönüşü; menü çubuğu simgesi | Opus 5.5 | high | bitti |
| 2 | Cloudflare üretimi ve çevirisi, anahtar sihirbazı (anahtar sistem anahtar zincirinde) | Sonnet 5.5 | high | bitti |
| 2.5 | Geri bildirim: ayarlar sayfası, logo, odak/kısayol/sürükleme düzeltmeleri, daha iyi model ve istem | Sonnet 5.5 | high | bitti |
| 3 | Yerel model testi, motor, indirme/silme, çeviri (candle + opus-mt) | Opus 5.5 | high | |
| 4 | İlk açılış: dil, donanım taraması, öneri, öncelik (ayarlar ve kısayol kaydedici 2.5'te yapıldı) | Opus 5.5 | medium | |
| 5 | Paketleme: macOS ve Windows kurulum dosyaları | Sonnet 5.5 | medium | |

Faz 1 kararları:
- Görsel arayüzde PNG'ye çevrilir (SVG dahil), Rust'a ham bayt olarak gider. macOS'ta panoya PNG + TIFF yazılır; Windows'ta arboard (CF_DIB).
- Tıklama: kopyala → izin var mı → kapanış animasyonu → gizle → önceki uygulama öne → yalnız Cmd+V / Ctrl+V. Enter yok.
- Önceki uygulama panel açılırken (kısayol, tepsi menüsü) hatırlanır. Esc ve kısayolla kapatma da odağı geri verir.
- İzin yoksa görsel panoda kalır, panel açık kalır, bildirim çıkar; ilk denemede macOS izin sorusu, sonrakilerde Erişilebilirlik ayar sayfası açılır.
- İndir: sorusuz İndirilenler'e `KIPic-tarih-saat-n.png`, var olanın üzerine yazmaz.
- Dock simgesi yok (Accessory), menü çubuğunda tek renkli şablon simge: "KIPic'i aç", "Çıkış". Windows'ta görev çubuğunda görünmez; tepside sol tık paneli açar.
- Büyüyen panel ekranın altından taşarsa yukarı kayar, küçülünce yerine döner; bildirim görsellerin üst kenarında.
- Denendi (macOS 26, Intel): TextEdit'e ve WhatsApp "Sen" sohbetine yapıştırma (gönderilmedi), iki ekran arasında odak dönüşü, kısayol aç/kapat, Esc, tepsi menüsü, kopyala, indir, izinsiz yol.
- Windows kodu yalnız `cargo check --target x86_64-pc-windows-msvc` ile derlendi; çalıştırılarak denenmedi.

Faz 2 kararları:
- Ağ istekleri yalnız Rust'ta (src-tauri/src/cloudflare.rs); CSP değişmedi, anahtar arayüze geri verilmez.
- Faz 2'de görsel `flux-1-schnell`, çeviri `m2m100` idi; 2.5'te değişti (aşağıda).
- Hesap kimliği + anahtar tek kayıtta: Keychain / Credential Manager, `com.kipic.desktop` / `cloudflare`. Kaydetmeden önce küçük bir çeviriyle sınanır.
- Denendi (macOS): gerçek anahtarla 4 görsel, Türkçe istemin çevirisi, Keychain kaydı. Windows yalnız `cargo check` ile derlendi (llvm-rc yerine boş taklitle).
- Keychain, Apple geliştirici kimliği olmayan uygulamada yeni derlemede yeniden izin sorabilir.

Faz 2.5 kararları:
- Görsel `@cf/black-forest-labs/flux-2-klein-4b` (multipart; `width`, `height`, `seed`). Boyut ayarı 64p-1024p, varsayılan 512p; model 256'dan küçük ve 16'nın katı olmayan boyutu vermediği için arayüz küçültür.
- İstem `@cf/google/gemma-4-26b-a4b-it` ile İngilizceye çevrilip zenginleştirilir (ayardan kapanır); olmazsa `m2m100`. Neden: `m2m100` "gülen hamam böceği"ni "The laughing insect" yaptı.
- Google hesabıyla Gemini girişi eklenmez: tüketici oturumunu üçüncü taraf uygulamada kullanmak şartlara aykırı, hesap kapanabilir. Olası yol: kullanıcının kendi Gemini API anahtarı (görsel modelleri ücretli) "diğer API" kaynağı olarak.
- Kısayol açık paneli odakta olmasa da kapatır; odak başka yerdeyse odağa dokunulmaz. Açılış animasyonu yalnız kapalıyken açılınca oynar.
- Panel her açılışta imlecin ekranında aynı yere gelir; neresinden tutulursa tutulsun sürüklenir, konum saklanmaz.
- Ayarlar: tema, kısayol, çözünürlük, kapanınca tutma süresi (varsayılan 5 sn), istemi zenginleştirme, odak gidince kapatma (kapalı), menü çubuğu simgesi, anahtar, çıkış. Görsel sayısı varsayılanı 1.
- Logo: src/logo.svg (K + ışıltı); simgeler `npx tauri icon src-tauri/icons/source.svg`, menü çubuğu tray.svg'den 36px.
- Panel gizliyken saydam bırakılır (`.away`); yoksa açılışta önce dolu görünüp sonra animasyon başlıyordu.
- İmza: bu Mac'e özel "KIPic Yerel" sertifikası (scripts/imza-kur.sh, scripts/paket.sh). İmza gereksinimi derlemeler arasında aynı kaldığı için Erişilebilirlik izni düşmemeli.
- Denendi (kullanıcı): yeni modellerle üretim (hız ve çalışma yeterli, Cloudflare görsel kalitesi pek beğenilmedi), kısayolla odak dışından kapatma, sürükleme, menü çubuğu simgesi.
- Henüz denenmedi: açık panele başka uygulamadan tıklayınca o uygulamaya yapıştırma; açılış yanıp sönmesi düzeltmesi ve kalıcı izin uygulamada gözle.

Arayüz kararları: pencere çerçevesiz ve saydam (macOSPrivateApi, Mac App Store'a uygun değil), genişlik 520. 1 görsel tam, 2-3 tek sıra, 4 iki sıra. Esc önce görselleri kapatır, sonra gizler.

## Riskler
- stable-diffusion.cpp'nin Intel Mac için hazır sürümü yok (yalnız Apple Silicon, Windows, Linux). Intel Mac'te motor bir kez derlenmeli ya da KIPic hazır derlenmiş dağıtmalı.
- RX 580 + Metal ile üretim denenmedi.
- opus-mt göndermeleri ("Düşünen Adam") düz çevirebilir.
- Cmd+Shift+P, VS Code ve Firefox kısayollarıyla çakışır.
- Windows tarafı bu makinede denenemez.
- Erişilebilirlik izni: imzasız paket listede görünse de izin almıyor. Sertifika yoksa geçici imza kullanılır ve izin her derlemede yeniden verilir (gerekirse `tccutil reset Accessibility com.kipic.desktop`). `npm run app` terminalden açıldığında izni terminal uygulaması taşır. Dağıtım (Faz 5) için bu yerel sertifika yetmez.
- Faz 3'ün büyük yerel modeli (FLUX.2 klein 4B) şu an Cloudflare'de kullanılan modelle aynı; yerelde daha güzel sonuç beklenmemeli.
- Cmd+V, ANSI V konumundaki tuşla (kod 9) gönderiliyor; Dvorak gibi düzenlerde yanlış harfe denk gelebilir.
