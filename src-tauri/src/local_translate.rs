//! Yerel çeviri: opus-mt (Marian) modeli candle ile, işlemcide çalışır.
//!
//! Dosyalar Hugging Face'teki haliyle kullanılır: config.json, vocab.json,
//! source.spm, pytorch_model.bin. Sözcük parçalama (SentencePiece unigram)
//! burada yazıldı; ayrı bir C++ kitaplığı derlemek gerekmesin.

use std::{collections::HashMap, fs, path::Path};

use crate::i18n::t;

use candle_core::{DType, Device, Tensor, D};
use candle_nn::VarBuilder;
use candle_transformers::models::marian::{Config, MTModel};

/// Işın araması genişliği: düz (greedy) çeviriden belirgin daha iyi, hâlâ hızlı.
const BEAM: usize = 4;
/// Modele giden en fazla parça; konum tablosu 512.
const MAX_INPUT: usize = 256;

type Error = String;

fn err(e: impl std::fmt::Display) -> Error {
    e.to_string()
}

/// SentencePiece unigram modeli: parçalar ve puanları (source.spm'den).
pub struct Pieces {
    scores: HashMap<String, f32>,
    longest: usize,
    unknown_score: f32,
}

/// Protobuf'tan yalnız gereken alanlar okunur (ModelProto.pieces: 1 → piece: 1, score: 2).
fn varint(data: &[u8], at: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *data.get(*at)?;
        *at += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

/// (alan numarası, tel türü, değer ya da gövde) üçlüleri.
fn fields(data: &[u8]) -> Option<Vec<(u64, &[u8], u64)>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < data.len() {
        let key = varint(data, &mut at)?;
        let (field, wire) = (key >> 3, key & 7);
        match wire {
            0 => out.push((field, &data[0..0], varint(data, &mut at)?)),
            1 => {
                out.push((field, data.get(at..at + 8)?, 0));
                at += 8;
            }
            2 => {
                let len = varint(data, &mut at)? as usize;
                out.push((field, data.get(at..at + len)?, 0));
                at += len;
            }
            5 => {
                out.push((field, data.get(at..at + 4)?, 0));
                at += 4;
            }
            _ => return None,
        }
    }
    Some(out)
}

impl Pieces {
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let mut scores = HashMap::new();
        for (field, body, _) in fields(data).ok_or_else(|| t!("error.localTranslate.read", file = "source.spm"))? {
            if field != 1 {
                continue;
            }
            let (mut piece, mut score, mut kind) = (None, 0f32, 1u64);
            for (f, value, number) in fields(body).ok_or_else(|| t!("error.localTranslate.read", file = "source.spm"))? {
                match f {
                    1 => piece = std::str::from_utf8(value).ok(),
                    2 if value.len() == 4 => score = f32::from_le_bytes(value.try_into().unwrap()),
                    3 => kind = number,
                    _ => {}
                }
            }
            // 1 normal, 4 kullanıcı tanımlı; denetim ve bilinmeyen parçalar eşleşmez.
            if let (Some(piece), 1 | 4) = (piece, kind) {
                scores.insert(piece.to_string(), score);
            }
        }
        if scores.is_empty() {
            return Err(t!("error.localTranslate.empty", file = "source.spm"));
        }
        let longest = scores.keys().map(|p| p.chars().count()).max().unwrap_or(1);
        let lowest = scores.values().copied().fold(f32::INFINITY, f32::min);
        Ok(Self { scores, longest, unknown_score: lowest - 10.0 })
    }

    /// En olası parçalama (Viterbi). Hiçbir parçaya uymayan harf tek başına kalır.
    pub fn split(&self, text: &str) -> Vec<String> {
        let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            return Vec::new();
        }
        let chars: Vec<char> = format!("▁{}", line.replace(' ', "▁")).chars().collect();
        let n = chars.len();
        let mut best = vec![(f32::NEG_INFINITY, 0usize); n + 1];
        best[0].0 = 0.0;
        for start in 0..n {
            let base = best[start].0;
            if base == f32::NEG_INFINITY {
                continue;
            }
            let mut piece = String::new();
            for end in start + 1..=n.min(start + self.longest) {
                piece.push(chars[end - 1]);
                let score = match self.scores.get(&piece) {
                    Some(&s) => s,
                    None if end == start + 1 => self.unknown_score,
                    None => continue,
                };
                if base + score > best[end].0 {
                    best[end] = (base + score, start);
                }
            }
        }
        let mut out = Vec::new();
        let mut end = n;
        while end > 0 {
            let start = best[end].1;
            out.push(chars[start..end].iter().collect());
            end = start;
        }
        out.reverse();
        out
    }
}

