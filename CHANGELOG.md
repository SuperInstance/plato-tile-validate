# Changelog

## 0.2.0

Release date: see crates.io.

### Changed (breaking)
- A tile is accepted only if every check passes.
- `created_at` and `refreshed_at` are Unix times, not ages. New `validate_at`.
- Content length is counted in characters; word overlap ignores punctuation.

### Fixed
- NaN or out of range confidence and success rate are rejected.
