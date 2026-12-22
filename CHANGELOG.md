# Changelog

All notable foundation milestones and verified pre-release checkpoints for Lutara are documented here.
The project uses Semantic Versioning (`0.1.0-dev.1` marked the initial GitHub Foundation Checkpoint; `0.1.0-dev.2` marked the first public development preview; `0.1.0-dev.3` aborted mid-publish on `lutara-render-gpu`'s 6-keyword limit; `0.1.0-dev.4` completed `7/7` crates.io OIDC publication with security hardening and experimental Windows support; `0.1.0-dev.5` delivers the completed Phase 4F component catalog, optical `LiquidGlass` motion, universal customization, `Color` ergonomics, and 9 declarative zero-dependency charts).

## [Unreleased]

- **Phase 5 Strategy B (`ADR-004`, `EXP-1..EXP-5`, `b8e9784` / `4071265` / `ecacdc3`):**
  - Renamed all built-in WGSL entry points in `lutara-render-gpu` to `>= 4`-byte descriptive identifiers (`vs_main`, `fs_main`, `glass_vs`, `glass_down`, `glass_main`, `glass_fg_blur`, `accent_main`, `surface_vs`, `surface_fs`, `viewport_composite`, `glyph_vs`, `glyph_fs`), dropped `ShaderModule` immediately after PSO creation, fixed the blur pass range guard in `glass.rs`, and added 14 compile-time `size_of` guards + five-domain `MemoryDomainSnapshot` accounting (`7` crates, `329` external pins, `0` unsafe preserved).
  - Implemented three-tier resource lifecycle FSM (`ResourceLifecycle`, `RestTier`, `ActivityKind`, ambient-only motion isolation, opt-in `run_window_with_lifecycle` / `run_cpu_window_with_lifecycle` with `release_gpu_when_minimized`) passing 20-cycle minimize/restore + release/recreate parity on Intel UHD 630 (`0.38 s`) and Lavapipe (`8.12 s`) (`EXP-1`).
  - Replaced aggressive shrink thrash with staged shrink hysteresis (`StagedShrink` in `lutara-core` wired into `lutara-render-cpu` and `lutara-render-gpu`, `80/81 -> 2` allocation changes on canonical `480 <-> 180` workloads, `EXP-2`).
  - Implemented 28-byte compact glyph instances (`glyph.wgsl`), 64-slot `styles` uniform table, `Arc<[u8]>` glyph mask deduplication (`60.0%` DataGrid and `56.8%` RichText initial upload reduction), partial dirty-range uploads, and a 64-slot `SpatialTable` (`@group(0) @binding(2)`) delivering `32 B` (`99.98%`) scroll updates (`EXP-3`), verified within `0..2` RGB of CPU (`11/11` existing Intel & Lavapipe parity suites pass).
  - Implemented 2-frame primed sound CPU partial redraw (`CpuSurface::render_incremental` with halo/backdrop fallback), measuring `676.78x` (`6,091 -> 9 us`) on `1280x800` repeat/partial edits (`EXP-4`), pure-hover `CursorMoved` coalescing (`coalesced_cursor_moves=30` and `0` idle self-redraws in Xvfb), AccessKit `!is_active()` early return + `read_only` fix, and `EXP-5` release binary/edit benchmarks.
  - Completed independent Phase 6A/6B read-only `kiviTuner` integration pilot on `kiviTuner` branch `migration/lutara` (`660aba9`, `pilot-lutara/` workspace pinning Lutara `ecacdc3`: 6 slices over `kivi-core`/`kivi-defs`/`kivi-checksum`/`kivi-telemetry`, `3/3` pilot & `18/18` `kivi-core` tests, `6,673,184 B` stripped, `12,920 KiB VmRSS`, `10,861 KiB Pss`, `0` root `Cargo.lock` diff; `EXP-6` Windows Session `1+` remains `BLOCKED`, `0.1.0-dev.5` remains live public version).

- Reuse matching geometry in plain fixed-height columns and local caret positions after compatible movement or reorder. Keep target invalidation on view replacement. Fill a pre-sized RGB row when exporting opaque PPM frames.

- Gregorian calendars on the development branch expose full date labels, committed selection, optional inclusive limits, and keyboard focus movement within and across months. `DatePicker::months` displays up to three consecutive months. Applications can accept a browse proposal and restore date focus after rebuilding. Existing numeric date entry remains available.
- Added bounded attributed editing with `RichDocument`, revision-checked changes, undo and redo. The AccessKit bridge reports read-only fields.
- Dropdowns and context menus support nested `MenuItem::submenu` branches and shared pointer and keyboard dismissal.
- `FileUpload::native_drop` opts a Browse control into window file proposals. Applications consume a path with `Ui::take_dropped_file`.
- CPU shadow rasterization blends constant-coverage spans without repeating distance calculations per pixel.
- Component pixel fixtures support Linux Vulkan and experimental Windows DX12. Qualification records distinguish offscreen execution and physical presentation.
- Offscreen capture cleans up its mapping after capture errors. Repeated identical motion masks avoid buffer uploads.
- The component index distinguishes unreleased entry points from dev.5. Release preflight checks the complete package plan for existing versions before requesting upload credentials.

## [0.1.0-dev.5] - 2026-12-17 (Phase 4F Component Expansion, Liquid Glass Motion & Declarative Charts Preview)

### Added

- **Completed Phase 4F Source-Indexed Catalog (`161` terms):** Expanded [docs/component-catalog.md](docs/component-catalog.md) and [docs/api-design-guidelines.md](docs/api-design-guidelines.md) to **161 indexed terms** (**126** distinct components/APIs + **34** reusable recipes = **160** active, with only **1** deferred capability: `RichTextEditor`) with zero new external dependencies (`329` locked external pins preserved across all 7 crates, validated by `tools/components.py`).
- **47 Centered Analytic SDF Icons & `IconStyle`:** Expanded built-in `IconKind` to `47` crisp geometric/analytic SDF shapes (`Plus`, `Minus`, `Close`, `Check`, `Chevron*`, media/editor/utility icons) with unified centering, stroke-width/color/rotation via `IconStyle`, plus pure-Rust custom SVG path support (`VectorIcon::from_svg_path`, `IconProvider`, `IconRegistry`).
- **Modern UI Components & shadcn/Tailwind-Ergonomic Builders (`lutara::prelude`):** Added `NumberInput`, `Tabs`, `Select`, `Dialog`, `AlertDialog`, `Pagination`, `Stepper`, `EmptyState`, `StatCard`, `Breadcrumb`, `Toast`, `SplitButton`, `SearchInput`, `SettingsGroup`, `PropertyList`, completed `MaskedInput`, `OtpInput`, `ComboBox`, `RangeSlider` (unified single-track dual-thumb bar with midpoint hit-testing), `CircularSlider` (`::new` 270-degree dial and `::ring` 360-degree ring + `CircularSliderStyle`), `Submenu`, `Drawer`, `Sheet`, `HoverCard`, `CircularProgress` (radial anti-aliased ring), `AspectRatioContainer`, plus `ToggleGroup`, `Kbd`, `Callout`, `Rating`, `TagInput`, `CopyButton`, `InputGroup`, `ActionBar`, `Banner`, `SectionHeader`, `FieldGroup`, and `KeyValue`.
- **Theme Presets & Universal Color Ergonomics:** Added WCAG AA editorial palettes (`Theme::zinc()`, `Theme::zinc_dark()`) alongside `palette::*` tokens, 34 `const Color::*` constants, `Color::from_rgb_hex`, `Color::from_rgba_hex`, `Color::hex`, `Color::named`, `Color::parse_const`, `Color::parse`, `Color::parse_or`, `FromStr`, and compile-time `color!("red")` / `color!("#0000")` macro exported in `lutara` & `lutara::prelude`.
- **Optical `LiquidGlass` Overhaul & `LiquidMotion`:** Upgraded G2 continuous squircle SDF optics (`pill`, `capsule`, `card_light`, `card_dark`, `droplet_tail`, 7-tap white-conserving dispersion, 4x bevel supersampling, `rim_light = 0` borderless mode, optional frosted/ribbed CPU fallback) and universal spring sliding tab indicators (`LiquidMotion::{bubble, contained, fluid, none}`) with zero idle redraws once settled.
- **Full `Slider` / `RangeSlider` & Universal Component Customization:** Added zero-heap-default `SliderStyle` (track height/radius/border, thumb size/radius/borderless/shadow, `press_swell`) + `.thumb_backdrop(...)` / `.thumb_liquid_glass(...)` / `.liquid_thumb()`, universal `border_width`/`shadow`/`shadow_color`/`shadow_offset`, plain `.backdrop(BackdropBlur)` and `.liquid_glass(...)` across `Card`, `Button`, `Badge`, `Tabs`, `TextInput`, `Overlay`, `ToggleGroup`, `StatCard`, `Callout`, `ActionBar`, and `Banner`, and universal runtime text/label/locale overrides (`Button::text`, `Label::text`/`color`/`font_size`, `Card::titled`/`label`, `Badge::text`/`text_style`, `Overlay::label`/`body`/`text_style`, `DatePicker`, `MultiSelect` with `SelectOption`).
- **9 Declarative Zero-Dependency Chart Families (`crates/lutara-ui/src/charts/`):** Added `DonutChart` (plus `::pie`), `RadialBarChart`, `RadarChart`, `FunnelChart`, `BarChart` (vertical/horizontal, grouped/stacked), `LineChart` (monotone cubic spline/straight/stepped + crosshair/tooltip), `AreaChart` (gradient/stacked), `HeatmapChart` (multi-stop ramp + auto WCAG cell contrast), `Sparkline` (`::line`, `::area`, `::bars`), plus low-level `PieStyle`, `Chart::donut_styled`, `Chart::pie`, `Chart::donut`, `Chart::pie_hit_test`, `Chart::radar`, `Chart::candle`, and `Chart::histogram_bins`.
- **Editor & Planning Hardening:** Typed `FieldGroup`, virtual checklists/property rows, bounded diff and gradient tools (`editor::diff_view`, `editor::gradient_editor`), bounded command search and lazy asset iteration, and dynamic Cargo graph release planning.

### Changed

- Reconciled `docs/component-catalog.md`, `docs/api-design-guidelines.md`, and `tools/components.py` (`contract_version = "0.1.0-dev.5"` for Phase 4F entries), gated headless-CPU customization tests under `#[cfg(feature = "cpu-headless")]`, and verified clean offline formatting, scoped clippy, rustdoc (`-D warnings`), CI feature isolation (`22/22` profiles, `329` external pins, `0` unsafe), and 7-crate `.crate` packaging.
- Physical desktop (`Linux DRI3`/`Wayland CSD`/`IME`/`Orca`), Windows Console Session `1+` (`C8 = BLOCKED`), macOS Metal (`dispatch 0.2.0`), owner visual acceptance across `4C.2`/`4E`/`4F` suites, and Phase 5 optimization (`P5-B`..`P5-I`) remain explicitly tracked open gates.

## [0.1.0-dev.4] - 2026-12-16 (Security Hardening & Experimental Cross-Platform Preview)

### Added

- Wired official `crates.io` OIDC trusted publishing into `.github/workflows/release-crates.yml` via PR `#1` (`57ab8b5f`), verified via `mode=dry-run` (`run 49458150823`) and `mode=auth-check` + temporary token revocation (`run 49458407105`).
- Recorded post-release `15b` qualification continuity, Rune incremental research continuity (`b32a1b13b0af2e6d0c27d1c3670ecd2e84497b93`, `17` areas and `P5-E1..P5-E3`), Slint/Rune optimization notes, and independent website coordination (`7A.4`, `https://lutara.kaivylabs.com`, initial hosting provider Vercel).
- Added [docs/performance-methodology.md](docs/performance-methodology.md) and hardened **`P5-A`** stdlib-only measurement infrastructure ([docs/benchmark-schema.md](docs/benchmark-schema.md), `tools/bench/{schema.json,run_bench.py,compare_bench.py,test_bench.py}` with dynamic workspace version resolution and `5/5` passing unit tests rejecting GPU policy flags on non-GPU backends).
- Unified effective runtime GPU policy & allocator inspection (`#[doc(hidden)] #[non_exhaustive]` `DevicePolicyInfo`, `AllocatorReportSummary`, `OffscreenRenderer::device_policy()`, `allocator_report_summary()`, and unit test `device_policy_unifies_block_range_and_binding_clamp`) in `crates/lutara-render-gpu`, closing **`P5-P0`** metadata provenance and completing 7-round DX12 paired checks (`GPUProcessMemory.SharedUsage` returns `0.00 MiB` on drop in 7/7 rounds; bimodal `144 vs 223 MiB` PeakWS proven async driver/FXC GC timing) plus `1/10/25/50` reopen sweeps (`0` Lutara leaks; flat `71.04 -> 73.99 MiB` post-drop commit over 50 reopens).
- Integrated **experimental** Windows `x86_64-pc-windows-msvc` native platform support (`range-alloc =0.1.5` for DX12 `wgpu`, `softbuffer =0.4.8` Win32/GDI, `accesskit_windows =0.35.3` UIA, and `arboard =3.7.0` with scoped owner-approved `BSL-1.0` `clipboard-win =5.5.0`/`error-code =3.4.0`, `329` external pins; Session `0` offscreen DX12 `PASS`, while interactive Console Session `1+` stays `BLOCKED` pending `sidMatch == true`).
- Added continuous security & maintenance controls (`SEC-1`..`SEC-12` excluding ongoing `SEC-11` upstream tracking): `MAX_SVG_PATH_BYTES` pre-scan DoS guard in `crates/lutara-core/src/icon.rs`, adversarial regression suite (`tests/security_adversarial.rs`), `deny.toml` (`unmaintained = "all"`, 4 triaged non-CVE `RUSTSEC-2026-{0192,0370,0371,0372}` notices, scoped `BSL-1.0`), `.gitleaks.toml`, `.github/workflows/security.yml`, `.github/dependabot.yml`, `tools/security/{generate-provenance.py,test_security_tools.py}`, and [docs/security.md](docs/security.md) + [docs/dependency-policy.md](docs/dependency-policy.md).
- Added `tools/verify-packages.py` verifying dynamic workspace version matching, topological publish order, `0` manifest/`redundant_homepage` warnings, crates.io server-side metadata limits (`<= 5` keywords/categories, description length, `<= 10 MiB` tarball cap), and `.crate` tarball contents/checksums across all 7 workspace crates.

### Changed

- **`P5-E2` non-generic build & binary optimization (adopted `E2-A` + `E2-C`; rejected/reverted `E2-B`):** Replaced generic event-loop monomorphization in `crates/lutara-platform/src/{platform,multi_window}.rs` with concrete non-generic callbacks and outlined cold paint arms (`paint_open_overlays`, `paint_overlay_node`, `paint_entry_node`, `paint_custom_node`) out of `TextEngine::append_ui` in `crates/lutara-ui/src/ui/paint.rs`: cut warm release `native_gallery` example compile by `-82.6%` (`10.61 s -> 1.85–1.89 s`, overall rebuild `36.12 s -> 29.69–30.11 s`), cut `append_ui` code size by `-12.5%` release (`55,119 -> 48,236 B`) / `-29.1%` debug (`37,301 -> 26,455 B`), shrunk stripped binaries (`cpu_window_counter` `-52,712 B`, `native_counter` `-10,408 B`), and verified zero runtime regression (`-5.49%` `cpu_gallery` in `/dev/shm`).
- **Post-`P5-E2` `P5-F` 18-criteria crate reevaluation:** Audited LOC, public API counts, deps, and fresh `--timings` across all 7 workspace crates (`lutara-ui` `25,250 LOC` / `15.53 s`; `lutara-platform` `12.28 s`; downstream example `1.89 s`), formally retaining 7 crates without speculative splits/merges while tracking the **`~12–15 s`** incremental UI-edit split trigger.
- **Packaging & third-party notices hygiene (`C6`) + manifest limit fix:** Set canonical workspace `homepage = "https://lutara.kaivylabs.com"` (eliminating all 7 `cargo::redundant_homepage` warnings), reduced `lutara-render-gpu` `keywords` from 6 to 5 (`["gui", "rendering", "vulkan", "dx12", "lutara"]`), bundled `BSL-1.0-LICENSE` and updated `THIRD_PARTY_NOTICES.md` into both root (`lutara`) and `crates/lutara-platform/` tarballs, fixed `cargo_cmd()` default-toolchain probing order in `tools/check-ci-isolation.py` and `tools/verify-packages.py`, and synchronized canonical docs while preserving `G6 = BLOCKED / NOT RUN` and Console Session `1+` (`C8 = BLOCKED`, `sidMatch == false`) honesty.

## [0.1.0-dev.3] - 2026-12-16 (Aborted Partial Publish — Superseded by `0.1.0-dev.4`)

### Notes

- Live OIDC publication run `49862511899` uploaded `lutara-core` and `lutara-render-cpu` at `0.1.0-dev.3` before crates.io rejected `lutara-render-gpu` with `HTTP 400: expected at most 5 keywords per crate` (leaving `lutara-render-gpu`, `lutara-ui`, `lutara-editor`, `lutara-platform`, and `lutara` unpublished at `0.1.0-dev.3`). Tag `v0.1.0-dev.3` stays preserved immutably at `e0ad2bcc`; do not depend on `0.1.0-dev.3`—use `0.1.0-dev.4`.

## [0.1.0-dev.2] - 2026-12-14 (Public Development Preview)

### Added

- **Phase 7A.2 + 7A.3 Secure Public Developer Preview Release (`v0.1.0-dev.2`):**
  - Completed controlled repository author metadata remediation across all `12` historical commits with `12/12` bit-identical source trees and cleanly remapped `v0.1.0-dev.1`, verified by pinned `gitleaks v8.30.1` (`0` leaks across all 7 `.crate` packages; `1` verified SHA-256 false positive on `lock_api` in `research/provenance/license-provenance.tsv:64`) plus redacted Python scanning (`0` secrets, `0` machine-path or metadata leaks).
  - Fast-forwarded `main` and `dev` to `ab3ddd0d26c71bf94c7fed74995c6b344ab44f95`, opened `kaivyy/lutara` to public visibility with free repository security hardening (secret scanning, push protection, Dependabot vulnerability alerts, Private Vulnerability Reporting, `main` branch protection), and verified unauthenticated public access plus `12/12` showcase WebP image URLs (`HTTP 200`).
  - Published all `7` workspace crates at `0.1.0-dev.2` to `crates.io` (`lutara-core`, `lutara-ui`, `lutara-render-cpu`, `lutara-render-gpu`, `lutara-editor`, `lutara-platform`, `lutara`; `442,723 B` / `432.3 KiB` total compressed payload, owner `kaivyy`, `yanked: false`), verified `4/4` fresh public registry consumer profiles outside the workspace with exact `Cargo.lock` checksum matches (`2`/`110`/`146`/`150` unlocked external crates), created annotated tag `v0.1.0-dev.2` (`814ab385`) and GitHub prerelease, and verified `7/7` crates built live on `docs.rs`.
  - Documented the approved independent website architecture for Phase 7A.4 (`kaivyy/lutara-web` at `https://lutara.kaivylabs.com`, Astro + TypeScript + Tailwind + Starlight + MDX + Lucide + Pagefind + pnpm + WebP/AVIF + optional GSAP, initial hosting provider Vercel, zero Node.js tooling in Lutara) in [docs/website-plan.md](docs/website-plan.md).

- **Phase 7A.1 Secure Public Developer Preview Preparation:**
  - Prepared consistent workspace publication metadata across all `7` acyclic crates (`version = "0.1.0-dev.2"`, minimum tested toolchain `rust-version = "1.100.1"`, `homepage = "https://github.com/kaivyy/lutara"` until the independent `kaivyy/lutara-web` site launches at `https://lutara.kaivylabs.com`, per-crate `documentation`, `keywords`, `categories`, `README.md`, identical `LICENSE-MIT` and `LICENSE-APACHE` files, and clean `.crate` exclusions totaling `~432 KiB` compressed across all `7` crates with `lutara` at `~64 KiB`).
  - Curated `12` 100% pixel-identical lossless WebP showcase captures (`docs/assets/showcase/*.webp`, `841.5 KiB` total, zero EXIF/XMP metadata, excluded from crates.io packages) from verified Intel UHD Graphics 630 Vulkan Phase 4D.0 and Final 4E refinement runs.
  - Authored public international English [README.md](README.md) with compiled verified Rust examples, updated [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), GitHub issue/PR templates, and static website plan [docs/website-plan.md](docs/website-plan.md).
  - Added least-privilege pinned-SHA GitHub Actions CI workflows (`.github/workflows/ci.yml`, manual `gpu-qualification.yml`, manual-approval `release-crates.yml`) and `tools/check-ci-isolation.py` enforcing `327` locked external pins, `11/11` feature graphs, and `#![forbid(unsafe_code)]`.
  - Verified `4` standalone external consumer applications outside the Lutara workspace (`minimal_logic` `2` external crates, `desktop_cpu` `103`, `desktop_gpu` `140`, `advanced_optional` `144`).

- **Phase 4D.0 Unrestricted Customization (preparatory submilestone before Phase 4D; Linux technical, efficiency & no-fork extensibility qualified; visual direction accepted as development-preview baseline; physical desktop, non-Linux chrome & decoder gates open):**
  - Added headless & custom-painted `Custom` / `CustomPaint` widget (`Role::Custom`, focus, keyboard/pointer dispatch, semantic `value`/`checked`/`selected`, `sensitive` redaction, per-widget `CursorIcon`) alongside `Stack` (Z-layered composition) and `CustomLayout` (`LayoutSolver` dropped immediately after layout with zero retained closures).
  - Added pure-Rust zero-dependency `VectorIcon` (`VectorOp`, `FillRule`, `LineCap`, `VectorPaint`, deterministic 64-bit `content_hash`, SVG path-data parser `VectorIcon::from_svg_path` capped at `256` ops), `IconStyle`, `IconSource::{Builtin, Vector, Image}`, `trait IconProvider`, `IconRegistry`, and bounded SDF/winding rasterization (`64` entries / `128 KiB` cap).
  - Extended `TextStyle` (`family`, `weight`, `italic`, `line_height_px`), `TextEngine::{load_font, default_family, loaded_families, vector_icon_stats, append_text_centered, append_text_right}`, per-state `ButtonStyle` (`hover_*`, `pressed_*`, `disabled_*`, `border_width`, `shadow`), `ScrollbarStyle` (`ScrollArea`/`List::scrollbar_style`), and independent `LiquidGlass`/`Optics` controls (`specular`, `edge_absorption`, `rim_width`, `LiquidGlass::thick()`).
  - Added capability-based window chrome & cursor contracts: `CursorIcon` (14 variants), `ResizeEdge` (8 directions), `ControlsSide::{Left, Right}`, `WindowAction` (8 actions), `WindowChrome`, `WindowDecorations::{Native, Borderless, Custom(WindowChrome)}`, `ChromeCapabilities::for_target_os()`, `Ui::{cursor, request_window_action, take_window_action}`, `platform_chrome_capabilities()`, `run_window_with_chrome`, `run_cpu_window_with_chrome`, runnable [examples/custom_chrome.rs](examples/custom_chrome.rs), and public API-only no-fork integration suite [tests/unrestricted_customization.rs](tests/unrestricted_customization.rs).
  - Qualified `10` independent `1280x800` visual identities across CPU headless, Intel UHD 630 Vulkan, and Lavapipe Vulkan (`10/10 <= 3` RGB Intel vs Lavapipe; `8/8` non-refractive CPU vs Intel `<= 3`; `0 B` repeat GPU uploads; `1` frame / `0` idle redraws on live Xvfb `custom_chrome`; `0` new external crates; `Cargo.lock` untouched; `0` warnings).

### Refined

- Narrower optical edges and control highlights, quieter material presets, revised control spring and stock interaction contrast. Existing customization remains available.
- Wire coverage uses indexed positions and analytic edge distances. Physical viewport admission accounts for every slot. Multi-window refresh reconciles the current application snapshot.
- Corrected fixture values, inspector metadata checks, external surface revisions and uniform reuse. The initial range timing used unequal outputs and is superseded by the [matched experiment](docs/foundation-summary.md#final-phase-4e-refinement).

- **Phase 4E-B+C Closure, Visual Craft Enhancement & Phase 4E-D Professional Editor Toolkit (Linux technical & efficiency qualified; user visual acceptance pending):**
  - Added the 7th optional acyclic workspace crate `crates/lutara-editor` behind `editor` (`0` additional external crates; `editor` profile remains at `2` external packages; `0.93 s` warm incremental check isolation) containing `TimelineState` + cubic Bézier `eval_curve`, `NodeGraphState` (typed ports, cycle checks, groups, marquee, minimap), `PropertyInspector`, `SceneHierarchy`, `CommandRegistry` + `HistoryTransaction`, `GizmoState` + `Input::Pen`, `ThumbnailCache`, and `LinkedSession`, demonstrated in [examples/editor_toolkit.rs](examples/editor_toolkit.rs) (`0.65 MiB` stripped).
  - Upgraded the design system and universal material craft: added `lutara::prelude`, 4 theme presets with selected contrast checks (`Theme::studio()`, `studio_light()`, `obsidian()`, `slate()`) + `comfortable()`, 26 geometric `IconKind` symbols, auto-width `Badge::new`, `Button::{align, icon, material}` with subtle top sheen, 1px splitter hairlines with grip pill, recessed `TextInput` (`prefix`/`suffix`/`error`/`read_only`), named `Spring` presets, and bounded `CustomMaterial` WGSL fragment shaders (`ShaderSpec`, `ShaderUniforms`, dynamic 512 B offsets, validation error scope, CPU fallback).
  - Closed Phase 4E-B visualization and semantic inspection: added `RangeSummaryProvider` (original timing superseded by the equal-output check in the foundation summary), `Chart::{region, annotate_x, threshold_y, tooltip, bars_rounded, histogram_bins}`, 8-point `Handles` + rotate/pivot, `Ui::attach_drawing` + `Action::{SelectSubject, ActivateSubject}` + `AccessKitBridge` `AkRole::GraphicsObject` routing, and fractional HiDPI `1.25x`/`1.5x` tests.
  - Closed Phase 4E-C workspace, multi-window GPU, interop, and 3D viewport: added 5-zone `DockZone`, `FloatingPanel`, `WorkspaceLayout` active panel focus and cross-window panel transfer, shared-device Linux Vulkan multi-window `run_gpu_windows` ([examples/gpu_windows.rs](examples/gpu_windows.rs), verified live under Xvfb/Lavapipe), multi-viewport 3D (`<= 4` within `40 MiB` logical budget) with `LineList` wireframe overlay, `selected_triangle` highlight, projected 2D axis gizmo, and 64-tri chunked AABB picking (`130,050` tris, historical debug observation `170` to `221 us`), plus `ExternalSurface` zero-copy Vulkan texture interop, CPU RGBA fallback, and `SurfaceCapabilities`/`ColorSpace` contracts. Completed read-only decoder provenance audit keeping `png`, `zune-jpeg`, and `image-webp` approval-gated and rejecting MPL-2.0 `resvg` for core.
  - Qualified `18` native `1280x800` captures across CPU, Intel UHD 630, and Lavapipe (`17/18 <= 3` RGB Intel vs Lavapipe; `14/14` 2D CPU vs Intel `<= 3`; `0` new external crates; `327` external `Cargo.lock` pins preserved; `115` logic / `8` editor / `13` core+3D / `167` CPU+viz / `11` std GPU + `9/9` offscreen + `3/3` `lutara-render-gpu` per adapter / `3/3` accessibility / live Xvfb clipboard, `60 s` CPU idle & `20 s` shared-GPU multi-window).

- **Phase 4E-B + 4E-C (initial partial baseline, checkpoint `53c3fd2d`).** Added optional `visualization` paths, scientific plots, gesture and selection primitives, timelines, node connections and revision-checked image fitting. Added application-owned split and tab snapshots, inspector controls, Linux CPU multi-window support and an opt-in `viewport-3d` Vulkan surface with depth and picking. No new external packages. See [examples](docs/getting-started.md#drawing-and-professional-workspaces).

- **Phase 4E-A advanced data grid, hex editor, and universal surface customization:**
  - Added reusable `SurfaceStyle` (`29 B`) and extended `.surface()`, `.accent()`, and `.spring()` with cold `Option<Box<Accents>>` (zero heap cost when unused) across `Button` (`Tab`, `NavigationItem`, `Collapsible`, `Link`, `DismissButton`), `TextInput` (`TextArea`, `NumericInput`, `PasswordInput`), `Card`, `DataGrid`, and `HexView`, plus `TextEngine::append_ui_sync(&mut self, scene: &mut Scene, ui: &mut Ui)` to automatically reconcile `Scene` accent budgets without manual `ui.set_accent_budget(...)` calls.
  - Added pull-based two-axis virtualized `DataGrid` (`DataGridSource`, `SimpleGridSource`, `CellContent`, `GridColumn`, `CellAlign`, `CellTone`, `SortDirection`, `CellCoord`, `CellRange`, `GridRowHeights` O(1) uniform / O(log K) sparse variable heights, `GridStyle`, `GridEvent`, `GridSemantic`), 4-quadrant frozen rows/columns with strict clipping and hit-testing, bounded disjoint selection (`<= 16` ranges), column resize drag, sort/filter proposals, single-session inline cell editing with stale `row_id`/`revision` cancellation and `ime_cursor_area()` placement, horizontal `Input::WheelX`, and bounded TSV clipboard export (`<= 4,096` cells / `<= 256 KiB`), demonstrated in [examples/data_grid.rs](examples/data_grid.rs).
  - Added pull-based 64-bit `HexView` (`HexSource`, `BytesHexSource`, `HexPane`, `HexHighlight`, `HexSelection`, `HexStyle`, `HexEvent`, `HexSemantic`) performing one bounded contiguous `read_range` (`<= 8,192 B`) per visible viewport over logical sources up to and beyond `1 GiB` with fixed integer Hex + safe ASCII alignment, nibble-preserving hex and ASCII editing, read-only rejection, and bounded clipboard copy (`<= 4,096 B`), demonstrated in [examples/hex_editor.rs](examples/hex_editor.rs).
  - Extended demand-driven agent semantics (`Role::{DataGrid, HexView}`, `SemanticTreeNode::{grid, hex}`, `Action::{RevealCell, SelectCell, SelectRange, StartEdit, CommitEdit, CancelEdit, RevealOffset, SelectByteRange}` via `Ui::perform`) and `AccessKitBridge` mapping without materializing per-cell nodes or dumping raw binary payloads.

- Phase 4C.2 changes default type sizes, control spacing, focus and selection
  treatments, dialog action layout and analytic shadows. Applications with
  fixed heights should check wrapping and clipping. Added compact density,
  local button state fills, manual accent reservation, adjustable flute
  relief, electric detail and branch energy, and reverse aura motion.
  Updated CPU and WGSL shading together. The existing optical fallback
  remains distinct. No new dependencies or font assets.

- **Phase 4C.1 premium visual excellence, universal customization & efficiency hardening:**
  - Refined WCAG AA-verified light and dark `Palette` (17 semantic tokens including `surface_elevated`, `border_subtle`, `on_primary`, `on_accent`, `on_danger`), `Typography` (`Subheading`), `Spacing`, `Theme` const builders (`accent`, `surfaces`, `ink`, `borders`, `status`, `radii`, `with_palette`), `Color::luminance` / `contrast_ratio`, `ButtonVariant` (`Primary`/`Secondary`/`Outline`/`Ghost`/`Destructive`), `ButtonSize` (`Compact`/`Medium`/`Large`), `ButtonStyle`, `CardStyle`, and `BadgeVariant` (5 soft-tinted variants), demonstrated in [examples/customize.rs](examples/customize.rs).
  - Native physical-scale HiDPI glyph rasterization (`TextEngine::set_scale`, `scale`, `mask_stats`, `CpuSurface::render_scaled`, `SoftPresenter` scale forwarding, GPU 1:1 physical masks) verified across `100%` to `200%` within the `512`-entry / `256 KiB` glyph mask cap.
  - Upgraded C1 superellipse `LiquidGlass` (`clear`, `frosted`, `lens`, `ior`, `magnification`, `rim_light`, `saturation`, `contrast`) and new `FlutedGlass` (`reeded`, `fine`, `frosted`, `wide`, `rib`, `angle`, `refraction`, `frost`, `dispersion`, `highlight`, `tint`) with C0 rib seams and non-refractive CPU fallback.
  - Upgraded `Electric` (`calm`, `charged`, `storm`, `strands(1..=3)`, `strand_gap`, `forks(0..=4)`, `fork_length`, `flicker`, `cool_color`), 3-color cyclic `Glow::aura(...).third(...).animate(speed)`, OKLab `2..=6` point `Mesh::points` with `.warp()`, `.drift()`, TPDF `.grain()`, and `.grain_animated(hz)`, plus zero-texture analytic `Material` presets (`liquid_metal`/`chrome`/`gold`/`rose_gold`/`titanium`, `iridescent`/`pearl`/`oil_slick`/`prism`, `plastic`/`glossy`/`matte`/`dished`).
  - Bounded `Card::foreground_blur` / `Scene::begin_foreground_blur` / `end_foreground_blur` strictly reusing the `16 MiB` GPU pool (`0` extra textures) and `4 MiB` CPU scratch with deterministic sharp fallback when nested or over budget.
  - Generalized spring/eased control motion (`Easing`, `Ui::set_transition_duration`, `set_transition_easing`, `set_control_spring`, Switch knob glide, Slider thumb glide, Card hover/press lift, Overlay fade) and zero-allocation `EffectDiagnostic` / `Scene::remaining_accents()`.
- Phase 4C adds typed electric borders and arcs, soft glow, neon, aura, local lights, mesh and grain, hover and press springs, finite pulse, zap and ripple. See the [runnable fixture](examples/radiance.rs). The six crates retain their existing features and dependency pins.

### Changed

- **6-crate Cargo workspace migration (Phase 4B.1):**
  - Migrated monolithic `src/` into six acyclic `#![forbid(unsafe_code)]` crates while keeping `lutara` (`src/lib.rs`) as the single public developer facade and retaining exact external `Cargo.lock` pins (`327` external archives, `0` added or upgraded dependencies):
    - `crates/lutara-core`: `0` external crates; shared `Rect`, `Color`, `Gradient`, `RgbaImage`, `Scene`, FX types, and `Theme` tokens.
    - `crates/lutara-ui`: widgets, state, Taffy flex solver, text editing, overlays, semantics, and feature-gated `TextEngine` (`text`).
    - `crates/lutara-render-cpu`: standalone `CpuSurface` and software backdrop glass renderer (`tiny-skia` only).
    - `crates/lutara-render-gpu`: standalone Linux Vulkan quad/glass renderer (`wgpu`, optional `window` feature for `winit`, plus hidden `offscreen` test harness so root `lutara` needs no direct `wgpu` dev-dependency).
    - `crates/lutara-platform`: optional Linux `winit` desktop loop, `softbuffer` CPU presenter, lazy `arboard` X11 clipboard, and opt-in `accesskit_unix` accessibility bridge.
  - Updated `tools/verify-cpu-inputs.py` to enforce per-profile internal crate isolation alongside external archive verification across all `11` feature combinations.

### Fixed

- Fixed broken rustdoc intra-doc link in `crates/lutara-core/src/chrome.rs` and annotated `clippy::approx_constant` in `crates/lutara-core/src/accent.rs` without changing float behavior so `cargo doc` (`-D warnings`) and scoped `cargo clippy` pass cleanly.
- Fixed pre-existing CPU rounded-corner `interior_skip` guard in `crates/lutara-render-cpu/src/lib.rs` (`(dx <= 0.0 || dy <= 0.0)`), closing corner parity divergence on `Material::gold().border(2.0)` from `164` down to `2` RGB levels with zero performance regression.
- Fixed overly broad `.gitignore` pattern (`core.*` -> `core.[0-9]*`) so Rust `core.rs` files stay tracked cleanly.
- Fixed Phase 4C electric comb-halo artifact using slope-corrected perpendicular distance, 3-pass halo smoothing, and tightened Lorentzian falloff, and removed 45-degree interior SDF miter creases in `Glow`/`Light::rim` via C1 `soft_interior_d`.
- Stabilized `FlutedGlass` rib seams across Intel UHD 630 and Lavapipe (`<= 3` RGB max delta) and centered `Width::Content` button clipping on unmeasured fallback views.
- Stabilized GPU mask sampling at fractional DPI texel boundaries and reprojected the pointer after scale changes.

- **Bounded FX resource lifecycle (Phase 4B closure):**
  - Added automatic `CpuSurface::scratch` trimming on glass-free scenes and 4x shrink hysteresis on large region drops in `lutara-render-cpu`.
  - Guarded `fn ramp` zero-extent division in `crates/lutara-render-gpu/src/quad.wgsl`.

### Verified

- [Phase 4E-A Linux qualification](docs/foundation-summary.md#phase-4e-a-qualification): `0` new external crates (`327` `Cargo.lock` pins unchanged), `0` warnings across all `11` feature profiles and `12` per-crate checks, `101` logic tests + `16/16` logic examples (`data_grid`, `hex_editor`), `131` CPU tests, `121` std + `7/7` offscreen GPU suites each on Intel UHD 630 and Lavapipe, `8` native `1280x800` captures (`<= 2` RGB Intel vs Lavapipe across `8/8`, `<= 2` CPU vs Intel across `7/7` ordinary scenes, `242` cell queries on `100k x 128` grid, `1` read of `448 B` on `1 GiB` hex), `8` platform tests (incl. live Xvfb clipboard), and `60.06 s` `0/0/0` Xvfb quiet runs (`desktop-cpu` `13.0 MiB` RSS). User visual acceptance for 4C.2 and 4E-A remains pending.
- [Phase 4C.1 Linux qualification](docs/foundation-summary.md#phase-4c1-qualification): `93` logic tests (+ `14` logic examples including `customize`), `119` CPU headless tests, `110` GPU release lib tests + `6/6` offscreen Vulkan suites on both Intel UHD 630 and Lavapipe (`31/31` 4C.1 frames `<= 3` RGB GPU parity, `63/63` gallery `<= 2`, `2/2` Arabic `<= 2`, byte-identical Phase 2A counter goldens), `8` platform service tests (incl. live Xvfb clipboard), `60.06 s` `0/0/0` quiet-idle Xvfb runs on both `desktop-cpu` and Lavapipe `desktop-gpu`, `0` new external crates (`327` `Cargo.lock` pins unchanged), `0` warnings across all `11` feature profiles and `12` per-crate checks, hoisted CPU FX speedups (`-41%` to `-48%` on single/arc/soft), and `+0.67%` to `+1.39%` stripped binary delta vs Phase 4C.
- [Phase 4C Linux qualification](docs/foundation-summary.md#phase-4c-qualification) preserved the 4B.1 baseline below.

- Zero compiler warnings across all `11` `lutara` feature profiles, all `12` per-crate standalone checks, and `cargo fmt --all -- --check`.
- `83` logic tests (+ `12` logic examples), `106` CPU headless tests (`63` gallery frames, `9` CPU FX captures), `100` GPU lib tests + `4/4` offscreen pixel suites reused identically across Intel UHD 630 and Lavapipe (`13/13` FX frames match pre-migration baseline with `0` RGB delta), standalone `lutara-platform` service suites (`desktop-cpu`, X11 clipboard under `xvfb-run`, `accessibility`), and `60.06 s` `0/0/0` quiet-idle Xvfb runs on both `desktop-gpu` (Lavapipe) and `desktop-cpu`.
- Clean logic build time improved `18.4%` (`5.934 s -> 4.840 s`), sparse CPU renderer rebuilds improved `45.4%` (`1.583 s -> 0.865 s`), sparse GPU renderer rebuilds improved `41.3%` (`22.357 s -> 13.123 s`), UI edits skip `lutara-render-gpu` and `wgpu` recompilation, and stripped release binaries stay within `+5.8 KiB` (`< 0.1%`).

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

## Unreleased 4F picker contracts

Added Gregorian date selection, date ranges, time presets and local searchable options on the unreleased development branch.
