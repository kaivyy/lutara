# Lutara Consumer Feedback Ledger

This ledger tracks generic framework improvements discovered by real-world downstream consumers (`kiviTuner` `pilot-lutara/`, now promoted to published `crates.io` `lutara = "=0.1.0-dev.8"`). Application-specific domain logic stays strictly outside Lutara.

## FB-1: Custom font families on `DataGrid` and `HexView` plus `Overlay` chevron/width controls

- **Feedback ID:** `FB-1`
- **Source Consumer:** `kiviTuner` (`pilot-lutara`, Phase 6B-0C / Full Native Migration Closure)
- **Baseline Published Version:** `lutara = "=0.1.0-dev.7"`
- **Problem Statement:** `DataGrid` and `HexView` used the default theme font without a per-widget font-family override for monospace hex/numeric clarity, and dropdown `Overlay` triggers could not hide the trailing chevron or set a minimum popover width for dense desktop menus.
- **Generic Framework Scope:** Pure UI customization APIs in `lutara-ui` (zero domain coupling, zero new dependencies, `#![forbid(unsafe_code)]`).
- **Implementation Reference:** Local `dev` commits `28b7f6ac6b1460e935fd68e055387272eff5619b`, `a7472ce17d186afc23c40bdf875a7052af248866` (builder move), and `7f4c13f73fa851307fb1b39a64851f771ef76fd6` (hardened typography tests in `crates/lutara-ui/src/ui/fb_tests.rs`).
- **Source Compatibility:** Candidate qualification against `pilot-lutara` caught `E0063` on a `0.1.0-dev.7` `HexStyle` struct literal. Moving `font_family` onto private-field `DataGrid::font_family(&'static str)` and `HexView::font_family(&'static str)` keeps `GridStyle` and `HexStyle` 100% struct-literal compatible with `0.1.0-dev.7`. `Overlay::{hide_chevron, min_width}` are additive builder methods.
- **Qualification Evidence:** `lutara-ui` `--features text` `149/149` passed (including `fb_tests.rs` Unicode/missing-glyph/monospace/fallback/cache tests and explicit `0.1.0-dev.7` struct-literal test), `--no-default-features` check clean, `lutara` `cpu-headless,visualization` `21/21` lib (`1` ignored) + all `13` integration suites (`80` passed, `0` failed), `RUSTDOCFLAGS="-D warnings"` `cargo doc` PASS, and isolated zero-patch candidate qualification against `pilot-lutara` (`4741852`) passed **`72/72`** + release build + `fb-check` (`FB1_FB2_FB3_CONSUMER_PASS`).
- **Current Status:** `PUBLISHED & ADOPTED` in `crates.io` `lutara = "=0.1.0-dev.8"` (`main` @ `7e822d4`, tag `v0.1.0-dev.8`, OIDC `51940970013`) and adopted by `kiviTuner` `pilot-lutara` (`c5a57d4` / `7c7a4e3` on `migration/lutara`: `DataGrid`/`HexView` `.font_family("JetBrains Mono")`, `78/78` + `54/54` tests, visual diff inspected).
- **Next Gate:** Owner visual sign-off on rendered `DataGrid`/`HexView` monospace typography.

## FB-2: OS outer window position observation and initial placement restoration

- **Feedback ID:** `FB-2`
- **Source Consumer:** `kiviTuner` (`pilot-lutara`, Phase 6B-3 / Full Native Migration Closure)
- **Baseline Published Version:** `lutara = "=0.1.0-dev.7"`
- **Problem Statement:** Multi-window desktop applications with detached pop-out windows (`Map 2D`, `Waveform`, `Surface 3D`) could not read current OS outer `(x, y)` coordinates or safely recover initial placement when saved monitor coordinates become invalid.
- **Generic Framework Scope:** Additive platform-neutral position state in `lutara-ui` (`Ui::window_position(&self) -> Option<[i32; 2]>`, `__platform::set_window_position`) and additive `MonitorWorkArea`, overflow-safe `sanitize_window_position`, `resolve_event_loop_position`, `window_logical_bounds`, `WindowPlacement::sanitize_for_monitors`, and `run_gpu_windows_with_placement` in `lutara-platform` / `lutara` (`0` new dependencies, `#![forbid(unsafe_code)]`).
- **Implementation Reference:** Local `dev` commits `28b7f6ac6b1460e935fd68e055387272eff5619b` and `7f4c13f73fa851307fb1b39a64851f771ef76fd6` (`crates/lutara-platform/src/placement.rs`, `multi_window.rs`, `platform_tests.rs`).
- **Source Compatibility:** 100% additive; `CpuWindow` and `GpuWindow` struct literals from `0.1.0-dev.6`/`0.1.0-dev.7` remain unchanged.
- **Qualification Evidence:** `lutara-platform` `--features desktop-cpu` `12/12` passed, `--features desktop-gpu` check clean, `lutara-ui` `149/149` passed, `RUSTDOCFLAGS="-D warnings"` `cargo doc` PASS, and isolated zero-patch candidate qualification against `pilot-lutara` (`4741852`) passed **`72/72`** + `fb-check` (`FB1_FB2_FB3_CONSUMER_PASS`). Physical multi-monitor Wayland/Windows/macOS placement remains an open physical desktop gate (Wayland intentionally ignores client absolute positioning).
- **Current Status:** `PUBLISHED & ADOPTED` in `crates.io` `lutara = "=0.1.0-dev.8"` (`main` @ `7e822d4`, tag `v0.1.0-dev.8`, OIDC `51940970013`) and adopted by `kiviTuner` `pilot-lutara` (`c5a57d4` / `7c7a4e3` on `migration/lutara`: `window_positions`, `run_cpu_windows_with_placement`, `ui.window_position()`, `78/78` tests; physical multi-monitor placement open).
- **Next Gate:** Physical desktop multi-monitor validation where supported (Wayland intentionally ignores absolute client positioning).

