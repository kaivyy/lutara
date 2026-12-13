# Lutara Architecture

Lutara is structured as a single crate (`lutara`) with strict internal module boundaries and `#![forbid(unsafe_code)]`. Public UI types expose no third-party layout, text, windowing, accessibility, clipboard, or graphics backend types.

## Module Ownership Map

| Module(s) | Feature gate | Responsibility |
| --- | --- | --- |
| `src/lib.rs` | Always on | Public typed API re-exports, `#![forbid(unsafe_code)]`, and non-Linux feature compile guards. |
| `src/ui/` (`mod.rs`, `layout.rs`, `flow.rs`, `components.rs`, `choices.rs`, `slider.rs`, `text_input.rs`, `forms.rs`, `scroll.rs`, `overlay.rs`, `visual.rs`, `navigation.rs`, `motion.rs`, `input.rs`, `semantics.rs`, `paint.rs`, `*paint.rs`) | Always on (paint modules gated on `cpu-headless` or Linux `desktop-gpu`) | Typed builders, composite scoped identity (`ElementId`), private Taffy flex resolution, fixed-extent `List`/`Table`/`ScrollArea` mounting, shared grapheme/BiDi editor, stacked `Overlay` management, event dispatch, motion clock, semantic tree export, and ordered `Scene` assembly. |
| `src/style.rs` | Always on | Light/dark `Theme`, `Palette`, `Spacing`, `Typography`, button variants, and label tones. |
| `src/image.rs` | Always on | Immutable shared straight-alpha `RgbaImage` (`1..=512` pixels per side, `Arc<[u8]>`). |
| `src/scene.rs` | Always on | Backend-neutral ordered 2D `Scene` (`Solid`, `Effect`, `Glyphs`, `Image`, clips), `Rect`, `Color`, `Gradient`. |
| `src/text.rs` | `cpu-headless`, Linux `desktop-gpu`, or Linux `desktop-cpu` | Single `TextEngine` wrapping `cosmic-text` (`FontSystem`, `SwashCache`), grapheme/ligature caret stops, runtime fallback fonts, and bounded mask reuse. |
| `src/cpu.rs` | `cpu-headless` (enabled by `desktop-cpu`) | `CpuSurface` using `tiny-skia` (`Pixmap`, source-over fills, clips, masks, rounded gradients/shadows) and P6 PPM export. |
| `src/gpu/` (`mod.rs`, `quad.wgsl`, `offscreen.rs`) | Linux `desktop-gpu` | `Renderer`: single instanced `wgpu` quad pipeline (`60 B` per quad record), packed grayscale mask buffer, bounded surface recovery, and explicit offscreen readback tests. |
| `src/soft.rs` | Linux `desktop-cpu` | `SoftPresenter`: bridges `CpuSurface` to `winit` via `softbuffer` (`RGBA8` -> `0x00RRGGBB`) with zero-size guard, buffer reuse, and unchanged-scene raster skip. |
| `src/platform.rs` | Linux `desktop-gpu` or `desktop-cpu` | Unified `Desktop<A, P, R: Presenter>` `winit` event loop handling logical coordinates, DPI scaling, IME preedit/cursor area, keyboard shortcuts, redraw coalescing, and sleeping idle behavior. |
| `src/clipboard.rs` | `native-clipboard` | Private `LazyClipboard` (`arboard =3.7.0` X11 text), zero threads until first Copy/Cut/Paste, clean teardown on `Drop`. |
| `src/accessibility.rs` | Linux `accessibility` | Strictly opt-in `AccessKitBridge` + `LinuxAccessibility` translating `SemanticTree` + `Ui::perform` on demand via `update_if_active` with `O(mounted)` `NodeId` mapping. |

## Core Architectural Invariants

1. **One committed tree and shared geometry:** `Ui` keeps a single resolved source-ordered node array (`Layout`). Input hit-testing, focus traversal, ancestor clipping, scroll reveal, overlay stacking, semantic inspection, and `Scene` emission all read those exact committed bounds.
2. **Private low-level layout solver:** [src/ui/flow.rs](../src/ui/flow.rs) implements Taffy `0.15.1`'s low-level traits over Lutara's arrays (`std` and `flexbox` only, defaults off, no `TaffyTree`). Temporary solver indices and at most `2` scalar width measurements per leaf are discarded immediately after each solve.
3. **Application-owned state:** Widgets never hold duplicate application truth. Dispatch proposes changes keyed by scoped `ElementId`, and apps accept or ignore proposals cleanly on the next `set_view` / `set_measured_view`.
4. **Demand-driven semantics without duplicate trees:** `Ui::export_hierarchy()` constructs a structured `SemanticTree` only when called (including `Role`, label, bounds, states, `CollectionItem` row/column/header relationships, `Target` revision tokens, overlay layers, and redacted password fields). `AccessKitBridge` reuses `SemanticTree` only after AT-SPI activation (`request_initial_tree() -> None`, lazy `update_if_active`).
5. **Event-driven scheduling:** `ControlFlow::Wait` parks the platform loop with zero periodic polling or background redraw loops. Timed deadlines (`Tooltip`, active `Spinner`, button fill fade) schedule strictly while visible and cancel immediately when paused, hidden, or under `reduced_motion`.

## Bounded Caches and Resource Caps

| Resource | Cap / Policy | Invalidation & Teardown |
| --- | --- | --- |
| Glyph mask cache (`TextEngine`) | `512` entries and `256 KiB` payload | Exceeding either clears the map (`HashMap::clear`); large glyphs bypass cache; existing scenes hold `Arc<[u8]>` safely until replaced. |
| Image payload (`RgbaImage` / scene) | `1..=512 px` per side, `2 MiB` scene image budget | Shared `Arc<[u8]>` ownership; unchanged image prefixes avoid Vulkan re-uploads; released on scene drop. |
| GPU upload streams (`src/gpu/mod.rs`) | `4 MiB` quads (`60 B`/quad) and `4 MiB` masks | Device buffers grow by powers of two within cap; `uploaded_viewport` + dirty flag suppress all uploads (`0 B`) on unchanged expose frames. |
| CPU pixel surface (`CpuSurface`) | `4 * 1024 * 1024` pixels (`16 MiB` backing max) | Single reused `Pixmap` per surface; released on window close / drop. |
| Solve-local layout memoization | At most `2` measured width entries per leaf per solve | Discarded immediately after `Layout::resolve` completes; cross-view forced rebuild optimization deferred to Phase 5 metrics. |
| Virtualized collections (`List` / `Table`) | Fixed-extent arithmetic mounting only intersecting rows + header | Unmounted records produce zero layout nodes, zero semantic nodes, and zero GPU quads (`5` rows + viewport across `1,000,000` logical rows). |

## Phase 4 FX Boundary Readiness

All rendering passes consume `Scene` commands (`src/scene.rs`) without exposing `wgpu` types to components. Future Phase 4 advanced visual effects (opening with the targeted read-only audit of pinned `Rune` at `e1d68b5b3cc52b1a8ad1bbb4c1a4ecc14d9084d0`) can extend internal `Scene` / `gpu` passes under strict lazy allocation, bounded intermediate texture lifetimes, and explicit CPU fallback policies without altering public UI builders or logic-only builds.
