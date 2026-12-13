# Changelog

All notable foundation milestones and verified pre-release checkpoints for Lutara are documented here.
The project uses Semantic Versioning (`0.1.0-dev.1` marks the initial GitHub Foundation Checkpoint after Phase 3J Final Integration).

## [0.1.0-dev.1] - 2026-12-13 (GitHub Foundation Checkpoint)

### Added

- **Single-crate `#![forbid(unsafe_code)]` core:**
  - Typed Rust builders (`Column`, `Row`, `Button`, `Label`, `Checkbox`, `RadioGroup`, `Switch`, `Slider`, `Card`, `Badge`, `Separator`, `Avatar`, `Icon`, `Image`, `ProgressBar`, `Skeleton`, `LoadingIndicator`, `TextInput`, `TextArea`, `NumericInput`, `PasswordInput`, `List`, `Table`, `ScrollArea`, `SplitPane`, `Overlay`, `Sidebar`, `Toolbar`, `MenuBar`, `Breadcrumb`, `StatusBar`, `Collapsible`, `Accordion`, `Toast`, `Spinner`).
  - Private low-level flex/intrinsic/wrap layout solver via `taffy =0.15.1` (`std`, `flexbox`, defaults off) with shared committed geometry for input, clipping, semantics, and painting.
  - Extended-grapheme and BiDi text editing (`unicode-segmentation =1.14.0`, `cosmic-text =0.19.0`), wrapped caret affinity, ligature interior stops, IME `PreeditRange` and `ime_cursor_area()`, plus external pinned `NotoSansArabic-vf.ttf` (`v2.012` OFL-1.1) fallback test fixture.
  - Fixed-extent virtualization (`100` vs `1,000,000`-row tables mounting visible viewport rows + header), O(1) keyboard focus reveal, roving `Tab`, and row/column/header semantics.
  - Stacked overlays, oversized scrollable menus, lazy rich dialog content, modal isolation, two-stop linear/radial `Gradient`, distance `Shadow`, `Card::elevation`, active-only `Spinner`, transitions, and `Ui::set_reduced_motion`.
  - Demand-driven semantic inspection (`Ui::export_hierarchy()`), revision-scoped `Ui::perform()`, stale target rejection, and strict password redaction.
- **Backends and optional Linux services:**
  - Headless CPU rasterization (`cpu-headless` via `tiny-skia =0.12.0`).
  - Linux Vulkan GPU window and offscreen qualification (`desktop-gpu` via `winit =0.30.13`, `wgpu =31.0.1`).
  - Optional Linux native CPU window (`desktop-cpu` via `softbuffer =0.4.8` sharing `CpuSurface` and `winit` lifecycle without GPU dependencies).
  - Optional lazy Linux X11 text clipboard (`native-clipboard` via `arboard =3.7.0`).
  - Strictly opt-in Linux accessibility bridge (`accessibility` via `accesskit =0.25.2` and `accesskit_unix =0.24.2`).
- **Project infrastructure & documentation:**
  - Initial package version `0.1.0-dev.1`, dual license texts (`LICENSE-MIT`, `LICENSE-APACHE`), `THIRD_PARTY_NOTICES.md`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, and `docs/*` guides.
  - Portable provenance ledgers under `research/provenance/` and offline graph verification (`tools/verify-cpu-inputs.py`).

### Verified Baseline (Linux x86_64 Intel UHD 630 Offscreen & Virtual X11)

- Logic-only (`80` passed), CPU headless (`99` passed, `11` examples), Intel UHD 630 Vulkan offscreen (`99` passed), Lavapipe Vulkan offscreen (`99` passed), `63` gallery frames + `2` Arabic frames + `2` Phase 2A counter goldens (`max RGB delta <= 2 <= 3`), and `0` warnings across all `11` verified feature combinations.
- Virtual X11 `cpu_window_counter` verified at `5.84 MiB` stripped, `1` thread, `0` self-scheduled idle frames over `60.06 s`.

### Known Open Gates

- Physical Linux X11 DRI3, physical Wayland presentation, live IBus/Fcitx5 IME, and live AT-SPI/Orca testing remain hardware-blocked pending physical desktop runs.
- Safe Wayland clipboard replacement (after rejecting `smithay-clipboard 0.7.3`) and `NotoSansHebrew` / `NotoSansSC` fallback license notices remain open.
- Windows DX12 and macOS Metal profiles remain approval-gated (with `dispatch 0.2.0` MIT copyright/permission notice blocking macOS).
- Phase 4 premium visual effects (opening with the targeted read-only Rune FX source audit) have not started.
