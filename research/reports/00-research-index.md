# Phase 0A · Reference repository inventory

Paths are relative to each checkout under `research/references/`. Revisions come from local Git HEADs. Workspace and feature descriptions come from the listed manifests. Backend names identify source or manifest support at these revisions. Runtime behavior, performance, and license compatibility remain open for later phases. The inventory used tracked filenames and selected source reads, leaving binary assets, images, generated files, vendored implementation, and unrelated examples outside the inspection.

| Checkout | Exact Git revision | License evidence |
| --- | --- | --- |
| Slint | `493992dee393306d114c80d6ee4d17c9108b9957` | `LICENSE.md`, `LICENSES/`; workspace expression in `Cargo.toml` is GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| Makepad | `15cf31c3a0f67f762acf7c382b8322554b6415d3` | Root `LICENSE` is MIT. `platform/Cargo.toml`, `draw/Cargo.toml`, and `widgets/Cargo.toml` declare MIT OR Apache-2.0. The tree also has per-library and resource licenses |
| wxDragon | `7b9dd24c054380ee25b41ad4ca23c2309d3f35fb` | `LICENSE-MIT`, `LICENSE-APACHE`, and the MIT OR Apache-2.0 workspace declaration. The wxWidgets dependency has its own licensing to examine later |
| Rune | `e1d68b5b3cc52b1a8ad1bbb4c1a4ecc14d9084d0` | `LICENSE` and the MIT workspace declaration. Additional notices occur under `vendor/` and `crates/rune-highlights/vendor/` |
| GPUI | `29358526635178823e10facbc4c0d1f713deeb0f` | Root and crate-local `LICENSE-APACHE` files. `crates/gpui/Cargo.toml` declares Apache-2.0 |

## Slint

Phase 0B complete. See the [Slint source audit](01-slint-audit.md) for findings, benchmark candidates, and open coverage.

- **Workspace.** Root `Cargo.toml` groups the Rust API in `api/rs/{slint,build,macros}`, foreign APIs in `api/`, core/compiler/interpreter and platform code in `internal/`, plus helpers, tools, and documentation crates. Examples and demos are excluded from the root workspace. The default member set includes the Rust API/build helper, core/compiler/interpreter, winit/Qt/selector, and selected tools.
- **Features and rendering.** `api/rs/slint/Cargo.toml` defaults to `std`, `backend-default`, `renderer-femtovg`, `renderer-software`, `accessibility`, `compat-1-2`, and `system-tray`. `internal/backends/selector/Cargo.toml` lists winit (including X11 and Wayland), Qt, LinuxKMS, Android activity, and testing. `internal/renderers/` has software, FemtoVG (OpenGL or wgpu features), Skia (including OpenGL, Vulkan and software choices in the API, plus wgpu features in the renderer), and AnyRender (Vello and Vello CPU features). See each renderer's `Cargo.toml` for its own feature wiring.
- **Entry point.** `examples/gallery/main.rs` constructs the application and calls `app.run()`. The public `run_event_loop` is in `api/rs/slint/lib.rs`.

Prioritized source inspection

1. Trace startup, input, and redraw through `internal/backends/selector/lib.rs`, `internal/backends/winit/event_loop.rs`, and `internal/core/{window,input,renderer}.rs`.
2. Trace component state, layout, and text through `internal/core/{properties,items,layout}.rs`, `internal/core/items/text.rs`, `internal/compiler/`, and `internal/interpreter/`.
3. Compare render paths and test hooks from `internal/renderers/software/{lib,scene}.rs`, other renderer crate roots, and `internal/backends/testing/lib.rs`.

## Makepad

Phase 0C complete. The [Makepad source audit](02-makepad-audit.md) traces instancing, shader compilation, GPU budgets and frame scheduling. The headless HAL validates commands without rasterizing pixels. Physical GPU performance, software fallback coverage, and build cost remain open.

- **Workspace.** Root `Cargo.toml` lists applications, examples, tools, XR, widget core and families, platform HAL/script/shader packages, and supporting libraries. Also follow the framework manifests at `platform/Cargo.toml`, `draw/Cargo.toml`, and `widgets/Cargo.toml` when tracing local dependencies.
- **Features and rendering.** The platform manifest exposes `web-protocol`; draw has an empty default feature list; widgets enable many families by default, including charts, data, dock, rich text, vector, media, and collections, with voice, maps, PDF, browser, and AI available separately. `platform/hal/src/backend/` contains Apple Metal, Vulkan, and Windows D3D11 implementations. `draw/src/{cx_2d,cx_3d,scene_3d}.rs` are starting points for the 2D and 3D paths.
- **Entry point.** `examples/hello_world/src/main.rs` uses `app_main!(App)`. The startup macro source is `platform/src/app_main.rs`.

Prioritized source inspection

