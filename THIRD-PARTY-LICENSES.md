# Third-Party License Notices

English / [中文](THIRD-PARTY-LICENSES.zh.md)

This document lists all third-party dependencies of the **Hufu (虎符)** project and their license notices, as required by their respective licenses.

---

## License Election: ed25519-dalek

The `ed25519-dalek` crate is triple-licensed under **BSD-3-Clause / MIT / Apache-2.0**.
For this project, we elect the **MIT License**.

---

## 1. MIT / Apache-2.0 Dual-Licensed Dependencies

The following dependencies are dual-licensed under the **Apache License, Version 2.0** and the **MIT License**. You may use either license.

### 1.1 Core Cryptography & Security

| Crate | Version |
|-------|---------|
| aes-gcm | 0.10.3 |
| argon2 | 0.5.3 |
| sha2 | 0.10.9 |
| ed25519-dalek | 2.2.0 (MIT elected) |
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

### 1.2 Serialization & Data

| Crate | Version |
|-------|---------|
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

### 1.3 Random & Number

| Crate | Version |
|-------|---------|
| rand | 0.8.8 |
| rand_chacha | 0.3.1 |
| rand_core | 0.6.4 |
| getrandom | 0.4.3 |

### 1.4 Error Handling & Utilities

| Crate | Version |
|-------|---------|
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

### 1.5 CLI & Parsing

| Crate | Version |
|-------|---------|
| clap | 4.6.6 |
| clap_builder | 4.6.6 |
| clap_derive | 4.6.4 |
| clap_lex | 1.1.0 |
| heck | 0.5.0 |
| strsim | 0.11.1 |
| unicode-segmentation | 1.13.3 |

### 1.6 Async & Network

| Crate | Version |
|-------|---------|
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

### 1.7 Time & Date

| Crate | Version |
|-------|---------|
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

### 1.8 Image Processing

| Crate | Version |
|-------|---------|
| image | 0.25.10 |
| png | 0.18.1 |
| tiff | 0.11.3 |
| ico | 0.5.0 |
| jpeg-decoder | - |
| fdeflate | 0.3.7 |
| flate2 | 1.1.9 |
| miniz_oxide | 0.8.9 |
| crc32fast | 1.5.1 |
| weezl | 0.1.12 |
| color_quant | - |

### 1.9 Tauri Ecosystem

| Crate | Version |
|-------|---------|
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

### 1.10 Windowing & UI (Cross-Platform)

| Crate | Version |
|-------|---------|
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

### 1.11 Windows Platform

| Crate | Version |
|-------|---------|
| windows | 0.61.3 |
| windows-core | 0.62.2 |
| windows-collections | 0.2.0 |
| windows-future | 0.2.1 |
| windows-implement | 0.60.2 |
| windows-interface | 0.59.3 |
| windows-link | 0.2.1 |
| windows-numerics | 0.2.0 |
| windows-result | 0.4.1 |
| windows-strings | 0.3.1 |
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

### 1.12 macOS Platform

| Crate | Version |
|-------|---------|
| core-foundation | 0.10.1 |
| core-foundation-sys | 0.8.7 |
| core-graphics | 0.25.0 |
| core-graphics-types | 0.2.0 |
| objc2 | 0.6.4 |
| objc2-encode | 4.1.0 |
| objc2-app-kit | 0.3.2 |
| objc2-cloud-kit | 0.3.2 |
| objc2-core-data | 0.3.2 |
| objc2-core-foundation | 0.3.2 |
| objc2-core-graphics | 0.3.2 |
| objc2-core-image | 0.3.2 |
| objc2-core-location | 0.3.2 |
| objc2-core-text | 0.3.2 |
| objc2-foundation | 0.3.2 |
| objc2-io-surface | 0.3.2 |
| objc2-quartz-core | 0.3.2 |
| objc2-ui-kit | 0.3.2 |
| objc2-user-notifications | 0.3.2 |
| objc2-web-kit | 0.3.2 |
| block2 | 0.6.2 |
| dispatch2 | 0.3.1 |
| embed_plist | 1.2.2 |
| swift-rs | 1.0.8 |

### 1.13 Linux Platform

| Crate | Version |
|-------|---------|
| x11 | 2.21.0 |
| x11-dl | 2.21.0 |
| x11rb | 0.13.2 |
| x11rb-protocol | 0.13.2 |
| wayland-backend | 0.3.17 |
| wayland-client | 0.31.15 |
| wayland-protocols | 0.32.13 |
| wayland-protocols-wlr | 0.3.12 |
| wayland-scanner | 0.31.11 |
| wayland-sys | 0.31.11 |
| dbus | 0.9.12 |
| linux-raw-sys | 0.12.1 |
| rustix | 1.1.4 |

### 1.14 WebAssembly

| Crate | Version |
|-------|---------|
| js-sys | 0.3.104 |
| web-sys | 0.3.104 |
| wasm-bindgen | 0.2.127 |
| wasm-bindgen-futures | 0.4.77 |
| wasm-bindgen-macro | 0.2.127 |
| wasm-bindgen-macro-support | 0.2.127 |
| wasm-bindgen-shared | 0.2.127 |
| wasm-streams | 0.5.0 |

### 1.15 Build & Proc-Macro

| Crate | Version |
|-------|---------|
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
| find-msvc-tools | 0.1.11 |
| tauri-winres | 0.3.6 |

### 1.16 Other

