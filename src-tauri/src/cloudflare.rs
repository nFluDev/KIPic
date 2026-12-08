//! Cloudflare Workers AI: istemi İngilizceye çevirip zenginleştirme ve görsel üretme.
//!
//! Ağ istekleri yalnız buradan yapılır; anahtar arayüze geri gönderilmez ve
//! düz dosyaya yazılmaz, sistem anahtar zincirinde durur.

use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
    sync::{LazyLock, Mutex},
    time::Duration,
};

use keyring::{Entry, Error as KeyringError};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const IMAGE_MODEL: &str = "@cf/black-forest-labs/flux-2-klein-4b";
const REWRITE_MODEL: &str = "@cf/google/gemma-4-26b-a4b-it";
/// Yedek çeviri ve anahtar sınaması: küçük ve ucuz.
const TRANSLATE_MODEL: &str = "@cf/meta/m2m100-1.2b";
const DASHBOARD: &str = "https://dash.cloudflare.com/?to=/:account/ai/workers-ai";
const SERVICE: &str = "com.kipic.desktop";
const USER: &str = "cloudflare";
/// Görsel modeline giden istemin sınırı (karakter).
const PROMPT_LIMIT: usize = 2048;
/// Modelin kabul ettiği en küçük kenar; daha küçük boyutlar arayüzde küçültülür.
const MIN_SIDE: u32 = 256;

const FAITHFUL: &str = "You turn a user's request, usually Turkish and sometimes English, into one English prompt for an image generation model. \
Translate faithfully and keep every subject, name and detail; render Turkish compound nouns and idioms by their meaning. \
Reply with the prompt only, without quotes or explanations.";
const ENRICH: &str = " Then add a few concrete visual details (setting, light, composition, art style) that fit the mood of the request. \
Match its tone: a playful or funny request gets a lively, expressive illustration or cinematic look, not a stiff stock photo. \
If the user names a style, use that style. Never change the subject. Stay under 80 words.";

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Anahtar yok ya da geçersiz; arayüz anahtar sihirbazını açar.
    Key,
    Quota,
    Network,
    Other,
}

#[derive(Debug, Serialize)]
pub struct Failure {
    kind: Kind,
    message: String,
}

fn fail(kind: Kind, message: impl Into<String>) -> Failure {
    Failure { kind, message: message.into() }
}

#[derive(Clone, Serialize, Deserialize)]
struct Credentials {
    account: String,
    token: String,
}

/// Anahtar zinciri bir kez okunur; her istekte yeniden izin sorulmasın.
static CACHE: Mutex<Option<Credentials>> = Mutex::new(None);

static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()
        .expect("HTTP istemcisi")
});

fn entry() -> Result<Entry, Failure> {
    Entry::new(SERVICE, USER).map_err(keychain_failure)
}

fn keychain_failure(e: KeyringError) -> Failure {
    fail(Kind::Other, format!("Anahtar zinciri: {e}"))
}

/// Anahtar zinciri sistem sorusu açabildiği için ayrı iş parçacığında çalışır.
async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| fail(Kind::Other, e.to_string()))?
}

fn read_credentials() -> Result<Option<Credentials>, Failure> {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if cache.is_none() {
        match entry()?.get_password() {
            Ok(secret) => *cache = serde_json::from_str(&secret).ok(),
            Err(KeyringError::NoEntry) => {}
            Err(e) => return Err(keychain_failure(e)),
        }
    }
    Ok(cache.clone())
}

async fn credentials() -> Result<Credentials, Failure> {
    blocking(read_credentials)
        .await?
        .ok_or_else(|| fail(Kind::Key, "Cloudflare anahtarı gerekli"))
}

