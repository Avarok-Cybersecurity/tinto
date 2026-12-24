# 00 — Overview of the target: `colored` 3.1.1

This spec describes the observable behaviour of the Rust crate `colored`, version 3.1.1
(crates.io, MPL-2.0, published 2026-01-16). It is written from rustdoc pages, the README, the
CHANGELOG, the Cargo manifest, and a black-box harness that called the public API and recorded
the bytes it produced. No implementation or test source of `colored` was read.

Notation used in every file: `\x1b` is the single byte ESC (0x1B). "Colour on" means the
global colour decision is true (for example after `control::set_override(true)`), and "colour
off" means it is false.

## Purpose

`colored` adds terminal colours and text styles to strings through ANSI/ECMA-48 SGR ("Select
Graphic Rendition") escape sequences. The user imports the `Colorize` trait and calls methods
such as `"text".red().bold().on_blue()`. Each call returns a `ColoredString`, a value that
holds the plain text plus an optional foreground colour, an optional background colour and a
set of style switches. Formatting a `ColoredString` with `Display` writes the escape prefix,
the text (padded and truncated per the format spec), and the reset suffix `\x1b[0m`. When
colour is off, the same `Display` writes only the padded text.

A process-wide switch decides whether colour is written. It is computed lazily from the
environment (`CLICOLOR_FORCE`, `NO_COLOR`, `CLICOLOR`, plus whether stdout is a terminal) and
can be overridden at run time (`control::set_override`). The details are in `05-control.md`.

24-bit colours (`TrueColor`) are written as `38;2;r;g;b` only when the environment variable
`COLORTERM` is exactly `truecolor` or `24bit`. Otherwise they are replaced by the nearest of
the 16 basic colours. This is checked again on every format call (see `02-escape-format.md`).

## Package metadata (from Cargo.toml at tag v3.1.1)

| key | value |
|---|---|
| name | `colored` |
| version | `3.1.1` |
| edition | `2021` |
| rust-version (MSRV) | `1.80` |
| license | `MPL-2.0` |
| description | "The most simple way to add colors in your terminal" |
| keywords | color, string, term, ansi_term, term-painter |
| repository | github.com/mackwic/colored (redirects to github.com/colored-rs/colored) |

The MSRV of 1.80 matters: the global `SHOULD_COLORIZE` static has type
`std::sync::LazyLock<ShouldColorize>`, and `LazyLock` was stabilised in Rust 1.80. The
CHANGELOG for 3.0.0 says the MSRV was raised to 1.80 so the `lazy_static` dependency could go.

Crate-level lints in the manifest (not behaviour, listed for completeness): `unsafe_code = warn`,
`deprecated = warn`, and the clippy groups complexity, correctness, nursery, pedantic, perf,
style and suspicious at warn level.

## Features

| feature | default? | effect (observed) |
|---|---|---|
| `no-color` | no | No escape sequence is ever written by `ColoredString`'s `Display`. This holds even with `set_override(true)` and with `SHOULD_COLORIZE.should_colorize()` returning `true`. `Display` still pads and truncates the text. Nothing else changes: `should_colorize()`, `to_fg_str()`, `Debug`, the fields and `is_plain()` behave as without the feature. The public API is identical (checked by diffing the rustdoc JSON built with and without the feature). |

There are no default features and no other features. The README suggests forwarding the feature
from a downstream crate, for example a feature `dumb_terminal = ["colored/no-color"]`.

## Dependencies that affect behaviour

| dependency | kind | condition | notes |
|---|---|---|---|
| `windows-sys` `>=0.48, <=0.61` | normal | `cfg(windows)` only | features `Win32_Foundation`, `Win32_System_Console`. Used by the Windows-only `control::set_virtual_terminal`. |
| `ansiterm` `0.12` | dev | — | used by the integration test `tests/ansi_term_compat.rs` (output parity with ansi_term). |
| `insta` `1` | dev | — | snapshot tests (`src/snapshots/*.snap`). |
| `rspec` `1` | dev | — | test framework. |

There are no other runtime dependencies. Terminal detection uses the standard library (the
harness shows that only *stdout* being a terminal matters, see `05-control.md`).

A replacement should have zero non-Windows runtime dependencies to match. Pinning
`windows-sys` is not required for behaviour; any way of calling the console-mode API works.

## Platforms

- All platforms: identical escape output. Escapes are always ANSI SGR and are never translated
  into Windows console API calls.
- Windows only: `colored::control::set_virtual_terminal(use_virtual: bool) -> Result<(), ()>`
  exists (it is `#[cfg(windows)]`, so it does not exist on other targets). Its rustdoc says it
  sets a console flag to use a virtual terminal environment, mainly for Windows 10 consoles that
  do not interpret ANSI escapes. The returned `Result` is *always* `Ok(())`, and the type was
  kept for backwards compatibility. The rustdoc example calls it with `false`, prints a bright
  cyan string and notes that on Windows 10 the raw escape text is shown, then calls it with
  `true` and notes the output is now correct. Implied behaviour: `true` turns on
  `ENABLE_VIRTUAL_TERMINAL_PROCESSING` in the stdout console mode, and `false` turns it off.
  This could not be exercised on the macOS harness. Its signature and presence were confirmed
  from rustdoc JSON generated for `x86_64-pc-windows-gnu`. It carries the attribute
  `#[allow(clippy::result_unit_err)]`.
- The README claims support for Linux, macOS and Windows (PowerShell).
- The env-var and tty rules are the same on every platform as far as the docs say. Only
  macOS was observed.

## Module layout (public paths)

```
colored                      (crate root)
├── Colorize                 trait
├── ColoredString            struct (#[non_exhaustive])
├── Color                    enum      (re-exported at root; defined in a private module)
├── Style                    struct    (re-exported at root; defined in a private module)
├── Styles                   enum      (re-exported at root; defined in a private module)
├── CustomColor              struct    (re-export of customcolors::CustomColor)
├── control                  pub mod
│   ├── ShouldColorize       struct
│   ├── SHOULD_COLORIZE      static LazyLock<ShouldColorize>
│   ├── set_override         fn
│   ├── unset_override       fn
│   └── set_virtual_terminal fn   (cfg(windows) only)
└── customcolors             pub mod
    └── CustomColor          struct
```

`use colored::*;` therefore brings in `Colorize`, `ColoredString`, `Color`, `Style`, `Styles`,
`CustomColor`, and the modules `control` and `customcolors`. All rustdoc examples rely on
`use colored::*;`. A replacement must expose exactly these names at these paths. `Color`,
`Style` and `Styles` must be nameable as `colored::Color`, `colored::Style` and
`colored::Styles`. `CustomColor` must be nameable both as `colored::CustomColor` and as
`colored::customcolors::CustomColor`.

The crate root has `#![warn(missing_docs)]`. The `Colorize` trait, `Color` and `Styles` carry
`#[allow(missing_docs)]`. Their methods and variants have no doc text.

## Files of this spec

| file | content |
|---|---|
| 01-api.md, 01b-api-impls.md | every public item and trait impl |
| 02-escape-format.md | exact bytes of Display |
| 03-formatting.md | width/fill/precision and Debug |
| 04-color-parsing.md | Color from strings; to_fg_str/to_bg_str |
| 05-control.md | ShouldColorize and environment |
| 06-style.md | Style / Styles semantics and operators |
| 07-edge-cases.md | surprises and panics |
| performance-claims.md | claims and measured allocations |
| test-suite.md | running colored's tests against tinto blind |
| golden.json | 688 generated cases |
| SOURCES.md | provenance |
