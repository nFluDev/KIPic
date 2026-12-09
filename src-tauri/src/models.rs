//! Yerel model paketleri: katalog, indirme (sürdürülebilir, sha256 sınamalı), silme.
//!
//! Dosyalar `<uygulama verisi>/models/<paket>/` altında durur. Adresler belirli
//! bir sürüme (commit) sabitlenir; boyut ve sha256 eşleşmezse dosya kullanılmaz.

use std::{
    collections::HashSet,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};

use crate::i18n::t;

pub struct File {
    pub name: &'static str,
    url: &'static str,
    pub size: u64,
    /// Küçük yapılandırma dosyalarında yok; boyut yeter.
    sha256: Option<&'static str>,
}

pub struct Package {
    pub id: &'static str,
    pub files: &'static [File],
}

const fn file(name: &'static str, url: &'static str, size: u64, sha256: Option<&'static str>) -> File {
    File { name, url, size, sha256 }
}

/// Küçük paket: SD-Turbo (tek adımda 512p) + hızlı çözücü.
pub const SMALL: Package = Package {
    id: "small",
    files: &[
        file(
            "sd_turbo-f16-q8_0.gguf",
            "https://huggingface.co/Green-Sky/SD-Turbo-GGUF/resolve/19a31586d02d64a73b4419bc193b3ecfaf38e1f0/sd_turbo-f16-q8_0.gguf",
            2_023_745_376,
            Some("d50be7655f0a554cf8041c145d88b210bd5f3c545423119dee62ae08cae51580"),
        ),
        file(
            "taesd.safetensors",
            "https://huggingface.co/madebyollin/taesd/resolve/614f76814bbe30edbe2e627ace1c2234c81a2c0e/diffusion_pytorch_model.safetensors",
            9_793_292,
            Some("db169d69145ec4ff064e49d99c95fa05d3eb04ee453de35824a6d0f325513549"),
        ),
    ],
};

/// Büyük paket: Cloudflare'deki modelin aynısı (FLUX.2 klein 4B), yerelde.
pub const LARGE: Package = Package {
    id: "large",
    files: &[
        file(
            "flux-2-klein-4b-Q4_0.gguf",
            "https://huggingface.co/leejet/FLUX.2-klein-4B-GGUF/resolve/3b1f5a9dc3abb32238b053aeb3d823c30afdacbd/flux-2-klein-4b-Q4_0.gguf",
            2_460_378_560,
            Some("d1023499ef3f2f82ff7c50e6778495195c1b6cc34835741778868428111f9ff4"),
        ),
        file(
            "Qwen3-4B-Q4_K_M.gguf",
            "https://huggingface.co/unsloth/Qwen3-4B-GGUF/resolve/22c9fc8a8c7700b76a1789366280a6a5a1ad1120/Qwen3-4B-Q4_K_M.gguf",
            2_497_281_312,
            Some("f6f851777709861056efcdad3af01da38b31223a3ba26e61a4f8bf3a2195813a"),
        ),
        file(
            "full_encoder_small_decoder.safetensors",
            "https://huggingface.co/black-forest-labs/FLUX.2-small-decoder/resolve/a3efc24f613ef42d9428af62fdbd6f5fd8856c4a/full_encoder_small_decoder.safetensors",
            249_519_092,
            Some("ea4273f02d1fafbf8e1d1c2cf6018ed8748652eb0bf34f2dd91171f16f15ab62"),
        ),
    ],
};

