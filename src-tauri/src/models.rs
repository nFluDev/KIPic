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

/// Yerel çeviri modelinin türü: dile özel, dil ailesi (grup) ya da çok dilli yedek.
#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Own,
    Group,
    Multi,
}

/// Bir dilden (ya da dil ailesinden) İngilizceye çeviri modeli (opus-mt, Marian).
pub struct Translation {
    pub package: Package,
    /// Hugging Face'teki depo adı (Helsinki-NLP/…); örnek çeviri testi bununla da arar.
    #[cfg_attr(not(test), allow(dead_code))]
    pub repo: &'static str,
    /// Kapsadığı diller (language.rs'in iki harfli kodları).
    pub langs: &'static [&'static str],
    pub kind: Kind,
}

/// Ana daldaki ağırlıklar çoğunlukla eski PyTorch biçiminde (candle okuyamıyor); aynı
/// modelin safetensors dönüşümü (SFconvertbot, refs/pr/N) commit'e sabitlenip indirilir.
macro_rules! opus {
    ($id:literal, $repo:literal, $rev:literal, $config:literal, $vocab:literal, $spm:literal, $model:literal, $sha:literal, $kind:ident, [$($lang:literal),+]) => {
        Translation {
            package: Package {
                id: $id,
                files: &[
                    file("config.json", concat!("https://huggingface.co/Helsinki-NLP/", $repo, "/resolve/", $rev, "/config.json"), $config, None),
                    file("vocab.json", concat!("https://huggingface.co/Helsinki-NLP/", $repo, "/resolve/", $rev, "/vocab.json"), $vocab, None),
                    file("source.spm", concat!("https://huggingface.co/Helsinki-NLP/", $repo, "/resolve/", $rev, "/source.spm"), $spm, None),
                    file("model.safetensors", concat!("https://huggingface.co/Helsinki-NLP/", $repo, "/resolve/", $rev, "/model.safetensors"), $model, Some($sha)),
                ],
            },
            repo: $repo,
            langs: &[$($lang),+],
            kind: Kind::$kind,
        }
    };
}

