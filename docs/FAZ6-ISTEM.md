# Faz 6 istemi (Opus 5.5, high effort)

Aşağıdaki metin yeni bir oturuma yapıştırılır. Üç parça: A) çok dilli yerel çeviri, B) görsel
etkileşimleri, C) güncelleme ve küçük kolaylıklar. Her parça bitince doğrula ve ayrı commit at.

```
KIPic projesinde (/Users/auren/code/KIPic) Faz 6'yı yap. Önce CLAUDE.md, docs/PLAN.md (özellikle "Faz 5 kararları",
"İkinci deneme turu"), docs/MODELLER.md, docs/DAGITIM.md ve ilgili kaynakları oku. Kullanıcıyla Türkçe konuş.
Kullanıcı: Intel Mac, 2 ekranlı, izin penceresi çıkaracak değişikliklerden kaçın; Erişilebilirlik izni her yeni
derlemede yeniden verilmek zorunda kalıyor (geçici imza), bu C-7'de çözülecek. Ürün global: hiçbir şey tek dile
bağlanmasın, her yeni metin locales/*.json'ın 8 dosyasına (cargo test i18n denetler), ayar ekranı basit kalsın,
kalabalık seçenekleri açılır pencereye topla, yalnız simge düğmeleri kullan. Tasarım kuralları CLAUDE.md'de: minimal,
her durum değişimi animasyonlu (reduced-motion korunur), açık/koyu/otomatik tema kusursuz, Arapça RTL.
Basit hataya yer yok: her parçayı tarayıcı önizlemesinde (npm run dev, ?lang=xx) ve mümkünse paketli uygulamada dene.

=== A) Çok dilli yerel çeviri ===
Bugün yerel çeviri yalnız Türkçe (Helsinki-NLP/opus-mt-tr-en, candle Marian, işlemcide, ~0,3 GB); Ayarlar'da tek satır
"Yerel çeviri (Türkçe)" + indir/sil. Kullanıcı bunu kabul etmiyor: istem hangi dilde yazılırsa yazılsın (dil her
istemde whatlang ile algılanıyor, language.rs) yerelde İngilizceye çevrilebilmeli; mümkün olduğunca çok dil.
A-1. Dil listesi: "Yerel çeviri" satırına tıklayınca küçük bir pencere/panel açılır (mevcut tasarım dili, açık/koyu,
     RTL). Her dil için satır: dil adı (kendi dilinde; arayüz dilindeki adı yan not), boyut, YAZISIZ iki simge düğmesi:
     aşağı ok (indir; ilerleme dolgusu; %100'de "Kuruluyor…" durumu hazır: model.installing) ve çöp (iki tıklamalı onay,
     mevcut mantık). Arama kutusu; indirilmiş ve arayüz diline uyan diller üstte. Ana satırda yalnız özet ("3 dil").
     tip.localTranslate metnini yeni davranışa göre güncelle (8 dil).
A-2. Modeller: önce HF API'sinden gerçek listeyi çıkar. Seçenekler: (a) Helsinki-NLP/opus-mt-{xx}-en her dil için ayrı
     (~0,3 GB), (b) opus-mt-mul-en / ROMANCE-en gibi grup modeller (az dilli, düşük kalite), (c) NLLB-200 / m2m100 tek
     model, 200 dil (candle desteği? ctranslate2 gibi ağır C++ bağımlılığı İSTEMİYORUZ). Önerim: dilleri (a) ile,
     dedicated modeli olmayanları (b) ile kapsa, kararı ölçüme göre ver. Her model için commit'e sabit URL + sha256 +
     boyut (models.rs desenine uy; hash'leri HF API ?blobs=true'dan al, tahmin etme), lisansı docs/MODELLER.md'ye yaz.
A-3. Motor: local_translate.rs Marian'ı Türkçe için yazıldı (kendi SentencePiece unigram'ımız). Diğer opus-mt
     modellerinin yapısı farklılaşabilir (ortak/ayrı vocab, hedef dil belirteci, pytorch_model.bin, config alanları).
     Eklenen HER dilde gerçek çeviri çalıştırıp doğrula (#[ignore]'lı Rust testi, ortam değişkeniyle), kalite/bellek/süre
     ölç. Kalitesiz ya da çalışmayan dili listeye ALMA; neyin neden alınmadığını docs/MODELLER.md'ye yaz.
A-4. Akış: sources.rs any_translation "opus-mt yalnız Türkçe algılanınca". Algılanan dil için kurulu yerel model varsa
     onu kullan; yoksa mevcut sıra (DeepL, metin modelleri, MyMemory). Aynı anda tek model bellekte (kullanılanı tut,
     diğerini at); model silinince bellekten at (translate_service::forget tek modele göre, genelleştir).
A-5. Eski kurulu Türkçe model (klasör "tr") kaybolmasın (geriye uyum ya da göç). Büyük indirme sormadan otomatik
     YAPILMAZ (yalnız arayüz dilindeki model için öneri satırı olabilir).
Cevaplanacak sorular (varsayılanı uygula, kullanıcı itiraz ederse değiştir): 1. Dedicated modeli olmayan diller için
düşük kaliteli mul-en "yedek" satırı sunulsun mu? (Önerim: evet, "çok dilli · daha düşük kalite" diye ayrı satır.)
2. Toplam disk uyarısı? (Önerim: yok, satırda boyut yeter.)

=== B) Görsel etkileşimleri ===
B-1. "Bunun gibi daha fazla üret": her görselin araç çubuğunda (kopyala ve indir düğmelerinin arasında ya da en solda,
     yazısız simge; ipucu arayüz dilinde) yeni bir düğme. Tıklanınca o görsel animasyonla sol üst yuvaya taşınır
     (zaten oradaysa sabit kalır) ve geri kalan görseller ONUN üzerinden üretilir (varyasyon). Kaynakların görüntü
     girişi desteğini araştır ve ölç: yerel sd-server img2img (strength), Gemini görsel düzenleme/girdi, OpenAI images
     edits, Cloudflare img2img modeli, Hugging Face image-to-image. Desteklemeyen kaynakta dürüst yedek: aynı istem +
     yeni tohum (kullanıcıya hangi yolun kullanıldığını gösterme, ama hata verme). Varyasyon gücü sabit makul bir değer;
     ayar ekleme. Panel boyutu/ızgara (1 tam, 2-3 tek sıra, 4 iki sıra) kuralları ve animasyonlar bozulmasın.
B-2. Sabitleme: bir görsel "sabitlenebilir" (aynı düğme alanında küçük iğne simgesi ya da B-1 ile birleşik; sade tut).
     Sabitli görsel yeniden üretimde yerinde kalır, yalnız diğer yuvalar yenilenir. Panel kapanınca keep ayarına göre
     silinir.
B-3. Sürükle-bırak: görseli panelden dışarı sürüklemek (Finder'a bırakınca dosya olarak kaydolur = indirme; sohbet
     kutusuna/mesajlaşma uygulamasına bırakınca fotoğraf olarak yapışır; tıklayarak yapıştırma yine çalışır). Tauri'de
     yerleşik sürükleyerek çıkarma yok: `drag` crate'i / tauri-plugin-drag (macOS+Windows) ya da objc2 ile
     NSDraggingSource değerlendir, kararı gerekçelendir. Geçici dosya adı, PNG, temizlik. Tıklama ile sürükleme ayrımı
     (eşik) net olsun. 2 ekranlı kullanımda denemeden kullanıcıya bırak.

=== C) Güncelleme ve kolaylıklar ===
C-4. Son istemler: metin kutusunda ↑/↓ ile geçmiş istemlere dön (terminal geçmişi gibi). Gizlilik: "Kapanınca metni ve
     görselleri tut" = "Anında sil" ise geçmiş TUTULMAZ; aksi halde yalnız bellekte (uygulama kapanınca silinir), diske
     yazma. Sınır ~20.
C-5. Yapıştırınca otomatik gizle: Ayarlar'a anahtar ("Yapıştırınca paneli gizle", varsayılan KAPALI), (i) ipucuyla
     (tip.* anahtarı, 8 dil).
C-6. Kota göstergesi: sağlayıcılar kalan kotayı çoğunlukla bildirmez; UYDURMA SAYI GÖSTERME. Bildiğimizi göster: kota
     doldu mu (keys.rs paused) ve ne zaman yenilenir (zaten var), ayrıca bugün kaç görsel ürettiğimiz (yerel sayaç,
     gün sınırı UTC değil yerel gün) ve belgelenmiş ücretsiz sınır varsa (Cloudflare gibi) onunla birlikte. Yer:
     geliştirici seçenekleri, sağlayıcı satırı; öncelik çipleri kota dolunca zaten soluk.
C-7. Güncelleme denetimi ve YERİNDE güncelleme, Erişilebilirlik izni silinmeden:
     - tauri-plugin-updater (Tauri 2); güncelleme imzası için minisign anahtar çifti (özel anahtar repo'ya GİRMEZ; CI
       sırrı), sürüm bildirimi GitHub Releases'te latest.json. Henüz uzak depo yok: kullanıcıdan repo adresini iste
       (soru olarak), yoksa uç noktayı yapılandırılabilir bırak ve ayrıntıyı docs/DAGITIM.md'ye yaz.
     - Arka planda günde en çok bir kez sessiz denetim; yeni sürümde menü çubuğu menüsünde "Güncelleme var · 0.x.y" satırı
       (8 dil), tıklanınca indir + yerine kur + yeniden başlat, ilerleme/hata bildirimi. Sormadan otomatik kurma YOK.
     - İZİN SORUNU: macOS TCC izni kod imzasının "designated requirement"ına bağlı; geçici (ad-hoc) imzada her sürümde
       cdhash değişir, izin sıfırlanır. Çözüm: her sürümü AYNI kendi imzalı sertifikayla imzala (leaf certificate hash
       sabit olsun; scripts/imza-kur.sh "KIPic Yerel" sertifikası bunun yerel örneği). Dağıtım betiği (scripts/dagit.sh) ve
       CI için "sürüm sertifikası" akışı tasarla: sertifikayı .p12 olarak CI sırrından al, bu yoksa geçici imzaya dön ve
       uyar. `codesign -d -r-` ile iki ardışık sürümün designated requirement'ının aynı olduğunu ÖLÇ ve belgele;
       aynıysa izin korunur. Gatekeeper uyarısı (Apple Developer ID olmadan) yine çıkar, bunu dürüstçe docs/DAGITIM.md'ye
       yaz. Güncelleme sonrası LaunchAgent yolu (login::refresh) ve tek kopya mantığı bozulmasın.
     - Windows: NSIS güncelleyici akışı, denemeden yalnız cargo check.
C-8. İlk hata yardımcısı: anahtar geçersiz/eksik hatasında (bildirimde) "Anahtarı gir" düğmesi: geliştirici seçeneklerini
     açıp ilgili sağlayıcının anahtar alanını odaklasın (error.keyInvalid / error.noKey akışları).

Faz sonu (CLAUDE.md): doğrula (cargo test, npm run build, Windows cargo check, arayüz önizlemesi açık/koyu/Arapça/8 dil),
docs/PLAN.md + docs/MODELLER.md + docs/DAGITIM.md güncelle, her parça için ayrı commit (sonuna "Co-Authored-By: Claude Opus
5.5 <noreply@anthropic.com>"), sonra kullanıcıya uygulama içi deneme listesini numaralı ver (kurulu uygulamada indirme/
silme/çeviri, sürükle-bırak, güncelleme, izin korunumu). Kullanıcı Faz 5'te denemeleri sona bırakmayı sevdi: denemeleri
en sonda tek listede iste. Devir teslim metnini (sonraki faz için) kod bloğunda ver.
```
