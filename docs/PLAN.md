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
| 3 | Yerel model testi, motor, indirme/silme, çeviri (candle + opus-mt) | Opus 5.5 | high | |
| 4 | İlk açılış: dil, donanım taraması, öneri, öncelik; ayarlar ve kısayol kaydedici | Opus 5.5 | medium | |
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
- Görsel `@cf/black-forest-labs/flux-1-schnell` (yalnız `prompt` ve `steps`; `seed` 400 döndürüyor), çeviri `@cf/meta/m2m100-1.2b` (tr → en).
- Hesap kimliği + anahtar tek kayıtta: Keychain / Credential Manager, `com.kipic.desktop` / `cloudflare`. Kaydetmeden önce küçük bir çeviriyle sınanır.
- Denendi (macOS): gerçek anahtarla 4 görsel, Türkçe istemin çevirisi, Keychain kaydı. Windows yalnız `cargo check` ile derlendi (llvm-rc yerine boş taklitle).
- Geçici imza her derlemede değiştiği için Keychain her yeni derlemede bir kez izin sorar.

Arayüz kararları: pencere çerçevesiz ve saydam (macOSPrivateApi, Mac App Store'a uygun değil), genişlik 520. 1 görsel tam, 2-3 tek sıra, 4 iki sıra. Esc önce görselleri kapatır, sonra gizler.

## Riskler
- stable-diffusion.cpp'nin Intel Mac için hazır sürümü yok (yalnız Apple Silicon, Windows, Linux). Intel Mac'te motor bir kez derlenmeli ya da KIPic hazır derlenmiş dağıtmalı.
- RX 580 + Metal ile üretim denenmedi.
- opus-mt göndermeleri ("Düşünen Adam") düz çevirebilir.
- Cmd+Shift+P, VS Code ve Firefox kısayollarıyla çakışır.
- Windows tarafı bu makinede denenemez.
- Erişilebilirlik izni: imzasız paket listede görünse de izin almıyor; paket bu yüzden geçici (ad-hoc) imzalanıyor. Geçici imza her derlemede değişir, izin yeniden verilmeli (gerekirse `tccutil reset Accessibility com.kipic.desktop`). `npm run app` terminalden açıldığında izni terminal uygulaması taşır.
- Cmd+V, ANSI V konumundaki tuşla (kod 9) gönderiliyor; Dvorak gibi düzenlerde yanlış harfe denk gelebilir.
