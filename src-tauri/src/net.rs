//! Bütün kaynakların ortak parçaları: hata türü, HTTP istemcisi, zaman yardımcıları.
//!
//! Ağ istekleri yalnız Rust'tan yapılır; anahtarlar arayüze geri verilmez.

use std::{
    sync::LazyLock,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;

use crate::i18n::{self, t};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Anahtar geçersiz; arayüz geliştirici seçeneklerini açar.
    Key,
    /// Kota ya da kredi bitti; anahtar `retry` süresince atlanır.
    Quota,
    Network,
    /// Ne anahtar ne model var: arayüz titrer ve ayarları açar.
    Setup,
    Other,
}

#[derive(Debug, Serialize)]
pub struct Failure {
    pub kind: Kind,
    pub message: String,
    /// Kota hatasında anahtarın yeniden denenebileceği an (Unix saniyesi).
    #[serde(skip)]
    pub until: Option<u64>,
    /// Anahtar hatasında hangi sağlayıcı: bildirimdeki "Anahtarı gir" o alanı açar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<crate::keys::Provider>,
}

pub fn fail(kind: Kind, message: impl Into<String>) -> Failure {
    Failure { kind, message: message.into(), until: None, provider: None }
}

/// Kota hatası: `until` anına kadar bu anahtar atlanır.
pub fn quota(message: impl Into<String>, until: u64) -> Failure {
    Failure { kind: Kind::Quota, message: message.into(), until: Some(until), provider: None }
}

pub static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()
        .expect("HTTP client")
});

/// Görsel istekleri dil modelinden uzun sürebilir.
pub const IMAGE_TIMEOUT: Duration = Duration::from_secs(120);

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn after(seconds: u64) -> u64 {
    now() + seconds
}

/// Bir sonraki günün `hour`:00 UTC anı (Cloudflare 00:00, Gemini ~08:00 UTC = gece yarısı Pasifik).
pub fn next_utc(hour: u64) -> u64 {
    next_utc_from(now(), hour)
}

fn next_utc_from(now: u64, hour: u64) -> u64 {
    let day = 86_400;
    let today = now - now % day + hour * 3600;
    if today > now { today } else { today + day }
}

pub fn network(provider: &str, e: reqwest::Error) -> Failure {
    if e.is_timeout() {
        fail(Kind::Network, t!("error.noResponse", provider = provider))
    } else {
        fail(Kind::Network, t!("error.unreachable", provider = provider))
    }
}

/// Hata ayrıntısının kısa hâli; bildirime sığsın.
pub fn short(text: &str) -> String {
    text.chars().take(60).collect::<String>().trim().to_string()
}

/// İstem metni temizlenir; boşsa `None`.
pub fn prompt_text(text: Option<&str>, limit: usize) -> Option<String> {
    let text = text?.trim().trim_matches('"').trim();
    (!text.is_empty()).then(|| text.chars().take(limit).collect())
}

/// Anahtar zinciri sistem sorusu açabildiği için ayrı iş parçacığında çalışır.
pub async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, Failure> + Send + 'static) -> Result<T, Failure> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| fail(Kind::Other, e.to_string()))?
}

/// Görsel modeline istemi çeviren dil modellerinin ortak yönergesi; istem dili adıyla.
fn faithful(language: &str) -> String {
    format!(
        "You turn a user's request into one English prompt for an image generation model. \
The request is usually written in {language}, but it may be in any language. \
Translate faithfully and keep every subject, name and detail; render compound nouns and idioms by their meaning. \
Reply with the prompt only, without quotes or explanations."
    )
}
pub const ENRICH: &str = " Then add a few concrete visual details (setting, light, composition, art style) that fit the mood of the request. \
Match its tone: a playful or funny request gets a lively, expressive illustration or cinematic look, not a stiff stock photo. \
If the user names a style, use that style. Never change the subject. Stay under 80 words.";

/// "Bunun gibi daha fazla": görsel girişi alan modellere giden yönerge.
pub fn variation(prompt: &str) -> String {
    format!(
        "Create a new variation of this image. Keep the subject, style, colors and mood, but change the composition, \
pose and small details so it is clearly a different picture. The image shows: {prompt}"
    )
}

/// `data:image/png;base64,…` adresinden türü ve base64 gövdesi.
pub fn data_url(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("data:")?;
    let (mime, data) = rest.split_once(";base64,")?;
    mime.starts_with("image/").then_some((mime, data))
}

pub fn instruction(enrich: bool) -> String {
    let base = faithful(&i18n::english_name(i18n::prompt()));
    if enrich { base + ENRICH } else { base }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_urls_are_split() {
        assert_eq!(data_url("data:image/jpeg;base64,/9j/AA"), Some(("image/jpeg", "/9j/AA")));
        assert_eq!(data_url("data:text/html;base64,PGI+"), None);
        assert_eq!(data_url("https://x/y.png"), None);
    }

    #[test]
    fn next_reset_is_in_the_future() {
        let noon = 20_000 * 86_400 + 12 * 3600;
        assert_eq!(next_utc_from(noon, 0), 20_001 * 86_400);
        assert_eq!(next_utc_from(noon, 8), 20_001 * 86_400 + 8 * 3600);
        assert_eq!(next_utc_from(noon - 6 * 3600, 8), 20_000 * 86_400 + 8 * 3600);
    }
}
