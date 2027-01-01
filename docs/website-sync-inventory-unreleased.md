# Website Sync Inventory

Published dev.10 website verified at `1cd2018da47db0260a03accf4868b4e6db8081b0` after the registry and tag checks. The install guide uses the validated version and the security page explains consumer lockfile updates. Historical performance results retain their original scope.

Historical status **EXECUTED FOR `0.1.0-dev.9` (`lutara-web` `main` @ `9c8b7ba2740432ce3d30e954fed75d10fbe89a79`).** Published `0.1.0-dev.9` is live on `crates.io` (`7/7` crates, `697,816 B`), `7/7` `docs.rs` `http=200` / `doc_status: true`, and `kaivyy/lutara-web` serves `0.1.0-dev.9`.

## Completed Historical Archive (`0.1.0-dev.8` Sync Basis)

1. **Installation & Release Snapshot (`/install/`, `/releases/`):**
   - Bump snapshot metadata only after `crates.io` serves `7/7` `0.1.0-dev.8` packages (`yanked: false`) and tag `v0.1.0-dev.8` exists.
   - Keep `0.1.0-dev.7` examples pinned until compatibility checks pass against the new release.
2. **Component & API Docs (`/docs/`):**
   - Document `DataGrid::font_family(&'static str)` and `HexView::font_family(&'static str)` builder methods (noting struct-literal compatibility of `GridStyle` and `HexStyle`).
   - Document `Overlay::hide_chevron(bool)` and `Overlay::min_width(u16)`.
   - Document `Ui::window_position(&self) -> Option<[i32; 2]>`, `WindowPlacement`, `MonitorWorkArea`, `sanitize_window_position`, `run_cpu_windows_with_placement`, and `run_gpu_windows_with_placement` (with honest Wayland absolute-positioning caveat).
   - Document `ShortcutChord` (`3 B`), `ShortcutMap`, focus/IME/modal priority, window isolation, and `map_shortcut_chord` (`FB-3`).
3. **Consumer Case Study / Benchmarks (`/benchmarks/`, `/roadmap/`):**
   - Record verified `kiviTuner` Full Native Migration Closure qualification figures on published `=0.1.0-dev.7` (`72/72` pilot tests, `1,395/0/9` portable 9-crate domain tests on `fix/kivi-scanner-portable-tests`, `flat_cache_b=0` reducing `64 MiB` ROM RSS to `~95.4 MiB`, `0` Xvfb idle redraws, `Phase 6B-6A` simulator only with physical HW/flashing blocked).
   - Keep physical desktop (`EXP-6` Windows Session `1+`, macOS Metal, physical touch/stylus/OS drop, Linux DRI3/Wayland/Orca/IME) clearly labeled open.
4. **Agent DX (`/llms.txt`, `/llms-full.txt`, `/agent/`):**
   - Export updated public builder signatures (`font_family`, `hide_chevron`, `min_width`, `run_cpu_windows_with_placement`, `run_gpu_windows_with_placement`, `ShortcutChord`, `ShortcutMap`) derived strictly from tagged public manifests and rustdoc (never include internal `AGENTS.md`, private reports, or host paths).

## Guardrails

- Do NOT advertise `28b7f6a`, `a7472ce`, or `7f4c13f` as published `0.1.0-dev.7` APIs.
- Do NOT claim `kiviTuner` supports live ECU flashing or physical J2534/CAN connections.

## Pre-`0.1.0-dev.8` Final Stability Qualification Delta (`cd8dc24`, `8937580`)

- Still UNRELEASED on local `dev` (do NOT modify `lutara-web` or advertise `0.1.0-dev.8` until authorized release publication).
- Platform note to include at `0.1.0-dev.8` release sync: X11 closing/destroyed-window `BadDrawable` hardening via cached `Live` geometry, `closing` guards, idempotent `close_live`, and `draw_sized`.
- Hardened `FB-1`, `FB-2`, and `FB-3` regression coverage confirmed with zero-patch `kiviTuner` `pilot-lutara` (`75/75` tests + live Xvfb `5/5` `xdotool windowclose` exit `0`).

## `0.1.0-dev.8` Local Release Preflight Delta (`f61c5ea`)

- Still UNRELEASED on local `dev` (`lutara-web` untouched at `bbb94ef`). Do NOT publish or advertise `0.1.0-dev.8` until explicit owner release authorization and `7/7` `crates.io` availability.
- Paired 5-trial Intel UHD 630 GPU residency note for `/benchmarks/`: `v0.1.0-dev.6`, `v0.1.0-dev.7`, and `dev.8` candidate (`f61c5ea`) all measure identical `drm=15,241,216 B` (`14.54 MiB`, `0 B` drift), `alloc=2,859,048 B` (`2.73 MiB`), and `reserved=12,582,912 B` (`12.00 MiB`).
- Clippy closure (`f61c5ea`): `0` warnings / `0` errors across all 3 `-D warnings` profiles on Rust `1.100`.
- Consumer behavioral verification: zero-patch `pilot-lutara` (`087b368`) against `f61c5ea` passed `77/77` unit tests + `dev8_fb123_consumer_behavior` (`3/3`).

## Completed `0.1.0-dev.9` Live Sync (`main` @ `313a276`, `lutara-web` @ `9c8b7ba`)

- **Status:** Executed and live. All `7/7` crates published sequentially on `crates.io` (`697,816 B`, `lutara` `96,659 B`, OIDC `publish` `52597062221`), `7/7` `docs.rs` `http=200` / `doc_status: true`, clean registry consumer passed (`zbus`/`zbus_macros 5.19.2`), GitHub Pre-Release live (`v0.1.0-dev.9`), and `kaivyy/lutara-web` synced on `main` @ `9c8b7ba2740432ce3d30e954fed75d10fbe89a79` (`pnpm audit`, `verify:provenance`, `sync:check`, `vitest` `10/10`, `astro check`, `astro build` `118` pages, `verify:dist`, and `gitleaks` all green).
- **Historical inventory retained below for audit continuity:**
  - `/benchmarks/`: Add verified Phase 5 Batches A/B/C and final stability (`4dfcb23`) figures across Linux CPU `GlobalAlloc`, Intel UHD 630 Vulkan (`drm=15,241,216 B` flat, `logical=237,412 B`), Windows 11 Session `0`/`1`/`1B` DX12 `EXP-6` (`glass.exe` ~13s cold DX12 compile, `cpu_gallery` `convert 576..578 -> 14 us`, `custom_chrome` `render 14,138 -> 2,054 us`), and paired `kiviTuner` `53252b0` (`inc_tab_us -24.8%`, `explorer_10k scroll_p95 -45.6%`, `telemetry_20hz p50 -23.0%`).
  - `/docs/` & `/security/`: Note `RUSTSEC-2026-0724` resolved via `zbus`/`zbus_macros 5.19.1` (`0c513c6`), hard resource caps (`40 MiB` viewport scratch, `32 MiB` external RGBA FIFO), dynamic `gpu_windows` backend titles, and `winit 0.31` / macOS hardware still `BLOCKED` on the isolated branch.
  - `/releases/`: Publish `0.1.0-dev.9` checksums, sizes, and `docs.rs` links only after live OIDC publish succeeds.
