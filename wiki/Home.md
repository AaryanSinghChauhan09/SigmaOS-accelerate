# SigmaOS-accelerate

Hardware acceleration framework with GPU/CPU/NPU detection, compute capability, and memory management

## Overview

`SigmaOS-accelerate` — Hardware acceleration framework with GPU/CPU/NPU detection, compute capability, and memory management. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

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

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
