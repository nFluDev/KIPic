//! Güncelleme: arka planda günde en çok bir kez sessiz denetim. Sürüm bildirimi GitHub
//! Releases'teki `latest.json`; paket minisign ile imzalı (genel anahtar tauri.conf.json'da,
//! özel anahtar repo dışında ve CI sırrında). Yeni sürüm varsa menü çubuğu menüsünün başında
//! "Güncelleme var · 0.x.y" satırı belirir; tıklanınca indirilir, yerine kurulur ve uygulama
//! yeniden başlar. Sormadan kurulmaz.
//!
//! Uç nokta derlemede `KIPIC_UPDATE_URL` ile verilir (docs/DAGITIM.md); verilmezse hiç denetim
//! yapılmaz. Son denetim anı `update.json`'da (yalnız zaman).

use std::{
    sync::Mutex,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    AppHandle, Emitter, Manager, Wry,
};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::i18n::t;
use crate::net::now;

const ENDPOINT: Option<&str> = option_env!("KIPIC_UPDATE_URL");
const DAY: u64 = 86_400;
/// Açılıştan sonra ağ ve oturum otursun diye bekleme; sonra saatte bir "gün doldu mu" bakılır.
const FIRST: Duration = Duration::from_secs(90);
const TICK: Duration = Duration::from_secs(3600);

#[derive(Default, Serialize, Deserialize)]
struct State {
    checked: u64,
}

/// Bulunan sürüm ve menüdeki satırı.
struct Pending {
    update: Update,
    item: MenuItem<Wry>,
    busy: bool,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

/// Tepsi menüsü (satır başına eklenir).
pub struct TrayMenu(pub Menu<Wry>);

fn state_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("update.json"))
}

fn last_check(app: &AppHandle) -> u64 {
    state_path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<State>(&s).ok())
        .map_or(0, |s| s.checked)
}

fn mark_checked(app: &AppHandle) {
    if let (Some(path), Ok(json)) = (state_path(app), serde_json::to_string(&State { checked: now() })) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, json);
    }
}

pub fn enabled() -> bool {
    ENDPOINT.is_some_and(|e| e.starts_with("https://"))
}

/// Arka plan denetimini kurar.
pub fn start(app: &AppHandle) {
    if !enabled() {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST).await;
        loop {
            if now().saturating_sub(last_check(&app)) >= DAY && PENDING.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
                if let Err(e) = check(&app).await {
                    eprintln!("{}", t!("log.update", error = e));
                }
            }
            tokio::time::sleep(TICK).await;
        }
    });
}

async fn check(app: &AppHandle) -> Result<(), String> {
    let url = tauri::Url::parse(ENDPOINT.unwrap_or_default()).map_err(|e| e.to_string())?;
    let updater = app.updater_builder().endpoints(vec![url]).map_err(|e| e.to_string())?.build().map_err(|e| e.to_string())?;
    let found = updater.check().await.map_err(|e| e.to_string())?;
    mark_checked(app);
    let Some(update) = found else { return Ok(()) };
    let menu = app.try_state::<TrayMenu>().ok_or("tray")?;
    let item = MenuItem::with_id(app, "update", t!("update.available", version = &update.version), true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let separator = PredefinedMenuItem::separator(app).map_err(|e| e.to_string())?;
    menu.0.insert(&item, 0).map_err(|e| e.to_string())?;
    menu.0.insert(&separator, 1).map_err(|e| e.to_string())?;
    *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Pending { update, item, busy: false });
    Ok(())
}

/// Dil değişince satır yeniden yazılır.
pub fn relabel() {
    if let Some(p) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        if !p.busy {
            let _ = p.item.set_text(t!("update.available", version = &p.update.version));
        }
    }
}

/// Bulunan ve henüz kurulmayan sürüm: panel açılınca bir kez "Güncelleme var · Kur" bildirimi
/// için (menü çubuğu simgesi kapalıysa ya da menüye hiç bakılmıyorsa da görülsün).
#[tauri::command]
pub fn update_pending() -> Option<String> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|p| !p.busy).map(|p| p.update.version.clone())
}

#[tauri::command]
pub fn install_update(app: AppHandle) {
    install(&app);
}

/// Menüdeki satıra (ya da paneldeki "Kur"a) tıklanınca: indir, kur, yeniden başlat. İlerleme satırın kendisinde.
pub fn install(app: &AppHandle) {
    let (update, item) = {
        let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
        let Some(p) = pending.as_mut().filter(|p| !p.busy) else { return };
        p.busy = true;
        (p.update.clone(), p.item.clone())
    };
    let _ = item.set_enabled(false);
    let _ = item.set_text(t!("update.downloading", percent = "0%"));
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut done = 0usize;
        let mut shown = 0u64;
        let progress = item.clone();
        let result = update
            .download_and_install(
                |chunk, total| {
                    done += chunk;
                    if let Some(total) = total.filter(|&t| t > 0) {
                        let percent = (done as u64 * 100 / total).min(100);
                        if percent != shown {
                            shown = percent;
                            let _ = progress.set_text(t!("update.downloading", percent = format!("{percent}%")));
                        }
                    }
                },
                || {
                    let _ = progress.set_text(t!("update.installing"));
                },
            )
            .await;
        match result {
            Ok(()) => app.restart(),
            Err(e) => {
                eprintln!("{}", t!("log.update", error = e));
                let _ = item.set_text(t!("update.failed"));
                let _ = item.set_enabled(true);
                if let Some(p) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                    p.busy = false;
                }
                // Panel açıksa bildirim de çıkar.
                let _ = app.emit("notice", t!("update.failed"));
            }
        }
    });
}
