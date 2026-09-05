//! 激活码生成器 Tauri 后端。

use lic_crypto::{PublicKey, SecretKey};
use lic_generator_core::{
    generate_keypair, issue_license as issue, load_keyfile, parse_hardware_code, public_key_hex,
    save_keyfile,
};
use lic_verify::{PublicKeyRegistry, Verifier};
use once_cell::sync::Lazy;
use serde::Serialize;
use std::sync::Mutex;
use zeroize::Zeroizing;

/// 已加载的密钥（私钥保留在内存，不持久化到前端）。
struct LoadedKey {
    kid: String,
    secret: SecretKey,
    public: PublicKey,
}

static KEY: Lazy<Mutex<Option<LoadedKey>>> = Lazy::new(|| Mutex::new(None));

#[derive(Serialize)]
struct KeyInfo {
    kid: String,
    public_key_hex: String,
}

#[derive(Serialize)]
struct VerifyInfo {
    ok: bool,
    code: i32,
    message: String,
    app: String,
}

#[tauri::command]
fn generate_and_save_keypair(
    kid: String,
    password: String,
    path: String,
) -> Result<KeyInfo, String> {
    let gen = generate_keypair(&kid);
    // 口令用毕即清零（修复评审 SMELL-11）
    let pass = Zeroizing::new(password);
    let blob = save_keyfile(&kid, &gen.secret, pass.as_bytes()).map_err(|e| e.to_string())?;
    std::fs::write(&path, &blob).map_err(|e| e.to_string())?;

    let info = KeyInfo {
        kid: kid.clone(),
        public_key_hex: public_key_hex(&gen.public),
    };
    *KEY.lock().unwrap() = Some(LoadedKey {
        kid,
        secret: gen.secret,
        public: gen.public,
    });
    Ok(info)
}

#[tauri::command]
fn load_keypair(path: String, password: String) -> Result<KeyInfo, String> {
    let blob = std::fs::read(&path).map_err(|e| e.to_string())?;
    // 口令用毕即清零（修复评审 SMELL-11）
    let pass = Zeroizing::new(password);
    let (kid, secret) = load_keyfile(&blob, pass.as_bytes()).map_err(|e| e.to_string())?;
    let public = secret.public();
    let info = KeyInfo {
        kid: kid.clone(),
        public_key_hex: public_key_hex(&public),
    };
    *KEY.lock().unwrap() = Some(LoadedKey {
        kid,
        secret,
        public,
    });
    Ok(info)
}

#[tauri::command]
fn issue_license(app: String, hardware_code: String, exp: u64) -> Result<String, String> {
    let guard = KEY.lock().unwrap();
    let loaded = guard.as_ref().ok_or("未加载密钥")?;
    let hw = parse_hardware_code(&hardware_code).map_err(|e| e.to_string())?;
    let signed = issue(&loaded.secret, &loaded.kid, &app, &hw, exp);
    lic_license::encode(&signed).map_err(|e| e.to_string())
}

#[tauri::command]
fn generate_machine_code() -> Result<String, String> {
    // 返回紧凑硬件码字符串（board:disk），供管理员粘贴到签发表单
    let raw = lic_hwinfo::RawHardwareCode::collect().map_err(|e| e.to_string())?;
    Ok(lic_hwinfo::HardwareCode::from_raw(&raw).to_compact())
}

#[tauri::command]
fn test_verify(license_key: String) -> Result<VerifyInfo, String> {
    let guard = KEY.lock().unwrap();
    let loaded = guard.as_ref().ok_or("未加载密钥")?;

    // 用当前公钥构造验证器；verify 幂等（修复评审 FUN-01），
    // 同一激活码可重复测试，状态目录可复用
    let state_dir = std::env::temp_dir().join("license_generator_verify");
    let mut registry = PublicKeyRegistry::new();
    registry.add(loaded.kid.clone(), loaded.public);

    let mut verifier = Verifier::new(&state_dir, registry).map_err(|e| e.to_string())?;

    match verifier.verify(&license_key, None) {
        Ok(signed) => Ok(VerifyInfo {
            ok: true,
            code: 1,
            message: "验证通过".into(),
            app: signed.license.app,
        }),
        Err(e) => {
            let code = match e {
                lic_verify::VerifyError::MachineMismatch => -1,
                lic_verify::VerifyError::BadSignature => -2,
                lic_verify::VerifyError::Expired => -3,
                lic_verify::VerifyError::ReplayDetected => -4,
                lic_verify::VerifyError::ClockRolledBack
                | lic_verify::VerifyError::StateCorrupt(_)
                | lic_verify::VerifyError::Io(_) => -5,
                _ => -100,
            };
            Ok(VerifyInfo {
                ok: false,
                code,
                message: e.to_string(),
                app: String::new(),
            })
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            generate_and_save_keypair,
            load_keypair,
            issue_license,
            generate_machine_code,
            test_verify,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
