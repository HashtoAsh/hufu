#![cfg(test)]

//! 端到端集成测试：生成密钥对 → 签发激活码 → 验证通过 → 篡改检测。

use lic_crypto::Keypair;
use lic_generator_core::{
    generate_keypair, issue_license, load_keyfile, parse_hardware_code, public_key_hex,
    save_keyfile,
};
use lic_hwinfo::HardwareCode;
use lic_license::{decode, encode};
use lic_verify::{PublicKeyRegistry, Verifier};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("lic_e2e_{}_{}", name, rand::random::<u32>()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn full_flow_issues_and_verifies() {
    let state_dir = temp_dir("flow");

    let key = generate_keypair("key_001");
    let pub_hex = public_key_hex(&key.public);

    let mut registry = PublicKeyRegistry::new();
    registry
        .add_bytes("key_001", &hex::decode(&pub_hex).unwrap())
        .unwrap();

    let hw = HardwareCode {
        board: Some("board_hash".into()),
        disk: Some("disk_hash".into()),
    };

    let signed = issue_license(&key.secret, "key_001", "software_a", &hw, 0);
    let license_str = encode(&signed).unwrap();

    let mut verifier = Verifier::new(&state_dir, registry).unwrap();
    let result = verifier.verify(&license_str, Some(&hw));
    assert!(result.is_ok(), "应为验证通过: {:?}", result.err());

    std::fs::remove_dir_all(&state_dir).ok();
}

#[test]
fn repeated_verification_is_idempotent() {
    // FUN-01 回归：同一激活码重复验证通过（每次启动验证场景）
    let state_dir = temp_dir("idem");
    let key = generate_keypair("key_001");
    let mut registry = PublicKeyRegistry::new();
    registry.add("key_001", key.public);

    let hw = HardwareCode {
        board: Some("board_hash".into()),
        disk: Some("disk_hash".into()),
    };
    let signed = issue_license(&key.secret, "key_001", "software_a", &hw, 0);
    let license_str = encode(&signed).unwrap();

    let mut verifier = Verifier::new(&state_dir, registry).unwrap();
    assert!(verifier.verify(&license_str, Some(&hw)).is_ok());
    let second = verifier.verify(&license_str, Some(&hw));
    assert!(second.is_ok(), "重复验证应通过: {:?}", second.err());

    std::fs::remove_dir_all(&state_dir).ok();
}

#[test]
fn tampered_license_rejected() {
    let state_dir = temp_dir("tamper");
    let key = generate_keypair("key_002");
    let mut registry = PublicKeyRegistry::new();
    registry.add("key_002", key.public);

    let hw = HardwareCode {
        board: Some("b".into()),
        disk: Some("d".into()),
    };
    let signed = issue_license(&key.secret, "key_002", "app_x", &hw, 0);
    let mut license_str = encode(&signed).unwrap();

    let last = license_str.pop().unwrap();
    license_str.push(if last == 'A' { 'B' } else { 'A' });

    let mut verifier = Verifier::new(&state_dir, registry).unwrap();
    let result = verifier.verify(&license_str, Some(&hw));
    assert!(result.is_err(), "篡改后应拒绝");
    assert_ne!(
        result.unwrap_err(),
        lic_verify::VerifyError::MachineMismatch
    );

    std::fs::remove_dir_all(&state_dir).ok();
}

#[test]
fn keyfile_roundtrip_preserves_kid_and_key() {
    let dir = temp_dir("keyfile");
    let key = generate_keypair("key_003");
    let path = dir.join("key_003.lickey");

    let blob = save_keyfile("key_003", &key.secret, b"strong-pass").unwrap();
    std::fs::write(&path, &blob).unwrap();

    let loaded = std::fs::read(&path).unwrap();
    let (kid, secret) = load_keyfile(&loaded, b"strong-pass").unwrap();
    assert_eq!(kid, "key_003");
    assert_eq!(secret.to_bytes(), key.secret.to_bytes());

    assert!(load_keyfile(&loaded, b"wrong-pass").is_err());

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn cross_crate_encode_decode_stable() {
    let kp = Keypair::generate();
    let hw = HardwareCode {
        board: Some("b".into()),
        disk: None,
    };
    let signed = issue_license(&kp.secret, "k", "app", &hw, 0);
    let encoded = encode(&signed).unwrap();
    let decoded = decode(&encoded).unwrap();
    assert_eq!(signed, decoded);
}

// ---------------------------------------------------------------------------
// 模糊测试（轻量实现，替代 cargo-fuzz/libFuzzer 的崩溃检测）
// 确定性 PRNG 生成畸形输入，喂给各解析路径，断言绝不 panic。
// ---------------------------------------------------------------------------

/// xorshift64 PRNG：确定性、可复现（替代 libFuzzer 的随机变异）。
struct FuzzRng(u64);

impl FuzzRng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn fill(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            *b = (self.next() & 0xff) as u8;
        }
    }

    /// 从给定字符集生成随机字符。
    fn charset(&mut self, set: &[u8]) -> u8 {
        set[(self.next() as usize) % set.len()]
    }
}

