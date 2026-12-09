//! Cloudflare Workers AI: istemi İngilizceye çevirip zenginleştirme ve görsel üretme.
//!
//! Anahtar (hesap kimliği + API anahtarı) keys.rs'den gelir.

use serde_json::{json, Value};

use crate::i18n::t;
use crate::keys::Key;
use crate::net::{self, fail, network, prompt_text, quota, Failure, Kind, CLIENT};

const IMAGE_MODEL: &str = "@cf/black-forest-labs/flux-2-klein-4b";
const REWRITE_MODEL: &str = "@cf/google/gemma-4-26b-a4b-it";
/// Yedek çeviri ve anahtar sınaması: küçük ve ucuz.
const TRANSLATE_MODEL: &str = "@cf/meta/m2m100-1.2b";
/// Görsel modeline giden istemin sınırı (karakter).
const PROMPT_LIMIT: usize = 2048;
/// Modelin kabul ettiği en küçük kenar; daha küçük boyutlar arayüzde küçültülür.
const MIN_SIDE: u32 = 256;

/// Cloudflare hata gövdesini kısa bir Türkçe bildirime çevirir.
fn explain(status: u16, body: &Value) -> Failure {
    let error = &body["errors"][0];
    let code = error["code"].as_u64().unwrap_or(0);
    let detail = error["message"].as_str().unwrap_or("");
    let lower = detail.to_lowercase();
    if code == 3036 || code == 4006 || lower.contains("daily free allocation") {
        quota(t!("error.cloudflare.daily"), net::next_utc(0))
    } else if status == 429 {
        quota(t!("error.busy", provider = "Cloudflare"), net::after(30))
    } else if lower.contains("nsfw") {
        fail(Kind::Other, t!("error.blocked"))
    } else if matches!(status, 401 | 403) || code == 7003 || code == 10000 {
        fail(Kind::Key, t!("error.cloudflare.key"))
    } else {
        fail(Kind::Other, t!("error.provider", provider = "Cloudflare", status = status, detail = net::short(detail)).trim_end())
    }
}

fn request(key: &Key, model: &str) -> reqwest::RequestBuilder {
    let account = key.account.as_deref().unwrap_or("");
    let url = format!("https://api.cloudflare.com/client/v4/accounts/{account}/ai/run/{model}");
    CLIENT.post(url).bearer_auth(&key.token)
}

async fn send(model: &str, request: reqwest::RequestBuilder) -> Result<Value, Failure> {
    let response = request.send().await.map_err(|e| network("Cloudflare", e))?;
    let status = response.status();
    let bytes = response.bytes().await.map_err(|e| network("Cloudflare", e))?;
    let mut body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    if !status.is_success() || body["success"] == json!(false) {
        // Yalnız geliştirme derlemesinde: tam hata gövdesi (anahtar içermez).
        #[cfg(debug_assertions)]
        eprintln!("Cloudflare {model} {status}: {}", body["errors"]);
        let _ = model;
        return Err(explain(status.as_u16(), &body));
    }
    Ok(body["result"].take())
}

async fn run(key: &Key, model: &str, input: Value) -> Result<Value, Failure> {
    send(model, request(key, model).json(&input)).await
}

/// Kelime kelime çeviri; sınama ve yedek için.
async fn to_english(key: &Key, text: &str) -> Result<String, Failure> {
    let input = json!({ "text": text, "source_lang": crate::language::source(text), "target_lang": "en" });
    let result = run(key, TRANSLATE_MODEL, input).await?;
    prompt_text(result["translated_text"].as_str(), PROMPT_LIMIT).ok_or_else(|| fail(Kind::Other, t!("error.translationMissing")))
}

/// Dil modeli bağlamı anlayarak çevirir; istenirse görsel ayrıntı ekler.
async fn rewrite(key: &Key, text: &str, enrich: bool) -> Result<String, Failure> {
    let input = json!({
        "messages": [
            { "role": "system", "content": net::instruction(enrich) },
            { "role": "user", "content": text },
        ],
        "temperature": if enrich { 0.7 } else { 0.2 },
        "max_completion_tokens": 400,
        "chat_template_kwargs": { "enable_thinking": false },
    });
    let result = run(key, REWRITE_MODEL, input).await?;
    let content = result["choices"][0]["message"]["content"]
        .as_str()
        .or_else(|| result["response"].as_str());
    prompt_text(content, PROMPT_LIMIT).ok_or_else(|| fail(Kind::Other, t!("error.translationMissing")))
}

