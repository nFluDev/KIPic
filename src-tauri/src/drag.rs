//! Görseli panelden dışarı sürükleme. PNG geçici bir dosyaya yazılır ve dosya olarak
//! sürüklenir: Finder'a / Masaüstüne bırakınca kopyalanır (indirme), sohbet ya da
//! mesajlaşma uygulamasına bırakınca fotoğraf olarak eklenir.
//!
//! macOS'ta NSDraggingSession, Windows'ta OLE DoDragDrop (kabuğun kendi veri nesnesiyle).
//! Yaklaşım `drag` crate'inden (Apache-2.0/MIT); crate'in kendisi Linux için eski gtk istediği
//! için Tauri'yi eski sürüme çekiyordu, bu yüzden gereken kısım burada.
//!
//! Geçici dosyalar `<önbellek>/drag/<n>/KIPic-….png`; açılışta ve 15 dakikadan eski olanlar her
//! yeni sürüklemede silinir. Bırakılan uygulama dosyayı bırakıştan sonra da okuyabildiği için
//! hemen silinmez.

use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use tauri::{ipc::Request, AppHandle, Manager, WebviewWindow};

const KEEP: Duration = Duration::from_secs(15 * 60);

fn root(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_cache_dir().map_err(|e| e.to_string())?.join("drag"))
}

/// Uygulama açılırken: önceki oturumun geçici dosyaları.
pub fn clean_all(app: &AppHandle) {
    if let Ok(dir) = root(app) {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn clean_old(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| SystemTime::now().duration_since(t).unwrap_or_default() > KEEP);
        if old {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Dosya adı yalnız harf, rakam ve tireden.
fn clean_name(name: &str) -> String {
    let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(60).collect();
    if name.is_empty() { "KIPic".into() } else { name }
}

/// Arayüz fare basılıyken eşik aşılınca çağırır; gövde PNG baytları, `x-name` dosya adı.
#[tauri::command]
pub fn drag_image(app: AppHandle, window: WebviewWindow, request: Request<'_>) -> Result<(), String> {
    let png = crate::png_body(&request)?;
    let name = request.headers().get("x-name").and_then(|v| v.to_str().ok()).unwrap_or("KIPic");
    let root = root(&app)?;
    clean_old(&root);
    // Her sürükleme kendi klasöründe: dosya adı güzel kalır, çakışmaz.
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let dir = root.join(format!("{stamp:x}"));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.png", clean_name(name)));
    std::fs::write(&path, &png).map_err(|e| e.to_string())?;
    imp::start(&window, &path, &png)
}

#[cfg(target_os = "macos")]
mod imp {
    use std::path::Path;

    use objc2::{
        define_class, msg_send,
        rc::Retained,
        runtime::{NSObject, NSObjectProtocol, ProtocolObject},
        AnyThread, MainThreadMarker, MainThreadOnly,
    };
    use objc2_app_kit::{
        NSApplication, NSDragOperation, NSDraggingContext, NSDraggingItem, NSDraggingSession, NSDraggingSource, NSEvent,
        NSEventModifierFlags, NSEventType, NSImage, NSWindow,
    };
    use objc2_foundation::{NSArray, NSData, NSPoint, NSRect, NSSize, NSString, NSURL};
    use tauri::WebviewWindow;

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "KIPicDragSource"]
        struct Source;

        unsafe impl NSObjectProtocol for Source {}

        unsafe impl NSDraggingSource for Source {
            /// Yalnız kopyalama: geçici dosya taşınmaz, bırakılan yer kendi kopyasını alır.
            #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
            fn operation(&self, _session: &NSDraggingSession, _context: NSDraggingContext) -> NSDragOperation {
                NSDragOperation::Copy
            }
        }
    );

    impl Source {
        fn new(mtm: MainThreadMarker) -> Retained<Self> {
            unsafe { msg_send![Self::alloc(mtm), init] }
        }
    }

    /// Sürükleme görüntüsü küçük bir önizleme (en uzun kenar 128 nokta).
    const PREVIEW: f64 = 128.0;

    pub fn start(window: &WebviewWindow, path: &Path, png: &[u8]) -> Result<(), String> {
        let mtm = MainThreadMarker::new().ok_or("main thread")?;
        let ns_window = window.ns_window().map_err(|e| e.to_string())? as *const NSWindow;
        // Güvenli: Tauri pencere yaşadıkça geçerli bir NSWindow işaretçisi verir; ana iş parçacığındayız.
        let ns_window = unsafe { &*ns_window };
        let view = ns_window.contentView().ok_or("no content view")?;
        let at: NSPoint = ns_window.mouseLocationOutsideOfEventStream();

        let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(png)).ok_or("image")?;
        let natural = image.size();
        let scale = PREVIEW / natural.width.max(natural.height).max(1.0);
        let size = NSSize::new(natural.width * scale, natural.height * scale);
        image.setSize(size);
        let frame = NSRect::new(NSPoint::new(at.x - size.width / 2.0, at.y - size.height / 2.0), size);

        let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
        let item = NSDraggingItem::initWithPasteboardWriter(NSDraggingItem::alloc(), &ProtocolObject::from_retained(url));
        unsafe { item.setDraggingFrame_contents(frame, Some(&image)) };
        let items = NSArray::from_retained_slice(&[item]);

        // Fare hâlâ basılı: o anki konumda sürükleme olayı kurulur (oturum bununla başlar).
        let timestamp = NSApplication::sharedApplication(mtm).currentEvent().map_or(0.0, |e| e.timestamp());
        let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            NSEventType::LeftMouseDragged,
            at,
            NSEventModifierFlags::empty(),
            timestamp,
            ns_window.windowNumber(),
            None,
            0,
            1,
            1.0,
        )
        .ok_or("event")?;
        let source = Source::new(mtm);
        view.beginDraggingSessionWithItems_event_source(&items, &event, &ProtocolObject::from_retained(source));
        Ok(())
    }
}

