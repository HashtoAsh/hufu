# 虎符（Hufu）：单机软件激活码验证系统

中文 / [English](README.en.md)

**虎符（Hufu）** 是一套**离线、零依赖、跨语言**的激活码验证系统，为本地单机软件提供「一机一码」授权，防止软件被随意复制。

- **验证库**：单一 `.dll/.so/.dylib`（C ABI），零外部依赖，供 C#/Python/Go/Node.js/Java/Delphi/Rust 等任意语言调用
- **生成器**：Tauri 桌面应用，管理员签发激活码（密钥管理 / 签发 / 验证测试）
- **母端 CLI**：集中式签发正式工具，支持口令保护、重复签发拦截、审计日志
- **安全**：Ed25519 签名 + AES-256-GCM + Argon2id（OWASP 参数），防伪造 / 防篡改 / 防重放 / 防回滚

## 目录结构

```
├── crates/            # 核心库（workspace 成员）
│   ├── crypto/        #   Ed25519 / AES-256-GCM / Argon2id
│   ├── hwinfo/        #   硬件码采集（主板+磁盘）
│   ├── license/       #   激活码载荷与编解码
│   ├── verify/        #   验证引擎（验签/防回滚/重放）
│   ├── ffi/           #   C ABI 导出（license_verify.dll）
│   ├── generator-core #   密钥存储与签发
│   └── e2e-tests/     #   端到端集成测试
├── apps/
│   ├── generator/     # Tauri 生成器桌面应用
│   └── master/        # 母端集中签发 CLI（license-master.exe）
├── examples/          # 多语言调用示例（C#/Python/Go/Node/Java/Delphi/Rust）
├── docs/              # 全部文档（中文；docs/en 英文镜像）
└── dist-release/      # 发布产物（二进制 + 文档 + 示例 + 校验和）
```

## 构建与测试

需要 Rust 工具链（stable，MSVC 目标）：

```bash
# 全部单元、FFI 与端到端测试
cargo test -p lic-crypto -p lic-hwinfo -p lic-license -p lic-verify -p lic-generator-core -p lic-ffi -p lic-e2e-tests -p license-master

# Release 产物
cargo build --release -p lic-ffi -p license-master -p license-generator
```

> **发布构建必读（安全边界一律编译期内嵌）**：release 构建**必须**设置以下三个变量，
> 运行时环境变量绝不参与信任判定：
>
> | 变量 | 用途 | 缺失后果 |
> |---|---|---|
> | `LIC_EMBED_PUBLIC_KEYS` | 可信公钥（`kid=hex64`），release 下**唯一**来源 | 配置构造报错，激活不可用 |
> | `LIC_EMBED_APP_ID` | 产品标识，比对激活码 `app` 字段 | 不校验，跨产品不设防 |
> | `LIC_STATE_SEED` | 状态密钥派生种子（64 位 hex） | **编译期断言失败** |
>
> ```powershell
> $env:LIC_EMBED_PUBLIC_KEYS = 'key_001=<64位hex>'
> $env:LIC_EMBED_APP_ID       = 'yreg_warehouse'
> $env:LIC_STATE_SEED         = '<64位hex随机值>'
> cargo build --release -p lic-ffi -p license-master -p license-generator
> ```
>
> **为什么公钥不能走运行时环境变量**：本机任意用户都能设置环境变量。若公钥可运行时读取，
> 攻击者用同名 kid 注入自己的公钥即可自签激活码——内嵌信任根会被完全架空（已实测复现并封堵）。
> 因此 `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` **仅在 debug 构建生效**。
>
> `LIC_STATE_SEED` 一旦确定需保持稳定，且三个变量均**不得入库**。
>
> 仓库不再内置 crates 源镜像配置；网络受限的贡献者可自行在用户级 `~/.cargo/config.toml` 配置镜像（如 rsproxy.cn）。

## 使用入口

| 文档 | 用途 |
|------|------|
| [docs/使用说明.md](docs/使用说明.md) | 生成器 GUI 操作（管理员/最终用户） |
| [docs/母端使用说明.md](docs/母端使用说明.md) | 母端 CLI 操作（集中签发管理员） |
| [docs/母端调用规范.md](docs/母端调用规范.md) | 母端程序集成规范 |
| [docs/api.md](docs/api.md) | C ABI + Rust API 参考 |
| [docs/integration.md](docs/integration.md) | 分语言接入指南 |
| [docs/wiki.md](docs/wiki.md) | 启动验证与多语言接入 Wiki |
| [docs/需求.md](docs/需求.md) | 需求与验收标准 |
| [docs/技术文档.md](docs/技术文档.md) | 架构与密码学技术设计 |
| [docs/安全审计清单.md](docs/安全审计清单.md) | 安全审计清单 |
| [docs/changelog.md](docs/changelog.md) | 版本更新日志 |
| [docs/contributing.md](docs/contributing.md) | 贡献指南 |
| [docs/security.md](docs/security.md) | 安全漏洞披露策略 |
| [docs/third-party-licenses.md](docs/third-party-licenses.md) | 第三方开源许可声明 |

## 跨平台支持

- **Windows**：WMI（`Win32_BaseBoard` / `Win32_ComputerSystemProduct` + `Win32_DiskDrive` 固定物理盘优先），完整支持
- **Linux**：DMI `/sys/class/dmi/id` / `dmidecode` / `/etc/machine-id` + `/sys/block` / `lsblk`，零外部依赖，fail-closed
- **macOS**：IOKit `ioreg`（`IOPlatformExpertDevice` + `IOBlockStorageDevice`）/ `system_profiler`，零外部依赖，fail-closed

## 安全说明

- 私钥仅存母端（Argon2id 加密 `.lickey` 文件），客户端只配置公钥
- 构建种子 `.cargo/lic-state-seed.txt` 与 `.lickey` 私钥文件已被 `.gitignore` 排除，**严禁入库**
- 状态文件密钥由「设备身份 + 构建种子」派生，每台机器不同

## License

[MITNC-1.1](LICENSE)（`LicenseRef-MITNC-1.1` · MIT + No Capture，本项目无偿开放使用，但排除实施不对称研究限制/VIP 门槛的实体，No Claude）
