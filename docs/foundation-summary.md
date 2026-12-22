# Lutara Qualification Summary (Phases 0 through 7A.3 & Post-Release 15b)

This portable summary preserves verified architecture decisions, milestone evidence, dependency provenance, and open qualification gates across the `v0.1.0-dev.1` foundation checkpoint, `v0.1.0-dev.2` public development preview, and post-release qualification (`15b`), separating implementation, technical qualification, owner visual acceptance, physical platform runs, performance/energy validation, and licensing/production readiness. Local raw capture directories, host-specific logs, and read-only reference checkouts stay excluded from Git so distributed source remains compact and free of machine-specific paths.

## Phase 0: Research Synthesis

Five read-only source audits (`Slint`, `Makepad`, `wxDragon`, `Rune`, `GPUI`) and cross-framework license/architecture synthesis reports establish design leads and open provenance constraints. Detailed individual audit reports remain local-only under `research/reports/` (excluded by `.gitignore`).

- [Architecture overview](architecture.md)
- [Platforms, features, and open gates](platforms-and-features.md)
- [Third-party notices and provenance](../THIRD_PARTY_NOTICES.md)
- [Transitive license provenance ledger](../research/provenance/license-provenance.tsv)

## Phase 1: Targeted Validation

Phase 1 resolved the initial single-crate modular architecture (`src/ui/`, `src/scene.rs`, `src/text.rs`, `src/cpu.rs`, `src/gpu/`, `src/platform.rs`), verified stock crate archives and hashes, and locked exact dependency profiles for Linux headless and Vulkan desktop testing (`tiny-skia =0.12.0`, `cosmic-text =0.19.0`, `winit =0.30.13`, `wgpu =31.0.1`, plus pinned IBM Plex Sans Text `v6.4.2` OFL-1.1).

- **Independent comparator pilots:** The supervised independent Slint CPU pilot passed offline graph resolution, clean build, no-op build, and empty-window smoke verification, then reclaimed its temporary build output. The matched Makepad W0 fixture passed offline graph and Debian native linker checks (`ALSA`, `PulseAudio`, `DRM`), while the clean build stopped at the supervised swap-I/O limit before producing an executable; partial Makepad artifacts were cleaned under explicit scope approval. Full W0-W7 comparator and Tauri/WebView `kiviTuner` migration baselines remain deferred until Phase 5/6 benchmark execution.
- **Provenance closure:** Source correspondence closed cleanly for `codespan-reporting 0.13.1`, `percent-encoding 2.3.2`, `smol_str 0.3.7`, and `unicode-linebreak 0.1.5` (with Unicode 15.0 table verification). Upstream `dispatch 0.2.0` matches its tagged source (`82d6c7a5b75dc0c71c3f46f87bb6c16a476f7748`) but omits a release-applicable MIT copyright and permission notice, keeping macOS desktop profiles blocked.
- **Portable provenance artifacts:** [research/provenance/phase1-review.Cargo.lock](../research/provenance/phase1-review.Cargo.lock), [verified-archives.tsv](../research/provenance/verified-archives.tsv), [license-provenance.tsv](../research/provenance/license-provenance.tsv), and [tools/verify-cpu-inputs.py](../tools/verify-cpu-inputs.py).

### Cache and Lifecycle Measurement

Across Lutara benchmarks and optimization gates, cache evaluation distinguishes live working-set size, allocator heap retention, host process RSS/HWM, logical GPU buffer/image bytes, and unmeasured driver/VRAM residency. Core rules prefer owner-scoped standard collections, explicit generation/resize/theme invalidation, lazy initialization, deterministic bounds (`512` glyph entries / `256 KiB` masks, `4 MiB` GPU stream caps, `16 MiB` CPU surface cap), and clean `Drop` release without persistent databases or background polling.

### Build Artifact Lifecycle

Each profile and comparator run uses isolated build directories, one Cargo job (`-j 1`) under RAM/disk/swap-I/O/PSI guards, locked offline Cargo resolution (`--locked --offline`), inode-aware byte accounting (`du` counting shared hardlinks once), warm incremental build reuse where compatible, and explicit user authorization before any artifact cleanup.

## Phase 2: Foundation

- **Phase 2A (CPU headless counter):** Verified deterministic P6 PPM and PNG pairs at `440 x 280` (`before` count 0 -> `after` count 1, `110` changed button-text pixels, zero unrequested redraws). Goldens preserved under [screenshots/before.png](../research/benchmarks/lutara-cpu-foundation/screenshots/before.png) and [screenshots/after.png](../research/benchmarks/lutara-cpu-foundation/screenshots/after.png).
- **Phase 2B/2C (Linux Vulkan window on Xvfb + Lavapipe):** Verified `native_counter` X11 presentation, Tab/Enter activation, `512 x 320` resize, `1.5x` scaled pointer input (`660 x 420`), simulated surface-recovery policies, missing-ICD diagnostic, `0`-byte upload expose reuse, and a `60`-second quiet interval with `0` self-scheduled redraws and `0` GPU submissions.
- **Phase 2D-2F (Hardware Vulkan offscreen passthrough):** Verified Linux render-node discovery and offscreen Vulkan pixel readback on both physical **Intel UHD Graphics 630** and **Lavapipe** within `<= 1` RGB channel delta of Phase 2A CPU goldens (`tolerance 3`).

### Tree-First Inspection

Agent and automated tests inspect resolved state directly via `Ui::semantics()`, `Ui::layout_groups()`, `Ui::children()`, and demand-driven `Ui::export_hierarchy()` alongside `Ui::dispatch()` and `Ui::perform()`, requiring zero GPU initialization, OCR, AI runtimes, or background screenshot loops. Screenshots remain on-demand for pixel parity checks.

## Phase 3: Components

### Phase 3A-3E (Themes, Input, Choice, Nested Layout)

- **3A/3B:** Light/dark `Theme`, `Button`, `Label`, local style overrides, and `Checkbox` verified across CPU, Intel UHD 630, and Lavapipe (`<= 1` RGB delta).
- **3C:** Constrained `Row` and nested `Column` modularized under `src/ui/`, sharing one resolved layout across paint, hit-testing, focus, and semantic inspection.
- **3D:** Labelled single-line `TextInput` with app-owned value changes, UTF-8/grapheme editing, clipped static caret, and proportional `TextEngine` measurement.
- **3E:** `RadioGroup` (roving single Tab stop, arrow selection) and `Switch` verified on CPU and both Vulkan adapters.

### Phase 3F Interaction

Horizontal integer `Slider` (`src/ui/slider.rs`) retains only grab offset and last sample alongside the existing pointer target during drag, keeps the right-aligned readout tied to the same committed snapshot, validates ranges/steps (`402`-move sweep -> `40` step changes, `0`-byte unchanged recapture), and clears capture deterministically on cancellation.

### Phase 3G Visual Components