1. Trace application startup, event scheduling, and frame damage through `platform/src/{app_main,cx,frame_build,draw_damage}.rs` and `platform/src/os/hal/event_loop.rs`.
2. Trace component, layout, text, and collection behavior through `platform/src/{component,a11y}.rs`, `draw/src/turtle.rs`, `draw/src/text/`, and `widgets/{core,families/collections}/`.
3. Follow 2D and 3D submission through `draw/src/{draw_list_2d,scene_3d,render_target}.rs` and `platform/hal/src/backend/`. Inspect resource lifetime and limits beginning at `platform/src/gpu_ledger.rs` and `draw/src/image_cache.rs`.

## wxDragon

Phase 0D complete. The [wxDragon source audit](03-wxdragon-audit.md) traces the Rust API, C++ shim, native-service delegation, virtual controls, drawing, build inputs, and test coverage. Upstream wxWidgets behavior and licensing details remain unverified. No measurements were taken.

- **Workspace.** Root `Cargo.toml` lists three library crates under `rust/`: `wxdragon` (Rust API), `wxdragon-macros`, and `wxdragon-sys` (native bindings and shim). The remaining workspace members are Rust examples.
- **Features and rendering.** The wrapper and sys manifests list defaults for printing, TIFF/JPEG, assertions, Tango and extra image support, regex, and appindicator. Optional integrations include AUI, media controls, WebView, STC, XRC, and rich text. Native drawing is exposed via `rust/wxdragon/src/dc/` and OpenGL via `rust/wxdragon/src/widgets/glcanvas.rs`. `rust/wxdragon-sys/build.rs` and `cpp/CMakeLists.txt` under that crate are the starting points for wxWidgets build selection, CMake integration, and binding generation.
- **Entry point.** `examples/rust/simple/src/main.rs` calls `wxdragon::main` and creates a frame. Start at `rust/wxdragon/src/{lib,app}.rs` for the API path.

Prioritized source inspection

1. Follow app/window lifetime, event dispatch, and ownership across `rust/wxdragon/src/{app.rs,window.rs,event/}` and the sys shim under `rust/wxdragon-sys/cpp/{include,src}/`.
2. Inspect native layout, virtual controls, and accessibility via `rust/wxdragon/src/{sizers/,widgets/dataview/,accessible.rs,accessible_table.rs}`. Use `examples/rust/virtual_listctrl_demo/` as a targeted entry point.
3. Trace drawing and packaging through `rust/wxdragon/src/{dc/,widgets/glcanvas.rs}`, `rust/wxdragon-sys/build.rs`, and its CMake manifest.

## Rune

Phase 0E complete. The [Rune source audit](04-rune-audit.md) traces typed state and layout, desktop scheduling, wgpu and custom Metal, resource accounting, virtual tables, and developer tooling. The audit traces GPU-free tree inspection, offscreen GPU pixel capture, and CPU raster paths with explicit support limits. Runtime behavior, comparative costs, and third-party provenance remain open.

- **Workspace.** Root `Cargo.toml` lists the `rune` facade and runtime, `rune-core`, `rune-gpu`, `rune-render`, `rune-present`, `rune-paint`, `rune-text`, `rune-headless`, `rune-kit` and `rune-kit-core`, plus tooling, feature crates, theme, examples, and web app. Examples and the web app are outside the default member list.
- **Features and rendering.** `crates/rune/Cargo.toml` defaults include accessibility, embedded fonts, D-Bus, X11, Wayland decoration flags, media, and `metal-backend`. Optional study switches include `tooling`, `frame-profile`, `baseline-taffy`, `webgl`, and `test-support`. `crates/rune-gpu/Cargo.toml` lists target-specific wgpu features for Vulkan, DX12, GLES, Metal, and WebGPU, with an Apple custom Metal implementation under `src/metal/`. The separate `rune-headless` crate and runtime tooling are inspection leads for headless operation.
- **Entry points.** `examples/hello/src/main.rs` calls `rune::run(AppSpec::<State> { ... })`. `crates/rune-cli/src/main.rs` and `crates/rune-ref/src/main.rs` are checked-in binary roots.

Prioritized source inspection

1. Trace startup, event scheduling, and frame pacing through `crates/rune/src/{lib,app,runtime}.rs`, `crates/rune/src/window/event_loop.rs`, and `crates/rune-present/src/lib.rs`.
2. Follow scene submission, backend selection, and headless paths via `crates/rune-present/src/scene.rs`, `crates/rune-render/src/lib.rs`, `crates/rune-gpu/src/{backend,power,present_policy}.rs`, and `crates/rune-headless/src/lib.rs`.
3. Inspect text, layout, accessibility, and virtualization through `crates/rune-text/src/layout.rs`, `crates/rune/src/{el/layout.rs,a11y/,runtime/virtual_list/window.rs}`, and `crates/rune-kit-core/src/containers/table/window.rs`.

## GPUI

Phase 0F complete. The [GPUI source audit](05-gpui-audit.md) traces standalone Rust components, retained state and layout, row virtualization, scene batching, native Metal and D3D11, wgpu, text, platform services, and test and screenshot paths. Backend parity, physical wakeups and power, dependency costs, and upstream provenance remain open.

