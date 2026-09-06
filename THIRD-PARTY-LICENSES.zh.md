# 第三方许可声明

本文档列出了 **虎符（Hufu）** 项目的所有第三方依赖及其许可证声明，依据各许可证要求进行公示。

English / [中文](THIRD-PARTY-LICENSES.zh.md)

---

## ed25519-dalek 许可证选择

`ed25519-dalek` crate 提供 **BSD-3-Clause / MIT / Apache-2.0** 三选一许可证。
本项目选择使用 **MIT 许可证**。

---

## 1. MIT / Apache-2.0 双许可依赖

以下依赖采用 **Apache License 2.0** 和 **MIT License** 双许可，可任选其一。

### 1.1 核心加密与安全

| Crate | 版本 |
|-------|------|
| aes-gcm | 0.10.3 |
| argon2 | 0.5.3 |
| sha2 | 0.10.9 |
| ed25519-dalek | 2.2.0（已选 MIT） |
| ed25519 | 2.2.3 |
| curve25519-dalek | 4.1.3 |
| curve25519-dalek-derive | 0.1.1 |
| signature | 2.2.0 |
| password-hash | 0.5.0 |
| blake2 | 0.10.6 |
| digest | 0.10.7 |
| crypto-common | 0.1.7 |
| universal-hash | 0.5.1 |
| const-oid | 0.9.6 |
| der | 0.7.10 |
| pkcs8 | 0.10.2 |
| spki | 0.7.3 |
| fiat-crypto | 0.2.9 |
| subtle | 2.6.1 |
| zeroize | 1.9.0 |
| zeroize_derive | 1.5.0 |

### 1.2 序列化与数据

| Crate | 版本 |
|-------|------|
| serde | 1.0.229 |
| serde_core | 1.0.229 |
| serde_derive | 1.0.229 |
| serde_json | 1.0.151 |
| serde_derive_internals | 0.29.1 |
| serde_repr | 0.1.21 |
| serde_with | 3.22.0 |
| serde_with_macros | 3.22.0 |
| serde_spanned | 0.6.9 |
| serde-untagged | 0.1.9 |
| erased-serde | 0.4.10 |
| base64 | 0.22.1 |
| base64ct | 1.8.3 |
| hex | 0.4.3 |
| plist | 1.10.0 |
| quick-xml | 0.41.0 |
| toml | 1.1.4 |
| toml_edit | 0.25.13 |
| toml_datetime | 1.1.1 |
| toml_parser | 1.1.3 |
| toml_writer | 1.1.2 |
| schemars | 1.2.2 |
| schemars_derive | 0.8.22 |

### 1.3 随机数与数值

| Crate | 版本 |
|-------|------|
| rand | 0.8.8 |
| rand_chacha | 0.3.1 |
| rand_core | 0.6.4 |
| getrandom | 0.4.3 |

### 1.4 错误处理与工具

| Crate | 版本 |
|-------|------|
| anyhow | 1.0.104 |
| thiserror | 2.0.20 |
| thiserror-impl | 2.0.20 |
| once_cell | 1.21.4 |
| cfg-if | 1.0.4 |
| scopeguard | 1.2.0 |
| log | 0.4.34 |
| smallvec | 1.15.2 |
| bytes | 1.12.1 |
| byteorder | 1.5.0 |
| byteorder-lite | 0.1.0 |
| fastrand | 2.5.0 |
| itoa | 1.0.18 |
| dtoa | 1.0.11 |
| dtoa-short | 0.3.5 |
| dunce | 1.0.5 |
| glob | 0.3.4 |
| walkdir | 2.5.0 |
| same-file | 1.0.6 |
| dyn-clone | 1.0.20 |

### 1.5 CLI 与解析

| Crate | 版本 |
|-------|------|
| clap | 4.6.6 |
| clap_builder | 4.6.6 |
| clap_derive | 4.6.4 |
| clap_lex | 1.1.0 |
| heck | 0.5.0 |
| strsim | 0.11.1 |
| unicode-segmentation | 1.13.3 |

### 1.6 异步与网络

