# Phase 0G · Advanced visualization

## Viewport behavior

- GPUI's fixed row arithmetic and variable-height SumTree are distinct approaches. Slint uses row measurement and scroll anchors, Makepad recycles viewport entries, and wxDragon asks the native virtual control to request Rust model values. The wxDragon sample keeps all model data and scans its filter independently of paint. GPUI's table example virtualizes rows. Rune has a concrete horizontal column plan with prefix offsets and pinned/frozen bands as well as row demand. [Cross-framework comparison and pinned source checks](06-architecture-comparison.md) · [GPUI lists](05-gpui-audit.md#layout-styling-input-and-large-data) · [Rune table](04-rune-audit.md#lifecycle-state-layout-and-components)
- Start with fixed row/column extents where practical. Extend to measured variable height using a cumulative index only when required by real workloads. Keep stable row/cell keys across filtering and sorting, with edit, focus, selection and accessibility state separate from recycled paint elements. Cap overscan by viewport dimensions and/or cell budget, retain only needed pinned/frozen bands, expose logical row/column counts and verify focus after an offscreen move. Bounded mounted cells may reduce allocation and paint effort. Model size, sorting, indexes and decoding remain independent costs. [Benchmark workloads](../../docs/foundation-summary.md#phase-1-targeted-validation)

## Charts, surfaces and windows

| Workload | Candidate boundary and trade-off |
| --- | --- |
| Hex view and large editable table | Independent model access plus a two-axis viewport, stable keys and visible cell changes. Validate keyboard selection, frozen columns, editable cells, copy/paste and focus/semantic targets. |
| Heatmaps, waveforms and charts | Use ordinary 2D scene operations, a bounded custom drawing API and an application-owned data feed. Measure per-visible-pixel aggregation and batched visible data updates against false detail loss and update latency. |
| Optional interactive surface | Start with an explicitly bounded color/depth pass composited at a predictable scene position. Share device and appropriate resources with 2D. Account for target resize, picking, DPI, clipping/transparency, MSAA/resolve, offscreen readback and GPU submissions. Keep the 2D configuration usable without the 3D feature. |
| Docking and multiple windows | Model pane identities independently from attachment to a window, then validate cross-window focus, scale and resource sharing. wxDragon's AUI shim demonstrates an optional delegated integration. Platform parity and app-specific dock workflow remain open. |

Makepad is the clearest example of 2D and 3D sharing drawing infrastructure with lazy depth. Slint's example embeds a GPU-produced texture. Rune implements frame composition and documents an effect-slot example. GPUI's canvas and surface paths verify 2D extension and composited imagery, with reusable 3D scene unverified. wxDragon offers app-managed GL alongside native custom drawing. These motivate a bounded custom surface and conformance experiments. [Makepad rendering](02-makepad-audit.md#rendering-shaders-text-and-memory) · [Slint extensibility](01-slint-audit.md#scheduling-builds-testing-and-extensibility) · [Rune composition](04-rune-audit.md#rendering-shaders-and-text) · [GPUI scene](05-gpui-audit.md#scene-backends-shaders-and-resources) · [wxDragon rendering](03-wxdragon-audit.md#rendering-and-resource-costs)

Phase 2 establishes the 2D boundary. Phase 4 owns virtualized components, docking, multiple windows and optional 3D. kiviTuner supplies application data, calibration and device operations outside the framework. [Roadmap](../../ROADMAP.md)
