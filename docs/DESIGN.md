# tinto — design

tinto is an independent implementation of the `colored` 3.1.1 interface: the same public
names, signatures, trait impls and output bytes, written from the behavioural specification in
[`docs/spec/`](spec/00-overview.md) (clean room; see `NOTICE`). Chapters:

| Chapter | Content |
|---|---|
| [01-interface](design/01-interface.md) | the API being matched; the compatibility table is [COMPAT.md](COMPAT.md) |
| [02-architecture](design/02-architecture.md) | modules, the pure core, the environment boundary |
| [03-speed](design/03-speed.md) | the speed thesis, the mechanism and the predicted numbers |
| [04-proof](design/04-proof.md) | tests, differential checks, the upstream suite, negative controls |
| [05-bench](design/05-bench.md) | benchmark method |

## In one paragraph

A `ColoredString` is the input text plus a foreground, a background and a style bit set. All
the cost in the reference crate is on the `Display` path, which allocates about a dozen times
per formatted value. tinto writes the escape prefix from a small stack buffer filled from
constant code tables, writes the input straight into the `fmt::Formatter` (scanning it once
with `memchr`-style byte search for an embedded reset to re-arm), and writes the constant
suffix. The common case performs no allocation and no environment access; `COLORTERM` is read
only when a `TrueColor` is present, because only then can it change the output.

## Laws

- SBIO: escape assembly, colour parsing, nearest-colour fallback and the colour decision are
  pure functions; reading environment variables and asking whether stdout is a terminal sit
  behind one `Environment` trait with a single `std` implementation.
- SSOT: every code (style order, colour fg/bg codes, the xterm reference palette, colour
  names) lives in one table in one module; `to_fg_str`, `to_bg_str` and `Display` derive
  from it.
- PCND: no silent defaults beyond the ones the interface itself defines (documented in the
  spec and listed in COMPAT.md).
- Files ≤ 250 lines (`scripts/guards.sh`); no test-only code in `src/`.
- `#![deny(unsafe_code)]` at the crate root; the only `unsafe` is the Windows console-mode
  call behind `control::set_virtual_terminal`, isolated in `src/windows.rs`.

## Fuzzing

The targets in `fuzz/` run for two minutes each on every pull request and push and for half an hour each every week
(`.github/workflows/fuzz.yml`), with overflow checks. Both compare with colored 3.1.1, run as a black box:

- `display`: any text, any sequence of up to six calls, any width and precision, colour on and off.
- `names`: any text read as a colour name or a hex colour.

Not covered: hex colours cut inside a letter, where both crates panic (`tests/differential/parse.rs` compares the panics);
the environment variables (`src/env_tests.rs`); and the console call on Windows.
