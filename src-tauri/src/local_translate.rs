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
        // Bazı dönüşümlerde (ör. opus-mt-fr-en) bağlı gömme yalnız decoder adıyla kayıtlı.
        let vb = if vb.contains_tensor("model.shared.weight") {
            vb
        } else {
            vb.rename_f(|name| if name == "model.shared.weight" { "model.decoder.embed_tokens.weight".into() } else { name.into() })
        };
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

    /// Her dilde iki örnek: "kırmızı bir evin çatısında kahve içen gülen bir kedi" ve
    /// "gece fırtınalı denizde küçük bir tekne". Çeviriler kalite denetimi için elle yazıldı.
    pub(crate) const SAMPLES: &[(&str, &str, &str)] = &[
        ("af", "'n laggende kat wat koffie drink op die dak van 'n rooi huis", "'n klein bootjie op 'n stormagtige see in die nag"),
        ("ak", "agyinamoa a ɔreserew a ɔrenom kɔfe wɔ ofie kɔkɔɔ bi atifi", "ɔkorowa ketewa bi wɔ po a ehum wom so anadwo"),
        ("am", "በቀይ ቤት ጣሪያ ላይ ቡና የሚጠጣ የሚስቅ ድመት", "በሌሊት በማዕበል ባህር ላይ ትንሽ ጀልባ"),
        ("ar", "قطة تضحك وتشرب القهوة على سطح منزل أحمر", "قارب صغير في بحر عاصف في الليل"),
        ("az", "qırmızı evin damında qəhvə içən gülən pişik", "gecə fırtınalı dənizdə kiçik qayıq"),
        ("be", "кот, які смяецца, п'е каву на даху чырвонага дома", "маленькая лодка ў бурным моры ўначы"),
        ("bg", "смееща се котка пие кафе на покрива на червена къща", "малка лодка в бурно море през нощта"),
        ("bn", "লাল বাড়ির ছাদে কফি পান করা একটি হাসিখুশি বিড়াল", "রাতে ঝড়ো সমুদ্রে একটি ছোট নৌকা"),
        ("ca", "un gat que riu i beu cafè al terrat d'una casa vermella", "una petita barca en un mar tempestuós de nit"),
        ("cs", "smějící se kočka pijící kávu na střeše červeného domu", "malá loďka na rozbouřeném moři v noci"),
        ("cy", "cath yn chwerthin yn yfed coffi ar do tŷ coch", "cwch bach ar fôr stormus yn y nos"),
        ("da", "en grinende kat, der drikker kaffe på taget af et rødt hus", "en lille båd på et stormfuldt hav om natten"),
        ("de", "eine lachende Katze, die auf dem Dach eines roten Hauses Kaffee trinkt", "ein kleines Boot auf stürmischer See bei Nacht"),
        ("el", "μια γάτα που γελάει και πίνει καφέ στη στέγη ενός κόκκινου σπιτιού", "μια μικρή βάρκα σε φουρτουνιασμένη θάλασσα τη νύχτα"),
        ("eo", "ridanta kato trinkanta kafon sur la tegmento de ruĝa domo", "malgranda boato sur ŝtorma maro nokte"),
        ("es", "un gato riendo que bebe café en el tejado de una casa roja", "un pequeño barco en un mar tormentoso de noche"),
        ("et", "naerev kass joob kohvi punase maja katusel", "väike paat tormisel merel öösel"),
        ("fa", "گربه‌ای خندان که روی پشت‌بام یک خانه قرمز قهوه می‌نوشد", "قایق کوچکی در دریای طوفانی در شب"),
        ("fi", "naurava kissa juo kahvia punaisen talon katolla", "pieni vene myrskyisellä merellä yöllä"),
        ("fr", "un chat qui rit en buvant du café sur le toit d'une maison rouge", "un petit bateau sur une mer agitée la nuit"),
        ("gu", "લાલ ઘરની છત પર કોફી પીતી હસતી બિલાડી", "રાત્રે તોફાની સમુદ્રમાં એક નાની હોડી"),
        ("he", "חתול צוחק שותה קפה על גג של בית אדום", "סירה קטנה בים סוער בלילה"),
        ("hi", "लाल घर की छत पर कॉफ़ी पीती हुई हँसती बिल्ली", "रात में तूफ़ानी समुद्र में एक छोटी नाव"),
        ("hr", "mačka koja se smije pije kavu na krovu crvene kuće", "mali čamac na olujnom moru noću"),
        ("hu", "egy nevető macska kávét iszik egy piros ház tetején", "egy kis csónak a viharos tengeren éjszaka"),
        ("hy", "ծիծաղող կատու, որը սուրճ է խմում կարմիր տան տանիքին", "փոքրիկ նավակ փոթորկոտ ծովում գիշերը"),
        ("id", "kucing tertawa yang minum kopi di atap rumah merah", "perahu kecil di laut yang berbadai pada malam hari"),
        ("it", "un gatto che ride e beve caffè sul tetto di una casa rossa", "una piccola barca su un mare in tempesta di notte"),
        ("ja", "赤い家の屋根の上でコーヒーを飲んでいる笑う猫", "夜の嵐の海に浮かぶ小さな船"),
        ("jv", "kucing ngguyu sing ngombe kopi ing payon omah abang", "prau cilik ing segara badai ing wayah bengi"),
        ("ka", "მოცინარი კატა, რომელიც წითელი სახლის სახურავზე ყავას სვამს", "პატარა ნავი ქარიშხლიან ზღვაში ღამით"),
        ("km", "ឆ្មាសើចកំពុងផឹកកាហ្វេនៅលើដំបូលផ្ទះពណ៌ក្រហម", "ទូកតូចមួយនៅលើសមុទ្រព្យុះនៅពេលយប់"),
        ("kn", "ಕೆಂಪು ಮನೆಯ ಛಾವಣಿಯ ಮೇಲೆ ಕಾಫಿ ಕುಡಿಯುತ್ತಿರುವ ನಗುವ ಬೆಕ್ಕು", "ರಾತ್ರಿ ಬಿರುಗಾಳಿಯ ಸಮುದ್ರದಲ್ಲಿ ಒಂದು ಸಣ್ಣ ದೋಣಿ"),
        ("ko", "빨간 집 지붕 위에서 커피를 마시는 웃는 고양이", "밤에 폭풍우 치는 바다 위의 작은 배"),
        ("la", "feles ridens quae in tecto domus rubrae coffeam bibit", "parva navis in mari procelloso noctu"),
        ("lt", "besijuokianti katė geria kavą ant raudono namo stogo", "maža valtis audringoje jūroje naktį"),
        ("lv", "smejošs kaķis dzer kafiju uz sarkanas mājas jumta", "maza laiva vētrainā jūrā naktī"),
        ("mk", "мачка што се смее и пие кафе на покривот на црвена куќа", "мал брод на бурно море ноќе"),
        ("ml", "ചുവന്ന വീടിന്റെ മേൽക്കൂരയിൽ കാപ്പി കുടിക്കുന്ന ചിരിക്കുന്ന പൂച്ച", "രാത്രിയിൽ കൊടുങ്കാറ്റുള്ള കടലിൽ ഒരു ചെറിയ വള്ളം"),
        ("mr", "लाल घराच्या छतावर कॉफी पिणारी हसणारी मांजर", "रात्री वादळी समुद्रातील एक छोटी होडी"),
        ("my", "အနီရောင်အိမ်ခေါင်မိုးပေါ်တွင် ကော်ဖီသောက်နေသော ရယ်နေသည့်ကြောင်", "ညအချိန် မုန်တိုင်းထန်သော ပင်လယ်ပေါ်ရှိ လှေငယ်"),
        ("ne", "रातो घरको छानामा कफी पिउँदै गरेको हाँस्ने बिरालो", "रातमा आँधीबेहरी समुद्रमा एउटा सानो डुङ्गा"),
        ("nl", "een lachende kat die koffie drinkt op het dak van een rood huis", "een klein bootje op een stormachtige zee 's nachts"),
        ("no", "en leende katt som drikker kaffe på taket av et rødt hus", "en liten båt på et stormfullt hav om natten"),
        ("or", "ନାଲି ଘରର ଛାତ ଉପରେ କଫି ପିଉଥିବା ହସୁଥିବା ବିଲେଇ", "ରାତିରେ ଝଡ଼ ସମୁଦ୍ରରେ ଏକ ଛୋଟ ଡଙ୍ଗା"),
        ("pa", "ਲਾਲ ਘਰ ਦੀ ਛੱਤ 'ਤੇ ਕੌਫੀ ਪੀਂਦੀ ਹੱਸਦੀ ਬਿੱਲੀ", "ਰਾਤ ਨੂੰ ਤੂਫ਼ਾਨੀ ਸਮੁੰਦਰ ਵਿੱਚ ਇੱਕ ਛੋਟੀ ਕਿਸ਼ਤੀ"),
        ("pl", "śmiejący się kot pijący kawę na dachu czerwonego domu", "mała łódka na wzburzonym morzu w nocy"),
        ("pt", "um gato rindo bebendo café no telhado de uma casa vermelha", "um pequeno barco em um mar tempestuoso à noite"),
        ("ro", "o pisică râzând care bea cafea pe acoperișul unei case roșii", "o barcă mică pe o mare furtunoasă noaptea"),
        ("ru", "смеющийся кот пьёт кофе на крыше красного дома", "маленькая лодка в штормовом море ночью"),
        ("si", "රතු නිවසක වහලය මත කෝපි බොන සිනාසෙන පූසා", "රාත්‍රියේ කුණාටු සහිත මුහුදේ කුඩා බෝට්ටුවක්"),
        ("sk", "smejúca sa mačka pije kávu na streche červeného domu", "malá loďka na rozbúrenom mori v noci"),
        ("sl", "smejoča se mačka pije kavo na strehi rdeče hiše", "majhen čoln na razburkanem morju ponoči"),
        ("sn", "katsi iri kuseka ichinwa kofi padenga reimba tsvuku", "kaigwa kadiki mugungwa rine dutu usiku"),
        ("sr", "мачка која се смеје пије кафу на крову црвене куће", "мали чамац на олујном мору ноћу"),
        ("sv", "en skrattande katt som dricker kaffe på taket av ett rött hus", "en liten båt på ett stormigt hav på natten"),
        ("ta", "சிவப்பு வீட்டின் கூரையில் காபி குடிக்கும் சிரிக்கும் பூனை", "இரவில் புயல் கடலில் ஒரு சிறிய படகு"),
        ("te", "ఎర్ర ఇంటి పైకప్పుపై కాఫీ తాగుతున్న నవ్వుతున్న పిల్లి", "రాత్రి తుఫాను సముద్రంలో ఒక చిన్న పడవ"),
        ("th", "แมวหัวเราะกำลังดื่มกาแฟบนหลังคาบ้านสีแดง", "เรือลำเล็กในทะเลที่มีพายุในตอนกลางคืน"),
        ("tk", "gyzyl öýüň üçeginde kofe içýän gülýän pişik", "gijesine tupanly deňizde kiçijik gämi"),
        ("tl", "isang tumatawang pusa na umiinom ng kape sa bubong ng pulang bahay", "isang maliit na bangka sa maalong dagat sa gabi"),
        ("tr", "kırmızı bir evin çatısında kahve içen gülen bir kedi", "gece fırtınalı denizde küçük bir tekne"),
        ("uk", "кіт, що сміється, п'є каву на даху червоного будинку", "маленький човен у штормовому морі вночі"),
        ("ur", "سرخ گھر کی چھت پر کافی پیتی ہوئی ہنستی بلی", "رات کو طوفانی سمندر میں ایک چھوٹی کشتی"),
        ("uz", "qizil uyning tomida qahva ichayotgan kulayotgan mushuk", "kechasi bo'ronli dengizda kichik qayiq"),
        ("vi", "một con mèo đang cười uống cà phê trên mái nhà màu đỏ", "một chiếc thuyền nhỏ trên biển bão vào ban đêm"),
        ("yi", "אַ לאַכנדיקע קאַץ וואָס טרינקט קאַווע אויפֿן דאַך פֿון אַ רויט הויז", "אַ קליין שיפֿל אויף אַ שטורעמדיקן ים ביי נאַכט"),
        ("zh", "一只在红色房子屋顶上喝咖啡的笑猫", "夜晚暴风雨中的海上的一艘小船"),
        ("zu", "ikati elihlekayo liphuza ikhofi ophahleni lwendlu ebomvu", "isikebhe esincane olwandle olunesiphepho ebusuku"),
    ];

    fn rss_mb() -> u64 {
        let out = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).trim().parse::<u64>().unwrap_or(0) / 1024
    }

    /// Modeller indirilmişse, her klasördeki model kendi dillerinde denenir:
    /// `KIPIC_MT_ROOT=<klasörler> KIPIC_MT_ONLY=de,fr cargo test --release sample_translations -- --ignored --nocapture`
    /// Klasör adı modelin kimliği (`mt-de`, `mt-mul` …) ya da depo adının kısaltması (`de`, `ROMANCE` …).
    /// `KIPIC_MT_LANGS=pt,ro` verilirse klasörün kataloğa bakılmadan denenecek dilleri.
    #[test]
    #[ignore]
    fn sample_translations() {
        let root = std::path::PathBuf::from(std::env::var("KIPIC_MT_ROOT").expect("KIPIC_MT_ROOT"));
        let only: Vec<String> = std::env::var("KIPIC_MT_ONLY").map(|s| s.split(',').map(String::from).collect()).unwrap_or_default();
        let mut dirs: Vec<_> = std::fs::read_dir(&root).unwrap().flatten().map(|e| e.path()).filter(|p| p.join("model.safetensors").is_file()).collect();
        dirs.sort();
        for dir in dirs {
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            let short = name.trim_start_matches("mt-").to_string();
            if !only.is_empty() && !only.contains(&short) {
                continue;
            }
            let langs: Vec<String> = match std::env::var("KIPIC_MT_LANGS") {
                Ok(list) => list.split(',').map(String::from).collect(),
                Err(_) => crate::models::TRANSLATIONS
                    .iter()
                    .find(|t| t.package.id.trim_start_matches("mt-") == short.to_lowercase() || t.repo.trim_start_matches("opus-mt-").trim_end_matches("-en") == short)
                    .map(|t| t.langs.iter().map(|l| l.to_string()).collect())
                    .unwrap_or_else(|| vec![short.clone()]),
            };
            let before = rss_mb();
            let started = std::time::Instant::now();
            let mut t = match Translator::load(&dir) {
                Ok(t) => t,
                Err(e) => {
                    println!("## {name}: AÇILMADI {e}");
                    continue;
                }
            };
            println!("## {name}: yükleme {:.2} sn, bellek +{} MB", started.elapsed().as_secs_f32(), rss_mb().saturating_sub(before));
            for lang in langs {
                let Some((_, a, b)) = SAMPLES.iter().find(|s| s.0 == lang) else { continue };
                for line in [a, b] {
                    let started = std::time::Instant::now();
                    let out = t.translate(line).unwrap_or_else(|e| format!("HATA {e}"));
                    println!("{lang}\t{:.2} sn\t{out}", started.elapsed().as_secs_f32());
                }
            }
        }
    }
}
