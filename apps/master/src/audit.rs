//! 审计日志：JSON Lines 追加写，天然防部分覆盖。

use serde::{Deserialize, Serialize};
use std::path::Path;

/// 一条签发审计记录。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditRecord {
    /// 签发时间（RFC 3339）
    pub ts: String,
    /// 应用标识
    pub app: String,
    /// 机器码 SHA-256（不存明文，保护设备隐私）
    pub mid_hash: String,
    /// 过期时间（Unix 秒，0 = 永不过期）
    pub exp: u64,
    /// 激活码全文（便于售后核对）
    pub license: String,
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

/// 查找同一 app + 机器码是否已签发过（重复签发提醒）。
pub fn find_existing(
    path: &Path,
    app: &str,
    mid_hash: &str,
) -> Result<Option<AuditRecord>, String> {
    Ok(read_all(path)?
        .into_iter()
        .find(|r| r.app == app && r.mid_hash == mid_hash))
}