/// Türkçe → İngilizce çeviri (opus-mt). Ana daldaki ağırlık eski PyTorch
/// biçiminde; aynı modelin safetensors dönüşümü (refs/pr/1) kullanılır.
pub const TRANSLATE_TR: Package = Package {
    id: "tr",
    files: &[
        file("config.json", "https://huggingface.co/Helsinki-NLP/opus-mt-tr-en/resolve/b82ca016ba865f6df1e816fcd4db7e04932a84d2/config.json", 1_381, None),
        file("vocab.json", "https://huggingface.co/Helsinki-NLP/opus-mt-tr-en/resolve/b82ca016ba865f6df1e816fcd4db7e04932a84d2/vocab.json", 1_563_964, None),
        file("source.spm", "https://huggingface.co/Helsinki-NLP/opus-mt-tr-en/resolve/b82ca016ba865f6df1e816fcd4db7e04932a84d2/source.spm", 839_750, None),
        file(
            "model.safetensors",
            "https://huggingface.co/Helsinki-NLP/opus-mt-tr-en/resolve/b82ca016ba865f6df1e816fcd4db7e04932a84d2/model.safetensors",
            306_702_644,
            Some("3f0a37b902b2930522295359dda8336387d2cc2d6afbb9b117dd2c8b702da3d9"),
        ),
    ],
};

/// Motorun hazır sürümü: Windows (Vulkan; AMD, NVIDIA, Intel) ve Apple Silicon.
/// Intel Mac için yok; orada `scripts/motor-derle.sh` ile derlenir (Faz 5'te paketle gelir).
#[cfg(windows)]
pub const ENGINE: Option<Package> = Some(Package {
    id: "engine",
    files: &[file(
        "sd-win-vulkan-x64.zip",
        "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1204-682da3a/sd-master-682da3a-bin-win-vulkan-x64.zip",
        32_536_929,
        Some("d78ffb51b56a9a37ff9536438c440f00a824ba8a2a509f64e92268b2d9709224"),
    )],
});
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub const ENGINE: Option<Package> = Some(Package {
    id: "engine",
    files: &[file(
        "sd-macos-arm64.zip",
        "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1204-682da3a/sd-master-682da3a-bin-Darwin-macOS-26.7.2-arm64.zip",
        48_041_162,
        Some("a027e005cf2991ebe67d9f801cc07b30c078a5340b572b88ad7c19d1fae586da"),
    )],
});
#[cfg(not(any(windows, all(target_os = "macos", target_arch = "aarch64"))))]
pub const ENGINE: Option<Package> = None;

pub fn packages() -> Vec<&'static Package> {
    let mut list = vec![&SMALL, &LARGE, &TRANSLATE_TR];
    if let Some(engine) = &ENGINE {
        list.push(engine);
    }
    list
}

fn find(id: &str) -> Result<&'static Package, String> {
    packages().into_iter().find(|p| p.id == id).ok_or_else(|| t!("error.download.unknown", id = id))
}

pub fn root(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("models"))
}

pub fn dir(app: &AppHandle, package: &Package) -> Result<PathBuf, String> {
    Ok(root(app)?.join(package.id))
}

/// Sha256 indirme sırasında sınanır; sonra yalnız boyuta bakılır (her açılışta 5 GB okunmasın).
pub fn complete(dir: &Path, package: &Package) -> bool {
    package
        .files
        .iter()
        .all(|f| std::fs::metadata(dir.join(f.name)).is_ok_and(|m| m.len() == f.size))
}

pub fn installed(app: &AppHandle, package: &Package) -> Option<PathBuf> {
    let dir = dir(app, package).ok()?;
    complete(&dir, package).then_some(dir)
}

static ACTIVE: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Default::default);
static CANCEL: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Default::default);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    id: &'static str,
    size: u64,
    installed: bool,
    downloading: bool,
    /// Yarım kalan indirmenin inen kısmı (bayt).
    done: u64,
}

fn partial(dir: &Path, package: &Package) -> u64 {
    package
        .files
        .iter()
        .map(|f| {
            let full = std::fs::metadata(dir.join(f.name)).map(|m| m.len()).unwrap_or(0);
            let part = std::fs::metadata(dir.join(format!("{}.part", f.name))).map(|m| m.len()).unwrap_or(0);
            if full == f.size { full } else { part }
        })
        .sum()
}

