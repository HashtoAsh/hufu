//! 平台相关采集实现。

use crate::{HwError, RawHardwareCode};

#[cfg(windows)]
mod windows_impl;

#[cfg(windows)]
pub use windows_impl::collect;

#[cfg(any(target_os = "linux", test))]
mod linux_impl;

#[cfg(target_os = "linux")]
pub use linux_impl::collect;

#[cfg(any(target_os = "macos", test))]
mod macos_impl;

#[cfg(target_os = "macos")]
pub use macos_impl::collect;

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod fallback;

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub use fallback::collect;

/// 将采集到的硬件标识字符串归一化：去空白、转大写；空串或已知 OEM/SMBIOS 占位串返回 `None`。
pub(crate) fn clean(s: &str) -> Option<String> {
    let t = s.trim().to_uppercase();
    if t.is_empty() {
        return None;
    }
    const PLACEHOLDERS: &[&str] = &[
        "NONE",
        "NULL",
        "N/A",
        "NA",
        "UNKNOWN",
        "DEFAULT STRING",
        "NOT SPECIFIED",
        "NOT APPLICABLE",
        "TO BE FILLED BY O.E.M.",
        "TO BE FILLED BY OEM",
        "SYSTEM SERIAL NUMBER",
        "BASE BOARD SERIAL NUMBER",
        "CHASSIS SERIAL NUMBER",
        "OEM",
        "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF",
        "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
    ];
    if PLACEHOLDERS.contains(&t.as_str()) {
        return None;
    }
    // 全 0（如 "0"、"00000000"、"00000000-0000-0000-0000-000000000000"）均视为未初始化占位值
    if t.bytes().all(|b| b == b'0' || b == b'-') {
        return None;
    }
    Some(t)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_rejects_oem_placeholders_and_preserves_real_serials() {
        for bad in [
            "",
            "   ",
            "None",
            "NULL",
            "To Be Filled By O.E.M.",
            "Default string",
            "System Serial Number",
            "Not Specified",
            "0",
            "00000000",
            "00000000-0000-0000-0000-000000000000",
            "ffffffff-ffff-ffff-ffff-ffffffffffff",
        ] {
            assert_eq!(clean(bad), None, "placeholder should be filtered: {bad:?}");
        }

        assert_eq!(clean("  PF2ABC99 "), Some("PF2ABC99".into()));
        assert_eq!(clean("f00d1234"), Some("F00D1234".into()));
    }
}
