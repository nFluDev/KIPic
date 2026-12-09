mod i18n;
mod cloudflare;
mod deepl;
mod engine;
mod gemini;
mod hardware;
mod huggingface;
mod keys;
mod language;
mod local_translate;
mod models;
mod mymemory;
mod net;
mod openai;
mod paste;
mod settings;
mod shortcut;
mod sources;
mod translate_service;
mod drag;
mod update;
mod usage;

use i18n::t;
use settings::Settings;
use std::{fs, path::PathBuf};
use tauri::{
    image::Image,
    ipc::{InvokeBody, Request},
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Sistemle açılınca bu bayrakla gelir: panel kendiliğinden görünmez.
const AUTOSTART_FLAG: &str = "--autostart";

#[tauri::command]
fn get_settings(app: AppHandle) -> Settings {
    let mut settings = settings::load(&app);
    // Kullanıcı sistem ayarlarından kapatmış olabilir; doğrusu işletim sisteminde.
    settings.login = app.autolaunch().is_enabled().unwrap_or(settings.login);
    settings
}

fn set_login(app: &AppHandle, on: bool) -> Result<(), String> {
    let launch = app.autolaunch();
    if launch.is_enabled().unwrap_or(!on) == on {
        return Ok(());
    }
    // Disk görüntüsünden ya da karantinadaki geçici kopyadan açılmışsa yol kalıcı değil.
    #[cfg(target_os = "macos")]
    if on && login::temporary() {
        return Err(t!("error.login.move"));
    }
    let done = if on { launch.enable() } else { launch.disable() };
    done.map_err(|e| t!("error.login", error = e))
}

/// macOS: sistemle başlatma ~/Library/LaunchAgents/KIPic.plist (LaunchAgent) ile yapılır ve uygulamanın
/// o anki yolunu yazar. Uygulama taşınınca ya da güncellenince kayıt eski yolu gösterebilir;
/// Uygulamalar klasöründen açılışta yol düzeltilir. Geliştirme derlemesi kayda dokunmaz.
#[cfg(target_os = "macos")]
mod login {
    use std::path::PathBuf;

    use tauri::AppHandle;
    use tauri_plugin_autostart::ManagerExt;

    fn bundle() -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
        exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).map(PathBuf::from)
    }

    /// Kurulmadan çalıştırılınca yerel bir uyarı penceresi; ardından uygulama kapanır.
    pub fn explain_install() {
        use objc2::MainThreadMarker;
        use objc2_app_kit::{NSAlert, NSApplication, NSApplicationActivationPolicy};
        use objc2_foundation::NSString;

        crate::i18n::use_system();
        let Some(mtm) = MainThreadMarker::new() else { return };
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str(&crate::i18n::t!("dmg.title")));
        alert.setInformativeText(&NSString::from_str(&crate::i18n::t!("dmg.body")));
        alert.addButtonWithTitle(&NSString::from_str(&crate::i18n::t!("dmg.ok")));
        alert.runModal();
    }

    pub fn temporary() -> bool {
        bundle().is_some_and(|b| {
            let b = b.to_string_lossy();
            b.starts_with("/Volumes/") || b.contains("/AppTranslocation/")
        })
    }

    fn installed(bundle: &std::path::Path) -> bool {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        bundle.starts_with("/Applications") || bundle.starts_with(home.join("Applications"))
    }

    pub fn refresh(app: &AppHandle) {
        let Some(bundle) = bundle().filter(|b| installed(b)) else { return };
        let launch = app.autolaunch();
        if !launch.is_enabled().unwrap_or(false) {
            return;
        }
        let plist = std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join(format!("Library/LaunchAgents/{}.plist", app.package_info().name)))
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_default();
        if !plist.contains(&*bundle.to_string_lossy()) {
            let _ = launch.disable();
            if let Err(e) = launch.enable() {
                eprintln!("{}", crate::i18n::t!("error.login", error = e));
            }
        }
    }
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    if !shortcut::is_allowed(&settings.shortcut) {
        return Err(t!("error.shortcut"));
    }
    let old = settings::load(&app).shortcut;
    if old != settings.shortcut {
        let shortcuts = app.global_shortcut();
        shortcuts
            .register(settings.shortcut.as_str())
            .map_err(|e| e.to_string())?;
        let _ = shortcuts.unregister(old.as_str());
    }
    set_login(&app, settings.login)?;
    show_tray(&app, settings.tray);
    settings::store(&app, &settings)?;
    i18n::apply(&settings);
    label_tray(&app);
    update::relabel();
    Ok(())
}

