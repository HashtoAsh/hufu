//! 审计日志：JSON Lines 追加写，天然防部分覆盖。
//!
//! 安全说明（修复评审 SMELL-09）：激活码是 bearer 凭证，日志不落明文，
//! 仅存 SHA-256（`license_hash`）；需重发时用 `issue --force` 重新签发。
//! `license` 字段仅用于读取 v1.1 之前写入的旧记录（兼容）。

use serde::{Deserialize, Serialize};
use std::path::Path;

/// 一条签发审计记录。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditRecord {
    /// 签发时间（RFC 3339）
    pub ts: String,
    /// 密钥标识（签发所用私钥的 kid）
    pub kid: String,
    /// 应用标识
    pub app: String,
    /// 机器码 SHA-256（不存明文，保护设备隐私）
    pub mid_hash: String,
    /// 过期时间（Unix 秒，0 = 永不过期）
    pub exp: u64,
    /// 激活码 SHA-256（替代明文全文，v1.2 起写入）
    pub license_hash: Option<String>,
    /// 旧版审计遗留的激活码全文（仅读取兼容，新记录不写入）
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub license: Option<String>,
}

/// 追加一条记录（JSON Lines，每行一个 JSON 对象）。
pub fn append(path: &Path, rec: &AuditRecord) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建审计目录失败: {e}"))?;
    }
    let line = serde_json::to_string(rec).map_err(|e| format!("审计序列化失败: {e}"))?;
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("打开审计日志失败: {e}"))?;
    writeln!(f, "{line}").map_err(|e| format!("写入审计日志失败: {e}"))
}

/// 读取全部审计记录（跳过空行）。
pub fn read_all(path: &Path) -> Result<Vec<AuditRecord>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = std::fs::read_to_string(path).map_err(|e| format!("读取审计日志失败: {e}"))?;
    content
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| format!("审计日志行解析失败: {e}")))
        .collect()
}

/// 查找同一 kid + app + 机器码是否已签发过（重复签发提醒）。
pub fn find_existing(
    path: &Path,
    kid: &str,
    app: &str,
    mid_hash: &str,
) -> Result<Option<AuditRecord>, String> {
    Ok(read_all(path)?
        .into_iter()
        .find(|r| r.kid == kid && r.app == app && r.mid_hash == mid_hash))
}
