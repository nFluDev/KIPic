# KIPic planı

Kısayolla açılan küçük pencere: metni yaz, 1-4 görsel üret, tıkla, sohbet kutusuna fotoğraf olarak yapıştır. Enter'a basılmaz.

## Kararlar
- Tauri 2 + Rust; arayüz çatısız TypeScript + Vite.
- Hedef: macOS ve Windows.
- Kısayol: `Cmd+Shift+P` / `Win+Shift+P`, değiştirilebilir. En az bir Ctrl, Shift veya Cmd/Win gerekir; yalnız Shift + yazı tuşu kabul edilmez.
- Tema: açık, koyu, otomatik.
- Görsel kartı: sağ üstte daha fazla, kopyala, indir; sol üstte sabitle; karta tıklamak yapıştırır, sürüklemek dışarı taşır.
- Kaynaklar öncelik sırasıyla denenir: varsayılan Gemini > OpenAI > Cloudflare > Hugging Face > yerel; sıra geliştirici seçeneklerinden sürükle bırakla değişir. Anahtarı olmayan kaynak atlanır, kotası dolan anahtar/kaynak sıradakine bırakır, kota yenilenince öncelikli kaynağa dönülür.
- Hiçbir model indirili gelmez. Anahtar da model de yoksa üretimde uyarı çıkar ve ayarlar açılır.
- Büyük yerel model isteğe bağlı; bu Mac'te (Intel + RX 580) çalıştırılmayacak.
- İstem hangi dilde yazılırsa yazılsın İngilizceye çevrilir; dil bu bilgisayarda algılanır. Yerel çeviri (opus-mt) dil başına indirilir (Faz 6, docs/MODELLER.md); modeli olmayan dilde DeepL, anahtarlı metin modelleri ya da anahtarsız MyMemory.
- Arayüz 8 dilde (en, tr, de, es, ru, ja, zh, ar); ilk açılışta sistem dili, desteklenmiyorsa İngilizce.
- Ücret yok: gömülü anahtar yok, herkes kendi anahtarını girer.

