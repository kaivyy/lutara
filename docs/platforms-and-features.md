# Platforms, Feature Flags, and Native Qualification Handoff

Lutara uses Rust Edition `2024` and is verified on minimum **tested** toolchain `rustc 1.100.1` (`rust-version = "1.100.1"` in workspace manifests; older Edition 2024 toolchains `1.85+` have not been tested as a proven MSRV). Strict Cargo feature isolation ensures minimal profiles exclude heavy platform and GPU dependencies.

## Cargo Feature Profiles

| Feature flag | Default | Target guard | Direct dependencies enabled | Notes |
| --- | --- | --- | --- | --- |
| *(none)* | Default | Any | `taffy =0.15.1` (`std,flexbox`), `unicode-segmentation =1.14.0` | Logic, layout, dispatch, editing, virtualization, and semantics only. |
| `editor` | Off | Any | `lutara-editor` (zero extra external crates; `2` external total) | Multitrack timeline, node graph, inspector, hierarchy, commands, gizmos, thumbnails, linked sessions. |
| `visualization` | Off | Any | `editor`, existing text and tiny-skia via CPU canvas | Shared path preparation and chart/heatmap/editor helpers. Add `cpu-headless` for public CPU pixel output. |
| `viewport-3d` | Off | Linux only | Existing `desktop-gpu`, optional core and GPU modules | Embedded Vulkan mesh, no CPU 3D dependency. |
| `cpu-headless` | Off | Any | `+ cosmic-text =0.19.0`, `tiny-skia =0.12.0` | Headless pixel buffer rendering (`CpuSurface`). Zero GPU/window crates. |
| `desktop-cpu` | Off | Linux only | `+ cpu-headless`, `winit =0.30.13`, `softbuffer =0.4.8` | Native Linux window using shared `CpuSurface`. Zero GPU/Vulkan crates. |
| `desktop-gpu` | Off | Linux only | `+ cosmic-text =0.19.0`, `winit =0.30.13`, `wgpu =31.0.1` (`vulkan`) | Native Linux window using ordered instanced Vulkan pipeline via `lutara-render-gpu`. |
| `native-clipboard` | Off | Optional (`arboard =3.7.0` on Linux) | `+ arboard =3.7.0` (defaults off) | Lazy X11 text clipboard. No Wayland data-control or image feature. |
| `accessibility` | Off | Linux only | `+ accesskit =0.25.2`, `accesskit_unix =0.24.2` (`async-io`) | Strictly opt-in AT-SPI bridge. Never enabled in default builds. |

## Verified Active Package Counts

Measured offline via `cargo tree -p lutara --locked --offline --target x86_64-unknown-linux-gnu --no-default-features -e normal,build,dev` and checked via [tools/verify-cpu-inputs.py](../tools/verify-cpu-inputs.py):

| Profile (`x86_64-unknown-linux-gnu`) | Active external packages | Internal workspace crates | GPU stack | Clipboard | AccessKit / `async-io` |
| --- | ---: | ---: | --- | --- | --- |
| Logic-only (`--no-default-features`) | `2` | `3` (`lutara`, `core`, `ui`) | No | No | No |
| `editor` | `2` | `4` (`+editor`) | No | No | No |
| `cpu-headless` | `47` | `4` (`+render-cpu`) | No | No | No |
| `desktop-cpu` | `103` | `5` (`+platform`) | No | No | No |
| `desktop-gpu` | `140` | `5` (`lutara`, `core`, `ui`, `render-gpu`, `platform`) | Yes | No | No |
| `native-clipboard` | `18` | `4` (`lutara`, `core`, `ui`, `platform`) | No | Yes | No |
| `accessibility` | `88` | `4` (`lutara`, `core`, `ui`, `platform`) | No | No | Yes |
| `visualization` | `47` | `5` (`+editor`, `+render-cpu`) | No | No | No |
| `viewport-3d` | `140` | `5` (`+render-gpu`, `+platform`) | Yes | No | No |
| `visualization,viewport-3d` | `144` | `7` (all workspace crates) | Yes | No | No |
| All eight Linux features combined | `211` | `7` (all workspace crates) | Yes | Yes | Yes |