Non-interactive visual and structural primitives (`Card`, `Badge`, `Separator`, `Avatar`, geometric `Icon`, caller-supplied validated `RgbaImage` limited to `512 x 512` straight-alpha RGBA8 and `2 MiB` scene image payload, `ProgressBar`, `Skeleton`, and static `LoadingIndicator`) share resolved geometry, CPU/GPU scene prefix reuse, and explicit invalidation (`6` gallery states verified across all three renderers).

### Phase 3H Layout and Advanced UI

- **Private flex layout solver (`taffy =0.15.1`, `std` + `flexbox`, defaults off):** Preserved in [crates/lutara-ui/src/ui/layout.rs](../crates/lutara-ui/src/ui/layout.rs) and [crates/lutara-ui/src/ui/flow.rs](../crates/lutara-ui/src/ui/flow.rs) with solve-local indices and at most `2` width measurements per leaf per solve (`2/47/140` active external packages).
  - *Matched production layout baseline tracked for Phase 5:* Replacing original `Flow` introduced a measured forced-rebuild latency increase under repeated unconditional `set_view` loops (`18.145 us` vs `4.581 us` unchanged median renderer-free; `34.100 us` vs `14.687 us` font-backed), keeping application no-op guards and Phase 5 sparse-update profiling open.
- **Fixed-extent collections (`List`, `Table`, `ScrollArea`, `SplitPane`):** O(1) keyboard navigation (`ArrowUp`/`ArrowDown`/`PageUp`/`PageDown`/`Home`/`End`), automatic focus reveal scroll proposals, pinned headers, `CollectionItem` row/column/header semantics, single-entry roving `Tab`, and `100` vs `1,000,000`-record viewport-bounded mounting (`5` mounted data rows + viewport, `61` peak paint commands).
- **Multilingual text & editing:** Extended grapheme segmentation (`unicode-segmentation =1.14.0`), wrapped caret affinity, ligature stops, RTL run alignment and logical `Home`/`End`, multiline `TextArea` scroll & reveal, `NumericInput`, `PasswordInput` masking/redaction, `Input::PreeditRange`, `Ui::ime_cursor_area()`, and `winit` IME/`Ctrl+C`/`Ctrl+X` routing.
- **Advanced overlays & semantics:** Stacked `Vec<overlay::Open>`, oversized scrollable menus anchored within viewport headroom, lazy `Overlay::content`, `Action::{Activate, PageUp, PageDown, Dismiss}`, revision-scoped stale/cross-instance target rejection, and demand-driven `Ui::export_hierarchy() -> SemanticTree`.
- **Closure counts:** `73` logic, `88` CPU, `87` Intel UHD 630, `87` Lavapipe tests across `53` gallery frames (`43` historical byte-identical + `10` new frames, max RGB delta `2 <= 3`).

### Phase 3I Shell and Motion

Delivered application `Column::shell`, `Row::tabs`, `Sidebar`, `Toolbar`, `MenuBar`, `Breadcrumb`, `StatusBar`, `Collapsible`, `Accordion`, dismissible `Toast`, two-stop axis-linear and radial `Gradient`s, soft rounded `Shadow`s / `Card::elevation` (capped at `32px`), fill transitions, tooltip hover delay, active-only `Spinner`, and `Ui::set_reduced_motion`, yielding `78` logic, `95` CPU, and `93` per-Vulkan tests across `63` gallery frames (`<= 2` RGB delta, `0`-byte unchanged uploads, `424`-byte spinner frame updates, `0/0/0` idle once stopped/paused/reduced).

## Phase 3J: Final Integration

Following Phase 3J hardening and isolated candidate trials, Phase 3J Final Integration completed four explicitly approved Linux foundation additions inside the single `#![forbid(unsafe_code)]` crate (`Cargo.lock` resolved offline: `328` total entries = `lutara` + `327` external packages, zero drifted pins):

1. **Optional Linux X11 text clipboard (`native-clipboard`, `arboard =3.7.0`):** `src/clipboard.rs` provides private `LazyClipboard` (`0` background threads until first `Ctrl+C`/`Ctrl+X`/`Ctrl+V`, `PasswordInput` copy/cut strictly returns `None`, clean worker exit on `Drop`, `2` display-free tests + live Xvfb integration pass, `Threads: 2 -> 3 -> 2`). `smithay-clipboard 0.7.3` remains rejected for direct single-crate use due to `pub unsafe fn new` and `sctk` duplication.
2. **Optional native desktop CPU window (`desktop-cpu`, `softbuffer =0.4.8`):** `src/soft.rs` + shared `Presenter` trait in `src/platform.rs` reuse `CpuSurface` with zero GPU crates (`103` active external crates vs `140` for GPU). Live Xvfb verification passed for both `cpu_window_counter` (`6,119,216 B` / `5.84 MiB` stripped, `-42.2%` vs GPU; **`60.06 s` quiet idle: `0` requests, `0` frames, `0` presents**; `VmHWM 12,236 kB`, `Threads: 1`; `492,800 B` buffer reused across `3` frames) and `cpu_window_gallery` (`5.91 MiB` stripped, `0/0/0` idle, `428x760` responsive tabs).
3. **Strictly opt-in Linux accessibility (`accessibility`, `accesskit =0.25.2` + `accesskit_unix =0.24.2` with `async-io`):** `src/accessibility.rs` wraps `SemanticTree` + `Ui::perform` (`O(mounted)` `NodeId` hashing across `1,000,000`-row tables, `update_if_active` skips tree construction while inactive, modal blocking, stale rejection, strict password redaction, `TreeInfo` with zero deprecation warnings). Disabled by default so baseline profiles avoid its `+63` external crates (`+11` proc-macros, `+4.08 MiB` stripped, `+3` `async-io`/`zbus` threads).
4. **Pinned external Arabic fallback fixture (`NotoSansArabic-vf.ttf` v2.012 OFL-1.1):** Located in [research/fixtures/arabic-font/](../research/fixtures/arabic-font/README.md) (`844,676 B`), loaded explicitly at runtime via `TextEngine::with_fallbacks` (never embedded in default production binaries). Root-cause audit proved the earlier `460px` bottom Card clip (`442px` vs `440px`) was expected parent-padding clipping; `500px` captures match cleanly across CPU, Intel UHD 630 (max RGB delta `1`/`2 <= 3`), and Lavapipe (`1`/`1 <= 3`). Memory audit distinguished `844,676 B` logical font bytes and `193` glyph entries (`15,172 B`) from glibc arena retention (`VmRSS` `5,860 -> 14,400 -> 13,372 kB` after `drop`).