#[tauri::command]
pub fn models_status(app: AppHandle) -> Result<Vec<Status>, String> {
    let active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    packages()
        .into_iter()
        .map(|p| {
            let dir = dir(&app, p)?;
            Ok(Status {
                id: p.id,
                size: p.files.iter().map(|f| f.size).sum(),
                installed: complete(&dir, p),
                downloading: active.contains(p.id),
                done: partial(&dir, p),
            })
        })
        .collect()
}

#[derive(Clone, Serialize)]
struct Progress {
    id: &'static str,
    done: u64,
    total: u64,
}

static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        // Toplam süre sınırı yok (GB'lık dosyalar); takılan bağlantı için okuma sınırı var.
        .read_timeout(Duration::from_secs(60))
        .build()
        .expect("HTTP client")
});

fn sha256_of(path: &Path) -> std::io::Result<Sha256> {
    let mut hasher = Sha256::new();
    let mut file = std::fs::File::open(path)?;
    let mut buffer = vec![0; 1 << 20];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            return Ok(hasher);
        }
        hasher.update(&buffer[..n]);
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Bir dosyayı `.part` olarak indirir (kaldığı yerden), sınar, adını verir.
async fn fetch(
    app: &AppHandle,
    package: &'static Package,
    file: &File,
    dir: &Path,
    before: u64,
    total: u64,
) -> Result<(), String> {
    let target = dir.join(file.name);
    if std::fs::metadata(&target).is_ok_and(|m| m.len() == file.size) {
        return Ok(());
    }
    let part = dir.join(format!("{}.part", file.name));
    let mut have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if have > file.size {
        std::fs::remove_file(&part).map_err(|e| e.to_string())?;
        have = 0;
    }
    let mut hasher = if have > 0 {
        let p = part.clone();
        tauri::async_runtime::spawn_blocking(move || sha256_of(&p))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?
    } else {
        Sha256::new()
    };
    let mut request = CLIENT.get(file.url);
    if have > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={have}-"));
    }
    let mut response = request.send().await.map_err(network)?;
    let status = response.status();
    if have > 0 && status != reqwest::StatusCode::PARTIAL_CONTENT {
        // Sunucu sürdürmeyi desteklemedi: baştan.
        have = 0;
        hasher = Sha256::new();
    }
    if !status.is_success() {
        return Err(t!("error.download.status", status = status));
    }
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(have > 0)
        .truncate(have == 0)
        .open(&part)
        .map_err(|e| e.to_string())?;
    let mut last = Instant::now();
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        if CANCEL.lock().unwrap_or_else(|e| e.into_inner()).contains(package.id) {
            return Err("cancelled".into());
        }
        out.write_all(&chunk).map_err(|e| e.to_string())?;
        hasher.update(&chunk);
        have += chunk.len() as u64;
        if have > file.size {
            break;
        }
        if last.elapsed() > Duration::from_millis(200) {
            last = Instant::now();
            let _ = app.emit("model-progress", Progress { id: package.id, done: before + have, total });
        }
    }
    out.flush().map_err(|e| e.to_string())?;
    drop(out);
    // Son bayt geldi: arayüz %100'ü ve "Kuruluyor…"u görsün (doğrulama, açma sürer).
    let _ = app.emit("model-progress", Progress { id: package.id, done: before + have, total });
    let digest = hex(&hasher.finalize());
    if have != file.size || file.sha256.is_some_and(|h| h != digest) {
        let _ = std::fs::remove_file(&part);
        return Err(t!("error.download.corrupt", file = file.name));
    }
    std::fs::rename(&part, &target).map_err(|e| e.to_string())
}

fn network(e: reqwest::Error) -> String {
    if e.is_timeout() {
        t!("error.download.stalled")
    } else {
        t!("error.download.unreachable")
    }
}

