# Lutara Independent Website & Documentation Architecture (`https://lutara.kaivylabs.com`)

- **Milestone:** Phase 7A.4 (next separate milestone; website repository creation, DNS setup, and deployment are **not** performed during Phase 7A.2/7A.3 framework release).
- **Reserved Public URL:** `https://lutara.kaivylabs.com` *(not yet live; `Cargo.toml` sets `homepage = "https://github.com/kaivyy/lutara"` until the site is deployed).*
- **Separate Workspace & Repository:** Built in a dedicated sibling project directory outside the Lutara framework workspace, targeting separate repository `kaivyy/lutara-web`.

## Approved Independent Website Stack

- **Framework & Docs:** Astro, TypeScript, Tailwind CSS, Starlight documentation, Markdown and MDX.
- **Icons & Search:** Lucide icons and static Pagefind documentation search.
- **Package Manager & Media:** `pnpm`, optimized WebP and AVIF image assets derived from genuine Lutara captures (`docs/assets/showcase/*.webp`), and optional localized GSAP animations where purposeful.
- **Deployment:** Static output deployed via GitHub Actions to GitHub Pages or Cloudflare Pages based on actual hosting and DNS requirements.

## Framework Isolation and Honesty Boundaries

- **Zero Node.js or website tooling inside Lutara:** Never add Node.js dependencies, `package.json`, `pnpm-lock.yaml`, or website build scripts to the `kaivyy/lutara` Rust workspace or published `.crate` packages (`website/**` remains excluded in `Cargo.toml`).
- **Genuine Lutara visuals only:** Reuse actual Lutara-rendered screenshots and compiled verified Rust examples. Label Windows-inspired and macOS-inspired chrome frames honestly as Linux appearance demos and label demo datasets as synthetic.
- **No fake browser playground:** The future interactive browser playground belongs to the **Future Web** milestone and must execute genuine Lutara WASM/WebGPU rendering once that backend exists; never present HTML/CSS imitations as Lutara rendering.
- **No premature infrastructure edits:** Do not modify `kaivylabs.com` hosting or DNS without explicit access and approval.

## Planned Site Sections

| Route | Content | Source |
| --- | --- | --- |
| `/` | Brand hero (`LUTARA — Native performance. Limitless design.`), real Lutara captures, honest development-preview framing | `README.md`, `docs/assets/showcase/` |
| `/install/` | Verified Git and `crates.io` installation (`0.1.0-dev.2` live on `crates.io`), minimum tested Rust toolchain (`1.100.1`), feature flags | `README.md`, `docs/platforms-and-features.md` |
| `/getting-started/` | Minimal runnable example, app-owned state loop, custom components, vector icons, custom chrome | `docs/getting-started.md`, `examples/` |
| `/components/` | Core controls, layout (`Column`, `Row`, `Stack`, `CustomLayout`), `Custom`, `VectorIcon`, `DataGrid`, `HexView`, `lutara-editor` | `docs/architecture.md`, `src/lib.rs` |
| `/showcase/` | Curated WebP/AVIF captures from verified Intel UHD 630 Vulkan runs | `docs/assets/showcase/`, `docs/assets/README.md` |
| `/examples/` | Categorized runnable Rust examples across logic, CPU, GPU, visualization, editor, and 3D profiles | `examples/*.rs` |
| `/benchmarks/` | Measured Linux dependency closures, `.crate` archive sizes, stripped binaries, GPU pass/upload counts, and tracked Phase 5 open items | `docs/foundation-summary.md` |
| `/roadmap/` & `/changelog/` | Full 22-step roadmap, open platform/licensing gates, and prerelease history | `ROADMAP.md`, `CHECKLIST.md`, `CHANGELOG.md` |
