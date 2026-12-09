//! Yerel görsel motoru: stable-diffusion.cpp'nin `sd-server`'ı.
//!
//! Model her görselde yeniden yüklenmesin diye sunucu ilk istekte açılır ve
//! bir süre boşta kalınca kapanır. Yalnız 127.0.0.1'de, rastgele bir kapıda
//! dinler. Görseller sırayla üretilir (tek GPU).

use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::LazyLock,
    time::{Duration, Instant},
};

use serde_json::{json, Value};
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

use crate::i18n::t;
use crate::net::{fail, Failure, Kind};
use crate::models::{self, Package};

/// Boşta kalan sunucu bu süre sonra kapanır (bellek ve ekran kartı belleği boşalsın).
const IDLE: Duration = Duration::from_secs(180);
/// Varyasyonda kaynak görselin ne kadar değişeceği (0 aynı, 1 bambaşka); ayar değil.
const VARIATION_STRENGTH: f64 = 0.6;
/// İlk açılışta model yüklemesi dahil en uzun bekleme.
const START_LIMIT: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Local {
    Small,
    Large,
}

impl Local {
    pub fn package(self) -> &'static Package {
        match self {
            Local::Small => &models::SMALL,
            Local::Large => &models::LARGE,
        }
    }

    /// Modelin kendi ölçüsü: SD-Turbo 512'de eğitildi, FLUX.2 1024'e kadar iyi.
    fn side(self, size: u32) -> u32 {
        let max = if self == Local::Small { 512 } else { 1024 };
        size.clamp(256, max).div_ceil(64) * 64
    }

    fn args(self, dir: &Path) -> Vec<String> {
        let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let mut args = backend();
        args.extend(match self {
            Local::Small => vec![
                "-m".into(),
                path("sd_turbo-f16-q8_0.gguf"),
                "--taesd".into(),
                path("taesd.safetensors"),
            ],
            Local::Large => vec![
                "--diffusion-model".into(),
                path("flux-2-klein-4b-Q4_0.gguf"),
                "--vae".into(),
                path("full_encoder_small_decoder.safetensors"),
                "--llm".into(),
                path("Qwen3-4B-Q4_K_M.gguf"),
            ],
        });
        args
    }

    fn request(self, prompt: &str, side: u32, seed: u64) -> Value {
        let steps = if self == Local::Small { 1 } else { 4 };
        self.body(prompt, side, seed, steps)
    }

    /// Varyasyon (img2img): kaynak görselden başlanır; güç ne kadar değişeceğini söyler.
    /// Motor `adım × güç` kadar adım çalıştırır: SD-Turbo'da 2 × 0,6 → 1 adım.
    fn variation(self, prompt: &str, side: u32, seed: u64, init: &str) -> Value {
        let steps = if self == Local::Small { 2 } else { 6 };
        let mut body = self.body(prompt, side, seed, steps);
        body["init_images"] = json!([init]);
        body["denoising_strength"] = json!(VARIATION_STRENGTH);
        body
    }

    fn body(self, prompt: &str, side: u32, seed: u64, steps: u32) -> Value {
        json!({
            "prompt": prompt,
            "width": side,
            "height": side,
            "steps": steps,
            "cfg_scale": 1.0,
            "seed": seed,
            "batch_size": 1,
            "sampler_name": "Euler a",
        })
    }
}

/// Intel Mac: motorun güncel sürümü AMD ekran kartlarında Metal'de çöküyor
/// (RX 580'de denendi: ağırlık görünümleri Metal tamponu dışında kalıyor), CPU kullanılır.
fn backend() -> Vec<String> {
    if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        vec!["--backend".into(), "cpu".into()]
    } else {
        Vec::new()
    }
}

pub fn engine_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("engine"))
}

const SERVER_NAME: &str = if cfg!(windows) { "sd-server.exe" } else { "sd-server" };

/// Önce uygulamayla gelen motor (macOS paketinde `Contents/MacOS/sd-server`, uygulamanın
/// sürümüyle eş), sonra indirilen ya da elde derlenen (Windows, geliştirme).
pub fn server_path(app: &AppHandle) -> Option<PathBuf> {
    let bundled = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(SERVER_NAME)));
    let own = engine_dir(app).ok().map(|d| d.join(SERVER_NAME));
    [bundled, own].into_iter().flatten().find(|p| p.is_file())
}

/// Hangi yerel kaynak hazır: büyük önce.
pub fn ready(app: &AppHandle) -> Vec<Local> {
    if server_path(app).is_none() {
        return Vec::new();
    }
    [Local::Large, Local::Small]
        .into_iter()
        .filter(|l| models::installed(app, l.package()).is_some())
        .collect()
}

