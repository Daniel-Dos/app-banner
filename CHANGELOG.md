# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

While the major version is `0`, a breaking change bumps the minor version.

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- `print_banner!` and `banner_string!` macros that read `CARGO_PKG_*`
  metadata from the calling crate.
- `Banner` builder with title, version, description, authors, theme, color
  choice and custom art.
- Runtime ASCII art generated from the title by an embedded 5-row block font,
  with a boxed fallback for titles wider than 100 columns.
- Terminal-aware colors honoring `NO_COLOR`, `CLICOLOR` and `CLICOLOR_FORCE` /
  `FORCE_COLOR`.
- Zero dependencies, `#![forbid(unsafe_code)]`, MSRV 1.70.

[Unreleased]: https://github.com/Daniel-Dos/app-banner/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Daniel-Dos/app-banner/releases/tag/v0.1.0