pub struct Translator {
    model: MTModel,
    config: Config,
    pieces: Pieces,
    vocab: HashMap<String, u32>,
    words: Vec<String>,
    unknown: u32,
    device: Device,
}

impl Translator {
    pub fn load(dir: &Path) -> Result<Self, Error> {
        let read = |name: &str| fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"));
        let config: Config = serde_json::from_slice(&read("config.json")?).map_err(err)?;
        let vocab: HashMap<String, u32> = serde_json::from_slice(&read("vocab.json")?).map_err(err)?;
        let pieces = Pieces::parse(&read("source.spm")?)?;
        let mut words = vec![String::new(); vocab.values().max().map_or(0, |&m| m as usize + 1)];
        for (word, &id) in &vocab {
            words[id as usize] = word.clone();
        }
        let unknown = *vocab.get("<unk>").ok_or("vocab.json'da <unk> yok")?;
        let device = Device::Cpu;
        let weights = dir.join("pytorch_model.bin");
        let vb = if dir.join("model.safetensors").exists() {
            // Güvenli: dosya yalnız okunur, salt bellek eşlemesi.
            unsafe { VarBuilder::from_mmaped_safetensors(&[dir.join("model.safetensors")], DType::F32, &device) }
        } else {
            VarBuilder::from_pth(&weights, DType::F32, &device)
        }
        .map_err(err)?;
        let model = MTModel::new(&config, vb).map_err(err)?;
        Ok(Self { model, config, pieces, vocab, words, unknown, device })
    }

    fn encode(&self, text: &str) -> Vec<u32> {
        let mut ids: Vec<u32> = self
            .pieces
            .split(text)
            .iter()
            .map(|p| self.vocab.get(p).copied().unwrap_or(self.unknown))
            .take(MAX_INPUT)
            .collect();
        ids.push(self.config.eos_token_id);
        ids
    }

    fn decode(&self, ids: &[u32]) -> String {
        let special = [self.config.pad_token_id, self.config.eos_token_id, self.unknown];
        ids.iter()
            .filter(|id| !special.contains(id))
            .filter_map(|&id| self.words.get(id as usize))
            .map(String::as_str)
            .collect::<String>()
            .replace('▁', " ")
            .trim()
            .to_string()
    }

    /// Cümlelere bölünmeden tek seferde çevrilir (istemler kısa).
    pub fn translate(&mut self, text: &str) -> Result<String, Error> {
        let input = self.encode(text);
        let tokens = Tensor::new(input.as_slice(), &self.device).map_err(err)?.unsqueeze(0).map_err(err)?;
        self.model.reset_kv_cache();
        let encoded = self.model.encoder().forward(&tokens, 0).map_err(err)?;
        let ids = self.beam_search(&encoded, input.len()).map_err(err)?;
        self.model.reset_kv_cache();
        Ok(self.decode(&ids))
    }

