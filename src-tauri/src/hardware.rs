//! İlk açılış için donanım taraması ve buna göre kaynak önerisi.
//!
//! Tarama yalnız okur: macOS'ta `sysctl` ve `system_profiler`, Windows'ta DXGI,
//! bellek durumu ve kayıt defterindeki işlemci adı. Hiçbir bilgi dışarı gönderilmez.
//!
//! Öneri: yerel model ancak hızlı ve kaliteli çalışacaksa öne alınır (Apple Silicon
//! 16 GB+, Windows'ta 8 GB+ ekran belleği). Intel Mac'te motor CPU'da çalışır (AMD +
//! Metal çöküyor), bu yüzden orada ücretsiz katmanı olan Cloudflare önce gelir.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: String,
    /// "nvidia", "amd", "intel", "apple" ya da "other".
    pub vendor: String,
    /// Ayrık ekran belleği (GB); birleşik bellekte `None`.
    pub vram_gb: Option<f32>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    /// "macos", "windows" ya da "other".
    pub os: String,
    pub apple_silicon: bool,
    pub cpu: String,
    pub ram_gb: f32,
    pub gpus: Vec<Gpu>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Advice {
    /// Önerilen öncelik sırası (settings.order biçiminde).
    pub order: Vec<String>,
    /// Kurulacak ilk kaynak: "cloudflare", "large" ya da "small".
    pub primary: String,
    /// Yedek: "small", "cloudflare" ya da yok.
    pub backup: Option<String>,
    /// Tek satırlık gerekçe.
    pub reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scan {
    hardware: Hardware,
    advice: Advice,
}

const API_FIRST: [&str; 5] = ["cloudflare", "gemini", "openai", "huggingface", "local"];
const LOCAL_FIRST: [&str; 5] = ["local", "cloudflare", "gemini", "openai", "huggingface"];

fn advice(order: [&str; 5], primary: &str, backup: Option<&str>, reason: &str) -> Advice {
    Advice {
        order: order.map(String::from).to_vec(),
        primary: primary.into(),
        backup: backup.map(String::from),
        reason: reason.into(),
    }
}

/// Saf karar: donanımdan öneri. Testlerle sınanır.
pub fn advise(hw: &Hardware) -> Advice {
    let enough_ram_for_small = hw.ram_gb >= 7.5;
    if hw.os == "macos" && hw.apple_silicon {
        return if hw.ram_gb >= 15.5 {
            advice(LOCAL_FIRST, "large", Some("cloudflare"), "Apple Silicon ve 16 GB bellek: büyük yerel model hızlı çalışır, internetsiz ve ücretsiz.")
        } else {
            advice(API_FIRST, "cloudflare", Some("small"), "Bellek büyük model için az: Cloudflare'in ücretsiz katmanı önce, küçük yerel model yedek.")
        };
    }
    if hw.os == "windows" {
        let best = hw
            .gpus
            .iter()
            .filter(|g| g.vendor == "nvidia" || g.vendor == "amd")
            .filter_map(|g| g.vram_gb)
            .fold(0.0_f32, f32::max);
        if best >= 7.5 && hw.ram_gb >= 15.5 {
            return advice(LOCAL_FIRST, "large", Some("cloudflare"), "Güçlü ekran kartı: büyük yerel model GPU'da çalışır, internetsiz ve ücretsiz.");
        }
        let backup = (best >= 3.5 || enough_ram_for_small).then_some("small");
        return advice(API_FIRST, "cloudflare", backup, "Ekran kartı büyük model için zayıf: Cloudflare'in ücretsiz katmanı önce.");
    }
    // Intel Mac (AMD dahil): motor yalnız işlemcide çalışır.
    let reason = if hw.os == "macos" {
        "Intel Mac'te yerel üretim işlemcide ve yavaş: Cloudflare'in ücretsiz katmanı önce."
    } else {
        "Cloudflare'in ücretsiz katmanı önce."
    };
    advice(API_FIRST, "cloudflare", enough_ram_for_small.then_some("small"), reason)
}

fn vendor_of(name: &str) -> String {
    let n = name.to_lowercase();
    let v = if n.contains("nvidia") || n.contains("geforce") || n.contains("quadro") || n.contains("rtx") {
        "nvidia"
    } else if n.contains("amd") || n.contains("radeon") {
        "amd"
    } else if n.contains("intel") {
        "intel"
    } else if n.contains("apple") {
        "apple"
    } else {
        "other"
    };
    v.into()
}

#[cfg(target_os = "macos")]
fn scan_now() -> Hardware {
    use std::process::Command;
    let sysctl = |key: &str| {
        Command::new("/usr/sbin/sysctl")
            .args(["-n", key])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let ram_gb = sysctl("hw.memsize").and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0) / 1_073_741_824.0;
    // Rosetta altında çalışsa da gerçek işlemciyi gösterir.
    let apple_silicon = sysctl("hw.optional.arm64").as_deref() == Some("1");
    let cpu = sysctl("machdep.cpu.brand_string").unwrap_or_default();
    let gpus = Command::new("/usr/sbin/system_profiler")
        .args(["SPDisplaysDataType", "-json"])
        .output()
        .ok()
        .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok())
        .map(|v| parse_profiler(&v))
        .unwrap_or_default();
    Hardware { os: "macos".into(), apple_silicon, cpu, ram_gb: ram_gb as f32, gpus }
}

