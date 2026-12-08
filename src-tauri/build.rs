use std::{env, fs, path::Path};

/// `../locales/*.json` dosyaları ikiliye gömülür; yeni dil için yalnız dosya eklemek yeter.
fn embed_locales() {
    let dir = Path::new("../locales");
    println!("cargo:rerun-if-changed=../locales");
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("locales klasörü")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let mut code = String::from("pub static LOCALES: &[(&str, &str)] = &[\n");
    for path in files {
        let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
        let full = fs::canonicalize(&path).unwrap();
        code += &format!("    ({stem:?}, include_str!({:?})),\n", full.to_string_lossy());
    }
    code += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("locales.rs"), code).unwrap();
}

fn main() {
    embed_locales();
    tauri_build::build()
}
