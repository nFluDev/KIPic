mod cloudflare;
mod paste;
mod settings;
mod shortcut;

use settings::Settings;
use std::{fs, path::PathBuf};
use tauri::{
    image::Image,
    ipc::{InvokeBody, Request},
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[tauri::command]
fn get_settings(app: AppHandle) -> Settings {
    settings::load(&app)
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    if !shortcut::is_allowed(&settings.shortcut) {
        return Err("Kısayolda Ctrl, Shift veya Cmd/Win olmalı.".into());
    }
    let old = settings::load(&app).shortcut;
    if old != settings.shortcut {
        let shortcuts = app.global_shortcut();
        shortcuts
            .register(settings.shortcut.as_str())
            .map_err(|e| e.to_string())?;
        let _ = shortcuts.unregister(old.as_str());
    }
    settings::store(&app, &settings)
}

/// Görseller arayüzden ham PNG baytları olarak gelir.
fn png_body(request: &Request<'_>) -> Result<Vec<u8>, String> {
    match request.body() {
        InvokeBody::Raw(bytes) if bytes.starts_with(b"\x89PNG") => Ok(bytes.clone()),
        _ => Err("PNG bekleniyordu".into()),
    }
}

#[tauri::command]
fn copy_image(app: AppHandle, request: Request<'_>) -> Result<(), String> {
    paste::write_png(&app, png_body(&request)?)
}

#[tauri::command]
fn can_paste() -> bool {
    paste::can_send_keys()
}

/// Panel gizlenir, odak önceki uygulamaya döner, yalnızca yapıştırma tuşu gider.
#[tauri::command]
async fn paste(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(|e| e.to_string())?;
    }
    paste::paste_into_previous(&app)
}

/// Dosya adı yalnız harf, rakam, tire ve noktadan oluşur; var olanın üzerine yazılmaz.
fn free_path(dir: PathBuf, name: &str) -> PathBuf {
    let clean: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .take(60)
        .collect();
    let stem = if clean.is_empty() { "KIPic".to_string() } else { clean };
    let mut path = dir.join(format!("{stem}.png"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stem}-{n}.png"));
        n += 1;
    }
    path
}

#[tauri::command]
fn save_image(app: AppHandle, request: Request<'_>) -> Result<String, String> {
    let png = png_body(&request)?;
    let name = request
        .headers()
        .get("x-name")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("KIPic");
    let dir = app.path().download_dir().map_err(|e| e.to_string())?;
    let path = free_path(dir, name);
    fs::write(&path, png).map_err(|e| e.to_string())?;
    Ok(path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default())
}

#[tauri::command]
fn hide_panel(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    paste::restore_focus(&app);
}

/// Panel aşağı doğru büyüdüğü için ekranın üst kısmında açılır.
fn place(window: &WebviewWindow) {
    let (Ok(Some(monitor)), Ok(size)) = (window.current_monitor(), window.outer_size()) else {
        return;
    };
    let area = monitor.size();
    let origin = monitor.position();
    let _ = window.set_position(PhysicalPosition::new(
        origin.x + (area.width as i32 - size.width as i32) / 2,
        origin.y + area.height as i32 / 5,
    ));
}

fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    paste::remember_front_app();
    let _ = window.show();
    let _ = window.set_focus();
}

/// Açıksa arayüz kapanış animasyonunu oynatıp `hide_panel` çağırır.
fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) {
        let _ = window.emit("dismiss", ());
    } else {
        show(app);
    }
}

fn tray(app: &tauri::App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "KIPic'i aç", true, None::<&str>)?;
    let keys = MenuItem::with_id(app, "keys", "Cloudflare anahtarı…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Çıkış", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &keys, &PredefinedMenuItem::separator(app)?, &quit])?;
    let builder = TrayIconBuilder::with_id("main");
    // macOS: menü çubuğuna uyan tek renkli şablon; Windows: renkli uygulama simgesi.
    #[cfg(target_os = "macos")]
    let builder = builder.icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?);
    let builder = builder
        .tooltip("KIPic")
        .menu(&menu)
        // macOS'ta tıklama menüyü açar; Windows'ta sol tık paneli, sağ tık menüyü.
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show(app),
            "keys" => {
                show(app);
                let _ = app.emit("keys", ());
            }
            "quit" => app.exit(0),
            _ => {}
        });
    #[cfg(not(target_os = "macos"))]
    let builder = builder.on_tray_icon_event(|tray, event| {
        use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
            show(tray.app_handle());
        }
    });
    builder.build(app)?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            // Dock simgesi yok; uygulama menü çubuğunda yaşar.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            tray(app)?;
            let shortcut = settings::load(app.handle()).shortcut;
            if let Err(e) = app.global_shortcut().register(shortcut.as_str()) {
                eprintln!("Kısayol kaydedilemedi ({shortcut}): {e}");
            }
            if let Some(window) = app.get_webview_window("main") {
                place(&window);
            }
            show(app.handle());
            Ok(())
        })
        // Kapatmak gizler; uygulama kısayol için açık kalır (çıkış: tepsi menüsü).
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            copy_image,
            can_paste,
            paste,
            save_image,
            hide_panel,
            cloudflare::translate,
            cloudflare::generate,
            cloudflare::key_account,
            cloudflare::save_key,
            cloudflare::delete_key,
            cloudflare::open_dashboard
        ])
        .build(tauri::generate_context!())
        .expect("KIPic başlatılamadı")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                show(_app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::free_path;

    #[test]
    fn download_names_are_safe_and_unique() {
        let dir = std::env::temp_dir().join(format!("kipic-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = free_path(dir.clone(), "../../etc/KIPic-1");
        assert_eq!(first, dir.join("etcKIPic-1.png"));
        std::fs::write(&first, b"x").unwrap();
        assert_eq!(free_path(dir.clone(), "../../etc/KIPic-1"), dir.join("etcKIPic-1-2.png"));
        assert_eq!(free_path(dir.clone(), "/"), dir.join("KIPic.png"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
