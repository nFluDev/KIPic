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
| 1 | Yapıştır, kopyala, indir; odak dönüşü; menü çubuğu simgesi | Opus 5.5 | high | sırada |
| 2 | Cloudflare üretimi ve çevirisi, anahtar sihirbazı (anahtar sistem anahtar zincirinde) | Sonnet 5.5 | high | |
| 3 | Yerel model testi, motor, indirme/silme, çeviri (candle + opus-mt) | Opus 5.5 | high | |
| 4 | İlk açılış: dil, donanım taraması, öneri, öncelik; ayarlar ve kısayol kaydedici | Opus 5.5 | medium | |
| 5 | Paketleme: macOS ve Windows kurulum dosyaları | Sonnet 5.5 | medium | |

Arayüz kararları: pencere çerçevesiz ve saydam (macOSPrivateApi, Mac App Store'a uygun değil), genişlik 520. 1 görsel tam, 2-3 tek sıra, 4 iki sıra. Esc önce görselleri kapatır, sonra gizler.

## Riskler
- stable-diffusion.cpp'nin Intel Mac için hazır sürümü yok (yalnız Apple Silicon, Windows, Linux). Intel Mac'te motor bir kez derlenmeli ya da KIPic hazır derlenmiş dağıtmalı.
- RX 580 + Metal ile üretim denenmedi.
- opus-mt göndermeleri ("Düşünen Adam") düz çevirebilir.
- Cmd+Shift+P, VS Code ve Firefox kısayollarıyla çakışır.
- Windows tarafı bu makinede denenemez.