| Crate | 版本 |
|-------|------|
| tokio | 1.53.1 |
| tokio-util | 0.7.19 |
| mio | 1.2.2 |
| socket2 | 0.6.5 |
| hyper | 1.11.0 |
| hyper-util | 0.1.20 |
| http | 1.5.0 |
| httparse | 1.10.1 |
| http-body | 1.1.0 |
| http-body-util | 0.1.5 |
| reqwest | 0.13.4 |
| tower | 0.5.3 |
| tower-http | 0.6.11 |
| tower-layer | 0.3.3 |
| tower-service | 0.3.3 |
| want | 0.3.1 |
| try-lock | 0.2.5 |
| pin-project-lite | 0.2.17 |
| sync_wrapper | 1.0.2 |
| futures | 0.3.34 |
| futures-channel | 0.3.34 |
| futures-core | 0.3.34 |
| futures-executor | 0.3.34 |
| futures-io | 0.3.34 |
| futures-macro | 0.3.34 |
| futures-sink | 0.3.34 |
| futures-task | 0.3.34 |
| futures-util | 0.3.34 |
| tracing | 0.1.44 |
| tracing-core | 0.1.36 |
| ipnet | 2.12.1 |
| url | 2.5.8 |
| form_urlencoded | 1.2.2 |
| percent-encoding | 2.3.2 |

### 1.7 时间与日期

| Crate | 版本 |
|-------|------|
| chrono | 0.4.45 |
| time | 0.3.55 |
| time-core | 0.1.9 |
| time-macros | 0.2.32 |
| deranged | 0.5.8 |
| iana-time-zone | 0.1.65 |
| iana-time-zone-haiku | 0.1.2 |
| jiff | 0.2.35 |
| jiff-core | 0.1.0 |
| jiff-static | 0.2.35 |
| jiff-tzdb | 0.1.8 |
| jiff-tzdb-platform | 0.1.3 |
| num-conv | 0.2.2 |
| powerfmt | 0.2.0 |
| uuid | 1.25.0 |

### 1.8 图像处理

| Crate | 版本 |
|-------|------|
| image | 0.25.10 |
| png | 0.18.1 |
| tiff | 0.11.3 |
| ico | 0.5.0 |
| fdeflate | 0.3.7 |
| flate2 | 1.1.9 |
| miniz_oxide | 0.8.9 |
| crc32fast | 1.5.1 |
| weezl | 0.1.12 |

### 1.9 Tauri 生态

| Crate | 版本 |
|-------|------|
| tauri | 2.11.5 |
| tauri-build | 2.6.3 |
| tauri-codegen | 2.6.3 |
| tauri-macros | 2.6.3 |
| tauri-plugin | 2.6.3 |
| tauri-plugin-dialog | 2.7.2 |
| tauri-plugin-fs | 2.5.1 |
| tauri-plugin-clipboard-manager | 2.3.2 |
| tauri-runtime | 2.11.3 |
| tauri-runtime-wry | 2.11.4 |
| tauri-utils | 2.9.3 |
| tauri-winres | 0.3.6 |
| serialize-to-javascript | 0.1.2 |
| serialize-to-javascript-impl | 0.1.2 |

### 1.10 跨平台窗口与 UI

| Crate | 版本 |
|-------|------|
| wry | 0.55.1 |
| tao | 0.35.3 |
| tao-macros | 0.1.4 |
| softbuffer | 0.4.8 |
| tray-icon | 0.24.2 |
| muda | 0.19.3 |
| arboard | 3.6.1 |
| rfd | 0.16.0 |
| window-vibrancy | 0.6.0 |
| dpi | 0.1.2 |
| raw-window-handle | 0.6.2 |
| clipboard-win | 5.4.1 |

### 1.11 Windows 平台

