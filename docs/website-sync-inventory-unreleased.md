# Website Sync Inventory (Unreleased Local Candidate)

Status: **UNEXECUTED INVENTORY ONLY.** The independent `kaivyy/lutara-web` repository (`main` @ `bbb94ef3425333c1d2997b3397b01ff918edfd00`) was **NOT** modified during the Full Native Migration milestone. Live public website and installation guides must remain on published `0.1.0-dev.7` until a future owner-authorized `0.1.0-dev.8` release is live across all 7 crates on `crates.io`.

## Items Staged for Future Sync (Gated on Authorized `0.1.0-dev.8` Publish)

1. **Installation & Release Snapshot (`/install/`, `/releases/`):**
   - Bump snapshot metadata only after `crates.io` serves `7/7` `0.1.0-dev.8` packages (`yanked: false`) and tag `v0.1.0-dev.8` exists.
   - Keep `0.1.0-dev.7` examples pinned until compatibility checks pass against the new release.
2. **Component & API Docs (`/docs/`):**
   - Document `DataGrid::font_family(&'static str)` and `HexView::font_family(&'static str)` builder methods (noting struct-literal compatibility of `GridStyle` and `HexStyle`).
   - Document `Overlay::hide_chevron(bool)` and `Overlay::min_width(u16)`.
   - Document `Ui::window_position(&self) -> Option<[i32; 2]>`, `WindowPlacement`, and `run_cpu_windows_with_placement` (with honest Wayland absolute-positioning caveat).
3. **Consumer Case Study / Benchmarks (`/benchmarks/`, `/roadmap/`):**
   - Record verified `kiviTuner` Full Native Migration qualification figures on published `=0.1.0-dev.7` (`64/64` pilot tests, `1,395/3/6` 9-crate domain tests with external fixture note, `14.19 MiB` stripped, `5` `ldd` libs, `17,368 KiB` RSS / `15,347 KiB` PSS 3-run median, `0` Xvfb idle redraws, `Phase 6B-6A` simulator only with physical HW/flashing blocked).
   - Keep physical desktop (`EXP-6` Windows Session `1+`, macOS Metal, physical touch/stylus/OS drop, Linux DRI3/Wayland/Orca/IME) clearly labeled open.
4. **Agent DX (`/llms.txt`, `/llms-full.txt`, `/agent/`):**
   - Export updated public builder signatures (`font_family`, `hide_chevron`, `min_width`, `run_cpu_windows_with_placement`) derived strictly from tagged public manifests and rustdoc (never include internal `AGENTS.md`, private reports, or host paths).

## Guardrails

- Do NOT advertise `28b7f6a` or `a7472ce` as published `0.1.0-dev.7` APIs.
- Do NOT claim `kiviTuner` supports live ECU flashing or physical J2534/CAN connections.
