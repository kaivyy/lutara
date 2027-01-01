# Lutara Performance, Memory, and Efficiency Methodology

The dev.10 security scope preserves dev.9 rendering behavior. Keep the isolated Phase 5 startup instrumentation, glass activation trade-offs, historical DX12 latency, Vulkan heap attribution, P5-E3 and physical energy checks separate. Compare both effect activation orders before integrating any pipeline experiment.

> **Five-Way Release & Qualification Discipline:** Never conflate:
> 1. **Published `0.1.0-dev.2` (`crates.io` / tag `v0.1.0-dev.2`):** Supports portable logic/`editor`/`cpu-headless`/`visualization` across Linux, Windows, and macOS, while native desktop profiles (`desktop-cpu`, `desktop-gpu`, `viewport-3d`, `accessibility`) enforce `compile_error!` guards outside Linux.
> 2. **Unreleased `platform/windows-native` integration candidate:** Adds Win32/DX12 (`range-alloc 0.1.5`), `softbuffer 0.4.8` Win32/GDI, `arboard` (`clipboard-win 5.5.0`/`error-code 3.4.0` under scoped `BSL-1.0`), and `accesskit_windows 0.35.3` (`329` external lock pins); passed Session `0` offscreen DX12 (`W1–W4`), while physical Console Session `1+` interactive desktop verification stays open.
> 3. **Experimental `P5-P0` research (`M0`–`M6` / `m3_16k`):** Isolated memory-floor, stress, descriptor-boundary, FXC startup, paired FX, and optional `W0–W7` reference measurements — outside `0.1.0-dev.2` production defaults.
> 4. **`dev` Integration Baseline (outside `0.1.0-dev.2`):** Combines **experimental** `platform/windows-native` + unified `#[doc(hidden)] #[non_exhaustive]` `DevicePolicyInfo`/`AllocatorReportSummary` (`m3_16k`) + hardened `P5-A` measurement schema/runner ([benchmark-schema.md](benchmark-schema.md), `tools/bench/*`) + `P5-E2` concrete platform/paint outlining + **18-criteria `P5-F`** crate reevaluation (7 crates retained while tracking the **`~12–15 s`** incremental UI-edit split trigger) + `C6` canonical packaging (`homepage = "https://lutara.kaivylabs.com"`, `BSL-1.0-LICENSE` bundled, `tools/verify-packages.py --verify-extract`) + `ADR-004` Strategy B hardening & final closures (`97dd92c`..`881985c` -> `099dd36` / `f714ca1`: `src/capture_isolation.rs` `45` manifests, DRM client-ID dedup, 4-metric `100k x 128` upload accounting, Frame-1 skip & 8-byte `Fnv` ABA hashing, `macos-15-intel` CI `51121676722` `7/7` `success` + Security `51121676579` `4/4` `success`) + continuous security checks ([security.md](security.md)) + enabled Session `0` `windows-native-compile-and-unit` CI; `C0–C7, C9–C11` pass across Linux (`52/52`, `194/194 <= 3` RGB) and Windows Session `0` (`22/22`, `89` DX12 PPMs, `0` leaks across 50 reopens), `0.1.0-dev.4` completed `7/7` crates.io OIDC publication (`run 49884123327`), and **`0.1.0-dev.5`** adds Phase 4F (`161` terms, `LiquidGlass`/`LiquidMotion`, `47` SDF icons, `SliderStyle`, `CircularSlider`, `Color`/`color!()`, `9` declarative chart families) with `0` extra crates, while Console Session `1+` interactive desktop (`C8`), historical fair Rune comparator `G6` (`BLOCKED / NOT RUN`), and `0.1.0-dev.6` owner visual acceptance/release authorization remain open. The seven-package `0.1.0-dev.5` preview remains the active published version (run `50085157986`).
> 5. **Planned research (`P5-A`..`P5-I`, `P5-E1..P5-E3`, `P5-R`):** Measurement-gated Phase 5 engineering roadmap; targets remain research objectives rather than guaranteed runtime numbers.

## 1. Non-Equivalence of OS Memory and GPU Counters

Never equate or directly compare raw memory metrics across Linux, Windows, and macOS or across API layers without naming the exact counter and scope:

| Platform / Layer | Exact Counter | What It Measures | Never Equate To |
| --- | --- | --- | --- |
| **Windows Process** | `WorkingSetPrivate` | Physical RAM pages mapped privately to one process (excludes shared DLL/framework code pages); closest analog to Task Manager "Memory" | Linux `VmRSS` or Windows `WorkingSetPeak` |
| **Windows Process** | `WorkingSet` / `WorkingSetPeak` | Total resident pages (private + shared DLLs), instantaneous or high-water mark (`PeakWorkingSetSize`); sensitive to first-run shader compilation and OS paging | Settled idle `WorkingSetPrivate` |
| **Windows Process** | `PrivateBytes` / `PageFileBytesPeak` | Committed virtual private charge (backed by RAM or pagefile), including untouched or paged allocations | Physical RAM residency (`WorkingSetPrivate`) |
| **Windows GPU** | `GPUProcessMemory.SharedUsage` / `DedicatedUsage` / `TotalCommitted` | WDDM kernel accounting of GPU-visible shared system memory (critical on UMA integrated GPUs) and dedicated VRAM | Process private working set alone (partially overlaps in UMA architectures) |
| **Linux Process** | `smaps_rollup` `Pss` / `Private_Dirty` | Proportional Set Size and process-private dirty pages | Total `VmRSS` / `VmHWM` |
| **Linux Process** | `/proc/<pid>/status` `VmRSS` / `VmHWM` | Instantaneous resident set size and process peak resident high-water mark | Windows `WorkingSetPrivate` |
| **`wgpu` / `gpu-allocator`** | `AllocatorReport` (`total_allocated_bytes`, `total_reserved_bytes`, `blocks`) | Suballocated resource bytes requested from `gpu-allocator` vs backing `ID3D12Heap` / `VkDeviceMemory` capacity reserved | Full driver overhead (omits descriptor heaps, DXGI swapchains, command queues, and driver internal heaps) |
| **Lutara Internal** | Logical caps (`fx_bytes`, glyph masks, quad/mask stream buffers, 3D viewport budget) | Framework-owned logical texture/buffer sizes (`<= 16 MiB` GPU FX pool, `<= 4 MiB` CPU scratch, `<= 40 MiB` 3D) | Process working set or OS commit |

## 2. Session `0` Non-Interactive Checks vs Physical Console Session `1+` Presentation

On Windows, remote SSH commands execute inside non-interactive **Session `0`**, whereas a physical monitor desktop runs in **Console Session `1+`**:

- **What Session `0` CAN measure reliably:** Logic tests, CPU headless rendering, hardware DX12 offscreen compute/render passes on physical adapters (`Intel UHD Graphics 630`), shader compilation timings (`d3dcompiler_47.dll` FXC), allocator/descriptor stress (`p5_p0_stress`), pixel readback parity, and settled idle allocations prior to swapchain configuration (because Lutara defers `wgpu::Surface::configure` until `RedrawRequested`).
- **What Session `0` CANNOT qualify:** Interactive DXGI FLIP swapchains (`CreateSwapChainForHwnd` with `DXGI_SWAP_EFFECT_FLIP_DISCARD` returns `DXGI_ERROR_NOT_CURRENTLY_AVAILABLE` `0x887A0022` in Session `0`), DWM desktop composition overhead, `PerMonitorV2` DPI transitions, input-to-photon latency, VBlank/DXGI frame pacing, or real display energy draw.
- **Narrow Temporary Interactive Task Scheduler Policy:** Automated Console Session `1+` verification via temporary Windows Scheduled Tasks (`InteractiveToken`, `Limited` privilege) is permitted strictly when:
  1. The authorized account's SID equals the active Console Session `1+` logged-on user (`sid_match == true`),
  2. The runner performs preflight checks (`-DryRun`, `-CheckOnly`), targets only verified Lutara test windows with bounded synthetic input, never stores user passwords, never impersonates another user's session, and never bypasses lock screens, and
  3. An unconditional `try/finally` block removes all temporary Scheduled Tasks and stray test processes after execution.
  If Console Session `1` belongs to a different account (`sid_match == false`) or no active Console Session `1+` exists, interactive desktop runs must stop honestly as **`BLOCKED`** rather than extrapolating Session `0` numbers.

## 3. Hardware Attribution Ladder (`b0`–`b13` + Bare OS/API Floor)

To isolate driver floor from framework overhead, memory investigations decompose runtime footprints step by step before attributing cost to Lutara:

