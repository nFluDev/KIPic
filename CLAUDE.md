# CLAUDE.md

## Yayın kuralı (zorunlu, 29 Aralık 2026'dan beri)

- **Sunucuda derleme yapılmaz.** İmaj geliştiricinin Mac'inde derlenip sunucuya gönderilir.
- **GitHub'a göndermek yayın değildir.** Dokploy'da otomatik yayın kapalı; uygulama hazır imajdan çalışır.
- Yayın: değişikliği commit'le, `site` dalına gönder, sonra `~/gamehost-deploy/deploy.sh kipic` çalıştır. Betik GitHub'daki dalı derler; gönderilmemiş değişiklik yayına çıkmaz.
- Dokploy'da kaynağı GitHub'dan derlemeye geri çevirme, otomatik yayını açma, sunucuda `docker build` çalıştırma.
- Yayından sonra canlı adresin açıldığını denetle.