| Crate | Version |
|-------|---------|
| bitflags | 1.3.2 |
| bit-set | 0.8.0 |
| bit-vec | 0.8.0 |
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
| foldhash | 0.2.0 |
| siphasher | 1.0.3 |
| portable-atomic | 1.15.0 |
| portable-atomic-util | 0.2.7 |
| crunchy | 0.2.4 |
| ppv-lite86 | 0.2.21 |
| typenum | 1.20.1 |
| generic-array | 0.14.7 |
| inout | 0.1.4 |
| cipher | 0.4.4 |
| aead | 0.5.2 |
| aes | 0.8.4 |
| ctr | 0.9.2 |
| ghash | 0.5.1 |
| polyval | 0.6.2 |
| block-buffer | 0.10.4 |
| opaque-debug | 0.3.1 |
| cpufeatures | 0.2.17 |
| adler2 | 2.0.1 |
| simd-adler32 | 0.3.10 |
| png | 0.18.1 |
| png | 0.17.16 |
| gif | 0.13.1 |
| qoi | 0.4.1 |
| exr | 1.73.0 |
| rgb | 0.8.50 |
| bytemuck | 1.25.2 |
| half | 2.7.1 |
| miniz_oxide | 0.8.9 |
| inflate | 0.4.5 |
| deflate | 1.0.0 |
| color_quant | 1.1.0 |
| nom | 8.0.0 |
| memoffset | 0.9.1 |
| autocfg | 1.5.1 |
| libc | 0.2.189 |
| errno | 0.3.14 |
| error-code | 3.4.0 |
| libloading | 0.7.4 |
| dlopen2 | 0.8.2 |
| dlopen2_derive | 0.4.3 |
| pkg-config | 0.3.34 |
| vcpkg | 0.2.15 |
| cc | 1.4.4 |
| foreign-types | 0.5.0 |
| foreign-types-shared | 0.3.1 |
| foreign-types-macros | 0.2.4 |
| phf | 0.13.1 |
| phf_codegen | 0.13.1 |
| phf_generator | 0.13.1 |
| phf_macros | 0.13.1 |
| phf_shared | 0.13.1 |
| precomputed-hash | 0.1.1 |
| string_cache | 0.9.0 |
| string_cache_codegen | 0.6.1 |
| tendril | 0.5.1 |
| markup5ever | 0.38.0 |
| html5ever | 0.38.0 |
| selectors | 0.36.1 |
| servo_arc | 0.4.3 |
| cssparser | 0.36.0 |
| cssparser-macros | 0.6.1 |
| dom_query | 0.27.0 |
| new_debug_unreachable | 1.0.6 |
| gethostname | 1.1.0 |
| option-ext | 0.2.0 |
| dirs | 6.0.0 |
| dirs-sys | 0.5.0 |
| redox_syscall | 0.5.18 |
| redox_users | 0.5.2 |
| libredox | 0.1.20 |
| os_pipe | 1.2.3 |
| quick-error | 2.0.1 |
| keyboard-types | 0.7.0 |
| urlpattern | 0.3.0 |
| http | 1.5.0 |
| cookie | 0.18.2 |
| idna | 1.1.0 |
| idna_adapter | 1.2.2 |
| utf8parse | 0.2.2 |
| utf8_iter | 1.0.4 |
| json-patch | 3.0.1 |
| jsonptr | 0.6.3 |
| petgraph | 0.8.3 |
| fixedbitset | 0.5.7 |
| combine | 4.6.8 |
| rustc_version | 0.4.1 |
| rustc-hash | 2.1.3 |
| ctor | 0.8.0 |
| ctor-proc-macro | 0.0.7 |
| dtor | 0.3.0 |
| dtor-proc-macro | 0.0.6 |
| downcast-rs | 1.2.1 |
| ref-cast | 1.0.27 |
| ref-cast-impl | 1.0.27 |
| field-offset | 0.3.6 |
| anstream | 1.0.0 |
| anstyle | 1.0.14 |
| anstyle-parse | 1.0.0 |
| anstyle-query | 1.1.5 |
| anstyle-wincon | 3.0.11 |
| colorchoice | 1.0.5 |
| is_terminal_polyfill | 1.70.2 |
| ident_case | 1.0.1 |
| memoffset | 0.9.1 |
| pxfm | 0.1.30 |
| tree_magic_mini | 3.2.2 |
| brotli | 8.0.4 |
| brotli-decompressor | 5.0.3 |
| alloc-no-stdlib | 2.0.4 |
| alloc-stdlib | 0.2.4 |
| bs58 | 0.5.1 |
| bumpalo | 3.20.3 |
| atomic-waker | 1.1.2 |
| ryu | 1.0.18 |
| match_cfg | - |
| nix | 0.29.0 |
| r-efi | 5.3.0 |
| wasi | 0.11.1 |
| wasip2 | 1.0.4 |
| winapi-i686-pc-windows-gnu | 0.4.0 |
| winapi-x86_64-pc-windows-gnu | 0.4.0 |
| windows_aarch64_gnullvm | 0.52.6 |
| windows_aarch64_msvc | 0.52.6 |
| windows_i686_gnu | 0.42.2 |
| windows_i686_gnullvm | 0.53.1 |
| windows_i686_msvc | 0.52.6 |
| windows_x86_64_gnu | 0.48.5 |
| windows_x86_64_gnullvm | 0.52.6 |
| windows_x86_64_msvc | 0.53.1 |
| once_cell_polyfill | 1.70.2 |
| proc-macro-error | 1.0.4 |
| proc-macro-error-attr | 1.0.4 |
| proc-macro-crate | 1.3.1 |
| zerocopy | 0.8.56 |
| zerocopy-derive | 0.8.56 |
| defmt | 1.1.1 |
| defmt-macros | 1.1.1 |
| defmt-parser | 1.0.0 |
| zmij | 1.0.23 |
| zune-core | 0.5.3 |
| zune-jpeg | 0.5.15 |
| moxcms | 0.8.1 |
| potential_utf | 0.1.6 |
| yoke | 0.8.3 |
| yoke-derive | 0.8.2 |
| zerofrom | 0.1.8 |
| zerofrom-derive | 0.1.7 |
| zerotrie | 0.2.5 |
| zerovec | 0.11.8 |
| zerovec-derive | 0.11.6 |
| litemap | 0.8.3 |
| tinystr | 0.8.4 |
| writeable | 0.6.4 |
| tinyvec | 1.12.0 |
| tinyvec_macros | 0.1.1 |
| android_system_properties | 0.1.6 |
| ndk | 0.9.0 |
| ndk-sys | 0.6.0 |
| jni | 0.21.1 |
| jni-sys | 0.4.1 |
| jni-sys-macros | 0.4.1 |
| displaydoc | 0.2.7 |
| derive_more | 2.1.1 |
| derive_more-impl | 2.1.1 |
| darling | 0.23.0 |
| darling_core | 0.23.0 |
| darling_macro | 0.23.0 |