## FB-3: Unified global application shortcut chords without stealing focused editor input

- **Feedback ID:** `FB-3`
- **Source Consumer:** `kiviTuner` (`pilot-lutara`, Full Native Migration Closure `PAR-27`)
- **Baseline Published Version:** `lutara = "=0.1.0-dev.7"`
- **Problem Statement:** `lutara::Key` exposed `Undo` and `Redo` shortcut semantics via `ui.take_shortcut()`, while common desktop application chords (`Ctrl/Cmd+O`, `Ctrl/Cmd+Shift+O`, `Ctrl/Cmd+S`, `Ctrl/Cmd+Shift+S`, `Ctrl/Cmd+K`, `Ctrl/Cmd+B`, `Ctrl/Cmd+,`, `Ctrl/Cmd+F`, `F1`, `Escape`) were routed ad-hoc at the application layer without a unified focus-aware shortcut table respecting active `TextInput`/`TextArea`, IME preedit, modals, and `Input::Paste`.
- **Generic Framework Scope:** Pure safe-Rust `ShortcutChord` (compact `3 B`), `ShortcutMap`, focus/IME/modal priority, window isolation, `has_escape_shortcut`, exact-once `Key::Undo`/`Key::Redo` routing in `crates/lutara-ui/src/ui/shortcuts.rs`, plus `map_shortcut_chord`, `is_function_key`, and `fallback_chord_input` in `crates/lutara-platform/src/input_bridge.rs` (`0` new dependencies, `#![forbid(unsafe_code)]`).
- **Implementation Reference:** Local `dev` commit `7f4c13f73fa851307fb1b39a64851f771ef76fd6` (`shortcuts.rs`, `shortcuts_tests.rs`, `input_bridge.rs`, `platform.rs`, `lib.rs` re-exports).
- **Source Compatibility:** 100% additive; `0.1.0-dev.7` exhaustive matches on `Key` remain intact and `Input::Paste` is never duplicated.
- **Qualification Evidence:** `lutara-ui` `--features text` `149/149` passed (including `shortcuts_tests.rs` covering modifier mapping, repeat, disabled commands, IME/editor/modal priority, window isolation, and exact-once Undo/Redo), `lutara-platform` `12/12` passed, `RUSTDOCFLAGS="-D warnings"` `cargo doc` PASS, and isolated zero-patch candidate qualification against `pilot-lutara` (`4741852`) passed **`72/72`** + `fb-check` (`FB1_FB2_FB3_CONSUMER_PASS`).
- **Current Status:** `PUBLISHED & ADOPTED` in `crates.io` `lutara = "=0.1.0-dev.8"` (`main` @ `7e822d4`, tag `v0.1.0-dev.8`, OIDC `51940970013`) and adopted by `kiviTuner` `pilot-lutara` (`c5a57d4` / `7c7a4e3` on `migration/lutara`: `build_app_shortcuts()`, `handle_command_shortcut`, `ui.take_command_shortcut()`, `78/78` tests).
- **Next Gate:** Physical platform shortcut verification (macOS `Cmd`, Windows/Linux `Ctrl`).

## Pre-`0.1.0-dev.8` Final Stability Update (`cd8dc24`, `8937580`)

