//! 母端集中式签发核心库。
//!
//! 覆盖《母端改造清单》A/B/C/D/E/F 类改造项：
//! - A 密钥与口令：正式存储目录、口令不硬编码（环境变量/参数）
//! - B 私钥生命周期：启动加载一次、驻留内存、口令 Zeroizing 保护
//! - C 业务输入：app/machine_code/exp 全由调用方提供并校验
//! - D 签发与审计：签发记录 JSONL 持久化、重复签发拦截
//! - E 错误处理：业务错误码映射、不泄露内部细节
//! - F 并发：`Mutex` 保护内存私钥

pub mod audit;

use std::path::PathBuf;
use std::sync::Mutex;

use lic_crypto::{PublicKey, SecretKey};
use lic_generator_core::{
    generate_keypair, issue_license as do_issue, load_keyfile, parse_hardware_code, public_key_hex,
    save_keyfile, KeyStoreError,
};
use lic_license::{encode, EncodeError, SignedLicense};
use lic_verify::{PublicKeyRegistry, Verifier, VerifyError};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use audit::{append, find_existing, read_all, AuditRecord};

/// 母端配置。
#[derive(Debug, Clone)]
pub struct MasterConfig {
    /// 私钥文件目录（正式部署建议受控目录，如 `%PROGRAMDATA%\myapp\keys`）
    pub keys_dir: PathBuf,
    /// 审计日志路径（JSONL 追加写）
    pub audit_path: PathBuf,
    /// 默认密钥标识
    pub kid: String,
}

/// 已解锁的密钥（驻留内存，Drop 时由 SecretKey 自动清零）。
pub struct LoadedKey {
    pub kid: String,
    pub secret: SecretKey,
    pub public: PublicKey,
}

/// 母端服务。
pub struct MasterService {
    config: MasterConfig,
    key: Mutex<Option<LoadedKey>>,
}

/// 签发结果。
#[derive(Debug)]
pub struct IssuedLicense {
    pub kid: String,
    pub license: String,
}

/// 母端业务错误。
#[derive(Debug)]
pub enum MasterError {
    /// 未解锁私钥
    NotUnlocked,
    /// 输入不合法（用户可读消息）
    InvalidInput(String),
    /// 同一 app + 机器码已签发过
    Duplicate(String),
    /// 密钥库错误
    KeyStore(KeyStoreError),
    /// 编码错误
    Encode(EncodeError),
    /// 验证错误
    Verify(VerifyError),
    /// IO 错误
    Io(std::io::Error),
    /// 审计错误
    Audit(String),
}

impl std::fmt::Display for MasterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MasterError::NotUnlocked => write!(f, "私钥未解锁，请先执行 unlock"),
            MasterError::InvalidInput(msg) => write!(f, "{msg}"),
            MasterError::Duplicate(mid_hash) => {
                write!(
                    f,
                    "该机器码已签发过激活码（mid_hash={mid_hash:?}）；确需重发请使用 --force"
                )
            }
            MasterError::KeyStore(e) => write!(f, "密钥错误: {e}"),
            MasterError::Encode(e) => write!(f, "激活码编码错误: {e}"),
            MasterError::Verify(e) => write!(f, "验证失败: {e}"),
            MasterError::Io(e) => write!(f, "IO 错误: {e}"),
            MasterError::Audit(msg) => write!(f, "审计错误: {msg}"),
        }
    }
}

impl std::error::Error for MasterError {}

impl From<KeyStoreError> for MasterError {
    fn from(e: KeyStoreError) -> Self {
        MasterError::KeyStore(e)
    }
}

impl MasterService {
    pub fn new(config: MasterConfig) -> Self {
        MasterService {
            config,
            key: Mutex::new(None),
        }
    }

    pub fn config(&self) -> &MasterConfig {
        &self.config
    }

    pub fn is_unlocked(&self) -> bool {
        self.key.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }

    /// 初始化密钥对并加密落盘（一次性操作）。返回公钥 hex。
    ///
    /// 完成后密钥即驻留内存，可立即签发。
    pub fn init_keys(&self, password: &str) -> Result<String, MasterError> {
        if password.is_empty() {
            return Err(MasterError::InvalidInput("私钥口令不能为空".into()));
        }
        let kid = &self.config.kid;
        lic_generator_core::validate_kid(kid)?;
        let gen = generate_keypair(kid);
        let blob = save_keyfile(kid, &gen.secret, password.as_bytes())?;
        let path = self.config.keys_dir.join(format!("{kid}.lickey"));
        std::fs::create_dir_all(&self.config.keys_dir).map_err(MasterError::Io)?;
        std::fs::write(&path, blob).map_err(MasterError::Io)?;

        let public_hex = public_key_hex(&gen.public);
        *self.key.lock().unwrap_or_else(|e| e.into_inner()) = Some(LoadedKey {
            kid: kid.clone(),
            secret: gen.secret,
            public: gen.public,
        });
        Ok(public_hex)
    }