    /// Her adımda tüm ışınlar tek grupta çözülür; önbellek kullanılmaz (istemler kısa).
    fn beam_search(&mut self, encoded: &Tensor, input_len: usize) -> candle_core::Result<Vec<u32>> {
        let (start, eos, pad) = (self.config.decoder_start_token_id, self.config.eos_token_id, self.config.pad_token_id);
        let mut alive: Vec<(Vec<u32>, f32)> = vec![(vec![start], 0.0)];
        let mut done: Vec<(Vec<u32>, f32)> = Vec::new();
        let limit = (input_len * 2 + 10).min(self.config.max_position_embeddings - 1);
        for _ in 0..limit {
            let batch = alive.len();
            let flat: Vec<u32> = alive.iter().flat_map(|(t, _)| t.iter().copied()).collect();
            let xs = Tensor::from_vec(flat, (batch, alive[0].0.len()), &self.device)?;
            let context = encoded.repeat((batch, 1, 1))?;
            self.model.decoder().reset_kv_cache();
            let logits = self.model.decode(&xs, &context, 0)?;
            let last = logits.narrow(1, logits.dim(1)? - 1, 1)?.squeeze(1)?;
            let logp = candle_nn::ops::log_softmax(&last, D::Minus1)?.to_vec2::<f32>()?;
            let mut options: Vec<(usize, u32, f32)> = Vec::new();
            for (b, row) in logp.iter().enumerate() {
                let mut ranked: Vec<(u32, f32)> = row
                    .iter()
                    .enumerate()
                    .filter(|&(id, _)| id as u32 != pad)
                    .map(|(id, &p)| (id as u32, p))
                    .collect();
                ranked.select_nth_unstable_by(BEAM, |a, b| b.1.total_cmp(&a.1));
                options.extend(ranked[..BEAM].iter().map(|&(id, p)| (b, id, alive[b].1 + p)));
            }
            options.sort_by(|a, b| b.2.total_cmp(&a.2));
            let mut next = Vec::new();
            for (b, id, score) in options {
                if id == eos {
                    // Uzunluğa göre denkleştirilir; kısa çeviriler kayırılmasın.
                    let len = alive[b].0.len() as f32;
                    done.push((alive[b].0.clone(), score / len));
                } else if next.len() < BEAM {
                    let mut tokens = alive[b].0.clone();
                    tokens.push(id);
                    next.push((tokens, score));
                }
                if next.len() >= BEAM && done.len() >= BEAM {
                    break;
                }
            }
            alive = next;
            if done.len() >= BEAM || alive.is_empty() {
                break;
            }
        }
        if done.is_empty() {
            done = alive.into_iter().map(|(t, s)| { let l = t.len() as f32; (t, s / l) }).collect();
        }
        done.sort_by(|a, b| b.1.total_cmp(&a.1));
        Ok(done.into_iter().next().map(|(t, _)| t).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protobuf_varints_are_read() {
        let mut at = 0;
        assert_eq!(varint(&[0xac, 0x02], &mut at), Some(300));
        assert_eq!(at, 2);
    }

    #[test]
    fn viterbi_prefers_whole_pieces() {
        let scores = [("▁gülen", -5.0), ("▁gül", -4.0), ("en", -4.0), ("▁", -2.0), ("a", -6.0)]
            .into_iter()
            .map(|(p, s)| (p.to_string(), s))
            .collect();
        let pieces = Pieces { scores, longest: 6, unknown_score: -20.0 };
        assert_eq!(pieces.split("  gülen "), ["▁gülen"]);
        // Bilinmeyen harf tek başına kalır.
        assert_eq!(pieces.split("gülenx"), ["▁gülen", "x"]);
        assert!(pieces.split(" ").is_empty());
    }

    /// Model indirilmişse: `cargo test sample_translations -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn sample_translations() {
        let dir = std::env::var("KIPIC_MT").map(std::path::PathBuf::from).unwrap_or_else(|_| {
            dirs_home().join("Library/Application Support/com.kipic.desktop/models/opus-mt-tr-en")
        });
        let started = std::time::Instant::now();
        let mut t = Translator::load(&dir).expect("model");
        println!("yükleme {:?}", started.elapsed());
        for line in [
            "gülen hamam böceği",
            "Düşünen Adam heykeli kahve içiyor",
            "yağmurlu bir günde İstanbul'da kırmızı tramvay",
            "uzayda gitar çalan bir kedi, yağlı boya",
            "kel alaka",
            "dağ başında tek başına bekleyen deniz feneri",
            "çay bardağında yüzen minik bir balina",
        ] {
            let started = std::time::Instant::now();
            println!("{line} -> {} ({:?})", t.translate(line).unwrap(), started.elapsed());
        }
    }

    fn dirs_home() -> std::path::PathBuf {
        std::path::PathBuf::from(std::env::var("HOME").unwrap())
    }
}