1. **Bare OS / Driver Floor (No Framework, No `wgpu`):**
   - `win32`: Empty Win32/GDI window process.
   - `d3d12`: `D3D12CreateDevice` -> `+ ID3D12CommandQueue` -> `+ IDXGISwapChain` -> `+ first cleared frame` (separate DX11 reference if comparing against DX11 toolkits).
2. **Windowing & Software Floor (`b0`–`b3`):**
   - `b0`: Minimal static Rust binary sleep hold.
   - `b1`: `winit` event loop + window creation.
   - `b2` / `b2b`: `softbuffer` presentation and `tiny-skia` software surface.
   - `b3`: `wgpu::Instance` + hardware adapter selection (`request_adapter`).
3. **Device, Allocator Policy & Descriptor Heap (`b4`–`b5`):**
   - `b4`: `adapter.request_device` across `MemoryHints::{Performance, MemoryUsage, Manual(min..max)}` (`M0`–`M6` experiment matrix) and `Limits::max_non_sampler_bindings` (e.g., `1_000_000` native default vs `16_384` / `4_096`).
   - `b5`: Windowed `wgpu::Surface::configure` + first frame present (Console Session `1+` / Linux physical or Xvfb desktop).
4. **Progressive Renderer Capabilities (`b6`–`b13`):**
   - `b6`–`b8`: Clear offscreen (with vs without `MAP_READ` host readback block), ordered quad pass (`shader_us`, `pipeline_us`), and text shaping/glyph upload (pinned OFL font vs system font scan).
   - `b9`–`b10`: Full Lutara counter scene and multi-state gallery (`repeat == first` unchanged zero-upload check).
   - `b11`–`b12`: Backdrop glass/blur active FX pool (`<= 16 MiB`) vs `trim_fx()` recovery across repeated `480x320 <-> 1280x800 <-> 1920x1080` resize cycles.
   - `b13`: Shared single `SharedGpuContext` across multiple windows vs separate `Device` instances per window.

## 4. Fair Cross-Framework Benchmark Rules (`W0`–`W7`, Optional & Evidence-Driven)

Execution of cross-framework `W0–W7` comparators (Slint, Makepad, wxDragon, Rune, GPUI, Tauri/WebView) is **optional, evidence-driven research** (`P5-H`) used when concrete architecture or migration questions require matched measurements. Whenever executed:

- **Match hardware, OS, session, adapter, and window geometry:** Never compare a Linux Lavapipe measurement to a Windows DX12 discrete GPU measurement or an Apple Silicon Metal number. Always log `vendor:device` PCI ID, driver version, adapter type (`IntegratedGpu` vs `DiscreteGpu`), and backend (`Vulkan`/`DX12`/`Metal`/`GDI`/`WebView2`).
- **Match CPU vs GPU tiers:** A CPU-only path (`tiny-skia` + `softbuffer`) uses `0` D3D12/Vulkan heaps and must be compared against matched software paths — while noting whether another framework falls back to CPU at rest vs holding a live GPU device.
- **Zero hidden feature disparity:** Record exact font sources (bundled TTF vs OS font scan latency), shader compiler path (`FXC` vs `DXC` vs disk-cached SPIR-V/DXBC), warmup state (`warm=none` vs `prewarm`), readback buffers, and child/WebView helper processes (`WebView2` / renderer workers).
- **Separate cold vs warm shader compilation:** Record first-ever cold driver shader compilation separately from steady-state warm disk-cache launches, as first-frame `PeakWorkingSetSize` and compile stalls (`100s` of ms on FXC) spike temporarily on uncached shaders.
- **No self-sabotaging regressions:** Never trade away visual parity (`0`–`3` RGB tolerance), accessibility readiness, `#![forbid(unsafe_code)]`, event-driven `ControlFlow::Wait` (`0/0/0` idle wakeups), or feature isolation purely for synthetic headline numbers.

## 5. Phase 5 Roadmap (`P5-P0`..`P5-I`), Independent Experiments (`P5-E1`..`P5-E3`), and Cross-Cutting Renderer Research (`P5-R`)

Phase 5 preserves the authoritative domain structure (`P5-P0` through `P5-I`), independent controlled experiments (`P5-E1`..`P5-E3`), and cross-cutting renderer research program (`P5-R1`..`P5-R9`):

| Phase 5 Domain | Scope & Primary Deliverables |
| --- | --- |
| **`P5-P0` (`P5-P0.1`..`P5-P0.5`)** | **Preliminary GPU Memory Floor & Qualification Infrastructure:** Hardware attribution ladder (`b0`–`b13`), `M0`–`M6` allocator/descriptor policies, stress & boundary checks, Session `0` vs Console `1+` harness separation, CI & docs reconciliation, integration-ready candidate review. |
| **`P5-A`** | **Measurement Infrastructure:** Integrated foundational stdlib `lutara.bench.v1` schema, runner, and parity comparator ([benchmark-schema.md](benchmark-schema.md), `tools/bench/*`, `4/4` unit tests); automated cross-OS Performance Lab & Console Session `1+` runners remain tracked. |
| **`P5-B`** | **CPU & Layout:** Resolve forced Taffy rebuild debt (`18.145 us` -> `P5-E3` sparse layout diffing/avoidance), incremental `TextEngine` shaping reuse, conditional `ScrollArea` culling, dirty-region & SIMD CPU FX acceleration (`59–123 ms` `640x400` software card debt), and comparative paint-compaction audit vs flat committed `Scene` simplicity. |
| **`P5-C`** | **RAM & Cache Lifecycle:** Implement `P5-E1` idle `4x -> 2x` shrink hysteresis (`Ui`, `Batch`, `TextEngine`, `CpuSurface`), glyph/vector-icon cache eviction and minimize/occlusion release, `MemoryHints` retention verification, and multi-window reopen/teardown leak checks. |
| **`P5-D`** | **GPU & VRAM:** Empirical descriptor-heap sufficiency (`max_non_sampler_bindings` / `heap_views` capacity), physical VRAM residency measurement (iGPU + dGPU), FXC/SPIR-V/Metal cold vs warm shader compilation (`~350–362 ms` per-device FXC), opt-in conditional warmup evaluation, GPU atlas/shelf shrinking, shared-device multi-window lifecycle, and `16 MiB` FX pool / `DataGrid` / `HexView` / `viewport-3d` stress tests. |
| **`P5-E`** | **Responsiveness & Frame Pacing:** DXGI waitable/vblank scheduling (`AutoVsync` vs low-latency), X11/Wayland compositor feedback, Metal pacing, `60 Hz` `16.6 ms` end-to-end input-to-photon latency, `100k x 128` grid / `1 GiB` hex / `1 kHz` telemetry smoothness, and preserved `0/0/0` idle sleep under `ControlFlow::Wait`. |
| **`P5-F`** | **Build & Crate Architecture:** **`P5-E2` adopted (`dev`):** concrete `lutara-platform` event loop (`E2-A`) + cold UI paint arms (`E2-C`) cut downstream `native_gallery` example compile `-82.6%` (`10.61 s -> 1.85–1.89 s`, overall `lutara-ui` rebuild `36.12 s -> 29.69–30.11 s`), cut `TextEngine::append_ui` `55,119 -> 48,236 B`, and shrunk `cpu_window_counter` `-52,712 B` (`E2-B` reverted; `E2-D` diagnostics done). Post-`P5-E2` **18-criteria `P5-F` reevaluation** retains 7 crates while preserving the **`~12–15 s`** incremental UI-edit split trigger and no predetermined target crate count. |
| **`P5-G`** | **Energy & Lifecycle:** Physical wall/RAPL power and joules over `60 s+` idle, quiet multi-window, and active 2D/FX/3D sequences; zero idle GPU/CPU wakeups; physical display suspend/restore, minimize/restore, and DPI transition recovery. |
| **`P5-H`** | **Fair Competitor Benchmarks:** Optional, evidence-driven matched `W0–W7` benchmarks against Slint, Makepad, wxDragon, Rune, GPUI, and the Tauri/WebView `kiviTuner` baseline on identical hardware/OS/session/backend/font (**historical `G6` explicitly corrected to `BLOCKED / NOT RUN`**: Session `0` Rune `hello-floor` fell back to CPU `0x80070005` rather than matched DX12). |
| **`P5-I`** | **Final Qualification:** Zero-regression gate across all optimized paths (`0`–`3` RGB CPU/Vulkan/DX12/Metal parity, AT-SPI/UIA accessibility correctness, text/IME accuracy, stress stability, and release budget verification). |

