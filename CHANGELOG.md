# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `b28976a`)
- initial service-discovery implementation (2026-11-30, `28f5b9b`)

### Fixed

- format string error (2026-11-30, `4327623`)

### Changed

- discover_services: real mDNS browse + ss listener fallback (2026-12-08, `bc8b20d`)
- tools-sigmaos.sh: replace stub with working interconnect tool (2026-12-08, `f50bed3`)
- rename ServiceType::from_str to parse (clippy should_implement_trait) (2026-12-07, `ff56c4d`)
- Improve service discovery with mDNS/zeroconf support (2026-11-30, `982e59f`)