- **Lifecycle Fix (`cd8dc24`):** Resolved X11/Xvfb `BadDrawable` (`EXIT=101`) reproduced on `0.1.0-dev.7` under `xdotool windowclose` (`5/5` at `1s`, `1/1` at `8s`). Extracted `presenter.rs`, cached `inner_size`/`scale_factor` in `Live`, added `closing` + idempotent `close_live`, and added `draw_sized` on `soft.rs` and `lutara-render-gpu/src/lib.rs`.
- **Regression Hardening (`8937580`):** Expanded `FB-1` (`fb1_unicode_missing_glyph_and_monospace_alignment_stay_deterministic`), `FB-2` (`placement_handles_zero_nan_dpi_and_multi_monitor_recovery`, `platform_lifecycle_fields_preserve_reopen_invariants`), and `FB-3` (`paste_and_inline_grid_hex_focus_do_not_duplicate_or_steal_shortcuts`, fixed Clippy literal bool at `shortcuts_tests.rs:94`).
- **Updated Candidate Qualification:** Disposable exact-commit `pilot-lutara` (`a782d42`, `0` source patches) linked against local `dev` `8937580` passed `75/75` tests (`22.77s`), release build (`2m 07s`), `CANDIDATE_WM_DELETE exit=0 released=True`, `CANDIDATE_ESCAPE exit=0 released=True`, `CANDIDATE_WINDOWCLOSE_5X exits=[0, 0, 0, 0, 0]`, and `CANDIDATE_WINDOWCLOSE_8S exit=0 released=True`.
- **Status:** `CANDIDATE-QUALIFIED` (local `dev` @ `8937580`; NOT pushed, NOT published, NOT bumped to `0.1.0-dev.8`).

## `0.1.0-dev.8` Local Release Preflight Update (`f61c5ea`)

- **Clippy Closure (`f61c5ea`):** Resolved all safe Rust `1.100` style lints across `48` files (`0` warnings / `0` errors across all 3 Clippy `-D warnings` profiles; targeted `#[allow]` exceptions preserve signatures and module paths).
- **Updated Behavioral Consumer Qualification:** Disposable exact-commit `pilot-lutara` (`087b368`, `0` source patches) linked against local `dev` `f61c5ea` passed `77/77` pilot unit tests (`26.61s`) and `dev8_fb123_consumer_behavior` (`3/3` in `0.16s`, exercising `FB-1` `DataGrid`/`HexView` `.font_family("JetBrains Mono")` + `dev.7` struct literals + glyph cache reuse, `FB-2` `Ui::window_position` + `MonitorWorkArea` + `WindowPlacement::sanitize_for_monitors` + NaN/0 DPI + off-screen recovery, and `FB-3` `ShortcutChord`/`ShortcutMap` + focus/IME `Preedit`/modal priority + disabled suppression + exact-once bound/unbound `Key::Undo`/`Key::Redo` + zero `Input::Paste` double-fire).
- **Status:** `PUBLISHED & ADOPTED` in `crates.io` `lutara = "=0.1.0-dev.8"` (`main` @ `7e822d4`, tag `v0.1.0-dev.8`, OIDC `51940970013`; live Xvfb `WM_DELETE`/`Escape`/`5x`/`8s` `windowclose` all exit `0` on `kiviTuner` `pilot-lutara` `c5a57d4`).

## Published `0.1.0-dev.8` Release & Consumer Adoption Update (`7e822d4`, `c5a57d4`)

- **Published release:** `main` @ `7e822d4ec21615aca67c18725d04334eb9525b82` (PR `#9`, `20/20` checks), annotated immutable tag `v0.1.0-dev.8` (`fbd6078f992c1ca11ebcb9b101e9cfd49a8bedc0`), OIDC `dry-run` `51940808043`, OIDC `publish` `51940970013`, `7/7` crates live on `crates.io` (`yanked: false`, exact `678,060 B`), `7/7` live on `docs.rs` (`doc_status: true`), post-merge `main` `CI` `51940208429` (`6/6`), `Security` `51940208529` (`4/4`), `macOS Portable` `51940208490` (`macos-15-intel`).
- **Downstream adoption (`kiviTuner` `migration/lutara` @ `c5a57d4` / `7c7a4e3`):** Pinned `lutara = "=0.1.0-dev.8"` from `crates.io` (zero `[patch.crates-io]`, byte-exact checksums across all `6` active crates), adopted `FB-1`/`FB-2`/`FB-3`, passed `check-lutara-pilot.sh --expect-lutara-version 0.1.0-dev.8` (`78/78` + `54/54`), Clippy `-D warnings`, remapped stripped binary `15,014,680 B` (`ZERO_PRIVATE_PATHS_IN_BINARY`, `gitleaks` clean), `JetBrains Mono` visual diff inspection, and live Xvfb `WM_DELETE`/`Escape`/`5x`/`8s` `windowclose` (all exit `0`, `released=True`).
