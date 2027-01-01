# Lutara — Engineering Constitution

**Current directive.** Deliver the owner-authorized dev.10 security release separately from Phase 5 performance experiments. Verify the [application lock](SECURITY.md#linux-accessibility-dependency-check) on upgrades. Preserve all physical gates.

**December release history.** Development preview `0.1.0-dev.9` is prepared for release across all seven crates (owner-authorized 2026-12-30, superseding `0.1.0-dev.8` at `7e822d4`) with Phase 5 Rune/Blood-inspired safe-Rust optimizations (bounded text/chart caches, `O(log K)` `GridRowHeights::row_at`, `ImageBuffer` content IDs, `softbuffer` `buffer.age() == 1` + `present_with_damage`, glass/external texture reuse, shared 3D pipelines, opaque clear collapse), final stability hardening (`40 MiB` viewport scratch & `32 MiB` external RGBA FIFO caps, monotonic presenter error tokens, `Wake::Accessibility` bounds sync, `Guard::matches_token`, dynamic `gpu_windows` titles), deterministic Windows 11 Console Session `1` DX12 qualification (`EXP-6`, 3/3 `gpu_windows` reopen `NEW_HWND=True REUSED_CNT=2 LIVE1=True RC=0`, lazy Win32 clipboard init `PASS`, owner non-text clipboard preserved), and `RUSTSEC-2026-0724` resolution (`zbus`/`zbus_macros` `5.19.1`; `329` external pins, `#![forbid(unsafe_code)]`). Follow the 2026-12-22 owner-approved execution sequence in [current priorities](ROADMAP.md): `0.1.0-dev.9` release (`main`, OIDC `crates.io`, `v0.1.0-dev.9`, `lutara-web`) -> `kiviTuner` promotion to `=0.1.0-dev.9` -> remaining physical Phase 4F & Phase 5 validation (Windows DPI/Narrator/IME/energy/DX12 cold glass compile backlog, Linux DRI3/Wayland/Orca/IME, macOS Metal/`dispatch 0.2.0`/`winit 0.31.0-beta.5` isolated at `e0e9cd0`) -> deferred Phase 4D Gallery & Lab -> Phase 7 production readiness. Check the [API vocabulary](docs/api-design-guidelines.md) and run `python3 -B tools/components.py` before advertising an API. Keep physical drop, assistive-technology, and platform qualification separate from deterministic dispatch.

## Identity

- Project: Lutara
- Developer: KaivyLabs
- Origin: Indonesia
- Inspiration: Javan langur and Nusantara
- License target: MIT OR Apache-2.0
- Repository: kaivyy/lutara

## Mission

Build an independently implemented, reusable, general-purpose native Rust GUI
framework and rendering engine for everyday desktop applications as well as
IDEs, engineering and scientific tools, and creative editors (timelines, node
graphs, 3D viewports, and audio/media workstations). Example windows, galleries,
dashboards, and visualizations serve demonstration, testing, validation, and
benchmarking. End-user applications, browser engines, game engines, graphics
API replacements, and application-specific domain engines (DSP, media
encoding, physics, ECU logic) remain outside Lutara's core scope.

**LUTARA — Native performance. Limitless design.**
*(Foundation motto: Beautiful by default. Simple by design. Native by nature.)*

Customization must stay approachable and unrestricted without forking. Keep
the ordinary path lightweight, the advanced path explicit, and the cost of
each choice measurable.

## Permanent product principles

Apply the permanent product contract (`Super fast`, `Super lightweight`,
`Super luxurious`, `Super responsive`, `Super dynamic`, `Super complete`,
`Super customizable`, `Native-first`, `Cross-platform-oriented`,
`Backend-agnostic`, `Beginner-friendly`, `Agent-friendly`,
`Energy-efficient`, `Maintainable`, `Anti-bloat`, and `Anti-overengineering`)
and record which claims still need qualification:

1. **Easy to use, including for beginners.** Verify the ordinary path with a
   small runnable example and clear, predictable defaults.
2. **Rapid development with minimal boilerplate.** Use typed Rust composition
   and app-owned state. Offer progressive customization through tokens, themes,
   variants, local overrides and custom composition. Keep rendering, resource
   management and native integration inside Lutara.
3. **Agentic-friendly without AI runtimes.** Reuse the component tree,
   semantic identity, layout, and ordinary event dispatch for logic tests.
   Capture screenshots on demand. Keep optional external agent tooling outside
   the production runtime. General CLI, MCP and RPC integration remain deferred.
4. **Exceptionally fast and responsive.** Check invalidation and input behavior
   and measure representative workloads before making performance claims.
5. **Premium, elegant and professional by default.** Inspect rendered states
   for hierarchy, contrast, alignment and focus. Take visual inspiration from
   shadcn and typed styling inspiration from Tailwind. Use official docs or
   targeted source inspection where useful and implement independently.
6. **Exceptionally resource and energy efficient.** Track applicable CPU,
   GPU, RAM, VRAM, storage, compilation and energy costs with reproducible
   evidence. Measure physical energy separately from headless correctness.
7. **Unrestricted customization and no-fork visual freedom.** Excellent
   defaults must never impose a mandatory visual identity. Developers must be
   able to customize or replace components, icons, fonts, geometry, layouts,
   materials, shaders, animations, scrollbars, cursors, and window chrome
   within documented platform capabilities without forking Lutara.

## Six independent qualification dimensions

Separate every status report across six independent gates and never mark an
implemented capability as fully qualified across all dimensions:

1. **Implementation:** Source APIs, features, and examples exist and compile.
2. **Technical qualification:** Deterministic unit/integration tests, offscreen
   parity, idle checks, and feature isolation pass on scoped profiles.
3. **Owner visual acceptance:** Explicit visual review of rendered outputs (accepting
   Phase 4D.0 strictly as a development-preview visual baseline, while keeping
   Phase 4C.2 and Phase 4E visual reviews open).
4. **Physical platform qualification:** Real Linux X11 DRI3/Wayland (including CSD
   and Orca/IME), native Windows DX12, and native macOS Metal hardware verification
   (portable Windows/macOS compile CI does **not** qualify native DX12 or Metal).
5. **Performance and energy validation:** Representative physical hardware timings,
   VRAM residency, memory pressure, and physical energy/watt measurements.
6. **License approval and production readiness:** Unresolved third-party notice
   gates (such as macOS `dispatch 0.2.0`), security/privacy closure, and stability
   requirements above the current `0.1.0-dev.5` development preview.

## Independent project boundaries

- **Lutara:** General-purpose native Rust UI framework (`kaivyy/lutara`).
- **Official Website:** Independent static Astro/Starlight documentation site
  (`kaivyy/lutara-web`, planned URL `https://lutara.kaivylabs.com`, selected initial
  hosting provider **Vercel**, zero Node.js/website tooling in the Rust workspace).
- **Native Gallery (Phase 4D):** Optional public-API consumer kept in
  `examples/`, never part of mandatory framework runtime.
- **`kiviTuner`:** Independent downstream consumer application; hardware and ECU
  logic stay outside Lutara. Neither Gallery nor `kiviTuner` blocks
  development-preview framework distribution.
- **Future Web:** Genuine WASM/WebGPU Lutara rendering when built, never HTML/CSS
  imitations of native widgets.
- **Domain engines:** DSP, media encoding, physics, ECU logic, and other
  application engines stay outside Lutara core.

## Primary goals

- Minimal CPU, RAM, VRAM and power consumption.
- Fast clean and incremental compilation.
- Small executable and dependency footprint.
- Modern React-like component architecture.
- Tailwind-like styling ergonomics.
- shadcn-like visual quality.
- Native 2D and optional 3D rendering.
- Linux headless-first development.
- Windows, macOS and Linux desktop support.
- First-class automated UI testing.
- Independent frontend and backend architecture.
- Excellent Rust developer experience.
- Long-term maintainability and minimal implementation complexity.

## Architecture direction

- Distinguish public dev.5, local changes, experiments, qualified integrations and future research across all documentation and reviews.
- Apply consistent Rust conventions (`PascalCase` types/traits, `snake_case` modules/functions/variables/examples, `SCREAMING_SNAKE_CASE` constants, descriptive `kebab-case` Cargo packages/features), clear contextual error messages, no unreviewed public API breaks for cosmetic renaming, and zero leakage of third-party types.
- Keep the UI core and ordinary Rust API independent of concrete GPU types.
  Use a small backend-neutral 2D scene and keep device resources and
  presentation inside the renderer. Define boundaries by ownership and
  responsibility. Start with internal modules.
- Use approved wgpu on Linux Vulkan and experimental Windows DX12. Keep physical desktop qualification separate. Preserve a
  separate CPU software path for headless pixels and supported 2D fallback.
  Keep 3D optional and evaluate sharing resources with 2D where supported.
- **Post-2026-12-22 Rune `6d6ee55d6` re-audit decision (Strategy B):** Retain stock `wgpu`, `winit`, `taffy`, `tiny-skia`, `cosmic-text`, `arboard`, `accesskit`, `#![forbid(unsafe_code)]`, and the `7`-crate workspace while selectively adapting independent safe-Rust memory/rendering/build techniques under Phase 5. Do not introduce first-party GPU HALs, WGSL compilers, custom windowing/OS FFI, or custom layout/text/codec/crypto rewrites; keep any future optional direct native backend (`Strategy C`) strictly deferred to `P5-R4..R6`/`P5-R9` with physical hardware proof and explicit owner approval ([architecture decision ledger](docs/architecture.md#architectural-decision-ledger)).
- Distinguish Session `0` non-interactive headless/offscreen runs from physical Console Session `1+` interactive swapchain qualification; allow temporary `InteractiveToken` Scheduled Task launch only when the authorized account SID matches Console Session `1+` with unconditional `try/finally` removal and zero password storage or lock bypass, otherwise report `BLOCKED`. Follow [performance methodology](docs/performance-methodology.md) before changing production allocator or descriptor policies (`P5-P0..P5-I` & `P5-R`).
- Use event-driven rendering with explicit invalidation, coalesced wakeups, and
  sleeping idle event loops. Track redraw requests, renderer submissions,
  presentation, and native wakeups separately. Prefer compatible integrated or
  low-power adapters and validate the actual selection on physical hardware.
- Use viewport virtualization, bounded caches, lazy allocation, minimal render
  targets, and resource reuse where beneficial. Keep heavyweight dependencies
  optional where practical. Preserve accessibility, text shaping, typography,
  and input correctness.
- Require Phase 1 evidence and explicit user approval before adopting an
  architecture or dependency. Follow the [architecture overview](docs/architecture.md)
  and [roadmap gates](ROADMAP.md) for evaluation and implementation.

## Architecture and code quality

Apply these standards in every milestone. Give each module a cohesive
responsibility. Keep coupling low through encapsulation and clear ownership.
Keep dependency types at their implementation boundaries so a dependency can
be replaced without changing ordinary UI code. Make state and resource
lifetimes explicit. Apply SOLID pragmatically with KISS, YAGNI, and DRY. Share
proven behavior without hiding it behind speculative abstractions. Keep Rust
code testable, with predictable names and documented public behavior.

The current 7-crate workspace (`lutara`, `lutara-core`, `lutara-ui`,
`lutara-editor`, `lutara-render-cpu`, `lutara-render-gpu`, `lutara-platform`)
describes the **current** acyclic architecture, not a permanent constraint:
keep shared core types, custom shader/interop contracts, and the backend-neutral 2D
scene in `crates/lutara-core/`, components, layout, input, semantics, plots,
docking, and optional text in `crates/lutara-ui/`, optional professional editor
toolkit models (timeline, node graph, inspector, hierarchy, commands, gizmos,
thumbnails, linked sessions) in `crates/lutara-editor/` (zero extra external
dependencies), CPU rasterization in `crates/lutara-render-cpu/`, Vulkan/WGSL and
candidate DX12 rendering (with unified `DevicePolicyInfo` / `AllocatorReportSummary`) in `crates/lutara-render-gpu/`, optional Linux and
candidate Windows window (concrete non-generic `Desktop`, `multi_window.rs` multi-window coordinator)/clipboard/
accessibility services in `crates/lutara-platform/`, and the public facade
(`lutara` + `lutara::prelude`) in `src/lib.rs`. Phase 5 (`P5-F`) must
evaluate whether existing crate boundaries remain optimal using measured
evidence across all 18 criteria (cold/incremental compilation with the `~12–15 s`
UI-edit trigger, linking, monomorphization, graph depth, dependency & feature
isolation, binary size, runtime performance, RAM/VRAM, public API ergonomics,
beginner simplicity, maintainability, `#![forbid(unsafe_code)]`, testability,
discoverability, `crates.io`/semver coupling, and cross-platform boundary
ownership) — without imposing a predetermined target crate count,
imitating Rune's crate count without evidence, or restructuring crates without a
reviewed proposal. Keep third-party backend types (`taffy`, `cosmic-text`, `tiny-skia`, `winit`, `wgpu`, `softbuffer`,
`arboard`, `accesskit`) inside their owning crates and out of ordinary public UI
APIs. Share resolved geometry and identity for drawing, dispatch, and
semantic inspection. Keep editor, choice and Slider behavior renderer-free.
Applications own committed values and can accept or decline proposals.
During a Slider drag, retain only the grab offset and last sample alongside
the existing pointer target. Keep the readout and thumb tied to the same
committed snapshot. [Phase 3F interaction policy](docs/foundation-summary.md#phase-3f-interaction)
Keep themes, text shaping and glyph resources, ordered
scene commands, renderers, and native integration in their owner crates.

## Permanent anti-slop review

At each acceptance checkpoint, verify the public path against real behavior.
Keep fixtures outside production. Reject inert controls, placeholder APIs,
unnecessary wrappers, duplicate state or layout, and silent substitutions.
Name constrained capabilities precisely. Test invalid inputs and teardown.
Review actual pixels, contrast, themes, clipping and keyboard behavior where
applicable. Record the scoped review, source, measurements and open limits.
Keep raw qualification files and their hard links immutable. Count shared
inodes once when checking storage.

Use the [three Phase 3 batches](ROADMAP.md#phase-3-batches) in order. Keep
internal checkpoints, dependency approvals and resource guards in force.
Only the current authorized batch may proceed. For visual content, keep
validated RGBA inputs with their owners and bound both scene references
and renderer uploads. [Phase 3G evidence](docs/foundation-summary.md#phase-3g-visual-components)

For Phase 3H, preserve keyed identity across insertion and reorder. Mount
only viewport rows for fixed-extent collections. Reuse the resolved nodes for
overlay order, clipping and semantic ancestry. Reject stale actions. Keep
password payloads out of inspection, clipboard output, diagnostics and paint.
Use the approved grapheme dependency in logic tests. Separate internal
dispatch from native transport and assistive-technology qualification.
Re-render against retained gallery goldens in memory when fresh copies would
duplicate verified evidence. Retain separate adapter traces and preserve the
original PNG and PPM files.
[Phase 3H boundaries](docs/foundation-summary.md#phase-3h-layout-and-advanced-ui)

The [3H layout decision](docs/foundation-summary.md#phase-3h-layout-and-advanced-ui)
uses approved stock Taffy 0.15.1 with defaults off and only std and
flexbox. Preserve the [MIT notice](research/provenance/taffy-0.15.1-LICENSE).
Verify locked offline inputs and Cargo artifact features. Keep solver indices
and the two measurement slots per measured leaf local to one solve. Preserve one
committed layout and the public builders. Count local isolated trial outputs
and all local phase evidence and fixture directories alongside
the existing supervised scope in one inode-aware scan before more builds.
The original supervisor alone omits these additions. The user permanently
raised the scoped development storage ceiling to **50 GiB (`53,687,091,200 B`)**
for authorized development artifacts, compilation outputs, verified Cargo caches,
and evidence (superseding prior 8 GiB and 10 GiB caps without relaxing runtime
RAM, VRAM, cache, binary-size, startup, or energy targets). Keep the nine
previously absent standalone Phase 2E–2F / 3A–3G evidence directories recorded
as a historical limitation. Scoped parallel entry authorized the [3I internal qualification](docs/foundation-summary.md#phase-3i-shell-and-motion).
Keep shell state in the application, reuse the ordinary dispatch and semantic
tree, and restrict motion scheduling to visible, drawable work. Preserve
controlled-time tests, reduced motion and zero idle deadlines. [Phase 3J hardening and final production integration](docs/foundation-summary.md#phase-3j-final-integration)
integrated the approved optional Linux features (`native-clipboard` with
`arboard =3.7.0`, `desktop-cpu` with `softbuffer =0.4.8` / `tiny-xlib 0.2.5`,
strictly opt-in `accessibility` with `accesskit =0.25.2` + `accesskit_unix =0.24.2`,
and the external pinned `NotoSansArabic` v2.012 OFL-1.1 fixture in
`research/fixtures/arabic-font/`) while keeping `#![forbid(unsafe_code)]`, zero
third-party public UI API leakage, and `smithay-clipboard 0.7.3` rejected for
direct use. Default/headless/GPU baseline graphs stay at `2/47/140` external
packages (`desktop-cpu` `103` with `0` GPU crates, `native-clipboard` `18` / `+1`
over GPU, `accessibility` `88` / `+63` over GPU) across `80` logic, `99` CPU,
`99` Intel UHD 630, and `99` Lavapipe tests (`63` gallery + `2` Arabic + `2`
counter frames, `0` warnings). The GitHub Foundation Checkpoint (`v0.1.0-dev.1`,
`main` baseline + `dev` branch, dual-licensed `MIT OR Apache-2.0`) is established,
and **Phase 4A** (read-only pinned Rune FX source audit at
`e1d68b5b3cc52b1a8ad1bbb4c1a4ecc14d9084d0`) is complete (local report in
gitignored `research/reports/phase-4a-rune-fx-audit.md`), recommending
zero-new-dependency ordered multipass compositing with lazy `<= 16 MiB` GPU /
`<= 4 MiB` CPU backdrop-blur pools for **Phase 4B**. Phase 4B implemented
ordered backdrop effects and multi-stop gradients, and **Phase 4B.1** closed
bounded CPU scratch auto-trim/shrink hysteresis and WGSL ramp zero-extent
guards while migrating to the 6-crate workspace (`lutara`, `lutara-core`,
`lutara-ui`, `lutara-render-cpu`, `lutara-render-gpu`, `lutara-platform`) with
`0` new external crates (`327` external `Cargo.lock` pins preserved), `0` warnings
across all `11` verified feature combinations, full CPU/Intel/Lavapipe/Xvfb
parity, `-45.4%` CPU and `-41.3%` GPU sparse renderer rebuilds, and `< 6 KiB`
stripped binary delta. Require
[bounded FX storage](docs/architecture.md#ordered-backdrop-effects), exact
repeat captures and separate optical and CPU fallback qualification.
Phase 4C qualified [local accents and motion](docs/architecture.md#local-accents-and-motion).
Keep the core parameter record backend-neutral, the card pose in the existing
UI clock and the fragment pipeline local to the GPU renderer. Preserve exact
repeat captures, fractional DPI checks, no extra pass for analytic paint and
no deadline for static work. **Phase 4C.1** refined the WCAG AA light/dark design
system, default component styling, progressive customization (`Theme`, `Palette`,
`ButtonStyle`, `CardStyle`, `BadgeVariant`, `examples/customize.rs`), native HiDPI
glyph rasterization (`100%`–`200%`), C1 superellipse `LiquidGlass`, `FlutedGlass`,
multi-strand/forked `Electric` (removing comb-halo artifacts), cyclic `Glow::aura`,
OKLab 2–6 point `Mesh` + TPDF grain, analytic `Material` presets (`LiquidMetal`,
`Iridescent`, `Plastic`), bounded `foreground_blur` (reusing the `16 MiB` GPU pool
and `4 MiB` CPU scratch), generalized spring control motion, and zero-allocation
effect admission diagnostics (`EffectDiagnostic`) across `93` logic (`+14` logic
examples), `119` CPU, `110 + 6` Intel UHD 630, `110 + 6` Lavapipe (`31/31` 4C.1
frames `<= 3` RGB GPU parity, byte-identical Phase 2A goldens), `8` platform
service tests, and `60.06 s` `0/0/0` Xvfb quiet runs with `0` new external crates
(`327` `Cargo.lock` pins preserved) and `0` warnings. Phase 4D requires separate
approval. Full Phase 1–3 cross-platform closure remains gated.
[Platform readiness and open gates](docs/platforms-and-features.md)

Phase 4C.2 is authorized before 4D. Keep [style precedence and effect
admission](docs/architecture.md#design-system-and-progressive-customization)
explicit. Preserve matching originals, document intentional visual deltas,
and inspect native pixels. Treat the visual review, technical checks, runtime
cost and developer experience as separate gates. User visual acceptance
remains pending.

The user explicitly postponed Phase 4D (Gallery & Interactive Lab) until after
Phase 4E (`4C.2 -> 4E-A -> 4E-B + 4E-C -> 4E-D -> refinement -> 4D.0 -> 7A.1–7A.3 (+ 15b) -> 7A.4 -> 4D -> 5 -> 7B -> Future Web -> 6 -> Future`) without
removing Phase 4D. **Phase 4E-A** qualified universal `SurfaceStyle` and
multi-surface accents across `Button`, `NavigationItem`, `TextInput`, `Card`,
`DataGrid`, and `HexView` with automatic `TextEngine::append_ui_sync` budget
reconciliation, a pull-based two-axis virtualized `DataGrid` (`100,000 x 128`
cells, 4-quadrant frozen panes, sparse variable row heights, bounded selection,
single-session editing with stale `row_id`/`revision` cancellation, and bounded
TSV clipboard), a 64-bit pull-based `HexView` (`1 GiB` lazy source with `1`
bounded read per viewport, aligned Hex+ASCII panes, nibble-preserving & ASCII
editing, and bounded clipboard), demand-driven `GridSemantic`/`HexSemantic` and
`Ui::perform` actions, `2` new beginner examples (`data_grid`, `hex_editor`),
and `8` native-resolution `1280x800` captures (`0` new external crates, `327`
`Cargo.lock` pins preserved, `0` warnings across `11` feature profiles and `12`
crate checks, `101` logic / `16` examples / `131` CPU / `121 + 7` Intel UHD 630
& Lavapipe / `8` platform tests / `60.06 s` `0/0/0` quiet runs). **Phase 4E-B**
closed `RangeSummaryProvider`, enriched `Chart` annotations, 8-point transform
`Handles`, `Ui::attach_drawing` + `GraphicsObject` semantics, and `1.25x`/`1.5x`
HiDPI checks; **Phase 4E-C** closed 5-zone `DockZone` / `FloatingPanel`, shared-device
Vulkan `run_gpu_windows`, bounded `viewport-3d` (`<= 4` slots / `40 MiB` cap) +
64-tri AABB picking, `ExternalSurface`, and rejected MPL-2.0 `resvg` while keeping
`png`/`zune-jpeg`/`image-webp` gated; **Phase 4E-D** (`9e7798f3`) added optional
`crates/lutara-editor`, design-system studio presets, and bounded `CustomMaterial`
WGSL with CPU fallback across `18` `1280x800` captures; and **Final Phase 4E
Refinement** (`61877a02`) reconciled visual polish, equal-output summary/picking
measurements, and `18` scene regressions across Linux profiles. User visual
acceptance for `4C.2` and `4E-A` through `Final 4E Refinement`, along with
physical desktop/decoder/licensing gates, remains open. Keep measured and synthetic data visibly distinct. Require equivalent samples,
indices and timing boundaries for comparisons. Include every viewport slot,
physical dimensions, rounded buffers and the peak packing vector in the 40 MiB
limit. Preserve [visual and hardware gates](CHECKLIST.md) independently.
Keep paths bounded, refresh application-paced and docking state app-owned.
Use one supervised locked offline Cargo job. Keep local refinement evidence in
`research/reports/phase-4e-refinement-evidence/`. **Phase 4D.0** (preparatory
submilestone before Phase 4D, anchored on Final 4E Refinement checkpoint
`61877a02` and recorded at `4b261750`) established unrestricted public-API
customization (`Custom`, `CustomPaint`, `Stack`, `CustomLayout`, pure-Rust zero-dep
`VectorIcon` / `from_svg_path` / `IconProvider`, multi-font `TextStyle` /
`TextEngine::load_font`, per-state `ButtonStyle`, `ScrollbarStyle`,
`CursorIcon`, capability-based `WindowDecorations` / `WindowChrome` /
`WindowAction` / `ChromeCapabilities`, independent `LiquidGlass`
`specular`/`edge_absorption`/`rim_width`) with `0` new external crates,
`#![forbid(unsafe_code)]`, bounded `64`-entry / `128 KiB` vector icon raster
cache, zero retained layout closures, and `10` independent `1280x800` visual
identities (`research/reports/phase-4d0-unrestricted-customization.md` and
`research/reports/phase-4d0-evidence/`). Preserve capability-honest OS reporting
(`ChromeCapabilities`) and keep Phase 4D.0 visual acceptance scoped strictly as
a development-preview baseline while non-Linux native chrome and GPU, physical
desktop verification, and external image/SVG decoders remain separately gated.
**Phases 7A.1 (`fe22c3b3`), 7A.2, and 7A.3 (`ab3ddd0d`, tag `v0.1.0-dev.2`)**
completed the public `0.1.0-dev.2` developer preview release (`kaivyy/lutara`
public repository with free security hardening, `7/7` crates live on `crates.io`
and `docs.rs`, `4/4` public registry consumers). **Post-release `15b`**
completed PR `#1` (`57ab8b5f` OIDC trusted publishing workflow), `6/6` portable
CI PASS (`run 49457672567`; portable Windows/macOS compilation does **not**
qualify native DX12/Metal), live OIDC `mode=dry-run` PASS (`run 49458150823`),
live OIDC `mode=auth-check` + temporary token revocation PASS (`run 49458407105`),
read-only Rune incremental reference refresh to `b32a1b13b0af2e6d0c27d1c3670ecd2e84497b93`
(`e1d68b5b -> b32a1b13`, preserving 17 research areas and Phase 5 experiments
`P5-E1..P5-E3` alongside `P5-P0..P5-I` (`P5-A` Measurement through `P5-I` Final Qualification) and `P5-R` (`P5-R1..P5-R9`, `R1.1..R1.11`) without
blind adoption; internal reports stay private outside Git), PR `#2` (`4b30884d`)
canonical docs sync, post-release privacy/storage audits, and `0.1.0-dev.4` `7/7` OIDC crates.io recovery (`run 49884123327`, tag `v0.1.0-dev.4`, after `0.1.0-dev.3` aborted mid-publish on `lutara-render-gpu`'s 6-keyword limit); residual privacy remediation remains open pending owner decision. Separately
from `0.1.0-dev.2`, unreleased branch `platform/windows-native` passed `W1–W4`
Windows physical entry, `rustc 1.100.1-x86_64-pc-windows-msvc`, `BSL-1.0`
provenance scoped strictly to `clipboard-win`/`error-code`, `18/18` W3A tests,
and `10/10` physical Intel UHD 630 DX12 offscreen suites. On controlled review
branch `integration/p5-p0-native-qualification`, the integrated candidate
(`platform/windows-native` + `m3_16k` GPU memory policy + `multi_window.rs` and
`CustomPaint::surface` rustdoc cleanups + active non-physical
`windows-native-compile-and-unit` CI job) passed `22/22` cross-platform isolation
graphs, Linux (`129` logic, `158/158 <= 3` RGB Intel vs Lavapipe, `37.27 MiB`
Intel / `228.97 MiB` Lavapipe stress), and Windows Session `0` DX12 (`8+3+11+10`
tests, `207.31 MiB` integrated stress, `3.82 MiB` CPU / `8.25 MiB` GPU binaries),
alongside `P5-F` post-`P5-E2` **18-criteria crate reevaluation** (`29.98 s` `rel_native_gallery`, `1.89 s` downstream example compile `-82.2%`, `25,250 LOC` `lutara-ui`, retaining 7 crates while tracking the **`~12–15 s`** incremental UI-edit trigger without speculative splits/merges), `P5-P0` DX12 7-round paired & 50-reopen lifecycle closure (`0` Lutara leaks; bimodal `144 vs 223 MiB` from async driver/FXC timing), hardened `P5-A` measurement schema/runner (`docs/benchmark-schema.md`, `tools/bench/*`, `5/5` unit tests), `C6` canonical packaging/notices (`homepage = "https://lutara.kaivylabs.com"`, `BSL-1.0-LICENSE` & `THIRD_PARTY_NOTICES.md` bundled, `0` warnings, `tools/verify-packages.py`), and Phase 7B continuous security hardening (`deny.toml`, `.gitleaks.toml`, `.github/workflows/security.yml`, `tests/security_adversarial.rs`, `SEC-11` tracking the 4 non-CVE `unmaintained` notices); experimental Windows Console Session `1+` interactive desktop (`sidMatch == false`, `C8 = BLOCKED`), historical fair Rune comparator `G6` (`BLOCKED / NOT RUN`), and `main` merge/release remain open.
Independent standalone historical reports `00..14`, `16`, `17`, and `phase-1-*`
(alongside nine `phase-2e..3g` evidence directories) are absent locally (`15`
intact) and preserved transparently without fabrication. **Phase 7A.4** (`kaivyy/lutara-web`,
`https://lutara.kaivylabs.com`, initial host Vercel) was deployed independently per
owner confirmation while website doc sync and quality qualification remain open;
Targeted Phase 5 measurements are authorized during 4F closure. Phase 4D Gallery & Lab follows Phase 5 and requires separate approval.

## Anti-bloat rules

- No WebView.
- No Electron.
- No mandatory JavaScript runtime.
- No mandatory Node.js toolchain.
- No mandatory async runtime.
- No full game engine.
- No unnecessary procedural macros.
- No premature custom DSL or compiler.
- No unnecessary data copies.
- No unbounded caches.
- No speculative abstractions.
- Do not sacrifice correctness for binary size.
- Follow KISS and YAGNI. Build the smallest coherent architecture in working
  vertical slices with minimal public APIs. Add crates and layers only for
  concrete requirements that existing modules cannot meet simply.
- Avoid unnecessary traits, generics, macros, dynamic dispatch, indirection, and
  speculative extensibility. Enforce `#![forbid(unsafe_code)]` unconditionally
  across all Lutara-owned workspace crates. Do not claim that third-party
  dependencies contain zero `unsafe` code; external crates remain governed by
  explicit owner approval, source review, and license provenance gates.
- Prefer mature lightweight libraries when justified. Reimplement complex
  algorithms only for a concrete benefit. Evaluate every dependency's
  maintenance, build, runtime, and licensing costs.
- Require benchmark evidence before adding substantial optimization complexity,
  including schedulers, allocators, batching, or caching. Prioritize correctness
  and maintainability over insignificant micro-optimizations.

## Cache, resource, and storage policy

- Cache for concrete reuse. Prefer existing library facilities and standard Rust
  collections. Allocate lazily, define ownership, invalidation and release, and
  bound substantial growth using workload-based, format-aware byte estimates
  where practical. Add complex eviction, concurrency or allocators only when
  measurements justify them.
- Renderers own backend resources and release or recycle them after their last
  safe use. Keep cache maintenance on existing work or lifecycle events where
  practical so idle loops can sleep. Keep optional 3D backing out of ordinary
  2D apps.
- Application data and persistence belong to consumers. Core UI and
  virtualization require no database, durable key-value store or cache service.
  Keep data indexing and pagination separate from rendering and avoid
  unnecessary copies.
- Prefer Cargo's build and dependency caches and record their state in
  comparisons. Consider sccache only after measuring build cost. Use Git and
  source search for repository navigation and reuse the pinned audits and
  continuity documents. Custom indexers, vector stores and retrieval
  infrastructure require a concrete future need.
- See the [resource policy](docs/foundation-summary.md#cache-and-lifecycle-measurement)
  and [benchmark protocol](docs/foundation-summary.md#cache-and-lifecycle-measurement).

## Visual effects policy

Implement effects only inside their approved roadmap slice. Keep heavyweight
effects optional, allocate resources on first use, and reuse bounded
intermediate textures, buffers and pipelines where measured. Explicitly
invalidate affected work and avoid redundant passes and uploads. Keep the idle
loop asleep and stop animation scheduling at completion. Document CPU support
or a lightweight fallback. Measure visual correctness, build and runtime
costs before broad adoption. Future capabilities by themselves justify no
effect dependencies, shader framework or offscreen render graph.
Preserve the completed [pinned Rune FX source audit](ROADMAP.md#rune-fx-source-audit).
Keep runnable examples, benchmark fixtures, Lab tooling and curated showcase
assets separate from framework runtime and release packages.
[Visual effects staging](ROADMAP.md#visual-effects-staging) · [Demos and showcases](ROADMAP.md#demos-and-showcases)

## Reference repositories

All reference source code is located in:

`research/references/` (local read-only checkouts, excluded from Git)

Study the following repositories:

- slint
- makepad
- wxDragon
- rune
- gpui

Treat reference repositories as read-only.

Study architecture, algorithms, rendering, event handling,
state management, text, layout, memory, accessibility,
platform integration, compilation and power efficiency.

Implement Lutara independently.
Respect all licenses and record code provenance.
Never blindly copy or merge reference implementations.

## Research before implementation

Produce evidence-based research reports before locking
architecture or adding production dependencies.

Every technical claim must reference actual source files,
symbols, commit hashes or reproducible measurements.

Distinguish verified facts from assumptions.

Do not fabricate benchmarks.

## Development environment

Record the compiler under the same supervisor as the measured build. Confirm Cargo target metadata before comparing runs. Preserve fresh semantic targets even when a layout reuses geometry. See [local edit workflow](docs/performance-methodology.md#local-edit-loop-and-compiler-provenance).

- Project working directory: repository root (local reference environment: headless Linux x86_64, 3 online CPU cores, 12–16 GiB RAM)
- Windows and macOS available for separate native testing once approved

Resource constraints:

- Use the approved resource supervisor default of `1` parallel Cargo build job
  (`-j 1`) during supervised qualification and builds within the `50 GiB` scoped
  development storage ceiling.
- Build one reference framework at a time.
- Keep each framework's manifests, lockfiles and build directories independent.
  Use a fresh build directory for each clean run and reuse its warm directory
  for no-op and incremental measurements. Keep reference frameworks outside
  Lutara's root Cargo workspace. Preserve verified dependency caches in place.
- After all required framework workloads finish, validate the results and
  retain evidence and required artifacts. Propose only verified, unneeded
  compiled paths for cleanup and obtain explicit approval before deletion.
  Follow the [benchmark artifact policy](docs/foundation-summary.md#build-artifact-lifecycle).
- Check available RAM, swap and storage before builds.
- Avoid downloading unnecessary dependencies.
- Avoid expensive builds during source-code research.
- Do not modify system configuration without approval.
- Do not delete unrelated files or caches.

## Benchmark requirements

Use pinned source evidence and decision-specific validation for Phase 1.
Prioritize Lutara performance as its workloads become available. Preserve
optional evidence-driven `W0–W7` runs across the six comparators for targeted questions under `P5-H` and the
[benchmark protocol](docs/foundation-summary.md#phase-1-targeted-validation).

Track the following when the workload and test environment support it:

- Clean build time.
- Incremental build time.
- Peak compilation memory.
- Dependency count.
- Build artifact storage.
- Stripped executable size.
- Cold and warm startup.
- Idle and active CPU usage.
- Idle and active RAM usage.
- GPU and VRAM usage.
- Frame time and input latency.
- Energy consumption.
- CPU wakeups.
- Large table virtualization.
- 2D and 3D rendering performance.

For comparative claims use identical workloads and equivalent visual quality.
Keep the matched Tauri/WebView baseline for kiviTuner migration comparisons.
Record hardware, OS, compiler, features and revisions.

Headless software rendering is not representative
of physical GPU performance or energy consumption.

## Initial production application

kiviTuner is the intended first real-world consumer and remains an independent
application.

Lutara must remain a general-purpose UI framework.
Do not embed ECU-specific business logic into Lutara.

Support future requirements such as:

- Virtualized hex editor.
- Large calibration tables.
- Heatmaps.
- Real-time telemetry.
- Waveforms and charts.
- Interactive 3D surface visualization.
- Dockable panels and multiple windows.

Keep critical hardware operations independent of UI
rendering, scheduling and power-saving policies.

## Future roadmap

Defer the following until the Rust framework matures:

- C ABI.
- Go bindings.
- C and C++ bindings.
- Python bindings.
- Android and iOS.
- WebAssembly.
- Independent direct Metal, Vulkan, DirectX 11/12, and OpenGL/GLES renderers.
- Other renderer implementations only where concrete requirements justify them.

## Workflow

1. Research.
2. License audit.
3. Benchmark planning.
4. Architecture decisions.
5. Technical specification.
6. Minimal prototype.
7. Validation.
8. Optimization.
9. Production integration.
10. Documentation and release.

Do not skip research and validation.

Do not publish to crates.io, push to GitHub, access
credentials or perform destructive operations without
explicit user authorization.

## Project continuity

Before starting any task, read `PROJECT_CONTEXT.md`, `ROADMAP.md`,
and `CHECKLIST.md`. Resume from the current unfinished milestone
within the authorized task scope.

After completing a task, synchronize the affected architecture, dependency,
resource, product, and platform status in `AGENTS.md`, `PROJECT_CONTEXT.md`,
`ROADMAP.md`, `CHECKLIST.md`, `README.md`, and relevant decision reports.
Preserve historical measurements and distinguish approved, proposed, reviewed-candidate,
deferred, and blocked work. Mark work complete only when verified, never write
passwords/private IPs/SIDs/private paths into Git-tracked docs or evidence, and keep local qualification artifacts ignored by Git.
Write each task report and completion record under the existing
`research/reports/` directory. Link the record to the report and identify
any pending gates. Keep temporary Task Scheduler automation strictly off when Console Session `1+` SID does not match.
Do not expand the project scope without explicit user approval.

## Unreleased 4F picker contracts

For calendar and search work, preserve application-owned date ranges, scoped child IDs and local filtering limits. Check the picker tests and rendered focus states before claiming support.
