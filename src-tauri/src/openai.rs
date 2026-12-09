//! OpenAI: GPT Image görselleri ve ucuz bir metin modeliyle çeviri. İkisi de ücretli.

use serde_json::{json, Value};

use crate::i18n::t;
use crate::keys::Key;
use crate::net::{self, fail, network, prompt_text, quota, Failure, Kind, CLIENT};

const BASE: &str = "https://api.openai.com/v1";
/// Önce en yeni; adı bulunamazsa sıradaki (2026-12-08: 1024² düşük kalite ~$0,006-0,008).
const IMAGE_MODELS: [&str; 3] = ["gpt-image-2.6-flare", "gpt-image-2.5-flare", "gpt-image-2"];
/// En ucuz metin modeli ($0,05 / $0,40 1M jeton).
const TEXT_MODELS: [&str; 2] = ["gpt-5-nano", "gpt-5.4-nano"];
const PROMPT_LIMIT: usize = 4000;

fn unknown_model(status: u16, body: &Value) -> bool {
    let code = body["error"]["code"].as_str().unwrap_or("");
    let message = body["error"]["message"].as_str().unwrap_or("").to_lowercase();
    status == 404
        || code == "model_not_found"
        || (status == 400 && message.contains("model") && (message.contains("does not exist") || message.contains("invalid")))
}

/// OpenAI hata gövdesini kısa bir Türkçe bildirime çevirir; `retry` Retry-After başlığıdır.
fn explain(status: u16, body: &Value, retry: Option<u64>) -> Failure {
    let error = &body["error"];
    let code = error["code"].as_str().unwrap_or("");
    let kind = error["type"].as_str().unwrap_or("");
    let message = error["message"].as_str().unwrap_or("");
    let billing = kind == "insufficient_quota"
        || code == "insufficient_quota"
        || code == "credit_balance_exhausted"
        || code.ends_with("_limit_exceeded") && code != "rate_limit_exceeded";
    if billing {
        // Yeniden denemek düzeltmez; kullanıcı kredi ekleyince bir saat içinde yeniden denenir.
        return quota(t!("error.openai.credit"), net::after(3600));
    }
    if status == 429 {
        return quota(t!("error.busy", provider = "OpenAI"), net::after(retry.unwrap_or(20).max(1)));
    }
    if status == 401 {
        return fail(Kind::Key, t!("error.keyInvalid", provider = "OpenAI"));
    }
    if status == 403 && message.to_lowercase().contains("verif") {
        return fail(Kind::Other, t!("error.openai.verify"));
    }
    if code == "moderation_blocked" || code == "content_policy_violation" {
        return fail(Kind::Other, t!("error.blockedBy", provider = "OpenAI"));
    }
    fail(Kind::Other, t!("error.provider", provider = "OpenAI", status = status, detail = net::short(message)).trim_end())
}

async fn post(key: &Key, path: &str, body: &Value, image: bool) -> Result<(u16, Value, Option<u64>), Failure> {
    let mut request = CLIENT.post(format!("{BASE}{path}")).bearer_auth(&key.token).json(body);
    if image {
        request = request.timeout(net::IMAGE_TIMEOUT);
    }
    let response = request.send().await.map_err(|e| network("OpenAI", e))?;
    let status = response.status().as_u16();
    let retry = response
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<f64>().ok())
        .map(|s| s.ceil() as u64);
    let value = response.json().await.unwrap_or(Value::Null);
    Ok((status, value, retry))
}

async fn call(key: &Key, path: &str, models: &[&str], body: Value, image: bool) -> Result<Value, Failure> {
    let mut last = fail(Kind::Other, t!("error.noModel", provider = "OpenAI"));
    for model in models {
        let mut body = body.clone();
        body["model"] = json!(model);
        let (status, value, retry) = post(key, path, &body, image).await?;
        if (200..300).contains(&status) {
            return Ok(value);
        }
        #[cfg(debug_assertions)]
        eprintln!("OpenAI {model} {status}: {}", value["error"]);
        if unknown_model(status, &value) {
            continue;
        }
        last = explain(status, &value, retry);
        break;
    }
    Err(last)
}