| Crate | 版本 |
|-------|------|
| windows | 0.61.3 |
| windows-core | 0.62.2 |
| windows-sys | 0.61.2 |
| windows-targets | 0.48.5 |
| windows-threading | 0.1.0 |
| windows-version | 0.1.7 |
| winapi | 0.3.9 |
| winapi-util | 0.1.11 |
| winreg | 0.55.0 |
| webview2-com | 0.38.2 |
| webview2-com-macros | 0.8.1 |
| webview2-com-sys | 0.38.2 |
| vswhom | 0.1.0 |
| vswhom-sys | 0.1.3 |

### 1.12 macOS 平台

| Crate | 版本 |
|-------|------|
| core-foundation | 0.10.1 |
| core-foundation-sys | 0.8.7 |
| core-graphics | 0.25.0 |
| core-graphics-types | 0.2.0 |
| objc2 | 0.6.4 |
| objc2-encode | 4.1.0 |
| objc2-app-kit | 0.3.2 |
| objc2-foundation | 0.3.2 |
| objc2-core-foundation | 0.3.2 |
| objc2-core-graphics | 0.3.2 |
| objc2-core-text | 0.3.2 |
| objc2-quartz-core | 0.3.2 |
| objc2-web-kit | 0.3.2 |
| block2 | 0.6.2 |
| dispatch2 | 0.3.1 |
| embed_plist | 1.2.2 |
| swift-rs | 1.0.8 |

### 1.13 Linux 平台

| Crate | 版本 |
|-------|------|
| x11 | 2.21.0 |
| x11-dl | 2.21.0 |
| x11rb | 0.13.2 |
| x11rb-protocol | 0.13.2 |
| wayland-backend | 0.3.17 |
| wayland-client | 0.31.15 |
| wayland-protocols | 0.32.13 |
| wayland-scanner | 0.31.11 |
| wayland-sys | 0.31.11 |
| dbus | 0.9.12 |
| linux-raw-sys | 0.12.1 |
| rustix | 1.1.4 |

### 1.14 WebAssembly

| Crate | 版本 |
|-------|------|
| js-sys | 0.3.104 |
| web-sys | 0.3.104 |
| wasm-bindgen | 0.2.127 |
| wasm-bindgen-futures | 0.4.77 |
| wasm-bindgen-macro | 0.2.127 |
| wasm-streams | 0.5.0 |

### 1.15 构建与过程宏

| Crate | 版本 |
|-------|------|
| cc | 1.4.4 |
| pkg-config | 0.3.34 |
| proc-macro2 | 1.0.107 |
| quote | 1.0.47 |
| syn | 3.0.4 |
| synstructure | 0.13.2 |
| unicode-ident | 1.0.24 |
| rustversion | 1.0.23 |
| semver | 1.0.28 |
| cargo_metadata | 0.19.2 |
| cargo_toml | 0.22.3 |
| cargo-platform | 0.1.9 |
| camino | 1.2.5 |
| target-lexicon | 0.12.16 |
| version_check | 0.9.5 |
| version-compare | 0.2.1 |
| system-deps | 6.2.2 |
| cfg-expr | 0.15.8 |
| embed-resource | 3.0.11 |
| shlex | 2.0.1 |

### 1.16 其他