/// Yerel çeviri kataloğu (docs/MODELLER.md). Boyut ve sha256 Hugging Face API'sinden
/// (`?blobs=true`), her model `local_translate` testinde gerçek çeviriyle denendi.
pub static TRANSLATIONS: &[Translation] = &[
    opus!("mt-af", "opus-mt-af-en", "a650723a6bbdb64fcf7a3297b24b992adeffd542", 1381, 1320452, 826387, 296557556,
          "7cb1b5db627089c813d28b0938935c06c1fd588fc6ecd22249cb2088ee2e575f", Own, ["af"]),
    opus!("mt-ar", "opus-mt-ar-en", "0a22ca0fe7fd0e314f4913e606ddc07d1ff9d718", 1381, 2131576, 917407, 307615784,
          "3066ee362fc2f4409478538e0655d6b8cbf446b41a826e0659a8713bb687824f", Own, ["ar"]),
    opus!("mt-bg", "opus-mt-bg-en", "a8ccc2cc1ccd24d61a918d478684b463f41d9db0", 1381, 2349535, 996555, 305520692,
          "15aff33b03f5b282a5833188ea178445fbb509b2c58c618d25b0f6d818463a17", Own, ["bg"]),
    opus!("mt-bn", "opus-mt-bn-en", "929b490e45237f965c8b34328bcad9b9cbc91b12", 1394, 2254630, 1120398, 309181460,
          "3989a5ad2a20347e067d62c68e8948fe73d5296a44b99dc9a9e3ab69071f9040", Own, ["bn"]),
    opus!("mt-cs", "opus-mt-cs-en", "8e6900031545fd8e7f80f5000da8a282bc93044a", 1381, 1596450, 829548, 306948884,
          "28fcc2e7d7cfcea474fe35fe9ac0471dcfa165d5716db5189a19b8035c6e48aa", Own, ["cs"]),
    opus!("mt-da", "opus-mt-da-en", "4f281343f8c8db3e1363cc30bcc5e0b8cfa71dd3", 1381, 1382006, 819654, 299604776,
          "a8effdcf176755cc436f107719db0b082d9156c9ae54e61dd426f2f3b4f36243", Own, ["da"]),
    opus!("mt-de", "opus-mt-de-en", "8be33f00bcaf451dc5ed05fdd94282649696b8e7", 1381, 1273232, 796845, 297903668,
          "5b1a66c79f6e871eb01b8818819e29bbdb6a25139af210b97b6efbf862493b4d", Own, ["de"]),
    opus!("mt-eo", "opus-mt-eo-en", "b86e0eccbede4c5dd098bf9f1990fcdf14215257", 1381, 1347541, 819612, 300152660,
          "e9d5891a3a820d869e6f2ada252d1f9ff298d3a7bb4f1e55a7af46b89965a5cd", Own, ["eo"]),
    opus!("mt-es", "opus-mt-es-en", "d7a4e7e03d08f8aa6ed2948f8f52d0285bed7cce", 1438, 1590040, 825924, 312062468,
          "be17813aa5fbfa8a0f3c78e441c0461a76c68c9e63461bbbfe3ee12296fad3f1", Own, ["es"]),
    opus!("mt-et", "opus-mt-et-en", "663c5fc68a0871226964cfa6405cc9b11d37dd69", 1381, 1346529, 825401, 299473448,
          "1bad54085e680eeb8432f58991bb1fa7f081ec12cc36a7650e467c840bf8ab8f", Own, ["et"]),
    opus!("mt-fi", "opus-mt-fi-en", "97f67c6bcfdf477948cfe0330f663e3d7a46e7ce", 1394, 1377921, 831865, 301100684,
          "2f8b591f7c7543ecf557653e8b90900478fc134adc88df62404b30cf95958c28", Own, ["fi"]),
    opus!("mt-fr", "opus-mt-fr-en", "c4aed37b318c763fd177aa449b44e3b783cc6c02", 1416, 1339166, 802397, 300803608,
          "6e3837f34b903802c3d0d670362b997cee6e87584a1108eb3fa89e4625e4424a", Own, ["fr"]),
    opus!("mt-hu", "opus-mt-hu-en", "45169fa1016f77b226479d5022f51d7e778728c0", 1381, 1565798, 849914, 306975560,
          "65104eb75a197ffe96d802fc8203f09eff681040e69713df75b7532d32384552", Own, ["hu"]),
    opus!("mt-id", "opus-mt-id-en", "947e42c797c1b1b9bb4fdaae981fa68d1adcf80b", 1381, 1257390, 800687, 291121808,
          "e71532a9cfa6392e7ac5f725d3c9dc82ff6c5a9701b1a407db6dcc25bf4440ce", Own, ["id"]),
    opus!("mt-it", "opus-mt-it-en", "3a1b763a296ef5e4dbc9c6f12c014447ba61c88e", 1381, 2369833, 813709, 343618124,
          "a6e1dd4180f8aeec864ea5d79678025fa013e93df935d46159ebd6eb164782c1", Own, ["it"]),
    opus!("mt-ja", "opus-mt-ja-en", "3fb7017b2e7bebc51ae9a873dcced2bdb81a158b", 1381, 1501341, 781853, 303269648,
          "b96ad2b76ff2967b01d104a6f98ec53a34afa462bff70bde12d3698335b1b846", Own, ["ja"]),
    opus!("mt-ko", "opus-mt-ko-en", "242c8bc3d012792ae91e50ba1b6b3c7ffb932736", 1394, 1719866, 841805, 312062468,
          "e5ea744d3e47499ebde92fb1e80a9645946afae3982d0744e19afedd547b2a68", Own, ["ko"]),
    opus!("mt-lv", "opus-mt-lv-en", "a573996d9cd9da92330352f15b0b9fe6f16ba728", 1381, 1390867, 833602, 297575348,
          "64cd307cddbbe8520b2bceb21e5e5c791f011d4f48b6e612f875baaa6814bda5", Own, ["lv"]),
    opus!("mt-mk", "opus-mt-mk-en", "1bf786a49d116c3bdee6928fb67e35227dc2c24f", 1381, 2350713, 1002170, 305793608,
          "5e84580a2a24c6b35fa54bd2b14cdb3391dcbe690c242f72122630ad46344bff", Own, ["mk"]),
    opus!("mt-ml", "opus-mt-ml-en", "e1f8b071a169bb9bbea2a360e22475f37d3361d7", 1381, 2717326, 1358287, 308416064,
          "0929c743c55d6338838d233a21fa4baa91a800f777eea3b971c742c7113b9fc2", Own, ["ml"]),
    opus!("mt-nl", "opus-mt-nl-en", "aba87d1c1a6e4be1563fd04c819f27c70f442ebf", 1381, 1660216, 813866, 316221872,
          "d0ea062014619242edc59e3f21d5d3c93cb9c8c7c707bf7d2932c57f90399e99", Own, ["nl"]),
    opus!("mt-pl", "opus-mt-pl-en", "188c2f2da1065ae1a36ea08466652405fd56e186", 1381, 1515249, 834921, 308838776,
          "f22b7975aa726f2fe3eef3f7a46873f5849f25f631a4c4b402d0e16376c457fb", Own, ["pl"]),
    opus!("mt-ru", "opus-mt-ru-en", "a64ede1bb36da5cd0c7bd9c25d0ee07ce5612124", 1381, 2601758, 1080169, 306967352,
          "f73dc54675dc0da9ca6704098cadae3562f149b1f93c585f9d21c8502a760421", Own, ["ru"]),
    opus!("mt-sk", "opus-mt-sk-en", "2a2c855e3df8443d863f046ab41b16d7221b918e", 1381, 1461131, 829895, 301851716,
          "fbc14b2da3b4d57886e96fddab861120e5053b7ef9dc0b0019943c23e7f696fc", Own, ["sk"]),
    opus!("mt-sn", "opus-mt-sn-en", "151c2a7cb89f36df28ca60007c8ed8916ee27355", 1381, 1394000, 832442, 304166372,
          "37f0c6e594bf6ec4277003ac079f68020289ed67f8242292f7fc4910f74209a1", Own, ["sn"]),
    opus!("mt-sv", "opus-mt-sv-en", "8f12539d775fc72dd0cb156271db4f939c8e5e18", 1381, 1291486, 815294, 294482984,
          "4e81e33e559aefc902ddebcf955a20ae966da2429ecc2a9b4740563f207f6dea", Own, ["sv"]),
    opus!("mt-th", "opus-mt-th-en", "5f8dcc063838a3179578b12aa219106b0f9e5da9", 1394, 2403763, 1213743, 306534380,
          "6cb8a89d496954c9b105dca1ed719a6dd5354351beceaf027e6431319364fcca", Own, ["th"]),
    opus!("mt-tl", "opus-mt-tl-en", "9b403ac1d3d688e641681d9f8c7d31bd95271e0d", 1394, 1319376, 833838, 296050712,
          "cf572ae73dacb2448de223dcd0fe5a4d3176d9146143287350565e85d0a9a5d1", Own, ["tl"]),
    opus!("mt-tr", "opus-mt-tr-en", "b82ca016ba865f6df1e816fcd4db7e04932a84d2", 1381, 1563964, 839750, 306702644,
          "3f0a37b902b2930522295359dda8336387d2cc2d6afbb9b117dd2c8b702da3d9", Own, ["tr"]),
    opus!("mt-uk", "opus-mt-uk-en", "dd9f5251b1b6e73bb203c778d5583c38557daba2", 1381, 2367710, 1007605, 305056940,
          "a52221e3b5ad186534f7c5a1af9b89728db9ce437a08cb27c8c5d08cc13014fc", Own, ["uk"]),
    opus!("mt-vi", "opus-mt-vi-en", "0ac68ebfb1aeb7672c18bf2c8610d0f332d7ac2f", 1394, 1193597, 756168, 288952844,
          "a76be921841367e1a5a0db52e573a119fd5c582696d3a12ad7cc35e5437c0617", Own, ["vi"]),
    opus!("mt-zh", "opus-mt-zh-en", "fd5d2c871cd77baae0ec4beb338a3f3eee806af0", 1394, 1617902, 804677, 312062468,
          "7a567d463a3a859ff4e86ce44e590672b2425ed6cd93b4b98c382cd2b9bea625", Own, ["zh"]),
    opus!("mt-he", "opus-mt-tc-big-he-en", "134c5a850dcaa763eec85bd1f4eb25112fecedbb", 1076, 2072892, 881489, 476295730,
          "a87ec3a7225963cbc97874f7f39c6faaaa9de869dd5e84485617c6612ceac823", Own, ["he"]),
    opus!("mt-lt", "opus-mt-tc-big-lt-en", "19488d4ca36c1e5ff72934f042c0549a0d89648f", 1076, 1505662, 836790, 472827130,
          "c25fc239ded22087084e55900bc0aecaa23224225b1469a11ff1babb21b84275", Own, ["lt"]),
    opus!("mt-el", "opus-mt-grk-en", "ac5f7495cab983e71b6d0a32027747f0c148ce2b", 1395, 801923, 507029, 224487208,
          "50c6842d45b6f43e552f18d108d02ea0ca15fd6f75d42208ba1ad780f9170d12", Group, ["el"]),
    opus!("mt-romance", "opus-mt-ROMANCE-en", "362fc13db55d61b97147439308fd5278e72c274b", 1366, 1460304, 800087, 312062468,
          "4fcf563ef9020be62dea74a1d319dd88db0ce4b13c4191e84eb55dce2380c539", Group, ["pt", "ro", "ca", "es", "it", "fr"]),
    opus!("mt-gmq", "opus-mt-gmq-en", "f7bf232e9ac6bdf4c1b7f8f6ac3cc20ae14df204", 1395, 1298867, 801911, 296440592,
          "01add6589b9d5b942f7b921a62c2d841d79375b53aecedc3ab734b464b8a0d6f", Group, ["no", "da", "sv"]),
    opus!("mt-sem", "opus-mt-sem-en", "ccb96f0073449f9a9c4c168f7e3d307b5310ddb5", 1395, 1733567, 860980, 304145852,
          "4a3b977b1cfc25b5cd143f4ebe2fd37021a0e7e757475708d3a229fef2e84ce1", Group, ["am", "ar"]),
    opus!("mt-zls", "opus-mt-tc-big-zls-en", "c52478f738ad47408224c8183984560ba0ebb3b0", 1076, 1951453, 895870, 475504430,
          "09e61a5e74560c6485f10db84aaa9cfec251987dbae14f0c257f8c1c333e83ea", Group, ["sl", "hr", "sr", "bg", "mk"]),
    opus!("mt-zle", "opus-mt-tc-big-zle-en", "09a40f722d6d8b76aaad6fe51a06c914622a13d1", 1076, 2492486, 1016851, 477829130,
          "78608083ed48db06dd4b0afdb58b1ac7e2a3648b295fac58449c131c7bf0cc2c", Group, ["be", "uk", "ru"]),
    opus!("mt-mul", "opus-mt-mul-en", "b48cbfd05e530fad8288cabb52e8da4eba645c00", 1395, 1423947, 706917, 310361360,
          "8b8ff7a54cd65dd0015c620755dd62f956796035d2cafd43446e960e13c79c28", Multi, ["mul"]),
];

