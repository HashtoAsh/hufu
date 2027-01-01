# 更新日志

> **English**: [changelog.en.md](changelog.en.md)

本文件记录项目的所有重要变更，格式遵循 [Keep a Changelog](https://keepachangelog.com/)。

## [未发布]

### 安全
- **修复可信公钥可被运行时环境变量架空（高危）**：`crates/ffi/src/globals.rs` 原先在生产构建也用 `LicenseConfig::from_env()`，而 `LIC_VERIFY_KEYS`（运行时）优先级高于 `LIC_EMBED_PUBLIC_KEYS`（编译期内嵌）。攻击者用**同名 kid** 注入自己的公钥即可自签激活码——已实测复现并封堵：FFI 在 release 构建下强制使用 `from_embedded_only()`，`LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` 在 release 下被编译剔除（仅 debug 构建保留开发便利）
- **修复 `VerifyLicenseFile` 堆缓冲区越界读取（高危 UB）**：`crates/ffi/src/lib.rs` 原先将无 `\0` 结尾的 Rust `String::as_ptr()` 直接传给期望 C 字符串的 `VerifyLicense`（`CStr::from_ptr` 越界扫描堆内存），可能导致合法文件随机验签失败或段错误；现改为直接走安全 Rust `&str` 验证路径
- **修复 FFI `with_verifier` 多线程并发取放竞态（高危）**：`globals.rs` 原先在验证期间 `guard.take()` 将全局单例置为 `None` 并释放锁，导致并发线程重复初始化新 `Verifier`、同一激活码并发调用 `ActivateLicense` 可多次通过（绕过一次性重放保护）并互相覆盖 `state.bin`；现改为在锁外采集硬件码、锁内严格串行化验签与状态推进，并增加 8 线程并发激活回归测试
- **修复小步渐进式系统时钟回拨绕过（中危）**：`StateManager::advance` 原先无条件将 `last_verified` 覆盖为当前时间 `now`，攻击者可每次回拨小于容差（如每次回拨 4 天）逐步将水位线拉回过去以无限延续过期激活码；现改为维护单调时间高水位线 `max(last_verified, now)`，并在每次校验/推进时核对磁盘 `monotonic_counter` 拦截旧 `state.bin` 快照回滚
- **加固私钥加解密内存清零与 `kid` 校验**：`lic-generator-core` 使用 `Zeroizing` 托管派生密钥与明文私钥缓冲，覆盖所有错误提前返回路径；`validate_kid` 拒绝空值、首尾空白、`=` / `;` / 空白、控制字符，以及 `.` 开头、`..`、`/`、`\`、`:`（封堵路径穿越），`MasterService::unlock` 读取 `.lickey` 前补齐 `validate_kid` 校验
- **审计收尾安全加固**：运行时 `LIC_VERIFY_IAT_SKEW_SECS` / `LIC_VERIFY_ROLLBACK_TOLERANCE_SECS` 封顶 30 天（防止 `u64::MAX` 关闭时间/回拨校验）；状态文件 `atomic_write` 补齐 `sync_all()`、失败清理 `.tmp` 且移除非原子 `std::fs::write` 回退；编译期 `LIC_STATE_SEED` 断言新增逐字节 ASCII hex 校验；macOS `IOPlatformUUID` 过滤全 `0` / 全 `F` 占位串；`GetLastErrorMsg` 改为 `c_int::try_from` 安全转换

### 变更
- **安全边界一律编译期内嵌**：`LIC_EMBED_PUBLIC_KEYS`（公钥）、`LIC_EMBED_APP_ID`（产品标识，新增）、`LIC_STATE_SEED`（状态种子）在 release 下只取编译期值；运维项（`LIC_VERIFY_STATE_DIR`、时间容差）仍可运行时配置
- 产品标识变量由运行时 `LIC_VERIFY_APP_ID` 改为编译期内嵌 **`LIC_EMBED_APP_ID`**（运行时同名变量仅 debug 生效）
- `LicenseConfig::from_env()` 语义调整：release 下与 `from_embedded_only()` 完全一致；debug 下才允许运行时覆盖公钥与产品标识
- Windows 磁盘采集按 `DeviceID` 稳定排序并优先选择非 USB 固定物理磁盘，扩展 SMBIOS/OEM 占位符过滤列表（如 `"Default string"`、全 0 / 全 F UUID），防止插入 U 盘引发硬件码抖动或占位串撞码
- **许可协议切换为 `MITNC-1.1`（`LicenseRef-MITNC-1.1` · MIT + No Capture / No Claude）**：本项目无偿开放使用，但排除实施不对称研究限制或 VIP 门槛的实体；10 个 `Cargo.toml` 切换为 `license-file = "LICENSE"`，并同步更新 `README.md`、`README.en.md`、`docs/contributing*.md`、`docs/third-party-licenses*.md` 与 `deny.toml`
- GitHub 仓库（`https://github.com/HashtoAsh/hufu`）已正式设为公开（`PUBLIC`）
- 状态密钥派生结果在进程内通过 `OnceLock` 缓存，避免每次验证重复读取注册表

### 新增
- **跨平台零依赖硬件码采集（Linux & macOS，fail-closed）**：补齐 Linux（`/sys/class/dmi/id` / `dmidecode` / `/etc/machine-id` + `/sys/block` / `lsblk`）与 macOS（IOKit `ioreg` `IOPlatformExpertDevice` + `IOBlockStorageDevice` / `system_profiler`）硬件采集及 `state_key` macOS `IOPlatformUUID` 派生
- 安全与并发回归测试：`embedded_only_ignores_runtime_env`、`operational_env_still_honoured`、`app_id_none_skips_check`、`stepwise_clock_rollback_blocked`、`state_file_counter_rollback_detected`、`verify_license_file_and_error_codes_end_to_end`、`concurrent_activate_allows_exactly_one_winner`
- `LIC_EMBED_APP_ID` 编译期内嵌变量：内嵌后强制比对激活码载荷的 `app` 字段，不匹配返回 `app mismatch`；未设置则不校验（向后兼容）
- Tauri 生成器一键复制 `kid=hex` 编译期内嵌配置按钮

### 修复
- **修复产品标识校验未生效**：v1.2.0 引入了 `LicenseConfig.app_id` 与校验逻辑，但配置加载未读取对应变量，`app_id` 恒为 `None`；现已接通 `LIC_EMBED_APP_ID`
- **修复 Tauri 生成器标签页切换空白 Bug 与剪贴板适配**：`apps/generator/dist/index.html` 的「签发激活码」「验证测试」页带有 `hidden` 属性，而 `main.js` 仅切换 `.active` 类未移除 `hidden`，导致切换标签页完全空白；同时适配 Tauri v2 `window.__TAURI__.clipboardManager`，并在生成器后端补齐主板维度非空（fail-closed）与过去过期时间拦截
- **修复 `examples/rust-master` 运行时报错**：修正示例中 33 位磁盘 hex 拼写错误为合法 32 位 hex
- **修复 `examples/python` 64 位指针截断风险与多语言示例 CLI 支持**：补全 Python `ctypes` `argtypes`/`restype` 声明，修复 Wiki 中 Go `syscall.UTF16PtrFromString` 编码错误与无符号长度判负越界问题，并为 Python / Node.js / C# / Go / Java 示例统一支持命令行参数非交互验证
- **修复 FFI 错误码映射与跨 ABI 异常保护**：移除脆弱的字符串包含匹配（`err_to_code_from_str`）与死代码告警，改为强类型匹配 `VerifyError` 并对全部 `extern "C"` 导出函数增加 `catch_unwind`
- **修复母端 CLI 过期参数互斥校验与 `verify` 状态目录竞态**：`--exp` / `--days` / `--never` 强制互斥并拒绝 `--days 0`；验证状态目录随 `keys_dir` 按实例隔离；统一 `apps/master` 与 `apps/generator` 版本号为 `1.2.1`
- **修复 `lic-ffi` 测试缺失依赖与 CI 覆盖**：移除测试中未声明的 `rand` 依赖改用标准库生成唯一临时目录；`.gitee/workflows/ci.yml` 的 `clippy` 补全 `lic-e2e-tests`

### 文档
- 补齐英文版技术设计文档缺失的第 10 节「Configuration Management」，修正中英双语文档中 `.lickey` 魔数长度（12 字节）偏移表、构建包名（`-p lic-ffi`）、密钥轮换说明与跨平台状态
- 明确 **`app` 标识一经发布永久不得更改**（被签名覆盖，改动作废该产品全部已签发激活码）；多产品接入推荐每产品独立密钥对为主隔离手段，`app` 校验为纵深防御

## [1.2.1] - 2026-09-02

### 修复
- **修复 v1.2.0 编译错误**：`lib.rs` 中 `SignedLicense` 被私有 `use` 与 `pub use` 重复导入，触发 E0252，导致 v1.2.0 无法编译
- 修复 `wrong_app_rejected` 测试误用不存在的 `PublicKey::as_bytes()`（正确方法为 `to_bytes()`）

### 变更
- workspace 版本号 1.1.0 → 1.2.1，与 tag 对齐（此前 v1.2.0 tag 下 crate 版本仍为 1.1.0）

## [1.2.0] - 2026-09-02

### 新增
- `LicenseConfig.app_id` — 可选的产品标识校验，验签通过后比对 `license.app` 字段，防止其它产品的激活码在本产品使用（D-03）
- `VerifyError::WrongApp` — 产品标识不匹配专用错误变体
- `LicenseConfig::from_embedded_only()` — 仅使用编译期内嵌公钥构造配置，release 构建推荐入口（D-01）
- re-export `lic_license::SignedLicense`，下游无需直接依赖 `lic-license`（D-10）
- `PublicKeyRegistry::is_empty()` — 空注册表检查
- `Verifier::from_config()` 空注册表直接返回 `ConfigError`，fail-closed（D-01）
- 模块文档扩展为完整集成指南：公钥格式、来源优先级、Release 强制项、异步宿主注意事项

### 变更
- `from_env()` 公钥来源优先级注释显式化：env（高）> 内嵌（低），同名 kid 先到先得

### 修复
- 修复 `VerifyError` 缺少 `From<ConfigError>` 实现导致 `Verifier::from_config` 编译失败

### 安全
- app_id 校验放在验签之后，防止未验签就泄露期望值构成 oracle

## [1.1.0] - 2026-09-01

### 新增
- `ActivateLicense` API — 母端集中签发接口（幂等）
- `VerifyLicense` 改为幂等设计
- 载荷版本升级至 v1.2（**破坏性变更**：v1.1 激活码需重新签发）
- 双语文档体系：README.en.md + docs/en/ 9 篇英文镜像
- 第三方许可声明（docs/third-party-licenses.md）
- cargo-deny 许可证合规配置（deny.toml）
- GitHub Actions CI 自动审计工作流（.github/workflows/deny.yml）
- 多语言调用示例：C# / Python / Go / Node.js / Java / Delphi / Rust
- 端到端集成测试（lic-e2e-tests）

### 变更
- 产品正式定名为「虎符（Hufu）」
- README 多语言切换链接（中/英）
- 安全修复：状态文件密钥硬编码问题，改为设备身份派生（SEC-02）
- 母端 CLI 口令环境化 / --force 重发 / 审计指纹 / 过期与格式校验
- 生成器口令 Zeroizing / CSPRNG

### 修复
- 代码评审 P0–P3 全部修复完成
- 密钥存储与签发安全性加固

### 安全
- Ed25519 签名 + AES-256-GCM + Argon2id（OWASP 参数）
- 防伪造 / 防篡改 / 防重放 / 防回滚
- 状态文件密钥由「设备身份 + 构建种子」派生，每台机器不同

## [1.0.0] - 2026-08-26

### 新增
- 初始版本
- 核心库：lic-crypto / lic-hwinfo / lic-license / lic-verify / lic-ffi
- 验证库：license_verify.dll（C ABI）
- 母端 CLI：license-master.exe
- 生成器：Tauri 桌面应用
- C ABI 导出：C# / Python / Go / Node.js / Java / Delphi / Rust 调用支持
