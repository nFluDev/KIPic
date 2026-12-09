//! Pano, odak dönüşü ve yapıştırma tuşu. Enter'a hiçbir zaman basılmaz.
//!
//! Akış: panel açılırken öndeki uygulama hatırlanır (`remember_front_app`).
//! Görsele tıklanınca PNG panoya yazılır, panel gizlenir, odak o uygulamaya
//! döner ve yalnızca Cmd+V / Ctrl+V gönderilir.

use std::{
    thread,
    time::{Duration, Instant},
};
use tauri::AppHandle;

use crate::i18n::t;

pub use imp::{can_send_keys, remember_front_app, write_png};

/// Odak önceki uygulamaya döner; panel gizlenir.
pub fn restore_focus(app: &AppHandle) {
    imp::restore_focus(app, true);
}

/// Odak önceki uygulamaya geçince yapıştırma tuşunu gönderir.
/// Panel bu çağrıdan önce gizlenmiş olmalı.
/// `keep_open`: panel ekranda kalır (macOS'ta uygulama gizlenmez, yalnız etkinliği bırakır).
pub fn paste_into_previous(app: &AppHandle, keep_open: bool) -> Result<(), String> {
    imp::restore_focus(app, !keep_open);
    let deadline = Instant::now() + Duration::from_millis(1500);
    while imp::front_is_ours() {
        if Instant::now() > deadline {
            return Err(t!("error.focus"));
        }
        thread::sleep(Duration::from_millis(20));
    }
    // Yeni öndeki pencere klavye odağını alsın.
    thread::sleep(Duration::from_millis(80));
    imp::send_paste();
    Ok(())
}

#[cfg(target_os = "macos")]
mod imp {
    use std::{
        ffi::c_void,
        sync::{
            atomic::{AtomicBool, AtomicI32, Ordering},
            mpsc,
        },
        thread,
        time::Duration,
    };

    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{
        NSApplication, NSApplicationActivationOptions, NSImage, NSPasteboard, NSPasteboardTypePNG,
        NSPasteboardTypeTIFF, NSRunningApplication, NSWorkspace,
    };
    use objc2_foundation::{NSData, NSDictionary, NSNumber, NSString};
    use tauri::AppHandle;

    use crate::i18n::t;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
        fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceCreate(state: i32) -> *mut c_void;
        fn CGEventCreateKeyboardEvent(source: *mut c_void, key: u16, down: bool) -> *mut c_void;
        fn CGEventSetFlags(event: *mut c_void, flags: u64);
        fn CGEventPost(tap: u32, event: *mut c_void);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: *const c_void);
    }

    static PREVIOUS: AtomicI32 = AtomicI32::new(-1);
    static PROMPTED: AtomicBool = AtomicBool::new(false);

    fn our_pid() -> i32 {
        std::process::id() as i32
    }

    fn front_pid() -> i32 {
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .map_or(-1, |a| a.processIdentifier())
    }

    /// AppKit işleri ana iş parçacığında yapılır.
    fn on_main<R: Send + 'static>(
        app: &AppHandle,
        f: impl FnOnce(MainThreadMarker) -> R + Send + 'static,
    ) -> Result<R, String> {
        if let Some(mtm) = MainThreadMarker::new() {
            return Ok(f(mtm));
        }
        let (tx, rx) = mpsc::channel();
        app.run_on_main_thread(move || {
            let _ = tx.send(f(MainThreadMarker::new().expect("main thread")));
        })
        .map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())
    }

    /// Panel zaten öndeyse menü çubuğunun sahibi, kullanıcının geldiği
    /// uygulamadır (KIPic menü çubuğunu hiç almaz).
    pub fn remember_front_app() {
        let mut pid = front_pid();
        if pid == our_pid() {
            pid = NSWorkspace::sharedWorkspace()
                .menuBarOwningApplication()
                .map_or(-1, |a| a.processIdentifier());
        }
        if pid > 0 && pid != our_pid() {
            PREVIOUS.store(pid, Ordering::Relaxed);
        }
    }

    pub fn front_is_ours() -> bool {
        front_pid() == our_pid()
    }

    /// PNG ve TIFF birlikte yazılır: sohbet uygulamalarının çoğu birini okur.
    pub fn write_png(app: &AppHandle, png: Vec<u8>) -> Result<(), String> {
        on_main(app, move |_| {
            let data = NSData::with_bytes(&png);
            let board = NSPasteboard::generalPasteboard();
            board.clearContents();
            let tiff = NSImage::initWithData(NSImage::alloc(), &data).and_then(|i| i.TIFFRepresentation());
            let ok = unsafe { board.setData_forType(Some(&data), NSPasteboardTypePNG) };
            if let Some(tiff) = tiff {
                unsafe { board.setData_forType(Some(&tiff), NSPasteboardTypeTIFF) };
            }
            ok
        })?
        .then_some(())
        .ok_or_else(|| t!("error.clipboard"))
    }

    /// Erişilebilirlik izni yoksa ilk seferde sistem sorusunu, sonra ayar
    /// sayfasını açar. İmzasız geliştirme derlemelerinde izin yeniden
    /// derleyince düşebilir.
    pub fn can_send_keys() -> bool {
        if unsafe { AXIsProcessTrusted() } {
            return true;
        }
        if !PROMPTED.swap(true, Ordering::Relaxed) {
            let key = NSString::from_str("AXTrustedCheckOptionPrompt");
            let yes = NSNumber::new_bool(true);
            let options = NSDictionary::from_slices(&[&*key], &[&*yes]);
            let ptr = objc2::rc::Retained::as_ptr(&options) as *const c_void;
            return unsafe { AXIsProcessTrustedWithOptions(ptr) };
        }
        let _ = std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
            .spawn();
        false
    }

    /// Uygulamayı gizlemek, macOS'un odağı son kullanılan uygulamaya vermesini
    /// sağlar; hatırlanan uygulama varsa ayrıca o öne alınır.
    pub fn restore_focus(app: &AppHandle, hide: bool) {
        let pid = PREVIOUS.load(Ordering::Relaxed);
        let _ = on_main(app, move |mtm| {
            let ns_app = NSApplication::sharedApplication(mtm);
            // Gizlemek bütün pencereleri kapatır; panel açık kalacaksa yalnız etkinlik bırakılır.
            if hide {
                ns_app.hide(None);
            } else {
                ns_app.deactivate();
            }
            if pid > 0 {
                if let Some(prev) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) {
                    if !prev.isTerminated() {
                        #[allow(deprecated)]
                        prev.activateWithOptions(NSApplicationActivationOptions::empty());
                    }
                }
            }
        });
    }

    const KEY_V: u16 = 9; // ANSI V konumu; Türkçe Q ve F'de de aynı fiziksel tuş.
    const KEY_COMMAND: u16 = 55;
    const FLAG_COMMAND: u64 = 0x0010_0000;

    pub fn send_paste() {
        unsafe {
            let source = CGEventSourceCreate(1); // HID sistem durumu
            for (key, down, flags) in [
                (KEY_COMMAND, true, FLAG_COMMAND),
                (KEY_V, true, FLAG_COMMAND),
                (KEY_V, false, FLAG_COMMAND),
                (KEY_COMMAND, false, 0),
            ] {
                let event = CGEventCreateKeyboardEvent(source, key, down);
                if event.is_null() {
                    continue;
                }
                CGEventSetFlags(event, flags);
                CGEventPost(0, event);
                CFRelease(event);
                thread::sleep(Duration::from_millis(12));
            }
            if !source.is_null() {
                CFRelease(source);
            }
        }
    }
}

