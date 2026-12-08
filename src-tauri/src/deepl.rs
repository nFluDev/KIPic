//! DeepL: yalnız çeviri (görsel üretmez). Ücretsiz anahtar ":fx" ile biter ve
//! api-free.deepl.com'a gider; aylık 500.000 karakter ücretsiz. Kaynak dil DeepL'de algılanır.

use serde_json::{json, Value};

use crate::i18n::t;
use crate::keys::Key;
use crate::net::{self, fail, network, prompt_text, quota, Failure, Kind, CLIENT};

const PROMPT_LIMIT: usize = 2048;

fn base(key: &Key) -> &'static str {
    if key.token.ends_with(":fx") {
        "https://api-free.deepl.com/v2"
    } else {
        "https://api.deepl.com/v2"
    }
}

fn explain(status: u16, body: &Value) -> Failure {
    let message = body["message"].as_str().unwrap_or("");
    match status {
        401 | 403 => fail(Kind::Key, t!("error.keyInvalid", provider = "DeepL")),
        // Aylık karakter sınırı: günde bir yeniden denenir.
        456 => quota(t!("error.deepl.quota"), net::after(86_400)),
        429 | 529 => quota(t!("error.busy", provider = "DeepL"), net::after(30)),
        _ => fail(Kind::Other, t!("error.provider", provider = "DeepL", status = status, detail = net::short(message)).trim_end()),
    }
}

async fn send(request: reqwest::RequestBuilder) -> Result<Value, Failure> {
    let response = request.send().await.map_err(|e| network("DeepL", e))?;
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        return Err(explain(status, &body));
    }
    Ok(body)
}

/// Anahtar kullanım sorgusuyla sınanır (karakter harcamaz).
pub async fn check(key: &Key) -> Result<(), Failure> {
    let request = CLIENT.get(format!("{}/usage", base(key))).header("Authorization", format!("DeepL-Auth-Key {}", key.token));
    send(request).await.map(drop)
}

pub async fn translate(key: Key, line: String) -> Result<String, Failure> {
    let request = CLIENT
        .post(format!("{}/translate", base(&key)))
        .header("Authorization", format!("DeepL-Auth-Key {}", key.token))
        .json(&json!({ "text": [line], "target_lang": "EN-US" }));
    let body = send(request).await?;
    prompt_text(body["translations"][0]["text"].as_str(), PROMPT_LIMIT).ok_or_else(|| fail(Kind::Other, t!("error.translationMissing")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_keys_use_the_free_host() {
        let key = |token: &str| Key { id: "x".into(), token: token.into(), account: None };
        assert_eq!(base(&key("abc:fx")), "https://api-free.deepl.com/v2");
        assert_eq!(base(&key("abc")), "https://api.deepl.com/v2");
        assert_eq!(explain(456, &Value::Null).kind, Kind::Quota);
        assert_eq!(explain(403, &Value::Null).kind, Kind::Key);
    }
}
