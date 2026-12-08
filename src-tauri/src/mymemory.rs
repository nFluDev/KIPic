//! Anahtarsız ücretsiz çeviri: MyMemory (translated.net). Günlük ~5.000 karakter,
//! istem başına 500 bayt. İstem MyMemory'ye gider; geliştirici seçeneklerinden kapanır.
//! Başka çevirmen kalmadığında son çare olarak kullanılır.

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

use crate::i18n::t;
use crate::net::{self, fail, network, prompt_text, quota, Failure, Kind, CLIENT};

const URL: &str = "https://api.mymemory.translated.net/get";
const BYTE_LIMIT: usize = 500;
const PROMPT_LIMIT: usize = 2048;

/// Günlük sınır dolunca bu ana kadar (Unix saniyesi) denenmez.
static PAUSED_UNTIL: AtomicU64 = AtomicU64::new(0);

/// MyMemory'nin dil kodu: Çince için bölge gerekir.
fn code(lang: &str) -> &str {
    match lang {
        "zh" => "zh-CN",
        other => other,
    }
}

fn read(status: u16, body: &Value) -> Result<String, Failure> {
    let text = body["responseData"]["translatedText"].as_str().unwrap_or("");
    // Durum bazen sayı, bazen metin ("403") gelir.
    let field = &body["responseStatus"];
    let inner = field.as_u64().or_else(|| field.as_str().and_then(|s| s.parse().ok())).map(|s| s as u16).unwrap_or(status);
    if inner == 429 || body["quotaFinished"] == Value::Bool(true) || text.starts_with("MYMEMORY WARNING") {
        return Err(quota(t!("error.free.quota"), net::next_utc(0)));
    }
    if !(200..300).contains(&inner) {
        let detail = body["responseDetails"].as_str().unwrap_or(text);
        return Err(fail(Kind::Other, t!("error.provider", provider = "MyMemory", status = inner, detail = net::short(detail)).trim_end()));
    }
    prompt_text(Some(text), PROMPT_LIMIT).ok_or_else(|| fail(Kind::Other, t!("error.translationMissing")))
}

/// `from`: iki harfli kaynak dil (language.rs).
pub async fn translate(line: &str, from: &str) -> Result<String, Failure> {
    if PAUSED_UNTIL.load(Ordering::Relaxed) > net::now() {
        return Err(fail(Kind::Quota, t!("error.free.quota")));
    }
    if line.len() > BYTE_LIMIT {
        return Err(fail(Kind::Other, t!("error.free.long")));
    }
    let pair = format!("{}|en", code(from));
    let url = reqwest::Url::parse_with_params(URL, [("q", line), ("langpair", pair.as_str())]).map_err(|e| fail(Kind::Other, e.to_string()))?;
    let response = CLIENT.get(url).send().await.map_err(|e| network("MyMemory", e))?;
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    read(status, &body).inspect_err(|e| {
        if let Some(until) = e.until {
            PAUSED_UNTIL.store(until, Ordering::Relaxed);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn answers_are_read() {
        let ok = json!({ "responseData": { "translatedText": "A laughing cockroach" }, "responseStatus": 200 });
        assert_eq!(read(200, &ok).unwrap(), "A laughing cockroach");
        let limit = json!({ "responseData": { "translatedText": "MYMEMORY WARNING: YOU USED ALL AVAILABLE FREE TRANSLATIONS FOR TODAY." }, "responseStatus": 429 });
        assert_eq!(read(200, &limit).unwrap_err().kind, Kind::Quota);
        let bad = json!({ "responseData": { "translatedText": "" }, "responseStatus": "403", "responseDetails": "INVALID LANGUAGE PAIR" });
        assert!(read(200, &bad).is_err());
        let invalid = json!({ "responseData": { "translatedText": "'XX' IS AN INVALID SOURCE LANGUAGE" }, "responseStatus": "403" });
        assert!(read(200, &invalid).is_err());
        assert_eq!(code("zh"), "zh-CN");
    }

    /// Ağ ister: `cargo test mymemory -- --ignored`.
    #[tokio::test]
    #[ignore]
    async fn live() {
        let english = translate("Gülen bir hamam böceği kahve içiyor", "tr").await.unwrap();
        assert!(english.to_lowercase().contains("cockroach"), "{english}");
    }
}