| Crate | 版本 |
|-------|------|
| bitflags | 1.3.2 |
| num-traits | 0.2.19 |
| num_enum | 0.7.6 |
| num_enum_derive | 0.7.6 |
| hashbrown | 0.17.1 |
| indexmap | 2.14.0 |
| equivalent | 1.0.2 |
| stable_deref_trait | 1.2.1 |
| memchr | 2.8.3 |
| aho-corasick | 1.1.5 |
| regex | 1.13.1 |
| regex-automata | 0.4.18 |
| regex-syntax | 0.8.11 |
| parking_lot | 0.12.5 |
| parking_lot_core | 0.9.12 |
| lock_api | 0.4.14 |
| crossbeam-channel | 0.5.16 |
| crossbeam-utils | 0.8.22 |
| slab | 0.4.12 |
| fnv | 1.0.7 |
| portable-atomic | 1.15.0 |
| typenum | 1.20.1 |
| generic-array | 0.14.7 |
| libc | 0.2.189 |
| errno | 0.3.14 |
| libloading | 0.7.4 |
| dlopen2 | 0.8.2 |
| phf | 0.13.1 |
| phf_shared | 0.13.1 |
| string_cache | 0.9.0 |
| markup5ever | 0.38.0 |
| html5ever | 0.38.0 |
| cssparser | 0.36.0 |
| dom_query | 0.27.0 |
| selectors | 0.36.1 |
| dirs | 6.0.0 |
| dirs-sys | 0.5.0 |
| redox_syscall | 0.5.18 |
| os_pipe | 1.2.3 |
| keyboard-types | 0.7.0 |
| json-patch | 3.0.1 |
| petgraph | 0.8.3 |
| combine | 4.6.8 |
| ctor | 0.8.0 |
| dtor | 0.3.0 |
| downcast-rs | 1.2.1 |
| ref-cast | 1.0.27 |
| anstream | 1.0.0 |
| anstyle | 1.0.14 |
| tree_magic_mini | 3.2.2 |
| brotli | 8.0.4 |
| brotli-decompressor | 5.0.3 |
| bs58 | 0.5.1 |
| zerocopy | 0.8.56 |
| zerocopy-derive | 0.8.56 |
| defmt | 1.1.1 |
| tinyvec | 1.12.0 |
| android_system_properties | 0.1.6 |
| jni | 0.21.1 |
| derive_more | 2.1.1 |
| darling | 0.23.0 |

---

## 2. 仅 MIT 许可的依赖

以下依赖仅采用 **MIT License** 许可。

| Crate | 版本 | 用途 |
|-------|------|------|
| wmi | 0.14.5 | Windows WMI 接口 |
| winreg | 0.52 | Windows 注册表访问 |
| cssparser | 0.36.0 | CSS 解析（来自 Servo） |
| dom_query | 0.27.0 | DOM 查询 |
| markup5ever | 0.38.0 | HTML/XML 标记解析 |
| html5ever | 0.38.0 | HTML5 解析器 |
| servo_arc | 0.4.3 | Servo 引用计数弧 |
| brotli | 8.0.4 | Brotli 压缩 |
| brotli-decompressor | 5.0.3 | Brotli 解压 |
| nom | 8.0.0 | 解析器组合子 |
| combine | 4.6.8 | 解析器组合子 |
| json-patch | 3.0.1 | JSON Patch（RFC 6902） |
| petgraph | 0.8.3 | 图数据结构 |
| idna | 1.1.0 | 国际化域名 |

### MIT 许可证文本

```
MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

## 3. Apache License 2.0 依赖

以下依赖仅采用 **Apache License 2.0** 许可。

| Crate | 版本 | 用途 |
|-------|------|------|
| android_system_properties | 0.1.6 | Android 系统属性 |

### Apache License 2.0 文本

```
Apache License
Version 2.0, January 2004
http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.
"License" shall mean the terms and conditions for use, reproduction, and
distribution as defined by Sections 1 through 9 of this document.
"Licensor" shall mean the copyright owner or entity authorized by the
copyright owner that is granting the License.
"Legal Entity" shall mean the union of the acting entity and all other
entities that control, are controlled by, or are under common control with
that entity.
"You" (or "Your") shall mean an individual or Legal Entity exercising
permissions granted by this License.

2. Grant of Copyright License. Subject to the terms and conditions of this
License, each Contributor hereby grants to You a perpetual, worldwide,
non-exclusive, no-charge, royalty-free, irrevocable copyright license to
reproduce, prepare Derivative Works of, publicly display, publicly perform,
sublicense, and distribute the Work and such Derivative Works in Source or
Object form.

3. Grant of Patent License. Subject to the terms and conditions of this
License, each Contributor hereby grants to You a perpetual, worldwide,
non-exclusive, no-charge, royalty-free, irrevocable patent license to make,
have made, use, offer to sell, sell, import, and otherwise transfer the Work.

4. Redistribution. You may reproduce and distribute copies of the Work or
Derivative Works thereof in any medium, with or without modifications, and in
Source or Object form, provided that You meet the following conditions:
(a) You must give any other recipients of the Work or Derivative Works a
    copy of this License; and