pub async fn translate(key: Key, line: String, enrich: bool) -> Result<String, Failure> {
    let mut body = json!({
        "messages": [
            { "role": "system", "content": net::instruction(enrich) },
            { "role": "user", "content": line },
        ],
        // Düşünme kısa tutulur: çeviri hızlı gelsin.
        "reasoning_effort": "minimal",
        "max_completion_tokens": 2000,
    });
    let value = match call(&key, "/chat/completions", &TEXT_MODELS, body.clone(), false).await {
        // Model düşünme ayarını tanımıyorsa ayarsız yeniden denenir.
        Err(Failure { kind: Kind::Other, .. }) => {
            body.as_object_mut().map(|b| b.remove("reasoning_effort"));
            call(&key, "/chat/completions", &TEXT_MODELS, body, false).await?
        }
        other => other?,
    };
    prompt_text(value["choices"][0]["message"]["content"].as_str(), PROMPT_LIMIT)
        .ok_or_else(|| fail(Kind::Other, t!("error.noTranslation", provider = "OpenAI")))
}

pub async fn generate(key: Key, prompt: String, size: u32) -> Result<String, Failure> {
    // Küçük boyutlarda düşük kalite yeter ve en ucuzudur; arayüz kareyi küçültür.
    let quality = if size <= 512 { "low" } else { "medium" };
    let body = json!({
        "prompt": prompt,
        "n": 1,
        "size": "1024x1024",
        "quality": quality,
        "output_format": "jpeg",
        "output_compression": 92,
    });
    let value = call(&key, "/images/generations", &IMAGE_MODELS, body, true).await?;
    image_of(&value)
}

fn image_of(value: &Value) -> Result<String, Failure> {
    let data = value["data"][0]["b64_json"]
        .as_str()
        .ok_or_else(|| fail(Kind::Other, t!("error.noImage", provider = "OpenAI")))?;
    let mime = if data.starts_with("iVBOR") { "png" } else { "jpeg" };
    Ok(format!("data:image/{mime};base64,{data}"))
}

/// Varyasyon: `/images/edits` kaynak görseli alır (multipart); model adı tanınmazsa sıradaki.
pub async fn vary(key: Key, prompt: String, image: Vec<u8>, mime: String, size: u32) -> Result<String, Failure> {
    let quality = if size <= 512 { "low" } else { "medium" };
    let ext = if mime == "image/png" { "png" } else { "jpg" };
    let mut last = fail(Kind::Other, t!("error.noModel", provider = "OpenAI"));
    for model in IMAGE_MODELS {
        let part = reqwest::multipart::Part::bytes(image.clone())
            .file_name(format!("image.{ext}"))
            .mime_str(&mime)
            .map_err(|e| fail(Kind::Other, e.to_string()))?;
        let form = reqwest::multipart::Form::new()
            .text("model", model)
            .text("prompt", net::variation(&prompt))
            .text("n", "1")
            .text("size", "1024x1024")
            .text("quality", quality)
            .text("output_format", "jpeg")
            .part("image[]", part);
        let response = CLIENT
            .post(format!("{BASE}/images/edits"))
            .bearer_auth(&key.token)
            .multipart(form)
            .timeout(net::IMAGE_TIMEOUT)
            .send()
            .await
            .map_err(|e| network("OpenAI", e))?;
        let status = response.status().as_u16();
        let retry = response.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<f64>().ok()).map(|s| s.ceil() as u64);
        let value: Value = response.json().await.unwrap_or(Value::Null);
        if (200..300).contains(&status) {
            return image_of(&value);
        }
        if unknown_model(status, &value) {
            continue;
        }
        last = explain(status, &value, retry);
        break;
    }
    Err(last)
}

/// Model listesi ücretsizdir; anahtarı sınar.
pub async fn check(key: &Key) -> Result<(), Failure> {
    let response = CLIENT
        .get(format!("{BASE}/models"))
        .bearer_auth(&key.token)
        .send()
        .await
        .map_err(|e| network("OpenAI", e))?;
    let status = response.status().as_u16();
    if (200..300).contains(&status) {
        return Ok(());
    }
    let value = response.json().await.unwrap_or(Value::Null);
    Err(explain(status, &value, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(code: &str, kind: &str) -> Value {
        json!({ "error": { "code": code, "type": kind, "message": "x" } })
    }

    #[test]
    fn openai_errors_are_classified() {
        let billing = explain(429, &error("credit_balance_exhausted", "insufficient_quota"), None);
        assert_eq!(billing.kind, Kind::Quota);
        assert!(billing.until.unwrap() >= net::after(3599));
        let busy = explain(429, &error("slow_down", "rate_limit_error"), Some(7));
        assert!(busy.message.contains("busy") && busy.until.unwrap() <= net::after(8));
        assert_eq!(explain(401, &error("invalid_api_key", ""), None).kind, Kind::Key);
        assert!(explain(400, &error("moderation_blocked", ""), None).message.contains("filter"));
        assert!(unknown_model(404, &Value::Null));
        assert!(unknown_model(400, &error("model_not_found", "")));
    }
}
