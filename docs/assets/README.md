# Curated Showcase Assets

These PNG captures are committed byte-for-byte from the verified Lutara Phase 3H, Phase 3I, and Phase 3J captures. No post-processing or metadata chunks (`tEXt`, `zTXt`, `iTXt`, `eXIf`, `tIME`) are present.

| File | Viewport | Renderer | Source Fixture | SHA-256 |
| --- | --- | --- | --- | --- |
| `shell-light.png` | `928 x 704` | CPU headless (`tiny-skia` + `cosmic-text`) | `examples/shared/showcase.rs` (light wide shell + lake study) | `f89e847a7f4657a1c0cc657895a48b3ddfdc65b5044d2e094a885a75d2317268` |
| `shell-narrow.png` | `428 x 760` | CPU headless (`tiny-skia` + `cosmic-text`) | `examples/shared/showcase.rs` (dark narrow responsive tabs) | `0c40fd828b0378e598930874f977a2ba3617d8b41f5fdeefe550979e34bc1feb` |
| `shell-effects.png` | `928 x 704` | Intel UHD 630 Vulkan offscreen (`wgpu`) | `examples/shared/showcase.rs` (gradients, elevation, active spinner) | `6ee412be5fc20e155a7166683a6bff749128bfe3eae5105fb15403c6b3dd6593` |
| `archive-dark.png` | `528 x 646` | CPU headless (`tiny-skia` + `cosmic-text`) | `examples/shared/advanced.rs` (dark multiline notes, password redaction, virtual list, select) | `673895aed994f5792b04b8d447464103b66dab91ad4999df323cc48741` |
| `arabic-fallback-light.png` | `620 x 500` | CPU headless (`IBMPlexSans` + external `NotoSansArabic`) | `examples/shared/arabic.rs` (contextual joining, harakat, RTL, BiDi, masked password) | `8e07a302b309976aa5e75c6afb2964e99dc2d61dd859b1a4bb445e8b5bd92ab4` |
