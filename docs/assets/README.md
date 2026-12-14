# Curated Showcase Assets

All images in this directory are rendered directly by Lutara from verified repository fixtures with no AI-generated mockups, HTML imitations, or post-capture visual edits. Original lossless evidence remains separately preserved in the local ignored qualification archives (`research/reports/phase-4d0-evidence/` and `research/reports/phase-4e-refinement-evidence/`).

## Phase 4D.0 and Final 4E Curated Showcase (`docs/assets/showcase/`)

Encoded as 100% pixel-identical lossless WebP (`method=6`, zero EXIF/XMP metadata) from Intel UHD Graphics 630 Vulkan offscreen captures (`1280 x 800`):

| File | Viewport | Size | Renderer | Source Fixture | SHA-256 |
| --- | --- | ---: | --- | --- | --- |
| `showcase/modern-productivity.webp` | `1280 x 800` | `37,214 B` | Intel UHD 630 Vulkan offscreen | `Phase 4D.0 (src/phase4d0.rs)` | `535c5b4f83d63ab8786cbabba0853bac1269c9efe7a1e6801386d5b7bbefb55e` |
| `showcase/flat-minimalist.webp` | `1280 x 800` | `26,252 B` | Intel UHD 630 Vulkan offscreen | `Phase 4D.0 (src/phase4d0.rs)` | `981db408e5e4a963f3c53c1ba3abef54dba59aad7914090795ac63767d37037f` |
| `showcase/custom-synth-rack.webp` | `1280 x 800` | `23,608 B` | Intel UHD 630 Vulkan offscreen | `Phase 4D.0 (src/phase4d0.rs)` | `de399cd84104d57f4467d0914db9274d517b80cf7bf1d752918349296f0b5a5e` |
| `showcase/clear-optical-glass.webp` | `1280 x 800` | `234,492 B` | Intel UHD 630 Vulkan offscreen | `Phase 4D.0 (src/phase4d0.rs)` | `e72b21da6fc164f2616e64833473a3ef19765a91c70da1cb6d1316025aa83609` |
| `showcase/luxury-metallic.webp` | `1280 x 800` | `79,058 B` | Intel UHD 630 Vulkan offscreen | `Phase 4D.0 (src/phase4d0.rs)` | `efaf805fdb4f396165c36e8dd05438120b20c8d7968e3a078b4a6439581e721e` |
| `showcase/windows-inspired.webp` | `1280 x 800` | `33,944 B` | Intel UHD 630 Vulkan offscreen | `Phase 4D.0 (src/phase4d0.rs)` *(appearance demo, not native Windows)* | `9531b5377986a58a887537aba609aea9b7eb1b613a8771af73c3f993a8ef04c8` |
| `showcase/macos-inspired.webp` | `1280 x 800` | `51,096 B` | Intel UHD 630 Vulkan offscreen | `Phase 4D.0 (src/phase4d0.rs)` *(appearance demo, not native macOS)* | `f21d05deaf0d6f52a4d87faef74ef1cc01e93cc21e75315f0caeb7bd4b6b8d39` |
| `showcase/futuristic-expressive.webp` | `1280 x 800` | `80,306 B` | Intel UHD 630 Vulkan offscreen | `Phase 4D.0 (src/phase4d0.rs)` | `8b457ce5fc9aa0c06dce214c8aa03db7ffc7e3ee5df06c6ba0cba3766aaedd69` |
| `showcase/advanced-chart.webp` | `1280 x 800` | `37,298 B` | Intel UHD 630 Vulkan offscreen | `Final 4E Refinement (src/phase4ed.rs)` *(synthetic series)* | `4d446088bf5153fe495e2cbba9e71c595f78de192a55811896db898f35eadc73` |
| `showcase/node-graph.webp` | `1280 x 800` | `32,422 B` | Intel UHD 630 Vulkan offscreen | `Final 4E Refinement (src/phase4ed.rs)` *(synthetic demo graph)* | `00f7edc4593034bdd408ca6620c28e69ab8e573a19744603f6cfec60f15b1d6a` |
| `showcase/motion-timeline.webp` | `1280 x 800` | `35,004 B` | Intel UHD 630 Vulkan offscreen | `Final 4E Refinement (src/phase4ed.rs)` *(synthetic demo tracks)* | `302319bd8ced9302990b42cd77c86f299ab40f8ed3a583622694eccd395ecb0f` |
| `showcase/viewport-3d.webp` | `1280 x 800` | `191,044 B` | Intel UHD 630 Vulkan offscreen | `Final 4E Refinement (src/phase4ed.rs)` *(procedural surface mesh)* | `b1ca62d9648616888ceb5a1c574e86ae0e1ff1f8c791ddbd91adb04cbe914521` |

## Earlier Foundation Captures (`docs/assets/`)

Committed byte-for-byte from verified Phase 3H, Phase 3I, and Phase 3J captures with zero ancillary metadata chunks (`tEXt`, `zTXt`, `iTXt`, `eXIf`, `tIME`):

| File | Viewport | Renderer | Source Fixture | SHA-256 |
| --- | --- | --- | --- | --- |
| `shell-light.png` | `928 x 704` | CPU headless (`tiny-skia` + `cosmic-text`) | `examples/shared/showcase.rs` (light wide shell + lake study) | `f89e847a7f4657a1c0cc657895a48b3ddfdc65b5044d2e094a885a75d2317268` |
| `shell-narrow.png` | `428 x 760` | CPU headless (`tiny-skia` + `cosmic-text`) | `examples/shared/showcase.rs` (dark narrow responsive tabs) | `0c40fd828b0378e598930874f977a2ba3617d8b41f5fdeefe550979e34bc1feb` |
| `shell-effects.png` | `928 x 704` | Intel UHD 630 Vulkan offscreen (`wgpu`) | `examples/shared/showcase.rs` (gradients, elevation, active spinner) | `6ee412be5fc20e155a7166683a6bff749128bfe3eae5105fb15403c6b3dd6593` |
| `archive-dark.png` | `528 x 646` | CPU headless (`tiny-skia` + `cosmic-text`) | `examples/shared/advanced.rs` (dark multiline notes, password redaction, virtual list, select) | `673895aed994f5792b04b8d447464103b66dab91ad4999df323cc48741` |
| `arabic-fallback-light.png` | `620 x 500` | CPU headless (`IBMPlexSans` + external `NotoSansArabic`) | `examples/shared/arabic.rs` (contextual joining, harakat, RTL, BiDi, masked password) | `8e07a302b309976aa5e75c6afb2964e99dc2d61dd859b1a4bb445e8b5bd92ab4` |
