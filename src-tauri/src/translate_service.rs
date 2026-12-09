//! Yerel çeviri: algılanan dil için kurulu en iyi model (dile özel › dil ailesi › çok
//! dilli). Bellekte aynı anda tek model durur (~0,3-1 GB); başka dil gelince eskisi atılır.

use std::sync::Mutex;

use tauri::AppHandle;

use crate::i18n::t;
use crate::local_translate::Translator;
use crate::models::{self, Kind as ModelKind, Translation};
use crate::net::{fail, Failure, Kind};

/// Bellekteki model ve paket kimliği.
static LOADED: Mutex<Option<(&'static str, Translator)>> = Mutex::new(None);

/// Dili kapsayan modeller, tercih sırasıyla; çok dilli model her dili kapsar.
fn candidates(lang: &str) -> impl Iterator<Item = &'static Translation> + '_ {
    [ModelKind::Own, ModelKind::Group, ModelKind::Multi].into_iter().flat_map(move |kind| {
        models::TRANSLATIONS
            .iter()
            .filter(move |t| t.kind == kind && (kind == ModelKind::Multi || t.langs.contains(&lang)))
    })
}

/// Bu dil için kurulu model varsa onun paketi.
pub fn model_for(app: &AppHandle, lang: &str) -> Option<&'static Translation> {
    if lang == "en" {
        return None;
    }
    candidates(lang).find(|t| models::installed(app, &t.package).is_some())
}

/// Model silinirken bellekten de atılır.
pub fn forget(id: &str) {
    let mut loaded = LOADED.lock().unwrap_or_else(|e| e.into_inner());
    if loaded.as_ref().is_some_and(|(held, _)| *held == id) {
        *loaded = None;
    }
}

pub async fn translate(app: &AppHandle, model: &'static Translation, text: &str) -> Result<String, Failure> {
    let dir = models::installed(app, &model.package).ok_or_else(|| fail(Kind::Other, t!("error.localTranslate.missing")))?;
    let id = model.package.id;
    let text = text.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let mut loaded = LOADED.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.as_ref().is_none_or(|(held, _)| *held != id) {
            // Önce eskisi bırakılır: iki model aynı anda bellekte durmasın.
            *loaded = None;
            let translator = Translator::load(&dir).map_err(|e| fail(Kind::Other, t!("error.localTranslate.open", error = e)))?;
            *loaded = Some((id, translator));
        }
        let (_, translator) = loaded.as_mut().expect("model");
        let english = translator.translate(&text).map_err(|e| fail(Kind::Other, e))?;
        if english.is_empty() {
            return Err(fail(Kind::Other, t!("error.translationMissing")));
        }
        Ok(english)
    })
    .await
    .map_err(|e| fail(Kind::Other, e.to_string()))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_model_before_group_before_multilingual() {
        let ids = |lang| candidates(lang).map(|t| t.package.id).collect::<Vec<_>>();
        assert_eq!(ids("es"), ["mt-es", "mt-romance", "mt-mul"]);
        assert_eq!(ids("pt"), ["mt-romance", "mt-mul"]);
        assert_eq!(ids("tr"), ["mt-tr", "mt-mul"]);
        // Kendi modeli olmayan dil yalnız çok dilli modelle.
        assert_eq!(ids("sw"), ["mt-mul"]);
    }
}

