use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub theme: String,
    pub count: u8,
    pub shortcut: String,
    /// Görsel kenarı (piksel).
    pub resolution: u32,
    /// Panel kapandıktan kaç saniye sonra metin ve görseller silinir; -1 = hiç.
    pub keep: i32,
    pub enrich: bool,
    pub close_on_blur: bool,
    /// Menü çubuğu / tepsi simgesi görünsün mü.
    pub tray: bool,
    /// Kaynak önceliği: sağlayıcı kimlikleri ve "local".
    pub order: Vec<String>,
    /// Arayüz dili ("tr", "en" …); boşsa sistem dili (i18n.rs).
    pub ui: String,
    /// İlk açılış sayfası görüldü mü.
    pub onboarded: bool,
    /// Sistemle başlat. Doğrusu işletim sisteminde; dosyadaki yalnız yansıma.
    pub login: bool,
    /// Başka çevirmen yoksa istem anahtarsız MyMemory'ye gönderilebilir.
    pub free_translate: bool,
    /// Yapıştırınca panel gizlensin mi (kapalıyken panel açık kalır, odak hedefe geçer).
    pub hide_on_paste: bool,
    /// Kayıt biçimi; eski kayıtlara yeni varsayılanlar bir kez uygulanır (`migrate`).
    /// Dosyada yoksa 0 (yapı varsayılanı değil): Faz 6 ve öncesi kayıtlar böyle tanınır.
    #[serde(default)]
    pub version: u32,
}

/// 2: "Yapıştırınca paneli gizle" varsayılanı açık (0.2.0). Faz 6 derlemeleri kapalı yazmıştı.
const VERSION: u32 = 2;

fn migrate(mut settings: Settings) -> Settings {
    if settings.version < 2 {
        settings.hide_on_paste = true;
    }
    settings.version = VERSION;
    settings
}

/// Varsayılan öncelik: API'ler önce, yerel en son.
pub const DEFAULT_ORDER: [&str; 5] = ["gemini", "openai", "huggingface", "cloudflare", "local"];

/// Bilinmeyenler atılır, tekrarlar silinir, eksikler sona eklenir.
fn normalize(order: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in order.iter().map(String::as_str).chain(DEFAULT_ORDER) {
        if DEFAULT_ORDER.contains(&id) && !out.iter().any(|o| o == id) {
            out.push(id.to_string());
        }
    }
    out
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "auto".into(),
            count: 1,
            // "Super" macOS'ta Cmd, Windows'ta Win tuşudur.
            shortcut: "Super+Shift+P".into(),
            resolution: 512,
            keep: 5,
            enrich: true,
            close_on_blur: false,
            tray: true,
            order: DEFAULT_ORDER.map(String::from).to_vec(),
            ui: String::new(),
            onboarded: false,
            login: false,
            free_translate: true,
            hide_on_paste: true,
            version: VERSION,
        }
    }
}

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    Ok(dir.join("settings.json"))
}

pub fn load(app: &AppHandle) -> Settings {
    let mut settings: Settings = path(app)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .map(migrate)
        .unwrap_or_default();
    settings.order = normalize(&settings.order);
    settings
}

pub fn store(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let mut settings = settings.clone();
    settings.order = normalize(&settings.order);
    let settings = &settings;
    let path = path(app)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_is_normalized() {
        let given = ["local", "x", "gemini", "local"].map(String::from);
        assert_eq!(normalize(&given), ["local", "gemini", "openai", "huggingface", "cloudflare"]);
        assert_eq!(normalize(&[]), DEFAULT_ORDER);
    }

    #[test]
    fn old_files_get_new_defaults_once() {
        let old: Settings = serde_json::from_str(r#"{"hideOnPaste": false}"#).unwrap();
        assert!(migrate(old).hide_on_paste);
        let chosen: Settings = serde_json::from_str(r#"{"hideOnPaste": false, "version": 2}"#).unwrap();
        assert!(!migrate(chosen).hide_on_paste);
        assert!(Settings::default().hide_on_paste);
    }
}