- **Workspace.** Root `Cargo.toml` lists 19 members. Under `crates/` are GPUI core and macros, a platform facade and Apple/iOS/Linux/macOS/web/Windows platform crates, D3D11 and wgpu renderer crates, scheduler, shared string, utilities, HTTP client, refinement helpers, sum tree, and benchmark metrics.
- **Features and rendering.** `crates/gpui/Cargo.toml` defaults to `font-kit`, `wayland`, `x11`, and `windows-manifest`. Core options include `test-support`, `headless-renderer`, `inspector`, and `profiler`. The platform facade defaults to `multithreaded`. Linux Wayland/X11 and web manifests reference `gpui_renderer_wgpu`. The Windows manifest defaults to `d3d11`. Apple code contains `crates/gpui_platform_apple/src/metal_renderer.rs`.
- **Entry point.** `crates/gpui/examples/hello_world.rs` calls `application().run(...)`. The library root is `crates/gpui/src/gpui.rs`, and `Application::run` is in `crates/gpui/src/app.rs`.

Prioritized source inspection

1. Follow entity state, window/input handling, and scheduling through `crates/gpui/src/{app.rs,app/context.rs,window.rs,platform.rs}`, `crates/gpui_scheduler/`, and the Linux window implementations.
2. Trace scene submission from `crates/gpui/src/scene.rs` through the wgpu, D3D11, and Apple renderer sources. Inspect `crates/gpui/src/platform/test/` and `crates/gpui_platform_linux/src/linux/headless/window.rs` for test and headless entry points.
3. Inspect layout, text, and list behavior through `crates/gpui/src/{style,text_system}.rs` and `crates/gpui/src/elements/`.

## Phase 0G · Cross-framework synthesis

The synthesis compares the five pinned audits above and records supplementary source checks for specific gaps. Findings differentiate verified source mechanisms, inferred trade-offs and unverified upstream or runtime behavior. The benchmark plan defines workload and measurement methods. Baseline results and architecture decisions remain pending.

| Report | Coverage |
| --- | --- |
| [06 · Architecture comparison](06-architecture-comparison.md) | Lifecycle, state, UI API, input, rendering, scheduling and platform comparison with pinned evidence. |
| [07 · Rendering comparison](07-rendering-comparison.md) | wgpu, native, hybrid and CPU-only options, with target-specific wgpu feature hypotheses. |
| [08 · Dependency and build analysis](08-dependency-and-build-analysis.md) | Static costs, dependency scope and build configurations. |
| [09 · Memory and performance](09-memory-and-performance.md) | Ownership, resource accounting, cache pressure and measurement gaps. |
| [10 · Energy efficiency](10-energy-efficiency.md) | Redraw, presentation, wakeups, adapter selection and proposed idle policies. |
| [11 · Headless development](11-headless-development.md) | Six evidence tiers and the proposed Linux workflow. |
| [12 · Advanced visualization](12-advanced-visualization.md) | Viewports, editing, 2D drawing and optional 3D composition. |
| [13 · License audit](13-license-audit.md) | Available texts and notices, independent implementation and unresolved provenance. |
| [14 · Dependency candidates](14-dependency-candidates.md) | Eight candidates, integration boundaries and decision criteria. |
| [15 · Benchmark plan](../../docs/foundation-summary.md#phase-1-targeted-validation) | Equivalent fixtures, kiviTuner Tauri baseline, instrumentation and proposed targets (full local logbook kept untracked). |
| [16 · Architecture recommendations](16-architecture-recommendations.md) | Selection matrix and minimum coherent architecture candidate. |
| [17 · Open questions](17-open-questions.md) | Pending benchmarks, validation questions and license obligations. |

Phase 0 is complete. The inventory, five pinned source audits, source-level license review and twelve synthesis reports meet the [Phase 0 roadmap gates](../../ROADMAP.md#phase-0--research-and-source-code-audits). Runtime results and exact dependency and asset provenance remain open. Phase 1 preparation and static Slint CPU input verification are complete. The offline Slint graph accepted pinned Glutin and two ESP index records. Staging stopped at the unrelated C++ dependency `cbindgen 0.29.4`. The independent CPU instrumentation fixture has an aligned lock, a verified offline Linux graph and a local input license record. The independent pilot passed and is closed. Verified evidence is preserved and its build output was reclaimed. Distribution-level provenance and matched workloads remain open. The matched Makepad W0 fixture is staged with the verified detached probe graph. This Linux host resolves the ALSA, PulseAudio and DRM linker inputs after the bounded Debian installation. The first supervised minimal build stopped at the swap-I/O limit. completed Makepad builds and headless qualification remain deferred. [Pilot and Makepad record](../../docs/foundation-summary.md#phase-1-targeted-validation)

Phase 1 now follows the [targeted validation summary](../../docs/foundation-summary.md#phase-1-targeted-validation). The [foundation proposal](16-architecture-recommendations.md#phase-1-foundation-proposal), [dependency shortlist](14-dependency-candidates.md#phase-1-foundation-shortlist) and [decision gate](17-open-questions.md#phase-1-targeted-decision-gate) cover the remaining architecture work. Phase 1 is open pending evidence and approval.
