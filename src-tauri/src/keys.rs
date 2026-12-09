//! API anahtarları: bütün sağlayıcıların anahtarları sistem anahtar zincirinde tek
//! kayıtta durur (tek izin sorusu). Bir sağlayıcıya birden fazla anahtar girilebilir;
//! kotası dolan anahtar yenilenme anına kadar atlanır, sonra yeniden kullanılır.
//!
//! Arayüze anahtarın kendisi değil, yalnız son dört karakteri gider.

use std::{
    collections::{hash_map::RandomState, HashMap},
    fs,
    future::Future,
    hash::{BuildHasher, Hasher},
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

use keyring::{Entry, Error as KeyringError};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::i18n::t;
use crate::net::{blocking, fail, now, Failure, Kind};
use crate::{cloudflare, deepl, gemini, huggingface, openai};

const SERVICE: &str = "com.kipic.desktop";
const USER: &str = "keys";
/// Faz 2'nin tek Cloudflare kaydı; ilk okumada yeni kayda taşınır.
const OLD_USER: &str = "cloudflare";
/// Geçersiz çıkan anahtar bu süre atlanır (kullanıcı düzeltebilir).
const INVALID_PAUSE: u64 = 3600;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Gemini,
    Openai,
    Cloudflare,
    Huggingface,
    /// Yalnız çeviri.
    Deepl,
}

impl Provider {
    pub const ALL: [Provider; 5] = [Provider::Gemini, Provider::Openai, Provider::Cloudflare, Provider::Huggingface, Provider::Deepl];
    /// Görsel üreten sağlayıcılar (öncelik çipleri).
    pub const IMAGES: [Provider; 4] = [Provider::Gemini, Provider::Openai, Provider::Cloudflare, Provider::Huggingface];

