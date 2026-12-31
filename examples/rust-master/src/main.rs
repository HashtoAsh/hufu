//! 母端集中式签发示例（Rust）。
//!
//! 演示完整链路：生成密钥对 → 私钥加密落盘 → 加载私钥 →
//! 解析客户端机器码 → 签发激活码 → 客户端侧验证通过。
//!
//! 运行：cargo run --manifest-path examples/rust-master/Cargo.toml
//!
//! 说明：签发逻辑完全复用 crates/generator-core 现有实现，本文件仅演示调用方式。

use anyhow::{Context, Result};
use lic_generator_core::{
    generate_keypair, issue_license, load_keyfile, parse_hardware_code, public_key_hex,
    save_keyfile,
};
use lic_license::encode;
use lic_verify::{PublicKeyRegistry, Verifier};
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("rust_master_{}_{}", name, std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn main() -> Result<()> {
    let dir = temp_dir("demo");

    // ---------- 1. 密钥初始化（仅首次部署执行一次） ----------
    let kid = "key_001";
    let password = "master-pass";
    let key = generate_keypair(kid);
    let keyfile_path = dir.join("key_001.lickey");

    let blob = save_keyfile(kid, &key.secret, password.as_bytes())?;
    std::fs::write(&keyfile_path, &blob)?;
    println!("[1] 密钥已生成并加密保存: {}", keyfile_path.display());
    println!(
        "    公钥 hex (配置到客户端): {}",
        public_key_hex(&key.public)
    );

    // ---------- 2. 收到客户端提交的机器码 ----------
    // 真实场景：客户端调用 GenerateMachineCode() 得到 64 位机器码用于展示/核对；
    // 母端签发时解析的是紧凑硬件码 "board_hash:disk_hash"（各 32 字符 hex）。
    // 示例直接用紧凑格式模拟客户端提交的数据（board_hash:disk_hash，各 32 字符 hex）。
    let machine_code = "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6:e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2";
    println!(
        "[2] 收到客户端机器码(紧凑格式): {}:{}",
        &machine_code[..32],
        &machine_code[33..]
    );

    // ---------- 3. 母端加载私钥并签发 ----------
    let keyfile_bytes = std::fs::read(&keyfile_path)?;
    let (loaded_kid, secret) =
        load_keyfile(&keyfile_bytes, password.as_bytes()).context("私钥口令错误或文件损坏")?;
    assert_eq!(loaded_kid, kid);

    let hw = parse_hardware_code(machine_code)?;
    let app = "software_a";
    let exp = 0u64; // 0 = 永不过期；否则传 Unix 秒
    let signed = issue_license(&secret, kid, app, &hw, exp);
    let license = encode(&signed)?;
    println!("[3] 母端签发成功 (app={app}, exp=永不过期):");
    println!("    激活码: {license}");

    // ---------- 4. 客户端侧验证（模拟，传入相同硬件码避免采集本机） ----------
    let state_dir = dir.join("state");
    let mut registry = PublicKeyRegistry::new();
    registry.add(kid, key.public);
    let mut verifier = Verifier::new(&state_dir, registry)?;
    let verified = verifier.verify(&license, Some(&hw)).context("验证未通过")?;
    assert_eq!(verified.license.app, app);
    println!("[4] 客户端验证通过 ✓ (app={})", verified.license.app);

    // 清理临时文件
    std::fs::remove_dir_all(&dir).ok();
    println!("完成。");
    Ok(())
}