#[cfg(windows)]
mod imp {
    use std::{iter::once, os::windows::ffi::OsStrExt, path::Path};

    use tauri::WebviewWindow;
    use windows::{
        core::{implement, BOOL, HRESULT, PCWSTR},
        Win32::{
            Foundation::{DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, S_OK},
            System::{
                Com::IDataObject,
                Ole::{DoDragDrop, IDropSource, IDropSource_Impl, OleInitialize, DROPEFFECT, DROPEFFECT_COPY},
                SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS},
            },
            UI::Shell::{BHID_DataObject, ILCreateFromPathW, ILFree, IShellItemArray, SHCreateShellItemArrayFromIDLists},
        },
    };

    #[implement(IDropSource)]
    struct Source;

    impl IDropSource_Impl for Source_Impl {
        fn QueryContinueDrag(&self, escape: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
            if escape.as_bool() {
                DRAGDROP_S_CANCEL
            } else if (keys & MK_LBUTTON) == MODIFIERKEYS_FLAGS(0) {
                DRAGDROP_S_DROP
            } else {
                S_OK
            }
        }

        fn GiveFeedback(&self, _effect: DROPEFFECT) -> HRESULT {
            DRAGDROP_S_USEDEFAULTCURSORS
        }
    }

    /// Bırakılana kadar döner (Windows'un kendi sürükleme döngüsü); sürükleme görüntüsünü kabuk çizer.
    pub fn start(_window: &WebviewWindow, path: &Path, _png: &[u8]) -> Result<(), String> {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(once(0)).collect();
        unsafe {
            // Ana iş parçacığı WebView2 için zaten OLE'ye hazır; değilse burada hazırlanır.
            let _ = OleInitialize(None);
            let pidl = ILCreateFromPathW(PCWSTR(wide.as_ptr()));
            if pidl.is_null() {
                return Err("ILCreateFromPathW".into());
            }
            let items: windows::core::Result<IShellItemArray> = SHCreateShellItemArrayFromIDLists(&[pidl.cast_const()]);
            ILFree(Some(pidl));
            let data: IDataObject = items.and_then(|i| i.BindToHandler(None, &BHID_DataObject)).map_err(|e| e.to_string())?;
            let source: IDropSource = Source.into();
            let mut effect = DROPEFFECT::default();
            let _ = DoDragDrop(&data, &source, DROPEFFECT_COPY, &mut effect);
        }
        Ok(())
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod imp {
    pub fn start(_window: &tauri::WebviewWindow, _path: &std::path::Path, _png: &[u8]) -> Result<(), String> {
        Err("unsupported".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_safe() {
        assert_eq!(clean_name("KIPic-20261209-101500-1"), "KIPic-20261209-101500-1");
        assert_eq!(clean_name("../../x y"), "xy");
        assert_eq!(clean_name("/"), "KIPic");
    }
}
