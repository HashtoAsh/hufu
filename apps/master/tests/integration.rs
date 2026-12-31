//! 母端核心库集成测试：密钥初始化 → 解锁 → 签发 → 验证 → 查重拦截。

use std::path::{Path, PathBuf};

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

fn service(dir: &Path) -> MasterService {
    MasterService::new(MasterConfig {
        keys_dir: dir.to_path_buf(),
        audit_path: dir.join("audit.jsonl"),
        kid: "key_001".into(),
    })
}

const MID: &str = "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6:e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2";

#[test]
fn init_issue_verify_full_flow() {
    let dir = temp_dir("flow");
    let svc = service(&dir);

    // 初始化密钥（一次性），返回公钥 hex
    let pub_hex = svc.init_keys("master-pass").unwrap();
    assert_eq!(pub_hex.len(), 64, "公钥应为 64 字符 hex");

    // 签发
    let issued = svc.issue("software_a", MID, 0, false).unwrap();
    assert!(issued.license.starts_with("eyJ"), "激活码应为 Base64 编码");

    // 本地自检验证通过
    let verified = svc.verify(&issued.license, MID).unwrap();
    assert_eq!(verified.license.app, "software_a");

    // 重复签发应被拦截
    let dup = svc.issue("software_a", MID, 0, false).unwrap_err();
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
    let issued = svc.issue("software_b", MID, 0, false).unwrap();
    let verified = svc.verify(&issued.license, MID).unwrap();
    assert_eq!(verified.license.app, "software_b");

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn bad_machine_code_rejected() {
    let dir = temp_dir("badmid");
    let svc = service(&dir);
    svc.init_keys("master-pass").unwrap();

    // FUN-04 回归：非 32 位 hex 的维度一律拒绝（含非 hex 字符、长度不符）
    for mid in [
        "这不是机器码!!",
        "zz:zz",
        "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6:zz",
        "1234:5678",
    ] {
        let err = svc.issue("software_a", mid, 0, false).unwrap_err();
        assert!(
            matches!(err, MasterError::InvalidInput(_)),
            "非法机器码 {mid:?} 应返回 InvalidInput: {err}"
        );
    }

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn missing_board_dimension_rejected() {
    // SEC-01 回归：主板维度为空的机器码拒绝签发（fail-closed），
    // 否则签出的激活码在客户端永远无法通过验证
    let dir = temp_dir("noboard");
    let svc = service(&dir);
    svc.init_keys("master-pass").unwrap();

    // 主板维度缺失 → 拒绝（注意磁盘哈希使用合法的 32 位 hex，确保命中主板维度非空拦截）
    for mid in [":", ":e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2"] {
        let err = svc.issue("software_a", mid, 0, false).unwrap_err();
        assert!(
            matches!(err, MasterError::InvalidInput(_)),
            "主板维度缺失的机器码 {mid:?} 应拒绝签发: {err}"
        );
    }

    // 磁盘维度缺失但主板存在 → 允许（磁盘可升级/缺失，主板命中即达阈值）
    let issued = svc
        .issue("software_b", "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6:", 0, false)
        .unwrap();
    assert!(issued.license.starts_with("eyJ"));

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
    let err = svc2.issue("software_a", MID, 0, false).unwrap_err();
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

    svc.issue("software_a", MID, 0, false).unwrap();
    let recs = svc.audit_records().unwrap();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].kid, "key_001");
    assert_eq!(recs[0].app, "software_a");
    assert_eq!(recs[0].mid_hash.len(), 64, "机器码应以 SHA-256 哈希存储");
    // SMELL-09：新记录不落激活码明文，仅存指纹
    assert_eq!(recs[0].license, None, "新审计不应存激活码明文");
    assert!(
        recs[0]
            .license_hash
            .as_deref()
            .is_some_and(|h| h.len() == 64),
        "激活码应以 SHA-256 哈希存储"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn force_skips_duplicate_guard() {
    // SMELL-09 配套：激活码丢失后可用 --force 重发（生成新激活码）
    let dir = temp_dir("force");
    let svc = service(&dir);
    svc.init_keys("master-pass").unwrap();

    let first = svc.issue("software_a", MID, 0, false).unwrap();
    assert!(first.license.starts_with("eyJ"));

    // 未 force：拦截
    let dup = svc.issue("software_a", MID, 0, false).unwrap_err();
    assert!(matches!(dup, MasterError::Duplicate(_)));

    // force：放行并生成新码
    let reissued = svc.issue("software_a", MID, 0, true).unwrap();
    assert_ne!(reissued.license, first.license, "重发应生成不同激活码");

    let recs = svc.audit_records().unwrap();
    assert_eq!(recs.len(), 2);

    std::fs::remove_dir_all(&dir).ok();
}
