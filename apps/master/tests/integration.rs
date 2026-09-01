//! 母端核心库集成测试：密钥初始化 → 解锁 → 签发 → 验证 → 查重拦截。

use std::path::PathBuf;

use license_master::{MasterConfig, MasterError, MasterService};

fn temp_dir(tag: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "master_test_{}_{}_{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn service(dir: &PathBuf) -> MasterService {
    MasterService::new(MasterConfig {
        keys_dir: dir.clone(),
        audit_path: dir.join("audit.jsonl"),
        kid: "key_001".into(),
    })
}

const MID: &str = "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6:e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c";

#[test]
fn init_issue_verify_full_flow() {
    let dir = temp_dir("flow");
    let svc = service(&dir);

    // 初始化密钥（一次性），返回公钥 hex
    let pub_hex = svc.init_keys("master-pass").unwrap();
    assert_eq!(pub_hex.len(), 64, "公钥应为 64 字符 hex");

    // 签发
    let issued = svc.issue("software_a", MID, 0).unwrap();
    assert!(issued.license.starts_with("eyJ"), "激活码应为 Base64 编码");

    // 本地自检验证通过
    let verified = svc.verify(&issued.license, MID).unwrap();
    assert_eq!(verified.license.app, "software_a");

    // 重复签发应被拦截
    let dup = svc.issue("software_a", MID, 0).unwrap_err();
    assert!(
        matches!(dup, MasterError::Duplicate(_)),
        "重复签发应报 Duplicate"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn wrong_password_rejected() {
    let dir = temp_dir("pw");
    let svc = service(&dir);
    svc.init_keys("correct-pass").unwrap();

    let err = svc.unlock("wrong-pass").unwrap_err();
    assert!(
        matches!(err, MasterError::KeyStore(_)),
        "错误口令应返回 KeyStore 错误: {err}"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn unlock_then_issue_works() {
    let dir = temp_dir("unlock");
    let svc = service(&dir);
    svc.init_keys("master-pass").unwrap();

    // 重新解锁（模拟重启后加载）
    svc.unlock("master-pass").unwrap();
    let issued = svc.issue("software_b", MID, 0).unwrap();
    let verified = svc.verify(&issued.license, MID).unwrap();
    assert_eq!(verified.license.app, "software_b");

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn bad_machine_code_rejected() {
    let dir = temp_dir("badmid");
    let svc = service(&dir);
    svc.init_keys("master-pass").unwrap();

    let err = svc.issue("software_a", "这不是机器码!!", 0).unwrap_err();
    assert!(
        matches!(err, MasterError::InvalidInput(_)),
        "非法机器码应返回 InvalidInput: {err}"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn not_unlocked_rejected() {
    let dir = temp_dir("locked");
    let svc = service(&dir);
    svc.init_keys("master-pass").unwrap();
    // 构造一个未解锁实例
    let svc2 = MasterService::new(MasterConfig {
        keys_dir: dir.clone(),
        audit_path: dir.join("audit.jsonl"),
        kid: "key_other".into(),
    });
    let err = svc2.issue("software_a", MID, 0).unwrap_err();
    assert!(
        matches!(err, MasterError::NotUnlocked),
        "未解锁应报 NotUnlocked: {err}"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn audit_records_persisted() {
    let dir = temp_dir("audit");
    let svc = service(&dir);
    svc.init_keys("master-pass").unwrap();

    svc.issue("software_a", MID, 0).unwrap();
    let recs = svc.audit_records().unwrap();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].app, "software_a");
    assert_eq!(recs[0].mid_hash.len(), 64, "机器码应以 SHA-256 哈希存储");

    std::fs::remove_dir_all(&dir).ok();
}