## Platform Support Matrix

| Target | Source compatibility | Dependency & license gate | Offline Linux verification | Runtime & native desktop status |
| --- | --- | --- | --- | --- |
| **4E-B+C Closure & 4E-D Linux qualification (historical)** | 7 acyclic crates (`+lutara-editor`) | Same `327` external pins (`0` new deps) | [Scoped results](foundation-summary.md#phase-4e-bc-closure-and-phase-4e-d-qualification) | `18` native `1280x800` captures (`17/18 <= 3` RGB Intel vs Lavapipe; `14/14` 2D CPU vs Intel `<= 3`), `9/9` Vulkan offscreen suites per adapter, Xvfb clipboard, `60 s` CPU idle & `20 s` shared-device GPU multi-window passed. User visual acceptance, decoder adoption, and physical desktop gates remain open. |
| **Linux x86_64 (offscreen / virtual Xvfb)** | Complete (`lutara-render-gpu` and `lutara-platform` enforce non-Linux compile guards; `lutara-core`, `lutara-ui`, `lutara-render-cpu` carry zero OS-specific imports) | Closed (`2` to `211` verified archives; `327` external `Cargo.lock` pins) | Qualified (`0` warnings across all `11` profiles & `12` crate checks; `93/119/110+6/110+6` tests + `8` platform service tests) | **Qualified** in scope: CPU headless, Intel UHD 630 & Lavapipe offscreen Vulkan (`31/31` 4C.1 frames `<= 3` RGB GPU parity incl. `100%` to `200%` HiDPI and `fluted-glass`, `63/63` gallery `<= 2`, byte-identical Phase 2A counter), Xvfb GPU/CPU windows, X11 clipboard, `60.06 s` `0/0/0` quiet idle. |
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

## Local effect, material, and HiDPI support

The [accent, material, and glass builders](architecture.md#local-accents-and-motion) require no extra Cargo feature. Logic-only handles state, pointer projection, spring/eased deadlines, and zero-allocation `EffectDiagnostic` reporting. CPU headless (`CpuSurface::render_scaled`) and desktop CPU (`SoftPresenter`) share the exact software evaluators for multi-strand/forked `Electric`, `Glow`/`Aura`, `Light`, OKLab `2..=6` point `Mesh`, TPDF `grain`, `Ripple`, zero-texture `Material` presets (`LiquidMetal`, `Iridescent`, `Plastic`), native physical-scale HiDPI glyphs (`100%` to `200%`), and bounded single-level `foreground_blur` (`<= 4 MiB` scratch). Desktop GPU uses lazy Vulkan pipelines sharing the existing `16 MiB` FX pool (`0` extra textures for `FlutedGlass` or `foreground_blur`, `0` FX textures for analytic accents/materials). Deterministic geometry and timing are shared across CPU and GPU (`<= 3` RGB on all 26 analytic/ordinary/HiDPI/material/foreground-blur scenes). For `LiquidGlass` and `FlutedGlass`, only Vulkan provides optical ray refraction and CPU retains documented non-refractive frosted/ribbed fallbacks. No automatic switch to another renderer occurs. Virtual X11 and offscreen HiDPI/FX testing leave the physical native desktop gates above open.

[Final 4E refinement](foundation-summary.md#final-phase-4e-refinement) and [Phase 4D.0 Unrestricted Customization](foundation-summary.md#phase-4d0-unrestricted-customization) preserve all `11` profile graphs identically (`2` to `211` external packages, `327` `Cargo.lock` pins). Capability-based window chrome (`WindowDecorations`, `WindowChrome`, `WindowAction`, `ChromeCapabilities::for_target_os()`, `run_window_with_chrome`, `run_cpu_window_with_chrome`) is verified under Linux Xvfb (`examples/custom_chrome.rs`, `1` frame / `0` idle redraws), while Windows Snap Layouts, macOS native traffic lights, physical Linux X11 DRI3 / Wayland chrome, and non-Linux GPU/service profiles remain open gates. Hardware offscreen, software X11 and live physical presentation remain separate qualifications.