pub async fn translate(key: Key, line: String, enrich: bool) -> Result<String, Failure> {
    match rewrite(&key, &line, enrich).await {
        // Dil modeli kullanılamazsa düz çeviriyle devam edilir.
        Err(Failure { kind: Kind::Other, .. }) => to_english(&key, &line).await,
        other => other,
    }
}

/// İstenen boyuta en yakın, modelin kabul ettiği kenar (16'nın katı).
fn side(size: u32) -> u32 {
    size.clamp(MIN_SIDE, 1024).div_ceil(16) * 16
}

/// Tek görsel üretir; arayüz istenen sayı kadar çağırır, gelen kare hemen açılır.
pub async fn generate(key: Key, prompt: String, size: u32, seed: u64) -> Result<String, Failure> {
    let side = side(size).to_string();
    // Bu model yalnız multipart kabul eder; adım sayısı sabittir.
    let form = reqwest::multipart::Form::new()
        .text("prompt", prompt)
        .text("width", side.clone())
        .text("height", side)
        .text("seed", seed.to_string());
    image_from(&key, form).await
}

/// Varyasyon: FLUX.2 klein düzenlemeyi destekler; kaynak görsel `input_image_0` olarak gider.
/// Alan adı Cloudflare belgesinde yazmıyor (FLUX.2 duyurusundaki ad); hata gelirse arayan
/// aynı istemi yeni tohumla üretir.
pub async fn vary(key: Key, prompt: String, image: Vec<u8>, mime: String, size: u32, seed: u64) -> Result<String, Failure> {
    let side = side(size).to_string();
    let ext = if mime == "image/png" { "png" } else { "jpg" };
    let part = reqwest::multipart::Part::bytes(image)
        .file_name(format!("input.{ext}"))
        .mime_str(&mime)
        .map_err(|e| fail(Kind::Other, e.to_string()))?;
    let form = reqwest::multipart::Form::new()
        .text("prompt", net::variation(&prompt))
        .text("width", side.clone())
        .text("height", side)
        .text("seed", seed.to_string())
        .part("input_image_0", part);
    image_from(&key, form).await
}

async fn image_from(key: &Key, form: reqwest::multipart::Form) -> Result<String, Failure> {
    let request = request(key, IMAGE_MODEL).multipart(form).timeout(net::IMAGE_TIMEOUT);
    let result = send(IMAGE_MODEL, request).await?;
    let image = result["image"]
        .as_str()
        .ok_or_else(|| fail(Kind::Other, t!("error.imageMissing")))?;
    let kind = if image.starts_with("iVBOR") { "png" } else { "jpeg" };
    Ok(format!("data:image/{kind};base64,{image}"))
}

/// Hesap kimliği URL'ye girdiği için yalnız 32 onaltılık karakter kabul edilir.
pub fn checked_account(account: &str) -> Result<String, Failure> {
    let account = account.trim();
    if account.len() != 32 || !account.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(fail(Kind::Key, t!("error.cloudflare.account")));
    }
    Ok(account.to_string())
}

/// Küçük bir çeviriyle sınanır.
pub async fn check(key: &Key) -> Result<(), Failure> {
    to_english(key, "merhaba").await.map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(status: u16, code: u64, message: &str) -> Failure {
        explain(status, &json!({ "errors": [{ "code": code, "message": message }] }))
    }

    #[test]
    fn cloudflare_errors_are_classified() {
        let daily = error(429, 3036, "You have used up your daily free allocation of 10,000 neurons");
        assert_eq!(daily.kind, Kind::Quota);
        assert!(daily.message.contains("daily"));
        assert!(daily.until.unwrap() > net::now());
        assert!(error(429, 3040, "Capacity temporarily exceeded").message.contains("busy"));
        assert_eq!(error(401, 10000, "Authentication error").kind, Kind::Key);
        assert_eq!(error(404, 7003, "Could not route to /accounts/x").kind, Kind::Key);
        assert!(error(400, 3030, "Input prompt contains NSFW content.").message.contains("filter"));
        assert_eq!(explain(500, &Value::Null).message, "Cloudflare error 500");
    }

    #[test]
    fn sizes_fit_the_model() {
        assert_eq!(side(64), 256);
        assert_eq!(side(360), 368);
        assert_eq!(side(512), 512);
        assert_eq!(side(1024), 1024);
        assert_eq!(side(4000), 1024);
    }

    #[test]
    fn accounts_are_checked_before_use() {
        let id = "0123456789abcdef0123456789ABCDEF";
        assert_eq!(checked_account(&format!(" {id} ")).unwrap(), id);
        // Hesap kimliği URL'ye girdiği için başka karakter kabul edilmez.
        assert!(checked_account("../../0123456789abcdef0123456789").is_err());
    }
}