**Final verified baseline counts before repository export:**
- **Logic-only:** `80 passed, 0 failed, 0 warnings`
- **CPU headless:** `99 passed, 0 failed, 0 warnings`, `11` compiled examples, byte-identical Phase 2A counter & `63` gallery frames
- **Intel UHD 630 Vulkan offscreen:** `99 passed` (`96` lib + `3` explicit pixel suites), `63` gallery + `2` Arabic + `2` counter frames (`max RGB delta <= 2 <= 3`), `0`-byte unchanged repeat uploads
- **Lavapipe Vulkan offscreen (exact reused Intel release binary):** `99 passed` (`96` lib + `3` explicit), `63` gallery + `2` Arabic + `2` counter frames (`max RGB delta <= 2 <= 3`)
- **All `11` Cargo feature profiles & `5` combined builds:** `0` warnings and exact expected dependency isolation (`tools/verify-cpu-inputs.py`)

## Historical Evidence Scope

Nine standalone historical Phase 2E-2F and Phase 3A-3G evidence directories were absent as separate directories during Phase 3H consolidation, while their raw build/run artifacts remained intact locally (`37/37` raw Phase 3G CPU PPMs match Phase 3H byte for byte). On GitHub, bulky raw PPM/PNG dumps, host-specific logs, and temporary run folders are intentionally excluded by `.gitignore`, while the authoritative source, fixtures, curated PNGs, provenance ledgers, and verification scripts remain versioned.

## Phase 4C qualification