---

## 2. MIT-Only Dependencies

The following dependencies are licensed under the **MIT License** only.

| Crate | Version | Purpose |
|-------|---------|---------|
| wmi | 0.14.5 | Windows WMI interface |
| winreg | 0.55.0 | Windows Registry access |
| cssparser | 0.36.0 | CSS parsing (from Servo) |
| cssparser-macros | 0.6.1 | CSS parser proc macros |
| dom_query | 0.27.0 | DOM querying |
| markup5ever | 0.38.0 | HTML/XML markup parsing |
| html5ever | 0.38.0 | HTML5 parser |
| servo_arc | 0.4.3 | Servo reference-counted arcs |
| string_cache | 0.9.0 | Interned strings |
| string_cache_codegen | 0.6.1 | String cache codegen |
| tendril | 0.5.1 | Efficient string tendrils |
| xml-rs | - | XML parsing |
| brotli | 8.0.4 | Brotli compression |
| brotli-decompressor | 5.0.3 | Brotli decompression |
| alloc-no-stdlib | 2.0.4 | No-stdlib allocation |
| alloc-stdlib | 0.2.4 | Stdlib allocation |
| nom | 8.0.0 | Parser combinators |
| combine | 4.6.8 | Parser combinators |
| json-patch | 3.0.1 | JSON Patch (RFC 6902) |
| jsonptr | 0.6.3 | JSON Pointer (RFC 6901) |
| petgraph | 0.8.3 | Graph data structure |
| fixedbitset | 0.5.7 | Fixed-size bitset |
| urlpattern | 0.3.0 | URL Pattern |
| idna | 1.1.0 | Internationalized domain names |
| idna_adapter | 1.2.2 | IDNA adapter |

### MIT License Text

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

## 3. Apache License 2.0

The following dependencies are licensed under the **Apache License, Version 2.0** only.

| Crate | Version | Purpose |
|-------|---------|---------|
| android_system_properties | 0.1.6 | Android system properties |

### Apache License 2.0 Text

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
that entity. For the purposes of this definition, "control" means (i) the
power, direct or indirect, to cause the direction or management of such
entity, whether by contract or otherwise, or (ii) ownership of fifty
percent (50%) or more of the outstanding shares, or (iii) beneficial
ownership of such entity.
"You" (or "Your") shall mean an individual or Legal Entity exercising
permissions granted by this License.
"Source" form shall mean the preferred form for making modifications,
including but not limited to software source code, documentation source,
and configuration files.
"Object" form shall mean any form resulting from mechanical transformation
or translation of a Source form, including but not limited to compiled
object code, generated documentation, and conversions to other media types.
"Work" shall mean the work of authorship, whether in Source or Object form,
made available under the License, as indicated by a copyright notice that
is included in or attached to the work.
"Derivative Works" shall mean any work, whether in Source or Object form,
that is based on (or derived from) the Work and for which the editorial
revisions, annotations, elaborations, or other modifications represent,
as a whole, an original work of authorship. For the purposes of this
License, Derivative Works shall not include works that remain separable
from, or merely link (or bind by name) to the interfaces of, the Work and
Derivative Works thereof.
"Contribution" shall mean any work of authorship, including the original
version of the Work and any modifications or additions to that Work or
Derivative Works thereof, that is intentionally submitted to the Licensor
for inclusion in the Work by the copyright owner or by an individual or
Legal Entity authorized to submit on behalf of the copyright owner.
"Contributor" shall mean Licensor and any individual or Legal Entity on
behalf of whom a Contribution has been received by the Licensor and
subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of this
License, each Contributor hereby grants to You a perpetual, worldwide,
non-exclusive, no-charge, royalty-free, irrevocable copyright license to
reproduce, prepare Derivative Works of, publicly display, publicly perform,
sublicense, and distribute the Work and such Derivative Works in Source or
Object form.

