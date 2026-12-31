//! macOS 平台硬件码采集（零外部依赖，基于 IOKit `ioreg` / `system_profiler`，fail-closed）。
//!
//! - 主板维度：查询 `IOPlatformExpertDevice` 的 `IOPlatformSerialNumber`，
//!   缺失或为占位符时回退 `IOPlatformUUID`；仍缺失则返回错误拒绝激活（fail-closed）。
//! - 磁盘维度：查询 `ioreg -r -c IOBlockStorageDevice` 或 `system_profiler` 中的物理磁盘序列号。

use crate::platform::{build_hardware_code, clean};
use crate::{HwError, RawHardwareCode};
use std::process::Command;

/// 采集 macOS 机器硬件码（fail-closed）。
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn collect() -> Result<RawHardwareCode, HwError> {
    let ioreg_out =
        run_cmd("ioreg", &["-rd1", "-c", "IOPlatformExpertDevice"]).ok_or_else(|| {
            HwError::Collect(
                "failed to query macOS IOPlatformExpertDevice; activation refused (fail-closed)"
                    .into(),
            )
        })?;

    let board = parse_ioreg_property(&ioreg_out, "IOPlatformSerialNumber")
        .or_else(|| parse_ioreg_property(&ioreg_out, "IOPlatformUUID"))
        .ok_or_else(|| {
            HwError::Collect(
                "missing macOS IOPlatformSerialNumber/IOPlatformUUID; activation refused (fail-closed)"
                    .into(),
            )
        })?;

    let disk = collect_disk();
    build_hardware_code(Some(board), disk)
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn collect_disk() -> Option<String> {
    if let Some(out) = run_cmd("ioreg", &["-r", "-c", "AppleNVMeSMARTUserClient"]) {
        if let Some(s) = parse_ioreg_property(&out, "Serial Number") {
            return Some(s);
        }
    }
    if let Some(out) = run_cmd("ioreg", &["-r", "-c", "IOBlockStorageDevice"]) {
        if let Some(s) = parse_ioreg_property(&out, "Serial Number") {
            return Some(s);
        }
    }
    if let Some(out) = run_cmd(
        "system_profiler",
        &["SPNVMeDataType", "SPSerialATADataType"],
    ) {
        if let Some(s) = parse_system_profiler_serial(&out) {
            return Some(s);
        }
    }
    None
}

/// 从 `ioreg` 输出中提取 `"<key>" = "<value>"` 属性并经 `clean()` 归一化。
pub(crate) fn parse_ioreg_property(output: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    for line in output.lines() {
        let Some(pos) = line.find(&needle) else {
            continue;
        };
        let after_key = &line[pos + needle.len()..];
        let Some(eq_pos) = after_key.find('=') else {
            continue;
        };
        let rhs = after_key[eq_pos + 1..].trim();
        // 提取双引号内字符串值
        if let Some(stripped) = rhs.strip_prefix('"') {
            if let Some(end_q) = stripped.find('"') {
                if let Some(cleaned) = clean(&stripped[..end_q]) {
                    return Some(cleaned);
                }
            }
        }
    }
    None
}

/// 从 `system_profiler SPNVMeDataType SPSerialATADataType` 输出中提取首个有效 `Serial Number:`。
pub(crate) fn parse_system_profiler_serial(output: &str) -> Option<String> {
    for line in output.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Serial Number:") {
            if let Some(cleaned) = clean(rest) {
                return Some(cleaned);
            }
        }
    }
    None
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn run_cmd(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ioreg_extracts_serial_and_uuid_fallback() {
        let sample = r#"
+-o J314sAP  <class IOPlatformExpertDevice, id 0x100000110>
  {
    "IOPlatformSerialNumber" = "C02Z1234MD6R"
    "IOPlatformUUID" = "A1B2C3D4-E5F6-7890-ABCD-EF1234567890"
  }
"#;
        assert_eq!(
            parse_ioreg_property(sample, "IOPlatformSerialNumber").as_deref(),
            Some("C02Z1234MD6R")
        );

        let placeholder_serial = r#"
  {
    "IOPlatformSerialNumber" = "System Serial Number"
    "IOPlatformUUID" = "A1B2C3D4-E5F6-7890-ABCD-EF1234567890"
  }
"#;
        assert_eq!(
            parse_ioreg_property(placeholder_serial, "IOPlatformSerialNumber"),
            None
        );
        assert_eq!(
            parse_ioreg_property(placeholder_serial, "IOPlatformUUID").as_deref(),
            Some("A1B2C3D4-E5F6-7890-ABCD-EF1234567890")
        );
    }

    #[test]
    fn parse_system_profiler_extracts_disk_serial() {
        let sp = "\
NVMe:
    APPLE SSD AP0512Z:
      Capacity: 500.28 GB
      Model: APPLE SSD AP0512Z
      Serial Number: 0ba0123456789abc
";
        assert_eq!(
            parse_system_profiler_serial(sp).as_deref(),
            Some("0BA0123456789ABC")
        );
    }
}
