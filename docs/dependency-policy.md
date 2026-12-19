# Dependency & License Policy

Lutara enforces strict dependency minimization, locked reproducibility, verified archive provenance, and compatible open-source licensing.

## 1. Core Principles

Check the workspace `rust-version` against the compiler inside the build environment. Keep target-specific compiler experiments outside distribution profiles and avoid inferring support for older toolchains from a shell version.

- **Minimal justified dependencies:** Logic-only consumers pay only for `taffy` (`std`, `flexbox`) and `unicode-segmentation`. GPU, text, CPU rasterization, clipboard, accessibility, and optional toolkits remain feature-gated.
- **Approved registries & sources:** Only verified crates from `https://github.com/rust-lang/crates.io-index` are permitted (`unknown-registry = "deny"`, `unknown-git = "deny"`, `wildcards = "deny"` in [`deny.toml`](../deny.toml)).
- **Reproducible lockfile:** All builds and CI checks run with `--locked`. New external dependencies require provenance verification, license review, and explicit maintainer approval.

## 2. License Policy

Lutara itself is licensed under **`MIT OR Apache-2.0`**.

Globally approved transitive SPDX identifiers in `deny.toml`:

- `MIT`
- `Apache-2.0`
- `Apache-2.0 WITH LLVM-exception`
- `BSD-2-Clause`
- `BSD-3-Clause`
- `ISC`
- `Unicode-3.0`
- `Zlib`
- `Unlicense`

Copyleft and weak-copyleft licenses (`GPL-*`, `AGPL-*`, `LGPL-*`, `MPL-2.0`) are rejected. (Dual-licensed `Apache-2.0 OR GPL-2.0-only` crates such as `self_cell` satisfy the permissive `Apache-2.0` branch.)

### Scoped Exceptions

- **`BSL-1.0` (Boost Software License 1.0):** Not globally allowed. Strictly scoped via `[[licenses.exceptions]]` only to Windows opt-in clipboard dependencies `clipboard-win@5.5.0` and `error-code@3.4.0` pulled indirectly by `arboard@3.7.0` under `native-clipboard`. Full license notices are bundled in [`THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md) and `BSL-1.0-LICENSE`.

## 3. Explicitly Banned Crates

The following crates remain explicitly blocked in `deny.toml`:

| Crate | Reason |
| --- | --- |
| `dispatch` | Blocked macOS `dispatch 0.2.0` notice omission until resolved or replaced (`macos-latest` GPU/CPU remains unapproved). |
| `smithay-clipboard` | Unsafe FFI signature conflicts with `#![forbid(unsafe_code)]` and pulls duplicate `sctk` stack. |
| `resvg` | `MPL-2.0` copyleft/weak-copyleft terms and heavy SVG DOM weight are rejected for Lutara core. |

## 4. Transitive Advisory Triage Status

Currently resolved transitive `unmaintained` notices (non-CVE status warnings tracked for upstream upgrades):

- `RUSTSEC-2026-0192` (`ttf-parser 0.25.1` via `cosmic-text` -> `fontdb`).
- `RUSTSEC-2026-0370`, `RUSTSEC-2026-0371`, `RUSTSEC-2026-0372` (`zvariant`, `zbus_names`, `zvariant_derive` via strictly opt-in Linux `accessibility` -> `accesskit_unix` -> `atspi` -> `zbus`).

## 5. Provenance Ledger

Machine-verified provenance and SHA-256 package/notice ledgers live in `research/provenance/license-provenance.tsv` and `research/provenance/verified-archives.tsv`, and are checked on every commit by `tools/security/generate-provenance.py`.

## Phase 4F development

No 4F dependency additions. `tools/workspace.py` derives dependency order
from Cargo metadata. Review each future package independently before changing
`tools/release-packages.txt`. Verify naming, ownership, Trusted Publishing,
licenses and keyword limits before any publish request.
