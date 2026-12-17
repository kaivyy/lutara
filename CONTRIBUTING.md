# Contributing to Lutara

Thank you for your interest in Lutara by KaivyLabs. Before sending changes, read [AGENTS.md](AGENTS.md), [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md), [ROADMAP.md](ROADMAP.md), and [CHECKLIST.md](CHECKLIST.md).

## Engineering Standards

1. **Maintain `#![forbid(unsafe_code)]`:** Do not introduce `unsafe` blocks or dependencies that force `unsafe` across ordinary public framework APIs.
2. **Preserve backend independence:** Never leak `winit`, `wgpu`, `tiny-skia`, `taffy`, `arboard`, or `accesskit` types into public UI builders or core state types. Keep third-party types inside their dedicated boundary modules.
3. **Follow the 7-crate workspace boundaries:** Keep shared core/scene/icon/chrome types in `crates/lutara-core/`, UI logic/layout/optional text in `crates/lutara-ui/`, optional professional editor models in `crates/lutara-editor/`, software raster in `crates/lutara-render-cpu/`, Linux Vulkan/WGSL in `crates/lutara-render-gpu/`, Linux desktop services in `crates/lutara-platform/`, and only thin public re-exports, examples, and cross-crate qualification tests in root `src/`.
4. **Keep dependencies strictly gated:** Do not add crates, upgrade locked versions, enable default features silently, or embed font/media assets in library targets without explicit license/provenance verification (`MIT`, `Apache-2.0`, `BSD-3-Clause`, `OFL-1.1` as applicable) and maintainer approval.
5. **Preserve anti-bloat and event-driven invariants:** No speculative abstractions, duplicate layout solvers, background polling, idle GPU wakeups, or cleartext secret exposure (`PasswordInput`).
6. **Respect reference provenance:** Reference checkouts studied locally during research (`Slint`, `Makepad`, `wxDragon`, `Rune`, `GPUI`) must never be copied into Lutara; implement features independently.

For local accents, procedural materials, and HiDPI typography follow the [ownership map](docs/architecture.md#local-accents-and-motion). Use controlled time, verify WCAG AA default theme contrast, idle sleep, and reduced motion, and compare repeated CPU and both Vulkan captures across `100%` to `200%` scale. Inspect peak errors at fractional DPI separately from averages. Keep optical glass (`LiquidGlass`, `FlutedGlass`) and their non-refractive CPU fallbacks in distinct comparison groups. Keep `foreground_blur` strictly inside the existing `16 MiB` GPU pool and `4 MiB` CPU scratch limits.

## Branching and Commit Conventions

- `main`: Qualified foundation baseline checkpoints and tagged milestones.
- `dev`: Active milestone development (beginning with Phase 4A after explicit authorization).
- Short-lived `feat/<topic>` or `fix/<topic>` branches target `dev`.
- Use Conventional Commits where appropriate (`feat(...)`, `fix(...)`, `docs(...)`, `chore(...)`, `refactor(...)`, `test(...)`).

## Local Verification Before Opening a Change

Run checks tailored to your modified surface using `--locked`:

```sh
# 1. Formatting, provenance, feature isolation, and zero-unsafe check
cargo fmt --all -- --check
python3 tools/check-ci-isolation.py

# 2. Fast logic-only unit tests, public API-only tests, and examples
cargo test --locked -p lutara-core -p lutara-ui -p lutara-editor -p lutara --no-default-features --lib --test unrestricted_customization
cargo run --locked -p lutara --no-default-features --example customize
cargo run --locked -p lutara --no-default-features --example data_grid
cargo run --locked -p lutara --no-default-features --features editor --example editor_toolkit

# 3. CPU headless and visualization test suite
cargo test --locked -p lutara --no-default-features --features cpu-headless,visualization --lib --test unrestricted_customization

# 4. Linux workspace compile and Cargo packaging checks
cargo check --locked --workspace --all-features --all-targets
cargo package --workspace --locked
```

Update the corresponding documentation and verification ledger notes whenever public behavior or supported profiles change.

## Licensing of Contributions

Lutara is dual-licensed under `MIT OR Apache-2.0` ([LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE)). Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion is licensed under both MIT and Apache-2.0 without additional terms.

## Component changes

Follow the [naming and API guide](docs/api-design-guidelines.md). Update
[the contract index](docs/component-catalog.md), run `python3 tools/components.py`
and exercise semantics before pixels. Use ordinary Rust examples and preserve
dev.4 imports. Never edit a golden to accommodate unexplained drift.