3. Grant of Patent License. Subject to the terms and conditions of this
License, each Contributor hereby grants to You a perpetual, worldwide,
non-exclusive, no-charge, royalty-free, irrevocable patent license to make,
have made, use, offer to sell, sell, import, and otherwise transfer the Work,
where such license applies only to those patent claims licensable by such
Contributor that are necessarily infringed by their Contribution(s) alone or
by combination of their Contribution(s) with the Work to which such
Contribution(s) was submitted.

4. Redistribution. You may reproduce and distribute copies of the Work or
Derivative Works thereof in any medium, with or without modifications, and in
Source or Object form, provided that You meet the following conditions:
(a) You must give any other recipients of the Work or Derivative Works a
    copy of this License; and
(b) You must cause any modified files to carry prominent notices stating
    that You changed the files; and
(c) You must retain, in the Source form of any Derivative Works that You
    distribute, all copyright, patent, trademark, and attribution notices from
    the Source form of the Work, excluding those notices that do not pertain
    to any part of the Derivative Works; and
(d) If the Work includes a "NOTICE" text file as part of its distribution,
    then any Derivative Works that You distribute must include a readable copy
    of the attribution notices contained within such NOTICE file, excluding
    any notices that do not pertain to any part of the Derivative Works, in
    at least one of the following places: within a NOTICE text file
    distributed as part of the Derivative Works; within the Source form or
    documentation, if provided along with the Derivative Works; or, within a
    display generated by the Derivative Works, if and wherever such
    third-party notices normally appear. The contents of the NOTICE file are
    for informational purposes only and do not modify the License. You may add
    Your own attribution notices within Derivative Works that You distribute,
    alongside or as an addendum to the NOTICE text from the Work, provided
    that such additional attribution notices cannot be construed as modifying
    the License.
You may add Your own copyright statement to Your modifications and may
provide additional or different license terms and conditions for use,
reproduction, or distribution of Your modifications, or for any such
Derivative Works as a whole, provided Your use, reproduction, and
distribution of the Work otherwise complies with the conditions stated in
this License.

5. Submission of Contributions. Unless You explicitly state otherwise, any
Contribution intentionally submitted for inclusion in the Work by You to the
Licensor shall be under the terms and conditions of this License, without
any additional terms or conditions. Notwithstanding the above, nothing herein
shall supersede or modify the terms of any separate license agreement you may
have executed with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade names,
trademarks, service marks, or product names of the Licensor, except as
required for reasonable and customary use in describing the origin of the Work
and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or agreed to in
writing, Licensor provides the Work (and each Contributor provides its
Contributions) on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
KIND, either express or implied, including, without limitation, any warranties
or conditions of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
PARTICULAR PURPOSE. You are solely responsible for determining the
appropriateness of using or redistributing the Work and assume any risks
associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory, whether in
tort (including negligence), contract, or otherwise, unless required by
applicable law (such as deliberate and grossly negligent acts) or agreed to in
writing, shall any Contributor be liable to You for damages, including any
direct, indirect, special, incidental, or consequential damages of any
character arising as a result of this License or out of the use or inability
to use the Work (including but not limited to damages for loss of goodwill,
work stoppage, computer failure or malfunction, or any and all other
commercial damages or losses), even if such Contributor has been advised of
the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing the Work
or Derivative Works thereof, You may choose to offer, and charge a fee for,
acceptance of support, warranty, indemnity, or other liability obligations
and/or rights consistent with this License. However, in accepting such
obligations, You may act only on Your own behalf and on Your sole
responsibility, not on behalf of any other Contributor, and only if You agree
to indemnify, defend, and hold each Contributor harmless for any liability
incurred by, or claims asserted against, such Contributor by reason of your
accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS
```

---

## 4. MPL-2.0 Dependencies (Mozilla Public License 2.0)

The following dependencies are licensed under the **Mozilla Public License, Version 2.0**.

| Crate | Version | Purpose |
|-------|---------|---------|
| cfb | 0.7.3 | COM Structured Storage (used by plist) |
| wl-clipboard-rs | 0.9.3 | Wayland clipboard access (Linux only) |

### MPL-2.0 Notice

This product includes software developed by the Mozilla Foundation and its contributors.

The `cfb` and `wl-clipboard-rs` crates are licensed under the **Mozilla Public License, Version 2.0**. A copy of the license is available at https://mozilla.org/MPL/2.0/.

```
Mozilla Public License Version 2.0
==================================

1. Definitions
--------------
1.1. "Contributor"
    means each individual or legal entity that creates, contributes to
    the creation of, or owns Covered Software.

1.2. "Contributor Version"
    means the combination of the Contributions of others (if any) used
    by a Contributor and that particular Contributor's Contribution.

1.3. "Contribution"
    means Covered Software of a particular Contributor.

1.4. "Covered Software"
    means Source Code Form to which the initial Contributor has attached
    the notice in Exhibit A, the Executable Form of such Source Code
    Form, and Modifications of such Source Code Form, in each case
    including portions thereof.

1.5. "Incompatible With Secondary Licenses"
    means (a) that the initial Contributor has attached the notice
    described in Exhibit B to the Covered Software; or (b) that the
    Covered Software was made available under the terms of version
    1.1 or earlier of the License, but not also under the terms of a
    Secondary License.

1.6. "Executable Form"
    means any form of the work other than Source Code Form.

1.7. "Larger Work"
    means a work that combines Covered Software with other material, in
    a separate file or files, that is not Covered Software.

1.8. "License"
    means this document.

1.9. "Licensable"
    means having the right to grant, to the maximum extent possible,
    whether at the time of the initial grant or subsequently, any and
    all of the rights conveyed by this License.