- **Independent Experiment Identifiers (distinct from `P5-E`):** `P5-E1` (Idle memory trimming `4x -> 2x`), `P5-E2` (Non-generic function outlining), `P5-E3` (Taffy layout rebuild avoidance).
- **Cross-Cutting Future Renderer & Backend Research (`P5-R` — planning/research only):**
  - **`P5-R1` Adaptive CPU Rendering (`R1.1`..`R1.11`):** Stock `tiny-skia 0.12.0` foundation (keeping portable scalar distribution without requiring `target-cpu=native`); `R1.1` scalar vs SIMD, `R1.2` solid/rounded-rect/blending fast paths, `R1.3` damage tracking & partial redraw with conservative full-redraw fallback, `R1.4` bbox/occlusion culling, `R1.5` framebuffer/scratch reuse, `R1.6` adaptive tiling, `R1.7` bounded adaptive parallelism past measured crossover, `R1.8` Vello CPU comparison, `R1.9` glyph/text cache efficiency, `R1.10` upstream compatibility/contributions before any fork, `R1.11` CPU correctness/perf/memory/energy gate.
  - **`P5-R2` Vello CPU Research:** Vector complexity, AA, SIMD, sparse strips, parallelism, simple-UI overhead, RAM/binary/build/license trade-offs vs stock `tiny-skia`.
  - **`P5-R3` Adaptive Tiling & Partial Rendering:** Dirty-region propagation, tile granularity, primitive binning, conservative compositing, partial `softbuffer` presentation where buffer-age helps.
  - **`P5-R4` GPU Backend Efficiency:** Preserving stock `wgpu` foundation (allocator, descriptors, pipeline cache, atlas residency, upload elimination, shader compilation, comparing Rune's stack without blind fork adoption).
  - **`P5-R5` Windows Alternative Backend Research:** Comparative research of Direct2D, Direct3D 11, and Direct3D 12 floors/maintenance (research only).
  - **`P5-R6` Apple Backend Research:** Stock `wgpu` Metal vs direct Metal (once macOS qualification and `dispatch 0.2.0` notice are resolved).
  - **`P5-R7` Other Renderer Comparators:** Blend2D, Skia CPU/GPU, Vello GPU, FemtoVG, Cairo, Raqote, AGG (comparative references, not implementation mandates).
  - **`P5-R8` Adaptive Rendering Strategy:** Workload-specific studies across ordinary UI, text-heavy views, tables, vector canvas, FX, and optional 3D (avoiding silent CPU/GPU switching or duplicate renderers).
  - **`P5-R9` Renderer Architecture Decision:** 14-criterion evaluation (correctness, RAM/VRAM, startup, latency, throughput, energy, build/link, binary size, portability, dependencies, API, license, maintainability, upstream compatibility).

### Original Provisional Targets vs Stretch Research Goals

Original provisional Phase 5 engineering budgets are preserved intact alongside tighter stretch research targets explored after initial floor findings (both remain **measurement goals**, not released guarantees for `0.1.0-dev.2`):

| Workload / Metric Category | Original Provisional Target (Preserved) | Stretch Research Goal (Post-Floor Exploratory) |
| --- | --- | --- |
| **Logic-only / Editor external deps** | `2` external crates (`0` graphics crates) | Maintain `<= 2` external crates |
| **Native CPU counter idle (`WorkingSetPrivate` / `PSS`)** | **`<= 10 MiB`** | `< 8 MiB` (`cpu_window_counter` CPU window) |
| **Native CPU ordinary UI** | **`<= 20 MiB`** | Minimize delta per mounted view |
| **Native GPU counter (`WorkingSetPrivate` / `PSS`)** | **`<= 50 MiB`** | `< 35 MiB` (on reference Intel iGPU; `<= 15 MiB` over bare D3D12/Vulkan floor) |
| **Native GPU ordinary UI** | **`<= 80 MiB`** | Keep suballocated `gpu-allocator` reserve `<= 8 MiB`–`28 MiB` |
| **Premium GPU UI (glass/accents)** | **`<= 100 MiB`** | Bounded `<= 16 MiB` FX pool with deterministic idle trim |
| **Multi-window incremental overhead** | Bounded `SharedGpuContext` growth | `<= 4 MiB` CPU / `< 4 MiB` GPU per extra window surface |
| **Idle behavior & teardown** | **`0` unnecessary idle redraws / `0` GPU submits** | `0` self-scheduled wakeups over `60 s` settled idle + leak-free drop |
| **Frame prep & rebuild budgets** | Meets `60 Hz` (`16.6 ms`) interactive smoothness | `< 1.5 ms` GPU / `< 2 ms` CPU ordinary UI; `< 8 s` release UI link (from `~21.4 s`) |
| **Minimal stripped binary sizes** | Compact single-purpose executables | `< 1 MiB` `editor_toolkit`, `< 4 MiB` `cpu_counter`, `< 6.5 MiB` `desktop-cpu`, `< 11 MiB` `desktop-gpu` |

## 6. Observed Experimental Baseline (`P5-P0` & Continuation Validation — Outside `0.1.0-dev.2`)

Measurements on physical `Intel(R) Core(TM) i3-8100T` + `Intel(R) UHD Graphics 630` (`0x8086:0x3e91`, Windows DX12 FL `12_1` & Linux Mesa `25.0.7` Vulkan / Lavapipe LLVM `19.1.7`) remain **experimental / candidate verification data** and are never billed as shipped `0.1.0-dev.2` runtime claims:

- **Root cause (`wgpu 31.0.1` stock defaults `M0`):** Default `DeviceDescriptor` requests `MemoryHints::Performance` (`128 MiB` device + `64 MiB` host `gpu-allocator` blocks = `192.00 MiB` reserved at `request_device`, plus `+64 MiB` host block on first `MAP_READ` readback = `256.00 MiB`) and `Limits::default().max_non_sampler_bindings = 1_000_000` (which `wgpu-hal 31.0.1` allocates statically on DX12 as a `~61.04 MiB` `ID3D12DescriptorHeap` `heap_views`), atop `~9.6–11.7 MiB` Win32/D3D12 queue floor (`bare_win32` `0.73 MiB`, `bare_d3d12_device` `3.71 MiB`, `bare_d3d12_queue` `11.74 MiB`).
- **Qualified integration candidate policy (`m3_16k`: `MemoryHints::Manual(4 MiB..8 MiB)` + `max_non_sampler_bindings = 16_384.min(adapter.limits().max_non_sampler_bindings)`):**
  - **Windows DX12 idle & offscreen (`Session 0`):** `native_counter` (`5 s` hold) `WorkingSetPrivate` `267.69 -> 23.63 MiB` (`-91.2%`), `GPU Shared` `262.68 -> 18.17 MiB` (`-93.1%`); `offscreen_counter` (`W4D`) `PeakWS` `361.47 -> 57.63 MiB`; `phase4d0` `380.21 -> 83.25 MiB`; resize stress `341.05 -> 76.70 MiB`; dual-window separate (`663.32 MiB`) vs shared `m3_16k` (`44.90 MiB`).
  - **Empirical descriptor sufficiency & multi-feature allocator stress (`p5_p0_stress`, ~698 frames `S1..S8`):** Do **not** infer descriptor limits from shader pipeline count alone; verified `wgpu-hal` `GeneralHeap::allocate_slice`/`free_slice` frees bind-group slices on drop and stressed worst-case combinations of glyph/Arabic churn, image/mask reallocs, `32 > 16` custom-shader evictions, `32 > 8` zero-copy/RGBA external textures, `4x3D` viewports, `100k` DataGrid + `1 GiB` HexView, FX resize + `trim_fx`, and `10` window reopens. On Windows DX12: `m0` peaked at `867.44 MiB` PeakWS (`256.00 MiB` reserved), `m6` at `264.53 MiB` (`64.00 MiB`), and `m3_16k` at **`152.12 MiB` PeakWS (`-82.5%` vs `m0`; `28.00 MiB` reserved in 5 blocks, `135.48 MiB` settled WS, `0` leaks, `0` fallbacks, fastest wall `20,685 ms`)**. Boundary sweeps with simultaneous worst-case live resources passed at `16384, 1024, 256, 128, 64` and hit expected `OutOfMemory` at `32` (`59` theoretical max live slots/scene -> `~256x` single-window headroom and `> 17x` 16-window headroom).
  - **Paired 7-round rotated FX latency & per-device FXC startup:** Interleaved rotated paired runs (`M0, M6, m3_16k` x 7 rounds) proved zero FX slowdown under `m3_16k`: `w4d_fx` median **`1571.60 ms`** (`m3_16k`) vs **`1572.64 ms`** (`m0`, paired median `-38.01 ms`; PeakWS `232.92 vs 417.59 MiB`), refuting earlier single-run jitter. Separate cold-vs-second-device FXC tests showed `glass_compositor` compiles ~`350–362 ms` per fresh `ID3D12Device`, reinforcing shared-device multi-window design and `P5-D` warmup research.
  - **Cross-platform pixel parity (reconciled unique frames vs pairs):** Across **`222` unique fixture frames** (`94` DX12 `probe + 4d0 + 4ed` + `64` Linux Intel Vulkan + `64` Linux Lavapipe Vulkan), **`646` prior policy-vs-`m0` pair comparisons** (`262` DX12 + `384` Linux) plus **`94/94` continuation DX12 `m3_16k`-vs-`m0` verification** achieved **`0` max RGB delta (100% byte-identical)**, plus **`64/64` (Intel UHD 630 Vulkan) + `64/64` (Lavapipe) continuation `m3_16k`-vs-`m0` byte-identical parity (`max_rgb_delta = 0`)**.
  - **Isolated vs integrated multi-feature stress & preliminary `P5-F` build profiling:** Isolated `P5-P0` runs on Windows DX12 peaked at `867.44 MiB` (`m0`), `264.53 MiB` (`m6`), and **`152.12 MiB` PeakWS** (`m3_16k`); paired 7-round rotated FX proved zero slowdown (`1571.60 ms` vs `1572.64 ms`). After integrating `windows-native` + `m3_16k` + cleanups (`integration/p5-p0-native-qualification`), full-suite `--mode full` stress (`p5_p0_stress`) passed on Windows DX12 (`19,896.58 ms`, `after_drop peak_ws_bytes = 207.31 MiB` / `217,382,912 B`, `S7 = 124.16 MiB`, `after_drop priv_commit = 169,472,000 B`, `handles 224->171`, `0` fallbacks; `cpu_window_counter.exe = 3.82 MiB`, `native_counter.exe = 8.25 MiB`), Intel UHD 630 Vulkan (`4159.0 ms`, `PeakWS 37.27 MiB` / `39,075,840 B`), and Lavapipe (`7236.0 ms`, `PeakWS 228.97 MiB` / `240,091,136 B`) with **`158/158 <= 3` RGB** Intel vs Lavapipe frame parity (`0` failures across logic `129`, CPU `11` + `24+1`, Xvfb `9+1`, GPU `3+11+10`, Windows `8+3+11+10`), while Console Session `1+` interactive execution remained `BLOCKED` by SID mismatch (`sshSessionId=0` vs `consoleSessionId=1`). Preliminary `P5-F` build profiling on `15926b13` measured `35.963 s` (`lutara-ui` visual edit -> release `native_counter` GPU) and `21.121 s` (`cpu_gallery` CPU), recommending `P5-E2` outlining before any crate split or merge.
  - **Master `P5-P0` closure, DX12 reopen lifecycle, `P5-E2` outlining & post-`P5-E2` `P5-F` reevaluation (`C0–C11` verified):** Paired 7-round DX12 runs (`OffscreenRenderer::device_policy()` == `m3_16k` `4..8 MiB` / `16_384`, `allocator_report_summary()` reserved `20.00 MiB` at `S8_settled`) dropped `GPUProcessMemory.SharedUsage` from `78.82 MiB` back to **`0.00 MiB` (`0 B`)** at `after_drop` in all 7 rounds while proving bimodal `144 vs 223 MiB` PeakWS originates from async Intel DX12 UMD / FXC GC timing; `1/10/25/50` reopen sweeps confirmed `0` Lutara leaks (`priv_commit` plateau `71.04 -> 73.99 MiB`, `+0.06 MiB`/reopen, handles `224 -> 171`, `-57.07 MiB` settle decay within `500–2000 ms`). Adopting `P5-E2` (`E2-A` + `E2-C`; `E2-B` reverted cleanly) cut downstream `native_gallery` example compile `-82.6%` (`10.61 s -> 1.85–1.89 s`, overall `36.12 s -> 29.69–30.11 s`), cut `TextEngine::append_ui` `-12.5%` rel / `-29.1%` dbg (`55,119 -> 48,236 B`), and shrunk `cpu_window_counter` by `-52,712 B`, grounding the **18-criteria `P5-F`** decision to retain 7 crates today (preserving the `~12–15 s` incremental UI-edit split trigger).
  - **Windows CPU binary & historical `G6` correction:** `platform/windows-native` Windows `cpu_window_counter.exe` measured **`3.82 MiB` (`4,006,400 B`)** (`native_counter.exe` `8.25 MiB` / `8,652,288 B`) vs isolated Rune `hello-floor` (`b32a1b13...`) `31.05 MiB` (`32,559,616 B`). In Session `0`, `hello-floor` CPU-only (`RUNE_CPU_FIRST=only`) measured `6.10–6.45 MiB` `WorkingSetPrivate` vs Lutara `cpu_window_counter.exe` `1.86 MiB`, while Rune GPU modes fell back to CPU in Session `0` (`0x80070005`, `0.16 MiB` GPU Shared) — therefore historical fair competitor comparison **`G6`** is explicitly reconciled as **`BLOCKED / NOT RUN`** (`W0–W7` fair DX12 comparison belongs to future Console Session `1+` / `P5-H`). Interactive Console Session `1+` (`C8`) stays **`BLOCKED`** where Console Session `1` belongs to a different account SID (`sid_match == false`: `ssh_rid=1007` != `console_rid=1001`) until executed directly inside the owner's Console Session `1+`.

## Phase 4F development after public dev.5

Compare the same profile and target for a clean and warm counter, schedule,
report queue and editor workload. Separate process startup and file output
from steady-state interaction. Keep `m3_16k` unchanged. The historical `0.1.0-dev.2`
and `0.1.0-dev.4` comparisons above predate `0.1.0-dev.5` Phase 4F UI additions. Phase 5
follows 4F, before Phase 4D.

## Phase 4F picker & chart workload notes (`0.1.0-dev.5`)

Separate query filtering (up to 128 records) from viewport mounting. Measure calendar replacement, input and paint separately. Never reuse a target across archived source revisions.

### UI edit experiment after ce0948f

Keep the normal release profile for qualification. To iterate on the UI in
an optimized build, reuse one local target directory and run

```sh
cargo build --locked --offline -j1 --release --features cpu-headless --example cpu_gallery --timings --config profile.release.package.lutara-ui.incremental=true
```

On one Linux host the same two layout edits (clamp a gap, then restore it)
took 34.068 and 34.477 s using the standard release profile, 18.741 and
18.323 s with this override. These are supervised wall times including storage
sampling. Cargo attributed 11.84 and 11.70 s to the UI unit with incremental
reuse. Cache population still costs time and disk. The two observations do
not establish a portable threshold. Keep the first build, unchanged build,
changed compilation, downstream compilation and linker measurements separate.

A private experiment placed the UI foundation below charts, plot and workspace
in a separate compilation unit. Editing that foundation rebuilt both units.
The same edits took 34.725 and 33.782 s. This workload does not support a new
published crate. Leaf-only edit costs and other platforms remain separate gates.

For repeated edits to both a UI library and its example, the more effective
local override in this trial was workspace-wide incremental compilation.

```sh
cargo build --release --locked --offline -j1 --features cpu-headless --example cpu_gallery --timings --config profile.release.incremental=true
```

The same layout changes on ce0948f took 12.633 and 12.714 s under supervision.
Cargo's downstream example unit fell from 5.76/5.61 s to 0.24/0.25 s and
lutara-ui took 11.10/11.26 s. This is an iteration command. Keep release CI
and distribution builds on the standard profile. Reusing an incremental
target requires writable local storage. A new cache has an initial cost.

### Local edit loop and compiler provenance

Use the workspace MSRV or a compatible newer toolchain. Record `rustc -Vv`
**inside the build supervisor** and check Cargo's target metadata. An interactive
shell can select a different toolchain. The shell printed 1.99.1 during the
post-ce0948f report. Both retained target fingerprints and the supervised compiler
identify 1.100.1. This corrects the compiler label on the earlier local timings.
Do not lower the MSRV or use `--ignore-rust-version`.

For a short, renderer-free development loop from a checkout with attributed notes,
repeat this command after edits. Keep the target directory stable.

```sh
cargo build --release --locked --offline -j1 --example rich_text --config profile.release.incremental=true
```

Omit the override for distribution. Compare different profiles in separate
targets. Include cache creation and disk cost, no-op checks, application edits,
UI edits and final executable size. A change to history depth in a disposable
benchmark checkout is an invalidation probe only. The framework limit stays 16.

### Layout and capture measurements after 8cbfaf3

Compare the same form at a fixed origin and translated by one logical pixel,
with unchanged field contents, identical engine identity and equal wrapping width.
Include a fresh solve after width, height, alignment or gap changes. Report flat
forms separately from nested, wrapped, virtualized and intrinsic layouts.
For the CPU fixture time scene construction, rendering, PPM conversion, writes
and process lifetime separately. Writes to a null device exercise syscall cost,
while tmpfs runs also copy bytes and create files. Neither measures disk latency.
Use process-specific VmHWM samples when the launcher sets a common wait4 floor.

In twelve paired optimized runs on one Linux host, CPU process time for 63
frames including tmpfs output went from 206.065 to 191.256 ms (medians).
The in-memory PPM conversion probe went from 59.698 to 37.774 ms. The render
samples had high variance. These figures describe capture throughput, with
no corresponding claim about desktop frame rate.

A separate scratch experiment alternated 480 and 180 pixel blur widths on
a 480 × 240 surface, then held the smaller width and removed the effect.
Twofold shrinking retained 44,160 instead of 115,200 bytes while small but
changed capacity 81 times instead of twice over 100 frames. Keep fourfold
shrinking and release on removal. The tile experiment replayed all ordered
rounded rectangles into a translated surface and checked the complete output.
A full-size tile added a copy. Backdrop dependencies, damage propagation,
animation and arbitrary clips still require validation before partial redraw
can enter the renderer.

For a separate renderer-free check on `332efee`, build the `rich_text`
example with `--no-default-features` using a new target for each profile.
Edit the label and restore it, then change history depth from 16 to 15
**in the disposable copy only** and restore it. The observed values below
are supervised wall seconds on one Linux i3-8100T host (Rust 1.100.1).
The app row uses Cargo's own seconds because the supervisor's sampling
interval dominates subsecond tasks.

| Work | Standard release | Incremental override |
| --- | ---: | ---: |
| Empty target, one build | 24.708 | 27.127 |
| Warm no-op | 1.334 | 1.337 |
| Label edit / restore, Cargo only | 0.46 / 0.53 | 0.22 / 0.22 |
| Document edit / restore | 21.343 / 22.361 | 4.195 / 4.273 |
| Incremental directory after restore, allocated bytes | 4,096 | 70,602,752 |
| Stripped example, bytes | 843,992 | 858,584 |

The two examples measure different feature graphs and edit locations.
Keep the earlier CPU capture workload as its own series. These observations
support a local iteration option, with no change to the release profile.

### Post-2026-12-22 Rune Re-Audit Methodology & Bounded Experiment Proposals

The read-only audit of `anomalyco/rune@6d6ee55d6` reinforces three strict measurement rules for Phase 5 (`P5-A`..`P5-I`, `P5-R1`..`P5-R9`):

1. **Five-domain memory separation (`MemoryDomain`):** Always report and never conflate (a) OS process Private Working Set / Linux PSS, (b) Rust heap live bytes vs allocator retention, (c) Lutara logical GPU/CPU cache bytes, (d) `wgpu`/`gpu-allocator` suballocated vs reserved backing blocks, and (e) WDDM/DRM driver & swapchain residency. Direct DX12 cannot eliminate WDDM driver/swapchain floors (~60 MB bare on discrete RTX at 480×320 in upstream claims); dropping below the driver floor requires `desktop-cpu` (zero D3D12 device) or opt-in `release_gpu_when_minimized(after)`.
2. **Upstream claims vs. verified evidence:** Upstream Rune `examples/hello-floor/README.md` figures (`22.2–23.3 MB` Intel Iris Xe, `69.1–70.1 MB` RTX, `9.5–9.7 MB` `RUNE_CPU_FIRST=only`) are pre-direct-DX12 `wgpu`-era single-run author claims (Nov 25, 2026) with no post-direct-DX12 re-measurement in-tree; Rune's `research/35-wgpu-vulkan-dx12-cost.md` measured `< 0.1 ms` `wgpu` overhead on Vulkan/DX12 software drivers and no paired real-hardware Vulkan/DX12 benchmarks exist comparing shipped direct backends against `wgpu`. Treat upstream claims strictly as hypotheses, never as Lutara proof.
3. **Bounded Phase 5 experiment queue (Strategy B, zero `unsafe`, zero new dependencies):**
   - **`EXP-1` (`P5-C`/`P5-P0`):** Measure opt-in `release_gpu_when_minimized(after)` Private Working Set and `GPUProcessMemory.SharedUsage` recovery on physical Linux desktop and Windows Console Session `1+` (once authorized SSH access resumes) vs settled `m3_16k` idle.
   - **`EXP-2` (`P5-C`/`P5-E1`):** Compare Lutara's current `4x` shrink + immediate drop on removal against a delayed two-stage FSM (`4x` immediate OR two consecutive `<= 50%` idle rest ticks) on alternating blur/atlas resize workloads to eliminate the 81-resize churn observed in `post-8cbfaf3`.
   - **`EXP-3` (`P5-B`/`P5-D`):** Prototype compact 24 B glyph instancing + 4 KiB style uniform table and a 256×48 B GPU `SpatialNode` scroll table on `100k` `DataGrid` and `RichTextEditor` workloads, measuring upload bytes, GPU pass time, and pixel parity (`<= 3` RGB).
   - **`EXP-4` (`P5-D`/`P5-R3`):** Prototype 2-frame priming + `BackdropPrefixSig` prefix-proven halo exemption and 3-tier `LayerPartialMode` hazard soundness (`DisjointOnly`/`SelfContained`/`Pointwise`) before admitting retained partial redraw to production, plus startup-vs-auxiliary `wgpu::PipelineCache` cold-start testing (skipping proprietary NVIDIA `GLCache`).
   - **`EXP-5` (`P5-F`/`P5-E2`):** Measure `#[inline]` removal on cold drop/builder arms, `Cargo.toml` dev/test per-package optimization splits (`debug = "line-tables-only"`, Windows `rust-lld`), and compile-time `size_of` locks without changing the 7-crate release graph or release optimization profile.
   - **`EXP-6` (`P5-H`, blocked on physical Windows Console Session `1+`):** When authorized physical desktop access resumes, run matched Console Session `1+` `W0`/`W1` comparisons between Lutara (`m3_16k` DX12 + `desktop-cpu`) and pinned Rune (`6d6ee55d6`) on identical adapter, window dimensions, pinned font, and five-domain counters.

### Measured Strategy B Results (`dev` `b8e9784`..`ecacdc3`, Release Verification)

| Experiment / Gate | Hardware / Backend | Measured Outcome (`tests/phase5_strategy_b.rs` & CLI/Xvfb) |
| --- | --- | --- |
| `EXP-1` Lifecycle & 20-cycle minimize/restore | Core FSM + Intel UHD 630 + Lavapipe | `cycles=20 final_generation=41`; Intel active `logical=237928 B`, `alloc=2859048 B`, `reserved=12582912 B`, `rss=36216832 B`, `pss=32369664 B`, `drm=36642816 B`; `20`-cycle Vulkan PASS on Intel (`alloc_flat=2859048 B`) & Lavapipe (`alloc_flat=2793216 B`) |
| `EXP-2` Staged shrink (`480 <-> 180` px) | Core FSM + CPU + Intel UHD 630 + Lavapipe | FSM `80 -> 2` allocs (`settled_bytes=44160`); CPU `alt_allocs=1 settled_allocs=2` (`7200 -> 3000 B`); GPU `alt_allocs=1 settled_allocs=2` (`468000 -> 192120 B`) |
| `EXP-3` Compact `28 B` glyphs + mask dedup + `32 B` spatial scroll | Intel UHD 630 + Lavapipe | `DataGrid`: `63588 -> 25428 B` (`-60.0%`, `410` glyphs / `71` unique masks, max RGB delta `2` Intel / `1` Lavapipe); `RichTextEditor`: `56844 -> 24576 B` (`-56.8%`, `409` glyphs / `165` masks, delta `1`); `SpatialTable` scroll: `128988 -> 32 B` (`99.98%` update drop, delta `1` Intel / `0` Lavapipe) |
| `EXP-4` Sound CPU partial redraw (`1280x800`) | Linux CPU release (`--release`) | `full_median_us=6091` vs `partial_median_us=9` (`676.78x` speedup; conservative 2-frame priming & backdrop/halo fallback; `0` byte delta vs full render oracle) |
| `EXP-5` Binaries & incremental edit timings | Linux `rustc 1.100.1` (`dev` vs `line-tables-only`) | Stripped release examples: `editor_toolkit` `744,200 B`, `cpu_counter` `4,224,632 B`, `cpu_gallery` `4,913,160 B`, `cpu_window_counter` `6,737,336 B`, `native_counter` `11,400,720 B`; `rich_text` incremental `0.23s` (`dev`) vs `0.18s` (`line-tables-only`), `cpu_gallery` `0.56s` (`dev`) vs `9.31s` (first `line-tables-only` link) |
| `Xvfb` hover coalescing & parity | Linux X11 Xvfb + Intel (`3.69 s`) + Lavapipe (`12.69 s`) | `cpu_window_counter --trace`: `coalesced_cursor_moves=30`, `self_redraws=0`, `redraws=1`, `resources released window_state=true`; `11/11` existing GPU offscreen suites PASS (`--test-threads=1`) |
| `EXP-6` & `kiviTuner` `6A/6B` | Windows `BLOCKED`; Linux `kiviTuner@660aba9` (`migration/lutara`) | `EXP-6`: **BLOCKED** (credential remediation pending). Initial `pilot-lutara` (`ecacdc3`): `6,673,184 B` stripped, `VmRSS=12,920 KiB`, `Pss=10,861 KiB`, `3/3` pilot & `18/18` `kivi-core` tests (`0` root `Cargo.lock` diff; Linux CPU/Xvfb read-only fixture only; Tauri runtime RAM not benchmarked) |

### Hardened Strategy B & 3-Trial Paired Follow-Up (`dev` `97dd92c`..`881985c`, `kiviTuner@e361a5a`)

| Workload / Suite | Conditions & Scope | Measured Outcome (`--release` / 3-Trial `-j2` / Xvfb) |
| --- | --- | --- |
| `EXP-1..4` stress & 17-hazard oracle | Parallel isolated `--release` (`tests/phase5_strategy_b.rs`, `c548a68`); no `--test-threads=1` | `exp1_gpu_stress` `25` cycles + multi-window isolated (`0` delta; Intel `rss=36,601,856 B` / `pss=32,745,472 B` / `alloc=2,854,952 B`; Lavapipe `rss=216,231,936 B` / `alloc=2,754,560 B`); `exp2_stress` `slow_changes=1`; `exp3_gpu_stress` `100k x 128` grid `-68.4%` (`delta=2` Intel / `1` Lavapipe), `80`-color (`delta <= 1`), `70`-spatial HiDPI `1.5x` (`delta=0`), dense scroll `32 B`; `exp4_17_hazard_classes=PASS` (`0 B` delta), `exp4_cpu_1280x800` `6,144 -> 9 us` (`682.67x`) |
| Parallel visual parity (`4129a69` / `881985c`) | CPU `--lib` (`22/22`) + Intel UHD 630 & Lavapipe `--lib` (`11/11`) & `component_pixels` (`10/10`) without `--test-threads=1` | `45` isolated SHA-256 manifests / `584` files verified cleanly via `sha256sum -c` (`9` `cpu`, `18` `vulkan-intel-8086-3e91`, `18` `vulkan-lavapipe`, `0` cross-suite overwrites) |
| `EXP-5` 3-trial paired build benchmarks (`-j2`) | `rustc 1.100.1` Linux isolated bench target (`dev` full vs `line-tables-only`; release `CARGO_INCREMENTAL=0` vs `1`) | Target size `-41.2%` (`1,894,020,152 -> 1,112,877,813 B`), `warm_cpu_gallery_link` `-74.7%` (`13.0451 -> 3.2985 s`), `edit_rich_text` med `0.8452 -> 0.5320 s`, `edit_cpu_gallery` med `0.8734 -> 0.6087 s`, release incremental `rich_text` edit `-51.5%` (`0.5894 -> 0.2857 s`), stripped release examples `1.02`–`6.48 MiB` |
| Xvfb `SoftPresenter` incremental & lifecycle | `cpu_window_counter`, `custom_chrome`, `workspace_windows` (`--trace`, `Escape` exit `0`) | `cpu_window_counter`: Frame 1 `Full` (`366 us`, `57/57`) -> Frame 3/4 `Partial dirty_rects=1 replayed=5/58 render_us=25`/`24`, `coalesced_cursor_moves=4`, `idle_frames_delta=0`, `resources released window_state=true`; `custom_chrome` & `workspace_windows`: `self_redraws=0` |
| `kiviTuner` hardened pilot (`e361a5a`) | `pilot-lutara` (`["desktop-cpu", "visualization"]`, `245` pkg lock, pinned `881985c`, 3-trial `--headless-bench` `1200x760`) | Unstripped `9,328,472 B` / stripped **`6,679,792 B` (`6.37 MiB`)**; 3-run median `VmRSS=12,812 KiB`, `VmHWM=12,812 KiB`, `Pss=10,691 KiB`; `11/11` zero-warning pilot & `54/54` domain unit tests PASS; Xvfb trace `2` frames (`3493`/`2061 us`), `resources released window_state=true`, `Escape` exit `0` |

### Final Targeted Pre-`0.1.0-dev.6` Closures (`dev` `099dd36` / `f714ca1`, `kiviTuner@a4885e1`)

| Finding / Workload | Methodology & Scope | Measured Outcome |
| --- | --- | --- |
| **4A · Intel DRM residency** | `drm-client-id:` deduplicated in `sample_os_memory_domains`; 5x isolated `--exact` + sequential Intel UHD 630 | Flat **`drm = 15,241,216 B` (`14.54 MiB`, `0 B` variance)**, `logical = 237,928 B`, `alloc = 2,859,048 B`, `reserved = 12,582,912 B`, `rss = 23,375,872..23,732,224 B`, `pss = 19,722,240..20,040,704 B`, `after15_logical = 237,928 B`. Earlier `34.94 -> 49.41 MiB` was parallel multi-test process-wide DRM aggregation (`drm = 33,509,376 B` parallel), not a framework leak |
| **4B · `100k x 128` DataGrid uploads** | Separated 4 upload metrics on Intel UHD 630 & Lavapipe (`tests/phase5_strategy_b.rs`) | Initial: `151,084 -> 47,704 B` (**`-68.4%`**); glyph-only (incl. style uniform): `142,744 -> 39,364 B` (**`-72.4%`**); incremental scroll: dense `71,128 -> 32 B` (**`-99.96%`**) / canonical `128,988 -> 32 B` (**`-99.98%`**); total combined: `293,340 -> 66,388 B` (**`-77.4%`**). RGB delta `<= 2` Intel / `<= 1` Lavapipe |
| **4C · Partial redraw & no-op** | Skipped unused Frame-1 fingerprinting (`Cold -> Priming`) + safe 8-byte `chunks_exact(8)` `Fnv::write_bytes` | `exp4_17_hazard_classes=PASS` (`0 B` delta), `exp4_cpu_1280x800` `6,358 -> 10 us` (`635.80x`); live Xvfb `cpu_window_counter` `mode=Partial dirty_rects=1 replayed=5/58 render_us=21`/`21`, `coalesced_cursor_moves=10`, `Escape` exit `0` |
| **Paired `kiviTuner` (`ecacdc3` vs `099dd36`)** | LKG `660aba9` (`ecacdc3`) vs local `a4885e1` (`099dd36`, 3-trial `--headless-bench` `1200x760`, CPU) | LKG: `3/3` pilot, `VmRSS=12,952 KiB`, `Pss=10,671 KiB`, `inc_tab_us=1,820`, unprimed `inc_noop_us=1,042..5,536 us` (`Full`). Candidate `a4885e1`: `6,688,688 B` stripped, `11/11` pilot + `54/54` domain tests, `VmRSS=12,964 KiB`, `Pss=10,855 KiB`, `inc_tab_us=1,604 us`, primed `RedrawMode::Unchanged` **`77..211 us` (`12.9x–25.1x` vs `warm_us`)** |
| **Visual parity & CI (`f714ca1`)** | Parallel CPU/Intel/Lavapipe capture suites + GitHub Actions `CI`/`Security` | `45` manifests / `584` files `sha256sum -c` PASS; `Lutara-dev6-final-visual-review.zip` (`8,352,274 B` / `7.97 MiB`, `29/29` verified); CI `51121676722` **`7/7` `success`** (incl. `macos-15-intel`); Security `51121676579` **`4/4` `success`** |

### Pre-`0.1.0-dev.8` Final Stability Qualification (`dev` @ `8937580`)

| Adapter / Workload | Methodology | Measured Outcome |
| --- | --- | --- |
| Intel UHD 630 Vulkan (`Mesa 25.0.7-2+deb13u1`, `1.4.305`) | `VK_ICD_FILENAMES=intel_icd.json` `phase5_strategy_b::gpu_experiments --ignored` (`5/5` PASS, `5.85s`) | `exp1_gpu_active`: logical `237,928 B`, GPU alloc `2,859,048 B` (`2.73 MiB`), GPU reserved `12,582,912 B` (`12.00 MiB`), RSS `47,124,480 B` (`44.94 MiB`), PSS `43,692,032 B` (`41.67 MiB`), DRM resident `42,622,976 B` (`40.65 MiB`). `exp1_gpu_20_cycles`: `alloc_flat=2,859,048 B` (`0 B` drift). `exp1_gpu_stress` (`25` cycles, isolated multi-window): RSS `53,284,864 B`, PSS `49,656,832 B`, alloc `2,854,952 B`. `exp2_gpu`: `alt_allocs=1`, `settled_allocs=2`, peak `468,000 B`, settled `192,120 B`. `exp3`: datagrid `60.0%` (`63,588 -> 25,428 B`, delta `2`), richtext `56.8%` (`56,844 -> 24,576 B`, delta `1`), spatial scroll `99.98%` (`128,988 -> 32 B`, delta `1`), `100k` grid initial `68.4%` (`151,084 -> 47,704 B`), glyph `72.4%` (`142,744 -> 39,364 B`), dense scroll `99.96%` (`71,128 -> 32 B`), total `77.4%` (`293,340 -> 66,388 B`). |
| Lavapipe Vulkan (`llvmpipe LLVM 19.1.7`, `Mesa 25.0.7-2+deb13u1`, `1.4.305`) | `VK_ICD_FILENAMES=lvp_icd.json` `exp1_gpu_20_cycle --ignored` (`1/1` PASS, `13.14s`) | `exp1_gpu_active`: logical `237,928 B`, GPU alloc `2,793,216 B` (`2.66 MiB`), GPU reserved `8,388,608 B` (`8.00 MiB`), RSS `170,708,992 B` (`162.80 MiB`), PSS `167,191,552 B` (`159.45 MiB`), DRM `None`. `exp1_gpu_20_cycles`: `alloc_flat=2,793,216 B` (`0 B` drift). |
| Xvfb Lifecycle (`cpu_window_counter`, `workspace_windows`, candidate `kiviTuner` `pilot-lutara`) | Headless Xvfb `1280x800x24`, `--trace`, X11 `WM_DELETE_WINDOW` + `Escape` + `5x xdotool windowclose` | All exit `0` (`resources released window_state=true`, `self_redraws=0` during idle). Candidate `pilot-lutara` `8s` `windowclose` also exit `0`. |

### `0.1.0-dev.8` Paired GPU Residency Reconciliation (`f61c5ea`, Stage B)

5 sequential isolated `--exact --ignored` trials per revision on `Intel(R) UHD Graphics 630 (CFL GT2)` (`0x8086:0x3e91`, `Mesa 25.0.7-2+deb13u1`, Vulkan `1.4.305`, `exp1_gpu_20_cycle_minimize_restore_and_release_recreate_parity`):

| Revision | Logical (B) | GPU Alloc (B) | GPU Reserved (B) | DRM Resident (B) | RSS Median (B) | PSS Median (B) | `after15` / `alloc_flat` (B) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `v0.1.0-dev.6` (`cc7b01b`) | `237,928` | `2,859,048` (`2.73 MiB`) | `12,582,912` (`12.00 MiB`) | **`15,241,216` (`14.54 MiB`, `0 B` drift)** | `35,983,360` | `32,626,688` | `237,928` / `2,859,048` |
| `v0.1.0-dev.7` (`a8561f0`) | `237,928` | `2,859,048` (`2.73 MiB`) | `12,582,912` (`12.00 MiB`) | **`15,241,216` (`14.54 MiB`, `0 B` drift)** | `36,016,128` | `32,680,960` | `237,928` / `2,859,048` |
| `dev.8` candidate (`f61c5ea`) | `237,928` | `2,859,048` (`2.73 MiB`) | `12,582,912` (`12.00 MiB`) | **`15,241,216` (`14.54 MiB`, `0 B` drift)** | `36,143,104` | `32,783,360` | `237,928` / `2,859,048` |

Root cause of earlier `40.65 MiB` (`42,622,976 B`) figure: reproduced 1:1 on `f61c5ea` by running all 5 GPU tests concurrently in one process (`5/5 PASS` in `5.13s`), aggregating `/proc/self/fdinfo` across 5 simultaneous Vulkan contexts. Lavapipe isolated run (`f61c5ea`): `alloc=2,793,216 B`, `reserved=8,388,608 B`, `drm=None`, `alloc_flat=2,793,216 B` (`0 B` drift).

### Phase 5 Selective Optimization & Windows 11 Console Session `1` DX12 `EXP-6` (`8deed72` vs `7e822d4`/`5042a73`)

Measured locally on `perf/phase5-rune-blood-optimization` (`8deed72`, `Cargo.lock` SHA-256 unchanged `351349ce93c1d53ecd364a3aad2bfde2c2952f1474f75fc68cec372bbb7fc674`, `0` unsafe):

| Surface / Workload | Baseline (`5042a73` / `7e822d4`) | Candidate (`8deed72`) | Delta / Notes |
| --- | --- | --- | --- |
| Linux CPU `GlobalAlloc` probe (`charts_5x_paint`) | `6,330.45 us` (`682` allocs / `864,611 B`) | `93.79 us` (`65` allocs / `34,715 B`) | `67.50x` faster (SDF mask cache) |
| Linux CPU probe (`grid_row_at_500_overrides_x1000`) | `554.89 us` | `52.11 us` | `10.65x` faster (`O(log K)` binary search) |
| Linux CPU probe (`hexview_1g_paint` / `datagrid_100k_paint`) | `3,175.49` / `2,353.65 us` (`10,523` / `3,792` allocs) | `400.10` / `612.40 us` (`11` / `12` allocs) | `7.94x` / `3.84x` faster |
| Linux CPU probe (`spinner_append_paint` / `warm_set_view_and_paint`) | `140.28` / `253.74 us` (`263` / `549` allocs) | `38.66` / `143.95 us` (`10` / `293` allocs) | `3.63x` / `1.76x` faster |
| `exp4_cpu_1280x800` (Linux / Windows MSVC) | `6,091 -> 9 us` / `5,794 -> 10 us` (`579.40x`) | `5,944 -> 6 us` (`990.67x`) / `5,828 -> 6 us` (`971.33x`) | `0 B` delta across 17 hazard classes |
| Intel UHD 630 Vulkan `5x` isolated `exp1` | `logical=237,928 B`, `alloc=2,859,048 B`, `drm=15,241,216 B` | `logical=237,412 B`, `alloc=2,859,048 B`, `drm=15,241,216 B` | `-516 B` logical, `0 B` DRM drift; `exp3_datagrid` `25,368 B` (`60.1%`), `grid100k` `47,644 B` (`68.5%`) |
| Linux Xvfb `cpu_window_counter` live `Partial` | `render_us=21..25` (full-buffer XRGB copy) | `render_us=14..20`, `convert_us=2..3`, `present_us=3..6` | `buffer.age() == 1` + `present_with_damage`; `5/5` `windowclose` |
| Windows Session `0` DX12 (`31.0.101.2145`, `5/5` PASS) | `logical=237,928 B`, `alloc_flat=3,473,408 B`, `exp3_datagrid=25,428 B` | `logical=237,412 B`, `alloc_flat=3,473,408 B`, `exp3_datagrid=25,368 B` | `DIFF=True` across `7/7` EXEs (`+0.34%..+0.64%`), deltas `2/1/0` |
| Windows Session `1` `cpu_window_counter` / `cpu_window_gallery` | `WorkingSetPrivate` `3.09` / `7.57 MiB` (`render_us` `1,745/2,032`) | `3.11` / `7.59 MiB` (`render_us` `1,153/1,148`) | `GPU=0 B`, `0 ms` 5s idle, `-34%..-43%` gallery render |
| Windows Session `1` DX12 `native_counter` cold / warm | `28.80` / `25.58 MiB` (`gpu_shared` `24.53` / `24.00 MiB`) | `28.58` / `25.52 MiB` (`gpu_shared` `24.53` / `24.00 MiB`) | Cold `ws_peak ~75 MB` vs warm `~62 MB`; warm `cpu5s` `46.87 -> 15.63 ms` |
| Windows Session `1` DX12 `native_gallery` / `glass` / `gpu_windows` | `29.40` / `30.96` / `30.48 MiB` (`gpu_shared` `31.15` / `28.05` / `29.79 MiB`) | `29.52` / `30.89` / `29.99 MiB` (`gpu_shared` `31.15` / `28.05` / `29.79 MiB`) | `0 ms` 5s idle on `p5`; PNG visual check clean |
| Paired `kiviTuner` `53252b0` (3-trial medians, Linux CPU) | `=0.1.0-dev.8`, `14,347,016 B` stripped, `VmRSS=16,480 KiB`, `Pss=14,370 KiB` | Patch `8deed72`, `14,381,896 B` (`+0.24%`), `VmRSS=17,160 KiB` (`+4.1%`), `Pss=15,001 KiB` (`+4.4%`) | `explorer` `scroll_p95` `-48.2%..-49.4%`, `sync_layout` `-38.3%`, `heatmap_scroll` p50 `-29.8%`, `resize` p50 `-28.5%`, `split_wave` `-25.9%`, `split_3d` `-22.4%`, `telemetry_20hz` `17,873 -> 13,915 us` (`-22.1%`) |

All Windows memory domains above use `Win32_PerfFormattedData_PerfProc_Process.WorkingSetPrivate` and `\GPU Process Memory(*)\{Shared Usage,Dedicated Usage,Total Committed}` separately from Linux `VmRSS`/`PSS`, `AllocatorReport`, and DRM residency. Matched Rune `W0/W1` Session `1` comparison remains open under `P5-H`.

## Phase 5 Final Stability Verification Snapshot (`4dfcb23` / `0c513c6`)

Measured on `perf/phase5-rune-blood-optimization` (`4dfcb23` rendering/runtime code; `0c513c6` updates only `zbus`/`zbus_macros` to `5.19.1`):

| Surface / Workload | Observed Value | Notes |
| --- | --- | --- |
| Cold-vs-warm CPU `GlobalAlloc` probe (`measure` / `append_ui`) | `161.00 us` (`126` allocs, `66,988 B`) -> `0.10 us` (`0` allocs); `388.00 us` (`148` allocs, `32,716 B`) -> `4.22 us` (`0` allocs) | Disposable release probe; `idle_render_incremental` `4.65 us / 0` allocs, `hover_no_change_dispatch` `0.15 us / 0` allocs |
| Cold-vs-warm CPU probe (`charts_5x` / `datagrid_100k` / `hexview_1g` / `spinner`) | `7,521 -> 2,382 us` (`554 -> 55` allocs); `2,559 -> 291.90 us` (`4,795 -> 1` alloc); `3,497 -> 242.30 us` (`8,480 -> 19` allocs); `163 -> 11.98 us` (`42 -> 2` allocs) | `text_edit_rebuild_paint` `3.45 us / 7.85` allocs (`5,862.55 B/iter`) |
| Intel UHD 630 Vulkan `5x` isolated `exp1` | `logical=237,412 B`, `alloc=2,859,048 B`, `reserved=12,582,912 B`, `drm=15,241,216 B` | `0 B` drift across all 5 runs (`rss=34.73..34.93 MiB`, `pss=31.74..31.92 MiB`); Lavapipe `exp1` `alloc=2,793,216 B`, `drm=None` |
| Linux Xvfb `cpu_window_counter` (`5/5` cycles) | Frames 1-2 `Full 57/57` (`render 1,816..2,486 us`, `convert 1,276..2,474 us`); Frames 3-7 `Partial 5/58` (`render 270..283 us`, `convert 20..34 us`, `present 29..34 us`) | `custom_chrome` and `workspace_windows` exit `0` |
| Windows Session `0` DX12 `5x` isolated `exp1` | `logical=237,412 B`, `alloc=3,473,408 B`, `reserved=12,582,912 B` | `0 B` drift across all 5 runs (`69.32..82.80 s` each); `5/5` strategy B + `2/2` stability PASS |
| Windows Session `1`/`1B` `gpu_windows` (real `.NET` `ExitCode`) | `cand_cycle1..3`: `WorkingSet64` `62.23..73.83 MiB` (`65,249,280..77,418,496 B`), `PrivateMemorySize64` `41.45..44.02 MiB` (`43,466,752..46,157,824 B`), `GPU Shared` `31.36..32.54 MiB` (`32,886,784..34,119,680 B`), `REUSED_DEV=True RC=0` | `AFTER_CLOSE_AUX=1`; `AFTER_REOPEN=1/1/2` (timing quirk documented); `dev8_cycle1`: `AFTER_REOPEN=2 RC=0` |
| Windows Session `1`/`1B` `EXP-6` (`dev8` vs `cand`, all `RC=0`) | `cpu_counter` `START 1297->1204 ms` (`PrivateMemorySize64` `3.76 MiB`, `3,940,352 B`); `cpu_gallery` `convert 576..578->14 us`; `custom_chrome` `render 14,138->2,054 us`; `native_counter` warm `WorkingSet64` `57.99 / 58.05 MiB` (`60,805,120 / 60,866,560 B`, `GPU Shared` `24.00 MiB`, `25,169,920 B`); `native_gallery` `WorkingSet64` `66.45->65.90 MiB` (`69,681,152->69,103,616 B`, `GPU Shared` `32.84 MiB`, `34,430,976 B`) | `glass.exe` cold DX12 compile ~13s on both (`dev8` `13,049 ms` `WorkingSet64` `67.82 MiB` / `PrivateMemorySize64` `49.14 MiB` / `GPU Shared` `27.92 MiB` / `staging=33524`, `cand` `12,964 ms` `WorkingSet64` `67.75 MiB` / `PrivateMemorySize64` `47.89 MiB` / `GPU Shared` `27.92 MiB` / `staging=32756`, `backing_bytes=384,736`, `fallback=0`) |
| Paired `kiviTuner` `53252b0` Linux (3-trial medians) | `=0.1.0-dev.8` -> `4dfcb23`: `inc_tab_us 9,500->7,144` (`-24.8%`), `split_wave p50 10,763->7,882` (`-26.8%`), `split_3d p50 12,313->9,722` (`-21.0%`), `heatmap_scroll p50 9,479->6,542` (`-31.0%`), `resize p50 8,665->6,115` (`-29.4%`), `telemetry_20hz p50 17,983->13,844` (`-23.0%`), `explorer_10k scroll_p95 1,464->797` (`-45.6%`) | Stripped `14,344,960->14,383,968 B` (`+0.27%`); `VmRSS 16,832->17,116 KiB` (`+284 KiB`), `Pss 14,687->15,031 KiB` (`+344 KiB`), `64m rss 97,552->97,792 KiB` (`+240 KiB`) |
| `kiviTuner` `53252b0` Windows vs `4dfcb23` | `86/86` tests, release exe `14,874,624 B`, headless `RC=0` (`inc_tab_us=5,115`, `single_edit_us=706`, `undo_256_rss_delta_kib=0`), GUI `START 1080 ms` (`WorkingSet64` `27.86 MiB`, `29,208,576 B`; `PrivateMemorySize64` `13.27 MiB`, `13,914,112 B`; `RC=0`) | Disposable workspace removed; `kiviTuner` repo untouched |

Note: Session `1`/`1B` stability rows above report `.NET` `Process.WorkingSet64` and `Process.PrivateMemorySize64` alongside `\GPU Process Memory(*)\Shared Usage`; they are distinct from `Win32_PerfFormattedData_PerfProc_Process.WorkingSetPrivate`, Linux `VmRSS`/`PSS`, `AllocatorReport`, and DRM residency.

### `0.1.0-dev.9` Deterministic `gpu_windows` Reopen Check (`2026-12-30`, Windows 11 Session `1`)

| Cycle | `INIT` -> `AFTER_CLOSE` -> `AFTER_REOPEN` | `NEW_HWND` / `REUSED_CNT` / `LIVE1` | `WorkingSet64` | `PrivateMemorySize64` | `GPU Shared` | `RC` |
| --- | --- | --- | --- | --- | --- | ---: |
| `1` | `2 -> 1 -> 2` | `True` / `2` / `True` | `72.89 MiB` (`76,435,456 B`) | `43.96 MiB` (`46,100,480 B`) | `31.77 MiB` (`33,316,864 B`) | `0` |
| `2` | `2 -> 1 -> 2` | `True` / `2` / `True` | `63.07 MiB` (`66,134,016 B`) | `42.42 MiB` (`44,478,464 B`) | `31.77 MiB` (`33,308,672 B`) | `0` |
| `3` | `2 -> 1 -> 2` | `True` / `2` / `True` | `63.18 MiB` (`66,248,704 B`) | `42.64 MiB` (`44,711,936 B`) | `31.77 MiB` (`33,308,672 B`) | `0` |

Note: `RELEASED_CNT=3`, `ERR=False`, `FG_MATCH=True`, `EXITED=True` on all `3` cycles. DX12 cold `glass.exe` compile (`~13 s`, unchanged from `0.1.0-dev.8`) remains an optimization backlog item.
