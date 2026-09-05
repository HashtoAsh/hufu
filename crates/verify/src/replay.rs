//! 重放防护：nonce 池持久化（AES-256-GCM 加密）。

use crate::error::VerifyError;
use crate::state_key::{legacy_state_key, state_key};
use lic_crypto::{decrypt, encrypt};
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::Path;

/// nonce 池最大容量（LRU 淘汰）。
const MAX_NONCES: usize = 1024;

const POOL_FILE: &str = "nonce_pool.bin";

/// nonce 池：`pool` 维护 LRU 顺序（持久化），`seen` 提供 O(1) 查重（修复评审 PERF-02）。
pub struct ReplayGuard {
    pool: VecDeque<String>,
    seen: HashSet<String>,
    dir: std::path::PathBuf,
}

impl ReplayGuard {
    pub fn open(dir: &Path) -> Result<Self, VerifyError> {
        fs::create_dir_all(dir)?;
        let path = dir.join(POOL_FILE);
        let pool = if path.exists() {
            let blob = fs::read(&path)?;
            let plaintext = decrypt_state(&blob)
                .map_err(|_| VerifyError::StateCorrupt("nonce pool decrypt failed".into()))?
                .0;
            let json = String::from_utf8(plaintext)
                .map_err(|_| VerifyError::StateCorrupt("nonce pool invalid utf8".into()))?;
            serde_json::from_str::<VecDeque<String>>(&json)
                .map_err(|_| VerifyError::StateCorrupt("nonce pool invalid json".into()))?
        } else {
            VecDeque::with_capacity(MAX_NONCES)
        };
        let seen = pool.iter().cloned().collect();
        Ok(Self {
            pool,
            seen,
            dir: dir.to_path_buf(),
        })
    }

    /// 检查 nonce 是否已使用（O(1)）；未使用则记录并持久化。
    pub fn check_and_record(&mut self, nonce: &str) -> Result<(), VerifyError> {
        if self.seen.contains(nonce) {
            return Err(VerifyError::ReplayDetected);
        }
        if self.pool.len() >= MAX_NONCES {
            if let Some(oldest) = self.pool.pop_front() {
                self.seen.remove(&oldest);
            }
        }
        self.pool.push_back(nonce.to_string());
        self.seen.insert(nonce.to_string());
        self.persist()?;
        Ok(())
    }

    fn persist(&self) -> Result<(), VerifyError> {
        let json = serde_json::to_string(&self.pool)
            .map_err(|_| VerifyError::StateCorrupt("nonce pool serialize".into()))?;
        let blob = encrypt(&state_key(), json.as_bytes())
            .map_err(|_| VerifyError::StateCorrupt("nonce pool encrypt".into()))?;
        let path = self.dir.join(POOL_FILE);
        fs::write(&path, blob)?;
        Ok(())
    }
}

/// 解密状态数据：优先新密钥，失败回退旧密钥（迁移）。
/// 返回 (明文, 是否经旧密钥迁移)。
fn decrypt_state(blob: &[u8]) -> Result<(Vec<u8>, bool), lic_crypto::DecryptionError> {
    match decrypt(&state_key(), blob) {
        Ok(pt) => Ok((pt, false)),
        Err(_) => {
            let pt = decrypt(&legacy_state_key(), blob)?;
            Ok((pt, true))
        }
    }
}