1.10. "Modifications"
    means any of the following:
    (a) any file in Source Code Form that results from an addition to,
        deletion from, or modification of the contents of Covered
        Software; or
    (b) any new file in Source Code Form that contains any Covered
        Software.

1.11. "Patent Claims" of a Contributor
    means any patent claim(s), including without limitation, method,
    process, and apparatus claims, in any patent Licensable by such
    Contributor that would be infringed, but for the grant of the
    License, by the making, using, selling, offering for sale, having
    made, import, or transfer of either its Contributions or its
    Contributor Version.

1.12. "Secondary License"
    means either the GNU General Public License, Version 2.0, the GNU
    Lesser General Public License, Version 2.1, the GNU Affero General
    Public License, Version 3.0, or any later versions of those
    licenses.

1.13. "Source Code Form"
    means the form of the work preferred for making modifications.

1.14. "You" (or "Your")
    means an individual or a legal entity exercising rights under this
    License. For legal entities, "You" includes any entity that
    controls, is controlled by, or is under common control with You. For
    purposes of this definition, "control" means (a) the power, direct
    or indirect, to cause the direction or management of such entity,
    whether by contract or otherwise, or (b) ownership of more than
    fifty percent (50%) of the outstanding shares or beneficial
    ownership of such entity.

2. License Grants and Conditions
--------------------------------
2.1. Grants
Each Contributor hereby grants You a world-wide, royalty-free,
non-exclusive license:
(a) under intellectual property rights (other than patent or trademark)
    Licensable by such Contributor to use, reproduce, make available,
    modify, display, perform, distribute, and otherwise exploit its
    Contributions, either on an unmodified basis, with Modifications, or
    as part of a Larger Work; and
(b) under Patent Claims of such Contributor to make, use, sell, offer
    for sale, have made, import, and otherwise transfer either its
    Contributions or its Contributor Version.

2.2. Effective Date
The licenses granted in Section 2.1 with respect to any Contribution
become effective for each Contribution on the date the Contributor first
distributes such Contribution.

2.3. Limitations on Grant Scope
The licenses granted in this Section 2 are the only rights granted under
this License. No additional rights or licenses will be implied from the
distribution or licensing of Covered Software under this License.
Notwithstanding Section 2.1(b) above, no patent license is granted by a
Contributor:
(a) for any code that a Contributor has removed from Covered Software;
    or
(b) for infringements caused by: (i) Your and any other third party's
    modifications of Covered Software, or (ii) the combination of its
    Contributions with other software (except as part of its Contributor
    Version); or
(c) under Patent Claims infringed by Covered Software in the absence of
    its Contributions.
This License does not grant any rights in the trademarks, service marks,
or logos of any Contributor (except as may be necessary to comply with
the notice requirements in Section 3.4).

2.4. Subsequent Licenses
No Contributor makes additional grants as a result of Your choice to
distribute the Covered Software under a subsequent version of this
License (see Section 10.2) or under the terms of a Secondary License (if
permitted under the terms of Section 3.3).

2.5. Representation
Each Contributor represents that the Contributor believes its
Contributions are its original creation(s) or it has sufficient rights
to grant the rights to its Contributions conveyed by this License.

2.6. Fair Use
This License is not intended to limit any rights You have under
applicable copyright doctrines of fair use, fair dealing, or other
equivalents.

2.7. Conditions
Sections 3.1, 3.2, 3.3, and 3.4 are conditions of the licenses granted
in Section 2.1.

3. Responsibilities
-------------------
3.1. Distribution of Source Form
All distribution of Covered Software in Source Code Form, including any
Modifications that You create or to which You contribute, must be under
the terms of this License. You must inform recipients that the Source
Code Form of the Covered Software is governed by the terms of this
License, and how they can obtain a copy of this License. You may not
attempt to alter or restrict the recipients' rights in the Source Code
Form.

3.2. Distribution of Executable Form
If You distribute Covered Software in Executable Form then:
(a) such Covered Software must also be made available in Source Code
    Form, as described in Section 3.1, and You must inform recipients of
    the Executable Form how they can obtain a copy of such Source Code
    Form by reasonable means in a timely manner, at a charge no more
    than the cost of distribution to the recipient; and
(b) You may distribute such Executable Form under the terms of this
    License, or sublicense it under different terms, provided that the
    license for the Executable Form does not attempt to limit or alter
    the recipients' rights in the Source Code Form under this License.

3.3. Distribution of a Larger Work
You may create and distribute a Larger Work under terms of Your choice,
provided that You also comply with the requirements of this License for
the Covered Software. If the Larger Work is a combination of Covered
Software with a work governed by one or more Secondary Licenses, and the
Covered Software is not Incompatible With Secondary Licenses, this
License permits You to additionally distribute such Covered Software
under the terms of such Secondary License(s), so that the recipient of
the Larger Work may, at their option, further distribute the Covered
Software under the terms of either this License or such Secondary
License(s).

3.4. Notices
You may not remove or alter the substance of any license notices
(including copyright notices, patent notices, disclaimers of warranty, or
limitations of liability) contained within the Source Code Form of the
Covered Software, except that You may alter any license notices to the
extent required to remedy known factual inaccuracies.

