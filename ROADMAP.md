# Lutara roadmap

## Current priority for Phase 4F

Targeted P5-B/E3, P5-C/E1 and renderer experiments may proceed while owner review and physical 4F gates remain open. The local flat-column fast path covers a narrow subset. General sparse layout, damage tracking and physical qualification remain open. See [measurement limits](docs/performance-methodology.md#layout-and-capture-measurements-after-8cbfaf3).

The live preview is `0.1.0-dev.5` (`v0.1.0-dev.5`, `bfa97e9`, seven published packages). The dev.4 recovery and the partial dev.3 publication remain historical checkpoints. **Phase 4F · Comprehensive Component Expansion, Modular Architecture & Premium Design Excellence** remains in qualification on `dev` after the December 19 offscreen shader checks. Review the outstanding interaction, visual and platform gates before closing 4F. Resume the full Phase 5 plan after the remaining 4F gates. Phase 4D (Component and FX Galleries and Interactive Lab) follows Phase 5, followed by Phase 6 independent `kiviTuner` adoption and Phase 7 production qualification and releases. Security maintenance and authorized platform checks continue throughout. The historical milestone IDs remain stable. Nested menu branches, calendar browse proposals, and deterministic routing for opt-in file drop are implemented in the development checkout. Bounded attributed text is implemented locally. Live accessibility, physical file drop and owner visual review remain open.

Use the [catalog](docs/component-catalog.md) and [API guide](docs/api-design-guidelines.md)
to qualify real compositions. Require separate technical, owner visual, native,
performance and release evidence. Keep P5-P0, P5-A through I, E1–E3 and R1–R9
including all subcriteria. Start measurement with the schedule, report queue,
visible checklist, diff and OHLC workloads alongside the original counter.
Recheck layout, cache release, input latency and partial redraw before changing
renderers or splitting crates. No new dependency, package or release follows
automatically from a component decision.

[AGENTS.md](AGENTS.md) governs scope and engineering constraints. [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md) records decisions, [CHECKLIST.md](CHECKLIST.md) records verified progress, and the [qualification summary](docs/foundation-summary.md#phase-0-research-synthesis) summarizes the reference evidence (full local audits live outside Git in `research/reports/`). The [sixteen permanent product principles](AGENTS.md#permanent-product-principles) (including unrestricted customization and no-fork visual freedom), canonical identity **`LUTARA — Native performance. Limitless design.`**, and [six independent qualification dimensions](AGENTS.md#six-independent-qualification-dimensions) apply across phase gates. Use the checklist to track verified status.

Lutara is an independently implemented, general-purpose native Rust GUI framework and rendering engine targeting MIT OR Apache-2.0. It pairs React-like component composition and Tailwind-like styling ergonomics with shadcn-like visual quality. The architecture prioritizes fast compilation, small binaries, and low CPU, RAM, VRAM, and power use. Develop Linux headless-first and support native Linux, Windows, and macOS desktops. Keep the UI independent of graphics APIs through a small shared 2D scene. The approved Linux GPU profile uses wgpu, paired with separate CPU headless rendering (`cpu-headless`), optional Linux native CPU window presentation (`desktop-cpu`), and optional 3D in Phase 4. kiviTuner remains an independent first consumer.

## Phase 0 · Research and source code audits

Phase 0 is complete. The synthesis records measurement gaps and unresolved provenance questions for later validation. [Phase 0 synthesis](docs/foundation-summary.md#phase-0-research-synthesis)

| Gate | Definition |
| --- | --- |
| Objectives | Ground design decisions in source evidence and record provenance. |
| Scope | Read-only inventory and targeted audits of Slint, Makepad, wxDragon, Rune, and GPUI, including cross-framework license review. |
| Deliverables | Research index, pinned source audits, and a synthesis of lessons, license constraints, and benchmark questions. |
| Dependencies | Local reference checkouts and the engineering constitution. |
| Acceptance criteria | Findings cite revisions, files, and symbols or ranges. Evidence classifications and unresolved questions are explicit. |
| Non-goals | Product implementation, dependency adoption, and performance conclusions from static inspection. |
| Completion criteria | All five audits and the cross-framework synthesis are verified and linked from the index. |

## Phase 1 · Targeted validation and architecture decisions

Use the pinned source audits and synthesis as primary evidence. The Slint and Makepad records qualify specific instrumentation and staging steps. Optional `W0–W7` comparators remain available for evidence-driven experiments (`P5-H`) rather than mandatory upfront runs. Executing the full comparison matrix is outside the Phase 1 gate. The user approved the single-crate architecture and Linux CPU-headless dependency profile on 2026-12-12. The user subsequently approved the verified Linux desktop GPU profile. Windows and macOS adoption remain separately gated. The release-applicable notice for `dispatch 0.2.0` is still required before approval or implementation of the affected macOS desktop profile. Focus new performance evidence on Lutara as its slices become available. Preserve independent builds, validated evidence and the artifact-only cleanup approval gate. [Benchmark protocol](docs/foundation-summary.md#phase-1-targeted-validation)

| Gate | Definition |
| --- | --- |
| Objectives | Resolve the essential technical decisions and specify the smallest viable foundation. |
| Scope | Review UI-to-renderer boundaries, native and display-free CPU paths, minimal target-specific GPU profiles, platform integration, recovery, and resource ownership. Resolve exact selected dependency graphs and provenance. Use a bounded probe only for material compatibility questions the existing evidence and targeted source/graph review cannot settle. |
| Deliverables | Foundation specification, evidence-backed architecture and dependency decisions, open validation ledger, and a preserved benchmark protocol and pilot record. Identify measurements and proposed resource budgets to establish against Lutara workloads in later phases. |
| Dependencies | Phase 0 audits, synthesis and license review. |
| Acceptance criteria | The specification defines the first working UI and separates CPU pixels, GPU rendering and desktop validation. Decisions cite evidence, state unknown costs and maintenance trade-offs, verify selected input provenance, and resolve essential blockers. Any experimental results state environment, features and scope. |
| Non-goals | Exhaustive comparator execution, optimization ahead of evidence, production implementation, and adopting unapproved dependencies. |
| Completion criteria | Essential decisions and selected inputs are verified and explicitly approved by the user. Remaining validation has a phase and acceptance criteria. Phase 2 work can start per approved profile. Phase 1 as a whole remains open until the desktop decisions and licensing gates close. |

## Phase 2 · Foundation and rendering

**Phase 2A** covers the approved Linux CPU-headless slice, including a scripted counter, ordered 2D scene, pinned-font text and reproducible before/after PPM screenshots. **Phase 2B** presents the same scene in one Linux native window with the approved Vulkan profile. Functional presentation, interaction, resize and idle checks passed with Lavapipe on Xvfb. A physical GPU desktop run remains a separate validation lane. [Phase 2 summary](docs/foundation-summary.md#phase-2-foundation) **Phase 2C** hardens the approved foundation with bounded renderer-local reuse, logic-only inspection, recovery-policy tests and build-size baselines. Linux, Windows and macOS desktop validation remain required to complete Phase 2. [Architecture](docs/architecture.md)

**Phase 2D** completed host and storage inventory and prepared the physical Linux handoff. Physical qualification is pending a desktop session with access to a compatible Vulkan GPU. [Physical qualification handoff](docs/platforms-and-features.md#five-target-native-qualification-handoff)

**Phase 2E** verified windowless Vulkan readback on Lavapipe and preserved the CPU goldens. Hardware Linux X11 and Wayland presentation, monitor DPI and lifecycle, input delivery and real surface and device recovery remain open. Native CPU presentation needed `softbuffer` review (resolved on Linux via `desktop-cpu`). Windows DX12 and macOS Metal need separate approval and qualification, with `dispatch 0.2.0` notice closure first on macOS. Scoped Phase 3 approvals permitted bounded component work while hardware qualification is pending.

**Phase 2F** verified offscreen Vulkan pixels on a physical Intel UHD Graphics 630 through Linux render-node passthrough. Native hardware presentation remains open because Xvfb lacks DRI3. [Phase 2 summary](docs/foundation-summary.md#phase-2-foundation)

| Gate | Definition |
| --- | --- |
| Objectives | Validate a minimal native rendering foundation and an independent frontend/backend boundary. |
| Scope | Build the smallest working vertical slice from Rust UI through the minimal 2D scene to the approved initial GPU path and CPU software fallback. Keep event-driven redraw, the platform/window boundary, and Linux headless support in the slice. Keep the CPU-only build free of GPU dependencies where practical. Implement essential resource reuse for the approved slice. |
| Deliverables | Minimal Rust prototype, GPU and CPU render paths, deterministic scene tests, and desktop smoke-test results. |
| Dependencies | Phase 1 architecture, dependency evaluation, and foundation specification. |
| Acceptance criteria | The same representative scene renders on both paths. Linux headless tests exercise the CPU fallback. Native window and input smoke tests cover all three desktop targets. An idle scene avoids continuous redraws. |
| Non-goals | Full widget library, interactive 3D, premature multi-backend infrastructure, and additional native GPU backends. |
| Completion criteria | Prototype and smoke-test evidence verify the rendering and platform boundaries. Confirmed gaps are reflected in the specification before building on it. |

## Phase 3 · UI engine and modern components

**Phase 3A** delivered typed light and dark themes, styled Button and Label, semantic inspection and an interactive headless gallery. The gallery passed CPU headless, Intel hardware offscreen Vulkan and Lavapipe comparisons. The approved parallel scope leaves all Phase 2 exit criteria open where unverified. [Phase 3 summary](docs/foundation-summary.md#phase-3-components)

**Phase 3B** added Checkbox with application-owned state, typed change handling, semantic checked state, and shared logic-only and rendering tests. The expanded gallery was verified on CPU headless, Intel hardware offscreen Vulkan and Lavapipe.

**Phase 3C** delivered the modular UI core and constrained Row and Column composition. The same resolved layout supplies rendering, input and semantic inspection. Apply the [architecture and documentation standards](AGENTS.md#architecture-and-code-quality) in each subsequent milestone. [Architecture overview](docs/architecture.md)

**Phase 3D** verified the labelled single-line TextInput, app-owned edits and static clipped caret in the Preferences form.

**Phase 3E** verified keyed Radio Group and Switch through shared dispatch, semantics, and CPU and Vulkan capture.

**Phase 3F** verified the horizontal Slider, labelled value readout, continuous dispatch and keyboard adjustment in the same profiles. [Phase 3F interaction](docs/foundation-summary.md#phase-3f-interaction)

| Gate | Definition |
| --- | --- |
| Objectives | Make application UI composable, accessible, and testable. |
| Scope | Rust component composition, reactive state, layout and invalidation, input and focus, text and accessibility, utility-style styling, and a focused component set. Keep ordinary widgets and public UI types independent of renderer-specific GPU resources. Add font, text, layout or widget caching only for demonstrated needs. |
| Deliverables | UI engine, styled reference components, and deterministic tests for interaction, text, layout, and semantics. |
| Dependencies | Phase 2 scene, input, windowing, and headless test foundation. |
| Acceptance criteria | Representative components compose through public Rust APIs. State and style changes invalidate affected output. Keyboard navigation, focus, text behavior, and accessible semantics pass targeted tests. Reference screens demonstrate the visual target. |
| Non-goals | Custom UI language or compiler, exhaustive widget catalog, and foreign bindings. |
| Completion criteria | Reference screens and behavior tests verify the component model and styling API used by Phase 4. |

### Phase 3 batches

The approved order groups the remaining work into three tasks with internal acceptance checkpoints. Full Phase 3 remains open. New dependencies and platform profiles retain separate approval gates. Apply the [permanent review](AGENTS.md#permanent-anti-slop-review) and resource preflight at each applicable checkpoint.

1. **Phase 3G · Batch 1 · Low complexity · Complete within scope.** Card, Badge and Separator compose with Row and Column. Avatar, geometric Icon and bounded caller-supplied RGBA Image share the scene. Progress Bar, Skeleton and static LoadingIndicator use explicit invalidation. [Visual summary](docs/foundation-summary.md#phase-3g-visual-components)
2. **Phase 3H · Batch 2 · High complexity · Internal slices qualified, native/gated items partial.** [Verified slices and remaining gates](docs/foundation-summary.md#phase-3h-layout-and-advanced-ui) cover all internal checkpoints A through E across logic (`73`), CPU (`88`, 9 examples), Intel UHD 630 (`87`), and Lavapipe (`87`) with 53 gallery frames per renderer and zero dependency additions (`2/47/140` active external packages; `unicode-segmentation 1.14.0`, private low-level `taffy 0.15.1` with `std` and `flexbox`). Qualified internal capabilities include nested intrinsic/flex/shrink/wrap layout and composite runtime identity, fixed-extent `List`/`Table` O(1) keyboard navigation, automatic focus reveal, roving Tab and pinned header/cell semantics, wrapped caret affinity, ligatures, RTL run alignment, multiline `TextArea` scrolling, `Input::PreeditRange` and `Ui::ime_cursor_area()`, stacked nested overlays, oversized scrollable menus, lazy rich `Overlay::content`, demand-driven `Ui::export_hierarchy()`, `Action::{PageUp, PageDown, Dismiss}`, password redaction, and `winit` IME/shortcut hardening. Separately gated native desktop/clipboard/AccessKit/AT/non-Latin-font qualification items remain open ([open gates](docs/foundation-summary.md#open-gates)). The user approved parallel 3I entry only. Retain these obligations before Phase 3 exit.
3. **Phase 3I · Batch 3 · Medium complexity · Internal scope qualified.** [Results and remaining limits](docs/foundation-summary.md#phase-3i-shell-and-motion) cover shell composition, Tabs, Sidebar, Toolbar, Menu Bar, Breadcrumb, Status Bar, Collapsible, Accordion, dismissible Toast, themed builders, Spinner, tooltip timing, reduced motion, basic FX, beginner examples and integrated gallery. Recheck architecture, resources, all component states, documentation and native delivery at full Phase 3 exit.
4. **Phase 3J · Consolidated foundation hardening, optional native services integration & exit gate · Internal Linux foundation complete; physical desktop & non-Linux platform gates open.** [Phase 3J summary](docs/foundation-summary.md#phase-3j-final-integration) · [Platforms and features](docs/platforms-and-features.md). Integrated approved optional Linux `native-clipboard` (`arboard =3.7.0`, `+1` crate vs GPU), `desktop-cpu` (`softbuffer =0.4.8`, `103` crates / `0` GPU, shared `winit` lifecycle & `CpuSurface`, 60.06s `0/0/0` Xvfb quiet idle), strictly opt-in `accessibility` (`accesskit =0.25.2` + `accesskit_unix =0.24.2`, `+63` crates / `11` macros, lazy `update_if_active`, 1M-row bounds), and pinned external `NotoSansArabic` v2.012 OFL-1.1 fixture (`research/fixtures/arabic-font/`, CPU/Intel/Lavapipe deltas `1–2 <= 3`). Baseline graphs stay `2/47/140` (`80` logic, `99` CPU, `99` Intel UHD 630, `99` Lavapipe tests; `63` gallery + `2` Arabic + `2` counter frames; `0` warnings across all `11` verified profiles). Physical Linux X11 DRI3/Wayland/IME/AT-SPI Orca, Windows DX12 approval & host, and macOS `dispatch 0.2.0` notice & Metal host remain open gates.
5. **GitHub Foundation Checkpoint · `v0.1.0-dev.1` · Private baseline complete.** Set initial SemVer development version `0.1.0-dev.1`, dual license notices (`MIT OR Apache-2.0`), `THIRD_PARTY_NOTICES.md`, sanitized project documentation (`README.md`, `docs/*`, `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`), portable provenance ledgers (`research/provenance/`), curated showcase PNGs (`docs/assets/`), private repository visibility on `kaivyy/lutara`, `main` baseline + annotated tag `v0.1.0-dev.1` + active `dev` branch for separately authorized Phase 4A.

### Visual effects staging

| Status and phase | Planned coverage |
| --- | --- |
| Phase 3I, internal qualification passed | Two-stop axis-linear and radial gradients, distance-based shadows, elevation, button fill transitions, app-controlled reduced motion, active-only Spinner and fill opacity in the existing ordered compositor. |
| Phase 4 or separately approved future work | Advanced clipping and masking, more complex opacity and compositing, foreground and Gaussian blur, and additional translucent materials. Phase 4B covers in-window backdrop filtering. |
| Phase 5 | Measure visual correctness, passes and uploads, latency, compilation, artifact size, CPU/RAM, GPU/VRAM and energy. Optimize demonstrated bottlenecks and validate idle behavior and the CPU capability limits or fallback. |
| Future, separately approved per platform | Optional native materials such as Acrylic and Mica. |

Keep the Phase 3G image limits of 512 × 512 and 2 MiB per scene until separately reviewed. The 3I review retained geometric icons. Expanded icons and SVG need separate scope, parser and raster budgets and license review. Phase 4 or a separately approved renderer checkpoint should review PNG, JPEG and WebP decoding, resizing and fit, higher-resolution assets and general vector support. Require dependency, licensing and bounded allocation evidence before adoption.

Existing rounded fills, clipped source-over and small mask coverage support current components. The planned effects require their own approval and evidence. Apply the [visual effects policy](AGENTS.md#visual-effects-policy) for scheduling and resource use.

### Demos and showcases

| Phase | Planned deliverable |
| --- | --- |
| 3I | [Integrated gallery](examples/native_gallery.rs) and deterministic component states cover responsive forms, dashboard, shell, navigation, basic motion and FX, with runnable beginner examples. Keep full gallery qualification at Phase 3 exit. |
| 4 | Lutara FX gallery for glass, liquid glass, electric and lighting demonstrations. Pair it with an advanced visualization gallery covering charts, waveforms, heatmaps, large data views and an optional interactive 3D viewport. |
| 4–5 | Lutara Lab for interactive effect parameters and a material and shader playground. Surface measured cache, upload, frame-time and allocation diagnostics. Phase 5 measures and optimizes the costs. |
| 7 | Final Lutara showreel with curated screenshots and videos, a README, documentation and website showcase, and beginner onboarding. Publication retains its separate approval. |

Keep runnable Rust in `examples/`, benchmark fixtures in their evidence lane,
and curated output in a separate showcase location when needed. Share runnable
examples across showcases. Keep research references, fixtures, Lab tooling and
demo media outside mandatory runtime dependencies and release package payloads.

## Phase 4 · Advanced visualization and 3D

### Rune FX source audit

**Phase 4A (opening gate, complete — research only):** Completed the targeted read-only source audit at pinned Rune revision `e1d68b5b3cc52b1a8ad1bbb4c1a4ecc14d9084d0` (`MIT`, `Copyright (c) 2026 Anomaly`; local audit report in gitignored `research/reports/phase-4a-rune-fx-audit.md` and task record in `research/reports/phase-4a-task-record.md`). Verified all target effect mechanisms (`rune-render` dual-filter backdrop blur & CPU parity, `rune-fx` thin-surface liquid glass / CPU-table electric borders / analytic glow & procedural fills, `rune-light` thick optical glass & 2D GI trade-offs, `rune-motion` analytic springs & `Gate::QuietTimer` idle scheduling, and `examples/lab` / `examples/showreel` isolation), shader/asset/binary provenance, and intermediate texture memory bounds. Existing Lutara dependencies (`wgpu =31.0.1`, `tiny-skia =0.12.0`, `cosmic-text =0.19.0`, `taffy =0.15.1`) require **zero new crates** for Phases 4B–4D; generic render graphs, precompiled `.metallib`/`.dxbc` blobs, `wgpu`/`naga` forks, Eulerian fluid fire sim, and 14-texture 2D GI are rejected/deferred from core UI. Subsequent approvals cover 4B, 4B.1 and 4C.

### Phase 4 consolidated milestones

Execution sequence following completed Phase 4A, preserving every premium FX, showcase, data visualization, asset, and optional 3D requirement:

1. **Phase 4B · Ordered multipass compositing (Linux scope qualified).** [Surface effects](docs/architecture.md#ordered-backdrop-effects) preserve the one-pass ordinary path, use cropped dual filtering with strip capture, and add frosted cards, thin liquid glass, CPU fallback and multi-stop linear/radial/conic ramps. Keep the 16 MiB GPU and 4 MiB CPU scratch limits and all original profile gates.
2. **Phase 4B.1 · Foundation closure, modular workspace migration & hardening (Linux scope qualified).** Close the glass-free `CpuSurface::scratch` trim/release and `quad.wgsl` zero-extent gradient guard, and establish the acyclic 6-crate Cargo workspace (`lutara`, `lutara-core`, `lutara-ui`, `lutara-render-cpu`, `lutara-render-gpu`, `lutara-platform`) with zero new external dependencies and verified per-profile isolation.
3. **Phase 4C · Local light, materials and motion (qualified Linux scope).** [Local accents](docs/architecture.md#local-accents-and-motion) combine CPU-prepared electric borders and arcs, glow, neon, aura, directional rim and pointer lighting, mesh and grain with springs, pulse, zap and ripple. Preserve the targeted Rune trace, explicit reduced motion, visibility-gated clock, partial buffer writes and static idle requirements. Zero new dependencies.
4. **Phase 4C.1 · Premium visual excellence, universal customization, design system refinement & efficiency hardening (qualified Linux scope).** [Refined design system, HiDPI typography, and premium FX](docs/foundation-summary.md#phase-4c1-qualification): WCAG AA-verified light/dark 17-token `Palette`, progressive 3-level customization (`Theme`, `ButtonVariant`/`ButtonSize`/`ButtonStyle`, `CardStyle`, `BadgeVariant`, `examples/customize.rs`), polished default components, native physical-scale HiDPI glyph rasterization (`100%`–`200%` within `512` entries / `256 KiB`), C1 superellipse `LiquidGlass` + `FlutedGlass`, slope-corrected multi-strand/forked `Electric` (`calm`/`charged`/`storm`), smooth-interior `Glow`/`Light::rim` + 3-color cyclic `Glow::aura`, OKLab 2–6 point `Mesh` + TPDF grain, analytic procedural `Material` presets (`LiquidMetal`, `Iridescent`, `Plastic`), bounded `foreground_blur` reusing the `16 MiB` GPU pool & `4 MiB` CPU scratch, generalized spring control motion (`Switch`, `Slider`, `Card` lift, `Overlay` fade, `Easing`), zero-allocation `EffectDiagnostic` admission reporting, hoisted CPU FX optimizations, `31`-scene CPU/Intel/Lavapipe visual qualification, and verified `60.06 s` `0/0/0` Xvfb quiet runs with `0` new external crates (`327` `Cargo.lock` pins preserved).
5. **Phase 4C.2 · Visual fidelity, signature design and customization excellence (technical qualified, user visual acceptance pending).** Reconcile 4C.1 evidence and pinned Rune sources. Improve ordinary light and dark UI first, including type hierarchy, physical mask precision, spacing, navigation, dialogs, elevation and finite feedback. Refine bounded glass, ribs, metals, plasma, glow, lights, mesh and grain. Test customization across contrasting identities and inspect actual matched images. [Four gates](docs/foundation-summary.md#phase-4c2-qualification) include independent technical, efficiency and developer checks and pending user visual acceptance.
6. **Historical order before 4F (`4C.2 -> 4E-A -> 4E-B + 4E-C -> 4E-D -> refinement -> 4D.0 -> 7A.1–7A.3 (+ 15b) -> 7A.4 -> 4D -> 5 -> 7B -> Future Web -> 6 -> Future`):** The user explicitly postponed Phase 4D (Component Gallery, FX Gallery & Interactive Lab) until after Phase 4E so advanced visualization, workspace, and professional editor primitives arrive first without deleting Phase 4D, and introduced preparatory submilestone **Phase 4D.0 Unrestricted Customization** directly before `7A` and postponed `4D`.
7. **Phase 4E-A · Advanced Data Grid, Hex Editor, Universal Customization & Premium UI (Linux scope technical & efficiency qualified; user visual acceptance pending):** Universal `SurfaceStyle` and multi-surface accents (`Button`, `NavigationItem`, `TextInput`, `Card`, `DataGrid`, `HexView`) with automatic `TextEngine::append_ui_sync` budget sync; pull-based two-axis virtualized `DataGrid` (`100,000 x 128` logical cells, 4-quadrant frozen panes, sparse variable row heights, bounded selection/TSV clipboard, column resize/sort/filter proposals, single-session editing with stale `row_id`/`revision` cancellation); 64-bit pull-based `HexView` (`1 GiB` lazy source with `1` bounded read/frame, aligned Hex+ASCII panes, nibble-preserving & ASCII editing, read-only guard, bounded clipboard); demand-driven `GridSemantic`/`HexSemantic` + `Ui::perform` actions; beginner examples (`data_grid`, `hex_editor`); and `8` native-resolution `1280x800` captures (`0` new external crates, `0` warnings). [Phase 4E-A qualification](docs/foundation-summary.md#phase-4e-a-qualification)
8. **Phase 4E-B · Custom 2D Canvas, Charts, Heatmaps, Waveforms & Zoom/Pan (Linux technical & efficiency qualified; user visual acceptance & physical desktop gates open):** Closed integrated `RangeSummaryProvider` (original timing superseded by the equal-output check in the foundation summary), chart `region`/`annotate_x`/`threshold_y`/`tooltip`/`bars_rounded`/`histogram_bins`, `Drawing` attachment to `Ui::export_hierarchy()` and `AccessKitBridge` (`AkRole::GraphicsObject` + `SelectSubject`/`ActivateSubject`), 8-point transform `Handles` + rotation + pivot, fractional HiDPI (`1.25x`/`1.5x`), and bounded streaming waveforms without ECU business logic.
9. **Phase 4E-C · Docking, Multi-Window, Rich Assets & Optional Embedded 3D Foundation (Linux technical & efficiency qualified; decoder adoption, user visual acceptance & physical desktop gates open):** Closed 5-zone `DockZone`, `FloatingPanel`, `WorkspaceLayout` active panel focus & cross-window panel transfer, shared-device Linux Vulkan multi-window `run_gpu_windows` (live Xvfb Lavapipe verified `created_shared_device=true` + `reused_device=true`), multi-viewport 3D (`<= 4` viewports within `40 MiB` logical budget) with analytic wireframe overlay following the initial `LineList` implementation, `selected_triangle` highlight, projected 2D axis gizmo, and 64-tri chunked AABB picking (`130,050` tris, historical debug observation `170–221 us`), `ExternalSurface` zero-copy Vulkan texture interop + honest CPU fallback, `SurfaceCapabilities`/`ColorSpace` capability reporting, and separate read-only decoder audit (`png`, `zune-jpeg`, `image-webp` approval-gated; MPL-2.0 `resvg` rejected for core).
10. **Phase 4E-D · Professional Editor Toolkit & Visual Craft Enhancement (Linux technical & efficiency qualified; user visual acceptance & physical desktop gates open):** Completed read-only re-audit of latest `anomalyco/rune` `dev` (`68f5f02a40b2e93891c65288be911f7031a1f7f5`), upgraded design system (`Theme::{studio, studio_light, obsidian, slate, comfortable}`, 26 geometric icons, auto-width `Badge`, `Button::{align, icon, material}` with sheen/depth, 1px splitter hairline, recessed inputs with prefix/suffix/error, `Spring` named presets, `CustomMaterial` WGSL + CPU fallback), and introduced the 7th optional workspace crate `crates/lutara-editor` (`0` new external crates, `0.93 s` incremental edit isolation) covering multitrack `TimelineState` + cubic Bézier curves, `NodeGraphState`, `PropertyInspector`, `SceneHierarchy`, `CommandRegistry` + `HistoryTransaction`, `GizmoState` + `Input::Pen`, `ThumbnailCache`, and `LinkedSession`, qualified across `18` native `1280x800` captures (`0` new deps, `327` external `Cargo.lock` pins preserved). [Phase 4E-D summary](docs/foundation-summary.md#phase-4e-bc-closure-and-phase-4e-d-qualification)
    - **Final 4E refinement and acceptance** stays within the existing scope. Reconcile ordinary and optical styling, truthful fixtures, matched range and picking measurements, aggregate viewport budgets, analytic wire coverage, two-window refresh and [regressions](docs/foundation-summary.md#final-phase-4e-refinement). Local checkpoint `61877a02` preserves the reviewed refinement. Keep owner acceptance, platform obligations and gated decoders open.
11. **Phase 4D.0 · Unrestricted Customization (preparatory submilestone before Phase 4D; Linux technical, efficiency & no-fork extensibility qualified; visual direction accepted by owner as development-preview baseline; physical desktop, non-Linux chrome & decoder gates open):** Preserves refined defaults while allowing applications to replace component geometry, per-state styling, vector icons, typography, custom layouts, scrollbars, cursors, window decorations/actions, and independent optical parameters (`specular`, `edge_absorption`, `rim_width`) without forking Lutara (`0` new external crates, `#![forbid(unsafe_code)]`). Qualified with `Custom`/`CustomPaint`, `Stack`/`CustomLayout`, `VectorIcon` + `from_svg_path` + `IconProvider`/`IconRegistry` (`64`-entry / `128 KiB` bounded raster cache), multi-font `TextStyle`/`TextEngine::load_font`, `ButtonStyle` per-state overrides, `ScrollbarStyle`, `CursorIcon`, `WindowDecorations`/`WindowChrome`/`WindowAction`/`ChromeCapabilities`, `examples/custom_chrome.rs` (live Xvfb `1` frame / `0` idle redraws), public API-only integration tests (`tests/unrestricted_customization.rs`), and `10` independent `1280x800` visual identities (`10/10 <= 3` RGB Intel vs Lavapipe; `8/8` non-refractive CPU vs Intel `<= 3`; CPU rounded-corner parity fix). [Phase 4D.0 summary](docs/foundation-summary.md#phase-4d0--unrestricted-customization)
12. **Phase 4D · Component Gallery, FX Gallery & Interactive Lab (postponed until after Phase 4E and Phase 4D.0; separate approval required):** Zero new dependencies. Targeted Rune demo/Lab audit followed by one coherent example application in `examples/` showcasing all existing components (including Phase 4E data visualization and editor toolkit widgets and Phase 4D.0 unrestricted customization), every qualified premium effect, advanced material presets, real parameter controls, custom theme demonstration, Motion Lab, Canvas and visualization Lab, workspace and 3D showcases, CPU/GPU comparison, demand-driven non-redrawing telemetry, compiled Rust usage snippets, deterministic captures, and showreel preparation, kept strictly outside mandatory production runtime.

Use the pinned Rune demo, FX Gallery and Lab findings as design references for 4D. Keep parameter controls, presets, theme comparison, showcases and telemetry outside the runtime. Reuse runnable examples and keep publication assets separate.

#### Material and technical debt ledger (updated after 4C.1)

Distinguishes **Implemented & Qualified (Linux scope)**, **Partial**, **Deferred**, **Separately Gated**, and **Rejected**. Physical desktop and non-Linux qualification remain open gates.

| Capability / Material | Status after 4C.1 | Mechanism & Resource / CPU Policy |
| --- | --- | --- |
| Thin optical glass (`LiquidGlass`) | **Implemented & Qualified** (4B -> upgraded 4C.1) | Ordered backdrop capture (`<= 16 MiB` GPU pool); C1 superellipse Snell bevel, dispersion, magnification, dual specular + hairline rim. CPU renders honest non-refractive frosted bevel (`<= 4 MiB` scratch). |
| Advanced optical glass (`LiquidGlass` `clear`/`frosted`/`lens`) | **Implemented & Qualified** (4C.1, thin-surface scope) | Bounded single-pass thin-surface optics (`ior`, `magnification`, `rim_light`, `saturation`, `contrast`). Thick multi-bounce refractive slabs remain **Separately Gated**. |
| Fluted glass (`FlutedGlass` `reeded`/`fine`/`frosted`/`wide`) | **Implemented & Qualified** (4C.1) | Angled cylindrical rib refraction with C0 groove seams sharing the existing `16 MiB` GPU pool (`<= 3` RGB Intel/Lavapipe). CPU renders non-refractive ribbed sheen/attenuation fallback. |
| Electric single strand (`Electric::border`, `Electric::arc`) | **Implemented & Qualified** (4C -> upgraded 4C.1) | CPU periodic displacement + 3-pass halo curve + slope-corrected WGSL/CPU Lorentzian+Gaussian (`0` offscreen textures, comb artifacts eliminated). |
| Electric multi-strand (`strands(1..=3)`, `strand_gap`) | **Implemented & Qualified** (4C.1) | Bounded up to `3` parallel strands packed inside the existing `4 MiB` storage stream; exact CPU/GPU analytic parity (`<= 3` RGB). |
| Electric branches (`forks(0..=4)`, `fork_length`, `flicker`, `cool_color`) | **Implemented & Qualified** (4C.1) | Bounded up to `4` deterministic tapering 2-segment forks per border/arc (`calm`/`charged`/`storm` presets); exact CPU/GPU parity. |
| Static aura (`Glow::aura` speed `0`) | **Implemented & Qualified** (4C -> upgraded 4C.1) | Smooth-interior 2- or 3-color perimeter spectrum with `0` active clock deadlines and `0` offscreen textures. |
| Dynamic aura (`Glow::aura(...).third(...).animate(speed)`) | **Implemented & Qualified** (4C.1) | Active-only clock rotating perimeter phase with `4 B` GPU delta patches; freezes under reduced motion and returns to `0/0/0` idle when stopped. |
| Soft glow & Neon (`Glow::soft`, `Glow::neon`) | **Implemented & Qualified** (4C -> refined 4C.1) | Hue-preserving `knee(x)` tone mapping + C1 smooth interior SDF eliminating 45-degree diagonal miter lines. |
| Local lighting (`Light::spot`, `Light::pointer`, `Light::rim`) | **Implemented & Qualified** (4C -> refined 4C.1) | Multi-lobe specular + bevel rim lighting with smooth interior SDF; stationary pointer holds `0` active clock. |
| Mesh gradients & flexible control points (`Mesh::new`, `Mesh::points`) | **Implemented & Qualified** (4C.1) | `2..=6` aspect-correct Shepard IDW points interpolated in perceptual OKLab (`0` textures, exact CPU/GPU parity). |
| Mesh warp & drift (`Mesh::warp`, `Mesh::drift`) | **Implemented & Qualified** (4C.1) | Sinusoidal domain warp (`0..=1`) and optional gentle orbital point drift (`4 B`/delta updates; frozen under reduced motion). |
| Static grain (`Mesh::grain`) | **Implemented & Qualified** (4C -> upgraded 4C.1) | Triangular-PDF cell grain eliminating harsh salt-and-pepper outliers (`0` clock). |
| Animated grain (`Mesh::grain_animated(hz)`) | **Implemented & Qualified** (4C.1) | Quantized `0..=24 Hz` grain seed progression using active-only clock; freezes cleanly under reduced motion. |
| Liquid metal (`Material::liquid_metal`, `chrome`, `gold`, `rose_gold`, `titanium`) | **Implemented & Qualified** (4C.1) | Zero-texture domain-warped heightfield normals + studio reflection + Schlick conductor Fresnel + border/fill modes; full CPU/GPU parity. |
| Iridescent materials (`Material::iridescent`, `pearl`, `oil_slick`, `prism`) | **Implemented & Qualified** (4C.1) | Zero-texture thin-film phase-shift interference + Fresnel sheen on analytic rounded slab; full CPU/GPU parity. |
| Plastic materials (`Material::plastic`, `glossy`, `matte`, `dished`) | **Implemented & Qualified** (4C.1) | Zero-texture convex/concave slab normal + GGX specular + dielectric Fresnel + subtle rim; full CPU/GPU parity. |
| Bounded foreground blur (`Card::foreground_blur`, `Scene::begin_foreground_blur`) | **Implemented & Qualified** (4C.1, non-nested) | Strictly reuses the single `16 MiB` GPU pool (`capture` as render target, `0` extra textures) and `4 MiB` CPU scratch; deterministic plain-foreground fallback when nested or over budget. |
| Dither, halftone, swirl, Voronoi, waves, procedural aurora | **Deferred** (beyond 4D) | Bounded procedural fills; backdrop-reading variants require copy passes; keep separate approval. |
| Sparkles, shimmer, radar, motion blur, full-screen bloom | **Separately Gated** (beyond 4D) | Multi-frame history, particle tracks, or full-screen extra render targets; excluded from core UI without measured need. |
| Thick multi-bounce refraction, metaball sim, fire, fluid sim, 2D/3D GI | **Rejected** for ordinary UI | Requires simulation state or 10+ persistent targets; incompatible with Lutara's lightweight core budget. |
| OS native Acrylic / Mica / Vibrancy | **Separately Gated** (future native profiles) | Requires OS compositor integration per platform; fallback to tinted frosted surface. |

**4C.2 changes to the material ledger above.** The historical rows describe 4C.1.
The current liquid model blends rounded edge directions and limits dispersion
against the crop. Flutes use continuous sinusoidal slope and adjustable relief.
Metal uses two broad slopes and analytic light bands. Film color follows the
normal across the face. Forks have three intervals and a finer bend. Aura can
reverse, mesh grain uses physical cells, and the CPU optical fallback remains
non-refractive. Keep arbitrary transparent-background readability, extreme
scale and crop sweeps, motion under occlusion and GPU cold-start cost open.
Keep the previous deferred materials and separate asset gates in force.

**4E-B and 4E-C additions.** Profile physical-scale vector coverage and large bounding boxes, chart summaries, editable workspace invalidation, fitted-image replacement and target pressure, camera-only 2D repacks, viewport pipeline initialization and geometry uploads. Keep linear scans of full unaggregated signals and CPU ray picking visible in benchmark results. Track long-duration streaming and device memory independently.

**Tracked Phase 5 technical debt (preserved explicitly):**

The 4C.2 Linux measurements add `Effect = 24 B`, `FlutedGlass = 16 B`,
`Ui = 1624 B` and unchanged `Paint = 64 B`. Profile forced Taffy rebuilds,
real sparse updates, collection metadata and allocator retention alongside
cold pipeline work, dense controls, energy use and combined optical effects.
Keep long-duration pressure tests, dirty regions, batching, profiling tools,
the Performance Lab and matched framework comparisons on the roadmap.

1. **Large animated CPU FX:** Hoisted invariants and skip bands sped up single/arc/soft CPU raster by `41%`–`48%`, yet full-frame multi-layer animated CPU cards (`live ~59 ms`, `combined-fx ~123 ms` at `640x400`) remain software-bound; dirty-region rasterization and SIMD evaluation belong in Phase 5.
2. **HiDPI glyph cache & physical DPI:** Native `100%`–`200%` rasterization is verified offscreen (`<= 512` entries / `<= 256 KiB` with deterministic eviction), while physical monitor DPI transitions and cross-scale glyph cache partitioning belong in physical testing & Phase 5.
3. **Pipeline retention & cold shader initialization:** Lazy GPU pipelines (`quad`, `glass`, `accent`) stay cached until suspension/teardown; cold Vulkan/WGSL init (`~21 ms` first frame on Intel UHD 630) and pipeline-cache policy belong in Phase 5.
4. **Inline component/scene metadata:** At 4C.1 (`Paint = 64 B`, `Theme = 81 B`, `Effect = 16 B`, `Accent = 128 B`, `Field = 112 B`), while Taffy forced-rebuild cost (`18.145 us` vs `4.581 us` historical `Flow`), sparse view updates, and allocator retention stay tracked for Phase 5.
5. **UI release compilation & link cost:** Incremental GPU renderer edits compile in `13.117 s`, whereas release UI edits still take `~21.4 s` (`glass` GPU / `radiance` CPU) due to monomorphization/codegen & linking in `lutara-ui` + binary; tracked for Phase 5 before reconsidering [crate boundaries](docs/architecture.md#crate-boundaries).
6. **Physical VRAM, energy measurement & platform qualification:** Logical pool caps (`16 MiB` GPU / `4 MiB` CPU) and process RSS are verified, while hardware VRAM residency, physical power/energy, physical Linux X11 DRI3/Wayland/IME/Orca, Windows DX12, and macOS Metal (`dispatch 0.2.0` notice) remain open gates.

**Crate Architecture Evaluation Policy (Phase 5):**

- The current `7` workspace crates describe the present modular structure, **not** a permanent constraint.
- Phase 5 must evaluate whether existing crate boundaries remain optimal using measured evidence across **18 criteria**: (1) cold compilation time, (2) incremental compilation time (`~12–15 s` UI-edit trigger), (3) linking time, (4) monomorphization/generic expansion cost, (5) crate graph depth & DAG acyclicity, (6) dependency isolation, (7) feature-flag isolation (`2..211` external crates), (8) stripped/release binary size, (9) runtime performance, (10) RAM & VRAM impact, (11) public API ergonomics, (12) beginner simplicity, (13) maintainability & ownership clarity, (14) `#![forbid(unsafe_code)]` enforcement, (15) testability & isolation, (16) documentation & discoverability, (17) `crates.io` publish & semver coupling, and (18) cross-platform boundary ownership.
- Do not impose a predetermined target crate count, do not imitate Rune's crate count or architecture without measured justification, and require an owner-reviewed proposal before any crate restructuring.

**Rune Incremental Research Continuity (`b32a1b13b0af2e6d0c27d1c3670ecd2e84497b93`, read-only audit from `e1d68b5b`):**

Distinguish verified upstream source findings strictly from untested performance hypotheses; do not compile/benchmark Rune or adopt upstream candidates blindly (detailed internal research reports stay private outside Git). Preserved areas (`17`) and Phase 5 controlled experiments (`P5-E1`–`P5-E3`):

- **`P5-E1` — Idle memory trimming (`#7554`, `#7568`, `#7518`):** `4x -> 2x` shrink hysteresis on `Ui`, `Batch`, `TextEngine`, and `CpuSurface` without new external dependencies (`CpuSurface` & GPU `BackdropPool` already trim).
- **`P5-E2` — Non-generic function outlining (`#7509`, `#7211`):** Reduce monomorphization/link cost in `lutara-platform` and `lutara-ui` targeting the `~21.4 s` release UI edit/link debt and stripped size without premature crate splits.
- **`P5-E3` — Layout rebuild avoidance (`#7345` deferred `MinContent`, `#7550` resize rebuild):** Investigate Taffy forced-rebuild overhead (`18.145 us`) in `crates/lutara-ui/src/ui/flow.rs` while preserving Lutara's single committed `Layout`.
- **Comparative evaluation / trade-off areas (`14` remaining areas across Phase 5 & platform gates):**
  4. Paint record compaction (`#7484`, `#7472`, `#7437`, `#7340`) evaluated comparatively against Lutara's simpler flat committed `Scene` (reject `PaintKeep`/`ShiftRec` without benchmark proof).
  5. Incremental text reuse & shaping (`#7540`, `#7485`, `#7319`, `#7530`, `#7515`, `#7543`) for `TextEngine` if long-document workloads justify it.
  6. Conditional `ScrollArea` culling (`#7198`, `#7550`) for tall fixed-height non-virtual `ScrollArea` (`List`/`Table`/`DataGrid` already mount `O(visible)`).
  7. Partial redraw & unchanged-frame leak regression checks (`#7187`, `#7214`, `#7580`) across `Motion` and `Ui::next_frame`.
  8. GPU residency & shelf/atlas shrinking during idle (`#7538`, `#7518`, `#7437`) measuring real VRAM savings vs wake-up reallocation cost.
  9. Conditional shader pipeline warmup (`#7546`) only if physical driver profiling shows first-frame PSO stalls exceed interaction budgets.
  10. Frame pacing options (`#7547` DXGI wait/vblank vs `AutoVsync`) for the future Windows DX12 gate.
  11. Optional service isolation & runtime accessibility opt-out (`#7561`, `#7399`, `#7536`, `#7568`) — retain Lutara's clean Cargo feature isolation (`2..211` crates) and reject static `OnceLock` / `CompanionStore` globals.
  12. Wayland CSD fallback for `WindowDecorations::Native` without `sctk-adwaita` (`#7558`) on physical GNOME/Wayland sessions lacking server-side decorations.
  13. Windows DX12 post-idle text retention & macOS Metal device-loss / atomic-resize recovery (`#7551`, `#7321`).
  14. Accessibility live announcements (`LiveRegion`, `#7401` + `#7536` runtime opt-out) for live AT-SPI/Orca notifications (`Toast`) and agent semantics.
  15. Cross-OS contextual IME queries (`ImeText` + `secure` redaction, `#7564`) complementing `ime_cursor_area()`.
  16. Custom RGBA bitmap cursors (`#7539`) for `lutara-editor` / Phase 7B.
  17. Multi-cell 2D TSV paste verification (`#7579`) for `DataGrid` / Phase 7B.

*(Permanent architectural rejections preserved: no `PaintKeep`/`ShiftRec` without evidence, no static `CompanionStore`, no `wgpu`/`winit`/`rune-window` forks, no MPL-2.0 `resvg`/`usvg` in core, no `.metallib`/`.dxbc` binary blobs, and no fluid/fire simulation or 14-texture 2D GI in core UI.)*

| Gate | Definition |
| --- | --- |
| Objectives | Meet general-purpose data visualization, workspace, professional editor toolkit, and optional 3D requirements for technical, creative, and engineering desktop applications (including `kiviTuner` without embedding domain logic). |
| Scope | Large virtualized tables with two-axis virtualization, variable row indexing, frozen bands, advanced selection and editing, hex editing, custom 2D canvas, charts, heatmaps, telemetry, waveforms, zoom and pan, docking and multiple windows, and optional interactive 3D surfaces. Compose bounded 3D content where the selected renderer supports it and evaluate sharing resources with 2D. Keep optional visualization and 3D allocations out of ordinary 2D use. |
| Deliverables | Reusable visualization components, a 3D surface example, and representative workload fixtures. |
| Dependencies | Phase 3 UI engine and Phase 2 shared scene/backend boundary. Advanced FX requires the opening Rune FX source audit. |
| Acceptance criteria | Large views render the visible range with bounded overscan. Charts update under live input. Panels dock and can span multiple windows. The 3D feature can be omitted from a working 2D build. |
| Non-goals | ECU business logic, full game-engine features, unrelated visualization components, and full CPU 3D parity. |
| Completion criteria | Automated and desktop tests verify the required interactions. Workload fixtures are ready for Phase 5 measurement. |

## Phase 5 · Performance, memory, and energy optimization

**Execution roadmap (`P5-P0` through `P5-I`, `P5-E1`–`P5-E3`, and `P5-R`):** Follow [performance methodology](docs/performance-methodology.md) across six independent qualification dimensions, never sacrificing correctness, accessibility, unrestricted customization, or event-driven idle discipline for synthetic benchmark scores. *(Domain labels `P5-A` through `P5-I` preserve the authoritative Phase 5 structure; `P5-E1`–`P5-E3` remain independent controlled experiments rather than `P5-E` sub-items.)*

| Sub-phase | Domain & Deliverable | Preserved Continuity, Debt & Research Inputs |
| --- | --- | --- |
| **`P5-P0` (`P5-P0.1`..`P5-P0.5`)** | **Preliminary GPU Memory Floor & Qualification Harness** *(experimental research & continuation checkpoints outside `0.1.0-dev.2`)* | Decompose bare OS/D3D12/Vulkan/GDI floor -> `winit`/`softbuffer`/`wgpu` (`b0`–`b13`), audit `gpu-allocator` `MemoryHints` & DX12 `max_non_sampler_bindings` (`16_384` empirically tested via `64` PASS / `32` OOM & 700-frame multi-feature churn), verify per-device FXC startup & paired FX latency, enforce Session `0` vs Console `1+` separation, audit naming/CI/docs, and prepare integration-ready candidate patches. |
| **`P5-A`** | **Measurement Infrastructure** | Foundational `lutara.bench.v1` stdlib tooling integrated on `dev` ([benchmark-schema.md](docs/benchmark-schema.md), `tools/bench/{schema.json,run_bench.py,compare_bench.py,test_bench.py}`, `4/4` unit tests + smoke verification); automated cross-OS Performance Lab & interactive Console Session `1+` runners remain tracked. |
| **`P5-B`** | **CPU & Layout** | Resolve `P5-E3` forced Taffy rebuild debt (`18.145 us` vs `4.581 us` historical `Flow`; `#7345`, `#7550`) without breaking one committed `Layout`, evaluate `TextEngine` incremental shaping reuse (`#7540`, `#7485`, `#7319`, `#7530`, `#7515`, `#7543`), conditional `ScrollArea` culling (`#7198`, `#7550`), dirty-region & SIMD CPU FX rasterization (`59–123 ms` `640x400` software card debt), and comparative paint compaction vs flat `Scene` simplicity (`#7484`, `#7472`, `#7437`, `#7340`). |
| **`P5-C`** | **RAM & Cache Lifecycle** | Implement and verify `P5-E1` idle `4x -> 2x` shrink hysteresis (`#7554`, `#7568`, `#7518`) across `Ui`, `Batch`, `TextEngine`, and `CpuSurface`, benchmark `MemoryHints` retention across active/idle cycles, audit glyph/vector-icon cache eviction and minimize/occlusion trimming (`#7538`, `#7518`), and complement verified 50-reopen DX12 lifecycle (`0` Lutara leaks; flat `71.04 -> 73.99 MiB` plateau) with multi-window interactive desktop soak checks. |
| **`P5-D`** | **GPU & VRAM** | Measure physical VRAM residency (iGPU + dGPU), validate descriptor heap sufficiency (`heap_views` / `GeneralHeap` recycling under worst-case glyphs/images/custom shaders/3D/DataGrid), profile cold vs warm FXC/SPIR-V/Metal shader compilation (`~350–362 ms` per-device FXC; bimodal `144 vs 223 MiB` DX12 PeakWS traced to async driver/FXC GC) & conditional opt-in warmup (`#7546`), shared-device multi-window lifecycle, GPU atlas/shelf shrinking, and `DataGrid`/`HexView`/3D GPU stress. |
| **`P5-E`** | **Responsiveness & Frame Pacing** | Compare DXGI waitable/vblank scheduling vs `AutoVsync` (`#7547`), X11/Wayland compositor feedback, and Metal pacing (`#7321`), verify `60 Hz` (`16.6 ms`) frame budgets & input-to-photon latency, stress high-rate scrolling (`100k x 128` `DataGrid`, `1 GiB+` `HexView`, `1 kHz` telemetry, `viewport-3d` camera repacks), and audit partial redraw / zero-Y stability (`#7187`, `#7214`, `#7580`) with `0/0/0` idle sleep. |
| **`P5-F`** | **Build & Crate Architecture** | **`P5-E2` outlining adopted (`dev`):** concrete `lutara-platform` event loop (`E2-A`) + cold UI paint arms (`E2-C`) cut downstream `native_gallery` example compile `-82.6%` (`10.61 s -> 1.85–1.89 s`, overall rebuild `36.12 s -> 29.69–30.11 s`), cut `TextEngine::append_ui` `-12.5%` rel (`55,119 -> 48,236 B`) / `-29.1%` dbg (`37,301 -> 26,455 B`), and shrunk `cpu_window_counter` `-52,712 B` (`E2-B` reverted; `E2-D` diagnostics complete). Post-`P5-E2` **18-criteria `P5-F` reevaluation** retains 7 crates today (`lutara-ui` `25,250 LOC` / `15.53 s`; explicit **`~12–15 s`** incremental UI-edit split trigger tracked post-`P5-E3`) with **no predetermined target crate count**. |
| **`P5-G`** | **Energy & Lifecycle** | Measure calibrated physical wall/RAPL power and joules across `60 s+` idle, quiet multi-window, active 2D/FX, and active 3D workloads (never inferred from Session `0` or software adapters), plus display suspend/restore, minimize/restore, and multi-monitor DPI recovery. |
| **`P5-H`** | **Fair Competitor Benchmarks (Optional, Evidence-Driven)** | Execute matched optional `W0–W7` runs against Slint, Makepad, wxDragon, Rune, GPUI, and the Tauri/WebView `kiviTuner` baseline on identical hardware, OS, session, adapter tier, and pinned font constraints when engineering decisions require comparative data (**historical `G6` explicitly corrected to `BLOCKED / NOT RUN`**: Session `0` Rune `hello-floor` fell back to CPU `0x80070005` rather than matched DX12). |
| **`P5-I`** | **Final Qualification** | Enforce the zero-regression gate across all optimized paths: `<= 3` RGB visual parity across CPU/Vulkan/DX12/Metal, accessibility UIA/AT-SPI correctness, IME/text integrity, multi-feature stress stability, and release budget verification. |

**Cross-Cutting Future Renderer & Backend Research (`P5-R` — planning/research only alongside `P5-A`..`P5-I`):**

- **`P5-R1` Adaptive CPU Rendering (`R1.1`..`R1.11`):** Preserve stock `tiny-skia 0.12.0` + portable scalar support (never require `target-cpu=native`; prefer independent optimizations or upstream PRs over maintaining a permanent fork): `R1.1` scalar vs SIMD, `R1.2` solid/rounded-rect/pixel conversion/blending fast paths, `R1.3` damage tracking & partial redraw with conservative full-redraw fallback, `R1.4` bbox/occlusion culling, `R1.5` framebuffer/scratch/temp reuse, `R1.6` adaptive tile rendering, `R1.7` bounded adaptive parallelism past measured crossover, `R1.8` Vello CPU complex-vector comparison, `R1.9` glyph/text cache efficiency, `R1.10` upstream compatibility/contribution strategy, `R1.11` CPU correctness/perf/memory/energy gate.
- **`P5-R2` Vello CPU Research:** Evaluate vector complexity, AA, SIMD, sparse strips, parallelism, simple-UI overhead, RAM, binary size, build time, dependencies, licensing, visual parity, and maintenance vs stock/optimized `tiny-skia`.
- **`P5-R3` Adaptive Tiling & Partial Rendering:** Dirty-region propagation, tile granularity, locality, binning, culling, scheduling, buffer reuse, `softbuffer` buffer-age / partial presentation, conservative compositing.
- **`P5-R4` GPU Backend Efficiency:** Preserve stock `wgpu`; study allocators, descriptors, pipelines, residency, atlas lifecycle, shared-device architecture, upload elimination, partial redraw, shader compilation, FX lifecycles, driver overhead, and compare Rune's stack without blind fork adoption.
- **`P5-R5` Windows Alternative Backend Research:** Comparative floor/capability research on Direct2D, Direct3D 11, and Direct3D 12 (research only).
- **`P5-R6` Apple Backend Research:** Stock `wgpu` Metal vs direct Metal once macOS qualification and `dispatch 0.2.0` licensing gate are resolved.
- **`P5-R7` Other Renderer Comparators:** Reference evaluations across Blend2D, Skia CPU/GPU, Vello GPU, FemtoVG, Cairo, Raqote, AGG, and native renderers (never a mandate to implement all backends).
- **`P5-R8` Adaptive Rendering Strategy:** Evaluate workload-appropriate optimizations (ordinary UI, text-heavy views, tables, vector canvas, FX, 3D) without silent CPU/GPU switching or duplicate renderers.
- **`P5-R9` Renderer Architecture Decision:** Govern future renderer choices by 14 criteria (correctness, RAM/VRAM, startup, latency, throughput, energy, build/link, binary size, portability, dependencies, public API, licensing, maintainability, upstream compatibility).

See [performance methodology](docs/performance-methodology.md#original-provisional-targets-vs-stretch-research-goals) for original provisional targets (`<= 10 / <= 20 / <= 50 / <= 80 / <= 100 MiB`) and exploratory stretch research goals.

| Gate | Definition |
| --- | --- |
| Objectives | Meet agreed resource budgets with correct rendering, text, and input. |
| Scope | Execute `P5-P0` through `P5-I`: measure CPU pixel cost for active accents, GPU memory floor & allocator residency, batching, upload ranges, physical VRAM, cache pressure and eviction. Evaluate compiler caching and a Performance Lab only where justified. Optimize measured bottlenecks in clean and incremental compilation, binary size, cold and warm startup, layout and shaping, allocation pressure, cache trimming and lifetime, shader and pipeline reuse, long-duration operation, frame pacing, matched application benchmarks, idle wakeups, redraw scheduling, CPU/GPU work, input latency, and RAM and VRAM use. Evaluate crate boundaries across all **18 criteria** (with the `~12–15 s` incremental UI-edit trigger) without a predetermined target crate count, and test the `17` preserved Rune research areas plus `P5-E1..P5-E3` only where justified by measurements. |
| Deliverables | Comparable before-and-after results, hardware attribution ladders, budget checks, and regression coverage for optimized paths. |
| Dependencies | Phase 1 protocol and budgets, plus the Phase 4 workloads (`desktop-gpu`/`desktop-cpu` on Windows DX12/Win32 gated separately from `0.1.0-dev.2` until merged/released). |
| Acceptance criteria | Equivalent workloads demonstrate compliance with agreed budgets. Idle and active energy are measured on physical hardware (never inferred from Session `0` or software adapters). Correctness and accessibility checks pass after optimization. |
| Non-goals | Speculative tuning, hardware-independent power claims, size savings that sacrifice correctness, imitating external crate counts without evidence, and implementing additional renderers. |
| Completion criteria | Measurements and regression results verify the agreed budgets on the covered configurations. Remaining targets stay open in the checklist. |

## Phase 6 · kiviTuner integration

| Gate | Definition |
| --- | --- |
| Objectives | Validate Lutara through kiviTuner as an independent real-world consumer. |
| Scope | Integrate Lutara through Cargo as an independent UI dependency in kiviTuner. Keep Rust business logic, ECU communication and hardware safety in kiviTuner, independent of UI rendering, scheduling, and power-saving policies. Migrate React/Tauri incrementally with general-purpose APIs for fuel and ignition tables, hex data, telemetry, waveforms, charts and optional interactive 3D ECU maps. Test cancellation and error handling independently of UI state. Validate simulated hardware workflows and compare with the matched React/Tauri baseline before physical use. Validate resource use on representative kiviTuner datasets and interactions with application storage outside the framework. |
| Deliverables | Integrated kiviTuner UI, workflow test results, and a record of any general-purpose framework fixes. |
| Dependencies | Phase 4 capabilities and Phase 5 budget verification. |
| Acceptance criteria | Representative calibration and telemetry workflows pass. Slow rendering and inactive windows leave critical hardware operations independent. ECU-specific behavior resides in the application. |
| Non-goals | ECU logic in Lutara, hardware-protocol redesign, and unrelated application features. |
| Completion criteria | End-to-end integration evidence verifies the workflows and the UI/hardware boundary. |

## Phase 7 · Production validation and release

### Phase 7A · Public developer preview and distribution (updated cumulative priority)

Historical milestone identifiers preserving every earlier phase, cumulative 22-step numbering (+ post-release `15b`), and unresolved qualification gate (`kiviTuner` and the full native Gallery are not prerequisites for public developer preview distribution). Honesty legend: `[x]` Complete within stated scope · `[~]` Implemented & Linux technical/efficiency qualified (visual/physical/platform/decoder/performance/license/privacy gates open) · `[ ]` Not started / in progress independently / scheduled:

1. `[x]` Phase 0 — Research and competitor audits (read-only reference audits & license synthesis complete).
2. `[~]` Phase 1 — Architecture and benchmark foundation (targeted Linux scope complete; Windows/macOS approvals & `dispatch 0.2.0` notice open).
3. `[~]` Phase 2 — Rendering and platform foundation (Linux offscreen/Xvfb complete; physical Linux desktop & Windows/macOS gates open).
4. `[~]` Phase 3 — Modern UI foundation (Linux internal & opt-in services complete; live AT-SPI Orca/IME/Wayland clipboard/multilingual font gates open).
5. `[x]` Phase 4A–4B.1 — Premium FX audit (`e1d68b5b`), ordered compositor, and modular workspace architecture (Linux scope complete; non-refractive CPU fallback documented).
6. `[~]` Phase 4C–4C.2 — Premium effects, materials, motion, and visual craft refinement (`1aa97d70`, `cded6817`; Linux technical & efficiency qualified; owner visual acceptance for `4C.2` & Phase 5 CPU FX/Taffy debt open).
7. `[~]` Phase 4E-A — Premium UI, `SurfaceStyle`, `DataGrid`, and `HexView` (`86054b25`; Linux technical & efficiency qualified; owner visual acceptance & multi-cell TSV paste verification open).
8. `[~]` Phase 4E-B — Advanced visualization, 2D `Canvas`, charts, heatmaps, and waveforms (`53c3fd2d`; Linux technical & efficiency qualified; owner visual acceptance `06–09` & physical DPI/realtime gates open).
9. `[~]` Phase 4E-C — Docking, multi-window, assets, embedded 3D, and interop (`53c3fd2d`; Linux technical & efficiency qualified; owner visual acceptance, physical multi-window, & gated decoder adoption open).
10. `[~]` Phase 4E-D — Professional editor toolkit (`lutara-editor`) and `CustomMaterial` (`9e7798f3`; Linux technical & efficiency qualified; owner visual acceptance `01–18`, stylus & custom RGBA cursor gates open).
11. `[~]` Final Phase 4E refinement (`61877a02`; Linux technical & efficiency qualified; owner review of 18 renders & physical/licensing gates open).
12. `[~]` Phase 4D.0 — Unrestricted customization and custom window chrome (`4b261750`; Linux technical & efficiency qualified; visual direction accepted by owner strictly as a development-preview baseline; Wayland CSD `Native`, non-Linux chrome/GPU & decoder gates open).
13. `[x]` Phase 7A.1 (complete) — Secure public developer preview preparation (`0.1.0-dev.2` metadata & workspace packaging, security/license/crates.io audits, curated lossless showcase, international README, pinned GitHub Actions CI/CD, public templates/docs, external consumer verification, static website plan; `fe22c3b3`).
14. `[x]` Phase 7A.2 (complete) — Controlled repository author metadata remediation across the initial 12 commits (`12/12` bit-identical source trees and `v0.1.0-dev.1` cleanly remapped), independent Gitleaks `v8.30.1` + Python security audit, fast-forward sync of `main` and `dev` (`ab3ddd0d`), fresh private CI verification, and opening `kaivyy/lutara` to public visibility with free repository security hardening.
15. `[x]` Phase 7A.3 (complete) — Published all `7` workspace crates at `0.1.0-dev.2` to `crates.io` (`442,723 B` total, owner `kaivyy`, `yanked: false`), verified `4/4` fresh public registry consumers outside the workspace, created annotated tag `v0.1.0-dev.2` (`814ab385`) + GitHub prerelease, verified `7/7` crates live on `docs.rs`, and updated `README.md` with verified `crates.io` installation instructions.
    - **15b. `[~]` Post-Release Administrative & Trusted-Publishing Qualification:**
      - `[x]` Integrated crates.io OIDC trusted publishing via PR `#1` (`57ab8b5f`), verified latest portable CI `6/6` PASS (`run 49457672567`, including `macos-latest` portable compile check, which does not qualify native Metal), live OIDC `mode=dry-run` PASS (`run 49458150823`), and live OIDC `mode=auth-check` PASS + temporary token revocation PASS (`run 49458407105`).
      - `[x]` Completed read-only Rune incremental reference refresh to `b32a1b13b0af2e6d0c27d1c3670ecd2e84497b93` (`17` research areas & `P5-E1..P5-E3` preserved), post-release privacy/storage audits (detailed internal records remain private outside Git; storage within `50 GiB` ceiling), and post-release canonical documentation sync (`PR #2`, `4b30884dc9e84d089799ceac22a15965ff0a3502`).
      - `[~]` *(Unreleased experimental `platform/windows-native` + `dev` integration baseline, **not** shipped in `0.1.0-dev.2`)* **Windows Physical Entry, W1–W4, `P5-P0` Closure, `P5-A` Schema & `P5-E2` Build Optimization:** Closed `P5-P0` DX12 policy & lifecycle verification (unified `#[doc(hidden)] #[non_exhaustive]` `DevicePolicyInfo`/`AllocatorReportSummary`, 7-round DX12 paired checks returning `0.00 MiB` GPU shared at drop and proving bimodal `144 vs 223 MiB` is async Intel DX12/FXC GC timing, and `1/10/25/50` reopen sweeps showing `0` Lutara leaks and flat `71.04 -> 73.99 MiB` settle plateau), integrated & hardened `P5-A` tooling (`docs/benchmark-schema.md`, `tools/bench/*`, `5/5` unit tests including GPU-only policy enforcement), adopted `P5-E2` concrete platform/paint outlining (`-82.6%` downstream `native_gallery` example compile `10.61 s -> 1.85–1.89 s`, `append_ui` `55,119 -> 48,236 B`, `cpu_window_counter` `-52,712 B`), completed post-`P5-E2` **18-criteria `P5-F`** reevaluation (retaining 7 crates while preserving the **`~12–15 s`** incremental UI-edit trigger), resolved `C6` canonical `homepage = "https://lutara.kaivylabs.com"` + `BSL-1.0-LICENSE`/`THIRD_PARTY_NOTICES.md` bundling (`0` warnings across `7/7` `.crate` tarballs via `tools/verify-packages.py`), and passed Linux (`52/52`, `194/194 <= 3` RGB Intel vs Lavapipe, Phase 2A golden `<= 1` RGB) and Windows Session `0` (`22/22`, `89` DX12 offscreen PPMs, Phase 2A golden `<= 1` RGB) regressions (`C0..C11` verified; Windows desktop support remains **experimental**). Reconciled historical fair Rune comparator **`G6`** honestly as **`BLOCKED / NOT RUN`** (`hello-floor` fell back to CPU under Session `0` `0x80070005`), and preserved Windows Console Session `1+` (`C8`) as **`BLOCKED`** where `sidMatch == false` under zero-impersonation rules. Standalone historical reports `00..14`, `16`, `17`, and `phase-1-*` (`15` intact) plus nine `phase-2e..3g` evidence directories stay recorded as absent. Verified `Intel(R) Core(TM) i3-8100T` + `Intel(R) UHD Graphics 630` (`0x8086:0x3e91`, FL `12_1`, `d3dcompiler_47.dll` FXC), isolated `rustc 1.100.1-x86_64-pc-windows-msvc` (`W1`), immutable `v0.1.0-dev.2` CPU baseline (`W2D`), localized Windows/Linux Arabic font rounding check (`W3D`), explicit `BSL-1.0` approval scoped strictly to `clipboard-win 5.5.0` & `error-code 3.4.0` + `range-alloc 0.1.5` & `accesskit_windows 0.35.3` (`329` external `Cargo.lock` pins in candidate), `18/18` W3A stages, `10/10` offscreen DX12 suites (`194` frames, `181/181` matched-font DX12/Linux Vulkan frames `<= 1` RGB), `21/21` Linux regressions, and `10` release desktop executables (`W4D`). Interactive Console Session `1+` presentation (`PerMonitorV2` DPI, Narrator UIA, live Win32 clipboard, IME, post-idle DX12 text retention, DXGI frame pacing) and future release approval remain open.
      - `[x]` Verified live `7/7` per-crate OIDC upload on `0.1.0-dev.4` (`run 49884123327`, tag `v0.1.0-dev.4`, after `0.1.0-dev.3` aborted on `lutara-render-gpu` 6-keyword limit); **`0.1.0-dev.5`** subsequently published all seven packages (run `50085157986`, tag at `bfa97e9`).
      - `[ ]` Complete residual privacy remediation pending owner decision (details tracked privately outside Git).
16. `[~]` **Phase 7A.4 *(Independent Website Milestone Outside Rust Workspace)*** — Official independent static website and documentation (`https://lutara.kaivylabs.com`) in sibling project `lutara-web` targeting `kaivyy/lutara-web` (Astro, TypeScript, Tailwind CSS, Starlight, Markdown/MDX, Lucide, Pagefind, `pnpm`, WebP/AVIF, optional localized GSAP, installation configurator, agent documentation, and automated release metadata synchronization that never auto-relabels older docs/examples as compatible; selected initial hosting provider **Vercel**; zero Node.js tooling in Lutara workspace; owner reported initial deployment completed while website quality qualification, public repo governance, and documentation sync remain open; [website plan](docs/website-plan.md)).
17. `[ ]` Phase 4D — Incremental Component Gallery, FX Gallery, and Interactive Lab (`examples/`-isolated; separate approval required).
18. `[ ]` Phase 5 — Extreme performance, memory, build-time, and energy optimization (`P5-P0` [`P5-P0.1`..`P5-P0.5`] + `P5-A`..`P5-I`, cross-cutting renderer research `P5-R1`..`P5-R9` [`R1.1`..`R1.11`], independent `P5-E1`..`P5-E3`, evidence-driven crate boundary evaluation across all **18 profiling criteria** and the `~12–15 s` incremental UI-edit trigger with no predetermined target count, tracked debt, all `17` Rune research areas, and [performance methodology](docs/performance-methodology.md)).
19. `[~]` Phase 7B — Continuous releases (`0.1.0-dev.4` keyword-limit fix & `7/7` OIDC upload verified; `0.1.0-dev.5` preview published; security hardening/maintenance `SEC-1`..`SEC-12` active: `cargo-audit`, `cargo-deny`, `gitleaks`, Dependabot, `MAX_SVG_PATH_BYTES` + adversarial suite, and `SEC-11` tracking the 4 transitive `unmaintained` notices; supersedes aborted partial `0.1.0-dev.3`), CLI, documentation, closure of physical platform & licensing gates, and ecosystem validation.
20. `[ ]` Future Web — Genuine WASM/WebGPU interactive playground (zero HTML/CSS imitation).
21. `[ ]` Phase 6 — Independent `kiviTuner` consumer adoption (ECU logic remains outside Lutara).
22. `[ ]` Future — Native Android/iOS, language bindings (C ABI/C++/Go/Python), optional external MCP/RPC tooling, and optional direct backends where measured benefit warrants.
23. `[~]` Phase 4F — Public dev.5 catalog and post-dev.5 qualification (179 development index terms). Interaction, owner visual review and physical gates remain open. See [current priority](#current-priority-for-phase-4f) and [checkpoint status](CHECKLIST.md).

| Gate | Definition |
| --- | --- |
| Objectives | Establish desktop release readiness under MIT OR Apache-2.0. |
| Scope | Linux, Windows, and macOS compatibility, architecture review and production validation, headless regression runs, accessibility and performance checks, distribution-level provenance and notices, documentation, onboarding, CI, packaging and release artifacts. Retain compiled examples, tutorials, optional developer CLI and agent tooling, complete component and premium FX showcases, showreel and website onboarding. Validate resource teardown, correctness after invalidation and memory stability. |
| Deliverables | Desktop test matrix, stable APIs, license and provenance records, developer documentation and tooling, packaging and verified release candidate artifacts. GitHub release and crates.io publication each need explicit approval. |
| Dependencies | Phase 6 integration and earlier correctness and measurement evidence apply to stable `Phase 7B+` production readiness; pre-release development-preview distribution (`Phase 7A`) is not blocked by `kiviTuner` or the Phase 4D Gallery. |
| Acceptance criteria | Required desktop and headless checks pass. Documentation reproduces supported workflows. Artifacts and notices match the intended release. |
| Non-goals | Future platform expansion and publishing or pushing without explicit authorization. |
| Completion criteria | Release evidence verifies readiness. Record publication as complete only after an explicitly authorized release is verified. |

## Future · Bindings, mobile, web, and native backends

| Gate | Definition |
| --- | --- |
| Objectives | Evaluate expansion after the Rust desktop framework matures. |
| Scope | C ABI, C/C++, Go and Python bindings, Android and iOS, web targets via WebAssembly and optional external agent tooling such as MCP or RPC. Potential independent renderers include direct Metal, Vulkan, DirectX 11/12, and OpenGL/GLES. Consider other APIs only for concrete requirements. Optional persistent caches or other renderer-specific strategies require measured benefit and separate approval under the existing gate. |
| Deliverables | For each approved initiative, an evidence-based proposal and a validated implementation with documentation. |
| Dependencies | A mature Rust framework, Phase 7 desktop validation, and explicit approval for the initiative. |
| Acceptance criteria | Each addition has a justified maintenance cost and passes compatibility, correctness, licensing, and resource checks. Direct renderers require representative comparisons with the selected path. The core keeps its lean Rust-first configuration and ordinary application UI code stays portable. |
| Non-goals | Mandatory foreign runtimes, scope expansion without approval, and speculative backend duplication. |
| Completion criteria | Track and verify completion per approved initiative. Unapproved initiatives remain deferred. |

## Phase 4F component & picker contracts (`0.1.0-dev.5`)

Track Phase 4F completion within entry 23. Gregorian date controls, interactive `SliderStyle` / `CircularSlider`, optical `LiquidGlass`/`LiquidMotion`, `47` analytic SDF icons, universal `Color` / `color!()` literals, `9` declarative chart widgets, and local search pass headless/CPU/Lavapipe CI checks. Continue post-dev.5 contract qualification. Nested submenus and cross-month arrow navigation have deterministic dispatch coverage. Native calendar semantics and owner visual review remain open. Phase 4D follows Phase 5.
