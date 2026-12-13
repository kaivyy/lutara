# Security Policy

## Supported Scope

Lutara is currently at pre-release checkpoint `0.1.0-dev.1`. Public APIs, internal renderers, and native platform integrations are under active foundation development and have not yet completed Phase 7 release qualification or cross-platform desktop hardening.

Security design invariants currently enforced in core code:

- **Memory safety in framework code:** `#![forbid(unsafe_code)]` is enabled in `src/lib.rs` and verified across all Linux Cargo feature profiles.
- **Sensitive field redaction:** `PasswordInput` masks rendered glyphs and withholds cleartext values from `Ui::semantics()`, `Ui::export_hierarchy()`, IME candidate rectangles (`ime_cursor_area()`), and clipboard copy/cut operations.
- **Locked supply chain:** `Cargo.lock` pins exact dependency checksums verified against provenance ledgers (`research/provenance/`) before builds.

## Reporting a Vulnerability

Do **not** open public GitHub issues for suspected security vulnerabilities, secret exposure, or privilege/sandbox escape risks.

Report suspected security issues privately through GitHub's built-in **Private Vulnerability Reporting** feature on the repository (`kaivyy/lutara`, **Security -> Advisories -> Report a vulnerability**).

When submitting a report, please include:

- Affected commit SHA, tag (`v0.1.0-dev.1`), or feature profile (`cpu-headless`, `desktop-cpu`, `desktop-gpu`, `native-clipboard`, `accessibility`).
- Minimal reproduction steps or Rust test case.
- Observed impact and expected behavior.

As a pre-release engineering project, reports are triaged on a best-effort basis without formal SLA guarantees or bug-bounty commitments.
