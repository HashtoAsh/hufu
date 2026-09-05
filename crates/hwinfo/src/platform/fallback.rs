//! 非 Windows 平台采集实现（fail-closed）。
//!
//! Linux/macOS 的硬件采集尚未实现（计划 dmidecode / IOKit）。
//! 按 fail-closed 原则：采集不可用时**拒绝激活**（返回错误），
//! 而不是返回全 None 让任意激活码通过（修复评审 SEC-01）。

use crate::HwError;

pub fn collect() -> Result<crate::RawHardwareCode, HwError> {
    Err(HwError::Collect(
        "hardware collection not implemented on this platform; activation refused (fail-closed)"
            .into(),
    ))
}