const BASE64_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_=+/";
const HW_CHARS: &[u8] = b"0123456789abcdefABCDEF:;,\\\\/ \t\n";

fn random_str(rng: &mut FuzzRng, charset: &[u8], max_len: usize) -> String {
    let len = (rng.next() % (max_len as u64 + 1)) as usize;
    (0..len).map(|_| rng.charset(charset) as char).collect()
}

/// 模糊：激活码解码路径，不应崩溃（无论 Ok 或 Err）。
#[test]
fn fuzz_decode_no_panic() {
    let mut rng = FuzzRng(0xdead_beef_1234_5678);
    for _ in 0..20_000 {
        let s = random_str(&mut rng, BASE64_CHARS, 300);
        let _ = decode(&s);
    }
    // 全随机字节（含非法 UTF-8 边界）
    let mut rng = FuzzRng(0xfeed_face_0000_0001);
    for _ in 0..20_000 {
        let len = (rng.next() % 300) as usize;
        let mut buf = vec![0u8; len];
        rng.fill(&mut buf);
        let s = String::from_utf8_lossy(&buf);
        let _ = decode(&s);
    }
}

/// 模糊：硬件码解析路径，不应崩溃。
#[test]
fn fuzz_hardware_code_no_panic() {
    let mut rng = FuzzRng(0xcafe_babe_0102_0304);
    for _ in 0..20_000 {
        let s = random_str(&mut rng, HW_CHARS, 150);
        let _ = parse_hardware_code(&s);
        let _ = HardwareCode::from_compact(&s);
    }
}

/// 模糊：完整验证路径（解码→验签→时间→硬件→重放），随机输入不应崩溃。
#[test]
fn fuzz_verify_no_panic() {
    let state_dir = temp_dir("fuzz");
    let kp = Keypair::generate();
    let mut registry = PublicKeyRegistry::new();
    registry.add("key_001", kp.public);
    let mut verifier = Verifier::new(&state_dir, registry).unwrap();
    let hw = HardwareCode {
        board: Some("board".into()),
        disk: Some("disk".into()),
    };

    let mut rng = FuzzRng(0x1234_5678_9abc_def0);
    for _ in 0..20_000 {
        let s = random_str(&mut rng, BASE64_CHARS, 400);
        let _ = verifier.verify(&s, Some(&hw));
    }

    // 部分合法前缀 + 随机后缀（变异输入）
    let mut rng = FuzzRng(0x0bad_c0de_1111_2222);
    let kp2 = Keypair::generate();
    let signed = issue_license(&kp2.secret, "key_001", "app", &hw, 0);
    let valid = encode(&signed).unwrap();
    let valid_bytes = valid.as_bytes();
    for _ in 0..10_000 {
        let cut = (rng.next() % (valid_bytes.len() as u64 + 1)) as usize;
        let mut mutated = valid_bytes[..cut].to_vec();
        // 兼容 MSRV 1.74（is_multiple_of 于 1.87 稳定）
        #[allow(clippy::manual_is_multiple_of)]
        if rng.next() % 3 == 0 {
            mutated.push(rng.charset(BASE64_CHARS));
        }
        let s = String::from_utf8_lossy(&mutated).into_owned();
        let _ = verifier.verify(&s, Some(&hw));
    }

    std::fs::remove_dir_all(&state_dir).ok();
}