struct Running {
    child: Child,
    port: u16,
    model: Local,
    used: Instant,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

static SERVER: LazyLock<Mutex<Option<Running>>> = LazyLock::new(|| Mutex::new(None));

static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .no_proxy()
        .connect_timeout(Duration::from_secs(2))
        // İlk istekte model yüklenir; büyük paket yavaş makinede dakikalar sürebilir.
        .timeout(Duration::from_secs(600))
        .build()
        .expect("HTTP client")
});

fn free_port() -> Result<u16, Failure> {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .map_err(|e| fail(Kind::Other, t!("error.engine.port", error = e)))
}

fn log_tail(path: &Path) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let line = text.lines().rev().find(|l| l.contains("error") || l.contains("failed")).unwrap_or("");
    line.chars().take(80).collect()
}

/// Motorun ve modellerin yerleri (testte uygulama olmadan da kurulabilsin).
pub struct Paths {
    binary: PathBuf,
    models: PathBuf,
    work: PathBuf,
}

fn paths(app: &AppHandle) -> Result<Paths, Failure> {
    Ok(Paths {
        binary: server_path(app).ok_or_else(|| fail(Kind::Other, t!("error.engine.missing")))?,
        models: models::root(app).map_err(|e| fail(Kind::Other, e))?,
        work: engine_dir(app).map_err(|e| fail(Kind::Other, e))?,
    })
}

