# Changelog

## Unreleased

### Added

- Add serde persistence across accel modules and device/context CLI (2026-12-07, `508e4dc`)

### Fixed

- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `56ed1f0`)

### Changed

- fix clippy warnings; restore missing #[test] attribute (2026-12-07, `b45b56c`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `fe9e58e`)