/// Cloudflare hata gövdesini kısa bir Türkçe bildirime çevirir.
fn explain(status: u16, body: &Value) -> Failure {
    let error = &body["errors"][0];
    let code = error["code"].as_u64().unwrap_or(0);
    let detail = error["message"].as_str().unwrap_or("");
    let lower = detail.to_lowercase();
    if code == 3036 || code == 4006 || lower.contains("daily free allocation") {
        fail(Kind::Quota, "Günlük ücretsiz kota doldu · 00:00 UTC'de yenilenir")
    } else if status == 429 {
        fail(Kind::Quota, "Cloudflare yoğun · birazdan yeniden dene")
    } else if lower.contains("nsfw") {
        fail(Kind::Other, "İstem güvenlik filtresine takıldı")
    } else if matches!(status, 401 | 403) || code == 7003 || code == 10000 {
        fail(Kind::Key, "Hesap kimliği ya da anahtar geçersiz")
    } else {
        let short: String = detail.chars().take(60).collect();
        fail(Kind::Other, format!("Cloudflare hatası {status} {short}").trim_end())
    }
}

fn network(e: reqwest::Error) -> Failure {
    if e.is_timeout() {
        fail(Kind::Network, "Cloudflare yanıt vermedi")
    } else {
        fail(Kind::Network, "Cloudflare'e ulaşılamadı · ağı kontrol et")
    }
}

fn request(credentials: &Credentials, model: &str) -> reqwest::RequestBuilder {
    let url = format!(
        "https://api.cloudflare.com/client/v4/accounts/{}/ai/run/{model}",
        credentials.account
    );
    CLIENT.post(url).bearer_auth(&credentials.token)
}

async fn send(model: &str, request: reqwest::RequestBuilder) -> Result<Value, Failure> {
    let response = request.send().await.map_err(network)?;
    let status = response.status();
    let bytes = response.bytes().await.map_err(network)?;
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

async fn run(credentials: &Credentials, model: &str, input: Value) -> Result<Value, Failure> {
    send(model, request(credentials, model).json(&input)).await
}

fn prompt_text(text: Option<&str>) -> Option<String> {
    let text = text?.trim().trim_matches('"').trim();
    (!text.is_empty()).then(|| text.chars().take(PROMPT_LIMIT).collect())
}

/// Kelime kelime çeviri; sınama ve yedek için.
async fn to_english(credentials: &Credentials, text: &str) -> Result<String, Failure> {
    let input = json!({ "text": text, "source_lang": "tr", "target_lang": "en" });
    let result = run(credentials, TRANSLATE_MODEL, input).await?;
    prompt_text(result["translated_text"].as_str()).ok_or_else(|| fail(Kind::Other, "Çeviri alınamadı"))
}

/// Dil modeli bağlamı anlayarak çevirir; istenirse görsel ayrıntı ekler.
async fn rewrite(credentials: &Credentials, text: &str, enrich: bool) -> Result<String, Failure> {
    let system = if enrich { format!("{FAITHFUL}{ENRICH}") } else { FAITHFUL.to_string() };
    let input = json!({
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": text },
        ],
        "temperature": if enrich { 0.7 } else { 0.2 },
        "max_completion_tokens": 400,
        "chat_template_kwargs": { "enable_thinking": false },
    });
    let result = run(credentials, REWRITE_MODEL, input).await?;
    let content = result["choices"][0]["message"]["content"]
        .as_str()
        .or_else(|| result["response"].as_str());
    prompt_text(content).ok_or_else(|| fail(Kind::Other, "Çeviri alınamadı"))
}

#[tauri::command]
pub async fn translate(prompt: String, enrich: bool) -> Result<String, Failure> {
    let line = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
    let credentials = credentials().await?;
    let english = match rewrite(&credentials, &line, enrich).await {
        // Dil modeli kullanılamazsa düz çeviriyle devam edilir.
        Err(Failure { kind: Kind::Other, .. }) => to_english(&credentials, &line).await?,
        other => other?,
    };
    #[cfg(debug_assertions)]
    eprintln!("Çeviri: {line} -> {english}");
    Ok(english)
}

/// İstenen boyuta en yakın, modelin kabul ettiği kenar (16'nın katı).
fn side(size: u32) -> u32 {
    size.clamp(MIN_SIDE, 1024).div_ceil(16) * 16
}