/// Tepsi menüsünün öğeleri; dil değişince yeniden yazılır.
struct TrayItems([(MenuItem<tauri::Wry>, &'static str); 3]);

fn label_tray(app: &AppHandle) {
    if let Some(items) = app.try_state::<TrayItems>() {
        for (item, key) in &items.0 {
            let _ = item.set_text(i18n::text(key));
        }
    }
}

fn show_tray(app: &AppHandle, visible: bool) {
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_visible(visible);
    }
}

/// Yeni kısayol kaydedilirken eskisi tetiklenmesin.
#[tauri::command]
fn pause_shortcut(app: AppHandle, paused: bool) {
    let shortcut = settings::load(&app).shortcut;
    let shortcuts = app.global_shortcut();
    let _ = if paused {
        shortcuts.unregister(shortcut.as_str())
    } else {
        shortcuts.register(shortcut.as_str())
    };
}

/// Ayarda dil seçilmemişse kullanılacak sistem dili.
#[tauri::command]
fn system_language() -> &'static str {
    i18n::system()
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

/// Görseller arayüzden ham PNG baytları olarak gelir.
pub(crate) fn png_body(request: &Request<'_>) -> Result<Vec<u8>, String> {
    match request.body() {
        InvokeBody::Raw(bytes) if bytes.starts_with(b"\x89PNG") => Ok(bytes.clone()),
        _ => Err(t!("error.png")),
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

/// Odak önceki uygulamaya döner, yalnızca yapıştırma tuşu gider. `hide` ayarına göre panel
/// gizlenir ya da açık kalır (açık kalınca odak yine hedefe geçer, panel önde durur).
#[tauri::command]
async fn paste(app: AppHandle, hide: Option<bool>) -> Result<(), String> {
    let hide = hide.unwrap_or(true);
    if hide {
        if let Some(window) = app.get_webview_window("main") {
            window.hide().map_err(|e| e.to_string())?;
        }
    }
    paste::paste_into_previous(&app, !hide)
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

/// Odak paneldeyse önceki uygulamaya geri verilir; kullanıcı zaten başka bir
/// yerdeyse yalnız panel gizlenir, odağa dokunulmaz.
#[tauri::command]
fn hide_panel(app: AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    let focused = window.is_focused().unwrap_or(false);
    let _ = window.hide();
    if focused {
        paste::restore_focus(&app);
    }
}

/// Her açılışta imlecin bulunduğu ekranın üst kısmında açılır (panel aşağı doğru büyür).
fn place(window: &WebviewWindow) {
    let under_cursor = window
        .cursor_position()
        .ok()
        .and_then(|p| window.monitor_from_point(p.x, p.y).ok().flatten());
    let monitor = under_cursor.or_else(|| window.current_monitor().ok().flatten());
    let (Some(monitor), Ok(size)) = (monitor, window.outer_size()) else {
        return;
    };
    let area = monitor.size();
    let origin = monitor.position();
    let _ = window.set_position(PhysicalPosition::new(
        origin.x + (area.width as i32 - size.width as i32) / 2,
        origin.y + area.height as i32 / 5,
    ));
}

/// Kapalıysa yerine konup açılır ve arayüze haber verilir (açılış animasyonu
/// yalnız o zaman oynar); açıksa yalnız odaklanır.
fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    paste::remember_front_app();
    let hidden = !window.is_visible().unwrap_or(false);
    if hidden {
        place(&window);
    }
    let _ = window.show();
    let _ = window.set_focus();
    if hidden {
        let _ = window.emit("shown", ());
    }
}

/// Açıksa (odakta olmasa da) arayüz kapanış animasyonunu oynatıp `hide_panel` çağırır.
fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    if window.is_visible().unwrap_or(false) {
        let _ = window.emit("dismiss", ());
    } else {
        show(app);
    }
}

fn tray(app: &tauri::App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", t!("tray.open"), true, None::<&str>)?;
    let prefs = MenuItem::with_id(app, "settings", t!("tray.settings"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t!("tray.quit"), true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &prefs, &PredefinedMenuItem::separator(app)?, &quit])?;
    app.manage(TrayItems([(open, "tray.open"), (prefs, "tray.settings"), (quit, "tray.quit")]));
    app.manage(update::TrayMenu(menu.clone()));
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
            "settings" => {
                show(app);
                let _ = app.emit("settings", ());
            }
            "quit" => app.exit(0),
            "update" => update::install(app),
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
    // Disk görüntüsünden ya da karantinadaki geçici kopyadan açılmış: kurulmadan çalışmaz.
    #[cfg(target_os = "macos")]
    if login::temporary() {
        login::explain_install();
        return;
    }
    #[allow(unused_mut)]
    let mut app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![AUTOSTART_FLAG])))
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
            let saved = settings::load(app.handle());
            i18n::apply(&saved);
            keys::init(app.handle());
            models::migrate(app.handle());
            drag::clean_all(app.handle());
            #[cfg(target_os = "macos")]
            login::refresh(app.handle());
            tray(app)?;
            show_tray(app.handle(), saved.tray);
            update::start(app.handle());
            let shortcut = saved.shortcut.clone();
            if let Err(e) = app.global_shortcut().register(shortcut.as_str()) {
                eprintln!("{}", t!("log.shortcut", shortcut = shortcut, error = e));
            }
            // Sistemle açılışta menü çubuğunda bekler; ilk açılış sayfası görülmediyse görünür.
            let autostarted = std::env::args().any(|a| a == AUTOSTART_FLAG);
            if !autostarted || !saved.onboarded {
                show(app.handle());
            }
            Ok(())
        })
        // Kapatmak gizler; uygulama kısayol için açık kalır (çıkış: tepsi menüsü, ayarlar).
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.emit("dismiss", ());
            }
            // Açık kalan panele sonradan tıklanırsa yapıştırma hedefi güncellensin.
            WindowEvent::Focused(true) => paste::remember_front_app(),
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            copy_image,
            can_paste,
            paste,
            save_image,
            hide_panel,
            pause_shortcut,
            system_language,
            quit,
            sources::translate,
            sources::generate,
            sources::vary,
            usage::usage_add,
            usage::usage_today,
            drag::drag_image,
            sources::engine_state,
            models::models_status,
            models::download_model,
            models::cancel_download,
            models::delete_model,
            sources::sources_state,
            hardware::scan_hardware,
            keys::keys_list,
            keys::key_add,
            keys::key_remove,
            keys::open_key_page,
            update::update_pending,
            update::install_update
        ])
        .build(tauri::generate_context!())
        .unwrap_or_else(|e| panic!("{}: {e}", t!("error.start")));
    // Dock simgesi yok; uygulama menü çubuğunda yaşar. Politika açılıştan önce verilmeli: tao
    // varsayılan olarak Regular ister ve `setup` içinde değiştirmek sistemle başlarken simgeyi
    // bir an Dock'a (ve "geçmiş uygulamalar"a) düşürür.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    app.run(|_app, event| match event {
            // Yerel motor sunucusu uygulamayla birlikte kapanır.
            tauri::RunEvent::Exit => engine::stop_now(),
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => show(_app),
            _ => {}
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
