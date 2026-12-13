# Phase 0G · Dependency and build analysis

## Static cost centers

| Reference | Verified inputs at the pin | Inferred cost to isolate |
| --- | --- | --- |
| Slint | UI compiler reachable from code-generation helpers and macros. Renderer/backend variants and optional Qt native build. [Build evidence](01-slint-audit.md#scheduling-builds-testing-and-extensibility) | Host compiler graph, generated Rust invalidation, renderer feature fan-out and native development tools. |
| Makepad | Script-facing platform and shader compiler, build-generated metadata and icons, default widget families and target HAL branches. [Build evidence](02-makepad-audit.md#build-costs-and-headless-testing) | Default families versus a small app, generator changes versus normal local edits, duplicate shader/toolchain work. |
| wxDragon | bindgen/libclang, CMake, C++17 shim, static wxWidgets, system link directives and image/printing options. [Build evidence](03-wxdragon-audit.md#build-and-test-constraints) | Native archive size, linkage and SDK costs. An app edit and a C header change have different rebuild scope. Prebuilt behavior remains unverified. |
| Rune | GPU, text and windowing remain declared with defaults disabled. Local patches, optional kit/media, build-generated shaders/constants and bundled shader binaries. [Build evidence](04-rune-audit.md#build-dependencies-and-provenance) | Feature unification and rebuild spread, generator and first-use shader costs, version/fork duplication and embedded bytes. |
| GPUI | Core contains scheduler, macros, text/layout, image/SVG and other dependencies. OS crates select their own native resource or shader tools. [Build evidence](05-gpui-audit.md#dependency-build-and-provenance) | Target-specific linking, broad default image codecs, generated shader declarations, fonts and native compiler packaging. |

A dependency declaration is **VERIFIED** for its source target and feature predicates. A runtime node count or size saving is **UNVERIFIED** until the intended roots, unified features, target, profile, compiler, artifact and linked native components are recorded. Source compile units, host and target packages, packaged distribution bytes and libraries loaded at runtime answer different questions. Runtime shader/pipeline startup belongs to a separate measurement interval.

## Proposed dependency boundaries

| Kind | Proposed boundary and evidence |
| --- | --- |
| Mandatory runtime | Rust core behavior, layout, semantics and text contracts are required capabilities. Candidate layout and shaping libraries enter the core only if justified by the minimal app and headless feature graphs. [Candidate review](14-dependency-candidates.md) |
| Optional runtime | GPU renderer, CPU raster backend, optional 3D, and extra codecs/effects are separately evaluable features or targets. A CPU-only Linux workflow should avoid resolving GPU compilation units into its artifact. [Renderer profiles](07-rendering-comparison.md#target-specific-wgpu-feature-experiment) |
| Platform-specific | Desktop window/input, clipboard, accessibility adapters, surface backends, compiler redistributables and native libraries. Semantics and core event types remain usable in GPU-free tests. |
| Development-only | Virtual clock/input harness, CPU golden-image runner, inspectors, asset fixtures and shader checks. Include tools in development cost accounting. |
| Benchmark-only | Fixture generators, benchmark harness, trace capture/export tools, Tauri/WebView comparison runner and power instrumentation. Record separate build and package costs. |

Proposed Phase 1 cuts are logic/tree, CPU raster, desktop GPU by target, combined fallback if proposed packaging needs both, and GPU plus optional 3D. For each compare minimal and default features and resolve target and host dependency graphs separately. Record duplicate versions, build scripts, procedural macros, target cfgs, SDK/compiler downloads or requirements, embedded data and generated output invalidation. Measure cold and first pipeline time independently, then attribute clean, no-op, app edit, UI-core edit and shader edit costs. Release size needs stripped binaries, dynamic dependencies and distributable package totals. Existing manifests remain research evidence. [Methods and workload parity](../../docs/foundation-summary.md#phase-1-targeted-validation)