// Windows tarafı yazıldı ama bu makinede (macOS) denenemedi.
#[cfg(windows)]
mod imp {
    use std::{
        borrow::Cow,
        mem::size_of,
        sync::atomic::{AtomicIsize, Ordering},
    };

    use tauri::AppHandle;
    use windows::Win32::{
        Foundation::HWND,
        UI::{
            Input::KeyboardAndMouse::{
                SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
                KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL,
            },
            WindowsAndMessaging::{
                GetForegroundWindow, GetWindowThreadProcessId, IsWindow, SetForegroundWindow,
            },
        },
    };

    static PREVIOUS: AtomicIsize = AtomicIsize::new(0);

    fn is_ours(hwnd: HWND) -> bool {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        pid == std::process::id()
    }

    pub fn remember_front_app() {
        let hwnd = unsafe { GetForegroundWindow() };
        if !hwnd.is_invalid() && !is_ours(hwnd) {
            PREVIOUS.store(hwnd.0 as isize, Ordering::Relaxed);
        }
    }

    pub fn front_is_ours() -> bool {
        let hwnd = unsafe { GetForegroundWindow() };
        !hwnd.is_invalid() && is_ours(hwnd)
    }

    /// arboard görseli CF_DIB olarak yazar; Windows sohbet uygulamaları bunu okur.
    pub fn write_png(_app: &AppHandle, png: Vec<u8>) -> Result<(), String> {
        let image = tauri::image::Image::from_bytes(&png).map_err(|e| e.to_string())?;
        let data = arboard::ImageData {
            width: image.width() as usize,
            height: image.height() as usize,
            bytes: Cow::Borrowed(image.rgba()),
        };
        arboard::Clipboard::new()
            .and_then(|mut c| c.set_image(data))
            .map_err(|e| e.to_string())
    }

    /// Windows'ta tuş göndermek için izin gerekmez.
    pub fn can_send_keys() -> bool {
        true
    }

    pub fn restore_focus(_app: &AppHandle, _hide: bool) {
        let raw = PREVIOUS.load(Ordering::Relaxed);
        if raw == 0 {
            return;
        }
        let hwnd = HWND(raw as *mut _);
        unsafe {
            if IsWindow(Some(hwnd)).as_bool() {
                let _ = SetForegroundWindow(hwnd);
            }
        }
    }

    fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    pub fn send_paste() {
        let v = VIRTUAL_KEY(0x56);
        let inputs = [key(VK_CONTROL, false), key(v, false), key(v, true), key(VK_CONTROL, true)];
        unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod imp {
    use tauri::AppHandle;

    use crate::i18n::t;

    pub fn remember_front_app() {}
    pub fn front_is_ours() -> bool {
        false
    }
    pub fn write_png(_app: &AppHandle, _png: Vec<u8>) -> Result<(), String> {
        Err(t!("error.clipboardUnsupported"))
    }
    pub fn can_send_keys() -> bool {
        false
    }
    pub fn restore_focus(_app: &AppHandle, _hide: bool) {}
    pub fn send_paste() {}
}
