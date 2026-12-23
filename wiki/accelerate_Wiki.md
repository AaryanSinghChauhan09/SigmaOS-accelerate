# SigmaOS-accelerate Component Wiki

Hardware acceleration framework with GPU/CPU/NPU detection, compute capability, and memory management

## Component contract

- **Provides:** `hardware-acceleration`, `gpu-management`, `compute-capability`
- **Maturity:** Implemented
- **Language:** rust

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-accelerate-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-accelerate` provides hardware acceleration used by Debian-track compute flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-accelerate`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] accelerate interoperates with Debian `ocl-icd`/`nvidia-cuda` GPU-acceleration stack on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian GPU/acceleration library stable releases and backport safe compute semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every accelerate feature vs. Debian compute reference behavior, with exit-code fidelity notes.
- Regression watch: run accelerate tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible compute-output output for deterministic acceleration fixtures.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
