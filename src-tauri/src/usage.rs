//! Bugün kaç görsel üretildi (kaynak başına). Sağlayıcılar kalan kotayı çoğunlukla
//! bildirmez; uydurma sayı yerine yalnız bu bilgisayarın saydığı gösterilir.
//!
//! Gün, bilgisayarın yerel günüdür (UTC değil): arayüz yerel tarihi "2026-12-09" olarak
//! verir, Rust saat dilimi hesaplamaz. `usage.json`'da yalnız tarih ve sayılar durur.

use std::{collections::HashMap, fs, path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Default, Serialize, Deserialize)]
struct Usage {
    day: String,
    counts: HashMap<String, u32>,
}

static LOCK: Mutex<()> = Mutex::new(());

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("usage.json"))
}

fn load(app: &AppHandle, day: &str) -> Usage {
    let usage: Usage = path(app)
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    // Yeni gün: sayaçlar sıfırdan.
    if usage.day == day { usage } else { Usage { day: day.to_string(), counts: HashMap::new() } }
}

/// Tarih biçimi denetlenir (dosyaya yalnız beklenen değer yazılsın).
fn valid_day(day: &str) -> bool {
    day.len() == 10 && day.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })
}

const SOURCES: [&str; 6] = ["gemini", "openai", "cloudflare", "huggingface", "large", "small"];

#[tauri::command]
pub fn usage_add(app: AppHandle, day: String, source: String) {
    if !valid_day(&day) || !SOURCES.contains(&source.as_str()) {
        return;
    }
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut usage = load(&app, &day);
    *usage.counts.entry(source).or_default() += 1;
    if let (Some(path), Ok(json)) = (path(&app), serde_json::to_string(&usage)) {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(path, json);
    }
}

#[tauri::command]
pub fn usage_today(app: AppHandle, day: String) -> HashMap<String, u32> {
    if !valid_day(&day) {
        return HashMap::new();
    }
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    load(&app, &day).counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_are_checked() {
        assert!(valid_day("2026-12-09"));
        assert!(!valid_day("2026-12-9"));
        assert!(!valid_day("../../etc/x"));
    }
}