    /// 口令解锁私钥并驻留内存（进程启动时调用一次）。
    ///
    /// 口令通过 `Zeroizing` 保护，用完即清。
    pub fn unlock(&self, password: &str) -> Result<(), MasterError> {
        let pass = Zeroizing::new(password.to_string());
        lic_generator_core::validate_kid(&self.config.kid)?;
        let path = self
            .config
            .keys_dir
            .join(format!("{}.lickey", self.config.kid));
        let blob = std::fs::read(&path).map_err(MasterError::Io)?;
        let (kid, secret) = load_keyfile(&blob, pass.as_bytes())?;
        let public = secret.public();
        *self.key.lock().unwrap_or_else(|e| e.into_inner()) = Some(LoadedKey {
            kid,
            secret,
            public,
        });
        Ok(())
    }

    /// 集中签发激活码。
    ///
    /// - `machine_code`：客户端提交的紧凑硬件码 `board_hash:disk_hash`
    /// - `exp`：过期时间 Unix 秒，`0` = 永不过期
    /// - `allow_dup`：允许跳过「同 kid+app+机器码」重复签发拦截
    ///   （`--force` 重发场景；审计只存激活码指纹，无法据此重发原文，需重新签发）
    ///
    /// 校验 → 查重 → 签发 → 写审计（审计不落激活码明文，修复评审 SMELL-09）。
    pub fn issue(
        &self,
        app: &str,
        machine_code: &str,
        exp: u64,
        allow_dup: bool,
    ) -> Result<IssuedLicense, MasterError> {
        let guard = self.key.lock().unwrap_or_else(|e| e.into_inner());
        let loaded = guard.as_ref().ok_or(MasterError::NotUnlocked)?;

        let app = app.trim();
        let mid = machine_code.trim();
        if app.is_empty() || mid.is_empty() {
            return Err(MasterError::InvalidInput(
                "app 与 machine_code 不能为空".into(),
            ));
        }
        // 解析并校验机器码格式（非法字符/长度 → 明确错误）
        let hw = parse_hardware_code(mid).map_err(|_| {
            MasterError::InvalidInput(
                "机器码格式不正确（应为 board_hash:disk_hash，各 32 位 hex）".into(),
            )
        })?;
        // fail-closed（修复评审 SEC-01）：主板维度缺失的机器码直接拒绝签发，
        // 否则签出的激活码在客户端永远无法通过验证
        if hw.board.is_none() {
            return Err(MasterError::InvalidInput(
                "机器码缺少主板维度（board_hash 不能为空）".into(),
            ));
        }

        // 重复签发拦截（同一 kid + app + 机器码）；--force 时跳过（重发场景）
        let mid_hash = hash_mid(mid);
        if !allow_dup {
            if let Some(dup) = find_existing(&self.config.audit_path, &loaded.kid, app, &mid_hash)
                .map_err(MasterError::Audit)?
            {
                return Err(MasterError::Duplicate(dup.mid_hash));
            }
        }

        let signed = do_issue(&loaded.secret, &loaded.kid, app, &hw, exp);
        let license = encode(&signed).map_err(MasterError::Encode)?;

        let rec = AuditRecord {
            ts: chrono::Local::now().to_rfc3339(),
            kid: loaded.kid.clone(),
            app: app.to_string(),
            mid_hash,
            exp,
            license_hash: Some(hash_license(&license)),
            license: None,
        };
        append(&self.config.audit_path, &rec).map_err(MasterError::Audit)?;

        Ok(IssuedLicense {
            kid: loaded.kid.clone(),
            license,
        })
    }

    /// 本地自检验证（客户端侧为 `VerifyLicense`，此处供母端签发后立即校验）。
    pub fn verify(&self, license: &str, machine_code: &str) -> Result<SignedLicense, MasterError> {
        let guard = self.key.lock().unwrap_or_else(|e| e.into_inner());
        let loaded = guard.as_ref().ok_or(MasterError::NotUnlocked)?;

        let hw = parse_hardware_code(machine_code.trim())
            .map_err(|_| MasterError::InvalidInput("机器码格式不正确".into()))?;

        let mut registry = PublicKeyRegistry::new();
        registry.add(loaded.kid.clone(), loaded.public);

        // verify 幂等（修复评审 FUN-01 后不消费 nonce），但状态目录必须按实例隔离：
        // 原先固定用 %TEMP%\license_master_verify，多个 MasterService（含并行测试、
        // 多进程）会同时读写同一 state.bin 互相覆盖，表现为 StateCorrupt("state decrypt failed")。
        // 改为随 keys_dir 隔离，实例之间天然不共享。
        let state_dir = self.config.keys_dir.join("verify_state");
        let mut verifier = Verifier::new(&state_dir, registry).map_err(MasterError::Verify)?;
        verifier
            .verify(license, Some(&hw))
            .map_err(MasterError::Verify)
    }

    /// 查看全部签发审计记录。
    pub fn audit_records(&self) -> Result<Vec<AuditRecord>, MasterError> {
        read_all(&self.config.audit_path).map_err(MasterError::Audit)
    }
}

/// 机器码哈希（审计用，不存明文）。
pub fn hash_mid(mid: &str) -> String {
    sha256_hex(mid.as_bytes())
}

/// 激活码哈希（审计用，不存明文全文——激活码为 bearer 凭证，修复评审 SMELL-09）。
pub fn hash_license(license: &str) -> String {
    sha256_hex(license.as_bytes())
}

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex::encode(h.finalize())
}