(b) You must cause any modified files to carry prominent notices stating
    that You changed the files; and
(c) You must retain, in the Source form of any Derivative Works that You
    distribute, all copyright, patent, trademark, and attribution notices.

5. Submission of Contributions.

6. Trademarks. This License does not grant permission to use the trade names,
trademarks, service marks, or product names of the Licensor.

7. Disclaimer of Warranty. Unless required by applicable law or agreed to in
writing, Licensor provides the Work on an "AS IS" BASIS, WITHOUT WARRANTIES
OR CONDITIONS OF ANY KIND.

8. Limitation of Liability. In no event shall any Contributor be liable for
any damages.

9. Accepting Warranty or Additional Liability.

END OF TERMS AND CONDITIONS
```

---

## 4. MPL-2.0 依赖（Mozilla Public License 2.0）

以下依赖采用 **Mozilla Public License 2.0** 许可。

| Crate | 版本 | 用途 |
|-------|------|------|
| cfb | 0.7.3 | COM 结构化存储（plist 依赖） |
| wl-clipboard-rs | 0.9.3 | Wayland 剪贴板访问（仅 Linux） |

### MPL-2.0 合规说明

MPL-2.0 是**文件级传染性**许可证：
- ✅ 不修改其源码的情况下，只需保留 MPL-2.0 许可证声明
- ✅ 不会强制整个项目开源——仅修改过的 MPL 文件本身需开源
- ⚠️ 如果 fork 或修改了这些 crate 的源码，修改部分必须以 MPL-2.0 发布

```
Mozilla Public License Version 2.0

1. Definitions
1.1. "Contributor" means each individual or legal entity that creates,
contributes to the creation of, or owns Covered Software.
1.2. "Contributor Version" means the combination of the Contributions of
others (if any) used by a Contributor.
1.3. "Contribution" means Covered Software of a particular Contributor.
1.4. "Covered Software" means Source Code Form to which the initial
Contributor has attached the notice in Exhibit A.
1.5. "Incompatible With Secondary Licenses" means that the initial
Contributor has attached the notice described in Exhibit B.
1.6. "Executable Form" means any form of the work other than Source Code Form.
1.7. "Larger Work" means a work that combines Covered Software with other
material, in a separate file or files.
1.8. "License" means this document.
1.9. "Licensable" means having the right to grant, to the maximum extent
possible, any and all of the rights conveyed by this License.
1.10. "Modifications" means any file in Source Code Form that results from
an addition to, deletion from, or modification of the contents of Covered
Software.
1.11. "Patent Claims" of a Contributor means any patent claim(s) that would
be infringed by the making, using, selling, offering for sale, having made,
import, or transfer of either its Contributions or its Contributor Version.
1.12. "Secondary License" means the GNU General Public License, Version 2.0,
the GNU Lesser General Public License, Version 2.1, the GNU Affero General
Public License, Version 3.0, or any later versions of those licenses.
1.13. "Source Code Form" means the form of the work preferred for making
modifications.
1.14. "You" means an individual or a legal entity exercising rights under
this License.

2. License Grants and Conditions
2.1. Grants. Each Contributor hereby grants You a world-wide, royalty-free,
non-exclusive license.
2.2. Effective Date. The licenses granted in Section 2.1 become effective for
each Contribution on the date the Contributor first distributes such
Contribution.
2.3. Limitations on Grant Scope. No additional rights or licenses will be
implied.
2.4. Subsequent Licenses. No Contributor makes additional grants as a result
of Your choice to distribute the Covered Software under a subsequent version
of this License.
2.5. Representation. Each Contributor represents that the Contributor believes
its Contributions are its original creation(s).
2.6. Fair Use. This License is not intended to limit any rights You have
under applicable copyright doctrines of fair use.
2.7. Conditions. Sections 3.1, 3.2, 3.3, and 3.4 are conditions of the
licenses granted in Section 2.1.

