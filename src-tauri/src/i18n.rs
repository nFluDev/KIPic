//! Diller: `locales/*.json` (arayüzle ortak). Hata, bildirim, tepsi menüsü ve loglar
//! burada seçilen arayüz diliyle yazılır. Eksik anahtar İngilizceye, o da yoksa
//! anahtarın kendisine düşer.
//!
//! Arayüz dili `settings.ui` (boşsa sistem dili). İstemin dili ayar değildir: her istemde
//! algılanır (language.rs); arayüz dili yalnız belirsiz kısa metinde ipucudur.

use std::{
    collections::HashMap,
    sync::{LazyLock, RwLock},
};

use crate::settings::Settings;

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

type Table = HashMap<String, String>;

static TABLES: LazyLock<HashMap<&'static str, Table>> = LazyLock::new(|| {
    LOCALES
        .iter()
        .map(|(code, json)| (*code, serde_json::from_str(json).unwrap_or_default()))
        .collect()
});

static UI: RwLock<&str> = RwLock::new("en");
static PROMPT: RwLock<&str> = RwLock::new("en");

fn known(code: &str) -> Option<&'static str> {
    LOCALES.iter().map(|(c, _)| *c).find(|c| *c == code)
}

/// "de-AT", "zh_Hans_CN" gibi etiketlerden ilk desteklenen dil.
fn matching<S: AsRef<str>>(tags: impl IntoIterator<Item = S>) -> Option<&'static str> {
    tags.into_iter().find_map(|tag| {
        let primary = tag.as_ref().split(['-', '_']).next()?.to_ascii_lowercase();
        known(&primary)
    })
}

/// Sistem dillerinden desteklenen ilki; yoksa İngilizce.
pub fn system() -> &'static str {
    matching(sys_locale::get_locales()).unwrap_or("en")
}

/// Ayardaki arayüz dili; boş ya da bilinmiyorsa sistem dili.
pub fn resolve(setting: &str) -> &'static str {
    known(setting).unwrap_or_else(system)
}

/// Ayarlar henüz yokken (uygulama kurulurken) sistem dili.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn use_system() {
    let code = system();
    *UI.write().unwrap_or_else(|e| e.into_inner()) = code;
    *PROMPT.write().unwrap_or_else(|e| e.into_inner()) = code;
}

/// Ayarlar yüklenince ve kaydedilince çağrılır.
pub fn apply(settings: &Settings) {
    let ui = resolve(&settings.ui);
    *UI.write().unwrap_or_else(|e| e.into_inner()) = ui;
    // İstem dili ayarı yok: dil her istemde algılanır, arayüz dili yalnız belirsiz kısa metinde ipucudur.
    *PROMPT.write().unwrap_or_else(|e| e.into_inner()) = ui;
}

/// İstem dili kodu ("tr", "en", "de" …).
pub fn prompt() -> &'static str {
    *PROMPT.read().unwrap_or_else(|e| e.into_inner())
}

fn ui() -> &'static str {
    *UI.read().unwrap_or_else(|e| e.into_inner())
}

fn lookup(code: &str, key: &str) -> String {
    let found = |code: &str| TABLES.get(code).and_then(|t| t.get(key)).filter(|v| !v.is_empty());
    found(code).or_else(|| found("en")).cloned().unwrap_or_else(|| key.to_string())
}

/// Dilin İngilizce adı ("Turkish"); dil modeline yönerge için.
pub fn english_name(code: &str) -> String {
    lookup(code, "meta.english")
}

pub fn text(key: &str) -> String {
    lookup(ui(), key)
}

/// `{ad}` yer tutucuları doldurulur.
pub fn fill(mut template: String, args: &[(&str, String)]) -> String {
    for (name, value) in args {
        template = template.replace(&format!("{{{name}}}"), value);
    }
    template
}

/// `t!("error.noKey", provider = name)`: arayüz dilinde metin.
macro_rules! t {
    ($key:literal) => {
        $crate::i18n::text($key)
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::fill($crate::i18n::text($key), &[$((stringify!($name), $value.to_string())),+])
    };
}
pub(crate) use t;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(text: &str) -> BTreeSet<String> {
        text.split('{').skip(1).filter_map(|s| s.split_once('}').map(|(name, _)| name.to_string())).collect()
    }

    /// Her dil dosyası İngilizceyle aynı anahtarları ve yer tutucuları taşır.
    #[test]
    fn locales_match_english() {
        let english = &TABLES["en"];
        assert!(LOCALES.len() >= 8);
        for (code, json) in LOCALES {
            let table: Table = serde_json::from_str(json).unwrap_or_else(|e| panic!("{code}.json: {e}"));
            for key in english.keys() {
                assert!(table.contains_key(key), "{code}.json: eksik {key}");
            }
            for (key, value) in &table {
                let reference = english.get(key).unwrap_or_else(|| panic!("{code}.json: fazla {key}"));
                assert_eq!(placeholders(value), placeholders(reference), "{code}.json: {key} yer tutucuları");
            }
            assert!(matches!(table["meta.dir"].as_str(), "ltr" | "rtl"), "{code}.json: meta.dir");
            assert_eq!(code.len(), 2, "{code}: iki harfli ISO 639-1 kodu");
        }
    }

    #[test]
    fn system_tags_are_matched() {
        assert_eq!(matching(["de-AT", "en-US"]), Some("de"));
        assert_eq!(matching(["zh_Hans_CN"]), Some("zh"));
        assert_eq!(matching(["xx-YY", "TR"]), Some("tr"));
        assert_eq!(matching(["xx"]), None);
        assert_eq!(resolve("ja"), "ja");
    }

    #[test]
    fn missing_keys_fall_back() {
        assert_eq!(lookup("tr", "tray.quit"), "Çıkış");
        assert_eq!(lookup("tr", "no.such.key"), "no.such.key");
        assert_eq!(fill("{a} · {b}".into(), &[("a", "1".into()), ("b", "2".into())]), "1 · 2");
    }
}
