//! Hugging Face Inference Providers: FLUX.1 schnell, fal.ai üzerinden, Hugging Face
//! yönlendiricisiyle (tek anahtar, ücret HF kredisinden düşer). Ücretsiz hesapta
//! aylık kredi yok (2026-12-08), PRO'da 2 $; fal FLUX.1 schnell ~0,003 $/megapiksel.
//!
//! İstek kuyruğa girer, durum sorgulanır, sonuç alınır (huggingface.js'in yaptığı gibi).

use std::time::{Duration, Instant};

use base64::Engine as _;
use serde_json::{json, Value};

use crate::i18n::t;
use crate::keys::Key;
use crate::net::{self, fail, network, quota, Failure, Kind, CLIENT};

const ROUTER: &str = "https://router.huggingface.co/fal-ai";
const MODEL: &str = "fal-ai/flux/schnell";
const QUEUE: &str = "?_subdomain=queue";
const POLL: Duration = Duration::from_millis(600);

fn explain(status: u16, body: &Value) -> Failure {
    let message = body["error"]
        .as_str()
        .or(body["error"]["message"].as_str())
        .or(body["detail"].as_str())
        .unwrap_or("");
    match status {
        402 => quota("Hugging Face kredisi bitti", net::after(3600)),
        429 => quota(t!("error.busy", provider = "Hugging Face"), net::after(60)),
        401 | 403 => fail(Kind::Key, t!("error.hf.key")),
        _ if message.to_lowercase().contains("nsfw") => fail(Kind::Other, t!("error.blocked")),
        _ => fail(Kind::Other, t!("error.provider", provider = "Hugging Face", status = status, detail = net::short(message)).trim_end()),
    }
}

async fn read(request: reqwest::RequestBuilder) -> Result<Value, Failure> {
    let response = request.send().await.map_err(|e| network("Hugging Face", e))?;
    let status = response.status().as_u16();
    let value = response.json().await.unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        #[cfg(debug_assertions)]
        eprintln!("Hugging Face {status}: {value}");
        return Err(explain(status, &value));
    }
    Ok(value)
}

/// Kuyruktan dönen adresin yolu yönlendiriciye eklenir (yalnız yol kullanılır,
/// başka bir sunucuya anahtar gönderilmez).
fn routed(response_url: &str) -> Option<String> {
    let rest = response_url.strip_prefix("https://")?;
    let path = &rest[rest.find('/')?..];
    let safe = path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-_.".contains(&b));
    safe.then(|| format!("{ROUTER}{path}"))
}

fn side(size: u32) -> u32 {
    size.clamp(256, 1024).div_ceil(16) * 16
}

pub async fn generate(key: Key, prompt: String, size: u32, seed: u64) -> Result<String, Failure> {
    let side = side(size);
    let body = json!({
        "prompt": prompt,
        "image_size": { "width": side, "height": side },
        "num_inference_steps": 4,
        "seed": seed,
        "num_images": 1,
        "output_format": "jpeg",
        "enable_safety_checker": true,
        // Görsel bağlantı yerine doğrudan veri adresi olarak gelsin.
        "sync_mode": true,
    });
    let queued = read(CLIENT.post(format!("{ROUTER}/{MODEL}{QUEUE}")).bearer_auth(&key.token).json(&body)).await?;
    let base = queued["response_url"]
        .as_str()
        .and_then(routed)
        .ok_or_else(|| fail(Kind::Other, t!("error.hf.queue")))?;
    let started = Instant::now();
    let mut status = queued["status"].as_str().unwrap_or("").to_string();
    while status != "COMPLETED" {
        if started.elapsed() > net::IMAGE_TIMEOUT {
            return Err(fail(Kind::Network, t!("error.noResponse", provider = "Hugging Face")));
        }
        tokio::time::sleep(POLL).await;
        let state = read(CLIENT.get(format!("{base}/status{QUEUE}")).bearer_auth(&key.token)).await?;
        status = state["status"].as_str().unwrap_or("").to_string();
    }
    let result = read(CLIENT.get(format!("{base}{QUEUE}")).bearer_auth(&key.token)).await?;
    let url = result["images"][0]["url"]
        .as_str()
        .ok_or_else(|| fail(Kind::Other, t!("error.noImage", provider = "Hugging Face")))?;
    if url.starts_with("data:image/") {
        return Ok(url.to_string());
    }
    // Veri adresi gelmezse görsel fal'ın https adresinden anahtarsız indirilir.
    if !url.starts_with("https://") {
        return Err(fail(Kind::Other, t!("error.noImage", provider = "Hugging Face")));
    }
    let response = CLIENT.get(url).send().await.map_err(|e| network("Hugging Face", e))?;
    let mime = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .filter(|v| v.starts_with("image/"))
        .unwrap_or("image/jpeg")
        .to_string();
    let bytes = response.bytes().await.map_err(|e| network("Hugging Face", e))?;
    Ok(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// Hesap bilgisi ücretsizdir; anahtarı sınar.
pub async fn check(key: &Key) -> Result<(), Failure> {
    read(CLIENT.get("https://huggingface.co/api/whoami-v2").bearer_auth(&key.token)).await.map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_urls_stay_on_the_router() {
        assert_eq!(
            routed("https://queue.fal.run/fal-ai/flux/requests/0b1c-22").unwrap(),
            "https://router.huggingface.co/fal-ai/fal-ai/flux/requests/0b1c-22"
        );
        assert!(routed("https://evil.example/a?b=c").is_none());
        assert!(routed("http://x/a").is_none());
    }

    #[test]
    fn hugging_face_errors_are_classified() {
        assert_eq!(explain(402, &Value::Null).kind, Kind::Quota);
        assert_eq!(explain(401, &json!({ "error": "Invalid credentials" })).kind, Kind::Key);
        assert!(explain(500, &json!({ "error": "boom" })).message.ends_with("boom"));
    }
}