/// `system_profiler SPDisplaysDataType -json` çıktısından ekran kartları.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn parse_profiler(v: &serde_json::Value) -> Vec<Gpu> {
    let Some(list) = v.get("SPDisplaysDataType").and_then(|l| l.as_array()) else { return Vec::new() };
    list.iter()
        .filter_map(|g| {
            let name = g.get("sppci_model").or_else(|| g.get("_name"))?.as_str()?.to_string();
            let vram_gb = ["spdisplays_vram", "spdisplays_vram_shared"]
                .iter()
                .filter(|_| !name.starts_with("Apple"))
                .find_map(|k| g.get(*k).and_then(|x| x.as_str()))
                .and_then(parse_size);
            Some(Gpu { vendor: vendor_of(&name), name, vram_gb })
        })
        .collect()
}

/// "8 GB", "1536 MB" → GB.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn parse_size(s: &str) -> Option<f32> {
    let mut parts = s.split_whitespace();
    let n: f32 = parts.next()?.parse().ok()?;
    match parts.next()?.to_uppercase().as_str() {
        "GB" => Some(n),
        "MB" => Some(n / 1024.0),
        _ => None,
    }
}

#[cfg(windows)]
fn scan_now() -> Hardware {
    use windows::core::w;
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE};
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut mem = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let ram_gb = unsafe { GlobalMemoryStatusEx(&mut mem) }
        .map(|_| mem.ullTotalPhys as f64 / 1_073_741_824.0)
        .unwrap_or(0.0) as f32;

    let mut buf = [0u16; 256];
    let mut len = (buf.len() * 2) as u32;
    let cpu = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"),
            w!("ProcessorNameString"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut len),
        )
    };
    let cpu = if cpu.is_ok() {
        String::from_utf16_lossy(&buf[..(len as usize / 2).saturating_sub(1)]).trim().to_string()
    } else {
        String::new()
    };

    let mut gpus = Vec::new();
    if let Ok(factory) = unsafe { CreateDXGIFactory1::<IDXGIFactory1>() } {
        let mut i = 0;
        while let Ok(adapter) = unsafe { factory.EnumAdapters1(i) } {
            i += 1;
            let Ok(desc) = (unsafe { adapter.GetDesc1() }) else { continue };
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let end = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
            let name = String::from_utf16_lossy(&desc.Description[..end]);
            let vendor = match desc.VendorId {
                0x10DE => "nvidia".to_string(),
                0x1002 | 0x1022 => "amd".to_string(),
                0x8086 => "intel".to_string(),
                _ => vendor_of(&name),
            };
            let dedicated = desc.DedicatedVideoMemory as f64 / 1_073_741_824.0;
            // Tümleşik kartlar küçük bir ayrık pay bildirir; 1 GB altı sayılmaz.
            let vram_gb = (dedicated >= 1.0).then_some(dedicated as f32);
            gpus.push(Gpu { name, vendor, vram_gb });
        }
    }
    Hardware { os: "windows".into(), apple_silicon: false, cpu, ram_gb, gpus }
}

