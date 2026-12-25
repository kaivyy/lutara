# Lutara Consumer Feedback Ledger

This ledger tracks generic framework improvements discovered by real-world downstream consumers (currently `kiviTuner` `pilot-lutara/` on published `crates.io` `lutara = "=0.1.0-dev.7"`). Application-specific domain logic stays strictly outside Lutara.

## FB-1: Custom font families on `DataGrid` and `HexView` plus `Overlay` chevron/width controls

- **Feedback ID:** `FB-1`
- **Source Consumer:** `kiviTuner` (`pilot-lutara`, Phase 6B-0C / Full Native Migration)
- **Baseline Published Version:** `lutara = "=0.1.0-dev.7"`
- **Problem Statement:** `DataGrid` and `HexView` used the default theme font without a per-widget font-family override for monospace hex/numeric clarity, and dropdown `Overlay` triggers could not hide the trailing chevron or set a minimum popover width for dense desktop menus.
- **Generic Framework Scope:** Pure UI customization APIs in `lutara-ui` (zero domain coupling, zero new dependencies, `#![forbid(unsafe_code)]`).
- **Implementation Reference:** Local `dev` commits `28b7f6ac6b1460e935fd68e055387272eff5619b` (initial port from `ae32c27`) and `a7472ce17d186afc23c40bdf875a7052af248866` (compatibility fix).
- **Source Compatibility:** Candidate qualification against `pilot-lutara` caught `E0063` on a `0.1.0-dev.7` `HexStyle` struct literal (`src/hex_tools.rs:163`). Commit `a7472ce` moved `font_family` onto the private-field `DataGrid::font_family(&'static str)` and `HexView::font_family(&'static str)` builders, keeping `GridStyle` and `HexStyle` 100% struct-literal compatible with `0.1.0-dev.7`. `Overlay::{hide_chevron, min_width}` are additive builder methods.
- **Qualification Evidence:** `lutara-ui` `--features text` `143/143` passed (including explicit `0.1.0-dev.7` struct-literal unit test in `overlay.rs`), `--no-default-features` check clean, `lutara` `cpu-headless,visualization` suites clean (`21/21` lib + `1` ignored, all 13 integration suites PASS), `RUSTDOCFLAGS="-D warnings"` `cargo doc` PASS, scoped Clippy clean, and isolated candidate qualification against `pilot-lutara` (`4073f1b`) passed **`64/64`** with zero patches to `pilot-lutara`.
- **Current Status:** `CANDIDATE-QUALIFIED` (local `dev` @ `a7472ce`; NOT published, NOT pushed, NOT bumped to `0.1.0-dev.8`).
- **Next Gate:** Owner review and future authorized `0.1.0-dev.8` release before consumers remove local wait or adopt `.font_family(...)`.

## FB-2: OS outer window position observation and initial placement restoration

- **Feedback ID:** `FB-2`
- **Source Consumer:** `kiviTuner` (`pilot-lutara`, Phase 6B-3 / Full Native Migration)
- **Baseline Published Version:** `lutara = "=0.1.0-dev.7"`
- **Problem Statement:** Multi-window desktop applications with detached pop-out windows (`Map 2D`, `Waveform`, `Surface 3D`) could not read current OS outer `(x, y)` coordinates or request initial placement on reopen across sessions.
- **Generic Framework Scope:** Additive platform-neutral position state in `lutara-ui` (`Ui::window_position(&self) -> Option<[i32; 2]>`, `__platform::set_window_position`) and additive `WindowPlacement` + `run_cpu_windows_with_placement` in `lutara-platform` / `lutara` (`0` new dependencies, `#![forbid(unsafe_code)]`).
- **Implementation Reference:** Local `dev` commit `28b7f6ac6b1460e935fd68e055387272eff5619b`.
- **Source Compatibility:** 100% additive; `CpuWindow` and `GpuWindow` struct literals from `0.1.0-dev.6`/`0.1.0-dev.7` remain unchanged.
- **Qualification Evidence:** `window_position_tracks_outer_coords_without_forcing_redraw` in `lutara-ui` `143/143`, `lutara-platform` unit tests pass, `RUSTDOCFLAGS="-D warnings"` `cargo doc` PASS, and isolated candidate qualification against `pilot-lutara` passed **`64/64`**. Physical multi-monitor Wayland/Windows/macOS placement remains an open physical desktop gate (Wayland intentionally ignores client absolute positioning).
- **Current Status:** `CANDIDATE-QUALIFIED` (local `dev` @ `a7472ce`; physical multi-monitor placement open; NOT published).
- **Next Gate:** Physical desktop multi-monitor validation where supported and future authorized `0.1.0-dev.8` release.

## FB-3: Global application shortcut chords without stealing focused editor input

- **Feedback ID:** `FB-3`
- **Source Consumer:** `kiviTuner` (`pilot-lutara`, Full Native Migration `PAR-27`)
- **Baseline Published Version:** `lutara = "=0.1.0-dev.7"`
- **Problem Statement:** `lutara::Key` currently exposes `Undo` and `Redo` shortcut semantics via `ui.take_shortcut()`, while common desktop application chords (`Ctrl/Cmd+O`, `Ctrl/Cmd+Shift+O`, `Ctrl/Cmd+S`, `Ctrl/Cmd+K`, `Ctrl/Cmd+B`, `Ctrl/Cmd+,`, `F1`) are handled ad-hoc at the application layer without a unified focus-aware shortcut enum that respects active `TextInput`/`TextArea` editing. Also `lutara::Key` has no `Paste` variant (paste arrives via `Input::Paste`).
- **Generic Framework Scope:** Candidate future extension of `lutara::Key` / `ui.take_shortcut()` and `map_primary_shortcut()` across `lutara-ui` and `lutara-platform`, carefully documenting local-editor vs global-app chord precedence and platform modifiers (`Ctrl` vs `Cmd`).
- **Implementation Reference:** Not implemented yet (logged only; consumer currently routes supported chords locally in `pilot-lutara/src/app/parity_actions.rs`).
- **Source Compatibility:** Must use `#[non_exhaustive]` or additive helper methods so `0.1.0-dev.7` exhaustive matches on `Key` do not break silently.
- **Qualification Evidence:** `NOT RUN` (design/backlog item).
- **Current Status:** `OPEN` (deferred past `0.1.0-dev.7` and local `a7472ce` candidate).
- **Next Gate:** Dedicated framework design review before next feature batch.