/// Faz 3-5'te tek çeviri paketi "tr" klasöründeydi; yeni adına taşınır (dosyalar aynı).
pub fn migrate(app: &AppHandle) {
    let Ok(root) = root(app) else { return };
    let (old, new) = (root.join("tr"), root.join("mt-tr"));
    if old.is_dir() && !new.exists() {
        if let Err(e) = std::fs::rename(&old, &new) {
            eprintln!("models/tr -> mt-tr: {e}");
        }
    }
}

pub fn translation(id: &str) -> Option<&'static Translation> {
    TRANSLATIONS.iter().find(|t| t.package.id == id)
}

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
    let mut list = vec![&SMALL, &LARGE];
    if let Some(engine) = &ENGINE {
        list.push(engine);
    }
    list.extend(TRANSLATIONS.iter().map(|t| &t.package));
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
    /// Yalnız çeviri modellerinde: kapsadığı diller ve türü.
    langs: &'static [&'static str],
    kind: Option<Kind>,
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
                langs: translation(p.id).map_or(&[][..], |t| t.langs),
                kind: translation(p.id).map(|t| t.kind),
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
    if translation(package.id).is_some() {
        crate::translate_service::forget(package.id);
    } else {
        crate::engine::stop().await;
    }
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
    fn translations_match_detected_languages() {
        let detected: Vec<&str> = whatlang::Lang::all().iter().map(|&l| crate::language::two_letter(l)).collect();
        let mut ids = std::collections::HashSet::new();
        for t in TRANSLATIONS {
            assert!(ids.insert(t.package.id), "iki kez: {}", t.package.id);
            assert!(t.package.id.starts_with("mt-"));
            assert_eq!(t.package.files.len(), 4);
            assert!(t.package.files[3].sha256.is_some(), "{}", t.package.id);
            assert!(t.package.files.iter().all(|f| f.url.contains(t.repo)), "{}", t.package.id);
            if t.kind != Kind::Multi {
                for lang in t.langs {
                    assert!(detected.contains(lang), "{} algılanmaz: {lang}", t.package.id);
                }
            }
        }
        // Faz 3-5'in "tr" klasörü aynı dosyalarla "mt-tr" olur (migrate).
        let tr = translation("mt-tr").unwrap();
        assert!(tr.package.files[3].url.contains("b82ca016ba865f6df1e816fcd4db7e04932a84d2"));
        assert_eq!(tr.package.files[3].size, 306_702_644);
        assert_eq!(TRANSLATIONS.iter().filter(|t| t.kind == Kind::Multi).count(), 1);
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
