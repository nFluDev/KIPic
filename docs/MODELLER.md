# Model testi indirme listesi

Boyutlar Hugging Face ve GitHub'dan 2026-12-08'de sorgulandı. Henüz hiçbiri indirilmedi.

## Küçük paket (yaklaşık 2,3 GB)
| Dosya | Kaynak | Boyut | Lisans |
|---|---|---|---|
| sd_turbo-f16-q8_0.gguf | huggingface.co/Green-Sky/SD-Turbo-GGUF | 2,02 GB | Stability AI Community |
| TAESD (hızlı çözücü) | huggingface.co/madebyollin/taesd | ~0,01 GB | MIT |
| opus-mt-tr-en (çeviri) | huggingface.co/Helsinki-NLP/opus-mt-tr-en | 0,31 GB | Apache-2.0 |

## Büyük paket (yaklaşık 5,2 GB)
| Dosya | Kaynak | Boyut | Lisans |
|---|---|---|---|
| flux-2-klein-4b-Q4_0.gguf | huggingface.co/leejet/FLUX.2-klein-4B-GGUF | 2,46 GB | Apache-2.0 |
| Qwen3-4B-Q4_K_M.gguf | huggingface.co/unsloth/Qwen3-4B-GGUF | 2,50 GB | Apache-2.0 |
| full_encoder_small_decoder.safetensors | huggingface.co/black-forest-labs/FLUX.2-small-decoder | 0,25 GB | Apache-2.0 |

Alternatif: Z-Image Turbo Q4_K (3,86 GB) + aynı Qwen3 + VAE (boyutu doğrulanmadı).

## Motor
github.com/leejet/stable-diffusion.cpp: Intel Mac için hazır sürüm yok, kaynaktan derlenecek (C++, süre ölçülmedi).

## Diğer diller
opus-mt es/de/fr/ru/zh-en paketleri de yaklaşık 0,3 GB (Apache-2.0 veya CC-BY-4.0).