    pub fn name(self) -> &'static str {
        match self {
            Provider::Gemini => "Gemini",
            Provider::Openai => "OpenAI",
            Provider::Cloudflare => "Cloudflare",
            Provider::Huggingface => "Hugging Face",
            Provider::Deepl => "DeepL",
        }
    }

    /// Ücretli mi (Cloudflare'in günlük, DeepL'in aylık ücretsiz payı var).
    pub fn paid(self) -> bool {
        !matches!(self, Provider::Cloudflare | Provider::Deepl)
    }

    /// Görsel üretmez, yalnız çevirir.
    pub fn translator(self) -> bool {
        self == Provider::Deepl
    }

    fn page(self) -> &'static str {
        match self {
            Provider::Gemini => "https://aistudio.google.com/apikey",
            Provider::Openai => "https://platform.openai.com/api-keys",
            Provider::Cloudflare => "https://dash.cloudflare.com/?to=/:account/ai/workers-ai",
            Provider::Huggingface => "https://huggingface.co/settings/tokens",
            Provider::Deepl => "https://www.deepl.com/your-account/keys",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Key {
    pub id: String,
    pub token: String,
    /// Yalnız Cloudflare: hesap kimliği (URL'ye girer).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

type Store = HashMap<Provider, Vec<Key>>;

/// Anahtar zinciri bir kez okunur; her istekte yeniden izin sorulmasın.
static CACHE: Mutex<Option<Store>> = Mutex::new(None);

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    Quota,
    Invalid,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Pause {
    until: u64,
    reason: Reason,
}

/// Kotası dolan ya da geçersiz anahtarlar; uygulama kapansa da hatırlansın diye
/// yapılandırma klasöründe `limits.json` (anahtar içermez, yalnız kimlik).
static PAUSED: Mutex<Option<HashMap<String, Pause>>> = Mutex::new(None);
static LIMITS_PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn init(app: &AppHandle) {
    if let Ok(dir) = app.path().app_config_dir() {
        let _ = LIMITS_PATH.set(dir.join("limits.json"));
    }
}

fn with_paused<T>(f: impl FnOnce(&mut HashMap<String, Pause>) -> T) -> T {
    let mut paused = PAUSED.lock().unwrap_or_else(|e| e.into_inner());
    let map = paused.get_or_insert_with(|| {
        LIMITS_PATH
            .get()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    });
    let t = now();
    map.retain(|_, p| p.until > t);
    f(map)
}

fn store_paused(map: &HashMap<String, Pause>) {
    if let (Some(path), Ok(json)) = (LIMITS_PATH.get(), serde_json::to_string(map)) {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(path, json);
    }
}

fn pause(id: &str, until: u64, reason: Reason) {
    with_paused(|map| {
        map.insert(id.to_string(), Pause { until, reason });
        store_paused(map);
    });
}

fn paused(id: &str) -> Option<Pause> {
    with_paused(|map| map.get(id).copied())
}

fn entry(user: &str) -> Result<Entry, Failure> {
    Entry::new(SERVICE, user).map_err(keychain_failure)
}

fn keychain_failure(e: KeyringError) -> Failure {
    fail(Kind::Other, t!("error.keyStore", error = e))
}

fn new_id() -> String {
    format!("{:016x}", RandomState::new().build_hasher().finish())
}

fn read_store() -> Result<Store, Failure> {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(store) = cache.as_ref() {
        return Ok(store.clone());
    }
    let mut store: Store = match entry(USER)?.get_password() {
        Ok(secret) => serde_json::from_str(&secret).unwrap_or_default(),
        Err(KeyringError::NoEntry) => Store::new(),
        Err(e) => return Err(keychain_failure(e)),
    };
    // Eski tek Cloudflare kaydı yeni kayda taşınır.
    if let Ok(old) = entry(OLD_USER)?.get_password() {
        #[derive(Deserialize)]
        struct Old {
            account: String,
            token: String,
        }
        if let Ok(old) = serde_json::from_str::<Old>(&old) {
            let list = store.entry(Provider::Cloudflare).or_default();
            if !list.iter().any(|k| k.token == old.token) {
                list.push(Key { id: new_id(), token: old.token, account: Some(old.account) });
            }
            // Önbellek kilidi burada tutuluyor: yalnız anahtar zincirine yazılır.
            save_secret(&store)?;
        }
        let _ = entry(OLD_USER)?.delete_credential();
    }
    *cache = Some(store.clone());
    Ok(store)
}

fn save_secret(store: &Store) -> Result<(), Failure> {
    let secret = serde_json::to_string(store).map_err(|e| fail(Kind::Other, e.to_string()))?;
    entry(USER)?.set_password(&secret).map_err(keychain_failure)
}

/// Önbellek kilidi tutulurken çağrılmamalı (kilit yeniden alınamaz).
fn write_store(store: &Store) -> Result<(), Failure> {
    save_secret(store)?;
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(store.clone());
    Ok(())
}

async fn store() -> Result<Store, Failure> {
    blocking(read_store).await
}

/// Şu an kullanılabilecek anahtarlar, giriş sırasıyla.
pub async fn usable(provider: Provider) -> Vec<Key> {
    let keys = store().await.ok().and_then(|mut s| s.remove(&provider)).unwrap_or_default();
    keys.into_iter().filter(|k| paused(&k.id).is_none()).collect()
}

/// Kotada olsa da kayıtlı anahtarı var mı.
pub async fn has_any(provider: Provider) -> bool {
    store().await.ok().is_some_and(|s| s.get(&provider).is_some_and(|k| !k.is_empty()))
}

/// Sağlayıcının anahtarları sırayla denenir. Kota dolarsa anahtar yenilenene kadar,
/// geçersizse bir saat kenara konur ve sıradaki anahtara geçilir. Ağ hatası ve
/// istemden kaynaklanan hatalarda diğer anahtarlar denenmez.
pub async fn with_keys<T, F, Fut>(provider: Provider, mut f: F) -> Result<T, Failure>
where
    F: FnMut(Key) -> Fut,
    Fut: Future<Output = Result<T, Failure>>,
{
    let keys = usable(provider).await;
    let mut first: Option<Failure> = None;
    for key in keys {
        let id = key.id.clone();
        match f(key).await {
            Ok(value) => return Ok(value),
            Err(e) => {
                eprintln!("{}", t!("log.keyFailed", provider = provider.name(), tail = &id[id.len() - 4..], error = e.message));
                let next = match e.kind {
                    Kind::Quota => {
                        pause(&id, e.until.unwrap_or_else(|| crate::net::after(60)), Reason::Quota);
                        true
                    }
                    Kind::Key => {
                        pause(&id, crate::net::after(INVALID_PAUSE), Reason::Invalid);
                        true
                    }
                    _ => false,
                };
                first.get_or_insert(e);
                if !next {
                    break;
                }
            }
        }
    }
    let mut error = first.unwrap_or_else(|| fail(Kind::Key, t!("error.noKey", provider = provider.name())));
    if error.kind == Kind::Key {
        error.provider = Some(provider);
    }
    Err(error)
}

// ---- Arayüz ----

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyView {
    id: String,
    /// Son dört karakter; anahtarın kendisi arayüze verilmez.
    tail: String,
    account: Option<String>,
    paused: Option<Reason>,
    until: Option<u64>,
}

#[derive(Serialize)]
pub struct ProviderView {
    id: Provider,
    name: &'static str,
    paid: bool,
    /// Yalnız çeviri; arayüz ayrı başlık altında gösterir.
    translator: bool,
    keys: Vec<KeyView>,
}

fn view(provider: Provider, keys: &[Key]) -> ProviderView {
    ProviderView {
        id: provider,
        name: provider.name(),
        paid: provider.paid(),
        translator: provider.translator(),
        keys: keys
            .iter()
            .map(|k| {
                let p = paused(&k.id);
                let tail: String = k.token.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
                KeyView {
                    id: k.id.clone(),
                    tail,
                    account: k.account.clone(),
                    paused: p.map(|p| p.reason),
                    until: p.map(|p| p.until),
                }
            })
            .collect(),
    }
}

#[tauri::command]
pub async fn keys_list() -> Result<Vec<ProviderView>, Failure> {
    let store = store().await?;
    Ok(Provider::ALL
        .iter()
        .map(|&p| view(p, store.get(&p).map(Vec::as_slice).unwrap_or(&[])))
        .collect())
}

fn clean_token(token: &str) -> Result<String, Failure> {
    let token = token.trim();
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(fail(Kind::Key, t!("error.pasteKey")));
    }
    Ok(token.to_string())
}

/// Anahtar ücretsiz (Cloudflare'de çok küçük) bir istekle sınanır, çalışıyorsa saklanır.
#[tauri::command]
pub async fn key_add(provider: Provider, token: String, account: Option<String>) -> Result<ProviderView, Failure> {
    let token = clean_token(&token)?;
    let account = match provider {
        Provider::Cloudflare => Some(cloudflare::checked_account(account.as_deref().unwrap_or(""))?),
        _ => None,
    };
    let key = Key { id: new_id(), token, account };
    let check = match provider {
        Provider::Gemini => gemini::check(&key).await,
        Provider::Openai => openai::check(&key).await,
        Provider::Cloudflare => cloudflare::check(&key).await,
        Provider::Huggingface => huggingface::check(&key).await,
        Provider::Deepl => deepl::check(&key).await,
    };
    match check {
        // Kota hatası kimlik doğrulandıktan sonra gelir; anahtar geçerlidir.
        Ok(()) | Err(Failure { kind: Kind::Quota, .. }) => {}
        Err(e) => return Err(e),
    }
    blocking(move || {
        let mut store = read_store()?;
        let list = store.entry(provider).or_default();
        if list.iter().any(|k| k.token == key.token) {
            return Err(fail(Kind::Other, t!("error.duplicateKey")));
        }
        list.push(key);
        write_store(&store)?;
        Ok(view(provider, &store[&provider]))
    })
    .await
}

#[tauri::command]
pub async fn key_remove(provider: Provider, id: String) -> Result<ProviderView, Failure> {
    blocking(move || {
        let mut store = read_store()?;
        let list = store.entry(provider).or_default();
        list.retain(|k| k.id != id);
        if store.values().all(Vec::is_empty) {
            match entry(USER)?.delete_credential() {
                Ok(()) | Err(KeyringError::NoEntry) => {}
                Err(e) => return Err(keychain_failure(e)),
            }
            *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(store.clone());
        } else {
            write_store(&store)?;
        }
        Ok(view(provider, store.get(&provider).map(Vec::as_slice).unwrap_or(&[])))
    })
    .await
}

/// Anahtarın alındığı sayfa tarayıcıda açılır (adresler sabit).
#[tauri::command]
pub fn open_key_page(provider: Provider) -> Result<(), Failure> {
    let mut command = if cfg!(windows) {
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        std::process::Command::new("open")
    };
    command
        .arg(provider.page())
        .spawn()
        .map(drop)
        .map_err(|e| fail(Kind::Other, e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_never_carry_the_token() {
        let keys = [Key { id: "abcdef0123456789".into(), token: "sk-secret-1234".into(), account: None }];
        let json = serde_json::to_string(&view(Provider::Openai, &keys)).unwrap();
        assert!(!json.contains("secret"));
        assert!(json.contains("\"tail\":\"1234\""));
        assert!(json.contains("\"paid\":true"));
    }

    #[test]
    fn tokens_are_cleaned() {
        assert_eq!(clean_token("  hf_abc \n").unwrap(), "hf_abc");
        assert!(clean_token("").is_err());
        assert!(clean_token("iki parça").is_err());
    }
}
