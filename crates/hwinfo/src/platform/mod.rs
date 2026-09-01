//! 平台相关采集实现。

use crate::{HwError, RawHardwareCode};

#[cfg(windows)]
mod windows_impl;

#[cfg(windows)]
pub use windows_impl::collect;

#[cfg(not(windows))]
mod fallback;

#[cfg(not(windows))]
pub use fallback::collect;

/// 将 WMI 查询得到的字符串归一化：去空白、转大写；空串返回 None。
pub(crate) fn clean(s: &str) -> Option<String> {
    let t = s.trim().to_uppercase();
    if t.is_empty() || t == "NONE" || t == "NULL" || t == "TO BE FILLED BY O.E.M." {
        None
    } else {
        Some(t)
    }
}

/// 采集并归一化为 RawHardwareCode（各维度已 SHA-256 前 16 字节）。
pub(crate) fn build_hardware_code(
    board: Option<String>,
    disk: Option<String>,
) -> Result<RawHardwareCode, HwError> {
    let norm = |o: Option<String>| {
        o.and_then(|s| clean(&s))
            .map(|s| RawHardwareCode::normalize_field(&s))
    };
    Ok(RawHardwareCode {
        board: norm(board),
        disk: norm(disk),
    })
}