/// Motor zip'i açılır; içindeki çalıştırılabilir dosyalar `engine/` altına çıkar.
fn unpack(zip_path: &Path, into: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        // Klasör yapısı düzleştirilir; adı güvenli olmayan girdi atlanır.
        let Some(name) = entry.enclosed_name().and_then(|p| p.file_name().map(PathBuf::from)) else {
            continue;
        };
        if entry.is_dir() {
            continue;
        }
        let path = into.join(name);
        let mut out = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Some(mode) = entry.unix_mode() {
                let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode & 0o755));
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn download_model(app: AppHandle, id: String) -> Result<(), String> {
    let package = find(&id)?;
    if !ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).insert(package.id) {
        return Ok(());
    }
    CANCEL.lock().unwrap_or_else(|e| e.into_inner()).remove(package.id);
    let result = async {
        let dir = dir(&app, package)?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let total: u64 = package.files.iter().map(|f| f.size).sum();
        let mut before = 0;
        for file in package.files {
            fetch(&app, package, file, &dir, before, total).await?;
            before += file.size;
        }
        if package.id == "engine" {
            let engine = crate::engine::engine_dir(&app)?;
            std::fs::create_dir_all(&engine).map_err(|e| e.to_string())?;
            let zip = dir.join(package.files[0].name);
            tauri::async_runtime::spawn_blocking(move || unpack(&zip, &engine))
                .await
                .map_err(|e| e.to_string())??;
        }
        let _ = app.emit("model-progress", Progress { id: package.id, done: total, total });
        Ok(())
    }
    .await;
    ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).remove(package.id);
    result
}

#[tauri::command]
pub fn cancel_download(id: String) -> Result<(), String> {
    let package = find(&id)?;
    CANCEL.lock().unwrap_or_else(|e| e.into_inner()).insert(package.id);
    Ok(())
}

/// Paket klasörü tümüyle silinir (yarım indirmeler dahil); motor çalışıyorsa durur.
#[tauri::command]
pub async fn delete_model(app: AppHandle, id: String) -> Result<(), String> {
    let package = find(&id)?;
    if ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).contains(package.id) {
        return Err(t!("error.download.busy"));
    }
    crate::engine::stop().await;
    crate::translate_service::forget();
    let dir = dir(&app, package)?;
    if package.id == "engine" {
        let engine = crate::engine::engine_dir(&app)?;
        if engine.exists() {
            std::fs::remove_dir_all(engine).map_err(|e| e.to_string())?;
        }
    }
    if dir.exists() {
        std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_pinned_and_consistent() {
        for p in packages() {
            for f in p.files {
                assert!(f.url.starts_with("https://"), "{}", f.name);
                assert!(f.url.contains("/resolve/") || f.url.contains("/releases/download/"), "{}", f.name);
                assert!(!f.url.contains("/main/"), "sabit sürüm olmalı: {}", f.url);
                assert!(f.sha256.is_none_or(|h| h.len() == 64), "{}", f.name);
                assert!(f.size > 1000, "{}", f.name);
            }
        }
    }

    #[test]
    fn completeness_needs_exact_sizes() {
        let dir = std::env::temp_dir().join(format!("kipic-models-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        const P: Package = Package { id: "t", files: &[File { name: "a", url: "", size: 3, sha256: None }] };
        assert!(!complete(&dir, &P));
        std::fs::write(dir.join("a.part"), b"xy").unwrap();
        assert_eq!(partial(&dir, &P), 2);
        std::fs::write(dir.join("a"), b"xyz").unwrap();
        assert!(complete(&dir, &P));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn zip_entries_cannot_escape() {
        let dir = std::env::temp_dir().join(format!("kipic-zip-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("out")).unwrap();
        let path = dir.join("t.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        w.start_file("bin/sd-cli", options).unwrap();
        w.write_all(b"ok").unwrap();
        w.start_file("../kacak", options).unwrap();
        w.write_all(b"no").unwrap();
        w.finish().unwrap();
        unpack(&path, &dir.join("out")).unwrap();
        assert_eq!(std::fs::read(dir.join("out/sd-cli")).unwrap(), b"ok");
        assert!(!dir.join("kacak").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
