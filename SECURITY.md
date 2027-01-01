# Security Policy

## Supported Versions

Lutara is currently in pre-release development preview (`0.1.0-dev` series).
Security fixes are targeted at the latest published development preview and active development branches (`main` and `dev`).

| Version Series | Status |
| --- | --- |
| `0.1.0-dev.10` | Security preview |
| `0.1.0-dev.9` | Upgrade to `0.1.0-dev.10` and check the application lock |
| `0.1.0-dev.8` | Superseded preview (upgrade to `0.1.0-dev.10`) |
| `0.1.0-dev.7` | Superseded preview (upgrade to `0.1.0-dev.10`) |
| `0.1.0-dev.6` | Superseded preview (upgrade to `0.1.0-dev.10`) |
| `0.1.0-dev.5` | Superseded preview (upgrade to `0.1.0-dev.10`) |
| `0.1.0-dev.4` | Superseded preview (upgrade to `0.1.0-dev.10`) |
| `0.1.0-dev.3` | Aborted partial publish (use `0.1.0-dev.4`+) |
| `0.1.0-dev.2` | Superseded preview (upgrade to `0.1.0-dev.4`+) |
| `0.1.0-dev.1` | Unsupported initial development baseline |

## Reporting a Vulnerability

**Please do not report security vulnerabilities through public GitHub issues, pull requests, or discussions.**

Use GitHub's Private Vulnerability Reporting channel on the repository:

- <https://github.com/kaivyy/lutara/security/advisories/new>

When submitting a report, please include:

- Affected crate(s), feature profile(s), and target platform.
- Lutara version or commit revision.
- Minimal reproduction steps, crashing/adversarial input, or proof of concept.
- Expected impact (panic/DoS, memory safety, sensitive data exposure, UI spoofing, etc.).

Maintainers aim to acknowledge valid reports promptly, triage severity and applicability across supported profiles, prepare fixes in a controlled branch, and coordinate disclosure and advisory publication when resolved.

## Security Architecture & Continuous Controls

- `#![forbid(unsafe_code)]` across Lutara's own framework crates (`lutara`, `lutara-core`, `lutara-ui`, `lutara-editor`, `lutara-render-cpu`, `lutara-render-gpu`, `lutara-platform`).
- Demand-driven UI semantics avoid exposing cleartext values for `PasswordInput` or `.sensitive(true)` controls, and clipboard/IME helpers suppress password cleartext disclosure.
- Continuous checks enforced via [`.github/workflows/security.yml`](.github/workflows/security.yml):
  - RustSec advisory scanning (`cargo-audit` & `cargo-deny`).
  - Strict license, ban, and registry/git source policy (`deny.toml`).
  - Secret scanning (`gitleaks` with `.gitleaks.toml`).
  - Provenance ledger verification (`tools/security/generate-provenance.py`).
  - Weekly Dependabot updates (`.github/dependabot.yml`) and GitHub Automated Security Fixes.

For detailed policy, dependency rules, and triage criteria, see [docs/security.md](docs/security.md) and [docs/dependency-policy.md](docs/dependency-policy.md).

## Component reports

Report sensitive draft disclosure, stale semantic action acceptance and resource
exhaustion privately. Use synthetic input and include the feature profile.
Never attach a real password, clipboard payload or private document.

### Linux accessibility dependency check

Applications enabling Linux accessibility should check their **own** resolved
lockfile for [RUSTSEC-2026-0740](https://rustsec.org/advisories/RUSTSEC-2026-0740.html)
and [RUSTSEC-2026-0741](https://rustsec.org/advisories/RUSTSEC-2026-0741.html).
Also check [RUSTSEC-2026-0752](https://github.com/z-galaxy/zbus/security/advisories/GHSA-jpqc-cvpm-8cx4).
This deadlock affects services that access their object tree while handling
a call. The optional Unix adapter registers objects. Reachability of that
specific lock ordering in a live assistive session remains unverified.
Local D-Bus messages may cause memory exhaustion, disconnects or a panic.
For the current 5.x graph use patched zbus 5.19.3 and zvariant 5.15.2 or
compatible patched versions. Check with `cargo tree --locked -i zbus` under
the application's active features and audit the lock again after updating.
The dev.9 facade and platform archives contain earlier resolutions. A framework
lock update cannot replace an existing consumer lock.

Before publication, `tools/verify-packages.py` checks each archive lock
against the reviewed workspace sources, versions and checksums, including
the checksums of sibling archives from the same packaging run. This complements
the advisory audit and extracted consumer test.

Set the Lutara dependency to `=0.1.0-dev.10`, retaining your existing features.
After resolving the new version, inspect the graph with the same features as
the application. When the Linux adapter is enabled, an older lock can still
select zbus 5.19.1 and zvariant 5.15.1. For that tested 5.x graph, run

```sh
cargo update -p lutara
cargo update -p zbus --precise 5.19.3
cargo update -p zvariant --precise 5.15.2
cargo tree --locked -i zbus
cargo tree --locked -i zvariant
cargo audit --deny yanked
```

Skip targeted updates for absent or newer patched packages. If multiple
versions coexist, qualify each package with its affected version. Review
and commit the application lockfile. Default, desktop CPU, visualization and
desktop GPU alone do not enable the Unix adapter. Other dependencies in an
application can still select these packages.
