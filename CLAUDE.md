# KIPic

## Yayın kuralı (zorunlu, 29 Aralık 2026'dan beri)

- **Sunucuda derleme yapılmaz.** İmaj geliştiricinin Mac'inde derlenip sunucuya gönderilir.
- **GitHub'a göndermek yayın değildir.** Dokploy'da otomatik yayın kapalı; uygulama hazır imajdan çalışır.
- Yayın: değişikliği commit'le, `site` dalına gönder, sonra `~/gamehost-deploy/deploy.sh kipic` çalıştır. Betik GitHub'daki dalı derler; gönderilmemiş değişiklik yayına çıkmaz.
- Dokploy'da kaynağı GitHub'dan derlemeye geri çevirme, otomatik yayını açma, sunucuda `docker build` çalıştırma.
- Yayından sonra canlı adresin açıldığını denetle.
- Bu kural `site` dalındaki web sitesi (kipic.gamehost.dev) içindir; masaüstü uygulamasının sürümleri ayrıdır.


Kısayolla açılan küçük panel: metin → 1-4 görsel → tıkla, sohbet kutusuna fotoğraf olarak yapıştır (Enter'a basma).
Kullanıcıyla Türkçe konuş. Kararlar ve aşamalar: docs/PLAN.md. Model dosyaları: docs/MODELLER.md.
Görünen her metin `locales/*.json`'da (arayüz `t()`, Rust `t!`); yeni metin eklerken 8 dosyanın hepsine yaz, `cargo test i18n` denetler.

## Komutlar
- `npm run app` geliştirme; `npm run build` arayüz + tip kontrolü
- `npm run app:paket` KIPic.app derleyip açar; Erişilebilirlik ve tepsi denemeleri bununla yapılır.
  "KIPic Yerel" sertifikasıyla imzalanır (`npm run imza:kur`, bir kez), izin derlemeler arasında kalır.
- `npm run dagit` dağıtım paketi (.dmg, motor içinde, geçici imza); ayrıntı docs/DAGITIM.md
- `export PATH="$HOME/.cargo/bin:$PATH"` sonra `cd src-tauri && cargo test`
- Rust rustup ile kurulu; araçları kaynaktan derleyerek kurma (kullanıcı için çok yavaş).

## Tasarım kuralları
- Olabildiğince minimal. Görsel yokken panel tek satır; görsel gelince animasyonla büyür.
- Boş kenar, başlık çubuğu, altlık yok; görseller kenardan kenara.
- Her durum değişimi animasyonlu; `prefers-reduced-motion` korunur.
- Açık, koyu, otomatik tema üçü de kusursuz olmalı.

## Faz sonu
Her faz bitince: doğrula, docs/PLAN.md'de işaretle, commit at, sonra kullanıcıya sonraki faz için
kopyalanabilir devir teslim metnini (kod bloğunda) ve önerilen model + effort değerini ver.
