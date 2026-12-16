# Third-Party Notices and Provenance

Lutara itself is dual-licensed under `MIT OR Apache-2.0` (`LICENSE-MIT` and `LICENSE-APACHE`).
This document summarizes third-party font fixtures, independently authored assets, direct crate licenses, transitive provenance records, and open licensing gates.

## 1. Included Font Fixtures

Font fixtures live outside Lutara library binaries or are explicitly scoped to example and test verification so applications keep control over embedded font payloads:

- **IBM Plex Sans Text (`v6.4.2`, commit `242c4cccd37e87985a5337815c99b960ef13c65c`):**
  - Path: `research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf` (`202,284` bytes, SHA-256 `4abc4919d313b56a5e3ffdb249ed2450392a5df21478aa4e25ff23901398b1fb`).
  - License: SIL Open Font License 1.1 (`OFL-1.1`), `Copyright © 2017 IBM Corp. with Reserved Font Name "Plex"`.
  - License text: [IBM Plex LICENSE.txt](../../research/benchmarks/foundation-input-review/font/LICENSE.txt) (`SHA256SUMS` in the same folder).
  - Redistribution condition: preserve IBM's copyright notice and OFL-1.1 text when redistributing the font; do not use Reserved Font Name `"Plex"` on modified versions without explicit permission.

- **Noto Sans Arabic Variable (`Version 2.012`, external pinned test fixture):**
  - Path: `research/fixtures/arabic-font/NotoSansArabic-vf.ttf` (`844,676` bytes, SHA-256 `63111b5b2e074dd48cc67692e0a2726d86ee94c1c37fe8598257b7b4e87e869e`).
  - License: SIL Open Font License 1.1 (`OFL-1.1`), `Copyright 2022 The Noto Project Authors (https://github.com/notofonts/arabic)`.
  - License text: [Noto Sans Arabic OFL.txt](../../research/fixtures/arabic-font/OFL.txt) (`SHA256SUMS` in the same folder).
  - Usage boundary: loaded explicitly at runtime via `TextEngine::with_fallbacks` in RTL fallback tests; never embedded into default production binaries.

## 2. Independently Authored Assets and Fixtures

The following repository assets were authored independently for Lutara under `MIT OR Apache-2.0`:

- GPU shaders: `crates/lutara-render-gpu/src/{vertex,quad,glass,accent}.wgsl`
- Vector-free geometric UI icons rendered via `crates/lutara-ui/src/ui/` (`crates/lutara-ui/src/ui/visual_paint.rs`)
- Procedural example illustration pixel array: `examples/shared/landscape.rs`
- Phase 2A counter golden captures (`research/benchmarks/lutara-cpu-foundation/screenshots/{before,after}.{ppm,png}`)
- Curated showcase captures (`docs/assets/*.png` and lossless `docs/assets/showcase/*.webp`)

### Phase 4D.0 and Phase 7A.1 distribution provenance

- All 7 workspace crates (`lutara`, `lutara-core`, `lutara-ui`, `lutara-editor`, `lutara-render-cpu`, `lutara-render-gpu`, `lutara-platform`) ship identical `LICENSE-MIT` and `LICENSE-APACHE` files inside every `.crate` package archive; `lutara` and `lutara-platform` also bundle `THIRD_PARTY_NOTICES.md` and `BSL-1.0-LICENSE`.
- Published `.crate` packages exclude `docs/**`, `examples/**`, `research/**`, `tests/**`, `tools/**`, `website/**`, and internal phase harnesses so no third-party font files (`IBMPlexSans-Text.ttf`, `NotoSansArabic-vf.ttf`) or large showcase captures are redistributed inside crates.io tarballs.
- Phase 4D.0 multi-font verification (`src/phase4d0.rs`) optionally loads system-installed `Liberation{Sans,Serif,Mono}` fonts (SIL OFL-1.1) at runtime via `TextEngine::load_font` with graceful fallback to the pinned test fixture; no external fonts are bundled into Lutara.
- Zero external dependencies were added in Phase 4D.0 or Phase 7A.1 (`327` locked external registry pins in published `0.1.0-dev.2`; the unreleased Windows native development baseline adds owner-approved `range-alloc =0.1.5` and `accesskit_windows =0.35.3` -> `329` locked external registry pins, plus locked Windows `BSL-1.0` `clipboard-win =5.5.0` / `error-code =3.4.0` under `native-clipboard`). Full PNG, JPEG, WebP, and SVG document decoders remain approval-gated (MPL-2.0 `resvg` remains rejected for Lutara core), and macOS `dispatch 0.2.0` remains an open license blocker.