/// Tek görsel üretir; arayüz istenen sayı kadar çağırır, gelen kare hemen açılır.
#[tauri::command]
pub async fn generate(prompt: String, size: u32) -> Result<String, Failure> {
    let side = side(size).to_string();
    // Her çağrıda farklı tohum: aynı istemden farklı görseller çıksın.
    let seed = RandomState::new().build_hasher().finish() % 2_147_483_647;
    // Bu model yalnız multipart kabul eder; adım sayısı sabittir.
    let form = reqwest::multipart::Form::new()
        .text("prompt", prompt)
        .text("width", side.clone())
        .text("height", side)
        .text("seed", seed.to_string());
    let credentials = credentials().await?;
    let result = send(IMAGE_MODEL, request(&credentials, IMAGE_MODEL).multipart(form)).await?;
    let image = result["image"]
        .as_str()
        .ok_or_else(|| fail(Kind::Other, "Görsel alınamadı"))?;
    let kind = if image.starts_with("iVBOR") { "png" } else { "jpeg" };
    Ok(format!("data:image/{kind};base64,{image}"))
}

/// Kayıtlı hesap kimliği; anahtarın kendisi arayüze verilmez.
#[tauri::command]
pub async fn key_account() -> Result<Option<String>, Failure> {
    Ok(blocking(read_credentials).await?.map(|c| c.account))
}

fn checked(account: &str, token: &str) -> Result<Credentials, Failure> {
    let (account, token) = (account.trim(), token.trim());
    if account.len() != 32 || !account.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(fail(Kind::Key, "Hesap kimliği 32 karakter olmalı (0-9, a-f)"));
    }
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(fail(Kind::Key, "API anahtarını yapıştır"));
    }
    Ok(Credentials { account: account.into(), token: token.into() })
}

/// Anahtar küçük bir çeviriyle sınanır, ancak çalışıyorsa saklanır.
#[tauri::command]
pub async fn save_key(account: String, token: String) -> Result<(), Failure> {
    let credentials = checked(&account, &token)?;
    match to_english(&credentials, "merhaba").await {
        // Kota hatası kimlik doğrulandıktan sonra gelir; anahtar geçerlidir.
        Ok(_) | Err(Failure { kind: Kind::Quota, .. }) => {}
        Err(e) => return Err(e),
    }
    blocking(move || {
        let secret = serde_json::to_string(&credentials).map_err(|e| fail(Kind::Other, e.to_string()))?;
        entry()?.set_password(&secret).map_err(keychain_failure)?;
        *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(credentials);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn delete_key() -> Result<(), Failure> {
    blocking(|| {
        match entry()?.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => {}
            Err(e) => return Err(keychain_failure(e)),
        }
        *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(())
    })
    .await
}

/// Anahtarın alındığı sayfa tarayıcıda açılır.
#[tauri::command]
pub fn open_dashboard() -> Result<(), Failure> {
    let mut command = if cfg!(windows) {
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        std::process::Command::new("open")
    };
    command
        .arg(DASHBOARD)
        .spawn()
        .map(drop)
        .map_err(|e| fail(Kind::Other, e.to_string()))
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
        assert!(daily.message.starts_with("Günlük"));
        assert!(error(429, 3040, "Capacity temporarily exceeded").message.contains("yoğun"));
        assert_eq!(error(401, 10000, "Authentication error").kind, Kind::Key);
        assert_eq!(error(404, 7003, "Could not route to /accounts/x").kind, Kind::Key);
        assert!(error(400, 3030, "Input prompt contains NSFW content.").message.contains("filtre"));
        assert_eq!(explain(500, &Value::Null).message, "Cloudflare hatası 500");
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
    fn credentials_are_checked_before_use() {
        let id = "0123456789abcdef0123456789ABCDEF";
        assert!(checked(&format!(" {id} "), " tok_en-1 ").is_ok());
        // Hesap kimliği URL'ye girdiği için başka karakter kabul edilmez.
        assert!(checked("../../0123456789abcdef0123456789", "t").is_err());
        assert!(checked(id, "").is_err());
        assert!(checked(id, "iki parça").is_err());
    }
}
