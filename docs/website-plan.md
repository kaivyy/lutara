# Lutara Independent Website & Documentation Architecture (`https://lutara.kaivylabs.com`)

- **Milestone:** Phase 7A.4 (independent static documentation project outside the Lutara framework workspace; owner reported initial production deployment completed while public website quality qualification, documentation synchronization, and governance checks remain open).
- **Official Website URL:** `https://lutara.kaivylabs.com` *(Published `0.1.0-dev.2` tarballs retain `homepage = "https://github.com/kaivyy/lutara"`, while the `dev` branch updates workspace `Cargo.toml` `homepage = "https://lutara.kaivylabs.com"` cleanly with `0` `redundant_homepage` warnings verified via `tools/verify-packages.py`; unreleased `dev` features, Windows DX12 integration, and experimental `P5-P0`/`P5-E2` results must never be advertised as published `0.1.0-dev.2` capabilities and must not invent unpublished releases).*
- **Separate Workspace & Repository:** Built in a dedicated sibling directory (`lutara-web`) outside the Lutara framework workspace, targeting separate repository `kaivyy/lutara-web`.

## Approved Independent Website Stack

- **Framework & Docs:** Astro (static output), TypeScript (strict type checking), Tailwind CSS, Starlight documentation, Markdown and MDX.
- **Icons & Search:** Lucide icons and static Pagefind documentation search.
- **Package Manager & Media:** `pnpm` with committed lockfile, optimized WebP and AVIF image assets derived from genuine Lutara captures (`docs/assets/showcase/*.webp`), and optional localized GSAP animations where purposeful.
- **Selected Initial Hosting Provider:** **Vercel** static deployment (zero permanent API server, no database/CMS/auth runtime, preview and production readiness without altering `kaivylabs.com` or DNS without approval).
- **Interactive Tooling & Agent DX:** Interactive installation configurator (reading verified Cargo feature metadata from tagged releases), beginner-first tutorials, compile-validated Rust examples, `/llms.txt`, `/llms-full.txt`, public agent usage guides (strictly separated from internal development instructions and private research), and bilingual localization structure (English primary + selected Indonesian introduction content).

## Automated Release Metadata Synchronization & Versioning Policy

- **Sources of truth:** GitHub Releases & tags, `crates.io` package metadata, version-specific `docs.rs` pages, tagged Cargo manifests, and verified release examples/assets. Never rely exclusively on GitHub `/releases/latest` (Lutara currently publishes prereleases), exclude drafts, and validate cross-source version agreement before advertising an installable release.
- **Resilient static snapshots & Actions sync:** Store a deterministic validated release metadata snapshot locally so static builds succeed even when upstream APIs are unavailable, updated via scheduled and manually dispatched GitHub Actions workflows in `kaivyy/lutara-web` (no client-side API polling, no secrets in browser code).
- **Strict compatibility guard:** Automated release metadata synchronization updates release listings and metadata snapshots only and **must never automatically relabel or advertise older examples, guides, and tutorials as compatible with newly published framework versions** until compatibility validation explicitly passes.

## Framework Isolation and Honesty Boundaries

- **Zero Node.js or website tooling inside Lutara:** Never add Node.js dependencies, `package.json`, `pnpm-lock.yaml`, or website build scripts to the `kaivyy/lutara` Rust workspace or published `.crate` packages (`website/**` remains excluded in `Cargo.toml`).
- **Privacy & internal boundary separation:** Never publish internal Lutara development guidelines (`AGENTS.md`), private research reports, host paths, credentials, or unreleased infrastructure details on the public website.
- **Genuine Lutara visuals only:** Reuse actual Lutara-rendered screenshots and compiled verified Rust examples. Label Windows-inspired and macOS-inspired chrome frames honestly as Linux appearance demos and label demo datasets as synthetic.
- **No fake browser playground:** The future interactive browser playground belongs to the **Future Web** milestone and must execute genuine Lutara WASM/WebGPU rendering once that backend exists; never present HTML/CSS imitations as Lutara rendering.
- **No premature infrastructure edits:** Do not modify `kaivylabs.com` hosting or DNS without explicit access and approval.

## Planned Site Sections

| Route | Content | Source |
| --- | --- | --- |
| `/` | Brand hero (`LUTARA — Native performance. Limitless design.`), real Lutara captures, honest development-preview framing | `README.md`, `docs/assets/showcase/` |
| `/install/` | Interactive feature configurator, verified Git and `crates.io` installation (`0.1.0-dev.2` live on `crates.io`), minimum tested Rust toolchain (`1.100.1`), feature flags | `README.md`, `docs/platforms-and-features.md` |
| `/docs/` | Beginner-first Getting Started, Core Concepts, public API Components inventory, Advanced guides, and `/id/` localized introduction | `docs/getting-started.md`, `examples/` |
| `/showcase/` | Curated WebP/AVIF captures from verified Intel UHD 630 Vulkan runs | `docs/assets/showcase/`, `docs/assets/README.md` |
| `/examples/` | Categorized runnable Rust examples across logic, CPU, GPU, visualization, editor, and 3D profiles | `examples/*.rs` |
| `/benchmarks/` | Measured Linux dependency closures, `.crate` archive sizes, stripped binaries, GPU pass/upload counts, OS-counter non-equivalence rules, and tracked Phase 5 open items | `docs/foundation-summary.md`, `docs/performance-methodology.md` |
| `/roadmap/` & `/releases/` | Full 22-step roadmap (+ post-release `15b`), open platform/licensing gates, prerelease history, and synchronized release metadata | `ROADMAP.md`, `CHECKLIST.md`, `CHANGELOG.md` |
| `/agent/`, `/llms.txt`, `/llms-full.txt` | Public agent usage guidance, structured feature/release metadata JSON, and copyable application prompts | Public API & tagged Cargo manifests |

## Phase 4F & `0.1.0-dev.5` coordination

Keep production installation and registry metadata on `kaivyy/lutara-web` pinned to live
published `0.1.0-dev.4` until `0.1.0-dev.5` is pushed, tagged (`v0.1.0-dev.5`), and live
across all `7` crates on `crates.io`. Keep the separate `dev` branch preview notes in
English and Indonesian honest about unreleased vs live status. Phase 4D follows Phase 5.
