# Security & Hardening Architecture

## January security preview

[Upgrade guidance](../SECURITY.md#linux-accessibility-dependency-check) covers three D-Bus advisories. RustSec snapshot `34fdd88ab2b0b18f5b04ff9b38e8c6100351d9ee` contains 1,728 advisories. The candidate workspace has zero reported vulnerabilities and four maintenance warnings (ttf-parser, zbus_names, zvariant and zvariant_derive). Recheck at install time. The optional Linux bridge pulls accesskit and accesskit_unix alongside one another. The latter reaches zbus directly and through AT-SPI. We have not established whether a live adapter would encounter the service deadlock.

Lutara treats security, input robustness, and supply-chain discipline as core engineering requirements alongside speed and efficiency.

## 1. Memory Safety & Resource Bounds

Before release qualification, refresh RustSec and record the database revision. A frozen replay is useful for reproduction but cannot establish current advisory status. Keep archive-content checks separate from Git diff scans.

- **Zero unsafe Lutara code:** Every Lutara workspace crate enforces `#![forbid(unsafe_code)]`.
- **Bounded parser and resource limits:**
  - `VectorIcon::from_svg_path` bounds both raw input bytes (`MAX_SVG_PATH_BYTES`, 32 KiB) and parsed operations (`MAX_VECTOR_OPS`, 256).
  - `ShaderSpec` / `CustomMaterial` validate non-empty bounded shader source (`32 KiB`), finite uniform floats, and per-scene custom shader caps.
  - `RgbaImage::new` and `Scene::image` enforce zero/overflow checks, image dimension ceilings (`<= 512px`), and per-scene decoded byte budgets (`2 MiB`).
  - `DataGrid` and `HexView` clamp viewport rows, 64-bit byte offsets, selection ranges, and clipboard byte limits without materializing unbounded virtual storage.
  - Development attributed notes accept 16 KiB of LF text and at most 256 runs. Use plain text for clipboard exchange. Treat notes as public to semantic inspection. Use PasswordInput for secrets.
- **Sensitive UI state protection:**
  - `PasswordInput` and `Custom::sensitive(true)` suppress cleartext value exposure in `Ui::semantics()`, `Ui::export_hierarchy()`, `Ui::ime_cursor_area()`, and copy/cut actions (`Ui::take_copy()`).
- **Regression testing:** [`tests/security_adversarial.rs`](../tests/security_adversarial.rs) validates extreme coordinates, NaN/Inf floats, malformed SVG/shader/image payloads, hostile Unicode/BiDi/control sequences, overlay lifecycle limits, and secret redaction across feature profiles.

## 2. Automated Continuous Checks

[`security.yml`](../.github/workflows/security.yml) runs on every `push` and `pull_request` to `main` and `dev`, on a weekly cron schedule, and on manual `workflow_dispatch` with read-only permissions (`permissions: { contents: read }`):

1. **RustSec Advisory Audit (`cargo-audit 0.23.0`):** Scans locked dependencies against the official RustSec database with `--deny yanked`.
2. **Policy Enforcement (`cargo-deny 0.22.3`):** Verifies [`deny.toml`](../deny.toml) across `advisories`, `licenses`, `bans`, and `sources` for approved Linux and Windows targets.
3. **Secret Scanning (`gitleaks v8.30.1`):** Scans Git commit history and tracked workspace files using [`.gitleaks.toml`](../.gitleaks.toml), which contains only a single checksum-specific allowlist entry for the verified `lock_api 0.4.14` hash recorded in `research/provenance/license-provenance.tsv`.
4. **Provenance & Negative Policy Tests:** Executes `tools/security/generate-provenance.py`, `tools/security/test_security_tools.py`, and `tools/check-ci-isolation.py`.

All third-party workflow Actions in `.github/workflows/` are pinned by immutable full commit SHA, and downloaded release tools are verified by SHA-256 digest before execution.

## 3. Supply Chain & Advisory Triage Rules

- **No silent CVE suppression:** Critical, high, unsound, or exploitable vulnerabilities must be fixed, removed, or formally proven non-applicable before release; they are never silently ignored in `deny.toml`.
- **Tracked transitive maintenance notices:** When a transitive upstream crate carries an `unmaintained` informational advisory (`not a vulnerability`), Lutara records the dependency graph path, applicability across profiles, residual risk, and upstream tracking item directly in `deny.toml` and release qualification reports.
- **Trusted publishing:** Crates are published exclusively via GitHub OIDC Trusted Publishing (`release-crates.yml`) inside the protected `crates-io-release` deployment environment without long-lived static crates.io tokens.

See [`SECURITY.md`](../SECURITY.md) for reporting channels and [`docs/dependency-policy.md`](dependency-policy.md) for licensing rules.

## Phase 4F development

Test invalid and extreme input, stale targets and disabled controls in
`tests/compositions.rs`. Keep files and credentials out of inspection examples.
The comparison view expects trusted display strings, not automatic redaction
of arbitrary documents. SEC-01–12 remain in force. Continuous fuzzing is partial.

## Unreleased 4F picker contracts

Reject duplicate keys and excessive local option counts. Keep ordinary search queries separate from sensitive inputs. Do not place secrets in day labels or menu data.

## Release preflight

Before live OIDC exchange, verify the reviewed workspace package set, internal
prerelease requirements, package contents and metadata. The live preflight
checks every package version on crates.io before upload and stops on a collision
or an inconclusive response. Dry-run packaging keeps its separate scope. A
workspace upload proceeds in dependency order and may fail partway.

Pre-dev.6 packaging and security hardening (`881985c` -> `099dd36` / `f714ca1`) adds offline unpacked
consumer verification across all `7` workspace crates via
`tools/verify-packages.py --verify-extract` (`642,945 B` at `881985c`;
scratch `0.1.0-dev.6` preflight `644,206 B`, `0` manifest warnings), excludes
non-published test/capture helpers (`src/capture_isolation.rs` and crate
integration `tests/**`) from `.crate` tarballs, extends `find_sensitive_match`
checks with CGNAT IPv4 regex and PEM header guards (unit-tested in
`tools/test_workspace.py`), and validates clean `git archive HEAD` trees under
`gitleaks`, `cargo-deny`, and `cargo-audit` (RustSec advisory DB
`e333f6553aec20a43f15246f83b2054bc0b64ca2`, checked `2026-12-22`: `0` CVEs,
`4` triaged unmaintained transitive notices `ttf-parser 0.25.1`,
`zbus_names 4.3.5`, `zvariant 5.15.1`, `zvariant_derive 5.15.1`).
Residual privacy audit (Finding 4E) confirmed `0` leaks in source archives,
`.crate` packages, `gitleaks dir` (`6.21 MB`), and `gitleaks git` (`71`
commits); historical GitHub web merge commit metadata and unreachable
server-side commit cache entries remain documented for owner decision.

## `0.1.0-dev.8` Local Release Preflight Audit (`f61c5ea`)

- **Refreshed RustSec Advisory DB:** `bc59f0e1a3b483937cc168f612e1fee83e0216ec` (`2026-12-24 13:07:25 +0100`, `1,691` advisories, audited via disposable `FETCH_HEAD` export without modifying the cached baseline `e333f6553aec20a43f15246f83b2054bc0b64ca2`).
- **Lutara (`Cargo.lock`, `336` deps):** `0` vulnerabilities, `4` allowed unmaintained notices (`ttf-parser 0.25.1` `RUSTSEC-2026-0192`, `zvariant 5.15.1` `RUSTSEC-2026-0370`, `zbus_names 4.3.5` `RUSTSEC-2026-0371`, `zvariant_derive 5.15.1` `RUSTSEC-2026-0372`). `cargo-deny --offline`: `advisories ok, bans ok, licenses ok, sources ok`.
- **Unpacked `7/7` `.crate` Tarball Audit:** `cargo package --workspace --locked --no-verify --offline` (`676,983 B` compressed, `187` unpacked files, `~3.0 MB`): `0` private path hits, `gitleaks dir --no-banner --redact`: `no leaks found`.
- **Consumer (`kiviTuner` `pilot-lutara` clean `087b368` lockfile, `257` deps):** `0` vulnerabilities, `1` allowed unmaintained notice (`ttf-parser 0.25.1` `RUSTSEC-2026-0192`). `cargo-deny` with Lutara's `deny.toml`: `advisories ok, sources ok` (expected license/wildcard rejections strictly on local `GPL-3.0-or-later` `kivi-*` path crates).

## Phase 5 Final Stability Security Refresh (`0c513c6`, `2026-12-29`)

- **Refreshed RustSec Advisory DB:** Cloned shallowly to RAM (`a55cc7f`, `2026-12-29 12:35:32 +0100`, `1,701` advisories; deleted after audit).
- **Resolved advisory (`RUSTSEC-2026-0724`):** Fresh scan flagged `zbus 5.19.0` (`2026-12-26`, medium `5.5`, Linux `accessibility` -> `accesskit_unix` only, fixed in `^5.19.1`). Commit `0c513c6` updates strictly `zbus` and `zbus_macros` from `5.19.0` to `5.19.1` (reverting unrelated `windows-sys` resolver churn; `Cargo.lock` SHA-256 `0ede29deb967547893c5396a3371d5df9d50761e3981e70866f9c33dcedd7240`, `329` external pins + `7` internal crates) and updates those two rows in `research/provenance/approved-phase3j-pins.tsv`.
- **Verification gates:** `cargo-audit audit --deny yanked --no-fetch` (`0` vulnerabilities, `4` allowed `unmaintained` warnings: `ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive`); `cargo-deny --locked check advisories licenses bans sources` (`advisories ok, bans ok, licenses ok, sources ok`); `gitleaks git` (`5042a73..HEAD`, 8 commits) and `gitleaks dir` (`Cargo.lock`, `approved-phase3j-pins.tsv`) reported `no leaks found`; `tools/security/test_security_tools.py` `5/5` (`0` skipped); `tools/security/generate-provenance.py` (`329` lock packages, `193` TSV rows, `0` errors); `tools/check-ci-isolation.py` (`22` profiles, `0` unsafe); `tools/verify-packages.py --verify-extract` (`7/7`, `695,285 B`, `0` manifest warnings).

## `0.1.0-dev.9` Release Security Audit (`2026-12-30`)

- **Refreshed RustSec Advisory DB:** `573ad7b` (`2026-12-29 18:13:13 +0100`, `1,709` advisories, scanned in RAM and removed after audit).
- **Results:** `cargo-audit audit --deny yanked --no-fetch` confirmed `0` vulnerabilities (`RUSTSEC-2026-0724` resolved via `zbus`/`zbus_macros 5.19.1`; `Cargo.lock` SHA-256 `3855a1a143190ee09e1f2827c37e03829aa84eef8a42e2a051f2c35f5eee1a9b`, `329` external pins + `7` internal crates at `0.1.0-dev.9`) and `4` previously triaged `unmaintained` notices (`ttf-parser 0.25.1`, `zvariant 5.15.1`, `zbus_names 4.3.5`, `zvariant_derive 5.15.1`). `cargo-deny --locked check advisories licenses bans sources`: `advisories ok, bans ok, licenses ok, sources ok`. `generate-provenance.py`: `329` / `193` / `0` errors. `test_security_tools.py`: `5/5`. `check-ci-isolation.py`: `22` profiles OK, `0` unsafe.

## Dev.10 security verification (2027-01-02)

RustSec database `34fdd88ab2b0b18f5b04ff9b38e8c6100351d9ee` reported no active vulnerabilities in the audited workspace or seven package locks. The reviewed workspace retains maintenance warnings for ttf-parser, zbus_names, zvariant and zvariant_derive. CI [dry-run](https://github.com/kaivyy/lutara/actions/runs/53177473691) and [publication](https://github.com/kaivyy/lutara/actions/runs/53177835704) succeeded. A public accessibility consumer seeded with a dev.9 lock retained three findings until its [application dependencies](../SECURITY.md#linux-accessibility-dependency-check) were updated. Default and CPU plus visualization consumers did not activate the adapter.
