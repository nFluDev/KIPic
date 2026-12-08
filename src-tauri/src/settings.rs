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
        }
    }
}

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    Ok(dir.join("settings.json"))
}

pub fn load(app: &AppHandle) -> Settings {
    path(app)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn store(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = path(app)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}
