# Lutara Foundation Qualification Summary (Phases 0 through 3J)

This portable summary preserves the verified architecture decisions, milestone evidence, dependency provenance, and remaining gates from Phases 0 through 3J Final Integration as of the GitHub Foundation Checkpoint (`v0.1.0-dev.1`). Local raw capture directories, host-specific logs, and read-only reference checkouts stay excluded from Git so distributed source remains compact and free of machine-specific paths.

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

## Open Gates

The GitHub Foundation Checkpoint (`v0.1.0-dev.1`) concludes internal Linux foundation work, and **Phase 4A** (targeted read-only source audit of pinned Rune at `e1d68b5b3cc52b1a8ad1bbb4c1a4ecc14d9084d0`, local report in gitignored `research/reports/phase-4a-rune-fx-audit.md`) is complete. **Phase 4B** implemented ordered multipass compositing, cropped dual-filter backdrop blur, frosted/thin liquid glass, and multi-stop gradients, and **Phase 4B.1** hardened `CpuSurface::scratch` auto-trim/4x shrink hysteresis and WGSL `ramp` zero-extent guards while migrating the monolithic crate into six acyclic `#![forbid(unsafe_code)]` workspace crates (`lutara` root facade + `crates/lutara-{core,ui,render-cpu,render-gpu,platform}`) with `0` new external dependencies (`327` external `Cargo.lock` pins unchanged), `0` warnings across all `11` feature checks and `12` per-crate checks, full CPU/Intel/Lavapipe/Xvfb parity (`83` logic, `106` CPU, `100 + 4` GPU offscreen, `60.06 s` quiet idle `0/0/0`), `-18.4%` clean logic builds, `-45.4%` CPU and `-41.3%` GPU sparse renderer rebuilds, and `< 6 KiB` stripped binary size delta ([architecture overview](architecture.md#crate-boundaries)). Remaining release gates outside the current Linux test environment follow.

1. Physical Linux X11 (DRI3) and Wayland desktop presentation, DPI scale changes, minimize/restore, live IBus/Fcitx5 IME delivery, and live AT-SPI/Orca screen-reader testing ([five-target qualification handoff](platforms-and-features.md#five-target-native-qualification-handoff)).
2. Safe Wayland native clipboard design (replacing rejected `smithay-clipboard 0.7.3`) and `NotoSansHebrew`/`NotoSansSC` license notice reconciliation.
3. Windows x86_64 MSVC/DX12 profile approvals (`desktop-gpu`, `desktop-cpu`, `arboard`/`accesskit_windows`) and native qualification.
4. macOS `dispatch 0.2.0` MIT copyright/permission notice closure plus Apple Silicon/Intel Metal profile approval and native qualification.
5. Matched Taffy forced-rebuild profiling, sparse-edit optimization, physical VRAM residency, and calibrated energy measurements (Phase 5).
