//! Kaynak sırası kullanıcının öncelik listesinden gelir (varsayılan: Gemini, OpenAI,
//! Cloudflare, Hugging Face, yerel). Anahtarı olmayan kaynak atlanır; kotası dolan
//! anahtar sıradaki anahtara, sağlayıcının bütün anahtarları dolarsa sıradaki kaynağa
//! bırakır. Kota yenilenince yeniden öncelikli kaynak kullanılır (keys.rs).
//!
//! "Yerel" tek çiptir: büyük model kuruluysa o, değilse küçük; büyük hata verirse küçük.
//!
//! Çeviri: Gemini ve OpenAI görsel modelleri Türkçeyi kendileri anlar; zenginleştirme
//! açıksa kendi metin modelleri yazar. Cloudflare kendi dil modeliyle çevirir. Hugging
//! Face'in kendi çevirisi yok: sıradaki anahtarlı metin modeli, o da yoksa yerel çeviri.
//! Yerel üretimde istem yerelde (opus-mt) çevrilir, internete çıkılmaz.

use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::engine::{self, Local};
use crate::keys::{self, Provider};
use crate::i18n::{self, t};
use crate::net::{fail, Failure, Kind};
use crate::{cloudflare, gemini, huggingface, openai, settings, translate_service};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Gemini,
    Openai,
    Cloudflare,
    Huggingface,
    Large,
    Small,
}

impl Source {
    fn of(provider: Provider) -> Source {
        match provider {
            Provider::Gemini => Source::Gemini,
            Provider::Openai => Source::Openai,
            Provider::Cloudflare => Source::Cloudflare,
            Provider::Huggingface => Source::Huggingface,
        }
    }

    fn provider(self) -> Option<Provider> {
        match self {
            Source::Gemini => Some(Provider::Gemini),
            Source::Openai => Some(Provider::Openai),
            Source::Cloudflare => Some(Provider::Cloudflare),
            Source::Huggingface => Some(Provider::Huggingface),
            Source::Large | Source::Small => None,
        }
    }
}

/// Öncelik listesindeki çip kimliği sağlayıcıya çevrilir; "local" için `None`.
fn slot_provider(slot: &str) -> Option<Provider> {
    Provider::ALL.into_iter().find(|p| serde_json::to_value(p).ok().and_then(|v| v.as_str().map(|s| s == slot)) == Some(true))
}

fn locals(app: &AppHandle) -> Vec<Source> {
    engine::ready(app)
        .into_iter()
        .map(|l| if l == Local::Large { Source::Large } else { Source::Small })
        .collect()
}

/// Şu an kullanılabilecek kaynaklar, öncelik sırasıyla.
async fn order(app: &AppHandle) -> Vec<Source> {
    let mut list = Vec::new();
    for slot in settings::load(app).order {
        match slot_provider(&slot) {
            Some(p) if !keys::usable(p).await.is_empty() => list.push(Source::of(p)),
            Some(_) => {}
            None => list.extend(locals(app)),
        }
    }
    list
}

/// Hiç kaynak kullanılamıyorsa: anahtar ya da model hiç yoksa kurulum, varsa kota.
async fn nothing_usable(app: &AppHandle) -> Failure {
    let mut keyed = false;
    for p in Provider::ALL {
        keyed |= keys::has_any(p).await;
    }
    if keyed || !locals(app).is_empty() {
        fail(Kind::Quota, t!("error.allQuota"))
    } else {
        fail(Kind::Setup, t!("error.setup"))
    }
}

/// Sağlayıcının kendi metin modeliyle çeviri (anahtarlar sırayla).
async fn rewrite(provider: Provider, line: &str, enrich: bool) -> Result<String, Failure> {
    keys::with_keys(provider, |key| {
        let line = line.to_string();
        async move {
            match provider {
                Provider::Gemini => gemini::translate(key, line, enrich).await,
                Provider::Openai => openai::translate(key, line, enrich).await,
                Provider::Cloudflare => cloudflare::translate(key, line, enrich).await,
                Provider::Huggingface => Err(fail(Kind::Other, t!("error.hf.noTranslate"))),
            }
        }
    })
    .await
}

/// Kendi çevirisi olmayan kaynak için en iyi çevirmen: yerel öncelikliyse önce opus-mt,
/// sonra öncelik sırasındaki anahtarlı metin modelleri; hiçbiri yoksa istem olduğu gibi.
async fn any_translation(app: &AppHandle, line: &str, enrich: bool, local_first: bool) -> String {
    // opus-mt yalnız Türkçeden çevirir.
    let local = translate_service::available(app) && i18n::prompt() == "tr";
    if local_first && local {
        if let Ok(english) = translate_service::translate(app, line).await {
            return english;
        }
    }
    for slot in settings::load(app).order {
        let Some(p) = slot_provider(&slot).filter(|&p| p != Provider::Huggingface) else { continue };
        if keys::usable(p).await.is_empty() {
            continue;
        }
        match rewrite(p, line, enrich && !local_first).await {
            Ok(english) => return english,
            Err(e) => eprintln!("{}", t!("log.translateFailed", provider = p.name(), error = e.message)),
        }
    }
    if !local_first && local {
        if let Ok(english) = translate_service::translate(app, line).await {
            return english;
        }
    }
    line.to_string()
}

#[derive(Serialize)]
pub struct Translation {
    english: String,
    source: Source,
}

