# 第三方许可声明

> **English**: [third-party-licenses.en.md](third-party-licenses.en.md)

本文件是 **虎符（Hufu）** 项目在分发过程中依据各开源许可证要求所做的第三方代码许可声明。

---

## 许可证概览

本项目采用 [MITNC-1.1](../LICENSE)（MIT + No Capture）许可；依赖的所有第三方库均为宽松开源许可或已声明的弱 Copyleft 许可，无 GPL 强传染性依赖。

| 许可证 | 数量 | 合规要求 |
|--------|------|----------|
| MIT / Apache-2.0 | ~300+ | 保留版权声明（本文件已覆盖） |
| MPL-2.0 | 2 | 保留 MPL 许可通知 |
| LGPL-2.1+ | 30+（仅 Linux 构建） | 动态链接 + 保留许可文本 + 提供源码获取途径 |
| Unicode-3.0 | 19 | 保留版权声明 |

---

## MIT / Apache-2.0 双许可依赖

以下依赖采用 Apache License 2.0 和 MIT License 双许可。本项目选择使用 MIT 许可证。

> 版权声明保留要求同上。

**核心加密：** ed25519-dalek、aes-gcm、argon2、sha2、blake2、curve25519-dalek、subtle、zeroize

**序列化：** serde、serde_json、base64、hex、toml、plist、quick-xml

**随机数：** rand、rand_core、rand_chacha、getrandom

**错误处理：** anyhow、thiserror、once_cell

**CLI：** clap

**时间：** chrono、time、jiff、uuid

**异步/网络：** tokio、hyper、reqwest、tower、futures

**图像：** image、png、tiff

**Tauri 生态：** tauri、tauri-build、tauri-plugin-dialog、tauri-plugin-fs、tauri-plugin-clipboard-manager、wry、tao

**Windows：** windows、winapi、winreg、webview2-com

**macOS：** core-foundation、objc2 系列、swift-rs

**Linux：** x11、wayland 系列、dbus

**构建工具：** cc、proc-macro2、quote、syn、cargo_metadata

**其他：** libc、regex、memchr、parking_lot、indexmap、hashbrown 等

---

## 仅 MIT 许可的依赖

wmi、winreg、cssparser、html5ever、markup5ever、servo_arc、nom、combine、brotli、json-patch、petgraph、idna、tree_magic_mini 等。

---

## MPL-2.0 许可依赖

| Crate | 用途 |
|-------|------|
| cfb | COM 结构化存储（plist 间接依赖） |
| wl-clipboard-rs | Wayland 剪贴板访问（仅 Linux） |

本项目未修改上述 crate 的源代码。依据 MPL-2.0 要求，保留以下声明：

> **This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.**

完整许可证文本：https://mozilla.org/MPL/2.0/

---

## LGPL-2.1+ 许可依赖（仅 Linux 构建）

以下依赖通过动态链接方式使用 GNOME 生态的 C 库，仅影响 Tauri 桌面应用在 Linux 平台的构建。Windows（WebView2）和 macOS（Webkit）构建不受影响。

**链接库：** GLib、GObject、GIO、ATK、Pango、Cairo、GDK、GdkPixbuf、GTK、WebKitGTK、JavaScriptCore、libsoup3、libappindicator

**Rust 绑定 crate：** glib、glib-sys、gobject-sys、gio、gio-sys、atk、atk-sys、pango、pango-sys、cairo-rs、cairo-sys-rs、gdk、gdk-sys、gdk-pixbuf、gdk-pixbuf-sys、gdkx11、gdkx11-sys、gdkwayland-sys、gtk、gtk-sys、gtk3-macros、webkit2gtk、webkit2gtk-sys、javascriptcore-rs、javascriptcore-rs-sys、soup3、soup3-sys、libappindicator、libappindicator-sys

**合规说明：**
- 这些库以动态链接方式集成，符合 LGPL-2.1 的使用要求
- 用户有权替换这些 LGPL 库的修改版本（重新链接）
- LGPL 库的源代码可从以下地址获取：
  - GNOME：https://gitlab.gnome.org/
  - WebKit：https://webkit.org/

完整许可证文本：https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html

---

## Unicode-3.0 许可依赖

ICU4X 系列（icu_collections、icu_locale_core、icu_normalizer、icu_properties、icu_provider 等）及关联零拷贝库（yoke、zerovec、zerotrie、litemap、tinystr、writeable 等）。

> Copyright © 1991-2023 Unicode, Inc. 依据 Unicode License v3 许可。
>
> 完整许可证文本：https://www.unicode.org/license.txt

---

## 多语言接入示例依赖（仅 `examples/` 目录，不随核心库分发）

仓库 `examples/` 目录中的多语言示例仅通过公开 API 演示 C ABI 调用，不包含第三方库源码：

| 示例目录 | 第三方依赖 | 许可证 | 说明 |
|----------|-----------|--------|------|
| `examples/nodejs` | `koffi` | MPL-2.0 | Node.js 原生 FFI 加载器（使用者执行 `npm install` 自行获取） |
| `examples/java` | `net.java.dev.jna:jna` | Apache-2.0 / LGPL-2.1+ 双许可 | Java Native Access（本项目示例按 Apache-2.0 条款调用） |
| `examples/csharp` / `python` / `go` / `delphi` | 标准库内置 FFI | — | 无额外第三方运行时依赖 |

---

*为虎符（Hufu）v1.2.1 更新 — 最后更新：2026*
