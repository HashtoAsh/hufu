//! 激活码生成器 Tauri 后端。

use lic_crypto::{PublicKey, SecretKey};
use lic_generator_core::{
    generate_keypair, issue_license as issue, load_keyfile, parse_hardware_code, public_key_hex,
    save_keyfile, validate_kid,
};
use lic_verify::{PublicKeyRegistry, Verifier};
use serde::Serialize;
use std::sync::{Mutex, MutexGuard};
use zeroize::Zeroizing;

/// 已加载的密钥（私钥保留在内存，不持久化到前端）。
struct LoadedKey {
    kid: String,
    secret: SecretKey,
    public: PublicKey,
}

static KEY: Mutex<Option<LoadedKey>> = Mutex::new(None);

fn lock_key() -> MutexGuard<'static, Option<LoadedKey>> {
    KEY.lock().unwrap_or_else(|e| e.into_inner())
}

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
    let kid = kid.trim().to_string();
    validate_kid(&kid).map_err(|e| e.to_string())?;
    // 口令用毕即清零（修复评审 SMELL-11），同时在后端强制最小长度（AC9）
    let pass = Zeroizing::new(password);
    if pass.chars().count() < 8 {
        return Err("口令长度至少 8 位".into());
    }

    let gen = generate_keypair(&kid);
    let blob = save_keyfile(&kid, &gen.secret, pass.as_bytes()).map_err(|e| e.to_string())?;
    std::fs::write(&path, &blob).map_err(|e| e.to_string())?;

    let info = KeyInfo {
        kid: kid.clone(),
        public_key_hex: public_key_hex(&gen.public),
    };
    *lock_key() = Some(LoadedKey {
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
    *lock_key() = Some(LoadedKey {
        kid,
        secret,
        public,
    });
    Ok(info)
}

#[tauri::command]
fn issue_license(app: String, hardware_code: String, exp: u64) -> Result<String, String> {
    let guard = lock_key();
    let loaded = guard.as_ref().ok_or("未加载密钥")?;

    let app = app.trim();
    let mid = hardware_code.trim();
    if app.is_empty() {
        return Err("应用标识 (app) 不能为空".into());
    }
    let hw = parse_hardware_code(mid)
        .map_err(|_| "机器码格式不正确（应为 board_hash:disk_hash，各 32 位 hex）".to_string())?;
    // fail-closed（对齐母端 SEC-01）：拒绝主板维度缺失的机器码
    if hw.board.is_none() {
        return Err("机器码缺少主板维度（board_hash 不能为空）".into());
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if exp != 0 && exp < now {
        return Err("过期时间不能早于当前时间".into());
    }

    let signed = issue(&loaded.secret, &loaded.kid, app, &hw, exp);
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
    if license_key.trim().is_empty() {
        return Ok(VerifyInfo {
            ok: false,
            code: 0,
            message: "未提供激活码".into(),
            app: String::new(),
        });
    }

    let guard = lock_key();
    let loaded = guard.as_ref().ok_or("未加载密钥")?;

    // 按进程隔离状态目录（ARCH-02 修复），避免多用户/多实例共享临时目录冲突
    let state_dir =
        std::env::temp_dir().join(format!("license_generator_verify_{}", std::process::id()));
    let mut registry = PublicKeyRegistry::new();
    registry.add(loaded.kid.clone(), loaded.public);

    let mut verifier = Verifier::new(&state_dir, registry).map_err(|e| e.to_string())?;

    match verifier.verify(license_key.trim(), None) {
        Ok(signed) => Ok(VerifyInfo {
            ok: true,
            code: 1,
            message: "验证通过".into(),
            app: signed.license.app,
        }),
        Err(e) => {
            let code = match e {
                lic_verify::VerifyError::MachineMismatch => -1,
                lic_verify::VerifyError::BadSignature | lic_verify::VerifyError::UnknownKid => -2,
                lic_verify::VerifyError::Expired | lic_verify::VerifyError::NotYetValid => -3,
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
