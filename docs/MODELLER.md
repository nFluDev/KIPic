# Yerel modeller

Boyutlar ve sha256 Hugging Face ve GitHub'dan 2026-12-08'de sorgulandı; adresler commit'e sabit (src-tauri/src/models.rs).
Dosyalar `~/Library/Application Support/com.kipic.desktop/models/<paket>/` altında.

## Küçük paket `small` (2,03 GB) · bu Mac'te kurulu
| Dosya | Kaynak | Boyut | Lisans |
|---|---|---|---|
| sd_turbo-f16-q8_0.gguf | huggingface.co/Green-Sky/SD-Turbo-GGUF | 2,02 GB | Stability AI Community |
| taesd.safetensors (diffusion_pytorch_model.safetensors) | huggingface.co/madebyollin/taesd | 9,8 MB | MIT |

Ayar: 1 adım, CFG 1.0, Euler a, en çok 512p. Intel Mac CPU'da ~10 sn/görsel.

## Yerel çeviri `tr` (0,31 GB) · bu Mac'te kurulu
| Dosya | Kaynak | Boyut | Lisans |
|---|---|---|---|
| config.json, vocab.json, source.spm | huggingface.co/Helsinki-NLP/opus-mt-tr-en | 2,4 MB | Apache-2.0 |
| model.safetensors (refs/pr/1) | aynı depo | 306,7 MB | Apache-2.0 |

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
- Apple Silicon: sd-master-682da3a-bin-Darwin-macOS-26.7.2-arm64.zip (48,0 MB). Denenmedi.
- Intel Mac: hazır sürüm yok; `scripts/motor-derle.sh` (~20 dk) OpenSSL kapalı derler, `npm run dagit` pakete koyar. AMD + Metal çöküyor, CPU kullanılır.
- Dağıtım paketinde (macOS) motor uygulamanın içinde gelir; Apple Silicon paketi `scripts/motor-indir.sh` ile (denenmedi).

## Diğer diller
Arayüz 8 dilde (Faz 4.5), yerel çeviri yalnız Türkçe. opus-mt de/es/ru/ja/zh/ar-en paketleri de yaklaşık 0,3 GB (Apache-2.0 veya CC-BY-4.0); henüz katalogda değil. O dillerde yerel üretimde istem anahtarlı bir metin modeliyle çevrilir, o da yoksa olduğu gibi gider.
