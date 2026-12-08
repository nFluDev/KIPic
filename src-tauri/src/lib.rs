mod settings;
mod shortcut;

use settings::Settings;
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewWindow, WindowEvent};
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

fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) {
        let _ = window.hide();
    } else {
        let _ = window.show();
        let _ = window.set_focus();
    }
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
            let shortcut = settings::load(app.handle()).shortcut;
            if let Err(e) = app.global_shortcut().register(shortcut.as_str()) {
                eprintln!("Kısayol kaydedilemedi ({shortcut}): {e}");
            }
            if let Some(window) = app.get_webview_window("main") {
                place(&window);
                window.show()?;
                window.set_focus()?;
            }
            Ok(())
        })
        // Kapatmak gizler; uygulama kısayol için açık kalır (çıkış: Cmd+Q).
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![get_settings, save_settings])
        .build(tauri::generate_context!())
        .expect("KIPic başlatılamadı")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                if let Some(window) = _app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        });
}