## 3. Pinned Direct Crate Dependencies

Exact pins and resolved graph ledger live in `Cargo.toml`, `Cargo.lock`, [research/provenance/approved-phase3j-pins.tsv](../../research/provenance/approved-phase3j-pins.tsv), [research/provenance/verified-archives.tsv](../../research/provenance/verified-archives.tsv), and [research/provenance/license-provenance.tsv](../../research/provenance/license-provenance.tsv).

| Direct crate | Pinned version | Enabled features | Declared SPDX / terms | Notice notes |
| --- | --- | --- | --- | --- |
| `taffy` | `=0.15.1` | `std`, `flexbox` (defaults off) | `MIT` | Archive omits `LICENSE`; verified upstream notice (`Copyright (c) 2018 Visly Inc.`, `Copyright (c) 2026 Taffy Authors`) preserved in [taffy-0.15.1-LICENSE](../../research/provenance/taffy-0.15.1-LICENSE). |
| `unicode-segmentation` | `=1.14.0` | default (`0` extra deps) | `MIT OR Apache-2.0` | Verified archive SHA-256 `8d309bcbf7a8c8c9b320728bfe9b8c49c0f177e26fd5bff47528db4cb7df8ddc`. |
| `tiny-skia` | `=0.12.0` | `std` (`cpu-headless` / `desktop-cpu`) | `BSD-3-Clause` | Preserve BSD-3-Clause conditions and upstream Skia attribution in binary distributions. |
| `cosmic-text` | `=0.19.0` | `std`, `swash` | `MIT OR Apache-2.0` | Includes fontdb/HarfRust/Skrifa/Unicode tables; `unicode-linebreak` derived data carries Unicode terms. |
| `winit` | `=0.30.13` | `rwh_06` (+ `x11`, `wayland`, `wayland-dlopen` on Linux) | `Apache-2.0` | Linux dynamic loading (`wayland-dlopen`, X11/XCB discovery); Windows uses standard Win32 backend; generated Wayland XML notices recorded in provenance ledger. |
| `wgpu` | `=31.0.1` | `std`, `wgsl` (+ `vulkan` Linux / `dx12` Windows in GPU profiles) | `MIT OR Apache-2.0` | Includes Naga WGSL/SPIR-V/HLSL translation; Linux Vulkan and Windows DX12 FXC (`range-alloc 0.1.5` `MIT OR Apache-2.0` on Windows); preserve MIT/Apache notices and Khronos/WGSL attribution where applicable. |
| `softbuffer` | `=0.4.8` | defaults off (+ `x11`, `x11-dlopen`, `wayland`, `wayland-dlopen` Linux; Win32/GDI Windows) | `MIT OR Apache-2.0` | Uses `tiny-xlib 0.2.5` (`MIT OR Apache-2.0 OR Zlib`) on Linux and `windows-sys 0.61.2` (`MIT OR Apache-2.0`) on Windows. |
| `arboard` | `=3.7.0` | defaults off (Linux & Windows `native-clipboard`) | `MIT OR Apache-2.0` | Text-only X11 clipboard on Linux (Wayland excluded); Win32 clipboard on Windows via **`clipboard-win 5.5.0`** and **`error-code 3.4.0`** under **`BSL-1.0`** ([BSL-1.0-LICENSE](../../research/provenance/BSL-1.0-LICENSE), owner-approved strictly for these two crates). |
| `accesskit` | `=0.25.2` | defaults off (Linux & Windows `accessibility`) | `MIT OR Apache-2.0` | Preserved notices: [accesskit-LICENSE-MIT](../../research/provenance/accesskit-LICENSE-MIT) and [accesskit-LICENSE-APACHE](../../research/provenance/accesskit-LICENSE-APACHE). |
| `accesskit_unix` | `=0.24.2` | `async-io` (Linux `accessibility`) | `MIT OR Apache-2.0` | Strictly opt-in on Linux; excluded from logic, CPU, default GPU, and Windows profiles. |
| `accesskit_windows` | `=0.35.3` | defaults off (Windows `accessibility`) | `MIT OR Apache-2.0` | Strictly opt-in on Windows (`SubclassingAdapter`, UI Automation); excluded from logic, CPU, default GPU, and Linux profiles. |

