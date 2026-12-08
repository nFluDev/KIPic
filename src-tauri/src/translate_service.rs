//! Yerel çeviri modeli bir kez yüklenir ve bellekte tutulur (~0,3 GB).

use std::sync::Mutex;

use tauri::AppHandle;

use crate::i18n::t;
use crate::net::{fail, Failure, Kind};
use crate::local_translate::Translator;
use crate::models;

static LOADED: Mutex<Option<Translator>> = Mutex::new(None);

pub fn available(app: &AppHandle) -> bool {
    models::installed(app, &models::TRANSLATE_TR).is_some()
}

/// Model silinirken bellekten de atılır.
pub fn forget() {
    *LOADED.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub async fn translate(app: &AppHandle, text: &str) -> Result<String, Failure> {
    let dir = models::installed(app, &models::TRANSLATE_TR).ok_or_else(|| fail(Kind::Other, t!("error.localTranslate.missing")))?;
    let text = text.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let mut loaded = LOADED.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.is_none() {
            *loaded = Some(Translator::load(&dir).map_err(|e| fail(Kind::Other, t!("error.localTranslate.open", error = e)))?);
        }
        let english = loaded.as_mut().expect("model").translate(&text).map_err(|e| fail(Kind::Other, e))?;
        if english.is_empty() {
            return Err(fail(Kind::Other, t!("error.translationMissing")));
        }
        Ok(english)
    })
    .await
    .map_err(|e| fail(Kind::Other, e.to_string()))?
}
