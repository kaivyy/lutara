# Lutara Website & Documentation Architecture Plan (`https://lutara.kaivylabs.com`)

**Milestone:** Phase 7A.4 (planned static site; no changes to `kaivylabs.com` or DNS are made during Phase 7A.1).
**Reserved Public Identity:** `https://lutara.kaivylabs.com`

## Design and Hosting Principles

- **Zero runtime coupling:** Website source, static assets, and build configuration stay completely outside Lutara's Cargo workspace and `.crate` packages (`website/**` is explicitly excluded in `Cargo.toml`).
- **Lightweight static delivery:** Serve pre-rendered static HTML, minimal CSS, and lossless WebP captures (`docs/assets/showcase/*.webp`) with zero heavy client-side JS frameworks or analytics bloat.
- **Simple automated deployment:** Host via GitHub Pages or Cloudflare Pages deployed from a dedicated static site workflow (`workflow_dispatch` or version-tag trigger) once Phase 7A.2 (public GitHub visibility) and DNS approval for `lutara.kaivylabs.com` are explicitly granted.
- **Honest preview framing:** Keep `0.1.0-dev.2` clearly labeled as a development preview and keep the genuine WASM/WebGPU interactive playground scheduled for the later **Future Web** milestone (no fake HTML/CSS imitations of Lutara rendering).

## Planned Site Structure

| Route | Purpose | Primary Source |
| --- | --- | --- |
| `/` | Landing page: brand identity (`LUTARA — Native performance. Limitless design.`), hero showcase, core architecture highlights, honest preview status | `README.md`, `docs/assets/showcase/modern-productivity.webp` |
| `/install/` | Verified Git (`dev` & pinned rev/tag) and post-7A.3 `crates.io` installation instructions, MSRV `1.100.1`, feature profile chooser | `README.md`, `docs/platforms-and-features.md` |
| `/getting-started/` | Minimal runnable example, app-owned state loop, proportional `TextEngine`, customization, and custom chrome | `docs/getting-started.md`, `examples/` |
| `/components/` | Core components, layout (`Column`, `Row`, `Stack`, `CustomLayout`), `Custom` headless primitives, `VectorIcon`, `DataGrid`, `HexView`, `lutara-editor` | `docs/architecture.md`, `src/lib.rs` |
| `/showcase/` | Curated lossless WebP captures from Phase 4D.0 and Final 4E refinement (clearly labeling Windows/macOS-inspired appearance demos and synthetic telemetry) | `docs/assets/showcase/*.webp`, `docs/assets/README.md` |
| `/examples/` | Runnable repository examples grouped by feature profile (`default`, `editor`, `cpu-headless`, `visualization`, `desktop-cpu`, `desktop-gpu`, `viewport-3d`) | `examples/*.rs` |
| `/benchmarks/` | Verified Linux measurements, dependency closures, stripped binary footprints, GPU pass/upload counts, and tracked Phase 5 open items | `docs/foundation-summary.md` |
| `/roadmap/` | Full public cumulative roadmap (Phases 0 through Future) and open platform/licensing gates | `ROADMAP.md`, `CHECKLIST.md` |
| `/changelog/` | Pre-release milestone history (`0.1.0-dev.1`, `0.1.0-dev.2`, subsequent previews) | `CHANGELOG.md` |
| External links | GitHub (`https://github.com/kaivyy/lutara`), `docs.rs/lutara` & `crates.io/crates/lutara` (linked live only after Phase 7A.3 publication) | Repository & registry |

## Prerequisites Before Phase 7A.4 Deployment

1. Explicit owner approval of Phase 7A.2 (public GitHub visibility for `kaivyy/lutara`).
2. Explicit owner approval and DNS record setup for `lutara.kaivylabs.com` (CNAME / AAAA / A pointing to the chosen static host) without disturbing existing `kaivylabs.com` records.
3. Optional static generator choice (plain static HTML/CSS template or lightweight `mdBook` / `Zola` built strictly in CI, never added to `Cargo.toml`).
