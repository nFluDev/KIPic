//! Gemini API (generateContent): görsel üretimi ücretli, metin modelinin ücretsiz payı var.
//!
//! Anahtar adrese değil `x-goog-api-key` başlığına konur.

use serde_json::{json, Value};

use crate::i18n::t;
use crate::keys::Key;
use crate::net::{self, fail, network, prompt_text, quota, Failure, Kind, CLIENT};

const BASE: &str = "https://generativelanguage.googleapis.com/v1beta";
/// Önce en yeni ve ucuz olan; adı bulunamazsa sıradaki denenir (2026-12-08'de 1K görsel
/// $0,034 / $0,034 / $0,067).
const IMAGE_MODELS: [&str; 3] = ["gemini-nano-banana-2.1", "gemini-3.1-flash-lite-image", "gemini-3.1-flash-image"];
/// Çeviri ve zenginleştirme: ücretsiz payı olan en hızlı model.
const TEXT_MODELS: [&str; 2] = ["gemini-3.5-flash-lite", "gemini-3.1-flash-lite"];
const PROMPT_LIMIT: usize = 4000;

/// Model adı tanınmadı mı (sıradaki model denenir).
fn unknown_model(status: u16, body: &Value) -> bool {
    let message = body["error"]["message"].as_str().unwrap_or("").to_lowercase();
    status == 404 || (status == 400 && (message.contains("not found") || message.contains("not supported")))
}

/// Gemini hata gövdesini kısa bir Türkçe bildirime çevirir.
fn explain(status: u16, body: &Value) -> Failure {
    let error = &body["error"];
    let state = error["status"].as_str().unwrap_or("");
    let message = error["message"].as_str().unwrap_or("");
    let details = error["details"].as_array().cloned().unwrap_or_default();
    if status == 429 || state == "RESOURCE_EXHAUSTED" {
        let daily = details.iter().any(|d| {
            d["violations"]
                .as_array()
                .is_some_and(|v| v.iter().any(|v| v["quotaId"].as_str().is_some_and(|q| q.contains("PerDay"))))
        });
        // Ücretsiz katmanda görsel modelinin sınırı 0'dır: bu da günlük sayılır.
        let none = message.contains("limit: 0");
        if daily || none {
            // Günlük kota gece yarısı Pasifik saatinde (~08:00 UTC) yenilenir.
            let text = if none { t!("error.gemini.billing") } else { t!("error.gemini.daily") };
            return quota(text, net::next_utc(8));
        }
        let wait = details
            .iter()
            .find_map(|d| d["retryDelay"].as_str())
            .and_then(|d| d.trim_end_matches('s').parse::<f64>().ok())
            .map(|s| s.ceil() as u64)
            .unwrap_or(60);
        return quota(t!("error.gemini.minute"), net::after(wait.max(5)));
    }
    if status == 402 {
        return quota(t!("error.gemini.prepaid"), net::after(3600));
    }
    if matches!(status, 401 | 403) || message.contains("API key not valid") || message.contains("API_KEY_INVALID") {
        return fail(Kind::Key, t!("error.keyInvalid", provider = "Gemini"));
    }
    fail(Kind::Other, t!("error.provider", provider = "Gemini", status = status, detail = net::short(message)).trim_end())
}

async fn post(key: &Key, model: &str, body: &Value, image: bool) -> Result<(u16, Value), Failure> {
    let mut request = CLIENT
        .post(format!("{BASE}/models/{model}:generateContent"))
        .header("x-goog-api-key", &key.token)
        .json(body);
    if image {
        request = request.timeout(net::IMAGE_TIMEOUT);
    }
    let response = request.send().await.map_err(|e| network("Gemini", e))?;
    let status = response.status().as_u16();
    let value = response.json().await.unwrap_or(Value::Null);
    Ok((status, value))
}

/// Modeller sırayla denenir; tanınmayan model atlanır, diğer hatalar döner.
async fn call(key: &Key, models: &[&str], body: Value, image: bool) -> Result<Value, Failure> {
    let mut last = fail(Kind::Other, t!("error.noModel", provider = "Gemini"));
    for model in models {
        let (status, value) = post(key, model, &body, image).await?;
        if (200..300).contains(&status) {
            return Ok(value);
        }
        #[cfg(debug_assertions)]
        eprintln!("Gemini {model} {status}: {}", value["error"]);
        if unknown_model(status, &value) {
            continue;
        }
        last = explain(status, &value);
        break;
    }
    Err(last)
}

fn parts(value: &Value) -> Vec<Value> {
    value["candidates"][0]["content"]["parts"].as_array().cloned().unwrap_or_default()
}

pub async fn translate(key: Key, line: String, enrich: bool) -> Result<String, Failure> {
    let body = json!({
        "systemInstruction": { "parts": [{ "text": net::instruction(enrich) }] },
        "contents": [{ "role": "user", "parts": [{ "text": line }] }],
        "generationConfig": { "temperature": if enrich { 0.7 } else { 0.2 }, "maxOutputTokens": 400 },
    });
    let value = call(&key, &TEXT_MODELS, body, false).await?;
    let text: String = parts(&value).iter().filter_map(|p| p["text"].as_str()).collect();
    prompt_text(Some(&text), PROMPT_LIMIT).ok_or_else(|| fail(Kind::Other, t!("error.noTranslation", provider = "Gemini")))
}