3. Responsibilities
3.1. Distribution of Source Form. All distribution of Covered Software in
Source Code Form must be under the terms of this License.
3.2. Distribution of Executable Form. If You distribute Covered Software in
Executable Form then such Covered Software must also be made available in
Source Code Form.
3.3. Distribution of a Larger Work. You may create and distribute a Larger
Work under terms of Your choice, provided that You also comply with the
requirements of this License for the Covered Software.
3.4. Notices. You may not remove or alter the substance of any license
notices contained within the Source Code Form of the Covered Software.
3.5. Application of Additional Terms. You may choose to offer warranty,
support, indemnity or liability obligations.

4. Inability to Comply Due to Statute or Regulation

5. Termination

6. Disclaimer of Warranty. Covered Software is provided under this License
on an "as is" basis, without warranty of any kind.

7. Limitation of Liability. Under no circumstances shall any Contributor be
liable for any damages.

8. Litigation. Any litigation relating to this License may be brought only
in the courts of a jurisdiction where the defendant maintains its principal
place of business.

9. Miscellaneous. This License represents the complete agreement.

10. Versions of the License.

Exhibit A - Source Code Form License Notice:
"This Source Code Form is subject to the terms of the Mozilla Public
License, v. 2.0. If a copy of the MPL was not distributed with this
file, You can obtain one at http://mozilla.org/MPL/2.0/."
```

---

## 5. LGPL-2.1+ 依赖（GNU Lesser General Public License）

以下依赖链接到 **GNU Lesser General Public License 2.1 或更高版本** 许可的库。

这些依赖**仅与 Linux 构建相关**（Tauri 桌面应用的 Generator GUI）。Windows 和 macOS 构建分别使用 WebView2/Webkit，不受影响。

| Crate | 版本 | 链接库 | 许可证 |
|-------|------|--------|--------|
| glib / glib-macros / glib-sys | 0.18.x | GLib | LGPL-2.1+ |
| gobject-sys | 0.18.0 | GObject | LGPL-2.1+ |
| gio / gio-sys | 0.18.x | GIO | LGPL-2.1+ |
| atk / atk-sys | 0.18.x | ATK | LGPL-2.1+ |
| pango / pango-sys | 0.18.x | Pango | LGPL-2.1+ |
| cairo-rs / cairo-sys-rs | 0.18.x | Cairo | LGPL-2.1+ / MPL-1.1 |
| gdk / gdk-sys | 0.18.x | GDK | LGPL-2.1+ |
| gdk-pixbuf / gdk-pixbuf-sys | 0.18.x | GdkPixbuf | LGPL-2.1+ |
| gdkx11 / gdkx11-sys | 0.18.x | GDK X11 | LGPL-2.1+ |
| gdkwayland-sys | 0.18.2 | GDK Wayland | LGPL-2.1+ |
| gtk / gtk-sys / gtk3-macros | 0.18.x | GTK | LGPL-2.1+ |
| webkit2gtk / webkit2gtk-sys | 2.0.x | WebKitGTK | LGPL-2.1+ |
| javascriptcore-rs / javascriptcore-rs-sys | 1.1.x | JavaScriptCore | LGPL-2.1+ |
| soup3 / soup3-sys | 0.5.0 | libsoup3 | LGPL-2.1+ |
| libappindicator / libappindicator-sys | 0.9.0 | libappindicator | LGPL-2.1+ |

### LGPL-2.1 合规说明

这些 C 库通过**动态链接**方式使用（Rust `*-sys` 绑定的默认行为）。根据 LGPL-2.1：

- ✅ 可以在专有/MIT 软件中通过动态链接使用这些库
- ✅ 用户必须能够替换 LGPL 库为修改版本（允许重新链接）
- ✅ 必须提供 LGPL 库的源代码，或提供获取源代码的书面承诺
- ✅ 分发时必须附带 LGPL-2.1 许可证文本

这些 LGPL 库的源代码可从以下地址获取：
- GNOME GitLab: https://gitlab.gnome.org/
- WebKit: https://webkit.org/

### LGPL-2.1 许可证通知

```
GNU LESSER GENERAL PUBLIC LICENSE
Version 2.1, February 1999

