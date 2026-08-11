# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-08-11

### Added

- The `ToInputVector` trait for flattening values into ordered `f32` vectors.
- Implementations for numeric primitives, booleans, common containers,
  references, the unit type, and tuples.
- An optional `ToInputVector` derive macro with `#[input(skip)]` support.
- `no_std + alloc` support.

[Unreleased]: https://github.com/gusahlg/to-values/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/gusahlg/to-values/releases/tag/v0.1.0
