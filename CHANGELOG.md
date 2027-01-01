# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Documentation

- Every shown install line pins the exact version, and [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) counts the
  dependencies on all levels beside those of colored. CI checks the pins.

## [0.1.0] - 2026-12-24

### Added

- The public interface of colored 3.1.1: the `Colorize` trait (55 methods) for `&str` and
  `ColoredString`, `ColoredString`, `Color`, `Style`, `Styles`, `CustomColor`, the `control`
  module (`ShouldColorize`, `SHOULD_COLORIZE`, `set_override`, `unset_override`, and
  `set_virtual_terminal` on Windows), the `customcolors` module and the `no-color` feature,
  with the same paths, signatures, trait impls, environment rules, MSRV (1.80) and output bytes.
- Formatting without allocation: the escape prefix is assembled in a stack buffer and the input
  is written straight into the formatter.
- A 688-case behaviour corpus, differential property tests against colored 3.1.1, a
  zero-allocation test, and colored's own integration test and examples run unmodified in CI.

### Differences from colored 3.1.1

- None in behaviour or API; see [docs/COMPAT.md](docs/COMPAT.md). Internally: fewer
  allocations, and `unsafe` is denied outside the Windows console call.

[Unreleased]: https://github.com/Avarok-Cybersecurity/tinto/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Avarok-Cybersecurity/tinto/releases/tag/v0.1.0
