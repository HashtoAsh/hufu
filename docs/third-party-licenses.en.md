# Third-Party License Notices

> **中文版**: [third-party-licenses.md](third-party-licenses.md)

This file contains third-party license notices for the **Hufu (虎符)** project, as required by the licenses of its dependencies.

---

## License Overview

This project is licensed under [MITNC-1.1](../LICENSE) (MIT + No Capture). All third-party dependencies use permissive licenses or documented weak-copyleft licenses; no GPL dependencies were found.

| License | Count | Compliance Requirement |
|---------|-------|----------------------|
| MIT / Apache-2.0 | ~300+ | Preserve copyright notices (covered by this file) |
| MPL-2.0 | 2 | Preserve MPL license notice |
| LGPL-2.1+ | 30+ (Linux builds only) | Dynamic linking + preserve license text + provide source access |
| Unicode-3.0 | 19 | Preserve copyright notice |

---

## MIT / Apache-2.0 Dual-Licensed Dependencies

The following dependencies are dual-licensed under the Apache License 2.0 and the MIT License. This project elects to use the MIT License.

> Same copyright notice preservation requirement as above.

**Core Cryptography:** ed25519-dalek, aes-gcm, argon2, sha2, blake2, curve25519-dalek, subtle, zeroize

**Serialization:** serde, serde_json, base64, hex, toml, plist, quick-xml

**Random:** rand, rand_core, rand_chacha, getrandom

**Error Handling:** anyhow, thiserror, once_cell

**CLI:** clap

**Time:** chrono, time, jiff, uuid

**Async/Network:** tokio, hyper, reqwest, tower, futures

**Image:** image, png, tiff

**Tauri Ecosystem:** tauri, tauri-build, tauri-plugin-dialog, tauri-plugin-fs, tauri-plugin-clipboard-manager, wry, tao

**Windows:** windows, winapi, winreg, webview2-com

**macOS:** core-foundation, objc2 series, swift-rs

**Linux:** x11, wayland series, dbus

**Build Tools:** cc, proc-macro2, quote, syn, cargo_metadata

**Other:** libc, regex, memchr, parking_lot, indexmap, hashbrown, etc.

---

## MIT-Only Dependencies

wmi, winreg, cssparser, html5ever, markup5ever, servo_arc, nom, combine, brotli, json-patch, petgraph, idna, tree_magic_mini, etc.

---

## MPL-2.0 Licensed Dependencies

| Crate | Purpose |
|-------|---------|
| cfb | COM Structured Storage (plist indirect dependency) |
| wl-clipboard-rs | Wayland clipboard access (Linux only) |

This project does not modify the source code of these crates. In accordance with MPL-2.0, the following notice is preserved:

> **This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.**

Full license text: https://mozilla.org/MPL/2.0/

---

## LGPL-2.1+ Licensed Dependencies (Linux Builds Only)

The following dependencies use GNOME ecosystem C libraries via dynamic linking, affecting only Tauri desktop application builds on Linux. Windows (WebView2) and macOS (Webkit) builds are not affected.

**Linked Libraries:** GLib, GObject, GIO, ATK, Pango, Cairo, GDK, GdkPixbuf, GTK, WebKitGTK, JavaScriptCore, libsoup3, libappindicator

**Rust Binding Crates:** glib, glib-sys, gobject-sys, gio, gio-sys, atk, atk-sys, pango, pango-sys, cairo-rs, cairo-sys-rs, gdk, gdk-sys, gdk-pixbuf, gdk-pixbuf-sys, gdkx11, gdkx11-sys, gdkwayland-sys, gtk, gtk-sys, gtk3-macros, webkit2gtk, webkit2gtk-sys, javascriptcore-rs, javascriptcore-rs-sys, soup3, soup3-sys, libappindicator, libappindicator-sys

**Compliance Notes:**
- These libraries are integrated via dynamic linking, compliant with LGPL-2.1 requirements
- Users have the right to replace these LGPL libraries with modified versions (relinking)
- Source code for LGPL libraries is available from:
  - GNOME: https://gitlab.gnome.org/
  - WebKit: https://webkit.org/

Full license text: https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html

---

## Unicode-3.0 Licensed Dependencies

ICU4X series (icu_collections, icu_locale_core, icu_normalizer, icu_properties, icu_provider, etc.) and associated zero-copy libraries (yoke, zerovec, zerotrie, litemap, tinystr, writeable, etc.).

> Copyright © 1991-2023 Unicode, Inc. Licensed under the Unicode License v3.
>
> Full license text: https://www.unicode.org/license.txt

---

## Multi-Language Example Dependencies (`examples/` Only, Not Bundled in Core Library)

The multi-language examples under `examples/` invoke third-party FFI loaders solely through their public APIs and do not vendor their source code:

| Example Directory | Dependency | License | Notes |
|-------------------|------------|---------|-------|
| `examples/nodejs` | `koffi` | MPL-2.0 | Node.js FFI loader (installed separately via `npm install`) |
| `examples/java` | `net.java.dev.jna:jna` | Apache-2.0 / LGPL-2.1+ dual-licensed | Java Native Access (used under the Apache-2.0 option) |
| `examples/csharp` / `python` / `go` / `delphi` | Standard-library FFI | — | Zero third-party runtime dependencies |

---

*Updated for Hufu (虎符) v1.2.1 — Last updated: 2026*