/// Tek kare görsel; model istemi kendi de anlar (Türkçe dahil).
pub async fn generate(key: Key, prompt: String) -> Result<String, Failure> {
    let body = json!({
        "contents": [{ "role": "user", "parts": [{ "text": prompt }] }],
        "generationConfig": {
            "responseModalities": ["IMAGE"],
            "imageConfig": { "aspectRatio": "1:1", "imageSize": "1K" },
        },
    });
    let value = call(&key, &IMAGE_MODELS, body, true).await?;
    image_of(&value)
}

/// Varyasyon: kaynak görsel ve istem birlikte gider; model görseli düzenleyerek yeni bir kare verir.
pub async fn vary(key: Key, prompt: String, mime: String, data: String) -> Result<String, Failure> {
    let body = json!({
        "contents": [{ "role": "user", "parts": [
            { "inlineData": { "mimeType": mime, "data": data } },
            { "text": net::variation(&prompt) },
        ] }],
        "generationConfig": {
            "responseModalities": ["IMAGE"],
            "imageConfig": { "aspectRatio": "1:1", "imageSize": "1K" },
        },
    });
    let value = call(&key, &IMAGE_MODELS, body, true).await?;
    image_of(&value)
}

fn image_of(value: &Value) -> Result<String, Failure> {
    for part in parts(value) {
        let inline = if part["inlineData"].is_object() { &part["inlineData"] } else { &part["inline_data"] };
        if let Some(data) = inline["data"].as_str() {
            let mime = inline["mimeType"].as_str().or(inline["mime_type"].as_str()).unwrap_or("image/png");
            return Ok(format!("data:{mime};base64,{data}"));
        }
    }
    let reason = value["candidates"][0]["finishReason"].as_str().or(value["promptFeedback"]["blockReason"].as_str());
    Err(match reason {
        Some(r) if r.contains("SAFETY") || r.contains("PROHIBITED") || r.contains("BLOCK") => {
            fail(Kind::Other, t!("error.blockedBy", provider = "Gemini"))
        }
        _ => fail(Kind::Other, t!("error.noImage", provider = "Gemini")),
    })
}

/// Model listesi ücretsizdir; anahtarı sınar.
pub async fn check(key: &Key) -> Result<(), Failure> {
    let response = CLIENT
        .get(format!("{BASE}/models?pageSize=1"))
        .header("x-goog-api-key", &key.token)
        .send()
        .await
        .map_err(|e| network("Gemini", e))?;
    let status = response.status().as_u16();
    if (200..300).contains(&status) {
        return Ok(());
    }
    let value = response.json().await.unwrap_or(Value::Null);
    Err(match explain(status, &value) {
        // 400 burada çoğunlukla geçersiz anahtardır.
        f if status == 400 => Failure { kind: Kind::Key, ..f },
        f => f,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gemini_errors_are_classified() {
        let daily = json!({ "error": { "code": 429, "status": "RESOURCE_EXHAUSTED", "message": "Quota exceeded",
            "details": [{ "@type": "type.googleapis.com/google.rpc.QuotaFailure",
                "violations": [{ "quotaId": "GenerateRequestsPerDayPerProjectPerModel-FreeTier" }] },
                { "@type": "type.googleapis.com/google.rpc.RetryInfo", "retryDelay": "35s" }] } });
        let f = explain(429, &daily);
        assert_eq!(f.kind, Kind::Quota);
        assert!(f.message.contains("daily") && f.until.unwrap() > net::now());
        let minute = json!({ "error": { "status": "RESOURCE_EXHAUSTED", "message": "rate",
            "details": [{ "retryDelay": "12.4s" }] } });
        let f = explain(429, &minute);
        assert!(f.until.unwrap() >= net::after(12) && f.until.unwrap() <= net::after(14));
        let bad = json!({ "error": { "code": 400, "status": "INVALID_ARGUMENT", "message": "API key not valid. Please pass a valid API key." } });
        assert_eq!(explain(400, &bad).kind, Kind::Key);
        assert!(unknown_model(404, &Value::Null));
        assert!(!unknown_model(429, &daily));
    }

    #[test]
    fn images_are_read_from_parts() {
        let ok = json!({ "candidates": [{ "content": { "parts": [{ "text": "here" },
            { "inlineData": { "mimeType": "image/jpeg", "data": "/9j/AA" } }] } }] });
        assert_eq!(image_of(&ok).unwrap(), "data:image/jpeg;base64,/9j/AA");
        let blocked = json!({ "candidates": [{ "finishReason": "IMAGE_SAFETY" }] });
        assert!(image_of(&blocked).unwrap_err().message.contains("safety"));
    }
}