3.5. Application of Additional Terms
You may choose to offer, and to charge a fee for, warranty, support,
indemnity or liability obligations to one or more recipients of Covered
Software. However, You may do so only on Your own behalf, and not on
behalf of any Contributor. You must make it absolutely clear that any
such warranty, support, indemnity, or liability obligation is offered by
You alone, and You hereby agree to indemnify every Contributor for any
liability incurred by such Contributor as a result of warranty, support,
indemnity or liability terms You offer. You may include additional
disclaimers of warranty and limitations of liability specific to any
jurisdiction.

4. Inability to Comply Due to Statute or Regulation
---------------------------------------------------
If it is impossible for You to comply with any of the terms of this
License with respect to some or all of the Covered Software due to
statute, judicial order, or regulation then You must: (a) comply with the
terms of this License to the maximum extent possible; and (b) describe
the limitations and the code they affect. Such description must be placed
in a text file included with all distributions of the Covered Software
under the name "LEGAL", and included in the package. Except to the extent
prohibited by statute or regulation, such description must be
sufficiently detailed for a recipient of ordinary skill to be able to
understand it.

5. Termination
--------------
5.1. The rights granted under this License will terminate automatically if
You fail to comply with any of its terms. However, if You become
compliant, then the rights granted under this License from a particular
Contributor are reinstated (a) provisionally, unless and until such
Contributor explicitly and finally terminates Your grants, and (b) on an
ongoing basis, if such Contributor fails to notify You of the
non-compliance by some reasonable means prior to 60 days after You have
come back into compliance. Moreover, Your grants from a particular
Contributor are reinstated on an ongoing basis if such Contributor
notifies You of the non-compliance by some reasonable means, this is the
first time You have received notice of non-compliance with this License
from such Contributor, and You become compliant prior to 30 days after
Your receipt of the notice.

5.2. If You initiate litigation against any entity by asserting a patent
infringement claim (excluding declaratory judgment actions,
counter-claims, and cross-claims) alleging that a Contributor Version
directly or indirectly infringes any patent, then the rights granted to
You by any and all Contributors for the Covered Software under Section
2.1 of this License shall terminate.

5.3. In the event of termination under Sections 5.1 or 5.2 above, all
end user license agreements (excluding distributors and resellers) which
have been validly granted by You or Your distributors under this License
prior to termination shall survive termination.

************************************************************************
*                                                                      *
*  6. Disclaimer of Warranty                                           *
*  -------------------------                                           *
*                                                                      *
*  Covered Software is provided under this License on an "as is"       *
*  basis, without warranty of any kind, either expressed, implied, or  *
*  statutory, including, without limitation, warranties that the       *
*  Covered Software is free of defects, merchantable, fit for a        *
*  particular purpose or non-infringing. The entire risk as to the     *
*  quality and performance of the Covered Software is with You.        *
*  Should any Covered Software prove defective in any respect, You     *
*  (not any Contributor) assume the cost of any necessary servicing,   *
*  repair, or correction. This disclaimer of warranty constitutes an   *
*  essential part of this License. No use of any Covered Software is   *
*  authorized under this License except under this disclaimer.         *
*                                                                      *
************************************************************************

************************************************************************
*                                                                      *
*  7. Limitation of Liability                                          *
*  --------------------------                                          *
*                                                                      *
*  Under no circumstances and under no legal theory, whether tort      *
*  (including negligence), contract, or otherwise, shall any           *
*  Contributor, or anyone who distributes Covered Software as          *
*  permitted above, be liable to You for any direct, indirect,         *
*  special, incidental, or consequential damages of any character      *
*  including, without limitation, damages for lost profits, loss of    *
*  goodwill, work stoppage, computer failure or malfunction, or any    *
*  and all other commercial damages or losses, even if such party      *
*  shall have been informed of the possibility of such damages. This   *
*  limitation of liability shall not apply to liability for death or   *
*  personal injury resulting from such party's negligence to the       *
*  extent applicable law prohibits such limitation. Some               *
*  jurisdictions do not allow the exclusion or limitation of           *
*  incidental or consequential damages, so this exclusion and          *
*  limitation may not apply to You.                                    *
*                                                                      *
************************************************************************

8. Litigation
-------------
Any litigation relating to this License may be brought only in the
courts of a jurisdiction where the defendant maintains its principal
place of business and such litigation shall be governed by laws of that
jurisdiction, without reference to its conflict-of-law provisions.
Nothing in this Section shall prevent a party's ability to bring
cross-claims or counter-claims.

9. Miscellaneous
----------------
This License represents the complete agreement concerning the subject
matter hereof. If any provision of this License is held to be
unenforceable, such provision shall be reformed only to the extent
necessary to make it enforceable. Any law or regulation which provides
that the language of a contract shall be construed against the drafter
shall not be used to construe this License against a Contributor.

10. Versions of the License
---------------------------
10.1. New Versions
Mozilla Foundation is the license steward. Except as provided in Section
10.3, no one other than the license steward has the right to modify or
publish new versions of this License. Each version will be given a
distinguishing version number.

10.2. Effect of New Versions
You may distribute the Covered Software under the terms of the version
of the License under which You originally received the Covered Software,
or under the terms of any subsequent version published by the license
steward.

10.3. Modified Versions
If you create software not governed by this License, and you want to
create a new license for such software, you may create and use a
modified version of this License if you rename the license and remove
any references to the name of the license steward (except to note that
such modified license differs from this License).

10.4. Distributing Source Code Form that is Incompatible With Secondary
Licenses
If You choose to distribute Source Code Form that is Incompatible With
Secondary Licenses under the terms of this version of the License, the
notice described in Exhibit B of this License must be attached.