The [local accent path](architecture.md#local-accents-and-motion) passed 89 logic tests, 115 CPU tests, 106 release GPU library tests and five explicit offscreen suites on each of Intel UHD 630 and Lavapipe. All 13 logic examples ran. The 11 feature profiles and 12 internal checks kept the same graph. Each renderer preserved 63 gallery frames, the original counter and Arabic fixtures, and its own 4B effect images. Equivalent analytic captures stayed within three RGB levels across 25 CPU/GPU pairs per adapter. The two GPU runs matched within three across all 29 pairs, including 150% scale. Liquid glass retains a separate CPU reference.

The [radiance example](../examples/radiance.rs) returned to zero self-requests, frames and presents over 60.06 seconds on both Xvfb presenters after stopping motion. Existing galleries retained one pipeline and one draw per ordinary pass. At 640 × 400 the active card took about 56 ms to rasterize on the measured CPU in release mode. Full-area effects are expensive in software. Use static or smaller regions where practical. This test measures neither physical desktop latency nor power. The gallery and Lab remain separately gated.

## Phase 4C.1 qualification

**Phase 4C.1 (premium visual excellence, universal customization, design system refinement & efficiency hardening)** built on Phase 4C checkpoint `1aa97d70` (`.gitignore` `core.*` narrowed to `core.[0-9]*`) after a targeted read-only Rune visual/theme/FX/material audit (`e1d68b5b3cc52b1a8ad1bbb4c1a4ecc14d9084d0`) with `0` new external crates (`327` `Cargo.lock` pins byte-identical, SHA-256 `7a2d6a1347583585a081a682fa57e6076799b3646ca3838c195bc89895bfac13`), `#![forbid(unsafe_code)]`, and `0` warnings across all `11` verified feature profiles and `12` per-crate checks.

- **Design system & standard components:** Independently authored WCAG AA-verified light and dark `Palette` (17 semantic tokens, verified `>= 4.5:1` for text/all 5 badge variants and `>= 3.0:1` for borders/focus/status), `Typography` (`Subheading`), `Spacing`, `Theme` const builders, `ButtonVariant` (`Primary`/`Secondary`/`Outline`/`Ghost`/`Destructive`), `ButtonSize` (`Compact`/`Medium`/`Large`), `ButtonStyle`, `CardStyle`, and `BadgeVariant`, demonstrated in [examples/customize.rs](../examples/customize.rs). Refined default controls (centered buttons, transparent rest Ghost buttons, cached 10x10 chevron on `Select`/`Dropdown`, elevated modal shadow & scrim, crisp Switch/Slider knobs, pill badges) while preserving `ButtonAppearance::Explicit` so Phase 2A counter goldens remain 100% byte-identical.
- **Native HiDPI typography:** Added `TextEngine::set_scale` / `mask_stats`, `Paint::Mask { scale }`, `CpuSurface::render_scaled`, `SoftPresenter` scale forwarding, and 1:1 physical GPU glyph quads verified at `100%`, `125%`, `150%`, `175%`, and `200%` within the `512`-entry / `256 KiB` glyph mask cap (`<= 3` RGB across CPU, Intel UHD 630, and Lavapipe).
- **Upgraded glass, electric, lighting, materials, foreground blur & motion:** Upgraded `LiquidGlass` to C1 superellipse Snell refraction + symmetric RGB dispersion + magnification/dual specular (`clear`/`frosted`/`lens`), added `FlutedGlass` (`reeded`/`fine`/`frosted`/`wide`, C0 rib seams, non-refractive CPU fallback), upgraded `Electric` to slope-corrected 3-pass-halo multi-strand (`1..=3`) + tapering forks (`0..=4`) (`calm`/`charged`/`storm`, eliminating Phase 4C comb artifacts), added C1 smooth-interior SDF (`soft_interior_d`) to `Glow`/`Light::rim` and 3-color cyclic `Glow::aura` (`4 B` GPU delta patches), upgraded `Mesh` to `2..=6` OKLab points + warp/drift + TPDF grain, added zero-texture analytic `Material` presets (`LiquidMetal`, `Iridescent`, `Plastic`), added bounded single-level `Card::foreground_blur` strictly reusing the `16 MiB` GPU pool (`0` extra textures, `261,700 B` on fixture) and `4 MiB` CPU scratch (`4,100 B`), generalized spring/eased control motion (`Switch`, `Slider`, `Card` lift, `Overlay` fade, `Easing`), and added zero-allocation `EffectDiagnostic` (`12 B`).
- **Regression, parity & performance:** Passed `93` logic (`+14` logic examples), `119` CPU, `110` GPU release lib + `6/6` explicit Vulkan offscreen suites on both Intel UHD 630 and Lavapipe (`counter` delta `1`, `gallery` `63/63 <= 2`, `arabic` `1` to `2`, `fx` `13/13 <= 2`, `4c1` `31/31 <= 3` Intel vs Lavapipe; `26/26` analytic/ordinary/HiDPI/material/foreground-blur scenes `<= 3` CPU vs GPU; `5/5` optical glass scenes use documented non-refractive CPU fallback), `8` platform service tests (incl. live Xvfb clipboard), and `60.06 s` `0/0/0` quiet-idle Xvfb runs on both `desktop-cpu` (`VmRSS 11,956 kB`, `1` thread, `0` CPU ticks) and Lavapipe `desktop-gpu` (`VmRSS 120,312 kB`, `11` threads, `0` CPU ticks). Hoisted CPU FX optimizations cut matched `640x400` release raster cost by `41%` to `48%` (`single` `23.2 -> 12.0 ms`, `arc` `18.5 -> 10.8 ms`, `soft` `21.1 -> 12.3 ms`; `components-compare` `1.05 ms`; `ordinary-light` `7.7 ms`). Stripped release binaries grew `+0.67%` to `+0.68%` on GPU (`10.25` to `10.33 MiB`) and `+1.37%` to `+1.39%` on CPU (`5.96 MiB`). Full local evidence lives in gitignored `research/reports/phase-4c1-qualification.md`.

## Phase 4C.2 qualification

The 2026-12-14 Linux run exercised the [updated theme, scene admission
and optical model](architecture.md#design-system-and-progressive-customization).
Logic passed 97 tests. CPU passed 123 plus three example tests. GPU coverage
combines 114 tests across the facade, core, UI and renderer with six explicit
offscreen suites per adapter. Eight service tests include an X11 clipboard
round trip. All 14 renderer-free examples ran. No external pin changed.

The 35-scene suite repeats exactly per renderer. Intel UHD 630 and Lavapipe
differ by at most three RGB levels. CPU optical approximations are separate
references. Both counter goldens remain byte-identical. Default styling
intentionally changes 62 of the 63 gallery images. Review the differences
before accepting replacement goldens. The supervised radiance windows each
recorded zero requests, frames and presents over 60.06 seconds after settling.

Technical checks passed locally. Visual acceptance is pending. The tested
developer path includes scoped overrides and compact density. The resource
limits held, with measurable metadata cost. The 640×400 CPU combined scene
still took a median 114.7 ms forced raster and the first Intel capture was
variable. Defer broader performance conclusions. See the ignored local
`research/reports/phase-4c2-qualification.md` for the raw evidence index.
Phase 4D has not started.

## Phase 4E-A qualification

The 2026-12-14 Linux qualification anchored on Phase 4C.1+4C.2 checkpoint `cded6817` with `0` new external crates (`327` `Cargo.lock` pins unchanged, SHA-256 `7a2d6a1347583585a081a682fa57e6076799b3646ca3838c195bc89895bfac13`), `#![forbid(unsafe_code)]`, and `0` warnings across all `11` verified feature profiles (`2/47/103/140/18/88/58/108/141/203/211`) and `12` isolated per-crate checks.

- **Universal customization & budget sync:** Reusable `SurfaceStyle` (`29 B`) and cold `Option<Box<Accents>>` extend `.surface()`, `.accent()`, and `.spring()` to `Button`, `NavigationItem`, `Tab`, `TextInput`/`TextArea`/`NumericInput`/`PasswordInput`, `Card`, `DataGrid`, and `HexView`. `TextEngine::append_ui_sync` automatically synchronizes manual scene accent budgets with `Ui`.
- **Advanced `DataGrid` & 64-bit `HexView`:** Pull-based `DataGrid` (`100,000 x 128` = `12.8M` logical cells) queried only `242` visible+frozen cells/frame (`2,101 us` median prep, `2,720 us` CPU repeat, `9,146 us` Intel UHD 630, `0 B` FX pool), verifying 4-quadrant frozen clipping/hit-testing, sparse variable row heights, bounded selection/TSV copy, column resize/sort proposals, and single-session inline editing with stale `row_id`/`revision` cancellation. Pull-based `HexView` over a `1 GiB` lazy source performed exactly `1` bounded `448 B` `read_range` per viewport (`4,796 us` prep, `2,221 us` CPU repeat, `7,284 us` Intel UHD 630, `0 B` FX pool), verifying fixed Hex+ASCII alignment, nibble-preserving & ASCII editing, read-only rejection, and bounded clipboard export.
- **Test matrix, parity & idle efficiency:** Passed `101` logic tests + `16/16` logic examples (`data_grid`, `hex_editor`), `131` CPU headless tests (preserving byte-identical Phase 2A counter goldens), `121` std + `7/7` offscreen GPU suites each on Intel UHD 630 and Lavapipe, and `8` platform service tests (including live Xvfb X11 clipboard). All `8` native-resolution `1280x800` captures repeated deterministically with `<= 2` RGB Intel vs Lavapipe across `8/8` scenes and `<= 2` RGB CPU vs Intel across `7/7` ordinary scenes (`universal-surface-fx` retains the documented non-refractive CPU fallback). Both `60.06 s` Xvfb quiet runs (`desktop-cpu` `13.0 MiB` RSS / `1` thread and Lavapipe `desktop-gpu`) recorded `0` requests, `0` frames, `0` presents, and `0` idle CPU ticks. Stripped binaries grew `+116` to `+118 KiB` (`+1.1%` GPU, `+1.9%` CPU), and all `6/6` historical + 4E-A `SHA256SUMS` manifests verified clean (`31.20 GiB` of `50 GiB` scoped storage).
- **Separated gate status:** Technical and Linux-scoped Efficiency gates passed; Developer Experience passed for the tested builder/example/semantic surface; **user visual acceptance for Phase 4C.2 and Phase 4E-A remains pending**. Local evidence lives in gitignored `research/reports/phase-4e-a-qualification.md`. This baseline is preserved in checkpoint `86054b25`.

## Phase 4E-B and Phase 4E-C qualification

The combined milestone remains partial. See the [five examples](getting-started.md#drawing-and-professional-workspaces),
[ownership and limits](architecture.md#visualization-and-embedded-viewports) and
[active packages](platforms-and-features.md#verified-active-package-counts).
Local evidence and the task record are indexed by
`research/reports/phase-4e-bc-qualification.md`.

- **4E-B**. The new paths and plots share CPU-prepared coverage. The million-sample spike test produced 1801 retained points at 900 columns, with 115200 bytes of point capacity. The full span still required 1000039 reads. A narrow 11-sample view needed at most 51 reads. A synthetic 120-tick two-channel run at 640 × 240 measured median preparation of 3172 µs and CPU rasterization of 419 µs. This does not establish real-time delivery.
- **4E-C**. The Xvfb CPU run exercised repeated secondary window open/resize/close, divider dragging, two panel moves and tab activation. The embedded mesh test recorded 5313448 logical GPU bytes, 474648 geometry bytes uploaded once and 96 parameter bytes on orbit. Repacking 2D content still costs 45480 bytes in that scene. On the 256² limit case, dominant-axis edge projection fixed a shared-edge picking miss. Three on-demand CPU ray queries took 4.82–4.86 ms each. GPU multi-window sharing and cross-window docking remain open.
- **Regression**. Component totals including shared tests are 111 logic, 141 CPU and 131 standard Vulkan plus seven explicit suites per adapter. Optional visual, canvas and 3D checks are additional. All 316 comparable historical PPM outputs matched byte for byte. Ten new 1280 × 800 Intel/Lavapipe pairs and nine CPU/Intel pairs had maximum RGB difference 2. Static Xvfb CPU and Lavapipe observations over 60 seconds each recorded zero redraw requests, frames and presents. User visual acceptance is pending.
- **Dependency decision**. Keep decoded RGBA and application vector paths. The trial cache contains the matching stock `png 0.18.1` MIT OR Apache-2.0 archive, outside production. `zune-jpeg 0.5.15`, `image-webp 0.2.4` and `resvg 0.51.0` are reference lock candidates only. Approve and verify optional graphs, notices, input and output limits, decode memory, malformed data and binary cost before adoption. No decoder, SVG parser or new production dependency was added.

## Final Phase 4E refinement

The checkpoint `9e7798f3` preserves 4E-D. Owner visual review, physical
desktop tests and approval for 4D remain separate. No crate, feature or
external dependency was added. For an ordinary solid control use
`Button::themed("save", "Save")`. The stock highlight occupies one logical
pixel. Explicit fills keep their own treatment. Choose `LiquidGlass::clear()`
for a narrow optical edge or tune `.bevel(6).refraction(7).rim_light(68)`.
`Material::plastic` now selects a satin finish. Choose `Material::glossy`
for a stronger highlight. Visual defaults changed intentionally. Contrast
checks cover selected pairs and button states, not whole applications.

The 18 views at 1280×800 stayed within three RGB levels between Intel and
Lavapipe, including analytic wire coverage (previous maximum 182). All 14
comparable CPU views passed. Glass, 3D, shared textures and custom WGSL
have separate CPU fallbacks. Both original counter goldens matched exactly.
Controlled Switch and Slider updates settled after 352 ms in the sample.
Two-window CPU and software Vulkan X11 runs each recorded no self-request,
frame or presentation during 60 seconds of quiet. These results do not
measure physical power or desktop FPS.

The original 310× comparison used unequal summaries. In the corrected
release test, a scan and 800 aligned query buckets produced 1,915 identical
points on one million samples. Scanning took 12.24 ms, querying took 86.83 µs,
and index construction took 13.80 ms with 121,600 B of vector capacity.
This measures a fixed window. The application owns updates and invalidation.
For the same nine rays on 130,050 flat triangles, indexed and linear picking
agreed. Observed median release costs were 21.77 µs and 4.86 ms respectively.
See [viewport ownership](architecture.md#optional-surface-rendering) and the
[remaining gates](../CHECKLIST.md). Earlier results below describe their
original revisions.

## Phase 4E-B+C closure and Phase 4E-D qualification

The 2026-12-14 Linux qualification anchored on Phase 4E-B+C checkpoint `53c3fd2d` (`0` new external crates; `327` external `Cargo.lock` pins preserved; `334` total packages including the 7th optional crate `lutara-editor`; `Cargo.lock` SHA-256 `23bf0ba3f5587611fa2493fba100a5e69d2b40ef62645623617d978c93bb873d`; `#![forbid(unsafe_code)]`; `0` warnings). Full local evidence and the Rune `dev` (`68f5f02a40b2e93891c65288be911f7031a1f7f5`) read-only audit live in gitignored `research/reports/phase-4e-d-qualification.md`.

- **Phase 4E-B closure (Linux technical & efficiency PASS; visual acceptance pending):** The original `103.7 ms` vs `0.334 ms` trial used unequal envelopes. Its speedup claim is withdrawn. See [the corrected comparison](#final-phase-4e-refinement). Added `Chart::{region, annotate_x, threshold_y, tooltip, bars_rounded, histogram_bins}`, 8-point `Handles` + rotate/pivot, `Ui::attach_drawing` + `AccessKitBridge` `AkRole::GraphicsObject` action routing, and deterministic `1.25x`/`1.5x` HiDPI verification.
- **Phase 4E-C closure (Linux technical & efficiency PASS; decoder adoption & visual acceptance pending):** Added 5-zone `DockZone` / `FloatingPanel` / `WorkspaceLayout` focus & cross-window moves, live Xvfb-verified shared-device Vulkan multi-window `run_gpu_windows` (`created_shared_device=true` + `reused_device=true`, `1` pipeline, `0` post-settle idle redraws), multi-viewport 3D (`<= 4` viewports within `40 MiB` logical budget) with `LineList` wireframe, `selected_triangle` highlight, 2D axis gizmo, and 64-tri chunked AABB picking (`130,050` triangles picked in `170` to `221 us`), `ExternalSurface` zero-copy Vulkan texture composition + honest CPU RGBA fallback, and `SurfaceCapabilities`/`ColorSpace` reporting. Read-only decoder audit keeps `png 0.18.1`, `zune-jpeg 0.5.15`, and `image-webp 0.2.4/0.2.5` approval-gated and rejects MPL-2.0 `resvg` for Lutara core.
- **Visual craft & Phase 4E-D editor toolkit (Linux technical & efficiency PASS; visual acceptance pending):** Upgraded default UI and theming (`Theme::{studio, studio_light, obsidian, slate, comfortable}`, 26 geometric icons, auto-width `Badge`, `Button::{align, icon, material}` with top sheen, 1px splitter hairlines, recessed inputs with prefix/suffix/error/read-only, named `Spring` presets, `lutara::prelude`, bounded `CustomMaterial` WGSL shaders with dynamic 512 B offsets and CPU fallback). Extracted optional `crates/lutara-editor` (`editor` feature = `2` external crates, `0.93 s` warm incremental edit check, `editor_toolkit` stripped `0.65 MiB`) delivering `TimelineState` + cubic Bézier curves, `NodeGraphState`, `PropertyInspector`, `SceneHierarchy`, `CommandRegistry` + `HistoryTransaction`, `GizmoState` + `Input::Pen`, `ThumbnailCache`, and `LinkedSession`.
- **Verification matrix & parity:** Passed `115` logic, `8` editor, `13` core+3D, `167` CPU+visualization (Phase 2A counter goldens 100% byte-identical), `11` std GPU + `9/9` explicit Vulkan offscreen suites + `3/3` `lutara-render-gpu` each on Intel UHD 630 and Lavapipe, `3/3` accessibility, live Xvfb X11 clipboard (`12.46 s`), `60.0 s` `0/0/0` Xvfb CPU quiet idle, and `20.0 s` Xvfb shared-GPU multi-window (`29` example targets; stripped `cpu_counter` `3.76 MiB`, `native_counter` `10.52 MiB`). Across `18` native `1280x800` captures, `17/18` achieved `<= 3` RGB Intel vs Lavapipe (`15-viewport-3d` 1px `LineList` rasterizer tie-break delta `182`) and `14/14` pure 2D scenes achieved `<= 3` RGB CPU vs Intel (with explicit CPU fallbacks on `05`, `15`, `17`, `18`). All `16/16` historical + `166`-file `4E-D` `SHA256SUMS` manifests verified PASS (`38.54 GiB` of `50 GiB` scoped storage).

## Phase 4D.0 · Unrestricted Customization

Anchored on Final Phase 4E Refinement checkpoint `61877a0253f076e31b03d4e5adc3d7cfa17ebea6` (on top of `9e7798f39a39cd17f7b99c198982e424a2f316e5`), Phase 4D.0 completed the 20-capability customization audit, targeted read-only reference audits (Rune `e1d68b5b` pinned / `ae4d6ab2` `dev`, GPUI `29358526`, Makepad `15cf31c3`, Slint `493992de`), bounded public API implementation (`0` new external crates, `Cargo.lock` SHA-256 `23bf0ba3f5587611fa2493fba100a5e69d2b40ef62645623617d978c93bb873d` unchanged, `327` registry pins / `334` packages, `#![forbid(unsafe_code)]`, `0` warnings across `--workspace --all-features --all-targets`), and Linux offscreen + Xvfb qualification. Local report and raw evidence live in gitignored `research/reports/phase-4d0-unrestricted-customization.md` and `research/reports/phase-4d0-evidence/`.

- **Public API & no-fork extensibility:** Added `Custom`/`CustomPaint`, `Role::Custom`, `Stack`, `CustomLayout`, pure-Rust zero-dep `VectorIcon`/`from_svg_path`/`IconProvider`/`IconRegistry` (`64`-entry / `128 KiB` bounded raster cache), multi-font `TextStyle`/`TextEngine::load_font`, per-state `ButtonStyle`, `ScrollbarStyle`, `CursorIcon`, `WindowDecorations`/`WindowChrome`/`WindowAction`/`ChromeCapabilities`, `run_window_with_chrome`/`run_cpu_window_with_chrome`, independent `LiquidGlass` optical controls (`specular`, `edge_absorption`, `rim_width`), `examples/custom_chrome.rs`, and public API-only integration tests `tests/unrestricted_customization.rs`. Fixed a pre-existing CPU rounded-corner `interior_skip` parity bug (`164 -> 2` RGB on `Material::gold().border(2.0)`).
- **10 independent visual identities (`1280x800`, public APIs only):** Rendered `01-flat-minimalist` through `10-custom-synth-rack` across CPU headless, Intel UHD 630 Vulkan, and Lavapipe Vulkan. All `10/10` scenes achieved `Intel vs Lavapipe <= 3` RGB (`1..=3`), `8/8` non-refractive scenes achieved `Intel vs CPU <= 3` RGB (`06: 83` and `08: 150` match documented non-refractive CPU fallback vs GPU Snell refraction), ordinary/custom-2D scenes (`01`–`04`, `10`) stayed on `1` draw / `0` FX textures, `08-clear-optical-glass` (5 panes) used `2,166,288 B` (`<= 16 MiB` cap, `fallback=0`), and repeat GPU uploads were `0 B`.
- **Regressions, binaries & Xvfb:** All `11/11` dependency profiles stayed identical (`2/2` logic & editor .. `204/211` all-features); all regression suites passed (`12` core, `104` ui, `9` editor, `4` root logic, `3` platform a11y, `24` CPU+viz, `11` CPU crate, `3` GPU crate, `14` GPU std, `10/10` Intel offscreen, `10/10` Lavapipe offscreen, byte-identical Phase 2A counter goldens); stripped release binaries moved `+0.91%` to `+2.97%` (`cpu_counter` `3,996,768 B`, `cpu_window_counter` `6,538,560 B`, `editor_toolkit` `703,992 B`, `native_counter` `11,139,008 B`, new `custom_chrome` `6,582,608 B`); live Xvfb `custom_chrome` logged honest `ChromeCapabilities` and `1` frame / `0` idle redraws over `2.5 s`; scoped development storage stood at `41.25 GiB` of `50 GiB`. The owner accepted the Phase 4D.0 visual direction as a development-preview baseline (`2026-12-14`; not production acceptance, alpha, or stable release); overall status remains **PARTIAL** pending physical Linux/Windows/macOS native chrome & GPU runs, accessibility/IME/font qualification, and approval-gated image/SVG decoders.

## Phase 7A.1 · Secure Public Developer Preview Preparation

Anchored on Phase 4D.0 checkpoint `4b2617503ee2c2c2a88f8c16fc441bae0ada460b` (`feat(ui): enable unrestricted customization and custom window chrome`), Phase 7A.1 prepared the `0.1.0-dev.2` development preview baseline for private review ahead of separate Phase 7A.2 (public visibility) and Phase 7A.3 (`crates.io` publication) owner approvals.

- **Security & license audit:** Scanned all tracked files, all Git commits and text blobs in history, PNG/WebP metadata, and Git config (`0` real secrets, `0` competitor code/assets; initial commit author metadata finding recorded honestly without rewriting history during 7A.1). Dual `LICENSE-MIT` and `LICENSE-APACHE` files are included in every workspace crate.
- **Cargo publication readiness (`0.1.0-dev.2`):** Verified all `7` crate names unregistered (`HTTP 404`) on `crates.io`, set `rust-version = "1.100.1"`, preserved all `327` external `Cargo.lock` pins byte-identical (`Cargo.lock` SHA-256 `b9a5a6f50575e2cff9df9d9d31719f0d33201550fe1f028cac59d906387ecd93`), and verified `cargo package --workspace --locked --offline` across all `7` crates (`431.5 KiB` compressed total; `lutara` `64.0 KiB`, excluding showcase images, examples, tests, fonts, and research archives).
- **Methodology reference:** See [performance methodology](performance-methodology.md) for five-way release discipline, OS memory/GPU counter separation, Session `0` vs Console Session `1+` + narrow temporary task rules, hardware attribution ladder (`b0`–`b13`), `P5-P0`..`P5-I` + `P5-R` (`P5-R1..P5-R9`), and provisional vs stretch targets.
- **Showcase, README, CI & external consumers:** Curated `12` pixel-identical lossless WebP captures (`docs/assets/showcase/*.webp`, `841.5 KiB` total, zero EXIF/XMP), updated `README.md` with compiled verified examples, added pinned-SHA least-privilege GitHub Actions workflows (`.github/workflows/{ci,gpu-qualification,release-crates}.yml`) + `tools/check-ci-isolation.py`, authored [docs/website-plan.md](website-plan.md), and passed `4` standalone external consumer builds outside the Lutara workspace (`2`/`103`/`140`/`144` external crates). Local report and sealed evidence live in gitignored `research/reports/phase-7a-developer-preview-readiness.md` and `research/reports/phase-7a-evidence/`.

## Phase 7A.2 + 7A.3 · Secure Public Developer Preview Release (`v0.1.0-dev.2`)

Completed the explicitly authorized public development preview release on `2026-12-14` (`ab3ddd0d26c71bf94c7fed74995c6b344ab44f95`; annotated tag `v0.1.0-dev.2` `814ab385`; GitHub prerelease `https://github.com/kaivyy/lutara/releases/tag/v0.1.0-dev.2`):

- **Controlled metadata remediation & independent security audit:** Completed controlled repository author metadata remediation across the initial `12` commits with `12/12` bit-identical source trees and cleanly remapped `v0.1.0-dev.1`. Independent `gitleaks v8.30.1` (`0` leaks across all 7 `.crate` packages; `1` verified SHA-256 false positive on `lock_api` in `research/provenance/license-provenance.tsv:64`) and redacted Python scanning confirmed `0` real secrets and `0` machine-path or metadata leaks.
- **Public visibility, CI & hardening:** Fast-forwarded `main` and `dev` to `ab3ddd0d26c71bf94c7fed74995c6b344ab44f95` (private CI `run 49315939510`: `5/5` Linux + Windows checks green; `macos-latest` hit GitHub-hosted arm64 runner capacity outage after passing on the identical Rust source tree in `49311033007`; subsequent post-release `main` CI `run 49457672567` passed `6/6` jobs including `macos-latest` portable compile check, which does not qualify native Metal), opened `kaivyy/lutara` to public visibility, enabled free security hardening (secret scanning, push protection, Dependabot vulnerability alerts, Private Vulnerability Reporting, `main` branch protection), and verified unauthenticated public access plus `12/12` showcase WebP URLs (`HTTP 200`).
- **Live `crates.io` (`7/7`), `docs.rs` (`7/7`) & fresh registry consumer verification (`4/4`):** Published all `7` workspace crates at `0.1.0-dev.2` (`442,723 B` / `432.3 KiB` total compressed, owner `kaivyy`, `yanked: false`, `Cargo.lock` external `327` pins unchanged), verified `7/7` crates built live on `docs.rs`, and passed `4/4` standalone public `crates.io` consumer apps outside the workspace (`lutara = "=0.1.0-dev.2"`, exact published SHA-256 checksum matches; `2`/`110`/`146`/`150` unlocked external crates; peak scoped storage `48.861 GiB` of `50 GiB` ceiling). Local Bahasa Indonesia report and sealed evidence live in gitignored `research/reports/phase-7a2-7a3-public-release.md` and `research/reports/phase-7a2-evidence/`.

## Post-Release Qualification (15b)

- **OIDC trusted publishing & latest CI:** Integrated official `crates.io` OIDC trusted publishing into `.github/workflows/release-crates.yml` via PR `#1` (`57ab8b5f`), verified live OIDC `mode=dry-run` (`run 49458150823`) and `mode=auth-check` (`run 49458407105`), and completed live `7/7` per-crate OIDC upload on **`0.1.0-dev.4`** (`run 49884123327`, tag `v0.1.0-dev.4` at `73168d9c`, superseding aborted `0.1.0-dev.3` after fixing `lutara-render-gpu`'s 5-keyword limit). **`0.1.0-dev.5`** published seven packages in run `50085157986`, tagged at `bfa97e9`. Later development checkpoints remain unreleased.
- **Rune incremental research & privacy/storage audits:** Refreshed the read-only Rune reference checkout cleanly (`e1d68b5b -> b32a1b13b0af2e6d0c27d1c3670ecd2e84497b93`) and preserved `17` research areas plus Phase 5 experiments `P5-E1..P5-E3` in [ROADMAP.md](../ROADMAP.md) without assuming unverified performance gains or adopting upstream complexity blindly. Privacy and storage audits confirmed scoped storage remains well inside the `50 GiB` ceiling; residual privacy remediation remains open pending owner decision (detailed records remain private outside Git).
- **Controlled Experimental Windows, `P5-P0` Closure, `P5-A` & `P5-E2` Integration Baseline (`dev`, outside `0.1.0-dev.2`):** Combines experimental `platform/windows-native` (`329` external pins / `336` packages, `range-alloc 0.1.5`, `accesskit_windows 0.35.3`, scoped `BSL-1.0` `clipboard-win 5.5.0`+`error-code 3.4.0`), validated `m3_16k` GPU memory policy unified via `#[doc(hidden)] #[non_exhaustive]` `DevicePolicyInfo`/`AllocatorReportSummary`, hardened `P5-A` stdlib measurement tooling (`docs/benchmark-schema.md`, `tools/bench/*`, `5/5` tests), adopted `P5-E2` non-generic platform event-loop (`E2-A`) & cold paint arm (`E2-C`) outlining (`rel_native_gallery` `36.12 s -> 29.69–30.11 s`, downstream `native_gallery` example unit `-82.6%` `10.61 s -> 1.85–1.89 s`, `TextEngine::append_ui` `55,119 -> 48,236 B`, `cpu_window_counter` `-52,712 B`; `E2-B` reverted; `E2-D` diagnostics recorded), post-`P5-E2` **18-criteria `P5-F` crate reevaluation** (retaining 7 crates while preserving the **`~12–15 s`** incremental UI-edit split trigger without speculative splits/merges), DX12 7-round paired (`0.00 MiB` GPU shared on drop, bimodal `144 vs 223 MiB` traced to async Intel DX12/FXC GC timing) & `1/10/25/50` reopen sweeps (`0` Lutara leaks, flat `71.04 -> 73.99 MiB` settle plateau), `C6` packaging hygiene (`homepage = "https://lutara.kaivylabs.com"`, `BSL-1.0-LICENSE`/`THIRD_PARTY_NOTICES.md` bundled in `lutara` & `lutara-platform`, `0` manifest warnings via `tools/verify-packages.py`), Linux regressions (`52/52`, `194/194 <= 3` RGB Intel vs Lavapipe, Phase 2A golden `<= 1` RGB), and Windows Session `0` regressions (`22/22`, `89` DX12 PPMs, Phase 2A golden `<= 1` RGB, `0` leaked tasks/procs). Historical fair Rune comparator **`G6`** is explicitly reconciled as **`BLOCKED / NOT RUN`** (`hello-floor` fell back to CPU under Session `0` `0x80070005`), and Console Session `1+` (`C8`) stays **`BLOCKED`** (`sidMatch == false`). Continuous security hardening (`cargo-audit`, `cargo-deny`, `gitleaks`, `tests/security_adversarial.rs`, Dependabot) is documented in [security architecture](security.md).
- **Crate boundary policy, Phase 7A.4 & historical note:** The current `7`-crate workspace continues to be evaluated in Phase 5 (`P5-F`) across all **18 measured criteria** (with the `~12–15 s` incremental UI-edit trigger) and no predetermined target count. Standalone historical reports `00..14`, `16`, `17`, and `phase-1-*` (`15-benchmark-plan.md` intact) plus nine standalone `phase-2e..3g` evidence directories are absent locally and recorded without fabrication. Meanwhile, **Phase 7A.4** (independent static website `kaivyy/lutara-web`, `https://lutara.kaivylabs.com`, initial hosting provider **Vercel**) was deployed per owner confirmation outside the Rust workspace, with governance and documentation sync open.

## Open Gates

The GitHub Foundation Checkpoint (`v0.1.0-dev.1`) concludes internal Linux foundation work, followed on scoped Linux profiles by completed **Phase 4A** (pinned Rune audit), **Phase 4B** (ordered backdrop effects), **Phase 4B.1** (workspace migration), **Phase 4C** (local accents and motion), **Phase 4C.1** / **4C.2** (design system refinement), **Phase 4E-A** (`DataGrid`, `HexView`, `SurfaceStyle`), **Phase 4E-B+C closure**, **Phase 4E-D** (7th crate `lutara-editor`, Rune re-audit, `CustomMaterial`, and `18` visual fixtures), **Final 4E refinement** (`61877a02`), and **Phase 4D.0** (Unrestricted Customization, `10` independent visual identities accepted strictly as a development-preview visual baseline, public API no-fork tests, and custom chrome). Postponed Phase 4D Gallery & Interactive Lab still requires separate authorization. Remaining release gates outside the current Linux test environment follow.

1. Physical Linux X11 (DRI3) and Wayland desktop presentation (including `WindowDecorations::Native` CSD behavior on compositors lacking server-side decorations such as GNOME), DPI scale changes, minimize/restore, live IBus/Fcitx5 IME delivery (including contextual `ImeText` queries), and live AT-SPI/Orca screen-reader testing (including `LiveRegion` / `Toast` announcements and runtime opt-out evaluation) ([five-target qualification handoff](platforms-and-features.md#five-target-native-qualification-handoff)).
2. Safe Wayland native clipboard design (replacing rejected `smithay-clipboard 0.7.3`) and `NotoSansHebrew`/`NotoSansSC` license notice reconciliation.
3. Windows x86_64 MSVC/DX12 profile integration & qualification: in **published `0.1.0-dev.2`**, Windows DX12/desktop profiles remain compile-guarded and pending approval (`2/46/111`); on the **unreleased `platform/windows-native` integration candidate** (`329` external pins including `range-alloc 0.1.5`, `accesskit_windows 0.35.3`, and limited `BSL-1.0` approval for `clipboard-win 5.5.0`/`error-code 3.4.0`), `rustc 1.100.1-x86_64-pc-windows-msvc`, `W3A 18/18`, **`10/10` physical Intel UHD 630 DX12 offscreen suites (`194` frames, `181/181` matched-font DX12/Vulkan `<= 1` RGB)**, `21/21` Linux regressions, and `10` release desktop binaries passed, leaving **Console Session `1+` interactive desktop execution** (DXGI swapchain/pacing, `PerMonitorV2` DPI, Narrator UIA, live Win32 clipboard, IME, DX12 post-idle text retention) and merge review open.
4. macOS `dispatch 0.2.0` MIT copyright/permission notice closure plus Apple Silicon/Intel Metal profile approval and native qualification (including device-loss and atomic-resize recovery).
5. Matched Taffy forced-rebuild profiling, sparse-edit optimization, `P5-E1..P5-E3` measurements, `P5-R` adaptive CPU/GPU renderer research (`R1.1..R1.11`), evidence-based crate boundary evaluation (`P5-F`, no fixed crate count), physical VRAM residency, and calibrated energy measurements (Phase 5).
6. Explicit owner visual acceptance for Phase 4C.2 and Phase 4E (`4E-A`–`Final 4E Refinement`) renders, plus verification of multi-cell 2D TSV paste (`DataGrid`) and custom RGBA bitmap cursors (`lutara-editor`).
7. Residual privacy remediation pending owner decision and `0.1.0-dev.5` live release dispatch (`push`/`PR`/tag `v0.1.0-dev.5`/OIDC upload after `0.1.0-dev.4` verified `7/7` OIDC).

## Phase 4F public preview and development qualification

The published `0.1.0-dev.4` release (`v0.1.0-dev.4`, `73168d9c`) remains immutable. `0.1.0-dev.5` expands the catalog to **161 terms** (**126** distinct components/APIs + **34** reusable recipes = **160** active, **1** deferred: `RichTextEditor`) with `SliderStyle`, `CircularSlider`, `47` analytic SDF icons, optical `LiquidGlass`/`LiquidMotion`, universal `Color`/`color!()` literals, and `9` declarative zero-dependency chart families. Use `schedule` for app-owned drafts and `report_queue` for revision-scoped actions. Numeric date fields require whole-date validation. Virtual records use caller keys. The [catalog](component-catalog.md) distinguishes existing, new, enhanced, composed and deferred items.

The dev.5 preview was published in OIDC run `50085157986`. Post-dev.5
qualification preserves the seven-crate graph and the lockfile. Development
calendar semantics include full date names, committed range selection, optional
inclusive limits, and in-month keyboard navigation. The release offscreen
harness checks mapping reuse with separate records for completed captures and
recovered capture errors. Its success describes the observed mappings and
does not establish an application-wide leak guarantee.

## Rune `6d6ee55d6` Deep Re-Audit & Phase 5 Backend Decision (`2026-12-22`)

A read-only forensic re-audit of upstream `anomalyco/rune` `dev` at `6d6ee55d6eedc36272bd55cc8e3f6239a7e9707c` (preserving pinned `e1d68b5b`, `b32a1b13`, and `79fceb49`; zero Rune builds; zero Lutara code, manifest, or `Cargo.lock` changes) documented Rune's full retirement of `vendor/`, `wgpu`/`naga`, `winit`, `accesskit`, `arboard`, `taffy`, `parley`/`harfrust`/`skrifa`, OS FFI, codecs, and crypto/TLS across `143` workspace members (`4.81M` LoC, `21,027` core `unsafe` sites in `crates/`). Evaluating all five backend strategies and all `18` `P5-F` crate criteria, Lutara locked **Strategy B** (`ADR-004` in [docs/architecture.md](architecture.md#architectural-decision-ledger)): keep stock `wgpu`/`naga`, `winit`, `taffy`, `tiny-skia`, `cosmic-text`, `arboard`, `accesskit`, `#![forbid(unsafe_code)]`, the `7`-crate workspace, and `329` locked external pins while selectively adapting verified safe-Rust resource, rendering, layout, and build-hygiene techniques in Phase 5; defer optional direct native backends (`Strategy C`) strictly to `P5-R4..R6`/`P5-R9`; and reject full first-party GPU HAL, WGSL compiler, windowing/OS FFI, layout, text, codec, and crypto/TLS rewrites (`Strategies D & E`). Subsequent Strategy B landing (`ecacdc3`) and pre-dev.6 compatibility hardening (`97dd92c`..`881985c`) verified `EXP-1..5` stress/17-hazard parity, `45`-manifest parallel capture isolation (`584` files), offline `--verify-extract` 7-crate packaging (`642,945 B`), Linux+Windows CI (`51102650706` 6/6 `success`, `macos-latest` `cancelled`), Security (`51102651014` 4/4 `success`), and the isolated `kiviTuner` pre-release pilot (`e361a5a` on `migration/lutara`). Public `0.1.0-dev.5` packages, `EXP-6` = `BLOCKED`, and website metadata remain unchanged; local reports live outside Git under `research/reports/`.