## Aşamalar
| Faz | İçerik | Model | Effort | Durum |
|---|---|---|---|---|
| 0 | Altyapı ve minimal animasyonlu panel | Sonnet 5.5 | medium | bitti |
| 1 | Yapıştır, kopyala, indir; odak dönüşü; menü çubuğu simgesi | Opus 5.5 | high | bitti |
| 2 | Cloudflare üretimi ve çevirisi, anahtar sihirbazı (anahtar sistem anahtar zincirinde) | Sonnet 5.5 | high | bitti |
| 2.5 | Geri bildirim: ayarlar sayfası, logo, odak/kısayol/sürükleme düzeltmeleri, daha iyi model ve istem | Sonnet 5.5 | high | bitti |
| 3 | Yerel model testi, motor, indirme/silme, çeviri (candle + opus-mt) | Opus 5.5 | high | bitti (Intel'de CPU) |
| 3.5 | Kaynaklar: Gemini, OpenAI, Hugging Face, çoklu anahtar, öncelik sırası, geliştirici seçenekleri | Opus 5.5 | high | bitti (uygulama içi deneme kullanıcıda) |
| 4 | İlk açılış: dil, donanım taraması, öneri, öncelik; sistemle başlat (ayarlar ve kısayol kaydedici 2.5'te yapıldı) | Opus 5.5 | medium | bitti (uygulama içi deneme kullanıcıda) |
| 4.5 | Diller: arayüz, hatalar, tepsi menüsü ve loglar 8 dilde; ortak çeviri dosyaları | Opus 5.5 | high | bitti (uygulama içi deneme kullanıcıda) |
| 5 | Paketleme: macOS ve Windows kurulum dosyaları; her dilden çeviri (DeepL, MyMemory) | Opus 5.5 | medium | bitti (kurulu uygulama denemesi kullanıcıda; Windows denenmedi) |
| 6 | Çok dilli yerel çeviri, görsel etkileşimleri (daha fazla, sabitle, sürükle), geçmiş, kota, yerinde güncelleme | Opus 5.5 | high | bitti (uygulama içi deneme kullanıcıda; CI ve Windows denenmedi) |
| 7 | Yayın: GitHub, lisans, sürüm sertifikası, CI sırları, 0.2.0-0.2.2, güncelleme, Apple Silicon | Opus 5.5 | high | bitti (macOS; Windows paketi CI'sız yol bekliyor, kullanıcı denemeleri açık) |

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

Faz 3 kararları:
- Motor: stable-diffusion.cpp `master-1204-682da3a`. Intel Mac'te `scripts/motor-derle.sh` ile derlendi (Metal açık, 6 çekirdekte 21 dk), çıktı `~/Library/Application Support/com.kipic.desktop/engine/{sd-cli,sd-server}`. Windows (Vulkan) ve Apple Silicon'da hazır zip ilk modelle birlikte iner ve açılır.
- Motor `sd-server` olarak ilk üretimde açılır (yalnız 127.0.0.1, rastgele kapı, `--no-media-view`), model bellekte kalır, 3 dk boşta kalınca ve uygulama kapanınca kapanır. Görseller sırayla üretilir.
- RX 580 + Metal: motor çöküyor (ağırlık görünümleri Metal tamponu dışında kalıyor, AMD sürücüsü `setBuffer`'da segfault). `--prediction eps`, eager-load, segmentsiz hesap, paylaşımlı tampon, füzyon kapatma denendi, olmadı. Intel Mac'te `--backend cpu` kullanılır.
- Ölçüm (i5-9400F, CPU, SD-Turbo 512p, 1 adım, TAESD): soğuk ilk görsel 19,5 sn, sonrakiler 9,2-10 sn, bellek 2 GB. Görsel kalitesi SD-Turbo için iyi. Büyük paket (FLUX.2 klein 4B) CPU'da dakikalar sürer; bu Mac için önerilmez, indirilmedi.
- Kaynak sırası: büyük yerel, küçük yerel, Cloudflare; hazır olan ilki seçilir, yerel hata verirse sıradakine geçilir. İpucunda kaynak görünür ("Yapıştır · küçük yerel · …").
- Çeviri kaynağı izler: yerel üretimde opus-mt-tr-en (candle, CPU, ışın araması 4) ile internete çıkılmaz; yerelde zenginleştirme yok. Yerel çeviri yoksa Cloudflare, o da yoksa istem olduğu gibi gider.
- opus-mt sonuçları: "gülen hamam böceği" → "Laughing cockroach", "Düşünen Adam heykeli kahve içiyor" → "The Thinker Man is drinking coffee", deyim düz kalıyor ("kel alaka" → "bald attention"). Süre 0,1-0,6 sn, yükleme 0,3 sn.
- opus-mt ana dalındaki ağırlık eski PyTorch biçiminde (candle okuyamıyor); aynı modelin safetensors dönüşümü (refs/pr/1, sha256 `3f0a37b9…`) indirilir. Elde dönüştürülen dosya bununla birebir aynı çıktı.
- İndirme: adresler commit'e sabit, `.part` ile kaldığı yerden sürer, sha256 ve boyut sınanır, iptal edilebilir. Silme iki tıklama ister ("Sil" → "Silinsin mi?"). Ayarlar'da üç satır: büyük yerel, küçük yerel, yerel çeviri.
- Denendi: motor uçtan uca (Rust testi, gerçek dosyalarla), çeviri örnekleri, ayarlar satırları açık/koyu temada (tarayıcı önizlemesi), Windows `cargo check`. Uygulama içinde yerel üretim ve indirme düğmeleri kullanıcı tarafından denenmedi.

Faz 3.5 kararları:
- Sağlayıcılar: Gemini, OpenAI, Cloudflare, Hugging Face (kullanıcı seçimi; Together, fal, Replicate, Stability, Pollinations eklenmedi). Modeller ve fiyatlar 2026-12-08'de resmi belgelerden doğrulandı:
  - Gemini `generateContent`, anahtar `x-goog-api-key` başlığında. Görsel: `gemini-nano-banana-2.1` → `gemini-3.1-flash-lite-image` → `gemini-3.1-flash-image` (ad tanınmazsa sıradaki), 1:1, `1K`; 1K görsel $0,034 (flash-image $0,067). Görsel çıktının ücretsiz katmanı yok. Metin: `gemini-3.5-flash-lite` (ücretsiz katmanı var), yedek `gemini-3.1-flash-lite`. `gemini-2.5-flash-image` 15 Mart 2027'de kapanıyor.
  - OpenAI `/v1/images/generations`: `gpt-image-2.6-flare` → `gpt-image-2.5-flare` → `gpt-image-2`, 1024², 512p ve altında `low` (~$0,006-0,008), üstünde `medium`, jpeg. Metin: `gpt-5-nano` ($0,05/$0,40 1M jeton), `reasoning_effort: minimal` (tanınmazsa ayarsız). Görseller kuruluş doğrulaması isteyebilir.
  - Hugging Face: FLUX.1 schnell, fal.ai üzerinden yönlendirici kuyruğu (`router.huggingface.co/fal-ai/fal-ai/flux/schnell?_subdomain=queue`, huggingface.js'teki gibi; anahtar yalnız yönlendiriciye gider). ~$0,003/megapiksel. Ücretsiz hesapta aylık kredi yok, PRO'da $2. HF'nin kendi çevirisi yok.
- Çeviri (soru 3): Gemini ve OpenAI görsel modelleri Türkçeyi anlar; zenginleştirme kapalıysa istem olduğu gibi gider, açıksa kendi metin modelleri yazar. Cloudflare kendi gemma'sıyla. Hugging Face için sıradaki anahtarlı metin modeli, yoksa yerel çeviri. Yerel üretimde önce opus-mt (internete çıkılmaz).
- Anahtarlar (soru 4-5): bütün sağlayıcılar anahtar zincirinde tek kayıtta (`com.kipic.desktop` / `keys`, JSON); Faz 2'nin `cloudflare` kaydı ilk okumada taşınıp silinir. Bir sağlayıcıya birden fazla anahtar; sırayla denenir. Kota dolunca anahtar yenilenme anına kadar atlanır (Cloudflare 00:00 UTC, Gemini günlük ~08:00 UTC, dakikalık `retryDelay`, OpenAI/HF kredi 1 sa, yoğunluk `Retry-After`); geçersiz anahtar 1 sa. Bu bilgi `limits.json`'da (yalnız anahtar kimliği), uygulama kapansa da kalır. Arayüze yalnız son 4 karakter gider. Eklerken ücretsiz bir istekle sınanır (model listesi, whoami; Cloudflare'de küçük çeviri).
- Arayüz: Ayarlar'ın sol altında "Geliştirici seçenekleri" (eski "Cloudflare anahtarı…" yerine) aynı panelde ayrı sayfa açar: üstte sürüklenebilir öncelik çipleri (FLIP animasyonu, ok tuşlarıyla da taşınır; anahtarsız çip soluk), altta her sağlayıcı için anahtar listesi, `+` yeni alan açar, kırmızımsı `−` iki tıklamayla siler. Ücretli sağlayıcıda sarımsı `$` (soru 6). "Yerel" tek çip: büyük kuruluysa büyük, değilse küçük; büyük hata verirse küçük.
- Kurulum uyarısı (soru 7): ilk açılış minimal. Ne anahtar ne model varken ayar düğmesinde turuncu nokta, model satırlarında, geliştirici seçeneklerinde ve sağlayıcı başlıklarında turuncu `!`; üretime basınca panel titrer ve ayarlar açılır. Bir kaynak kurulunca işaretler kaybolur, silinirse geri gelir. Anahtarlar kotadaysa uyarı değil kota bildirimi çıkar.
- Sil düğmeleri kırmızımsı, üzerine gelince tam kırmızı; "Silinsin mi?" onayı kaldı.
- Denendi: Rust testleri (hata sınıflandırma, kota anları, sıra normalleştirme, anahtarın arayüze gitmemesi), Windows `cargo check`, tarayıcı önizlemesinde açık/koyu tema, sürükle bırak, uyarı akışı (`?bos` ile boş durum). Gerçek Gemini/OpenAI/HF anahtarıyla denenmedi (anahtar yok). Windows tarafında yeni platforma özgü kod yok; yalnız derlendi, çalıştırılmadı.
- Denendi (kullanıcı): uygulamada geliştirici seçenekleri ve eski Cloudflare anahtarının taşınması (ilk sürümde taşıma kilitleniyordu, 38e6744'te düzeldi).
- Denendi (kullanıcı): uygulama içinde küçük yerel üretim (çalışıyor; kalite beklendiği gibi düşük, Cloudflare daha iyi bulundu), açık panele başka uygulamadan tıklayınca yapıştırma, açılış ve kapanış animasyonu (yanıp sönme yok, "premium" bulundu).
- Henüz denenmedi: uygulama içinde indirme düğmeleri; gerçek Gemini/OpenAI/HF anahtarıyla üretim. Bilgisayar kullanımı aracı KIPic.app'i göremiyor.

Faz 4 kararları:
- İlk açılış ayrı pencere değil: ayarlar gibi panelin içinde tek sayfa (`#welcome`). Satırlar: istem dili (Türkçe / English), "Bu bilgisayar" (tek satır, tamamı ipucunda), öneri ("**Cloudflare** › küçük yerel model") ve tek satır gerekçe, sistemle başlat, "Sonra" / "Kur". Tarama sürerken değerler "Taranıyor…" diye nefes alır.
- Sayfa açıkken Faz 3.5'in turuncu uyarıları gizli (`.welcoming`); sayfa kapanınca (Kur, Sonra, Esc, ayarlar, üretim) uyarılar kaynak yoksa geri gelir. Sayfa nasıl kapanırsa kapansın `onboarded` olur, bir daha kendiliğinden açılmaz; Geliştirici seçenekleri > "İlk kurulum" ile yeniden açılır. Faz 4'ten önceki settings.json'da alan yok, bu yüzden mevcut kurulumda bir kez görünür.
- Öneri otomatik uygulanmaz, "Kur" ile uygulanır: dil, öncelik sırası, sistemle başlat. Önerilen kaynak kurulu değilse kurulacağı yer açılır (Cloudflare: geliştirici seçenekleri, anahtar alanı açık; yerel: ayarlar ve indirme başlar). Kuruluysa panel "Hazır" der ve kapanır. "Sonra" yalnız dili saklar.
- Tarama (src-tauri/src/hardware.rs) yalnız okur, dışarı bir şey gitmez. macOS: `sysctl` (bellek, işlemci, `hw.optional.arm64` ile Rosetta altında da Apple Silicon), `system_profiler SPDisplaysDataType -json` (~0,7 sn). Windows: DXGI bağdaştırıcıları (ayrık bellek; 1 GB altı tümleşik sayılır), `GlobalMemoryStatusEx`, kayıt defterinden işlemci adı.
- Öneri (`advise`, testli): Apple Silicon 16 GB+ → büyük yerel önce, Cloudflare yedek; daha az bellek → Cloudflare önce, küçük yerel yedek. Windows NVIDIA/AMD 8 GB+ ekran belleği ve 16 GB+ bellek → büyük yerel önce; değilse Cloudflare önce. Intel Mac (AMD dahil) her zaman Cloudflare önce (motor CPU'da), 8 GB+ bellekte küçük yerel yedek. API önerisi Cloudflare çünkü ücretsiz katmanı olan tek görsel kaynağı. Sıralar: API önce `cloudflare, gemini, openai, huggingface, local`; yerel önce `local, cloudflare, gemini, openai, huggingface`.
- Bu Mac'in taraması: "Intel Core i5-9400F · AMD Radeon RX 580 8 GB · 16 GB RAM" → Cloudflare › küçük yerel.
- İstem dili `settings.lang` ("tr" varsayılan). English seçilince çeviri atlanır: zenginleştirme kapalıysa istem olduğu gibi gider, açıksa sağlayıcının metin modeli yazar; yerelde opus-mt kullanılmaz (yalnız Türkçeden çevirir). Arayüz dili Faz 4.5'te eklendi (aşağıda).
- Sistemle başlat: `tauri-plugin-autostart` (macOS LaunchAgent, Windows HKCU Run), `--autostart` bayrağıyla açılır; o zaman panel görünmez, menü çubuğunda bekler (ilk kurulum görülmediyse görünür). Doğrusu işletim sisteminde: ayarlar açılırken oradan okunur, reddedilirse anahtar geri döner. Ayarlar'da "Sistemle başlat" anahtarı; ilk açılışta açık önerilir. Varsayılan kapalı.
- Denendi: Rust testleri (öneri kuralları, system_profiler çıktısı), bu Mac'te gerçek tarama, Windows `cargo check` (DXGI, kayıt defteri, bellek), tarayıcı önizlemesinde açık/koyu tema, Kur akışı (`?bos`), ayarlar satırları. `npm run app:paket` derlendi.
- Henüz denenmedi: uygulama içinde ilk açılış ve sistemle başlatma (oturum kapatıp açınca panelin görünmemesi). Windows tarafı yalnız derlendi. Paketli uygulamanın LaunchAgent'ı derleme klasöründeki yolu gösterir; Faz 5'te kurulu yolla yeniden sınanmalı.

Faz 4.5 kararları (diller):
- Bütün metinler `locales/<kod>.json` dosyalarında (düz anahtarlar, `{ad}` yer tutucuları); arayüz (Vite `import.meta.glob`) ve Rust (build.rs ile ikiliye gömülür) aynı dosyaları okur. Yeni dil = yeni dosya; başka hiçbir şey değişmez. `locales/README.md` katkı rehberi (İngilizce, GitHub için); `cargo test i18n` eksik/fazla anahtarı ve yer tutucuyu yakalar. Eksik değer İngilizceye düşer.
- Diller: English (başvuru), Türkçe, Deutsch, Español, Русский, 日本語, 中文 (basitleştirilmiş), العربية. Çeviriler bizim; anadili konuşan biri gözden geçirmedi.
- İki ayar: `settings.ui` (arayüz dili, boş = sistem; sistem dilleri sırayla `sys-locale` ile okunur, ilk desteklenen seçilir, yoksa İngilizce) ve `settings.lang` (istem dili, boş = arayüzle aynı). Faz 4'ün `lang: "tr"` kaydı istem dili olarak kalır. İlk açılış sayfasında tek "Dil" seçimi: arayüzü hemen değiştirir, istem dilini arayüze bağlar. Ayarlar'da "Dil" (Sistem · …) ve "İstem dili" (Aynı · …) ayrı.
- Rust'ta `t!("anahtar", ad = değer)`: hatalar, kota bildirimleri, tepsi menüsü (dil değişince yeniden yazılır) ve loglar arayüz diliyle. İşletim sisteminden gelen ham hata metinleri (dosya, ağ) sistemin dilinde kalır. İç tutarlılık `expect` iletileri İngilizce.
- Öneri gerekçesi Rust'tan anahtar olarak gelir (`advice.*`), dil değişince arayüz yeniden yazar. Sayılar, GB, yüzde, saniye/dakika ve saat `Intl` ile dilin kendi biçiminde; donanım satırı Latin "GB" kalır.
- İstem dili çeviri yolunu belirler: İngilizcede çeviri atlanır; yerel opus-mt yalnız Türkçede; Cloudflare m2m100 yedeği istem dilini kaynak dil olarak alır; dil modeli yönergesi istem dilinin İngilizce adını söyler ("usually written in German, but it may be in any language").
- Arapça sağdan sola: `<html dir="rtl">`, CSS mantıksal özellikler (`inset-inline`, `padding-inline`), kayan parçalar (`--dir`), öncelik çiplerinin sürükleme ve ok tuşları ters yönde, anahtar maskesi ve anahtar alanları soldan sağa.
- Denendi: Rust testleri (dosya tutarlılığı, sistem dili eşleşmesi, geri düşme), Windows `cargo check`, tarayıcı önizlemesinde 8 dilde ayarlar/geliştirici/ilk kurulum sayfaları (taşma ölçüldü, yok), Arapça yön, koyu tema, ayarlardan canlı dil değişimi (`?lang=xx` ile dil denenir).
- Henüz denenmedi: uygulamada dil değişimi, tepsi menüsünün yeniden yazılması, sistem dilinin gerçekten okunması. Diğer diller için yerel çeviri paketi (opus-mt de/es/ru/ja/zh/ar-en) eklenmedi.

Faz 5 kararları (paketleme, çeviri):
- macOS: `npm run dagit` (scripts/dagit.sh) sürüm derlemesi, `.app` + `.dmg`, en düşük macOS 12. Motor `sd-server` paketin içinde (`Contents/MacOS/`, Tauri externalBin); yalnız dağıtım derlemesinde (`src-tauri/dagitim-macos.json`), böylece `cargo test` motorsuz çalışır. Motor yolu önce paketin içi, sonra uygulama verisi.
- Intel motoru `scripts/motor-derle.sh`: `SD_OPENSSL=OFF` (motor yalnız 127.0.0.1'de dinler), x86_64, macOS 12+; sistem dışı kütüphaneye bağlanırsa betik durur. Apple Silicon için önce resmi zip indiriliyordu (`motor-indir.sh`); Faz 7'de dylib'e bağlı olduğu görüldü, artık aynı betikle çapraz derlenir.
- İmza: varsayılan geçici imza; `APPLE_SIGNING_IDENTITY` (+ `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`) verilirse Developer ID ve noterlik. "KIPic Yerel" dağıtımda kullanılmaz. Geçici imzada Gatekeeper "Yine de Aç" ister, Erişilebilirlik izni her sürümde yeniden verilir (docs/DAGITIM.md).
- DMG penceresi `CI=true` ile AppleScript'siz yapılır (Finder otomasyon izni sorulmasın); Uygulamalar kısayolu yine var.
- Sistemle başlat LaunchAgent'ta kaldı: Tauri eklentisi SMAppService sunmuyor ve SMAppService açılış bayrağı geçiremiyor (panelin gizli kalması `--autostart`'a bağlı). DMG'den ya da App Translocation kopyasından açılmışken açılmaz ("Önce Uygulamalar klasörüne taşı"); Uygulamalar'dan açılışta plist başka yolu gösteriyorsa düzeltilir, geliştirme derlemesi dokunmaz.
- Windows: `tauri.windows.conf.json` NSIS, kullanıcı başına kurulum, 8 dilde kurulum ekranı, WebView2 indirici. `.github/workflows/windows.yml` elle başlatılır. Motor ilk modelle iner. Kaldırma `HKCU\…\Run\KIPic` kaydını NSIS kancasıyla siler (`src-tauri/windows/kaldir.nsh`; Windows'ta denenmedi). Yalnız `cargo check` (llvm-rc taklidiyle) geçti.
- Denendi (paket): `npm run dagit` → KIPic_0.1.0_x64.dmg (24 MB; .app 68 MB, motor 60 MB'ın çoğu), geçici imza `codesign --verify --deep --strict` geçti, DMG içinde KIPic.app + Uygulamalar kısayolu, `LSMinimumSystemVersion` 12.0. Paketin içindeki motorla uçtan uca üretim (Rust testi, `KIPIC_ENGINE`): görsel geldi; hız eski motorla aynı (yük altında ~19 sn, boşta ~10 sn). Windows `cargo check` geçti.
- Henüz denenmedi (kullanıcı): DMG'den Uygulamalar'a kurup açma, Gatekeeper "Yine de Aç", Erişilebilirlik izni, kurulu uygulamada sistemle başlatma (oturum kapatıp açınca panel görünmemeli), DMG'den açıkken sistemle başlatmanın reddi. Windows kurulum dosyası hiç üretilmedi.
- Kullanıcı denemeleri (2026-12-09): kurulum + Gatekeeper, Erişilebilirlik ve yapıştırma, dil değişimi, tepsi menüsü, sistem dili, ilk açılış/Kur, indirme ve silme düğmeleri çalışıyor; çeviri çalışıyor. Gerçek Gemini/OpenAI/HF anahtarı ücretsiz sürüm olmadığından denenemedi: yayında issue'lardan izlenecek.
- Denemelerden çıkan düzeltmeler (denenecek: kullanıcı, yeni paketle):
  - Dock: sistemle başlarken Dock'ta görünüp "geçmiş uygulamalar"a düşüyordu. `src-tauri/Info.plist` ile `LSUIElement=true`: uygulama hiçbir zaman Dock'a girmez; yalnız menü çubuğu (o da ayardan kapanır).
  - Çift açılış: kurulu kopya açıkken DMG'deki kopya ikinci uygulama olarak açılıyordu. `tauri-plugin-single-instance` (ikinci kopya kapanır, açık olan panel öne gelir) ve DMG ya da karantinadaki geçici yoldan açılan kopya hiçbir şey başlatmadan yerel bir uyarı gösterip kapanır ("Uygulamalar klasörüne sürükle", 8 dilde, NSAlert).
  - Öncelik çiplerindeki sarı `$` yazı karakteri satır kutusunda yukarı kayıyordu; SVG çizim, çipin tam ortasında.
  - DMG: `scripts/dmg.sh` (dmgbuild + Pillow, ilk seferde `.dmg-araclar/` içine kurulur; Finder/AppleScript izni gerekmez). Arka plan `scripts/dmg-arkaplan.py` ile çizilir: yazısız (8 dilde anlaşılır), amber ok, yumuşak ışık; orta tonlu gri çünkü Finder etiket rengini açık/koyu temaya göre seçer ve değiştirilemez. 1x+2x TIFF. `tauri build` artık yalnız `.app` yapar, `.dmg`'yi `dagit.sh` üretir.
  - Ayarlar sadeleşti: "İstem dili" ayarı kalktı (istem dili her istemde algılanır, arayüz dili yalnız belirsiz kısa metinde ipucu; whatlang ~70 dil, çevirmenler DeepL/m2m100/MyMemory bunun dışındakileri de karşılar). Her ayarın solunda ortalanmış (i) simgesi; üzerine gelince (ya da klavyeyle odaklanınca) arayüz dilinde "ne yapar, kapalıyken ne değişir" ipucu (`tip.*` anahtarları, 8 dilde; geliştirici seçeneklerinde Öncelik, Çeviri, Ücretsiz çeviri de). `settings.lang` alanı silindi (eski kayıtlarda yok sayılır).
- İkinci deneme turu (2026-12-09): paket, DMG penceresi, tek kopya ve DMG uyarısı, (i) ipuçları çalışıyor. Çıkanlar:
  - Dock hâlâ kısa süre görünüyordu: kök neden tao'nun açılışta etkinleştirme politikasını `Regular` yapması (Info.plist'teki `LSUIElement`'i ezer); `setup`te `Accessory` vermek geç kalıyordu. Artık politika `build()` sonrası, `run()` öncesi verilir (`lib.rs`), uygulama hiç Regular olmaz. Denenecek: kullanıcı (oturum kapat/aç).
  - Varsayılan öncelik: Gemini › OpenAI › Hugging Face › Cloudflare › yerel. İlk açılış önerisi (`hardware.rs`) de aynı sıraya hizalandı (anahtarı olmayan kaynak zaten atlanır; "önce" olarak gösterilen kaynak yine ilk kullanılabilir olandır). Kayıtlı eski sıralar değişmez.
  - İndirme %100'e gelince düğme "Kuruluyor…" yazar (doğrulama/açma sürerken, durdurulamaz); Rust son baytta ilerlemeyi kesin gönderir.
  - Ücretsiz çeviri satırından (i) kalktı (adı yeterli).
  - DMG arka planı: sarımsı amber zemin, beyaz bulanık bokeh daireleri, beyaz noktalı ok (Finder etiket rengi açık/koyuda değiştiği için zemin etiket yerinde orta tonda).
- Yerel çeviri yalnız Türkçeydi; Faz 6'da çok dilli oldu.
  - Yerel model silme gerçekten diskten siler (`remove_dir_all`); motor için de aynı.
- Çeviri (kullanıcı isteği): istemin dili whatlang ile yerelde algılanır. whatlang'in "güvenilir" eşiği kısa istemlerde geçilmediği için güven ≥ 0,5 kabul; altında sırayla yazı sistemi (Kiril → ru, Arap → ar, kana → ja, Han → zh; ipucu dili aynı yazıdaysa o), dile özgü harfler (ğ ı ş → tr, ñ → es, ß → de, ã õ → pt, ə → az), yaygın Latin dilleriyle ikinci algı, en son istem dili ayarı. "İstem dili" ayarı sonradan kaldırıldı; ipucu arayüz dili.
- İngilizce algılanan istem çevrilmez (önceden istem dili İngilizceyse atlanıyordu). Cloudflare m2m100 yedeği algılanan dili kaynak alır; opus-mt yalnız Türkçe algılanınca.
- Çevirmen sırası (kendi çevirisi olmayan kaynak, ör. Hugging Face): anahtarlı metin modelleri (zenginleştirebilir) › DeepL › yerel opus-mt › MyMemory › olduğu gibi. Yerel üretimde: opus-mt › DeepL › metin modelleri › MyMemory. Gemini/OpenAI zenginleştirme kapalıyken istemi olduğu gibi alır (her dili anlıyor).
- DeepL yalnız çeviren sağlayıcı (`Provider::Deepl`, öncelik çiplerinde yok): anahtar `:fx` ile bitiyorsa api-free.deepl.com, `/v2/usage` ile sınanır, 456 aylık sınır → 24 sa bekleme. Geliştirici seçeneklerinde "Çeviri" başlığı altında, kurulum uyarısı çıkarmaz.
- MyMemory anahtarsız, günlük ~5.000 karakter, istem başına 500 bayt; günlük sınır dolunca 00:00 UTC'ye kadar denenmez. Ayar `freeTranslate` (varsayılan açık), geliştirici seçeneklerinde anahtarla kapanır; ipucu istemin MyMemory'ye gittiğini söyler. Canlı denendi ("Gülen bir hamam böceği kahve içiyor" → "A smiling cockroach is drinking coffee."); durum alanı bazen metin ("403") geliyor, ona göre okunuyor.
- Denendi: Rust testleri (dil algısı örnekleri, MyMemory cevapları, DeepL adresleri), MyMemory canlı, Windows `cargo check`, tarayıcı önizlemesinde geliştirici seçeneklerinin çeviri bölümü (açık/koyu, Arapça, `?bos`). Gerçek DeepL anahtarıyla denenmedi.

Faz 6 kararları (çok dilli yerel çeviri, görsel etkileşimleri, güncelleme):
- Yerel çeviri dil başına: 41 paket (32 dile özel opus-mt, 4 büyük tc-big: he, lt, zls, zle; gruplar: ROMANCE, gmq, sem, grk; çok dilli mul). Hepsi gerçek çeviriyle denendi; kötü çıkan 25 dil listede yok (docs/MODELLER.md, nedenleriyle). Seçim sırası: dile özel › aile › çok dilli; bellekte tek model; silinen model bellekten de atılır (`forget(id)`). Kurulu model yoksa eski sıra (DeepL, metin modelleri, MyMemory).
- Ayarlar'daki "Yerel çeviri" satırı yalnız özet ("3 dil", "… · çok dilli"; indirme sürerken dolgu); tıklanınca görsellerin yerinde dil listesi: arama (aksansız, dilin kendi adı, arayüz dilindeki adı, İngilizce adı, kodu), her satırda dilin kendi adı + arayüz dilinde adı · boyut (· aile modelinde "ortak: …"), yalnız simge düğmeleri (aşağı ok: indir, dolum aşağıdan yukarı, %100'de nefes alan "Kuruluyor…"; inince onay işareti; çöp kutusu iki tıklamayla siler). Kurulu/inen diller ve arayüz dili ("önerilen") üstte; çok dilli model en altta ayrı satır "Çok dilli · daha düşük kalite". İlerleme satırı yerinde günceller (odak ve kaydırma korunur). Sorusuz büyük indirme yok.
- A soruları varsayılanla uygulandı: (1) çok dilli yedek satırı var; (2) toplam disk uyarısı yok.
- Görsel kartı: sol üstte sabitle (sabitliyken hep görünür, vurgu çerçevesi), sağ üstte daha fazla › kopyala › indir. "Bunun gibi daha fazla": görsel sol üste kayar (FLIP), sabitliler yerinde, kalan kareler ondan çeşitleme (en az 2 kare). Çeşitleme Rust'ta (`sources::vary`): yerel img2img (güç 0,6), Gemini/OpenAI görsel girdisi, Cloudflare `input_image_0`; desteklenmeyen ya da hata veren kaynakta aynı istem yeni tohumla (görünmez yedek). Sabitlenen görsel yeni üretimde yerinde kalır; kapanınca "tut" süresine göre o da silinir. Bütün kareler sabitse "birini çöz" der.
- Sürükle: 6 pikselden kısa hareket tıklama; eşik aşılınca PNG `önbellek/drag/<n>/KIPic-….png`'ye yazılır ve işletim sisteminin sürüklemesi başlar (macOS NSDraggingSession, Windows OLE DoDragDrop + kabuk veri nesnesi). Finder'a bırakınca dosya, sohbete bırakınca fotoğraf. Geçici dosyalar açılışta ve 15 dakikadan eskiyse siler. `drag` crate'i alınmadı: Linux için gtk 0.18 isteyip Tauri'yi 2.12'ye çekiyordu (`icon_templated` kırılıyor); tauri-plugin-drag de aynı crate. Gereken kısım objc2 / windows ile `drag.rs`'de. Panelin pencere sürüklemesi görsellerde çalışmaz.
- İstem geçmişi ↑/↓: yalnız bellekte, en çok 20, tekrar en üste taşınır; "Anında sil" seçiliyken hiç tutulmaz (seçilince temizlenir). Çok satırlı metinde ok önce satırlarda gezer.
- "Yapıştırınca paneli gizle" (varsayılan kapalı): kapalıyken panel ekranda kalır, odak hedefe geçer (macOS'ta uygulama gizlenmez, yalnız etkinliği bırakır), görsel kısa bir nabızla onaylanır.
- Kota: geliştirici seçeneklerinde sağlayıcı başlığında "bugün N" (bu bilgisayarın yerel gününde sayılan görsel; `usage.json`), ipucunda "kalan kotayı sağlayıcı bildirmez" ve belgelenmiş ücretsiz sınır (yalnız Cloudflare: günde 10.000 nöron). Duraklatılan anahtarın yenilenme saati zaten anahtar satırında. Uydurma kalan sayı yok.
- Anahtar hatası bildiriminde "Anahtarı gir" düğmesi: geliştirici seçenekleri açılır, o sağlayıcının yeni anahtar satırı açılıp odaklanır (eskiden sayfa kendiliğinden açılıyordu).
- Güncelleme: tauri-plugin-updater 2.14 (Tauri 2.13'te kaldı), minisign genel anahtarı tauri.conf.json'da, özel anahtar repo dışında; `requireSignedVersion`. Uç nokta derlemede `KIPIC_UPDATE_URL`; yoksa denetim yok. Günde en çok bir kez sessiz denetim, menü çubuğunda "Güncelleme var · 0.x.y" (8 dil), tıklanınca indir/kur/yeniden başlat, ilerleme satırda, hata bildirimle. Sürüm sertifikası "KIPic Release" (`scripts/surum-sertifika.sh`, kullanıcı çalıştırır), `dagit.sh` CI sırrı › anahtar zinciri › geçici imza (uyarı). CI: `.github/workflows/surum.yml` (taslak sürüm). Ayrıntı docs/DAGITIM.md.
- Denendi: Rust testleri (katalog tutarlılığı, seçim sırası, kullanım sayacı, sürükleme adı, veri adresi), 41 çeviri modeli gerçek çeviriyle, yerel img2img uçtan uca (görseller incelendi), Windows `cargo check`, tarayıcı önizlemesinde dil listesi (arama, silme onayı, ilerleme), kart düğmeleri ve "daha fazla" geçişi (`?gorsel=3`), bildirim düğmesi, geçmiş, kota satırı; açık/koyu, Arapça, 8 dilde taşma ölçümü.
- Henüz denenmedi (kullanıcı): uygulamada indirme/silme/çeviri, sürükle-bırak (Finder, WhatsApp, iki ekran), panel açık kalarak yapıştırma, güncelleme (repo yok), CI, Windows. Gemini/OpenAI/Cloudflare görsel girdisi gerçek anahtarla denenmedi.

Faz 7 kararları (yayın):
- Repo: github.com/nFluDev/KIPic, herkese açık. Güncelleme adresi `releases/latest/download/latest.json`.
- Lisans MIT (en yaygın, en kısa, her şeyle uyumlu; Tauri/candle/motor da MIT ya da Apache). Telif "KIPic contributors".
  Pakete giren motorun bileşenleri (MIT, BSD) ve yazı tipi (OFL) lisans metinleriyle THIRD-PARTY-NOTICES.md'de; LICENSE ile
  birlikte paketin Resources klasörüne girer. Modeller pakette yok, lisansları docs/MODELLER.md'de. README İngilizce.
- Sürüm sertifikası "KIPic Release" oluşturuldu (`~/.kipic/`, yaprak `3df006c0…`). `npm run app:paket` de onu kullanır:
  geliştirme paketi ile kurulu sürüm aynı imza gereksinimini taşır, aralarında geçince izin düşmez.
- CI sırları: KIPIC_CERT_P12, KIPIC_CERT_PASSWORD, TAURI_SIGNING_PRIVATE_KEY. Güncelleme anahtarı parolasız üretilmiş;
  TAURI_SIGNING_PRIVATE_KEY_PASSWORD tanımlı değil (boş geçer).
- Soru 2: "Yapıştırınca paneli gizle" varsayılanı açık. `settings.version` (2) ile Faz 6 kayıtlarına bir kez uygulanır;
  sonra kullanıcının seçimi korunur.
- Soru 3: çok dilli "daha düşük kalite" satırı kalır (kendi modeli olmayan diller için tek yerel yol; adı kaliteyi dürüstçe söylüyor).
  Ayrı disk uyarısı yerine Ayarlar'daki özet diskte kaplananı söyler ("3 dil · 0,9 GB"); her satırda boyut zaten var.
- Soru 4: büyük çeviri modelleri (tc-big: he, lt, güney Slav sl/hr/sr…, doğu Slav be…) kalır: o dillerde küçük modeller kötüydü,
  kalite farkı büyük. Bedeli yalnız o dili indiren öder; bellekte tek model durur ve 5 dk kullanılmayınca atılır
  (menü çubuğunda bekleyen uygulama 1 GB tutmaz; yeniden yükleme 0,3-1 sn). Ayrı ayar eklenmedi.
- Yayın durumu (2026-12-09): GitHub Actions hesap faturalama kilidi yüzünden hiç başlamadı ("account is locked due to
  a billing issue"). 0.2.0 ve 0.2.1'in Intel paketleri bu Mac'te `dagit.sh` ile aynı sertifika ve güncelleme anahtarıyla
  derlenip sürümlere yüklendi (taslak denetlendi, sonra yayımlandı). Apple Silicon ve Windows paketleri CI açılınca
  (`gh run rerun`). Intel paketi Apple Silicon'da Rosetta ile çalışır.
- Denendi: yayımlanan DMG'den kurulan 0.2.0'ın imza gereksinimi `certificate leaf = H"3df006c0…"`, 0.2.1 ile aynı;
  0.2.0 açılışta `latest.json`'u okudu (`update.json` yazıldı). Kullanıcıda: menüden güncelleme, izin ve tek kopya.
- Faturalama kilidi GitHub tarafından kaldırılmıyor (kullanıcı, 2026-12-09). Sürümler `npm run surum` (scripts/surum-yerel.sh)
  ile bu Mac'ten çıkar: iki macOS paketi, güncelleme paketleri, latest.json, taslak sürüm. Windows paketi için CI'sız yol
  kararı kullanıcıda (Faz 7 sonu soruları).
- Apple Silicon motoru: resmi zip'teki sd-server `@rpath/libstable-diffusion.dylib`'e bağlıydı (betik reddetti, hiç
  denenmemişti). Artık `motor-derle.sh arm64` ile bu Intel Mac'te statik çapraz derlenir (macOS 12+); `motor-indir.sh` silindi.
- Menü çubuğu simgesi kapalıyken güncelleme hiç görünmüyordu: yeni sürüm bulununca panel ilk açılışta bir kez
  "Güncelleme var · 0.x.y [Kur]" bildirimi gösterir (`update_pending`, `install_update`; önizleme `?guncelleme`).
- Yayında (2026-12-09): v0.2.0 ve v0.2.1 (Intel), v0.2.2 (Intel + Apple Silicon, `npm run surum` ile; taslak denetlendi:
  6 parça + latest.json, iki platform, arm64 ikililer, imza gereksinimi aynı, macOS 12+). Windows paketi hiç üretilmedi.
- Henüz denenmedi (kullanıcı): menüden 0.2.0 → 0.2.1 güncellemesi ve sonrasında izin/tek kopya/sistemle başlat;
  0.2.1 → 0.2.2 (ertesi gün, günlük denetim); paneldeki "Kur" bildirimi (0.2.2'den sonraki ilk sürümde görülür);
  Apple Silicon paketi (makine yok); Windows.
- 2026-12-14: bu Mac'e 0.2.2 (Intel) kuruldu (0.2.0 sistemle başlamış çalışıyordu; değiştirildi, imza aynı, tek kopya açık).
- Web sitesi `site` dalında (repo içinde ayrı, yetim dal): statik tek sayfa, 8 dil, hero'da canlı örnek, indirme
  düğmeleri GitHub API'den son sürümü bulur (Windows paketi çıkınca kendiliğinden görünür). Adres https://kipic.gamehost.dev;
  Dokploy: Dockerfile, konteyner kapısı 8732, HTTPS Dokploy'un Traefik'inde (Let's Encrypt).
  Önizleme: `.claude/launch.json` "site" (worktree `../KIPic-site`).
  Sitede "Neler denendi" tablosu (`status.js`): her deneme sonrası oradaki satırlar, tarih ve sürüm güncellenmeli.
- 2026-12-14: site 22 dilde elle çevrili (`i18n/<kod>.js`; yeni dil: dosya + `site.js` `LANGS`), seçici üst çubukta.
  Sıra: `?lang=` › seçim › tarayıcı dili › İngilizce. Kalan diller Google Çeviri aracı sayfasında açılır (gömülü araç
  alınmadı: üçüncü taraf betik ve çerez); nginx'teki CORS başlığı bunun için. Yeni metin 22 dosyaya da yazılır.
  Aracı sayfası canlıda ancak yayından sonra denenebilir.
- CI: Intel motoru önbelleğe alınır, Intel runner'da ninja kurulur, DMG yalnız Developer ID ile imzalanır (Tauri'nin
  geçici anahtar zinciri o anda silinmiş olur).

Arayüz kararları: pencere çerçevesiz ve saydam (macOSPrivateApi, Mac App Store'a uygun değil), genişlik 520. 1 görsel tam, 2-3 tek sıra, 4 iki sıra. Esc önce görselleri kapatır, sonra gizler.

## Riskler
- stable-diffusion.cpp'nin Intel Mac için hazır sürümü yok; Faz 5'ten beri motor SSL kapalı derlenip pakete giriyor. Apple Silicon paketi bu makinede yapılamadı.
- Güncel motor AMD + Metal'de çöküyor; Intel Mac'te yerel üretim yalnız CPU'da (~10 sn/görsel). GPU için seçenekler: MoltenVK üzerinden Vulkan derlemesi ya da eski bir motor sürümü (ikisi de denenmedi).
- opus-mt deyimleri düz çevirir ("kel alaka").
- Cmd+Shift+P, VS Code ve Firefox kısayollarıyla çakışır.
- Windows tarafı bu makinede denenemez.
- macOS sistemle başlatmayı açınca "Arka plan öğesi eklendi" bildirimi gösterir; LaunchAgent eski yöntem (SMAppService'e geçilmedi, Faz 5 kararları).
- Dağıtım Apple'ın tanımadığı imzalı: Gatekeeper uyarısı ilk kurulumda çıkar (Apple geliştirici hesabı olmadan çözülmez). Erişilebilirlik izni sürüm sertifikasıyla güncellemelerde korunur; sertifika kaybolursa bir kez yeniden verilir.
- Güncelleme özel anahtarı ya da sürüm sertifikası kaybolursa: yayımlanmış sürümler yeni paketi kabul etmez / izin düşer. İkisinin de yedeği gerekir.
- Büyük çeviri modelleri (tc-big) ~1 GB bellek ve Intel'de cümle başına 3-5 sn.
- Kısa istemde dil algısı tahmindir; yanlışsa çeviri yine metin modeli/DeepL'de kendiliğinden düzelir, yalnız m2m100/MyMemory/opus-mt yolunda bozulabilir.
- Gemini/OpenAI model adları ve hata gövdeleri belgelerden yazıldı, gerçek anahtarla sınanmadı; ad tanınmazsa sıradaki modele geçilir. Gemini günlük yenilenmesi yaz saatinde 1 sa geç hesaplanır (08:00 UTC sabit).
- Erişilebilirlik izni: imzasız paket listede görünse de izin almıyor. Sertifika yoksa geçici imza kullanılır ve izin her derlemede yeniden verilir (gerekirse `tccutil reset Accessibility com.kipic.desktop`). `npm run app` terminalden açıldığında izni terminal uygulaması taşır. Dağıtım (Faz 5) için bu yerel sertifika yetmez.
- Faz 3'ün büyük yerel modeli (FLUX.2 klein 4B) şu an Cloudflare'de kullanılan modelle aynı; yerelde daha güzel sonuç beklenmemeli.
- Cmd+V, ANSI V konumundaki tuşla (kod 9) gönderiliyor; Dvorak gibi düzenlerde yanlış harfe denk gelebilir.
