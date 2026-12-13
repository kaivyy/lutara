# Lutara

**Beautiful by default. Simple by design. Native by nature.**

Lutara is an independently authored, general-purpose native Rust GUI framework and 2D rendering engine developed by **KaivyLabs** in Indonesia (inspired by the Javan langur and Nusantara). It pairs typed Rust component composition and utility-inspired styling ergonomics with minimal dependencies, strict `#![forbid(unsafe_code)]`, backend-neutral UI code, and demand-driven semantic inspection.

> **Development Status (`0.1.0-dev.1`, pre-release):** Lutara has completed its Phase 3J Linux foundation exit gate on CPU headless, Intel UHD Graphics 630 offscreen Vulkan, Lavapipe offscreen Vulkan, and virtual X11 (`Xvfb`) desktop profiles, the Phase 4A read-only Rune FX architecture audit, scoped Phase 4B [surface effects](#frosted-cards-and-liquid-glass), the Phase 4B.1 migration into an acyclic 6-crate Cargo workspace (`lutara` root facade + `crates/lutara-*`), and [Phase 4C local effects](docs/foundation-summary.md#phase-4c-qualification). Physical Linux X11 DRI3/Wayland desktop testing, Windows DX12 approval, macOS `dispatch 0.2.0` licensing closure, and Phase 4D onward remain gated.

---

## Design Principles

- **Beginner-friendly typed Rust builders:** Compose views cleanly using `Column`, `Row`, `Theme`, and ordinary application-owned values without custom DSL compilers or proc-macro UI magic.
- **Backend-independent UI code:** Application state, hit-testing, focus traversal, scrolling, and scene assembly never expose `winit`, `wgpu`, `tiny-skia`, `taffy`, `arboard`, or `accesskit` types in public UI APIs.
- **Agent-friendly by design (without AI runtimes):** Inspect committed bounds, roles, labels, collection metadata, and states through `Ui::semantics()` or `Ui::export_hierarchy()`, drive interactions through `Ui::dispatch()` and `Ui::perform()`, and capture pixels on demand without screenshots, OCR, JSON servers, or background agents.
- **Resource and energy disciplined:** Event-driven `ControlFlow::Wait` rendering keeps idle loops asleep (`0` self-scheduled redraws when static), viewport virtualization mounts only visible rows, caches enforce explicit byte/entry caps, and `PasswordInput` cleartext stays out of semantics and clipboard output.
- **Modular 6-crate workspace, `#![forbid(unsafe_code)]`:** Explicit crate boundaries (`crates/lutara-core/`, `crates/lutara-ui/`, `crates/lutara-render-cpu/`, `crates/lutara-render-gpu/`, `crates/lutara-platform/`, and the `lutara` facade at `src/lib.rs`) enforce dependency isolation behind Cargo features without changing the single public developer import.

---

## Implemented vs. Planned Capabilities

| Status | Coverage |
| --- | --- |
| **Implemented (internal logic, CPU headless & Vulkan offscreen verified)** | Light/dark `Theme` tokens and local overrides; `Column` and `Row` with private low-level Taffy `0.15.1` flex/intrinsic/shrink/wrap layout; `Button`, `Label`, `Checkbox`, `RadioGroup`, `Switch`, horizontal integer `Slider`, `Card`, `Badge`, `Separator`, `Avatar`, geometric `Icon`, caller-supplied RGBA8 `Image` (`<= 512x512`, `<= 2 MiB`/scene), `ProgressBar`, `Skeleton`, `LoadingIndicator`; extended-grapheme `TextInput`, multiline scrollable `TextArea`, `NumericInput`, redacted `PasswordInput`, wrapped caret affinity, ligature stops, RTL/BiDi layout & Arabic fallback fixture, IME `PreeditRange` & `ime_cursor_area`; fixed-extent virtualized `List`/`Table`/`ScrollArea` (`100` vs `1,000,000` records, pinned column headers, O(1) reveal, roving `Tab`) and `SplitPane`; stacked `Overlay` (`Select`, `Dropdown`, `ContextMenu`, scrollable menus, rich `Dialog`, `Popover`, `Tooltip`) and modal dismissal; shell regions (`Column::shell`, `Row::tabs`, `Sidebar`, `Toolbar`, `MenuBar`, `Breadcrumb`, `StatusBar`, `Collapsible`, `Accordion`, dismissible `Toast`); axis-linear/radial `Gradient`, multi-stop and conic fills, in-window backdrop blur, frosted cards, liquid glass with CPU fallback, distance `Shadow` / `Card::elevation`, [local accents and motion](docs/architecture.md#local-accents-and-motion), button fill transitions, active-only `Spinner`, and `Ui::set_reduced_motion`; demand-driven `Ui::export_hierarchy()` and revision-scoped `Action` dispatch. |
| **Implemented & Xvfb-verified (optional Linux profiles)** | Native Linux CPU window (`desktop-cpu` via `softbuffer =0.4.8` + shared `CpuSurface`), Linux GPU window (`desktop-gpu` via `winit` + `wgpu` Vulkan), lazy Linux X11 text clipboard (`native-clipboard` via `arboard =3.7.0`), strictly opt-in AT-SPI accessibility bridge (`accessibility` via `accesskit =0.25.2` + `accesskit_unix =0.24.2`). |
| **Planned (Phase 4 and later, not yet implemented)** | Foreground and Gaussian blur, advanced custom shaders & 2D canvas, Lutara FX Gallery & Lutara Lab, variable-height & two-axis virtualization, frozen bands, editable grid cells, hex editor, charts/heatmaps/waveforms, multi-window docking, optional 3D surfaces, Phase 5 sparse-layout/memory/energy optimization, independent `kiviTuner` consumer integration, and future foreign bindings/mobile/web. |
| **Environment or gate blocked** | Physical Linux X11 DRI3 / Wayland / live IBus-Fcitx5 IME / live Orca screen-reader sessions (require physical desktop hardware); Wayland native clipboard (needs safe replacement for rejected `smithay-clipboard 0.7.3`); Windows x86_64 MSVC/DX12 (pending profile approvals & Windows host); macOS Metal (blocked on upstream `dispatch 0.2.0` MIT notice + Apple hardware); `NotoSansHebrew` & `NotoSansSC` fallback notices. |

---

## Architecture and Execution Profiles

```text
  Application State & Builders (lutara facade -> crates/lutara-ui: Column, Row, Button, List, TextArea, Overlay, Theme)
            |
            v
       Ui Core (crates/lutara-ui) -- private Taffy 0.15.1 flex solve, input, focus, semantics, optional TextEngine
            |
            v
  Committed 2D Scene (crates/lutara-core: solids, gradients/shadows/FX, glyph masks, images, clips)
      ├──▶ CPU Headless (crates/lutara-render-cpu: CpuSurface via tiny-skia)
      ├──▶ Linux Desktop CPU Window (crates/lutara-platform + lutara-render-cpu via softbuffer)
      └──▶ Linux Desktop GPU Window (crates/lutara-platform + lutara-render-gpu via wgpu Vulkan)
```

For full module boundaries, cache limits, and ownership invariants, see [docs/architecture.md](docs/architecture.md).

---

## Verified Requirements

- **Rust toolchain:** Rust Edition `2024` (verified on `rustc 1.100.1`, `cargo 1.100.1`).
- **Headless / Logic profiles (`default` / `cpu-headless`):** Pure Rust crates; no display server or GPU driver needed.
- **Linux desktop profiles (`desktop-cpu`, `desktop-gpu`, `native-clipboard`, `accessibility`):** Requires a reachable Linux X11 or Wayland display; `desktop-gpu` requires a Vulkan loader + compatible ICD; `accessibility` communicates over D-Bus/AT-SPI when activated.

---

## Quick Start

Applications own committed values, handle proposals returned from `Ui::dispatch` (or semantic `Ui::perform`), and pass an updated view tree to `Ui::set_view`:

```rust
use lutara::{Button, Checkbox, Column, Label, Rect, Row, Theme, Ui};

fn main() {
    let mut ui = Ui::default();
    let receive_updates = false;

    ui.set_view(
        Column::new("preferences", Rect::new(0, 0, 400, 240))
            .theme(Theme::light())
            .spacing(16, 12)
            .label(Label::themed("title", "Preferences"))
            .row(
                Row::new("actions")
                    .checkbox(Checkbox::new("updates", "Product updates", receive_updates))
                    .button(Button::themed("save", "Save")),
            ),
    );

    let hierarchy = ui.export_hierarchy();
    assert!(hierarchy.roots.len() >= 1);
}
```

See [docs/getting-started.md](docs/getting-started.md) for proportional `TextEngine` measurement (`Ui::set_measured_view`), input dispatch, and collection state loops.

---

## Component Examples

```rust
use lutara::{Badge, Card, Column, ProgressBar, Rect, Ui};

fn main() {
    let mut ui = Ui::default();
    let job = Column::nested("job")
        .badge(Badge::new("status", "Rendering"))
        .progress_bar(ProgressBar::new("progress", "Preview", 50));
    ui.set_view(Column::new("page", Rect::new(0, 0, 320, 140)).card(Card::new("Artwork", job)));
    let percent = ui.semantics().find_map(|node| node.progress).unwrap();
    assert_eq!(percent, 50);
}
```

Included runnable examples in `examples/`:

| Example | Profile required | Demonstrates |
| --- | --- | --- |
| `examples/text_input.rs` | None (logic-only) | Single-line `TextInput` and app-owned edits |
| `examples/text_editing.rs` | None (logic-only) | Multiline `TextArea`, IME `PreeditRange`, `ime_cursor_area()`, and `PasswordInput` redaction |
| `examples/choices.rs` | None (logic-only) | `RadioGroup` and `Switch` selection proposals |
| `examples/slider.rs` | None (logic-only) | Integer `Slider` stops and keyboard steps |
| `examples/visuals.rs` | None (logic-only) | `Card`, `Badge`, and `ProgressBar` |
| `examples/collection.rs` | None (logic-only) | Virtualized 10,000-row `Table`, pinned column headers, O(1) `End` reveal |
| `examples/overlays.rs` | None (logic-only) | Rich `Dialog::content`, nested `Select` stacking, `Action::Dismiss` |
| `examples/semantics.rs` | None (logic-only) | `Ui::export_hierarchy()` over 1,000,000 logical rows + password redaction |
| `examples/navigation.rs` | None (logic-only) | `Column::shell` and keyboard `Row::tabs` switching |
| `examples/motion.rs` | None (logic-only) | Active `Spinner` timeline advancement |
| `examples/advanced.rs` | None (logic-only) | Semantic `Overlay::select` opening and selection |
| `examples/cpu_counter.rs`, `examples/cpu_gallery.rs` | `cpu-headless` | P6 PPM software raster captures via `CpuSurface` |
| `examples/cpu_window_counter.rs`, `examples/cpu_window_gallery.rs` | `desktop-cpu` | Native Linux CPU window (`softbuffer` + `CpuSurface`, 0 GPU crates) |
| [Radiance](examples/radiance.rs) | logic, `cpu-headless`, `desktop-cpu` or `desktop-gpu` | A button toggles a seeded electric border over a mesh background |
| `examples/native_counter.rs`, `examples/native_gallery.rs` | `desktop-gpu` | Native Linux Vulkan window (`winit` + `wgpu`) |

---

### Frosted cards and liquid glass

Use `Card::new("Recording", content).frosted()` for a theme-tinted card. The backdrop comes from earlier paint in the same window. Text and controls inside the card remain sharp. Try [the recording example](examples/glass.rs) with `cargo run --locked --features desktop-gpu --example glass` or substitute `desktop-cpu`.

Use `.backdrop(BackdropBlur::new(10).saturation(115).contrast(105))` for custom filtering or `.liquid_glass(LiquidGlass::default().bevel(16).refraction(10))` for a lens. CPU renders a frosted, highlighted bevel without ray distortion. A GPU surface without copy support or outside the [effect budget](docs/architecture.md#ordered-backdrop-effects) uses the configured tint.

`Card::multi_gradient` and `Scene::multi_gradient` accept `MultiGradient::new(Ramp::Conic, &stops)`. Provide 2–8 ordered `(percent, Color)` pairs. Horizontal, vertical and radial ramps use the same stops. Equal percentages make a hard edge. Colors interpolate in straight display RGBA before premultiplication. The original two-color `Gradient` API remains available.

## Local light and motion

Start with `Card::new("Soundscape", content).accent(Electric::border())`. A static border needs no animation clock. The [radiance example](examples/shared/radiance.rs) layers local light, a seeded mesh background and a button that switches motion on and off. Try [the example commands](docs/getting-started.md#light-up-a-card) for logic, CPU pixels or a Linux window.

## Build and Test Instructions

```sh
# Format and logic-only tests (fastest development loop)
cargo fmt --all -- --check
cargo test --locked -p lutara-core -p lutara-ui -p lutara --no-default-features --lib

# CPU headless pixel regression tests and example captures
cargo test --locked -p lutara --no-default-features --features cpu-headless --all-targets

# Verify desktop profiles compile cleanly
cargo check --locked -p lutara --no-default-features --features desktop-cpu --all-targets
cargo check --locked -p lutara --no-default-features --features desktop-gpu --all-targets
cargo check --locked -p lutara --no-default-features --features desktop-gpu,native-clipboard,accessibility --all-targets

# Run an example (use --offline when CARGO_HOME points to a verified local cache)
cargo run --locked --no-default-features --example collection
cargo run --locked --no-default-features --features desktop-cpu --release --example cpu_window_gallery
cargo run --locked --no-default-features --features desktop-gpu --release --example native_gallery
```

---

## Feature Flags

Baseline graphs remain unchanged (`2` / `47` / `140`), and optional services stay isolated unless explicitly enabled:

| Profile (`x86_64-unknown-linux-gnu`) | Active external crates | Internal crates | GPU stack | Scope |
| --- | ---: | ---: | --- | --- |
| Logic-only (`--no-default-features`) | `2` | `2` | No | `taffy`, `unicode-segmentation` |
| `cpu-headless` | `47` | `3` | No | Offscreen `CpuSurface` raster (`tiny-skia`, `cosmic-text`) |
| `desktop-cpu` | `103` | `4` | No | Native Linux CPU window (`winit`, `softbuffer`) |
| `desktop-gpu` | `140` | `4` | Yes | Native Linux Vulkan window (`winit`, `wgpu`) |
| `native-clipboard` | `18` | `3` | No | Lazy Linux X11 clipboard (`arboard =3.7.0`) |
| `accessibility` | `88` | `3` | No | Opt-in Linux AT-SPI bridge (`accesskit`, `accesskit_unix`) |
| All Linux features combined | `211` | `5` | Yes | Full Linux desktop CPU + GPU + X11 clipboard + AT-SPI |

See [docs/platforms-and-features.md](docs/platforms-and-features.md) for all `11` verified combinations and dependency isolation checks.

---

## Platform Support Matrix

| Platform | Logic & CPU Headless | Native Window & GPU | Status |
| --- | --- | --- | --- |
| **Linux x86_64** | Qualified (`83` logic / `106` CPU tests across workspace crates) | Offscreen Intel UHD 630 & Lavapipe (`100` GPU lib + `4` offscreen suites); Xvfb CPU & Lavapipe GPU windows + X11 clipboard (`0/0/0` idle) | **Physical desktop X11 DRI3, Wayland, live IME, and Orca still require physical host verification** |
| **Windows x86_64 MSVC** | Source-compatible (`2` / `46` foundation crates audited) | Approval gated (`wgpu` DX12 + service audits pending) | **Not compiled or executed on Windows host** |
| **macOS (Apple Silicon & Intel)** | Source-compatible | **Blocked** on upstream `dispatch 0.2.0` MIT notice + Metal approval | **License-blocked and not compiled/executed on macOS hardware** |

---

## Selected Verified Measurements

All measurements below were collected on a Linux x86_64 Intel Core i3-8100T host (`rustc 1.100.1`, `--locked --offline -j 1`, Intel UHD Graphics 630 GPU passthrough / Mesa Lavapipe under Xvfb) as part of Phase 3J and Phase 4B.1:

- **Regression & parity coverage (Phase 4B.1 workspace):** `83` logic tests (`+12` logic examples), `106` CPU headless tests (`63` gallery frames, `9` CPU FX captures `0`-delta vs Phase 4B), `100` GPU release lib tests + `4/4` offscreen Vulkan suites reused identically across Intel UHD 630 and Lavapipe (`counter` delta `1`, `gallery` verified, `arabic` delta `1` to `2 <= 3`, `13/13` FX frames `0` delta vs pre-migration baseline), standalone `lutara-platform` service suites, and `0` warnings across all `11` verified feature combinations (`327` external `Cargo.lock` pins unchanged).
- **Binary footprint & idle behavior (Phase 4B.1 Linux release, stripped):**
  - `cpu_window_counter` (`desktop-cpu`): `6,140,192 B` (`5.86 MiB` stripped, `+5,760 B` vs pre-migration) and `glass` (`desktop-cpu`): `6,144,984 B` (`5.86 MiB` stripped), **`0` redraw requests / `0` frames / `0` presents over `60.06 s` quiet idle** under Xvfb (`VmHWM 13,000 kB`, `Threads: 1`).
  - `native_counter` (`desktop-gpu`): `10,647,168 B` (`10.15 MiB` stripped, `+5,248 B` vs pre-migration), `glass` (`desktop-gpu`): `10,652,832 B` (`10.16 MiB` stripped, `60.06 s` Lavapipe Xvfb quiet idle `0/0/0`), `1` ordinary Vulkan render pipeline, `60 B` quad records, `0`-byte uploads on unchanged redraws.
  - `cpu_window_counter` (`desktop-cpu,native-clipboard,accessibility`, Phase 3J): `10,396,936 B` (`9.92 MiB` stripped, `+4.08 MiB` from opt-in AccessKit stack), `Threads: 4` (`accesskit_unix`/`async-io`/`zbus`), `0` clipboard threads until first Copy/Cut/Paste, `0` tree updates while AT-SPI is inactive.
- **Workspace build isolation (Phase 4B.1 vs pre-migration single crate):** `clean_logic` improved `18.4%` (`5.934 s -> 4.840 s`, max RSS `-23.4%`); isolated CPU renderer edits dropped `45.4%` (`1.583 s -> 0.865 s`); isolated GPU renderer edits dropped `41.3%` (`22.357 s -> 13.123 s`); UI edits skip `lutara-render-gpu`, `wgpu`, and `lutara-render-cpu`.
- **Virtualized scale:** Across `100` vs `1,000,000` logical rows in `examples/shared/collection.rs`, Lutara mounts only `5` rows plus viewport (`61` peak paint commands, bounded semantic nodes) with `O(1)` keyboard reveal arithmetic.
- **Open Phase 5 performance items:** Replacing Lutara's earlier single-pass `Flow` with private Taffy `0.15.1` flex layout adds forced-rebuild latency when apps call `set_view` unconditionally in tight loops (`18.145 us` vs `4.581 us` median unchanged renderer-free); release UI-edit codegen/link time (`21.218 s` for `glass` GPU) and matched cross-framework benchmarks are deferred to Phase 5.

---

## Curated Gallery Captures

Representative screenshots rendered from `examples/shared/` fixtures without external assets outside the repository:

| Wide light shell (`928x704`, CPU headless) | Narrow dark responsive tabs (`428x760`, CPU headless) |
| --- | --- |
| ![Lutara light shell](docs/assets/shell-light.png) | ![Lutara narrow dark shell](docs/assets/shell-narrow.png) |

| Gradients, elevation & spinner (`928x704`, Intel UHD 630 Vulkan) | Dark table & overlay (`528x646`, CPU headless) | External Arabic fallback (`620x500`, CPU headless) |
| --- | --- | --- |
| ![Intel Vulkan shell effects](docs/assets/shell-effects.png) | ![Dark collection and select](docs/assets/archive-dark.png) | ![Arabic BiDi fallback](docs/assets/arabic-fallback-light.png) |

Exact SHA-256 checksums and fixture metadata are listed in [docs/assets/README.md](docs/assets/README.md).

---

## Agent-Friendly Semantic Inspection

`Ui::export_hierarchy()` provides a structured tree of visible semantic nodes (`Role`, label, bounds, focus, selected/checked/disabled states, `CollectionItem` row/column/header links, overlay modal isolation, and redacted `PasswordInput` fields) alongside `Ui::perform(target, Action)` without launching a renderer or adding serialization crates:

```sh
cargo run --locked --no-default-features --example semantics
```

See [examples/semantics.rs](examples/semantics.rs) and [docs/foundation-summary.md#tree-first-inspection](docs/foundation-summary.md#tree-first-inspection).

---

## Roadmap and Documentation

- [ROADMAP.md](ROADMAP.md) : Full phased roadmap (Phases 0 through Future, including Phase 4A targeted Rune FX audit, Phase 4 FX & visualization, Phase 5 optimization, Phase 6 `kiviTuner`, and Phase 7 release).
- [CHECKLIST.md](CHECKLIST.md) : Granular verification ledger distinguishing completed, partial, blocked, and deferred items.
- [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md) : Cumulative engineering decisions and active constraints.
- [AGENTS.md](AGENTS.md) : Engineering constitution and contributor/agent rules.
- [docs/getting-started.md](docs/getting-started.md) · [docs/architecture.md](docs/architecture.md) · [docs/platforms-and-features.md](docs/platforms-and-features.md) · [docs/foundation-summary.md](docs/foundation-summary.md)

---

## Contributing, Security, and Licensing

- **Contributing:** See [CONTRIBUTING.md](CONTRIBUTING.md) (`#![forbid(unsafe_code)]`, strict dependency approval gate, branch workflow, and verification steps).
- **Security:** See [SECURITY.md](SECURITY.md) for reporting vulnerabilities via GitHub Private Vulnerability Reporting.
- **License:** Dual-licensed under `MIT OR Apache-2.0` ([LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE)). Third-party font fixtures, direct dependency notices, and unresolved licensing gates are documented in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
