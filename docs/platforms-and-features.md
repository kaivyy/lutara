# Platforms, Feature Flags, and Native Qualification Handoff

Lutara compiles cleanly on `rustc 1.100.1` (`edition = "2024"`) with strict Cargo feature isolation so minimal profiles exclude heavy platform and GPU dependencies.

## Cargo Feature Profiles

| Feature flag | Default | Target guard | Direct dependencies enabled | Notes |
| --- | --- | --- | --- | --- |
| *(none)* | Default | Any | `taffy =0.15.1` (`std,flexbox`), `unicode-segmentation =1.14.0` | Logic, layout, dispatch, editing, virtualization, and semantics only. |
| `cpu-headless` | Off | Any | `+ cosmic-text =0.19.0`, `tiny-skia =0.12.0` | Headless pixel buffer rendering (`CpuSurface`). Zero GPU/window crates. |
| `desktop-cpu` | Off | Linux only | `+ cpu-headless`, `winit =0.30.13`, `softbuffer =0.4.8` | Native Linux window using shared `CpuSurface`. Zero GPU/Vulkan crates. |
| `desktop-gpu` | Off | Linux only | `+ cosmic-text =0.19.0`, `winit =0.30.13`, `wgpu =31.0.1` (`vulkan`) | Native Linux window using ordered instanced Vulkan pipeline via `lutara-render-gpu`. |
| `native-clipboard` | Off | Optional (`arboard =3.7.0` on Linux) | `+ arboard =3.7.0` (defaults off) | Lazy X11 text clipboard. No Wayland data-control or image feature. |
| `accessibility` | Off | Linux only | `+ accesskit =0.25.2`, `accesskit_unix =0.24.2` (`async-io`) | Strictly opt-in AT-SPI bridge. Never enabled in default builds. |

## Verified Active Package Counts

Measured offline via `cargo tree -p lutara --locked --offline --target x86_64-unknown-linux-gnu --no-default-features -e normal,build,dev` and checked via [tools/verify-cpu-inputs.py](../tools/verify-cpu-inputs.py):

| Profile (`x86_64-unknown-linux-gnu`) | Active external packages | Internal workspace crates | GPU stack | Clipboard | AccessKit / `async-io` |
| --- | ---: | ---: | --- | --- | --- |
| Logic-only (`--no-default-features`) | `2` | `2` (`core`, `ui`) | No | No | No |
| `cpu-headless` | `47` | `3` (`+render-cpu`) | No | No | No |
| `desktop-cpu` | `103` | `4` (`+platform`) | No | No | No |
| `desktop-gpu` | `140` | `4` (`core`, `ui`, `render-gpu`, `platform`) | Yes | No | No |
| `native-clipboard` | `18` | `3` (`core`, `ui`, `platform`) | No | Yes | No |
| `accessibility` | `88` | `3` (`core`, `ui`, `platform`) | No | No | Yes |
| `cpu-headless,native-clipboard` | `58` | `4` | No | Yes | No |
| `desktop-cpu,native-clipboard` | `108` | `4` | No | Yes | No |
| `desktop-gpu,native-clipboard` | `141` | `4` | Yes | Yes | No |
| `desktop-gpu,accessibility` | `203` | `4` | Yes | No | Yes |
| All Linux features combined | `211` | `5` | Yes | Yes | Yes |

## Platform Support Matrix