Full binary distribution notices across all transitive crates, dynamically loaded system libraries, and platform installers will undergo final verification in Phase 7 before any public crate or binary release.

## 4. Excluded Materials and Unresolved Licensing Gates

- **Reference framework clones (`research/references/`):** Slint, Makepad, wxDragon, Rune, and GPUI checkouts are local read-only study references and are intentionally excluded from this repository. Lutara source is independently authored and does not incorporate copied or relicensed code from those repositories (note in particular Slint's GPL/commercial terms and wxWidgets' Library Licence terms). See [foundation summary](../../docs/foundation-summary.md#phase-0-research-synthesis) (full local license audit lives in untracked `research/reports/`).
- **macOS `dispatch 0.2.0` notice blocker:** Stock `winit 0.30.13` reaches `dispatch 0.2.0` via `objc2-foundation 0.2.2` on macOS targets. Upstream tag `0.2.0` omits a release-applicable MIT copyright and permission notice. macOS `desktop-gpu`, `desktop-cpu`, `native-clipboard`, and `accessibility` profiles remain unapproved until this notice gap closes.
- **Windows desktop profiles & scoped `BSL-1.0` clipboard notice:** Windows DX12 GPU (`range-alloc =0.1.5` `MIT OR Apache-2.0`), Windows Win32/GDI CPU (`softbuffer =0.4.8`), Windows UI Automation opt-in accessibility (`accesskit_windows =0.35.3` `MIT OR Apache-2.0`), and Windows Win32 text clipboard (`arboard =3.7.0`) carry owner-approved dependency wiring. Specifically, `clipboard-win =5.5.0` and `error-code =3.4.0` (copyright `Douman <douman@gmx.se>`, used solely by `arboard` on Windows under `native-clipboard`) are licensed under **`BSL-1.0`** ([BSL-1.0-LICENSE](BSL-1.0-LICENSE) bundled alongside `THIRD_PARTY_NOTICES.md` in `lutara` and `crates/lutara-platform/`, matching `research/provenance/BSL-1.0-LICENSE`). Approval for `BSL-1.0` applies exclusively to those two clipboard crates (not blanket approval). Note that the stock `clipboard-win-5.5.0.crate` tarball omits `LICENSE` via its `include` list while `error-code-3.4.0.crate` ships the identical upstream `Boost Software License - Version 1.0`. Source distribution complies without additional source modifications; binary distributions must preserve the BSD/MIT/Apache/BSL-1.0 notices per upstream terms where applicable (and note interactive Console Session 1 Windows qualification remains pending owner launch).
- **Wayland native clipboard (`smithay-clipboard 0.7.3`):** Rejected for direct integration due to unsafe FFI signature (`pub unsafe fn new(*mut c_void)`) conflicting with `#![forbid(unsafe_code)]` and duplicate `sctk` dependencies.
- **Deferred fallback fonts:** `NotoSansHebrew` (`v3.001` notice year discrepancy) and `NotoSansSC` (Adobe `"Source"` Reserved Font Name and Simplified Chinese scope) remain unapproved and excluded.

### Phase 4C.2 provenance

The targeted source review reused the same pinned Rune revision as 4C.1.
KaivyLabs authored the updated Rust and WGSL independently. No Rune assets,
shader sources, compiled blobs, fonts or additional dependencies were bundled.
The existing font and platform notice requirements still apply.

### Phase 4C and 4C.1 provenance

The refined light/dark design system, progressive customization builders, native HiDPI glyph scaling, C1 superellipse `LiquidGlass`, `FlutedGlass`, multi-strand/forked `Electric`, cyclic `Glow::aura`, OKLab `Mesh` and TPDF grain, zero-texture procedural `Material` presets (`LiquidMetal`, `Iridescent`, `Plastic`), bounded `foreground_blur`, generalized spring control motion, `EffectDiagnostic`, WGSL shaders (`vertex.wgsl`, `quad.wgsl`, `glass.wgsl`, `accent.wgsl`), and runnable examples (`radiance.rs`, `customize.rs`) are independently authored Lutara work under `MIT OR Apache-2.0`. Examples and tests reuse the existing pinned IBM Plex Sans Text and external Noto Sans Arabic fixtures under their accompanying OFL-1.1 notices. No Rune source code, shaders, preset tables, binary blobs, artwork, fonts, or additional dependencies were imported or redistributed.