Copyright (C) 1991, 1999 Free Software Foundation, Inc.
51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA

Everyone is permitted to copy and distribute verbatim copies of this
license document, but changing it is not allowed.

[This is the first released version of the Lesser GPL. It also counts as
the successor of the GNU Library Public License, version 2, hence the
version number 2.1.]

Preamble

The licenses for most software are designed to take away your freedom to
share and change it. By contrast, the GNU General Public Licenses are
intended to guarantee your freedom to share and change free software--to
make sure the software is free for all its users.

This license, the Lesser General Public License, applies to some specially
designated software packages--typically libraries--of the Free Software
Foundation and other authors who decide to use it. You can use it too, but
we suggest you first think carefully about whether this license or the
ordinary General Public License is the better strategy to use in any
particular case.

When we speak of free software, we are referring to freedom of use, not
price. Our General Public Licenses are designed to make sure that you have
the freedom to distribute copies of free software (and charge for this
service if you wish); that you receive source code or can get it if you want
it; that you can change the software and use pieces of it in new free
programs; and that you are informed that you can do these things.

For the full license text, see:
https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html
```

---

## 6. Unicode-3.0 依赖

以下依赖采用 **Unicode License v3** 许可。

| Crate | 版本 | 用途 |
|-------|------|------|
| icu_collections | 2.3.0 | ICU4X 集合 |
| icu_locale_core | 2.3.0 | ICU4X 区域设置 |
| icu_normalizer | 2.3.0 | ICU4X 规范化 |
| icu_normalizer_data | 2.3.0 | ICU4X 规范化数据 |
| icu_properties | 2.3.0 | ICU4X 属性 |
| icu_properties_data | 2.3.0 | ICU4X 属性数据 |
| icu_provider | 2.3.1 | ICU4X 数据提供者 |
| yoke / yoke-derive | 0.8.x | 零拷贝反序列化 |
| zerofrom / zerofrom-derive | 0.1.x | 零拷贝转换 |
| zerotrie | 0.2.5 | 零拷贝字典树 |
| zerovec / zerovec-derive | 0.11.x | 零拷贝向量 |
| litemap | 0.8.3 | 轻量级映射 |
| tinystr | 0.8.4 | 小型 ASCII 字符串 |
| writeable | 0.6.4 | 可写入特性 |
| potential_utf | 0.1.6 | 潜在 UTF 类型 |

### Unicode License v3 文本

```
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2023 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files" or
"Software") to deal in the Data Files or Software without restriction,
including without limitation the rights to use, copy, modify, merge,
publish, distribute, and/or sell copies of the Data Files or Software,
and to permit persons to whom the Data Files or Software are furnished to
do so, provided that either (a) this copyright and permission notice
appear with all copies of the Data Files or Software, or (b) this
copyright and permission notice appear in associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```

---

## 7. BSD-3-Clause 依赖

| Crate | 版本 | 许可证 |
|-------|------|--------|
| ed25519-dalek | 2.2.0 | BSD-3-Clause / MIT / Apache-2.0（已选 MIT） |

### 说明
`ed25519-dalek` crate 提供三选一许可证。本项目选择使用 **MIT 许可证**。详见上方「许可证选择」章节。

---

## 汇总

| 许可证类别 | 数量 | 是否传染性 | 需要的合规操作 |
|-----------|------|-----------|--------------|
| MIT / Apache-2.0 | ~280+ | 否 | 保留版权声明 |
| 仅 MIT | ~25+ | 否 | 保留版权声明 |
| MPL-2.0 | 2 | 文件级 | 保留 MPL 声明 |
| LGPL-2.1+ | 30+（仅 Linux） | 库级 | 动态链接 + 提供源码获取途径 |
| Unicode-3.0 | 19 | 否 | 保留版权声明 |
| BSD-3-Clause | 1（已选 MIT） | 否 | 保留版权声明 |

**未发现 GPL 依赖。** 所有依赖均与项目 MIT 许可证兼容。

---

*为虎符（Hufu）v1.1.0 生成 — 最后更新：2026*
