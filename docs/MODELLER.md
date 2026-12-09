# Yerel modeller

Boyutlar ve sha256 Hugging Face ve GitHub'dan 2026-12-08'de sorgulandı; adresler commit'e sabit (src-tauri/src/models.rs).
Dosyalar `~/Library/Application Support/com.kipic.desktop/models/<paket>/` altında.

## Küçük paket `small` (2,03 GB) · bu Mac'te kurulu
| Dosya | Kaynak | Boyut | Lisans |
|---|---|---|---|
| sd_turbo-f16-q8_0.gguf | huggingface.co/Green-Sky/SD-Turbo-GGUF | 2,02 GB | Stability AI Community |
| taesd.safetensors (diffusion_pytorch_model.safetensors) | huggingface.co/madebyollin/taesd | 9,8 MB | MIT |

Ayar: 1 adım, CFG 1.0, Euler a, en çok 512p. Intel Mac CPU'da ~10 sn/görsel.

## Büyük paket `large` (5,21 GB) · indirilmedi
| Dosya | Kaynak | Boyut | Lisans |
|---|---|---|---|
| flux-2-klein-4b-Q4_0.gguf | huggingface.co/leejet/FLUX.2-klein-4B-GGUF | 2,46 GB | Apache-2.0 |
| Qwen3-4B-Q4_K_M.gguf | huggingface.co/unsloth/Qwen3-4B-GGUF | 2,50 GB | Apache-2.0 |
| full_encoder_small_decoder.safetensors | huggingface.co/black-forest-labs/FLUX.2-small-decoder | 0,25 GB | Apache-2.0 |

Ayar: 4 adım, CFG 1.0, en çok 1024p. GPU'suz Mac'te önerilmez.

