<div align="center">

# LUTARA

**Native performance. Limitless design.**

A native Rust UI framework for beautiful applications and professional tools.

Built in Indonesia. Developed by **KaivyLabs**.

`0.1.0-dev.9 (Development Preview)` · `Rust Edition 2024 (Tested on 1.100.1)` · `MIT OR Apache-2.0` · `#![forbid(unsafe_code)]`

[crates.io](https://crates.io/crates/lutara/0.1.0-dev.9) · [docs.rs](https://docs.rs/lutara/0.1.0-dev.9) · [Release Notes](https://github.com/kaivyy/lutara/releases/tag/v0.1.0-dev.9)

</div>

- **Release & Platform Qualification Discipline (`0.1.0-dev.9`):** **`0.1.0-dev.9`** is the development preview prepared across all `7` workspace crates (`329` locked external pins, `#![forbid(unsafe_code)]`, `RUSTSEC-2026-0724` resolved via `zbus`/`zbus_macros` `5.19.1`): it delivers Phase 5 Rune/Blood-inspired safe-Rust optimizations (bounded text/chart caches, `O(log K)` `GridRowHeights::row_at`, `ImageBuffer` content IDs, `softbuffer` `buffer.age() == 1` + `present_with_damage`, glass/external texture reuse, shared 3D pipelines, opaque clear collapse), final stability hardening (`40 MiB` viewport scratch & `32 MiB` external RGBA FIFO caps, monotonic presenter error tokens, `Wake::Accessibility` bounds sync, `Guard::matches_token`, dynamic `gpu_windows` titles), Intel UHD 630 Vulkan parity (`drm=15,241,216 B` flat, `alloc=2,859,048 B`, `reserved=12,582,912 B`), Windows 11 Console Session `1` DX12 qualification (`EXP-6`, `3/3` deterministic `gpu_windows` reopen `REUSED_CNT=2 LIVE1=True RC=0`, lazy Win32 clipboard init `PASS`, owner non-text clipboard preserved), and paired `kiviTuner` `53252b0` regression wins (`inc_tab_us` `-24.8%`, `explorer_10k scroll_p95` `-45.6%`, `telemetry_20hz p50` `-23.0%`). Not every frame is zero-allocation and speedups vary by workload (`+284 KiB` `VmRSS` cache trade-off in `kiviTuner`). Windows DX12 cold `glass.exe` compile (`~13 s`, unchanged from `dev.8`), physical Windows DPI/Narrator/IME/energy, Linux DRI3/Wayland/Orca/IME, macOS Metal (`dispatch 0.2.0`, `winit 0.31.0-beta.5` isolated at `e0e9cd0`), and deferred Phase 4D remain open qualification gates. See [docs/performance-methodology.md](docs/performance-methodology.md) and [docs/security.md](docs/security.md).

![Lutara modern productivity workspace rendered with Intel UHD Graphics 630 Vulkan](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/modern-productivity.webp)

*Actual `1280 x 800` Intel UHD Graphics 630 Vulkan capture built purely with Lutara's public API (`src/phase4d0.rs`). No HTML, WebView, or post-capture mockup edits.*

---

## Release Scope (`0.1.0-dev.9`)

For contributors working on local development builds, see the [opt-in incremental build command](docs/performance-methodology.md#local-edit-loop-and-compiler-provenance).

`0.1.0-dev.9` keeps the `7`-crate architecture, `#![forbid(unsafe_code)]`, `329` external locked pins, `ADR-004` Strategy B, and **`179` active catalog terms**, adding:
- **Selective rendering & UI optimizations (Batches A/B/C):** `ImageBuffer` `content_id` handles, stack damage/scope sets, pooled exact-size `layer_pixmap`, `softbuffer` `buffer.age() == 1` + `present_with_damage` partial XRGB updates, bounded `measure_cache`/`line_cache`/`chart_masks`, `O(log K)` `GridRowHeights::row_at`, SDF chart mask caching, glass/external RGBA texture reuse, 8-byte partial uploads, shared 3D pipelines, and opaque clear collapse.
- **Stability & resource-cap hardening:** `40 MiB` viewport scratch hard cap, `32 MiB` external RGBA FIFO cap, `Scene::clear` root spatial reset, `128-bit` chart `MaskHasher`, `quad_index_map`/`prev_masks` mirroring, `frame_cleared` guard, monotonic presenter error tokens, `Wake::Accessibility` bounds sync, `Guard::matches_token`, dynamic `examples/gpu_windows.rs` backend titles, and `tests/phase5_stability_regressions.rs`.
- **Windows 11 DX12 `EXP-6` & multi-window verification:** First interactive Console Session `1` DX12 qualification (Intel UHD Graphics 630 driver `31.0.101.2145`), deterministic `3/3` `gpu_windows` close/reopen (`NEW_HWND=True`, `REUSED_CNT=2`, `LIVE1=True`, `RC=0`), and lazy Win32 clipboard initialization `PASS` (owner non-text clipboard preserved without mutation).
- **Security update (`RUSTSEC-2026-0724`):** Updated strictly `zbus` and `zbus_macros` from `5.19.0` to `5.19.1` (optional Linux `accessibility` -> `accesskit_unix` dependency path) with zero unrelated lockfile churn.

On `0.1.0-dev.8` (prior baseline), Lutara added:
- **Typography & overlay ergonomics (`FB-1`):** `DataGrid::font_family(&'static str)` and `HexView::font_family(&'static str)` preserving `0.1.0-dev.7` `GridStyle`/`HexStyle` struct literals, plus `Overlay::{hide_chevron, min_width}`.
- **Window placement & recovery (`FB-2`):** `Ui::window_position()`, `MonitorWorkArea`, overflow-safe `sanitize_window_position`, `WindowPlacement::sanitize_for_monitors`, and `run_cpu_windows_with_placement` / `run_gpu_windows_with_placement` (preserving `dev.6`/`dev.7` `CpuWindow`/`GpuWindow` struct literals; Wayland intentionally ignores absolute client positioning).
- **Unified global shortcuts (`FB-3`):** compact `3 B` `ShortcutChord`, `ShortcutMap`, focus/IME/modal priority, window isolation, disabled-command suppression, exact-once `Key::Undo`/`Key::Redo`, zero `Input::Paste` double-fire, and `map_shortcut_chord`.
- **X11 lifecycle hardening:** resolved `winit 0.30.13` close-path `GetGeometry` `BadDrawable` (`EXIT=101`) via extracted `presenter.rs`, cached `inner_size`/`scale_factor`, `closing` guards, idempotent `close_live`, and `draw_sized` (`5/5` & `8s` `xdotool windowclose` exit `0`).
- **GPU residency reconciliation & Clippy closure:** paired 5-trial Intel UHD 630 runs confirm `drm=15,241,216 B` (`14.54 MiB`, `0 B` drift across `dev.6`/`dev.7`/`dev.8`), and all 3 Rust `1.100` Clippy `-D warnings` profiles pass with `0` warnings.

On `0.1.0-dev.7` (prior baseline), Lutara added complete platform-neutral input support (`TouchTracker`, `TouchGesture`, extra `MouseButton` variants, calibrated stylus `Input::Pen` bridge, `HoveredFile` drop highlight, `Ui::scroll_at`), Window Chrome Batch 1, exact-once `DataGrid`/`HexView` dispatch, Windows DX12 offscreen CI fix, and `kiviTuner` Phase 6B-4 matched qualification.

On `0.1.0-dev.6` (prior baseline), the [component catalog](docs/component-catalog.md) reached **179 active indexed terms**
(promoting all `23` post-`0.1.0-dev.5` entries including `RichTextEditor`, nested menu branches,
`FileUpload::native_drop`, `ConfirmButton`, `ButtonGroup`, `InlineEdit`, `PasswordStrength`,
`ScrubInput`, `AutosaveIndicator`, `Meter`, `ContextMeter`, `Thinking`, `AgentPlan`,
`ToolApproval`, `Citations`, `LoadingOverlay`, `AvatarGroup`, `Countdown`, `Timeline`,
`ImageCompare`, `FileCard`, `SortableList`, `TraceWaterfall`, and `ToolDock`) alongside
`0.1.0-dev.5`'s universal runtime text/label/style customization, canonical
`lutara::prelude::*` builders, WCAG AA `Theme::zinc()` / `Theme::zinc_dark()`
editorial palettes, `47` centered analytic SDF icons (`IconStyle` + custom SVG
`VectorIcon`), full `SliderStyle` + interactive `CircularSlider` (`::new` 270-degree dial &
`::ring` 360-degree ring), universal `Color::parse` / `color!("red")` / `color!("#0000")` literals,
`9` declarative zero-dependency chart families, and enhanced optical `LiquidGlass` + `LiquidMotion`,
with `0` new external crates (`329` locked pins). Run `cargo run --example schedule`,
`cargo run --example report_queue`, or `cargo run --example review_dates` for
renderer-free examples. See the [API guide](docs/api-design-guidelines.md).
Phase 5 physical/energy validation follows, ahead of the separate Gallery and Lab.

## Visual Showcase

Every screenshot below is a real `1280 x 800` offscreen Vulkan frame rendered on Intel UHD Graphics 630 by Lutara's own renderer (`10/10` Phase 4D.0 scenes match Lavapipe within `<= 3` RGB levels). Full lossless provenance and SHA-256 checksums live in [docs/assets/README.md](docs/assets/README.md).

### Unrestricted Visual Freedom

One public API builds unrelated visual identities without forking the framework: custom typography, vector icons, button geometry, per-state styles, scrollbars, layouts, and window chrome.

| Flat Minimalist (editorial serif, 1px rules, 1 draw call) | Custom Synth Rack (`Custom` knobs, `CustomLayout`, `Stack`, 1 draw call) |
| --- | --- |
| ![Flat minimalist identity](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/flat-minimalist.webp) | ![Custom synth rack application](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/custom-synth-rack.webp) |

| Windows-Inspired Custom Chrome *(appearance demo on Linux, not native Windows)* | macOS-Inspired Custom Chrome *(appearance demo on Linux, not native macOS)* |
| --- | --- |
| ![Windows-inspired appearance demonstration](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/windows-inspired.webp) | ![macOS-inspired appearance demonstration](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/macos-inspired.webp) |

### Optical Glass, Materials, and Local Accents

Optional multi-pass optical refraction, zero-texture procedural metals, OKLab mesh gradients, electric arcs, and local lighting compose in painter order inside explicit GPU (`<= 16 MiB`) and CPU (`<= 4 MiB`) budgets. Ordinary UI never allocates effect textures or pipelines.

| Clear Optical Glass (5 refracted panes, `2.17 MiB` FX pool) | Luxury Metallic (`Material::gold`, `titanium`, `chrome`, `0 B` FX pool) | Futuristic Expressive (OKLab `Mesh`, `Electric`, `Glow::aura`) |
| --- | --- | --- |
| ![Clear optical glass panels](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/clear-optical-glass.webp) | ![Luxury metallic surfaces](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/luxury-metallic.webp) | ![Futuristic expressive effects](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/futuristic-expressive.webp) |

### Data Visualization and Professional Editor Primitives

Optional `visualization`, `editor`, and `viewport-3d` features add scientific plotting, multitrack timelines, node graphs, docking, and embedded 3D viewports while keeping ordinary 2D apps free of those costs. All displayed chart series, timelines, node graphs, and meshes below use synthetic demo data.

| Multi-Series Chart (`RangeSummaryProvider`, synthetic telemetry) | Node Graph (`lutara-editor`, cycle-checked DAG, minimap) |
| --- | --- |
| ![Advanced chart with synthetic data](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/advanced-chart.webp) | ![Node graph editor toolkit](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/node-graph.webp) |

| Multitrack Timeline & Cubic Bezier Curve Editor (synthetic tracks) | Embedded Multi-Viewport 3D (`viewport-3d`, wireframe & triangle pick) |
| --- | --- |
| ![Multitrack timeline and curve editor](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/motion-timeline.webp) | ![Multi-viewport 3D Vulkan surface](https://raw.githubusercontent.com/kaivyy/lutara/main/docs/assets/showcase/viewport-3d.webp) |

---

## Why Lutara

Desktop applications in Rust often force a trade-off between lightweight native binaries and refined visual quality, or between pleasant defaults and deep customization. Lutara is designed to hold all of those constraints at once:

- **Permanent engineering principles:** Super fast, lightweight, luxurious, responsive, dynamic, complete, customizable, native-first, cross-platform-oriented, backend-agnostic, beginner-friendly, agent-friendly, energy-efficient, maintainable, anti-bloat, anti-overengineering, and no-fork visual freedom.
- Ordinary typed Rust builders compose UIs without a custom DSL, macro runtime, CSS engine, WebView, JavaScript runtime, database, or mandatory async runtime.
- Applications own their state and accept or reject UI proposals explicitly, which keeps business logic testable without creating a window or GPU device.
- A demand-driven semantic hierarchy (`Ui::export_hierarchy()` and `Ui::perform()`) lets automated tests and external tools inspect committed geometry, focus, collections, and redacted fields in pure Rust.
- Modular feature flags keep minimal builds tiny (`2` external crates in logic-only mode) while scaling up to optical glass, 1M-row virtualized tables, 1 GiB lazy hex views, editor toolkits, and embedded 3D viewports.

---

## Architecture and Design Philosophy

Lutara currently uses a 7-crate acyclic workspace behind one public facade (`lutara`), with `#![forbid(unsafe_code)]` enforced unconditionally across all Lutara-owned workspace crates (this describes the current modular structure rather than a permanent constraint; Phase 5 will evaluate crate boundaries on measured build, link, isolation, and runtime evidence without claiming third-party dependencies contain zero `unsafe` code):

```text
  Application State & Builders (lutara facade -> lutara-ui)
        |  Column, Row, Stack, CustomLayout, Custom, Theme, VectorIcon, DataGrid, HexView
        v
  UI Core (lutara-ui)
        |  Private Taffy 0.15.1 flex solve, input, focus, semantics, optional TextEngine
        v
  Committed 2D Scene (lutara-core, 0 external dependencies)
        |  Solids, multi-stop gradients, shadows, backdrop FX, accents, glyph masks, images, clips
        +--> CPU Headless (lutara-render-cpu: CpuSurface via tiny-skia)
        +--> Linux Desktop CPU (lutara-platform + lutara-render-cpu via winit + softbuffer)
        +--> Linux Desktop GPU (lutara-platform + lutara-render-gpu via winit + wgpu Vulkan)
```

Third-party backend types (`taffy`, `cosmic-text`, `tiny-skia`, `winit`, `wgpu`, `softbuffer`, `arboard`, `accesskit`) stay behind crate boundaries and never leak into ordinary public UI APIs. See [docs/architecture.md](docs/architecture.md) for full module boundaries, invalidation rules, and resource caps.

---

## Unrestricted Customization

Good defaults should never force every application to look the same. Without forking Lutara, applications can replace any visual or interaction layer using public APIs:

- **Headless and custom-painted controls:** `Custom` and `CustomPaint` plug arbitrary geometry directly into focus traversal, keyboard/pointer dispatch, hit-testing, hover/press/disabled state, `CursorIcon`, `Role`, semantic values, `sensitive` redaction, and `AccessKitBridge`.
- **Custom composition and layout:** `Stack` handles Z-ordered layering with topmost-first hit-testing; `CustomLayout` accepts a caller `LayoutSolver` executed during layout and dropped immediately after solving.
- **Application-owned vector icons:** `VectorIcon::from_svg_path` parses standard SVG path commands (`M/L/H/V/Q/T/C/S/A/Z`, capped at `256` ops) in pure Rust with zero external dependencies, paired with `IconProvider`, `IconRegistry`, `IconStyle`, and a bounded analytic raster cache (`64` entries / `128 KiB`).
- **Custom typography and state styling:** `TextStyle` (`family`, `weight`, `italic`, `line_height_px`), `TextEngine::load_font`, per-state `ButtonStyle`, `ScrollbarStyle`, and `SurfaceStyle` style every component consistently without CSS parsing.
- **Window decorations and optical controls:** `WindowDecorations::{Native, Borderless, Custom(WindowChrome)}`, `WindowAction`, and `ChromeCapabilities::for_target_os()` handle custom titlebars, drag regions, and 8-direction resize hit-testing honestly per OS. `LiquidGlass` exposes independent `specular`, `edge_absorption`, `rim_width`, `rim_light` (set to `0` for borderless pure glass), and `LiquidMotion::{bubble, contained, fluid, none}` slide profiles, while `CustomMaterial` supports bounded WGSL fragment shaders with deterministic CPU fallback.

---

## Performance-First and Anti-Bloat Principles

Every architectural choice in Lutara is bounded and measured rather than assumed:

- **Minimal dependency closures:** `2` external crates for default logic-only (`taffy`, `unicode-segmentation`), `47` for `cpu-headless`, `103` for `desktop-cpu` (`0` GPU crates), and `140` for Linux Vulkan `desktop-gpu`.
- **Single-pass fast path for ordinary UI:** Screens without optical glass or custom accents render in `1` base pass (`60 B` instanced quads, `0` effect textures, `0 B` GPU upload on unchanged repeats).
- **Event-driven idle discipline:** Native windows sleep under `ControlFlow::Wait`, recording `0` self-scheduled redraws, submissions, or presentations while idle under Xvfb (`custom_chrome`: `1` initial frame in `2.5 s`; `cpu_window_counter` and `radiance`: `0/0/0` across `60.06 s`).
- **Explicit resource bounds:** Glyph masks are capped at `512` entries / `256 KiB`; vector icon rasters at `64` entries / `128 KiB`; GPU backdrop pools at `16 MiB`; CPU blur scratch at `4 MiB`; embedded 3D viewports at `4` slots / `40 MiB` logical budget.
- **Pull-based virtualization:** `List` and `Table` mount only visible viewport rows over `1,000,000` logical rows; `DataGrid` queries only visible and frozen cells over `100,000 x 128` grids; `HexView` reads one bounded slice per viewport over `1 GiB` sources.
- **Compact crate archives:** All 7 published workspace crates total `432.3 KiB` compressed (`lutara` itself is `64.9 KiB` compressed) with examples, showcase images, and research fixtures excluded from package tarballs.

---

## Getting Started

### Prerequisites

- **Rust toolchain:** Rust Edition `2024`. Minimum **tested** Rust toolchain is `rustc 1.100.1` (`rust-version = "1.100.1"` in Cargo manifests); older Edition 2024 compilers (`1.85+`) have not been verified as a proven MSRV.
- **Logic and CPU headless profiles:** Pure Rust builds with no display server or GPU driver required.
- **Linux desktop profiles:** A reachable X11 or Wayland display; `desktop-gpu` also requires a Vulkan loader and compatible ICD.

### Installation

The public development preview is `0.1.0-dev.5`. All seven workspace crates are published on [crates.io](https://crates.io/crates/lutara/0.1.0-dev.5). Use the versioned [API docs](https://docs.rs/lutara/0.1.0-dev.5) for examples targeting the preview. The [source catalog](docs/component-catalog.md) also lists explicitly unreleased development APIs.

**1. From crates.io (recommended):**

```sh
cargo add lutara@0.1.0-dev.5
```

Or add it directly to `Cargo.toml`:

```toml
[dependencies]
lutara = "0.1.0-dev.5"
```

For Linux or experimental Windows desktop windows or optional editor and visualization modules, enable the matching feature flags:

```toml
[dependencies]
# Native desktop CPU window (zero GPU crates):
lutara = { version = "0.1.0-dev.5", features = ["desktop-cpu"] }

# Or native GPU window (Vulkan on Linux, experimental DX12 on Windows):
# lutara = { version = "0.1.0-dev.5", features = ["desktop-gpu"] }

# Or editor primitives, 2D visualization, and embedded 3D viewports:
# lutara = { version = "0.1.0-dev.5", features = ["editor", "visualization", "viewport-3d"] }
```

**2. From Git (pinned release tag or active `dev` branch):**

```toml
[dependencies]
# Exact development preview tag:
lutara = { git = "https://github.com/kaivyy/lutara.git", tag = "v0.1.0-dev.5" }

# Or track the active development branch:
# lutara = { git = "https://github.com/kaivyy/lutara.git", branch = "dev" }
```

---

## Minimal Runnable Example

This example compiles with default features (`2` external crates, works on Linux, Windows, and macOS) using only public `lutara::prelude` imports:

```rust
use lutara::prelude::*;

fn main() {
    let mut ui = Ui::default();
    let mut receive_updates = false;

    let build_view = |checked: bool| {
        Column::new("preferences", Rect::new(0, 0, 400, 220))
            .theme(Theme::light())
            .spacing(16, 12)
            .label(Label::themed("title", "Preferences").tone(LabelTone::Subheading))
            .row(
                Row::new("actions")
                    .checkbox(Checkbox::new("updates", "Product updates", checked))
                    .button(Button::themed("save", "Save").variant(ButtonVariant::Primary)),
            )
    };

    ui.set_view(build_view(receive_updates));

    // Inspect committed semantics without launching a window or GPU device.
    let tree = ui.export_hierarchy();
    assert!(!tree.roots.is_empty());

    // Drive focus and toggle the checkbox via keyboard dispatch.
    ui.dispatch(Input::Key(Key::Tab, KeyState::Down));
    ui.dispatch(Input::Key(Key::Space, KeyState::Down));
    ui.dispatch(Input::Key(Key::Space, KeyState::Up));
    if let Some(next) = ui.checkbox_change(ElementId::checkbox("actions", "updates")) {
        receive_updates = next;
        ui.set_view(build_view(receive_updates));
    }
    assert!(receive_updates);
}
```

---

## Custom Styling, Vector Icons, and Headless Components

Replace stock styling, load application-owned SVG path icons, and build custom interactive controls without touching Lutara internals:

```rust
use lutara::prelude::*;

fn main() {
    let mut icons = IconRegistry::new();
    let bolt = VectorIcon::from_svg_path(24.0, "M13 2 L4 14 H11 L10 22 L20 10 H13 Z")
        .expect("valid SVG path")
        .stroke(1.8);
    icons.insert("bolt", bolt);

    let brand_button = ButtonStyle::new()
        .fill(Color::rgb(24, 24, 27))
        .foreground(Color::rgb(250, 250, 250))
        .hover_fill(Color::rgb(39, 39, 42))
        .pressed_fill(Color::rgb(9, 9, 11))
        .border(Color::rgb(63, 63, 70))
        .border_width(1)
        .radius(10)
        .padding(16, 9);

    let custom_knob = Custom::new("gain", "Master Gain")
        .role(Role::Slider)
        .size(72, 72)
        .value("0.0 dB")
        .cursor(CursorIcon::EwResize);

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("studio", Rect::new(0, 0, 420, 200))
            .theme(Theme::studio())
            .spacing(16, 12)
            .row(
                Row::new("controls")
                    .button(
                        Button::themed("run", "Run")
                            .style(brand_button)
                            .icon_from_provider(&icons, "bolt")
                            .icon_style(IconStyle::new().size(16).color(Color::rgb(250, 204, 21))),
                    )
                    .custom(custom_knob),
            ),
    );

    let semantics = ui.export_hierarchy();
    assert_eq!(semantics.node_count(), 2);
}
```

See [examples/custom_chrome.rs](examples/custom_chrome.rs) for custom window titlebars, drag/resize regions, and `WindowAction` handling.

---

## Feature Profiles and Optional Capabilities

Default features stay empty (`default = []`) so `lutara` compiles cleanly out of the box across Linux, Windows, and macOS with zero graphics or platform bloat. Opt into heavier capabilities explicitly:

| Feature flag | Scope | Active external crates (Linux) | Internal crates | Purpose |
| --- | --- | ---: | ---: | --- |
| *(default: none)* | Cross-platform | `2` | `3` | Core UI, Taffy flex & custom layout, input, editing, virtualization, vector icons, semantics |
| `editor` | Cross-platform | `2` | `4` | Adds `lutara-editor`: timeline, node graph, inspector, hierarchy, commands, gizmos, thumbnails |
| `cpu-headless` | Cross-platform | `47` | `4` | Offscreen software rendering (`CpuSurface`, `tiny-skia`, `cosmic-text`) |
| `visualization` | Cross-platform | `47` | `5` | Adds 2D `Canvas`, charts, waveforms, heatmaps, transform handles, and `editor` |
| `desktop-cpu` | Linux only | `103` | `5` | Native Linux X11/Wayland CPU window (`winit`, `softbuffer`, `0` GPU crates) |
| `desktop-gpu` | Linux only | `140` | `5` | Native Linux Vulkan window (`winit`, `wgpu`, ordered optical glass & accents) |
| `viewport-3d` | Linux only | `140` | `5` | Embedded Vulkan 3D viewports (`<= 4` slots, `40 MiB` budget, wireframe, AABB picking) |
| `native-clipboard` | Linux X11 | `18` | `4` | Lazy X11 text clipboard (`arboard =3.7.0`, defaults off) |
| `accessibility` | Linux AT-SPI | `88` | `4` | Opt-in AT-SPI accessibility bridge (`accesskit`, `accesskit_unix`) |
| All Linux features | Linux | `211` | `7` | Complete Linux workspace with all optional services enabled |

Full profile combinations and dependency isolation checks are documented in [docs/platforms-and-features.md](docs/platforms-and-features.md).

---

## Advanced Visualization and Professional Tools

Lutara ships reusable building blocks for technical and creative desktop software while keeping domain logic in the application:

- **Virtualized data views:** `DataGrid` (`100,000 x 128` logical cells, 4-quadrant frozen panes, sparse variable row heights, inline cell edit, TSV clipboard) and `HexView` (`1 GiB` lazy source, aligned Hex + ASCII panes, nibble-preserving edit).
- **2D Canvas and scientific plots (`visualization`):** Transformed paths, dashed strokes, 8-point transform `Handles`, multi-series `Chart` with `RangeSummaryProvider` (`O(columns)` summary path), streaming waveforms, and heatmaps.
- **Workspaces and multi-window:** 5-zone directional `DockZone`, `FloatingPanel`, `WorkspaceLayout`, `run_cpu_windows`, and shared-device Linux Vulkan `run_gpu_windows`.
- **Editor toolkit (`editor`):** `TimelineState` with cubic Bezier curves, `NodeGraphState`, `PropertyInspector`, `SceneHierarchy`, `CommandRegistry` + `HistoryTransaction`, `GizmoState` + `Input::Pen`, `ThumbnailCache`, and `LinkedSession`.
- **Interop and embedded 3D (`viewport-3d`):** Zero-copy Vulkan `ExternalSurface` (with explicit CPU RGBA fallback) and depth-tested multi-viewport 3D with analytic wireframe coverage and 64-triangle chunked AABB picking.

---

## Backend and Platform Support Matrix

| Target | Logic & `cpu-headless` | Native Window, Chrome & GPU | Qualification Status |
| --- | --- | --- | --- |
| **Linux x86_64 (offscreen / Xvfb)** | Qualified (`129+` logic/public tests, `CPU` headless & `visualization` suites) | Qualified in scope: Intel UHD 630 & Lavapipe offscreen Vulkan (`10/10` offscreen suites per adapter), Xvfb CPU & Lavapipe GPU windows, `custom_chrome`, X11 clipboard | **Qualified (headless / virtual Linux scope)** |
| **Linux x86_64 (physical desktop)** | Same as above | Code wired for X11/Wayland/DRI3/IME/AT-SPI | **Environment blocked:** physical monitor DRI3, native Wayland, live IBus/Fcitx5 IME, and live Orca sessions await physical host validation |
| **Windows x86_64 MSVC (experimental)** | Portable + native CI compiles `default`, `editor`, `cpu-headless`, `visualization`, `desktop-cpu`, `desktop-gpu`, `native-clipboard`, and `accessibility` | `0.1.0-dev.4`+ integrates experimental Win32/DX12/UIA (`range-alloc =0.1.5`, `accesskit_windows =0.35.3`) and Win32 clipboard (`arboard` -> scoped `BSL-1.0` `clipboard-win`/`error-code`); passes physical Intel UHD 630 Session `0` DX12 tests (`8+3+11+10` + `4` DX12 suites / `89` PPMs, Phase 2A golden `<= 1` RGB), Win32/GDI binaries (`3.82` / `8.25 MiB`), and `m3_16k` DX12 paired/reopen lifecycle (`0` Lutara leaks across 50 reopens) | **Experimental (Session `0` PASS / Console `1+` `C8 = BLOCKED`)** |
| **macOS (Apple Silicon & Intel)** | Portable CI (`6/6` latest `main` run) compiles `default`, `editor`, `cpu-headless`, and `visualization`; **does not qualify native Metal** | `desktop-gpu` / `desktop-cpu` compile-guarded to Linux; `ChromeCapabilities` reports `platform_traffic_lights = false` | **License and hardware blocked:** upstream `dispatch 0.2.0` MIT notice gap plus Metal profile approval and macOS hardware pending |

---

## Known Limitations

- **Physical desktop & Wayland CSD qualification:** Hardware Vulkan presentation on physical Linux X11 (DRI3) and Wayland monitors, client-side decoration fallback for `WindowDecorations::Native` on Wayland compositors without server-side decorations (such as GNOME, since `winit` omits `sctk-adwaita`), dynamic monitor DPI transitions, live IBus/Fcitx5 IME popups, and live AT-SPI/Orca screen-reader sessions have not yet been executed on physical desktop hardware.
- **Visual acceptance & release gates:** Owner visual acceptance for Phase 4C.2, Phase 4E (`4E-A` through `Final 4E Refinement`), and Phase 4F / `0.1.0-dev.5` chart/slider/glass suites remains pending (Phase 4D.0 visual acceptance is strictly a development-preview baseline). In post-release automation (`15b`), `0.1.0-dev.4` completed `7/7` crates.io OIDC publication (`run 49884123327`, tag `v0.1.0-dev.4`), `0.1.0-dev.5` completed seven-package upload in run `50085157986`, and residual privacy remediation remains open pending owner decision.
- **Non-Linux desktop backends:** Windows DX12 and macOS Metal native windowing remain gated; macOS additionally remains blocked on upstream `dispatch 0.2.0` license notice closure.
- **Wayland clipboard:** `native-clipboard` covers Linux X11 only; direct `smithay-clipboard 0.7.3` integration was rejected because it requires `unsafe` FFI incompatible with `#![forbid(unsafe_code)]`.
- **Image and full SVG decoders:** `VectorIcon::from_svg_path` handles SVG path data in pure Rust, and `Image` accepts caller-decoded RGBA8 buffers. External `png`, `zune-jpeg`, `image-webp`, and full SVG document decoders remain approval-gated (MPL-2.0 `resvg` is rejected for Lutara core).
- **Optical CPU fallback:** `LiquidGlass` and `FlutedGlass` render documented non-refractive frosted/ribbed fallbacks on CPU rather than Snell ray refraction.
- **Tracked Phase 5 optimization work:** `P5-E2` concrete platform/paint outlining cut downstream `native_gallery` example compile by `-82.6%` (`10.61 s -> 1.85–1.89 s`, overall `lutara-ui` release touch `36.12 s -> 29.69–30.11 s`), while `lutara-ui` single-crate edit (`~15.5 s` rel) + Taffy rebuilds (`P5-E3`), large full-frame animated CPU FX rasterization (`P5-B`), idle shrink hysteresis (`P5-E1`/`P5-C`), cold Vulkan/DX12 shader warmup (`P5-D`), physical VRAM residency, calibrated hardware energy benchmarks (`P5-G`), and matched competitor comparisons (`P5-H`, historical `G6` honestly `BLOCKED / NOT RUN`) remain scheduled in Phase 5.
- **Historical evidence note:** Standalone Phase 0 `00..14`/`16`/`17` and `phase-1-*` reports (`15-benchmark-plan.md` intact) plus nine early standalone Phase 2E through 3G evidence directories are absent locally and are preserved transparently as an open historical record rather than fabricated.

---

## Documentation and Examples

Run examples from a local checkout:

```sh
# Fast logic-only checks and examples (no display server or GPU needed)
cargo fmt --all -- --check
cargo test --locked -p lutara-core -p lutara-ui -p lutara-editor -p lutara --no-default-features --lib --test unrestricted_customization
cargo run --locked --no-default-features --example customize
cargo run --locked --no-default-features --example data_grid
cargo run --locked --no-default-features --example hex_editor
cargo run --locked --no-default-features --features editor --example editor_toolkit

# CPU headless rendering and Linux desktop examples
cargo test --locked -p lutara --no-default-features --features cpu-headless,visualization --lib --test unrestricted_customization
cargo run --locked --no-default-features --features desktop-cpu --example custom_chrome -- --trace
cargo run --locked --no-default-features --features desktop-gpu --example native_gallery -- --trace
```

Guides and technical records:

- [Getting Started](docs/getting-started.md)
- [Architecture and Resource Limits](docs/architecture.md)
- [Platforms, Feature Profiles, and Handoff](docs/platforms-and-features.md)
- [Qualification Summary](docs/foundation-summary.md)
- [Performance and Memory Methodology](docs/performance-methodology.md)
- [Security & Hardening Architecture](docs/security.md) · [Dependency & License Policy](docs/dependency-policy.md)
- [Changelog](CHANGELOG.md) · [Security Policy](SECURITY.md)
- [Full Roadmap](ROADMAP.md) · [Verification Checklist](CHECKLIST.md) · [Engineering Constitution](AGENTS.md)

---

## Public Roadmap

Development after `0.1.0-dev.5` adds nested menu branches, multi-month calendar navigation, opt-in file-drop proposals and [attributed notes](examples/rich_text.rs). See the [component catalog](docs/component-catalog.md) for the release boundary and interaction limits.

1. **Completed internal scope & scoped Linux technical/efficiency qualifications:** Phases 0 through 3J (research, foundation, core controls, Taffy layout, virtualization, overlays, text/BiDi, Linux services) established the foundation; on scoped Linux profiles, Phases 4A–4B.1 (compositor & modular migration), Phases 4C–4C.2, Phases 4E-A through 4E-D + Final Refinement (`DataGrid`, `HexView`, 2D `Canvas`/charts, docking/multi-window, `lutara-editor`, `viewport-3d`), and Phase 4D.0 (unrestricted customization & custom chrome) passed technical/efficiency checks. Visual direction was accepted strictly as a development-preview baseline for Phase 4D.0, while Phase 4C.2/4E visual reviews and physical platform/decoder/license gates remain open.
2. **Completed `0.1.0-dev.2`, Post-Release `15b`, `0.1.0-dev.4` Recovery & `0.1.0-dev.5` Phase 4F Preparation:** Public `kaivyy/lutara` repository with `cargo-audit`, `cargo-deny`, `gitleaks`, and Dependabot security checks; all 7 workspace crates published on [crates.io](https://crates.io/crates/lutara/0.1.0-dev.4) at `0.1.0-dev.4` via OIDC (`run 49884123327`) with continuous security hardening, `MAX_SVG_PATH_BYTES` + adversarial regression tests, experimental Windows Win32/DX12/UIA/clipboard support, unified `#[doc(hidden)] #[non_exhaustive]` `DevicePolicyInfo`/`AllocatorReportSummary`, hardened `tools/bench/*` & `docs/benchmark-schema.md`, DX12 bimodal `144 vs 223 MiB` & 50-reopen lifecycle closure (`0` Lutara leaks), `-82.6%` release `native_gallery` example compile improvement (`P5-E2`, neutral runtime `-5.49%` `cpu_gallery`), **18-criteria `P5-F`** crate evaluation retaining all 7 workspace crates (tracking the **`~12–15 s`** incremental UI-edit trigger), canonical `homepage = "https://lutara.kaivylabs.com"` + `BSL-1.0-LICENSE` packaging (`tools/verify-packages.py`), and passing Linux + experimental Windows Session `0` regressions (Console Session `1+` `C8 = BLOCKED`, historical fair Rune comparator `G6 = BLOCKED / NOT RUN`), followed by **`0.1.0-dev.5`** Phase 4F preparation (`161` catalog terms, optical `LiquidGlass`/`LiquidMotion`, `47` SDF icons, `SliderStyle` + `CircularSlider`, universal `Color`/`color!()`, and `9` declarative zero-dependency charts).
3. **Independent website project (Phase 7A.4):** Independent static documentation and showcase website (`https://lutara.kaivylabs.com`) in sibling repository `kaivyy/lutara-web` (initial hosting provider: Vercel; owner reported deployment completed while documentation sync and website quality qualification stay separate from `kaivyy/lutara`; see [docs/website-plan.md](docs/website-plan.md)).
4. **Following engineering milestones:** Phase 4D (incremental Gallery and Interactive Lab), Phase 5 (`P5-P0`..`P5-I` across measurement, CPU/layout, RAM/cache, GPU/VRAM, pacing, build/crate architecture with no fixed count, energy, optional `W0–W7` benchmarks, final qualification + cross-cutting renderer research `P5-R` and `P5-E1..P5-E3`), Phase 7B (continuous releases `0.1.0-dev.5+`, CLI, docs, closed physical platform/license gates, and ecosystem validation), Future Web (genuine WASM/WebGPU playground), Phase 6 (independent `kiviTuner` consumer adoption), and Future (mobile, foreign language bindings, and optional integrations).

See [ROADMAP.md](ROADMAP.md) for full phase gates and acceptance criteria.

---

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) before submitting changes. Key requirements include maintaining `#![forbid(unsafe_code)]`, keeping third-party backend types out of public UI APIs, respecting dependency approval gates, and verifying formatting and feature isolation locally.

---

## Security

Do not open public issues for suspected security vulnerabilities or credential exposure. Report issues privately via GitHub Private Vulnerability Reporting as described in [SECURITY.md](SECURITY.md).

---

## Licensing and Attribution

Lutara is independently developed by **KaivyLabs** in Indonesia and dual-licensed under **MIT OR Apache-2.0** ([LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE)).

Third-party direct crate attributions, test font fixture licenses (`IBM Plex Sans Text` and `Noto Sans Arabic`, both `OFL-1.1`, excluded from published crate packages), and open licensing gates are documented in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Phase 4F components & picker contracts (`0.1.0-dev.5`)

In `0.1.0-dev.5`, run `cargo run --example review_dates` for application-owned calendar navigation or inspect the interactive `SliderStyle`, `CircularSlider`, universal `Color` / `color!()` literals, and 9 declarative chart widgets via `tests/components_complete.rs`. These checks need no GPU display server.