| Target | Source compatibility | Dependency & license gate | Offline Linux verification | Runtime & native desktop status |
| --- | --- | --- | --- | --- |
| **Linux x86_64 (offscreen / virtual Xvfb)** | Complete (`lutara-render-gpu` and `lutara-platform` enforce non-Linux compile guards; `lutara-core`, `lutara-ui`, `lutara-render-cpu` carry zero OS-specific imports) | Closed (`2` to `211` verified archives; `327` external `Cargo.lock` pins) | Qualified (`0` warnings across all `11` profiles & `12` crate checks; `83/106/100+4/100+4` tests) | **Qualified** in scope: CPU headless, Intel UHD 630 & Lavapipe offscreen Vulkan (`0` FX delta vs pre-migration baseline), Xvfb GPU/CPU windows, X11 clipboard, `60.06 s` quiet idle. |
| **Linux x86_64 physical desktop** | Complete | Closed for X11/Vulkan/AccessKit (`smithay-clipboard` rejected for Wayland) | Matches Linux profiles | **Environment blocked:** physical X11 DRI3, physical Wayland compositor, real monitor DPI/suspend, live IBus/Fcitx5 IME, and live AT-SPI/Orca sessions require a physical desktop host. |
| **Windows x86_64 MSVC (`dx12`)** | Portable UI/core/CPU crates (`Ctrl`, `DX12`, `procfs` guarded; Windows clipboard/CPU/a11y need separate service audits) | **Approval gated** (Phase 1 baseline graph: `2/46/111`) | Untested (no MSVC SDK/target locally) | **Blocked** (requires explicit dependency/service approval and Windows hardware). |
| **macOS Apple Silicon & Intel (`metal`)** | Portable UI/core/CPU crates (`Cmd`, `Metal`, main-thread loop; note `arboard 3.7` pulls `objc2-app-kit 0.3` vs `winit 0.30.13`'s `0.2`) | **LICENSE BLOCKED** (`dispatch 0.2.0` omits MIT copyright/permission notice; baseline graph `2/47/114`) | Untested (no Darwin SDK/target locally) | **Blocked** (requires `dispatch 0.2.0` upstream notice closure, separate dependency approval, and macOS hardware). |

## Unresolved Gates and Rejections

- **`dispatch 0.2.0` (macOS):** Transitive via `winit 0.30.13` -> `objc2-foundation 0.2.2`. Source matches upstream tag `0.2.0`, which lacks an authoritative MIT copyright/permission text. Must not be waived silently or patched locally.
- **Wayland native clipboard (`smithay-clipboard 0.7.3`):** Rejected for direct integration because its public FFI entry requires `unsafe` (incompatible with `#![forbid(unsafe_code)]`) and duplicates `sctk 0.20` dependencies.
- **Additional multilingual fallback fonts:** `NotoSansArabic-vf.ttf` (`v2.012`) is qualified as an external test fixture. `NotoSansHebrew` (`v3.001` notice year mismatch) and `NotoSansSC` (Adobe `"Source"` Reserved Font Name and scope) remain deferred pending notice resolution.

## Five-Target Native Qualification Handoff

Use these reproducible commands once a target host and any required approvals are present:

1. **Physical Linux X11 (DRI3):**
   - Requires Xorg with DRI3, hardware Vulkan ICD, IBus/Fcitx5, Orca/AT-SPI.
   - Run: `cargo run --locked --no-default-features --features desktop-gpu,native-clipboard,accessibility --release --example native_gallery -- --trace`
   - Verify: hardware `backend=Vulkan` adapter, `0` self-redraws across `60 s` idle, monitor DPI transition, minimize/restore (`0x0` suspend), live IME candidate popup, Orca tree readout, and `resources released window_state=true`.
2. **Physical Linux Wayland:**
   - Requires Wayland session (`WAYLAND_DISPLAY` active, no XWayland fallback) and Vulkan ICD.
   - Run: same release command as above under native Wayland (note clipboard currently stays X11-only).
   - Verify: native Wayland presentation, integer/fractional scaling, IME preedit/commit, zero idle redraws, clean teardown.
3. **Windows x86_64 MSVC (once DX12/Windows services approved):**
   - Logic/CPU today: `cargo test --locked --no-default-features --features cpu-headless --all-targets`
   - Future native test after approval: `cargo run --locked --no-default-features --features desktop-gpu --release --example native_gallery -- --trace`
   - Verify: `backend=Dx12`, `PerMonitorV2` DPI, minimize/restore, `Ctrl+A/C/X`, Windows IME, `60 s` idle, clean close.
4. **macOS Apple Silicon (`aarch64-apple-darwin`, once `dispatch 0.2.0` notice closed and profile approved):**
   - Logic/CPU today: `cargo test --locked --no-default-features --features cpu-headless --all-targets`
   - Future native test after gate closure: `cargo run --locked --no-default-features --features desktop-gpu --release --example native_gallery -- --trace`
   - Verify: `backend=Metal`, main-thread `EventLoop`, Retina `2.0x` backing scale, `Cmd+A/C/X`, macOS IME, minimize/restore, `60 s` idle, clean `Cmd+Q` exit.
5. **macOS Intel (`x86_64-apple-darwin`, once `dispatch 0.2.0` notice closed and profile approved):**
   - Run the same commands and verification checklist on `x86_64-apple-darwin` hardware.

## Local effect support

The [accent builders](architecture.md#local-accents-and-motion) require no extra feature. Logic-only handles state, pointer projection and deadlines. CPU headless and desktop CPU share the same software formulas for electricity, glows, lighting, four-color mesh, grain and ripple. Desktop GPU uses one additional lazy Vulkan pipeline for these paints. Deterministic geometry and timing are shared. Sampling and rounding can differ. For liquid glass combinations, only Vulkan provides optical displacement and CPU retains the frosted fallback. No automatic switch to another renderer occurs. Virtual X11 and offscreen testing leave the native gates above open.