async fn start(paths: &Paths, model: Local) -> Result<Running, Failure> {
    let Paths { binary, models: root, work } = paths;
    let dir = root.join(model.package().id);
    if !models::complete(&dir, model.package()) {
        return Err(fail(Kind::Other, t!("error.engine.model")));
    }
    std::fs::create_dir_all(work.join("output")).map_err(|e| fail(Kind::Other, e.to_string()))?;
    let log = work.join("server.log");
    let out = std::fs::File::create(&log).map_err(|e| fail(Kind::Other, e.to_string()))?;
    let port = free_port()?;
    let mut command = Command::new(binary);
    command
        .current_dir(work)
        .args(model.args(&dir))
        .args(["--listen-ip", "127.0.0.1", "--listen-port", &port.to_string()])
        // Dosya erişimi model klasörüyle sınırlı; tarayıcı arayüzündeki görüntüleme kapalı.
        .arg("--model-dir")
        .arg(root)
        .arg("--output-dir")
        .arg(work.join("output"))
        .arg("--no-media-view")
        .stdin(Stdio::null())
        .stdout(out.try_clone().map_err(|e| fail(Kind::Other, e.to_string()))?)
        .stderr(out);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let child = command
        .spawn()
        .map_err(|e| fail(Kind::Other, t!("error.engine.start", error = e)))?;
    let mut running = Running { child, port, model, used: Instant::now() };
    let started = Instant::now();
    loop {
        if let Ok(Some(status)) = running.child.try_wait() {
            let why = log_tail(&log);
            return Err(fail(Kind::Other, t!("error.engine.exited", status = status, detail = why).trim_end().to_string()));
        }
        let url = format!("http://127.0.0.1:{port}/sdapi/v1/options");
        if CLIENT.get(url).timeout(Duration::from_secs(2)).send().await.is_ok() {
            return Ok(running);
        }
        if started.elapsed() > START_LIMIT {
            return Err(fail(Kind::Other, t!("error.engine.noResponse")));
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

/// Boşta kalan sunucuyu kapatır; her üretimden sonra bir kez kurulur.
fn reap_later() {
    tauri::async_runtime::spawn(async {
        tokio::time::sleep(IDLE + Duration::from_secs(1)).await;
        let mut server = SERVER.lock().await;
        if server.as_ref().is_some_and(|s| s.used.elapsed() >= IDLE) {
            *server = None;
        }
    });
}

pub async fn stop() {
    *SERVER.lock().await = None;
}

/// Uygulama kapanırken: kilit beklenmez, alınabilirse sunucu kapatılır.
pub fn stop_now() {
    if let Ok(mut server) = SERVER.try_lock() {
        *server = None;
    }
}

pub async fn generate(app: &AppHandle, model: Local, prompt: &str, size: u32, seed: u64) -> Result<String, Failure> {
    generate_with(|| paths(app), model, prompt, size, seed).await
}

/// Kaynak görselden (base64) benzer bir görsel.
pub async fn vary(app: &AppHandle, model: Local, prompt: &str, init: &str, size: u32, seed: u64) -> Result<String, Failure> {
    let body = model.variation(prompt, model.side(size), seed, init);
    run(|| paths(app), model, "img2img", body).await
}

async fn generate_with(
    paths: impl FnOnce() -> Result<Paths, Failure>,
    model: Local,
    prompt: &str,
    size: u32,
    seed: u64,
) -> Result<String, Failure> {
    run(paths, model, "txt2img", model.request(prompt, model.side(size), seed)).await
}

async fn run(paths: impl FnOnce() -> Result<Paths, Failure>, model: Local, endpoint: &str, body: Value) -> Result<String, Failure> {
    let mut server = SERVER.lock().await;
    let alive = server
        .as_mut()
        .is_some_and(|s| s.model == model && matches!(s.child.try_wait(), Ok(None)));
    if !alive {
        *server = None;
        *server = Some(start(&paths()?, model).await?);
    }
    let running = server.as_mut().expect("engine is running");
    let url = format!("http://127.0.0.1:{}/sdapi/v1/{endpoint}", running.port);
    let response = CLIENT.post(url).json(&body).send().await;
    running.used = Instant::now();
    reap_later();
    let response = response.map_err(|e| {
        if e.is_timeout() {
            fail(Kind::Other, t!("error.engine.timeout"))
        } else {
            fail(Kind::Other, t!("error.engine.unreachable"))
        }
    })?;
    let status = response.status();
    let value: Value = response.json().await.unwrap_or(Value::Null);
    let image = value["images"][0].as_str().filter(|_| status.is_success()).ok_or_else(|| {
        #[cfg(debug_assertions)]
        eprintln!("{}", t!("log.engine", status = status, body = value));
        let detail = value["error"].as_str().or(value["detail"].as_str()).unwrap_or("");
        let short: String = detail.chars().take(60).collect();
        fail(Kind::Other, t!("error.engine.failed", detail = short).trim_end().to_string())
    })?;
    Ok(format!("data:image/png;base64,{image}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_fit_each_model() {
        assert_eq!(Local::Small.side(64), 256);
        assert_eq!(Local::Small.side(1024), 512);
        assert_eq!(Local::Small.side(360), 384);
        assert_eq!(Local::Large.side(1024), 1024);
        assert_eq!(Local::Large.side(720), 768);
    }

    #[test]
    fn requests_use_turbo_settings() {
        let small = Local::Small.request("a cat", 512, 7);
        assert_eq!(small["steps"], 1);
        assert_eq!(small["cfg_scale"], 1.0);
        assert_eq!(Local::Large.request("a cat", 512, 7)["steps"], 4);
        let varied = Local::Small.variation("a cat", 512, 7, "iVBOR");
        assert_eq!(varied["init_images"][0], "iVBOR");
        assert_eq!(varied["denoising_strength"], VARIATION_STRENGTH);
        // Motor en az bir adım çalıştırsın.
        assert!(varied["steps"].as_f64().unwrap() * VARIATION_STRENGTH >= 1.0);
    }

    /// Motor ve küçük paket kuruluysa uçtan uca:
    /// `cargo test --release engine_end_to_end -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn engine_end_to_end() {
        let data = PathBuf::from(std::env::var("HOME").unwrap()).join("Library/Application Support/com.kipic.desktop");
        let make = || {
            // KIPIC_ENGINE ile başka bir motor denenir (ör. src-tauri/binaries/sd-server-x86_64-apple-darwin),
            // KIPIC_MODELS ile başka bir model klasörü.
            let binary = std::env::var_os("KIPIC_ENGINE").map(PathBuf::from).unwrap_or_else(|| data.join("engine").join(SERVER_NAME));
            let models = std::env::var_os("KIPIC_MODELS").map(PathBuf::from).unwrap_or_else(|| data.join("models"));
            let work = std::env::temp_dir().join("kipic-engine-test");
            Ok(Paths { binary, models, work })
        };
        for (i, prompt) in ["Laughing cockroach", "A tiny whale floating in a teacup"].iter().enumerate() {
            let started = Instant::now();
            let url = generate_with(make, Local::Small, prompt, 512, i as u64 + 1).await.expect("görsel");
            println!("{prompt}: {:?}, {} bayt", started.elapsed(), url.len());
            assert!(url.starts_with("data:image/png;base64,iVBOR"));
            // Varyasyon: aynı sunucuda, kaynak görselden.
            let init = url.trim_start_matches("data:image/png;base64,").to_string();
            let started = Instant::now();
            let body = Local::Small.variation(prompt, 512, i as u64 + 7, &init);
            let varied = run(make, Local::Small, "img2img", body).await.expect("varyasyon");
            println!("  varyasyon: {:?}, {} bayt", started.elapsed(), varied.len());
            assert!(varied.starts_with("data:image/png;base64,iVBOR") && varied != url);
            if let Some(out) = std::env::var_os("KIPIC_SHOTS") {
                use base64::Engine as _;
                let decode = |u: &str| base64::engine::general_purpose::STANDARD.decode(u.trim_start_matches("data:image/png;base64,")).unwrap();
                std::fs::write(PathBuf::from(&out).join(format!("{i}-a.png")), decode(&url)).unwrap();
                std::fs::write(PathBuf::from(&out).join(format!("{i}-b.png")), decode(&varied)).unwrap();
            }
        }
        let mut server = SERVER.lock().await;
        let pid = server.as_ref().unwrap().child.id();
        *server = None;
        // Sunucu bırakılınca süreç de kapanır.
        assert!(!std::process::Command::new("kill").args(["-0", &pid.to_string()]).status().unwrap().success());
    }
}
