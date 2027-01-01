# Lutara Architecture

Dev.10 preserves ADR-004 Strategy B and the existing seven-crate boundary. [Linux accessibility lock guidance](../SECURITY.md#linux-accessibility-dependency-check) applies at the consuming application.

Lutara is structured as an acyclic Cargo workspace under `#![forbid(unsafe_code)]` (currently organized as seven internal crates behind the single `lutara` public facade crate, evaluated in Phase 5 (`P5-F`) across **18 profiling criteria** spanning cold/incremental build time (`~12–15 s` UI-edit trigger), link time, monomorphization, graph depth, dependency & feature isolation, binary size, runtime speed, RAM/VRAM, API ergonomics, beginner simplicity, maintainability, `#![forbid(unsafe_code)]`, testability, discoverability, semver/publish coupling, and cross-platform ownership with no predetermined target crate count). Public UI types expose no third-party layout, text, windowing, accessibility, clipboard, or graphics backend types.

## Workspace Crate and Module Ownership Map

| Crate & Files | Feature gate | Workspace deps | Responsibility |
| --- | --- | --- | --- |
| `crates/lutara-core` (`src/{lib,accent,fx,fx/crop,image,scene,style}.rs`) | Always on (`0` external crates) | *(none)* | Backend-neutral `Rect`, `Color` (with `luminance` & `contrast_ratio`), `Gradient`, `RgbaImage`, ordered 2D `Scene`, `EffectDiagnostic`/`EffectLimit`/`EffectOutcome`, `BackdropBlur`, `LiquidGlass`, `FlutedGlass`, `Ramp`, `MultiGradient`, `Accent`/`Electric`/`Glow`/`Light`/`Mesh`/`Material`/`Ripple`, WCAG AA `Theme`/`Palette` (17 tokens)/`Typography`/`Spacing`, `LabelTone`, `ButtonVariant`/`ButtonSize`/`ButtonStyle`, `CardStyle`, `BadgeVariant`, plus `#[doc(hidden)] pub mod internal` keeping geometry and image invariants encapsulated. |
| `crates/lutara-ui` (`src/core.rs`, `src/text.rs`, `src/ui/*`) | Always on (`text` feature enables `cosmic-text`) | `lutara-core` | Typed builders, composite scoped identity (`ElementId`), private Taffy flex resolution (`flow.rs`, `layout.rs`), fixed-extent `List`/`Table`/`ScrollArea` mounting, shared grapheme/BiDi editor, stacked `Overlay` management, dispatch, generalized spring/eased motion clock (`Easing`, `Spring`), semantic tree export, ordered `Scene` assembly, and single `TextEngine` (`#[cfg(feature = "text")]`) with native physical-scale HiDPI glyph mask reuse (`set_scale`/`mask_stats`). |
| `crates/lutara-render-cpu` (`src/{lib,accent,glass,shadow}.rs`) | Enabled by `cpu-headless`, `desktop-cpu` or `visualization` | `lutara-core` | `CpuSurface` (`render`, `render_scaled`) using `tiny-skia` (`Pixmap`, source-over fills, clips, physical-scale masks, rounded gradients and constant-coverage span blending for shadows), cropped reduced backdrop glass, non-refractive liquid/fluted fallback, bounded foreground blur, hoisted analytic accent/material rasterizer, auto-trim & 4x shrink hysteresis, and P6 PPM export. Zero GPU or UI dependencies. |
| `crates/lutara-render-gpu` (`src/{lib,accent,glass,offscreen}.rs`, `src/{vertex,quad,accent,glass}.wgsl`) | Linux `desktop-gpu` + experimental Windows DX12 (`window` feature adds `winit`) | `lutara-core` | `SceneRenderer` (60 B instanced `wgpu` quad pipeline, packed mask/image upload prefix reuse, 1:1 physical HiDPI masks, lazy ordered backdrop/fluted/foreground-blur passes sharing one `16 MiB` pool, lazy analytic accent/material pipeline, `m3_16k` allocator/descriptor policy with unified `DevicePolicyInfo` & `AllocatorReportSummary`), `Renderer` surface wrapper under `window`, `#[doc(hidden)] pub mod offscreen` readback harness, and unsupported-target guards. |
| `crates/lutara-platform` (`src/{lib,platform,multi_window,soft,clipboard,accessibility}.rs`, bundled `THIRD_PARTY_NOTICES.md`, `BSL-1.0-LICENSE`) | Linux `desktop-gpu`/`desktop-cpu`/`native-clipboard`/`accessibility` + experimental Windows Win32/UIA/clipboard | Optional `lutara-core`, `lutara-ui`, `lutara-render-cpu`, `lutara-render-gpu` | Concrete non-generic `Desktop` `winit` event loop & `run_*_concrete` (`platform.rs`), non-generic multi-window coordinator (`multi_window.rs`, eliminating downstream generic monomorphization), HiDPI-aware `SoftPresenter` (`soft.rs` via `softbuffer`), lazy clipboard (`clipboard.rs` via `arboard =3.7.0`), opt-in accessibility (`accessibility.rs` via `accesskit` + `accesskit_unix` / `accesskit_windows`), and unsupported-target guards. Zero dependencies with `--no-default-features`. |
| `lutara` root facade (`src/lib.rs`, `src/accents.rs`, `src/phase4c1.rs`, `src/gpu/offscreen.rs`, `examples/`) | Always on (`0` direct external crates) | `lutara-core`, `lutara-ui`, optional `lutara-editor`/backends/platform | Public typed API re-exports matching the single developer facade, Cargo feature propagation, non-Linux compile guards in `0.1.0-dev.2` (Windows DX12/Win32 gated in unreleased `platform/windows-native`), runnable examples, and cross-crate CPU/GPU offscreen qualification tests. |
| `crates/lutara-editor` (`src/{timeline,node_graph,inspector,hierarchy,commands,gizmo,assets,linked,diff,gradient}.rs`) | Enabled by `editor` or `visualization` (`0` extra external crates) | `lutara-core`, `lutara-ui` | Optional application-owned editor toolkit models (`TimelineState`, `NodeGraphState`, `PropertyInspector`, `SceneHierarchy`, `CommandRegistry`, `GizmoState`, `ThumbnailCache`, `LinkedSession`). |

## Menu, calendar and desktop file proposals

The shared overlay stack mounts only the open path of a hierarchical menu.
Child panels use the same clipping, geometry, dispatch and accessibility nodes
as the parent. Menu leaves route the original root command key. Branch depth is
bounded at four. Use unique sibling keys and distinct command keys when the
application must distinguish commands across branches.

Calendar state belongs to the application. Display up to three consecutive
months, read `DatePicker::navigation` after dispatch for an arrow that exits
the displayed months, and install the accepted view before restoring date
focus. No locale service or native date picker is used.

Each desktop event loop translates the native drop into a Browse
activation. An opt-in, visible enabled upload control receives one proposed
path. Focus disambiguates when several targets qualify. A blocking overlay
keeps underlying controls out of routing. The application takes the path while
handling that activation. Path validation, opening files and upload quotas
belong to the application. Physical drop handling and multi-window routing
have separate qualification requirements.

## Core Architectural Invariants

1. **One committed tree and shared geometry:** `Ui` keeps a single resolved source-ordered node array (`Layout`). Input hit-testing, focus traversal, ancestor clipping, scroll reveal, overlay stacking, semantic inspection, and `Scene` emission all read those exact committed bounds.
2. **Private low-level layout solver:** [crates/lutara-ui/src/ui/flow.rs](../crates/lutara-ui/src/ui/flow.rs) implements Taffy `0.15.1`'s low-level traits over Lutara's arrays (`std` and `flexbox` only, defaults off, no `TaffyTree`). Temporary solver indices and at most `2` scalar width measurements per leaf are discarded immediately after each solve.
3. **Application-owned state:** Widgets never hold duplicate application truth. Dispatch proposes changes keyed by scoped `ElementId`, and apps accept or ignore proposals cleanly on the next `set_view` / `set_measured_view`.
4. **Demand-driven semantics without duplicate trees:** `Ui::export_hierarchy()` constructs a structured `SemanticTree` only when called (including `Role`, label, bounds, states, `CollectionItem` row/column/header relationships, `Target` revision tokens, overlay layers, and redacted password fields). `AccessKitBridge` reuses `SemanticTree` only after AT-SPI activation (`request_initial_tree() -> None`, lazy `update_if_active`).
5. **Event-driven scheduling:** `ControlFlow::Wait` parks the platform loop with zero periodic polling or background redraw loops. Timed deadlines (`Tooltip`, active `Spinner`, button fill fade, local accent motion) schedule strictly while visible and cancel immediately when paused, hidden, or under `reduced_motion`.

## Bounded Caches and Resource Caps

| Resource | Cap / Policy | Invalidation & Teardown |
| --- | --- | --- |
| Glyph mask cache (`TextEngine`) | `512` entries and `256 KiB` payload across all active scales (`1.0x` to `2.0x`) | Exceeding either clears the map (`HashMap::clear`); large glyphs bypass cache; existing scenes hold `Arc<[u8]>` safely until replaced; `TextEngine::set_scale` rasterizes native physical masks while keeping logical layout unchanged. |
| Image payload (`RgbaImage` / scene) | `1..=512 px` per side, `2 MiB` scene image budget | Shared `Arc<[u8]>` ownership; unchanged image prefixes avoid Vulkan re-uploads; released on scene drop. |
| GPU upload streams (`lutara-render-gpu`) | `4 MiB` quads (`60 B`/quad) and `4 MiB` masks | Device buffers grow by powers of two within cap; `uploaded_viewport` + dirty flag suppress all uploads (`0 B`) on unchanged expose frames. |
| CPU pixel surface (`CpuSurface`) | `4 * 1024 * 1024` pixels (`16 MiB` backing max) + `4 MiB` backdrop scratch | Single reused `Pixmap` per surface; backdrop scratch trims automatically when scenes lack backdrops, reallocates on >4x shrink, and releases on drop. |
| Solve-local layout memoization | At most `2` measured width entries per leaf per solve | Discarded immediately after `Layout::resolve` completes; cross-view forced rebuild optimization deferred to Phase 5 metrics. |
| Virtualized collections (`List` / `Table`) | Fixed-extent arithmetic mounting only intersecting rows + header | Unmounted records produce zero layout nodes, zero semantic nodes, and zero GPU quads (`5` rows + viewport across `1,000,000` logical rows). |

## Ordered backdrop effects

All rendering passes consume `Scene` commands (`crates/lutara-core/src/scene.rs`) without exposing `wgpu` types to components. The opening **Phase 4A** targeted read-only audit of pinned `Rune` (`e1d68b5b3cc52b1a8ad1bbb4c1a4ecc14d9084d0`) is complete (local audit in untracked `research/reports/`). Phase 4B implemented independently authored Rust and WGSL with unchanged external dependencies, and Phase 4B.1 hardened scratch cleanup and extracted renderers cleanly into sibling crates.

- `crates/lutara-core/src/fx.rs` owns bounded parameters and validated color stops. `Card` emits its fill before its children. The last fill builder wins. Paint never owns input, semantic state or layout.
- `crates/lutara-render-gpu/src/lib.rs` keeps one 60-byte instance per command and zero-extent division protection in `quad.wgsl`'s `ramp`. Ramp stops and glass parameters use the existing capped storage stream. Ordinary scenes use one render pass and create no effect textures or pipelines. `crates/lutara-render-gpu/src/glass.rs` splits draws only at admitted backdrops. Capture uses the surface's copy-source capability and a single-sample RGBA/BGRA UNORM view. Unsupported targets use the rounded tint and report the fallback under tracing.
- `crates/lutara-core/src/fx/crop.rs` aligns the filter grid to physical screen coordinates. Box reduction averages premultiplied pixels, then a separable quadratic reconstruction samples nine cells. The final pass interpolates the original and filtered premultiplied results by rounded coverage. This preserves destination alpha. Color operations use encoded display values. The target resumes with a load before later paint.
- The GPU pool owns one reusable cropped snapshot (`RENDER_ATTACHMENT | COPY_DST | TEXTURE_BINDING`) and one reduced texture. Large captures use aligned strips. The combined maximum dimensions across backdrop, fluted-glass, and foreground-blur jobs must fit **16 MiB** at four bytes per pixel (`0` extra textures added for `FlutedGlass` or `foreground_blur`). The reduction grid can coarsen to 32 physical pixels. A clear optical surface too large for one snapshot, or a job that cannot fit the pool, uses tint only (or unblurred foreground for `foreground_blur`). Tracing exposes the decision. The pool drops before growth, on a greater than fourfold shrink, on a frame without glass/blur, or on suspension. Pipelines survive compatible frames until suspension or teardown. A redraw always recaptures prior paint, even when uploads are zero.
- `crates/lutara-render-cpu/src/glass.rs` and `lib.rs` read the current premultiplied surface directly and own at most **4 MiB** of reduced pixels per surface (shared with bounded single-level `foreground_blur`). `CpuSurface` auto-trims scratch on glass/blur-free scenes, reallocates on >4x area shrink, and exposes `CpuSurface::trim_effects()`. `LiquidGlass` uses a minimum five-pixel frost and directional bevel highlight on CPU, and `FlutedGlass` renders ribbed attenuation and sheen without ray displacement. The GPU bends rays at a blended rounded bevel (`LiquidGlass`) or smooth cosine ribs (`FlutedGlass`) with bounded dispersion and edge lighting. Neither backend reads behind the OS window. Static fills have no clock.

## Design system and progressive customization

Lutara provides three progressive styling levels without CSS parsers, DSLs, or duplicate trees (demonstrated in [examples/customize.rs](../examples/customize.rs)):

1. **Level 1 (Defaults):** `Theme::light()` and `Theme::dark()` supply 17 semantic colors with contrast tests for selected pairs in `Palette` (`background`, `surface`, `surface_elevated`, `foreground`, `primary`, `on_primary`, `secondary`, `accent`, `on_accent`, `muted`, `border`, `border_subtle`, `focus`, `success`, `warning`, `danger`, `on_danger`), `Typography` (`caption: 13`, `body: 16`, `subheading: 20`, `heading: 28`), `Spacing`, and radii (`button_radius: 9`, `card_radius: 12`, `overlay_radius: 14`). Default component variants (`ButtonVariant::{Primary, Secondary, Outline, Ghost, Destructive}`, `ButtonSize::{Compact, Medium, Large}`, `BadgeVariant::{Neutral, Accent, Success, Warning, Danger}`) require zero manual color wiring.
2. **Level 2 (Theme & component overrides):** Customize any subtree or root using const `Theme` builders (`accent`, `surfaces`, `ink`, `borders`, `status`, `radii`, `with_palette`, `with_typography`, `with_spacing`), local `ButtonStyle` (`fill`, `foreground`, `border`, `focus`, `radius`, `padding`), and `CardStyle` (`fill`, `border`, `radius`, `padding`, `elevation`). Precedence is deterministic: `explicit component style > component variant + theme tokens > inherited parent theme > Theme::light()`.
3. **Level 3 (Advanced composition):** Layer `Card::multi_gradient`, `Card::backdrop`, `Card::liquid_glass`, `Card::fluted_glass`, `Card::foreground_blur`, and up to 4 ordered `Card::accent` entries (or emit directly to `Scene`) while preserving identical hit testing, focus, and semantic inspection.

The default scale is 28/20/16/13 logical pixels. `Theme::compact()` sets
24/18/14/12 and replaces spacing with 6/12 gaps, 12×5 button padding
and 12 card padding. Apply explicit typography and spacing afterwards.
`Palette::input_surface` and `selected_surface` derive from the palette.
`accent_ink` falls back to foreground when the accent lacks contrast on
either panel. Enabled `Button::state_fills(hover, pressed)` wins over
generic tinting, with press first. Disabled styling suppresses these fills.
The application remains responsible for contrast in custom palettes.

Glyph masks use physical scale while caret positions and layout stay logical.
Checks and chevrons sample 4×4 points per mask pixel on a physical grid.
The original distance coverage remains in use for rounded outlines.
Contact and ambient shadow lobes share one quad. Navigation rails and
breadcrumb separators add no targets. Short dialog action pairs share a row
at 320 logical pixels or wider when the layout estimate fits. Entry motion
starts on opening. Dismissal removes the modal immediately.

Glass reads earlier paint. An optional tint, then card accents and finally
children preserve label sharpness. A foreground blur explicitly isolates its
subject including children. Nested foreground layers report a fallback.
Use `ui.set_accent_budget(scene.remaining_accents())` when a manual prefix
precedes `append_ui`. Update it if the prefix changes. This aligns animation
admission with the slots still available. Silent inference from an immutable
UI reference would leave the clock out of sync. Direct scene commands remain
available without storing effect lists on every button.

## Crate boundaries

Phase 4B.1 completed the initial workspace migration (`lutara` + `crates/lutara-{core,ui,render-cpu,render-gpu,platform}`), and Phase 4E-D added the optional seventh workspace crate `crates/lutara-editor` behind `editor` while preserving zero changes to external dependency pins (`327` external registry archives in `Cargo.lock` for `0.1.0-dev.2`; `329` external pins / `336` total packages on the `dev` integration baseline) and exact public API parity. Three narrower splits were rejected earlier on evidence: splitting `lutara-text` out of `lutara-ui` (rejected due to inherent `TextEngine::append_ui` / `Ui::set_measured_view` circularity and orphan-rule wrapper bloat), moving the facade into `crates/lutara/` (rejected to preserve root Cargo/example workflows), and creating a standalone `lutara-fx` crate (rejected because FX parameters belong cleanly with `Scene` in `lutara-core` and pass implementations stay with their respective CPU/GPU renderers). Following `P5-E2` outlining (`E2-A` concrete `lutara-platform` event loop cutting downstream `native_gallery` example compile by `-82.6%` `10.61 s -> 1.85–1.89 s` and overall UI-edit release rebuild `36.12 s -> 29.69–30.11 s`; `E2-C` outlining cold UI paint arms cutting `TextEngine::append_ui` `55,119 -> 48,236 B`; `E2-B` reverted), a post-`P5-E2` **18-criteria `P5-F` reevaluation** formally retained the 7-crate acyclic DAG (`lutara-ui` `25,250 LOC` / `15.53 s`, `lutara-platform` `12.28 s`, `native_gallery` `1.89 s`), while keeping future splits contingent on measured evidence (especially the **`~12–15 s`** incremental UI-edit split trigger tracked post-`P5-E3` or clean `lutara-text` consumer isolation) rather than a predetermined target crate count ([performance methodology](performance-methodology.md)). Keep examples and internal diagnostics (`#[doc(hidden)] #[non_exhaustive]`) outside ordinary UI runtime code; see [security architecture](security.md) and [dependency policy](dependency-policy.md).

## Local accents and motion

The entry points are `Card::accent`, `Card::spring` and `Scene::accent`. The last paints the initial pose once, returns false when rejected and uses the dark theme primary when a color is omitted. Use a card for live motion and inherited colors. Accents paint in insertion order between surface and children, clipped by the ancestor. Leave room outside a card for light spill. They add no semantic node, layout size, focus stop or input target.

| Owner | Implementation and contract |
| --- | --- |
| `lutara-core/src/accent.rs` | Typed style data, validation, electric samples and an ordered scene command. Distances are logical pixels. Up to four valid layers per card and 64 accents per scene. Excess layers are skipped. Allow room in that budget for manual paint before appending UI. |
| `lutara-ui/src/ui/accents.rs`, `motion.rs`, `paint.rs` | A mounted card owns its optional layers and pose. Reuse the existing UI clock, committed geometry and scene motion bindings. Keep equivalent mounted IDs and styles in sync across layout. Clip and overlay tests precede pointer projection. |
| `lutara-render-cpu/src/accent.rs` | Rasterize the clipped field directly into the premultiplied surface, without blur scratch. |
| `lutara-render-gpu/src/accent.rs`, `accent.wgsl` | Pack extra fields beside masks. Share `vertex.wgsl` and the original 60-byte quad. A lazy fragment pipeline draws ordered contiguous runs inside the current pass. Rebind on buffer growth. No accent textures. Glass still splits passes at its own boundary. |
| `lutara-platform/src/platform.rs` | Reproject the last physical cursor at DPI changes and gate deadlines on drawable windows. The root facade re-exports public builders and hosts `src/accents.rs` for qualification. |

In 4C.2, liquid refraction combines a shallow crown with a rounded shoulder.
The shader applies an index-dependent bend, capped magnification and
grazing reflection. Crop margins include the outer dispersion sample.
`FlutedGlass::depth(0..=100)` scales the relief. Fine physical periods fade
toward zero relief. Metal reflects analytic studio bands, with roughness
controlling the transition. The mesh converts sRGB stops through OKLab
and returns to the ordinary display-encoded premultiplied scene contract.
Grain cells are physical pixels. Aura speed ranges from −4 to 4 cycles/s.
No additional texture or pipeline is required by these refinements.

### Defaults and limits

- `Electric::border()`, `Electric::calm()`, `Electric::charged()`, `Electric::storm()`, and `Electric::arc(from, to)` support `1..=3` strands (`strand_gap`), `0..=4` tapering three-interval forks (`fork_length`, `fork_energy(0..=1)`) and `detail(0..=1)`, `flicker`, optional `cool_color`, half-width `0.35..=4`, halo radius `1..=24`, intensity `0..=2`, displacement `0..=24`, and speed `0..=12` morphs/s (or finite `zap(ms)`). Slope-corrected perpendicular distance and 3-pass halo smoothing prevent comb artifacts.
- `Glow::soft()`, `Glow::neon()`, and `Glow::aura(second).third(third).animate(speed)` use hue-preserving `knee(x)` tone mapping and a C1 smooth interior SDF (`soft_interior_d`) to eliminate 45-degree corner miter creases. Dynamic aura patches `4 B` per frame while visible and stops cleanly under `reduced_motion`.
- `Light::spot(x,y)`, `Light::pointer()`, and `Light::rim(dx,dy)` combine multi-lobe specular response with smooth interior bevel lighting. Stationary pointers schedule `0` active clock deadlines.
- `Mesh::new([a,b,c,d])` and `Mesh::points(&[([x,y], color); 2..=6])` evaluate aspect-correct Shepard IDW in perceptual OKLab with `.warp(0..=1)`, optional `.drift(speed)`, TPDF `.grain(amount, size, seed)` (`0..=0.25`, `1..=16`), and quantized `.grain_animated(0..=24 Hz)`.
- `Material` provides zero-texture analytic procedural presets with matching CPU and GPU evaluators: `liquid_metal()` / `chrome()` / `gold()` / `rose_gold()` / `titanium()`, `iridescent()` / `pearl()` / `oil_slick()` / `prism()`, and `plastic(color)` / `glossy(color)` / `matte(color)` / `dished(color)` (plus optional border mode).
- `Ripple::new(x,y,ms)` expands from a normalized origin and fades. Finite durations clamp to `1..=5000 ms`. Style floats clamp to range and nonfinite scalars use the lower bound. Zero intensity or opacity disables paint.
- `Spring::default()` uses stiffness `400` (`25..=2500`), damping ratio `0.72` (`0.2..=3`), initial velocity `0` (`+-10/s`). Closed-form under-, critical, and overdamped steps preserve velocity on interruption and drive card accent/lift, checkbox feedback, Switch knob glide, and Slider thumb glide (`Ui::set_control_spring`), alongside configurable `Easing::{Linear, EaseOut, EaseInOut}` (`Ui::set_transition_duration`, `Ui::set_transition_easing`) and Overlay fade-in.
- **Admission and diagnostics:** Up to `4` valid accent layers per card and `64` accents per scene (`Scene::remaining_accents()`). Offscreen or fully clipped layers are culled before slot admission. Skipped, invalid, overflow, or over-budget events can append up to 32 lazily allocated `EffectDiagnostic` (`12 B`) entries inspectable on demand via `Scene::effect_diagnostics()` and `Ui::effect_diagnostics()`.
- **Compact core struct sizes (`lutara-core` & `lutara-ui`):** `Rect = 16 B`, `Color = 4 B`, `Palette = 68 B`, `Theme = 81 B`, `SurfaceStyle = 29 B`, `ButtonStyle = 25 B`, `CardStyle = 16 B`, `GridStyle = 75 B`, `HexStyle = 70 B`, `CellCoord = 16 B`, `CellRange = 32 B`, `HexSelection = 16 B`, `LiquidGlass = 13 B`, `FlutedGlass = 16 B`, `Accent = 128 B`, `Field = 112 B`, `Effect = 24 B`, `Paint = 64 B`, `EffectDiagnostic = 12 B`, `Ui = 1,680 B`.

## Universal surface styling, DataGrid, and HexView

Phase 4E-A generalizes visual customization beyond `Card` while preserving zero-cost ordinary controls and single-leaf virtualization for data-intensive widgets:

- **Shared `SurfaceStyle` and cold accents:** `SurfaceStyle` lives in `lutara-core` (`fill`, `border`, `focus`, `hover_fill`, `pressed_fill`, `radius`, `elevation`). `Button` (`Themed`, including `Tab`, `NavigationItem`, `Collapsible`, `Link`, `DismissButton`), `TextInput` (`TextArea`, `NumericInput`, `PasswordInput`), `Card`, `DataGrid`, and `HexView` accept `.surface(SurfaceStyle)` and store optional `.accent()`/`.spring()` layers inside cold `Option<Box<Accents>>` (zero heap allocation when unused). `TextEngine::append_ui_sync(&mut self, scene: &mut Scene, ui: &mut Ui)` automatically synchronizes `ui.set_accent_budget(scene.remaining_accents())` before painting.
- **Pull-based `DataGrid` (`crates/lutara-ui/src/ui/grid.rs`, `grid_paint.rs`):** Mounted as one Taffy leaf (`Appearance::DataGrid`) backed by an application-owned `DataGridSource`. Computes visible row/column ranges directly via O(1) uniform row math (or O(log K) sparse `GridRowHeights` overrides) and O(log C) binary search on column prefix sums, partitions frozen panes into four non-overlapping clipped quadrants, reuses a single scratch `String` per paint pass, guards the single active inline cell editor against stale `row_id`/`revision` mutations, caps disjoint selections at `16` ranges and TSV clipboard copies at `4,096` cells / `256 KiB`, and never permits per-cell effect passes.
- **Pull-based 64-bit `HexView` (`crates/lutara-ui/src/ui/hex.rs`, `hex_paint.rs`):** Mounted as one Taffy leaf (`Appearance::HexView`) backed by an application-owned `HexSource` using checked `u64` arithmetic. Issues exactly one bounded contiguous `read_range` (`<= 8,192 B`) per visible viewport (handling `1 GiB+` logical binaries without loading them into memory), places Offset, 8-byte grouped Hex, and safe ASCII (`0x20..=0x7E`, else `'.'`) cells on fixed integer coordinates using existing fonts, shares one `HexSelection` (`16 B`) across both panes, preserves untouched nibbles during hex edits, enforces read-only rejection, and caps clipboard exports at `4,096 B`.
- **Demand-driven semantics (`semantics.rs`, `accessibility.rs`):** `DataGrid` and `HexView` export summary state (`GridSemantic`, `HexSemantic`) with zero per-cell nodes and zero raw binary dumps, and accept revision-checked `Action` dispatches (`RevealCell`, `SelectCell`, `SelectRange`, `StartEdit`, `CommitEdit`, `CancelEdit`, `RevealOffset`, `SelectByteRange`) through `Ui::perform()`.

### Lifetime and work

Static layers need no clock. Visible continuous electricity, finite tracks and unsettled springs use the existing frame deadline. Elapsed time advances by supplied motion deltas. Removal drops the pose. A fully clipped card loses eligibility and can restart on remount. Reduced motion holds electricity still, parks pointer light and springs and finishes finite effects. Leaving reduced mode restarts enabled tracks. The host sleeps when no eligible work remains. This is conservative geometric visibility, without a full occlusion solver.

Electric displacement uses about one interval per two logical pixels, rounded up to 16 and limited to 32–512 intervals. Four periodic knot scales share the endpoint at the seam. Arc ends taper to zero. One field owns up to 513 floats (2052 bytes). This limits a 64-layer scene to 131328 sample bytes plus owner records. The renderer packs 72 extra bytes per layer plus those samples, at most 135936 bytes within the existing 4 MiB combined storage cap. Oversize combined uploads report an error. Static samples live with the scene and survive compatible motion refreshes. Full scene rebuilds prepare them again. Motion writes changed control words and changed sample spans. Repeated identical patches write nothing. Scale or geometry changes repack at the new viewport. Removed scene data drops with its owner. Reusable GPU buffers can retain high-water capacity until teardown. Suspension releases the accent pipeline. The backdrop and glyph limits are unchanged.

## Visualization and embedded viewports

The six crates keep their ownership boundaries. The facade's optional
`visual` module composes UI coordinates and text with the CPU crate's
`canvas` path preparation. Both renderers consume the same clipped, antialiased
coverage in painter order. There is no dependency from the GPU crate to
the CPU crate. This reuses tiny-skia even for a Vulkan chart. Ordinary
rectangles, gradients, materials and images still use `Scene` directly.

- Compose `Affine` in call order. Map world coordinates to logical positions
  before rasterization. Use the current physical scale in `Canvas::new`.
  Clip rectangles, strokes and dashes use view units. Scoped transforms affect
  path geometry. Text and decoded images remain axis-aligned scene layers.
  Reprepare a `PreparedPath` after geometry, stroke, clip, transform or scale
  changes. Changing paint color alone can reuse coverage. Hit tests use the
  prepared mask, or invert the transform for application spatial queries.
- Limit a path to 8192 verbs and a canvas to 3 MiB of aligned mask payload
  including masks already in the scene. This is inside the existing 4 MiB
  renderer limit. A full-size diagonal can still cost a full bounding box.
  Check `DrawError`, subdivide or simplify before drawing again. Don't retain
  an unbounded history of prepared masks. `ImageSlot` holds one fitted revision
  up to 512² RGBA8. Advance the asset revision on source changes.
- `plot::Samples` expects nondecreasing finite X. Search both visible endpoints
  then scan that interval, retaining first, low, high and last in source order
  per column (up to 2048 columns). Implement optional `RangeSummaryProvider`
  (`envelope_with_summary`) so 1M+ sample sources summarize in O(columns)
  without full scans for supported columns. Verify extrema and original indices against the raw series. Scatter
  accepts at most 8192 preselected points. Heatmaps visit at most 16384 visible
  cells. `Stream` caps storage at 1048576 pairs per channel, drops old samples
  and coalesces changes through `take_dirty`. Pause stops acceptance.
- `visual::Pointer` owns a gesture until release or cancellation. `Ui::drawing`
  associates at most 512 selectable visible subjects with a live card, and
  `Ui::attach_drawing` exports them through `Ui::export_hierarchy()` and
  `AccessKitBridge` (`AkRole::GraphicsObject`) with revision-checked
  `Action::{SelectSubject, ActivateSubject}` routing.
- `workspace::Dock` supports 5-zone directional splits (`DockZone`,
  `DockAction::SplitDock`), `FloatingPanel` detachment, and `WorkspaceLayout`
  active panel focus and cross-window panel moves (up to 127 groups/splits,
  depth 12, 256 panel IDs). `run_cpu_windows` and `run_gpu_windows` multiplex
  up to 16 predefined descriptors through one waiting native event loop;
  `run_gpu_windows` shares one compatible Vulkan `SharedGpuContext` device and
  queue across open windows with per-window surfaces and independent teardown.
- Optional `crates/lutara-editor` (enabled via `editor` or `visualization`, zero
  extra external dependencies) provides application-owned models for multitrack
  `TimelineState` + cubic Bézier curves, `NodeGraphState`, `PropertyInspector`,
  `SceneHierarchy`, `CommandRegistry` + `HistoryTransaction`, `GizmoState` +
  `Input::Pen`, `ThumbnailCache`, and `LinkedSession`.
- Bounded `CustomMaterial` (`ShaderSpec <= 16 KiB`, `ShaderUniforms = 256 B`,
  max `8` per scene, dynamic `512 B` uniform offsets, validation error scope,
  max `16` cached GPU pipelines, deterministic CPU fallback) and
  `ExternalSurface` (`<= 4` per scene, zero-copy Vulkan `TextureView` on shared
  device, honest CPU RGBA fallback, explicit `SurfaceCapabilities`/`ColorSpace`
  reporting) extend customization without exposing `wgpu` types publicly.

GPU caches compare each 288 B shader block and 32 B surface transform before
writing. The scene caps of eight custom and four external slots also bound
these mirrors. Producers must advance surface revisions on replacement.
Keep source trust and runtime cost separate from WGSL validation. Validation
cannot bound fragment work or promise reasonable execution time.

### Unrestricted customization and window chrome contracts

Phase 4D.0 keeps the same 7 acyclic crates (`0` new external crates,
`#![forbid(unsafe_code)]`) while allowing applications to replace component
geometry, per-state styling, icons, typography, layout, scrollbars, cursors,
window chrome, and optical glass tuning purely through public APIs:

- **Headless & custom composition:** `Custom` / `CustomPaint` (`Role::Custom`)
  shares Lutara's focus, keyboard/pointer dispatch, hit-testing, semantic
  `value`/`checked`/`selected`, `sensitive` redaction, and `AccessKitBridge`
  (`AkRole::GenericContainer`). `Stack` layers children along Z with
  topmost-first hit-testing; `CustomLayout` executes a caller `LayoutSolver`
  during `Plan::solve` and drops it immediately with zero retained closures.
- **Application-owned vector icons & typography:** `VectorIcon` (`lutara-core`)
  parses SVG path data (`from_svg_path`, capped at `MAX_VECTOR_OPS = 256`) and
  exposes `IconProvider` / `IconRegistry` without bundling icon packs. Analytic
  SDF/winding rasterization in `lutara-ui` reuses a bounded cache (`64` entries
  / `128 KiB`). `TextStyle` (`family`, `weight`, `italic`, `line_height_px`)
  and `TextEngine::load_font` accept application-provided fonts at runtime with
  graceful fallback to the default font.
- **Capability-based window chrome & cursors:** `WindowDecorations`
  (`Native`, `Borderless`, `Custom(WindowChrome)`), `WindowAction`,
  `CursorIcon` (14 variants), and `ChromeCapabilities::for_target_os()` live in
  `lutara-core`, while `lutara-platform` wires `run_window_with_chrome` /
  `run_cpu_window_with_chrome`, edge drag/resize hit-testing, and change-only
  `window.set_cursor(...)` (zero idle work). Platform-specific features not yet
  qualified (Windows Snap Layouts, macOS traffic lights) report `false` honestly.
- **Independent optical controls & styling:** `LiquidGlass` exposes independent
  `specular`, `edge_absorption`, and `rim_width` (bit-identical at defaults)
  across WGSL and CPU fallback, alongside per-state `ButtonStyle` and
  `ScrollbarStyle`.

### Optional surface rendering

`viewport-3d` supports up to `MAX_VIEWPORTS = 4` optional placements per scene
with at most 2048² total logical pixels. Before allocating, check the physical
dimensions (2048 per side) and aggregate device resources plus one temporary
packing vector against 40 MiB. Count 8 B per pixel for color and depth,
power-of-two vertex and index buffers and 128 B per slot for transform and
two overlay colors. Release shrinking slots before growing others. Packing
uses at most 1.75 MiB at a time. CPU rendering uses the opaque background.
Vulkan draws shaded triangles, optional wire coverage and a selected triangle
into each depth-tested viewport before ordered composition. Wire coverage
uses the same buffers as storage, screen-linear barycentrics and derivatives.
Full silhouette antialiasing remains open. `Viewport::pick` uses chunk bounds
built by `Geometry` for meshes above 2048 triangles. No multisampling
or readback target is required for picking. The CPU mesh holds at most 65536
vertices and 393216 indices by capacity. Keep its Arc stable for camera changes.
Target replacement drops the old views first. Removal on scene rebuild,
suspension and teardown release the renderer owner. Driver-internal staging,
in-flight GPU work, host allocation overhead and physical residency are separate.

## Phase 4F development

The [catalog](component-catalog.md) maps recipes to ordinary controls.
`crates/lutara-ui/src/ui/composites.rs` assembles groups. Direct numeric drafts live
in the row builder until layout. The app owns validation and committed values.
`lutara-editor` adds viewport diff rows and gradient stop controls. Optional
`visual::Chart` emits existing rectangle commands. No extra graph edge, renderer,
animation clock or overlay stack. Keep [builder conventions](api-design-guidelines.md)
and use the existing primitives directly for alternate labels or layouts.

## Unreleased 4F picker contracts

The UI crate owns `src/pickers.rs`. DatePicker and MultiSelect build existing rows, columns, buttons and checkboxes. The app owns the committed snapshot. No renderer or dependency changes.

## Post-dev.5 ownership

Gregorian date limits and app proposals live in `lutara-ui/src/pickers.rs`. Day
metadata stays with the themed button and the existing resolved layout. The
ordinary dispatcher moves focus and the semantic tree reports selected dates.
The renderer does not receive calendar-specific commands.

The GPU renderer owns its mapped readback buffers and retained packed masks.
Capture unmaps after normal and error returns. Unchanged mask bytes reuse
the existing upload while color changes can still update the packed quad.
The readback test covers a rejected capture followed by reuse of that buffer.

## Attributed notes (unreleased)

The application owns a `RichDocument`. A snapshot covers at most 16,384 UTF-8
bytes and 256 adjacent, coalesced runs. A fresh shared identity invalidates
proposals after every commit, undo and redo, including a return to equal text.
History retains up to 16 previous or future snapshots combined, plus the current
document. Form-sized edits scan the new graphemes to handle joins across a splice.
The field shares immutable runs and takes its usual text snapshot. Large documents,
persistent formats, rich clipboard interchange and collaborative revisions are outside this contract.

The same cosmic-text spans drive measured caret stops, wrapping and paint. Run
weight and italic depend on available font faces. Each run inherits missing
attributes. Selection replacement takes the first selected style and insertion
inherits the preceding style, or the first at offset zero. The agent and AccessKit
receive ordinary multiline text. Screen-reader transport of formatting is open.
A read-only target still permits selection and copy. Programmatic history commands
belong to the app. Undo restores content and styles, with the field's current caret
clamped to the new value.

The multi-window coordinator selects a live desktop by window ID before
forwarding native drops. Each desktop routes the proposal through its own Ui.
Real desktop delivery is a separate qualification requirement.

### Development layout reuse after dev.5

A submitted view always remounts its data and checks scoped identities.
A plain root column can reuse the last committed rectangles by position
when bounds, effective padding, gap, count and per-position heights match.
Explicit widths, wrapping, intrinsic measurements, visual leaves, nested
groups, custom layouts and non-default flow settings take the full solve.
No solver tree is retained. Each installation still refreshes semantic
targets and reconciles focus. The caller should skip unchanged submissions.

Measured fields try the same position, then search by scoped ID on reorder.
Caret stops are relative to the field. Moving a field keeps its stops only
when the engine, style, kind, value, attributed runs and effective multiline
width match. This reuse does not share document contents between editors.
The CPU renderer still redraws the ordered scene. PPM output fills an exact
RGB row and keeps the opacity check before writing any header.

## Architectural Decision Ledger

Concise record of verified architectural decisions preserving `#![forbid(unsafe_code)]`, backend independence, and evidence-driven crate boundaries (detailed forensic audits live in gitignored `research/reports/`):

| ID | Date | Decision | Status | Primary Evidence & Guardrails |
| --- | --- | --- | --- | --- |
| `ADR-001` | 2026-12-12 | Backend-neutral 2D `Scene` boundary + stock `wgpu`/`winit`/`tiny-skia`/`cosmic-text`/`taffy` under `#![forbid(unsafe_code)]` | **Active** | Phases 1–3J & 4A–4F (`329` locked external pins, zero third-party types in public UI API). |
| `ADR-002` | 2026-12-13..16 | Acyclic `7`-crate workspace (`lutara`, `core`, `ui`, `editor`, `render-cpu`, `render-gpu`, `platform`) evaluated across 18 `P5-F` criteria | **Active (Reconfirmed 2026-12-22)** | Retained post-`P5-E2` (`-82.6%` example compile), post-`ce0948f` (`-80.6%` local incremental override), and post-Rune `6d6ee55d6` audit (rejecting Rune's 143-member split). |
| `ADR-003` | 2026-12-16 | Bounded DX12/Vulkan `m3_16k` policy (`MemoryHints::Manual(4..8 MiB)`, `max_non_sampler_bindings <= 16_384`) | **Active (`dev` / `0.1.0-dev.4+`)** | `P5-P0` DX12 offscreen & 50-reopen checks (`0` leaks, `0` RGB parity delta); Console Session `1+` physical presentation remains open. |
| `ADR-004` | 2026-12-22 | **Strategy B** after Rune `6d6ee55d6` re-audit: keep stock `wgpu`/`naga`/`winit`/`taffy`/`cosmic-text`/`accesskit`/`arboard` + `#![forbid(unsafe_code)]`; selectively adapt safe-Rust lifecycle, rendering, and build-hygiene techniques; defer optional direct native backends (`Strategy C`) strictly to `P5-R9`; reject full first-party GPU HAL, WGSL compiler, windowing/OS FFI, layout, text, codec, and crypto/TLS rewrites (`Strategies D & E`) | **Active, Implemented & Hardened on `dev` (`b8e9784`..`ecacdc3` -> `97dd92c`..`881985c` -> `099dd36` / `f714ca1`)** | Forensic read-only audit of `anomalyco/rune@6d6ee55d6` plus verified `EXP-1..EXP-5` landing and pre-dev.6 hardening on `dev`: 28 B compact glyphs (`glyph.wgsl`) + `Arc<[u8]>` mask dedup (`quad_index_map` update guard), 64-slot `SpatialTable` (`@group(0) @binding(2)` + overflow reset), `StagedShrink` FSM, `ResourceLifecycle`/`RestTier` (`release_gpu_when_minimized` + minimized/occluded restore guard), `>= 4`-byte WGSL entry points + immediate post-PSO `drop(module)`, pure-hover `CursorMoved` coalescing, 2-frame primed `CpuSurface::render_incremental` wired into `SoftPresenter::draw` with Frame-1 skip & 8-byte `Fnv` `DamageState::blob_hashes` ABA protection, `drm-client-id:` deduplication (`14.54 MiB` flat Intel DRM), `src/capture_isolation.rs` (`45` SHA-256 manifests / `584` files), and scratch `0.1.0-dev.6` `--verify-extract` offline 7-crate preflight (`644,206 B` total). Remote CI `51121676722`: **`7/7` `success`** (incl. `macos-15-intel` after `f714ca1` fixed `macos-26-arm64` timeouts); Security `51121676579`: **`4/4` `success`**. Track `winit 0.31` (`objc2 0.6`/`dispatch2`) to resolve macOS `dispatch 0.2.0` without custom FFI. |
| `ADR-004` (Reconfirmation) | 2026-12-28 | Reconfirm **Strategy B** after Rune `de13db62e` (`+856` commits from `6d6ee55d6`) and Blood `92cc1e5db` (`v0.0.24`/`v0.0.25`/`dev`, MIT) audits; `ADOPT`/`ADAPT` safe-Rust Batches A/B/C (`e07174e..8deed72`); **`DEFER`** `Node` compaction (`432 B`); **`REJECT`** Blood runtime/FFI/`wyhash` and Rune direct-HAL/WGSL/OS FFI rewrites | **Local branch `perf/phase5-rune-blood-optimization` (`8deed72`)** | `rune-gpu` grew `+15,644` LoC / `+105` `unsafe` (`903->1008`) while `tools/shader-precompile` still retains `naga 30.0.2`; Blood `pkg/gpu` is simulator-only with C/ObjC UI FFI. `Node` measured breakdown (`Node=432 B`, `LeafNode=384 B`, `Appearance=160 B`, `Theme=81 B`, `ElementId=80 B`) leaves boxed variants `>= 282 B` with extra heap churn, so kept unboxed. `Cargo.lock` byte-identical (`329` external pins, `0` unsafe). |
| `ADR-004` (Stability Closure) | 2026-12-29 | Hardening pass over Batches A/B/C (`460626d`, `4dfcb23`) and `RUSTSEC-2026-0724` lockfile fix (`0c513c6`) keeping `7` crates, `329` external pins, `#![forbid(unsafe_code)]`, and `< 1,500` LOC per `.rs` file | **Local branch `perf/phase5-rune-blood-optimization` (`0c513c6`)** | Hard caps (`40 MiB` viewport scratch, `32 MiB` external RGBA FIFO), monotonic presenter error tokens, `quad_index_map`/`prev_masks` mirroring, `frame_cleared`, `Wake::Accessibility` bounds sync, and `zbus`/`zbus_macros` `5.19.1` (`Cargo.lock` SHA-256 `0ede29deb967547893c5396a3371d5df9d50761e3981e70866f9c33dcedd7240`). `152` `.rs` files in `src/` and `crates/`, `89,430` LOC (max `1,478` LOC in `crates/lutara-ui/src/text.rs`). |