Exhibit A - Source Code Form License Notice
-------------------------------------------
This Source Code Form is subject to the terms of the Mozilla Public
License, v. 2.0. If a copy of the MPL was not distributed with this
file, You can obtain one at http://mozilla.org/MPL/2.0/.
```

---

## 5. LGPL-2.1+ Dependencies (GNU Lesser General Public License)

The following dependencies link to libraries licensed under the **GNU Lesser General Public License, Version 2.1 or later**.

These dependencies are only relevant for **Linux builds** of the Tauri desktop application (the "Generator" GUI). Windows and macOS builds use WebView2/Webkit respectively and are not affected.

| Crate | Version | Linked Library | License |
|-------|---------|----------------|---------|
| glib | 0.18.5 | GLib | LGPL-2.1-or-later |
| glib-macros | 0.18.5 | GLib | LGPL-2.1-or-later |
| glib-sys | 0.18.1 | GLib | LGPL-2.1-or-later |
| gobject-sys | 0.18.0 | GObject | LGPL-2.1-or-later |
| gio | 0.18.4 | GIO | LGPL-2.1-or-later |
| gio-sys | 0.18.1 | GIO | LGPL-2.1-or-later |
| atk | 0.18.2 | ATK | LGPL-2.1-or-later |
| atk-sys | 0.18.2 | ATK | LGPL-2.1-or-later |
| pango | 0.18.3 | Pango | LGPL-2.1-or-later |
| pango-sys | 0.18.0 | Pango | LGPL-2.1-or-later |
| cairo-rs | 0.18.5 | Cairo | LGPL-2.1-or-later / MPL-1.1 |
| cairo-sys-rs | 0.18.2 | Cairo | LGPL-2.1-or-later / MPL-1.1 |
| gdk | 0.18.2 | GDK | LGPL-2.1-or-later |
| gdk-sys | 0.18.2 | GDK | LGPL-2.1-or-later |
| gdk-pixbuf | 0.18.5 | GdkPixbuf | LGPL-2.1-or-later |
| gdk-pixbuf-sys | 0.18.0 | GdkPixbuf | LGPL-2.1-or-later |
| gdkx11 | 0.18.2 | GDK X11 | LGPL-2.1-or-later |
| gdkx11-sys | 0.18.2 | GDK X11 | LGPL-2.1-or-later |
| gdkwayland-sys | 0.18.2 | GDK Wayland | LGPL-2.1-or-later |
| gtk | 0.18.2 | GTK | LGPL-2.1-or-later |
| gtk-sys | 0.18.2 | GTK | LGPL-2.1-or-later |
| gtk3-macros | 0.18.2 | GTK | LGPL-2.1-or-later |
| webkit2gtk | 2.0.2 | WebKitGTK | LGPL-2.1-or-later |
| webkit2gtk-sys | 2.0.2 | WebKitGTK | LGPL-2.1-or-later |
| javascriptcore-rs | 1.1.2 | JavaScriptCore | LGPL-2.1-or-later |
| javascriptcore-rs-sys | 1.1.1 | JavaScriptCore | LGPL-2.1-or-later |
| soup3 | 0.5.0 | libsoup3 | LGPL-2.1-or-later |
| soup3-sys | 0.5.0 | libsoup3 | LGPL-2.1-or-later |
| libappindicator | 0.9.0 | libappindicator | LGPL-2.1-or-later |
| libappindicator-sys | 0.9.0 | libappindicator | LGPL-2.1-or-later |

### LGPL-2.1 Compliance Notes

These C libraries are **dynamically linked** at runtime (the default behavior of the Rust `*-sys` bindings). Under LGPL-2.1:

- ✅ You may use these libraries in proprietary/MIT software via dynamic linking
- ✅ Users must be allowed to replace the LGPL library with a modified version (relinking)
- ✅ You must provide the source code of the LGPL libraries, or a written offer to do so
- ✅ You must include the LGPL-2.1 license text with your distribution

The source code for these LGPL libraries is available from:
- GNOME GitLab: https://gitlab.gnome.org/
- WebKit: https://webkit.org/

### LGPL-2.1 License Notice

```
GNU LESSER GENERAL PUBLIC LICENSE
Version 2.1, February 1999

Copyright (C) 1991, 1999 Free Software Foundation, Inc.
51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA

Everyone is permitted to copy and distribute verbatim copies
of this license document, but changing it is not allowed.

[This is the first released version of the Lesser GPL. It also counts
as the successor of the GNU Library Public License, version 2, hence
the version number 2.1.]

Preamble
--------
The licenses for most software are designed to take away your freedom to
share and change it. By contrast, the GNU General Public Licenses are
intended to guarantee your freedom to share and change free software--to
make sure the software is free for all its users.

This license, the Lesser General Public License, applies to some
specially designated software packages--typically libraries--of the Free
Software Foundation and other authors who decide to use it. You can use
it too, but we suggest you first think carefully about whether this
license or the ordinary General Public License is the better strategy to
use in any particular case, based on the explanations below.

When we speak of free software, we are referring to freedom of use, not
price. Our General Public Licenses are designed to make sure that you
have the freedom to distribute copies of free software (and charge for
this service if you wish); that you receive source code or can get it if
you want it; that you can change the software and use pieces of it in
new free programs; and that you are informed that you can do these
things.

To protect your rights, we need to make restrictions that forbid
distributors to deny you these rights or to ask you to surrender these
rights. These restrictions translate to certain responsibilities for you
if you distribute copies of the library or if you modify it.

