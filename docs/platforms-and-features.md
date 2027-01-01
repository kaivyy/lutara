# Platforms, Feature Flags, and Native Qualification Handoff

Dev.10 changes the reviewed lock for opt-in Linux accessibility. [Check downstream versions](../SECURITY.md#linux-accessibility-dependency-check). Physical Linux DRI3, Wayland, IME and Orca, Windows DPI, IME, UI Automation and Narrator, and macOS licensing, AppKit and Metal remain separate gates.

Lutara uses Rust Edition `2024` and is verified on minimum **tested** toolchain `rustc 1.100.1` (`rust-version = "1.100.1"` in workspace manifests; older Edition 2024 toolchains `1.85+` have not been tested as a proven MSRV). Strict Cargo feature isolation ensures minimal profiles exclude heavy platform and GPU dependencies. In **historical `0.1.0-dev.2`**, native desktop profiles (`desktop-cpu`, `desktop-gpu`, `viewport-3d`, `accessibility`) target Linux only (`2..211` external crates across `327` pins); on the **published `0.1.0-dev.4` and `0.1.0-dev.5` baselines** (`329` external pins, `range-alloc =0.1.5` + `accesskit_windows =0.35.3` + `clipboard-win =5.5.0`/`error-code =3.4.0` under scoped `BSL-1.0` with `BSL-1.0-LICENSE` bundled cleanly inside `lutara` & `lutara-platform` tarballs via `tools/verify-packages.py`), those profiles also unlock **experimental** Windows Win32/DX12/UIA/clipboard while macOS remains guarded on `dispatch 0.2.0` + Metal. The current `7`-crate workspace structure was formally evaluated post-`P5-E2` across **18 measured criteria (`P5-F`, retaining the `~12–15 s` incremental UI-edit split trigger)** and retained without speculative splits or merges rather than imposed as a fixed constraint. Continuous security & dependency checks live in [`docs/security.md`](security.md) and [`docs/dependency-policy.md`](dependency-policy.md). Qualification across Linux, Windows, and macOS separates six independent dimensions (implementation, technical checks, owner visual acceptance, physical platform runs, performance/energy, and licensing/production readiness).

## Cargo Feature Profiles

Capture `rustc -Vv` in the environment executing Cargo. The interactive shell and qualification supervisor can select different Rust installations. An optional incremental build does not change feature support or the declared MSRV.

| Feature flag | Default | Target guard | Direct dependencies enabled | Notes |
| --- | --- | --- | --- | --- |
| *(none)* | Default | Any | `taffy =0.15.1` (`std,flexbox`), `unicode-segmentation =1.14.0` | Logic, layout, dispatch, editing, virtualization, and semantics only. |
| `editor` | Off | Any | `lutara-editor` (zero extra external crates; `2` external total) | Multitrack timeline, node graph, inspector, hierarchy, commands, gizmos, thumbnails, linked sessions. |
| `visualization` | Off | Any | `editor`, existing text and tiny-skia via CPU canvas | Shared path preparation and chart/heatmap/editor helpers. Add `cpu-headless` for public CPU pixel output. |
| `viewport-3d` | Off | Linux and experimental Windows | Existing `desktop-gpu`, optional core and GPU modules | Embedded GPU mesh, no CPU 3D dependency. |
| `cpu-headless` | Off | Any | `+ cosmic-text =0.19.0`, `tiny-skia =0.12.0` | Headless pixel buffer rendering (`CpuSurface`). Zero GPU/window crates. |
| `desktop-cpu` | Off | Linux and experimental Windows | `+ cpu-headless`, `winit =0.30.13`, `softbuffer =0.4.8` | Native desktop window using shared `CpuSurface`. Zero GPU/Vulkan crates. |
| `desktop-gpu` | Off | Linux and experimental Windows | `+ cosmic-text =0.19.0`, `winit =0.30.13`, `wgpu =31.0.1` (Vulkan or DX12) | Native window using the ordered instanced pipeline via `lutara-render-gpu`. |
| `native-clipboard` | Off | Linux and experimental Windows | `+ arboard =3.7.0` (defaults off) | Lazy X11 or Win32 text clipboard. No Wayland data-control or image feature. |
| `accessibility` | Off | Linux and experimental Windows | `+ accesskit =0.25.2`, `accesskit_unix =0.24.2` (`async-io`) or `accesskit_windows =0.35.3` | Strictly opt-in AT-SPI or UIA bridge. Never enabled in default builds. |

The unreleased single-window desktop path forwards a file drop to an opt-in
`FileUpload` through its Browse activation. The framework passes the path to the
application and performs no filesystem I/O. Deterministic routing tests cover
ambiguity, disabled controls and modal blocking. Physical X11, Wayland and
Windows desktop drop behavior remains unqualified.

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
| **Linux x86_64 (offscreen / virtual Xvfb)** | Complete (`lutara-render-gpu` and `lutara-platform` enforce non-Linux compile guards; `lutara-core`, `lutara-ui`, `lutara-render-cpu` carry zero OS-specific imports) | Closed (`2` to `211` verified archives; `327` external `Cargo.lock` pins) | Qualified (`0` warnings across all `11` profiles & `12` crate checks; `129+` logic/public tests, `10/10` Intel UHD 630 & `10/10` Lavapipe offscreen Vulkan suites, `10/10` Phase 4D.0 visual identities, `60.06 s` `0/0/0` Xvfb quiet runs) | **Technical & efficiency qualified (offscreen / Xvfb):** Phase 4D.0 visual direction accepted strictly as a development-preview baseline; owner visual acceptance for `4C.2` and `4E` (`4E-A`–`Final 4E Refinement`) remains open. |
| **Linux x86_64 physical desktop** | Complete | Closed for X11/Vulkan/AccessKit (`smithay-clipboard` rejected for Wayland) | Matches Linux profiles | **Environment blocked:** physical X11 DRI3, physical Wayland compositor (incl. CSD fallback verification for `WindowDecorations::Native`), real monitor DPI/suspend, live IBus/Fcitx5 IME, and live AT-SPI/Orca sessions require a physical desktop host. |
| **Windows x86_64 MSVC (`dx12`, experimental)** | Portable `0.1.0-dev.2` CI compiles `default`, `editor`, `cpu-headless`, `visualization`; **`dev` integration baseline** adds **experimental** Win32/DX12 (`range-alloc 0.1.5`), `softbuffer`, Win32 `arboard` (`clipboard-win`/`error-code` `BSL-1.0`), and `accesskit_windows 0.35.3` (`329` candidate pins) | In `0.1.0-dev.2`: approval gated (`2/46/111`); `dev` baseline: scoped `BSL-1.0` approved strictly for `clipboard-win 5.5.0` & `error-code 3.4.0` (`BSL-1.0-LICENSE` bundled in `lutara` & `lutara-platform` tarballs) + `range-alloc` + `accesskit_windows` (`2/46/112` Win DX12) | `0.1.0-dev.2` W2D CPU baseline `PASS`; `dev` Session `0` checks `PASS` (`22/22` incl. `120` UI / `4` GPU / `8` platform / `89` DX12 PPMs, Phase 2A golden `<= 1` RGB, `0` leaked tasks/procs; prior `W3A 18/18` + `194` DX12 frames) | **Experimental / Partial (unreleased `dev` integration):** Session `0` offscreen DX12 `PASS`; **Console Session `1+` interactive desktop (`C8 = BLOCKED`, `sidMatch == false`), DPI, Narrator, IME, DXGI pacing & release approval remain open** (never shipped in `0.1.0-dev.2`). |
| **macOS Apple Silicon & Intel (`metal`)** | Dedicated non-native portable workflow `.github/workflows/macos-portable.yml` (`macos-15-intel`, runs on `main`, daily off-peak schedule, and `workflow_dispatch`, isolated from core `ci.yml` due to intermittent GitHub-hosted macOS runner pool timeouts; prior `run 51121676722` `7/7` PASS on `macos-15-intel`) compiles `default`, `editor`, `cpu-headless`, `visualization` (`Cmd`, `Metal`, main-thread loop; `arboard 3.7` pulls `objc2-app-kit 0.3` vs `winit`'s `0.2`); **does not qualify native Metal** | **LICENSE BLOCKED** (`dispatch 0.2.0` omits MIT copyright/permission notice; baseline graph `2/47/114`) | Compile-only workflow on `macos-15-intel` (`x86_64`, deprecated Aug 2027); Darwin native rendering untested | **Blocked** (requires `dispatch 0.2.0` upstream notice closure, separate dependency approval, and macOS Metal hardware qualification). |

## Unresolved Gates and Rejections

- **`dispatch 0.2.0` (macOS):** Transitive via `winit 0.30.13` -> `objc2-foundation 0.2.2`. Source matches upstream tag `0.2.0`, which lacks an authoritative MIT copyright/permission text. Must not be waived silently or patched locally.
- **Wayland native clipboard (`smithay-clipboard 0.7.3`):** Rejected for direct integration because its public FFI entry requires `unsafe` (incompatible with `#![forbid(unsafe_code)]`) and duplicates `sctk 0.20` dependencies.
- **Additional multilingual fallback fonts:** `NotoSansArabic-vf.ttf` (`v2.012`) is qualified as an external test fixture. `NotoSansHebrew` (`v3.001` notice year mismatch) and `NotoSansSC` (Adobe `"Source"` Reserved Font Name and scope) remain deferred pending notice resolution.
- **Wayland CSD fallback (`WindowDecorations::Native`):** `winit` currently enables `["rwh_06", "x11", "wayland", "wayland-dlopen"]` without `sctk-adwaita`. Wayland compositors without server-side decorations (`zxdg_decoration_manager_v1`, such as GNOME Wayland) require physical desktop testing and minimal CSD fallback evaluation.
- **Native accessibility live announcements & cross-OS IME context:** Live AT-SPI/Orca dynamic announcements (`LiveRegion` / `Toast`), runtime accessibility opt-out evaluation, contextual IME reconversion queries (`ImeText`), `DataGrid` multi-cell 2D TSV paste verification, and custom RGBA bitmap cursors remain open native/toolkit gates.

## Five-Target Native Qualification Handoff

Use these reproducible commands once a target host and any required approvals are present:

1. **Physical Linux X11 (DRI3):**
   - Requires Xorg with DRI3, hardware Vulkan ICD, IBus/Fcitx5, Orca/AT-SPI.
   - Run: `cargo run --locked --no-default-features --features desktop-gpu,native-clipboard,accessibility --release --example native_gallery -- --trace`
   - Verify: hardware `backend=Vulkan` adapter, `0` self-redraws across `60 s` idle, monitor DPI transition, minimize/restore (`0x0` suspend), live IME candidate popup & contextual reconversion, Orca tree readout + live region announcements, and `resources released window_state=true`.
2. **Physical Linux Wayland:**
   - Requires Wayland session (`WAYLAND_DISPLAY` active, no XWayland fallback) and Vulkan ICD.
   - Run: same release command as above under native Wayland (note clipboard currently stays X11-only).
   - Verify: native Wayland presentation, `WindowDecorations::Native` CSD behavior on compositors lacking SSD (GNOME), integer/fractional scaling, IME preedit/commit, zero idle redraws, clean teardown.
3. **Windows x86_64 MSVC (experimental in `0.1.0-dev.4`+):**
   - Logic/CPU: `cargo test --locked --no-default-features --features cpu-headless --all-targets`
   - Native test in an authorized matching Console Session `1+`: `cargo run --locked --no-default-features --features desktop-gpu --release --example native_gallery -- --trace` (paired with the isolated interactive Session `1+` qualification harness `p5-p0-desktop-bench.ps1` for settled GPU memory & pacing checks)
   - Verify: `backend=Dx12` on Console Session `1+`, `PerMonitorV2` DPI, minimize/restore, post-idle text retention, DXGI frame pacing vs `AutoVsync`, `Ctrl+A/C/X`, Narrator UIA, Windows IME + contextual queries, `60 s` idle, clean close (note: Session `0` non-interactive `CreateSwapChainForHwnd` returns `DXGI_ERROR_NOT_CURRENTLY_AVAILABLE` `0x887A0022` and does not qualify interactive swapchains).
4. **macOS Apple Silicon (`aarch64-apple-darwin`, once `dispatch 0.2.0` notice closed and profile approved):**
   - Logic/CPU today: `cargo test --locked --no-default-features --features cpu-headless --all-targets`
   - Future native test after gate closure: `cargo run --locked --no-default-features --features desktop-gpu --release --example native_gallery -- --trace`
   - Verify: `backend=Metal`, main-thread `EventLoop`, Retina `2.0x` backing scale, device-loss and atomic-resize recovery, `Cmd+A/C/X`, macOS IME + contextual queries, minimize/restore, `60 s` idle, clean `Cmd+Q` exit.
5. **macOS Intel (`x86_64-apple-darwin`, once `dispatch 0.2.0` notice closed and profile approved):**
   - Run the same commands and verification checklist on `x86_64-apple-darwin` hardware.

## Local effect, material, and HiDPI support

The [accent, material, and glass builders](architecture.md#local-accents-and-motion) require no extra Cargo feature. Logic-only handles state, pointer projection, spring/eased deadlines, and zero-allocation `EffectDiagnostic` reporting. CPU headless (`CpuSurface::render_scaled`) and desktop CPU (`SoftPresenter`) share the exact software evaluators for multi-strand/forked `Electric`, `Glow`/`Aura`, `Light`, OKLab `2..=6` point `Mesh`, TPDF `grain`, `Ripple`, zero-texture `Material` presets (`LiquidMetal`, `Iridescent`, `Plastic`), native physical-scale HiDPI glyphs (`100%` to `200%`), and bounded single-level `foreground_blur` (`<= 4 MiB` scratch). Desktop GPU uses lazy Vulkan pipelines sharing the existing `16 MiB` FX pool (`0` extra textures for `FlutedGlass` or `foreground_blur`, `0` FX textures for analytic accents/materials). Deterministic geometry and timing are shared across CPU and GPU (`<= 3` RGB on all 26 analytic/ordinary/HiDPI/material/foreground-blur scenes). For `LiquidGlass` and `FlutedGlass`, only Vulkan provides optical ray refraction and CPU retains documented non-refractive frosted/ribbed fallbacks. No automatic switch to another renderer occurs. Virtual X11 and offscreen HiDPI/FX testing leave the physical native desktop gates above open.

[Final 4E refinement](foundation-summary.md#final-phase-4e-refinement) and [Phase 4D.0 Unrestricted Customization](foundation-summary.md#phase-4d0--unrestricted-customization) preserve all `11` profile graphs identically (`2` to `211` external packages, `327` `Cargo.lock` pins). Capability-based window chrome (`WindowDecorations`, `WindowChrome`, `WindowAction`, `WindowState`, `ChromeCapabilities::for_target_os()`, `run_window_with_chrome`, `run_cpu_window_with_chrome`, multi-window `CpuWindow`/`GpuWindow` `decorations`, per-window `WindowAction::Close`, titlebar double-click maximize, and defensive GPU-only `with_transparent(true)` for rounded custom chrome) is verified under Linux Xvfb (`examples/custom_chrome.rs`, `1` frame / `0` idle redraws), while Window Chrome Batch 2 (`winit 0.31` macOS unlock + optional `native-menu` `NSMenu`), Windows Snap Layouts / DWM rounded corners, physical Linux X11 DRI3 / Wayland `CsdCorners` chrome, and non-Linux GPU/service profiles remain open gates. Hardware offscreen, software X11 and live physical presentation remain separate qualifications.

## Tracked Phase 5 Performance & Methodology Note

For non-equivalence across Windows `WorkingSetPrivate` / `WorkingSetPeak` / `GPUProcessMemory`, Linux `PSS` / `VmRSS` / `VmHWM`, Session `0` offscreen limits (verified on `windows-native-compile-and-unit` CI & local Session `0` DX12) vs Console Session `1+` (currently `BLOCKED` by SID mismatch under zero-impersonation rules; narrow `InteractiveToken` SID-matched Task Scheduler policy), the hardware attribution ladder (`b0`–`b13`), and Phase 5 (`P5-P0`..`P5-I` + `P5-R`) provisional vs stretch targets, see [performance methodology](performance-methodology.md).

## Phase 4F and the published `0.1.0-dev.5` preview

[4F compositions and chart widgets](component-catalog.md) use existing profiles (`0` new external crates; `329` locked pins unchanged). Diff rows and gradient controls use `editor`. Declarative and low-level chart marks use `visualization` (`cpu-headless` / `desktop-gpu` for pixels). Constructing groups does not enable native services. Windows and Linux graph checks do not qualify physical input, presentation or assistive technology.

## Phase 4F picker contracts (`0.1.0-dev.5`)

Calendar and search compositions use the default logic profile. Their child roles do not establish a native calendar accessibility bridge.

Development-only attributed notes use the default logic profile and existing
text-enabled renderer profiles. Linux and Windows share the multiline AccessKit
mapping. Physical IME, screen readers and window-specific file drops require live
testing. Windows Session `0` and live interactive Console Session `1` downstream `kiviTuner`
(`=0.1.0-dev.8` `desktop-cpu` + `visualization`, frameless fix `722e987`) GNU and
native MSVC qualification passed (Session `0` pre-`722e987` `WorkingSetPrivate` idle
`3.99/4.01 MiB`, `12/12` `max_rgb_delta=0` parity, `534/534` core domain tests;
Session `1` `sidMatch: true`, `86/86` pilot tests, empty idle `12.18/12.25 MiB`,
`0.00 ms` 10s idle CPU, `GPU = 0 B`, byte-identical `1280x800` idle PNGs, resize/max/min/restore,
shortcuts, modals, populated `Pop Out` multi-window, `ExitCode = 0`, `0` residual tasks/procs).
Interactive Windows DX12 GPU (`desktop-gpu` / `EXP-6`) remains open separately.

## Platform Strategy Note (2026-12-22 Rune Re-Audit)

- **Retain stock `winit`, `wgpu`, `accesskit`, and `arboard`:** Replacing these crates with first-party Win32/AppKit/Wayland/X11/UIA/AT-SPI/Metal/DX12/Vulkan FFI would conflict with `#![forbid(unsafe_code)]` and impose massive OS-quirk maintenance (in `anomalyco/rune@6d6ee55d6`, the windowing + OS FFI layer spans `143.9k` LoC / `4,941` prod `unsafe` with a `56.9%` 7-day post-cutover bugfix rate, and `774.4k` LoC / `11,306` prod `unsafe` across full platform/host/shell/mobile).
- **Zero-FFI path for macOS `dispatch 0.2.0`:** Rune originally eliminated legacy `dispatch 0.2.0` + `objc2 0.5` + 21 transitive `objc2-*` crates (`d7736f79d`) simply by upgrading `winit` to `objc2 0.6` / `dispatch2` without replacing `winit`. Lutara tracks upstream `winit 0.31` (moving off `objc2 0.5`/`dispatch 0.2.0`) as the clean, `#![forbid(unsafe_code)]` path to unblock macOS once notice verification and hardware testing complete.
- **Safe cross-platform lessons landed on `dev` (`ecacdc3` -> `881985c` -> `099dd36` / `f714ca1`) & remaining platform gates:** Built-in WGSL entry points use descriptive `>= 4`-byte names (`vs_main`/`fs_main`/etc.) with immediate post-PSO `drop(module)`; pure-hover `CursorMoved` coalescing (`coalesced_cursor_moves=30` in counter probe, `10` in `099dd36` trace, `0` idle self-redraws on Xvfb), opt-in `run_window_with_lifecycle` / `run_cpu_window_with_lifecycle` (`release_gpu_when_minimized`) guarded on `is_minimized() && !occluded`, `SoftPresenter::draw` incremental CPU redraw with Frame-1 skip & 8-byte `Fnv` `DamageState::blob_hashes` ABA hashing, `drm-client-id:` deduplication (`14.54 MiB` flat Intel DRM), per-adapter capture isolation (`src/capture_isolation.rs` across `45` manifests / `584` files), and `!is_active()` early return + `read_only` fix in `accessibility.rs` pass Linux/Xvfb/Intel/Lavapipe and remote CI `51121676722` (**`7/7` `success`** incl. `macos-15-intel` runner `GitHub Actions 1000001031` in `2m 26s`, avoiding `macos-26-arm64` capacity timeouts; Security `51121676579` **`4/4` `success`**). Wayland `CsdCorners` alpha-rounding pass, physical Linux DRI3/Orca/IME, Windows Console Session `1+` (`C8` / `EXP-6` = `BLOCKED`), and macOS `winit 0.31` / Metal remain open gates. Public `0.1.0-dev.5` behavior and platform support remain unchanged.

## Phase 5 Windows 11 Session `1` DX12 `EXP-6` & `winit 0.31.0-beta.5` Update (`8deed72`, local branch)

- **Windows 11 Console Session `1` DX12 (`Intel(R) UHD Graphics 630`, driver `31.0.101.2145`, `sidMatch=True`, `logonUi=0`):** Verified `dev8` (`7e822d4`) vs isolated `p5` (`8deed72`, `DIFF=True` across `7/7` EXEs) in both Session `0` (`5/5` DX12 PASS, `dx12_adapters_dedup`) and interactive Console Session `1` (`cpu_window_counter`, `cpu_window_gallery`, `native_counter` cold/warm, `native_gallery`, `glass`, `gpu_windows`, clean `PrintWindow` PNG captures, `0` residual tasks/procs, `QUAL_GIB_FINAL=4.27/20.00 GiB`). Note: `examples/gpu_windows.rs` still prints hardcoded `"Shared Vulkan Main Window"` on Windows DX12, and PowerShell 5.1 `WaitForExit` reported `null` `ExitCode` on single-window exits while `--trace` logged `resources released window_state=true`. Matched Rune `W0/W1` Session `1` DX12 comparison, `PerMonitorV2` DPI, Narrator UIA, IME, and physical energy remain open.
- **`winit 0.31.0-beta.5` macOS candidate (`e0e9cd0`):** `crates.io` max stable remains `0.30.13` (`max_version=0.31.0-beta.5`). Verified `dispatch 0.2.0` absent (`dispatch2 0.3.1`, `objc2 0.6.5`, `314` lock pkgs), `cargo-deny --offline check licenses bans sources` (`bans/licenses/sources ok`; duplicate `x11rb-protocol 0.13.2/0.14.0` warning), `cargo-audit` (`0` vulns / `4` allowed unmaintained), Linux `lutara-platform` (`14/14`), `lutara-render-gpu --features window,viewport-3d` (`7/7`), Xvfb `cpu_window_counter` exit `0`, and Intel UHD 630 Vulkan `exp1` PASS. Windows offline cache does not contain `winit 0.31.0-beta.5`, and native macOS linking/Retina/Metal remains `BLOCKED` pending an online Mac host and stable `winit 0.31.x`.

## Phase 5 Final Stability Windows Session `1B` & Linux `accessibility` Update (`4dfcb23`, `0c513c6`)

- **Dynamic `gpu_windows` titles:** `examples/gpu_windows.rs` selects `"Shared DX12 Main Window"`, `"Shared Vulkan Main Window"`, or `"Shared GPU Main Window"` per active backend; Windows Session `1` captured `"Shared DX12 Main Window"` directly with real `.NET` integer `ExitCode = 0` across 3 candidate cycles (`REUSED_DEV=True`, `AFTER_CLOSE_AUX=1`, `AFTER_REOPEN=1/1/2`).
- **DX12 `glass.exe` cold shader compile:** Both `dev.8` (`13,049 ms`) and `4dfcb23` (`12,964 ms`) complete cleanly with `RC=0` and `resources released window_state=true` when given a 45s first-frame wait (an earlier 8s cutoff caused synthetic timeouts).
- **Platform probes:** Windows Session `1` reported `SCREENS_COUNT=1`, `SYS_DPI=96` (`1920x1080`, work `1920x1032`), and `CLIPBOARD_ROUNDTRIP=False` (WinForms exception inside scheduled-task execution context; interactive user-desktop clipboard test remains open).
- **Linux `desktop-cpu,accessibility` after `0c513c6` (`zbus 5.19.1`):** All workspace integration tests under `desktop-cpu,accessibility` and `lutara-platform --features desktop-cpu,accessibility --lib` (`20/20`) pass. macOS peer remains offline (`BLOCKED`); `fix/macos-desktop-cpu-winit31` (`e0e9cd0`) remains isolated.
- **Deterministic Windows 11 Session `1` reopen & clipboard closure (`2026-12-30`):** With `-STA` `InteractiveToken` and explicit `ForceFocus` + `Tab`/`Enter` dispatch, `gpu_windows.exe --trace` passed `3/3` cycles (`INIT=2`, `AFTER_CLOSE=1`, `FG_MATCH=True`, `AFTER_REOPEN=2`, `NEW_HWND=True`, `REUSED_CNT=2`, `LIVE1=True`, `RELEASED_CNT=3`, `ERR=False`, `EXITED=True`, `RC=0`; `GPU_SHARED_B` `33,316,864 -> 33,308,672 -> 33,308,672 B`), resolving the earlier `AFTER_REOPEN=1/1/2` observation as automation timing/focus rather than a framework defect. `win32_clipboard_backend_initializes_lazily_without_writing` passed (`RC=0`); the mutating round-trip test was intentionally skipped because the owner clipboard held `7` active formats (`3` non-text).
