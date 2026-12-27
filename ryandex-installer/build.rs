use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn read_native_version() -> String {
    let cargo_path = PathBuf::from("../ryandex-native/Cargo.toml");
    println!("cargo:rerun-if-changed={}", cargo_path.display());
    if let Ok(text) = fs::read_to_string(&cargo_path) {
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("version =") {
                return rest.trim().trim_matches('"').to_string();
            }
        }
    }
    "0.5.4".to_string()
}

fn main() {
    println!("cargo:rustc-env=APP_VERSION={}", read_native_version());
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let res_obj = out_dir.join("app_icon.o");
    let status = Command::new("windres")
        .args(["assets/app.rc", "-O", "coff", "-o"])
        .arg(&res_obj)
        .status();

    if let Ok(s) = status {
        if s.success() {
            println!("cargo:rustc-link-arg={}", res_obj.display());
        }
    }
}