For example, if you distribute copies of the library, whether gratis or
for a fee, you must give the recipients all the rights that we gave you.
You must make sure that they, too, receive or can get the source code.
If you link other code with the library, you must provide complete
object files to the recipients, so that they can relink them with the
library after making changes to the library and recompiling it. And you
must show them these terms so they know their rights.

We protect your rights with a two-step method: (1) we copyright the
library, and (2) we offer you this license, which gives you legal
permission to copy, distribute and/or modify the library.

To protect each distributor, we want to make it very clear that there is
no warranty for the free library. Also, if the library is modified by
someone else and passed on, the recipients should know that what they
have is not the original version, so that the original author's
reputation will not be affected by problems that might be introduced by
others.

Finally, software patents pose a constant threat to the existence of any
free program. We wish to make sure that a company cannot effectively
restrict the users of a free program by obtaining a restrictive license
from a patent holder. Therefore, we insist that any patent license
obtained for a version of the library must be consistent with the full
freedom of use specified in this license.

Most GNU software, including some libraries, is covered by the ordinary
GNU General Public License. This license, the GNU Lesser General Public
License, applies to certain designated libraries, and is quite different
from the ordinary General Public License. We use this license for
certain libraries in order to permit linking those libraries into
non-free programs.

When a program is linked with a library, whether statically or using a
shared library, the combination of the two is legally speaking a combined
work, a derivative of the original library. The ordinary General Public
License therefore permits such linking only if the entire combination
fits its criteria of freedom. The Lesser General Public License permits
more lax criteria for linking other code with the library.

We call this license the "Lesser" General Public License because it does
Less to protect the user's freedom than the ordinary General Public
License. It also provides other free software developers Less of an
advantage over competing non-free programs. These disadvantages are the
reason we use the ordinary General Public License for many libraries.
However, the Lesser license provides advantages in certain special
circumstances.

For example, on rare occasions, there may be a special need to encourage
the widest possible use of a certain library, so that it becomes a
de-facto standard. To achieve this, non-free programs must be allowed to
use the library. A more frequent case is that a free library does the
same job as widely used non-free libraries. In this case, there is
little to gain by limiting the free library to free software only, so we
use the Lesser General Public License.

In other cases, permission to use a particular library in non-free
programs enables a greater number of people to use a large body of free
software. For example, permission to use the GNU C Library in non-free
programs enables many more people to use the whole GNU operating system,
as well as its variant, the GNU/Linux operating system.

Although the Lesser General Public License is Less protective of the
users' freedom, it does ensure that the user of a program that is linked
with the Library has the freedom and the wherewithal to run that program
using a modified version of the Library.

The precise terms and conditions for copying, distribution and
modification follow. For the full text, see:
https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html
```

---

## 6. Unicode-3.0 Dependencies

The following dependencies are licensed under the **Unicode License v3**.

| Crate | Version | Purpose |
|-------|---------|---------|
| icu_collections | 2.3.0 | ICU4X collections |
| icu_locale_core | 2.3.0 | ICU4X locale |
| icu_normalizer | 2.3.0 | ICU4X normalization |
| icu_normalizer_data | 2.3.0 | ICU4X normalization data |
| icu_properties | 2.3.0 | ICU4X properties |
| icu_properties_data | 2.3.0 | ICU4X properties data |
| icu_provider | 2.3.1 | ICU4X data provider |
| potential_utf | 0.1.6 | Potential UTF types |
| yoke | 0.8.3 | Zero-copy deserialization |
| yoke-derive | 0.8.2 | Yoke derive macros |
| zerofrom | 0.1.8 | Zero-copy from |
| zerofrom-derive | 0.1.7 | Zerofrom derive macros |
| zerotrie | 0.2.5 | Zero-copy trie |
| zerovec | 0.11.8 | Zero-copy vector |
| zerovec-derive | 0.11.6 | Zerovec derive macros |
| litemap | 0.8.3 | Lightweight map |
| tinystr | 0.8.4 | Tiny ASCII strings |
| writeable | 0.6.4 | Writeable trait |
| potential_utf | 0.1.6 | Potential UTF types |

### Unicode License v3

```
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2023 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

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
THIRD PARTY RIGHTS. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS
INCLUDED IN THIS NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT
OR CONSEQUENTIAL DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS
OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR
OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THE DATA FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or
other dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```

---

## 7. BSD-3-Clause Dependencies

| Crate | Version | License |
|-------|---------|---------|
| ed25519-dalek | 2.2.0 | BSD-3-Clause / MIT / Apache-2.0 (MIT elected, see above) |

### Note
The `ed25519-dalek` crate offers a triple license. This project elects to use it under the **MIT License**. See the "License Election" section above.

---

## Summary

| License Category | Count | Copyleft? | Action Required |
|-----------------|-------|-----------|-----------------|
| MIT / Apache-2.0 | ~280+ | No | Preserve copyright notices |
| MIT only | ~25+ | No | Preserve copyright notices |
| MPL-2.0 | 2 | File-level | Preserve MPL notice |
| LGPL-2.1+ | 30+ (Linux only) | Library-level | Dynamic linking + source offer |
| Unicode-3.0 | 19 | No | Preserve copyright notice |
| BSD-3-Clause | 1 (MIT elected) | No | Preserve copyright notice |

**No GPL dependencies found.** All dependencies are compatible with the project's MIT license.

---

*Generated for Hufu (虎符) v1.1.0 — Last updated: 2026*