#[cfg(not(any(target_os = "macos", windows)))]
fn scan_now() -> Hardware {
    Hardware { os: "other".into(), apple_silicon: false, cpu: String::new(), ram_gb: 0.0, gpus: Vec::new() }
}

#[tauri::command]
pub async fn scan_hardware() -> Result<Scan, String> {
    // system_profiler ~1 sn sürer; arayüz donmasın.
    let hardware = tauri::async_runtime::spawn_blocking(scan_now).await.map_err(|e| e.to_string())?;
    let advice = advise(&hardware);
    Ok(Scan { hardware, advice })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw(os: &str, apple: bool, ram: f32, gpus: Vec<Gpu>) -> Hardware {
        Hardware { os: os.into(), apple_silicon: apple, cpu: String::new(), ram_gb: ram, gpus }
    }
    fn gpu(name: &str, vram: Option<f32>) -> Gpu {
        Gpu { name: name.into(), vendor: vendor_of(name), vram_gb: vram }
    }

    #[test]
    fn intel_amd_mac_puts_api_first() {
        let a = advise(&hw("macos", false, 16.0, vec![gpu("AMD Radeon RX 580", Some(8.0))]));
        assert_eq!(a.primary, "cloudflare");
        assert_eq!(a.order[0], "cloudflare");
        assert_eq!(a.order.last().map(String::as_str), Some("local"));
        assert_eq!(a.backup.as_deref(), Some("small"));
    }

    #[test]
    fn apple_silicon_by_memory() {
        let big = advise(&hw("macos", true, 16.0, vec![gpu("Apple M2", None)]));
        assert_eq!((big.primary.as_str(), big.order[0].as_str()), ("large", "local"));
        let small = advise(&hw("macos", true, 8.0, vec![gpu("Apple M1", None)]));
        assert_eq!((small.primary.as_str(), small.backup.as_deref()), ("cloudflare", Some("small")));
    }

    #[test]
    fn windows_by_vram() {
        let strong = advise(&hw("windows", false, 32.0, vec![gpu("NVIDIA GeForce RTX 4070", Some(12.0))]));
        assert_eq!(strong.primary, "large");
        let weak = advise(&hw("windows", false, 16.0, vec![gpu("Intel(R) UHD Graphics 630", None)]));
        assert_eq!((weak.primary.as_str(), weak.backup.as_deref()), ("cloudflare", Some("small")));
        let tiny = advise(&hw("windows", false, 4.0, vec![]));
        assert_eq!(tiny.backup, None);
    }

    #[test]
    fn profiler_output_is_read() {
        let v = serde_json::json!({ "SPDisplaysDataType": [
            { "_name": "AMD Radeon RX 580", "sppci_model": "AMD Radeon RX 580", "spdisplays_vram": "8 GB" },
            { "_name": "Apple M1", "sppci_model": "Apple M1" },
            { "sppci_model": "Intel HD Graphics 4000", "spdisplays_vram_shared": "1536 MB" }
        ]});
        let g = parse_profiler(&v);
        assert_eq!(g[0], Gpu { name: "AMD Radeon RX 580".into(), vendor: "amd".into(), vram_gb: Some(8.0) });
        assert_eq!(g[1].vram_gb, None);
        assert_eq!(g[1].vendor, "apple");
        assert_eq!(g[2].vram_gb, Some(1.5));
    }
}

#[cfg(test)]
mod live {
    /// Bu makinede gerçek tarama: `cargo test live_scan -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_scan() {
        let hw = super::scan_now();
        println!("{hw:?}\n{:?}", super::advise(&hw));
        assert!(hw.ram_gb > 0.0);
    }
}
