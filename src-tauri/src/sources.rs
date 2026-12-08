//! Kaynak sırası: büyük yerel, küçük yerel, Cloudflare. Hazır olan ilki seçilir;
//! yerel üretim hata verirse sıradakine geçilir.
//!
//! Çeviri kaynağı izler: yerel üretimde istem yerelde (opus-mt) çevrilir,
//! internete çıkılmaz; yerel çeviri yoksa Cloudflare'e, o da yoksa istem
//! olduğu gibi gider. Cloudflare'de gemma çevirip zenginleştirir.

use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::cloudflare::{self, fail, Failure, Kind};
use crate::engine::{self, Local};
use crate::translate_service;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Large,
    Small,
    Cloudflare,
}

impl Source {
    fn local(self) -> Option<Local> {
        match self {
            Source::Large => Some(Local::Large),
            Source::Small => Some(Local::Small),
            Source::Cloudflare => None,
        }
    }
}

/// Sıradaki kaynaklar, en iyisi önce. Cloudflare anahtar olmasa da sondadır
/// (anahtar sihirbazı oradan açılır).
fn order(app: &AppHandle) -> Vec<Source> {
    let mut list: Vec<Source> = engine::ready(app)
        .into_iter()
        .map(|l| if l == Local::Large { Source::Large } else { Source::Small })
        .collect();
    list.push(Source::Cloudflare);
    list
}

#[derive(Serialize)]
pub struct Translation {
    english: String,
    source: Source,
}

#[tauri::command]
pub async fn translate(app: AppHandle, prompt: String, enrich: bool) -> Result<Translation, Failure> {
    let line = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
    let source = order(&app)[0];
    let english = if source == Source::Cloudflare {
        cloudflare::translate(&line, enrich).await?
    } else if translate_service::available(&app) {
        translate_service::translate(&app, &line).await?
    } else if cloudflare::has_key().await {
        cloudflare::translate(&line, false).await.unwrap_or(line)
    } else {
        line
    };
    #[cfg(debug_assertions)]
    eprintln!("Çeviri ({source:?}): {prompt} -> {english}");
    Ok(Translation { english, source })
}

#[derive(Serialize)]
pub struct Image {
    data: String,
    source: Source,
}

#[tauri::command]
pub async fn generate(app: AppHandle, prompt: String, size: u32, source: Source) -> Result<Image, Failure> {
    // Her çağrıda farklı tohum: aynı istemden farklı görseller çıksın.
    let seed = RandomState::new().build_hasher().finish() % 2_147_483_647;
    let list = order(&app);
    let start = list.iter().position(|&s| s == source).unwrap_or(list.len() - 1);
    let mut first_error: Option<Failure> = None;
    for &next in &list[start..] {
        let result = match next.local() {
            Some(local) => engine::generate(&app, local, &prompt, size, seed).await,
            None => {
                // Yerel denendiyse ve anahtar yoksa sihirbaz yerine yerel hata gösterilir.
                if first_error.is_some() && !cloudflare::has_key().await {
                    break;
                }
                cloudflare::generate(prompt.clone(), size, seed).await
            }
        };
        match result {
            Ok(data) => return Ok(Image { data, source: next }),
            Err(e) => {
                eprintln!("{next:?} üretemedi: {}", e.message);
                first_error.get_or_insert(e);
            }
        }
    }
    Err(first_error.unwrap_or_else(|| fail(Kind::Other, "Kaynak yok")))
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