## Motor `engine`
github.com/leejet/stable-diffusion.cpp `master-1204-682da3a`:
- Windows: sd-master-682da3a-bin-win-vulkan-x64.zip (32,5 MB), ilk modelle iner. Denenmedi.
- Apple Silicon: sd-master-682da3a-bin-Darwin-macOS-26.7.2-arm64.zip (48,0 MB) yalnız geliştirme derlemelerinde iner. Denenmedi.
- Intel Mac: hazır sürüm yok; `scripts/motor-derle.sh` (~20 dk) OpenSSL kapalı derler, `npm run dagit` pakete koyar. AMD + Metal çöküyor, CPU kullanılır.
- Dağıtım paketinde (macOS) motor uygulamanın içinde gelir; iki mimari de `scripts/motor-derle.sh` ile derlenir (Apple Silicon'da çalıştırılarak denenmedi).

## Yerel çeviri (opus-mt, Marian · candle)
Dil başına indirilir: Ayarlar › Yerel çeviri › dil listesi. İstemin dili algılanır; kurulu modellerden dile özel ›
dil ailesi › çok dilli sırasıyla seçilir (`translate_service::candidates`). Bellekte aynı anda tek model durur.
Faz 3-5'in `models/tr` klasörü açılışta `models/mt-tr` olur (aynı dosyalar, aynı commit).

Seçim (A-2): her dile ayrı `opus-mt-xx-en` (temel, ~0,3 GB, ~0,3 GB bellek, Intel CPU'da cümle başına 1-2 sn).
Temel model kötü çıkan dillerde aynı ailenin büyük modeli `opus-mt-tc-big-*` (~0,48 GB, ~1,05 GB bellek, 3-5 sn).
NLLB/m2m100 (yalnız yüksek kaliteli sürümü 1,3 GB+ ve kısıtlı lisanslı) ve ctranslate2 alınmadı.
Ağırlıklar SFconvertbot'un safetensors dönüşümü (`refs/pr/N`), commit'e sabit. Boyut ve sha256 Hugging Face API'sinden
(`/api/models/<depo>/revision/<commit>?blobs=true`, 2026-12-09); `model.safetensors` sha256 ile, diğerleri boyutla sınanır.

Deneme (A-3): `KIPIC_MT_ROOT=<klasör> cargo test sample_translations -- --ignored --nocapture` (`KIPIC_MT_ONLY`, `KIPIC_MT_LANGS`).
İki cümle, her dilde: "kırmızı bir evin çatısında kahve içen gülen bir kedi", "gece fırtınalı denizde küçük bir tekne".
Süre ilk cümlenin (hata ayıklama derlemesi, candle opt-level 3, Intel i5-9400F), bellek model yüklenince artan RSS.

| Paket | Diller | Depo (Helsinki-NLP/…) | Commit | Boyut | Bellek | Lisans | Örnek (1. cümle) |
|---|---|---|---|---|---|---|---|
| `mt-af` | af | opus-mt-af-en | `a650723` | 299 MB | 296 MB | Apache-2.0 | af: A laughing cat that drinks coffee on the roof of a red house (2.20 sn) |
| `mt-ar` | ar | opus-mt-ar-en | `0a22ca0` | 311 MB | 308 MB | Apache-2.0 | ar: A cat laughs and drinks coffee on a red roof. (2.43 sn) |
| `mt-bg` | bg | opus-mt-bg-en | `a8ccc2c` | 309 MB | 306 MB | Apache-2.0 | bg: A laughing cat drinks coffee on the roof of a red house (1.90 sn) |
| `mt-bn` | bn | opus-mt-bn-en | `929b490` | 313 MB | 310 MB | Apache-2.0 | bn: A happy cat drinking coffee on the roof of the red house (2.16 sn) |
| `mt-cs` | cs | opus-mt-cs-en | `8e69000` | 309 MB | 308 MB | Apache-2.0 | cs: Laughing cat drinking coffee on the roof of a red house (2.20 sn) |
| `mt-da` | da | opus-mt-da-en | `4f28134` | 302 MB | 299 MB | Apache-2.0 | da: a laughing cat drinking coffee on the roof of a red house (1.83 sn) |
| `mt-de` | de | opus-mt-de-en | `8be33f0` | 300 MB | 298 MB | Apache-2.0 | de: a laughing cat drinking coffee on the roof of a red house (1.52 sn) |
| `mt-eo` | eo | opus-mt-eo-en | `b86e0ec` | 302 MB | 299 MB | Apache-2.0 | eo: laughing cat is drinking coffee on the roof (0.92 sn) |
| `mt-es` | es | opus-mt-es-en | `d7a4e7e` | 314 MB | 313 MB | Apache-2.0 | es: a laughing cat who drinks coffee on the roof (1.05 sn) |
| `mt-et` | et | opus-mt-et-en | `663c5fc` | 302 MB | 299 MB | Apache-2.0 | et: The laughing cat drinks coffee on the roof of the red house (1.75 sn) |
| `mt-fi` | fi | opus-mt-fi-en | `97f67c6` | 303 MB | 301 MB | Apache-2.0 | fi: A laughing cat drinks coffee on the roof (0.89 sn) |
| `mt-fr` | fr | opus-mt-fr-en | `c4aed37` | 303 MB |  | Apache-2.0 |  |
| `mt-hu` | hu | opus-mt-hu-en | `45169fa` | 309 MB | 306 MB | Apache-2.0 | hu: a laughing cat drinking coffee on a red house top (1.20 sn) |
| `mt-id` | id | opus-mt-id-en | `947e42c` | 293 MB | 289 MB | Apache-2.0 | id: A laughing cat who drinks coffee on the roof of a red house (1.49 sn) |
| `mt-it` | it | opus-mt-it-en | `3a1b763` | 347 MB | 343 MB | Apache-2.0 | it: a cat laughing and drinking coffee on the roof of a red house (2.41 sn) |
| `mt-ja` | ja | opus-mt-ja-en | `3fb7017` | 306 MB | 302 MB | Apache-2.0 | ja: A laughing cat drinking coffee on the roof of a red house (2.14 sn) |
| `mt-ko` | ko | opus-mt-ko-en | `242c8bc` | 315 MB | 313 MB | Apache-2.0 | ko: A laughing cat who drinks coffee on a red house roof. (2.13 sn) |
| `mt-lv` | lv | opus-mt-lv-en | `a573996` | 300 MB | 297 MB | Apache-2.0 | lv: laughing cat drinks coffee on red house roof (1.61 sn) |
| `mt-mk` | mk | opus-mt-mk-en | `1bf786a` | 309 MB | 306 MB | Apache-2.0 | mk: A smiling cat drinking coffee on the roof of a red house (2.19 sn) |
| `mt-ml` | ml | opus-mt-ml-en | `e1f8b07` | 312 MB | 310 MB | Apache-2.0 | ml: The cat that drinks coffee in the red house (1.37 sn) |
| `mt-nl` | nl | opus-mt-nl-en | `aba87d1` | 319 MB | 317 MB | Apache-2.0 | nl: A smiling cat drinking coffee on the roof of a red house (2.29 sn) |
| `mt-pl` | pl | opus-mt-pl-en | `188c2f2` | 311 MB | 308 MB | Apache-2.0 | pl: laughing cat drinking coffee on the roof of a red house (1.93 sn) |
| `mt-ru` | ru | opus-mt-ru-en | `a64ede1` | 311 MB | 308 MB | CC-BY-4.0 | ru: A laughing cat drinks coffee on the roof of a red house (2.19 sn) |
| `mt-sk` | sk | opus-mt-sk-en | `2a2c855` | 304 MB | 301 MB | Apache-2.0 | sk: laughing cat drinks coffee on the roof of red house (1.43 sn) |
| `mt-sn` | sn | opus-mt-sn-en | `151c2a7` | 306 MB | 304 MB | Apache-2.0 | sn: A little cat laughing at coffee on a red roof (1.62 sn) |
| `mt-sv` | sv | opus-mt-sv-en | `8f12539` | 297 MB | 292 MB | Apache-2.0 | sv: a laughing cat drinking coffee on the roof of a red house (1.89 sn) |
| `mt-th` | th | opus-mt-th-en | `5f8dcc0` | 310 MB | 308 MB | Apache-2.0 | th: The cat laughed, and had coffee on the red roof (1.75 sn) |
| `mt-tl` | tl | opus-mt-tl-en | `9b403ac` | 298 MB | 293 MB | Apache-2.0 | tl: a laughing cat drinking coffee on a red - house roof (1.76 sn) |
| `mt-tr` | tr | opus-mt-tr-en | `b82ca01` | 309 MB | 306 MB | Apache-2.0 | tr: A smiling cat drinking coffee on the roof of a red house (1.98 sn) |
| `mt-uk` | uk | opus-mt-uk-en | `dd9f525` | 308 MB | 306 MB | Apache-2.0 | uk: A laughing cat drinks coffee on a red roof (1.38 sn) |
| `mt-vi` | vi | opus-mt-vi-en | `0ac68eb` | 291 MB | 286 MB | Apache-2.0 | vi: A smiling cat drinking coffee on a red roof. (1.52 sn) |
| `mt-zh` | zh | opus-mt-zh-en | `fd5d2c8` | 314 MB | 313 MB | CC-BY-4.0 | zh: A funny cat drinking coffee on the roof of a red house. (2.17 sn) |
| `mt-he` | he | opus-mt-tc-big-he-en | `134c5a8` | 479 MB | 1062 MB | CC-BY-4.0 | he: Laughing cat drinking coffee on roof of red (3.25 sn) |
| `mt-lt` | lt | opus-mt-tc-big-lt-en | `19488d4` | 475 MB | 1052 MB | CC-BY-4.0 | lt: A laughing cat drinks coffee on the roof of a red house (4.55 sn) |
| `mt-el` | el | opus-mt-grk-en | `ac5f749` | 226 MB | 221 MB | Apache-2.0 | el: a cat laughing and drinking coffee on a red house (1.82 sn) |
| `mt-romance` | pt, ro, ca, es, it, fr | opus-mt-ROMANCE-en | `362fc13` | 314 MB | 311 MB | Apache-2.0 | pt: a cat laughing drinking coffee on a red house roof (1.80 sn) |
| `mt-gmq` | no, da, sv | opus-mt-gmq-en | `f7bf232` | 299 MB | 296 MB | Apache-2.0 | no: a smiling cat who drinks coffee on the roof (1.03 sn) |
| `mt-sem` | am, ar | opus-mt-sem-en | `ccb96f0` | 307 MB | 306 MB | Apache-2.0 | am: A funny cat drinking coffee on a red roof (1.18 sn) |
| `mt-zls` | sl, hr, sr, bg, mk | opus-mt-tc-big-zls-en | `c52478f` | 478 MB | 1060 MB | CC-BY-4.0 | sl: Smiling Cat Drinks Coffee on the Roof (3.36 sn) |
| `mt-zle` | be, uk, ru | opus-mt-tc-big-zle-en | `09a40f7` | 481 MB | 1068 MB | CC-BY-4.0 | be: The Laughing Cat Drinks Coffee on the Roof (4.28 sn) |
| `mt-mul` | (hepsi) | opus-mt-mul-en | `b48cbfd` | 312 MB | 310 MB | Apache-2.0 | zu: a funny cat drinking coffee in a red house (1.28 sn) |

Toplam (hepsi indirilirse) 13,2 GB. Lisanslar: Apache-2.0; `ru`, `zh` ve `tc-big` modelleri CC-BY-4.0 (atıf: Helsinki-NLP,
OPUS-MT / Tatoeba Challenge, Tiedemann & Thottingal 2020). Modeller uygulamayla dağıtılmaz, kullanıcı Hugging Face'ten indirir.

Grup modeli olan dillerde kendi modeli önce gelir: `mt-romance` pt, ro, ca için tek seçenek; es/it/fr kendi modelleri
kurulu değilse onu kullanır. `mt-zls` sl, hr, sr için; `mt-zle` be için (uk, ru'nun kendi modelleri daha hafif).

### Listeye girmeyenler
| Dil | Denenen | Neden |
|---|---|---|
| az | az, trk | anlamsız ("we're going to make a guinet of wine") |
| ca (kendi) | ca | "A cat river…"; yerine `mt-romance` |
| cy | cy | "Machine laughs at tea- red" |
| hy | hy | "The coffee tree drinks from the red house" |
| ka | ka | "Zbigniew Cats on the Red House" |
| mr | mr | uyduruyor ("In the early 20th century, a violent earthquake…") |
| pa | pa | anlam kayıyor ("Those who live on the roof of a red home") |
| hi | hi, inc | "The cat cooked at a red house"; inc kediyi düşürüyor |
| gu, ne, or, si | inc | kısmi ya da anlamsız (si en iyisi, yine yarım) |
| ur | ur | "The red house laughs heavily on a long roof" |
| fa | iir | anlamsız, İncil diline kayıyor |
| km | mkh | anlamsız (vi aynı modelde iyi ama kendi modeli var) |
| kn, ta, te | dra | anlamsız |
| uz, tk | trk | anlamsız |
| yi | gmw | anlamsız |
| la | ROMANCE, itc | İncil diline kayıyor |
| zu | alv, bnt, nic | anlamsız; çok dilli model daha iyi ("a funny cat drinking coffee in a red house") |
| el (büyük) | tc-big-el | iyi ama `grk` (0,22 GB) yeterli |
| hr, sr (tc-big-sh) | tc-big-sh | `tc-big-zls` aynı kalitede ve sl, bg, mk'yi de kapsıyor |
| ar, tr, ko (büyük) | tc-big-* | temel model aynı kalitede, üç kat hafif |

Bu diller (ve whatlang'in algılayıp listede olmayan jv, my, ak) çok dilli modelle ya da sıradaki çevirmenle (DeepL, metin
modelleri, MyMemory) çevrilir. Çok dilli model (`mt-mul`) gerçekten zayıf: Avrupa dillerinde anlam çoğunlukla kalıyor
(sl, hr, sr, he, be, zu), Hint ve Türk dillerinde çoğu zaman anlamsız. Bu yüzden ayrı satırda "daha düşük kalite" yazar.

## Görsel çeşitleme ("Bunun gibi daha fazla", B-1)
| Kaynak | Yol | Durum |
|---|---|---|
| Yerel motor | sd-server `/sdapi/v1/img2img` (`init_images`, `denoising_strength` 0,6; küçük modelde 2, büyükte 6 adım) | denendi: kompozisyon ve renk korunuyor; 512p ~30 sn (txt2img ~16-27 sn) |
| Gemini | `generateContent`, görsel `inlineData` + metin | belgelerden; gerçek anahtarla denenmedi |
| OpenAI | `/v1/images/edits` çok parçalı `image[]` | belgelerden; denenmedi |
| Cloudflare | flux-2-klein `input_image_0` (çok parçalı) | belgelenmemiş alan; hata verirse yedek yol |
| Hugging Face | görsel girdisi yok (Inference Providers metinden görsel) | her zaman yedek yol |

Yedek yol: aynı istem yeni tohumla, hata gösterilmez ve hangi yolun kullanıldığı arayüzde görünmez. Bir kaynak görsel
girdisinde anahtar/kota dışı hata verirse oturum boyunca o kaynakta bir daha denenmez (log'a yazılır).
