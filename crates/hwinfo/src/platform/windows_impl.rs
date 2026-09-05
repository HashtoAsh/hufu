//! Windows 平台硬件码采集（WMI）。
//!
//! 仅采集主板与磁盘两个维度。主板与 CPU 物理绑定，作为主维度；
//! 网卡在离线验证场景下无意义，不采集。
//!
//! 主板序列号缺失或为 OEM 占位串（如 "To Be Filled By O.E.M."）时，
//! 回退采集 SMBIOS 系统 UUID（Win32_ComputerSystemProduct.UUID）作为主板维度，
//! 避免商品化主板大量使用占位串导致机器绑定失效（修复评审 SEC-01）。

use crate::platform::build_hardware_code;
use crate::HwError;
use serde::Deserialize;
use wmi::{COMLibrary, WMIConnection, WMIError};

/// RPC_E_CHANGED_MODE: COM 已由宿主以不同线程模型初始化。
const RPC_E_CHANGED_MODE: i32 = 0x80010106u32 as i32;
/// RPC_E_TOO_LATE: 安全已初始化，COM 仍可用。
const RPC_E_TOO_LATE: i32 = 0x8001011Du32 as i32;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
struct Win32BaseBoard {
    serial_number: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
struct Win32ComputerSystemProduct {
    uuid: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
struct Win32DiskDrive {
    serial_number: Option<String>,
}

/// 采集当前机器硬件码。
pub fn collect() -> Result<crate::RawHardwareCode, HwError> {
    // COM 初始化：若宿主已以不同线程模型初始化（如 PowerShell STA / .NET [STAThread]），
    // CoInitializeEx 会返回 RPC_E_CHANGED_MODE，此时复用宿主已有的 COM 环境。
    let com = match COMLibrary::new() {
        Ok(c) => c,
        Err(WMIError::HResultError { hres })
            if hres == RPC_E_CHANGED_MODE || hres == RPC_E_TOO_LATE =>
        {
            // 安全性：宿主线程已初始化 COM，调用期间不会被反初始化。
            unsafe { COMLibrary::assume_initialized() }
        }
        Err(e) => return Err(HwError::Collect(format!("COM init: {e}"))),
    };
    let wmi = WMIConnection::new(com).map_err(|e| HwError::Collect(format!("WMI connect: {e}")))?;

    let board_serial =
        query_first::<Win32BaseBoard>(&wmi, "SELECT SerialNumber FROM Win32_BaseBoard")
            .map_err(|e| HwError::Collect(format!("Board: {e}")))?
            .and_then(|b| b.serial_number);

    // 主板序列号无效（缺失/占位串）时回退到 SMBIOS 系统 UUID（fail-closed 前提下的绑定维度）
    let board = match board_serial.as_deref().and_then(crate::platform::clean) {
        Some(valid) => Some(valid),
        None => query_first::<Win32ComputerSystemProduct>(
            &wmi,
            "SELECT UUID FROM Win32_ComputerSystemProduct",
        )
        .map_err(|e| HwError::Collect(format!("SystemUUID: {e}")))?
        .and_then(|p| p.uuid),
    };

    let disk = query_first::<Win32DiskDrive>(&wmi, "SELECT SerialNumber FROM Win32_DiskDrive")
        .map_err(|e| HwError::Collect(format!("Disk: {e}")))?
        .and_then(|d| d.serial_number);

    build_hardware_code(board, disk)
}

fn query_first<T: for<'de> serde::Deserialize<'de>>(
    wmi: &WMIConnection,
    query: &str,
) -> Result<Option<T>, wmi::WMIError> {
    let results: Vec<T> = wmi.raw_query(query)?;
    Ok(results.into_iter().next())
}