#[tauri::command]
pub async fn translate(app: AppHandle, prompt: String, enrich: bool) -> Result<Translation, Failure> {
    let line = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some(&source) = order(&app).await.first() else {
        return Err(nothing_usable(&app).await);
    };
    // İngilizce yazan kullanıcının istemi çevrilmez; yalnız zenginleştirme açıksa yazılır.
    if i18n::prompt() == "en" {
        let english = match source {
            _ if !enrich => line,
            Source::Large | Source::Small => line,
            Source::Gemini | Source::Openai | Source::Cloudflare => {
                let provider = source.provider().expect("API");
                rewrite(provider, &line, true).await.unwrap_or(line)
            }
            Source::Huggingface => any_translation(&app, &line, true, false).await,
        };
        return Ok(Translation { english, source });
    }
    let english = match source {
        // Görsel modeli Türkçeyi anlar; yalnız zenginleştirme için dil modeline gidilir.
        Source::Gemini | Source::Openai if !enrich => line,
        Source::Gemini | Source::Openai => {
            let provider = source.provider().expect("API");
            rewrite(provider, &line, true).await.unwrap_or(line)
        }
        Source::Cloudflare => match rewrite(Provider::Cloudflare, &line, enrich).await {
            Ok(english) => english,
            Err(_) => any_translation(&app, &line, enrich, false).await,
        },
        Source::Huggingface => any_translation(&app, &line, enrich, false).await,
        Source::Large | Source::Small => any_translation(&app, &line, false, true).await,
    };
    #[cfg(debug_assertions)]
    eprintln!("{}", t!("log.translation", source = format!("{source:?}"), prompt = prompt, english = english));
    Ok(Translation { english, source })
}

#[derive(Serialize)]
pub struct Image {
    data: String,
    source: Source,
}

async fn generate_one(app: &AppHandle, source: Source, prompt: &str, size: u32, seed: u64) -> Result<String, Failure> {
    let Some(provider) = source.provider() else {
        let local = if source == Source::Large { Local::Large } else { Local::Small };
        return engine::generate(app, local, prompt, size, seed).await;
    };
    keys::with_keys(provider, |key| {
        let prompt = prompt.to_string();
        async move {
            match provider {
                Provider::Gemini => gemini::generate(key, prompt).await,
                Provider::Openai => openai::generate(key, prompt, size).await,
                Provider::Cloudflare => cloudflare::generate(key, prompt, size, seed).await,
                Provider::Huggingface => huggingface::generate(key, prompt, size, seed).await,
            }
        }
    })
    .await
}

#[tauri::command]
pub async fn generate(app: AppHandle, prompt: String, size: u32, source: Source) -> Result<Image, Failure> {
    // Her çağrıda farklı tohum: aynı istemden farklı görseller çıksın.
    let seed = RandomState::new().build_hasher().finish() % 2_147_483_647;
    let list = order(&app).await;
    if list.is_empty() {
        return Err(nothing_usable(&app).await);
    }
    let start = list.iter().position(|&s| s == source).unwrap_or(0);
    let mut first_error: Option<Failure> = None;
    for &next in &list[start..] {
        match generate_one(&app, next, &prompt, size, seed).await {
            Ok(data) => return Ok(Image { data, source: next }),
            Err(e) => {
                eprintln!("{}", t!("log.generateFailed", source = format!("{next:?}"), error = e.message));
                first_error.get_or_insert(e);
            }
        }
    }
    Err(first_error.unwrap_or_else(|| fail(Kind::Other, t!("error.noSource"))))
}

/// Ayarlar sayfası için: motor var mı, indirilebilir mi.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineState {
    ready: bool,
    downloadable: bool,
}

#[tauri::command]
pub fn engine_state(app: AppHandle) -> EngineState {
    EngineState {
        ready: engine::server_path(&app).is_some(),
        downloadable: crate::models::ENGINE.is_some(),
    }
}

/// Öncelik çipleri ve uyarı işaretleri için kaynakların durumu.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotState {
    id: String,
    name: String,
    paid: bool,
    /// Anahtarı ya da modeli var.
    configured: bool,
    /// Şu an kullanılabilir (anahtarlardan biri kotada değil).
    ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourcesState {
    slots: Vec<SlotState>,
    /// En az bir kaynak kurulu: uyarı işaretleri gizlenir.
    configured: bool,
}

#[tauri::command]
pub async fn sources_state(app: AppHandle) -> SourcesState {
    let mut slots = Vec::new();
    for slot in settings::load(&app).order {
        let state = match slot_provider(&slot) {
            Some(p) => SlotState {
                id: slot,
                name: p.name().to_string(),
                paid: p.paid(),
                configured: keys::has_any(p).await,
                ready: !keys::usable(p).await.is_empty(),
            },
            None => {
                let local = locals(&app);
                let name = match local.first() {
                    Some(Source::Large) => t!("source.largeTitle"),
                    Some(_) => t!("source.smallTitle"),
                    None => t!("source.local"),
                };
                SlotState { id: slot, name, paid: false, configured: !local.is_empty(), ready: !local.is_empty() }
            }
        };
        slots.push(state);
    }
    let configured = slots.iter().any(|s| s.configured);
    SourcesState { slots, configured }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_name_providers() {
        assert_eq!(slot_provider("gemini"), Some(Provider::Gemini));
        assert_eq!(slot_provider("huggingface"), Some(Provider::Huggingface));
        assert_eq!(slot_provider("local"), None);
    }
}
