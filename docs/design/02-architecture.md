# 02 Architecture

tinto is a pure escape core (tables, code assembly, parsing and the colour decision) wrapped by the public types of the colored 3.1.1 interface, with the environment behind one trait. This chapter lists the modules and the boundary.

## Modules

| module | role | pure? |
|---|---|---|
| `tables` | the one table per fact: basic colours (fg code, bg code, xterm RGB, in tie-break order), style output order and codes, colour names, `CSI` and `RESET`. A compile-time check rejects a colour row out of declaration order. | data |
| `code` | `Sgr`, a 64-byte stack buffer (plus copy headroom) holding ASCII; decimal `u8` writer; colour codes for a layer; `nearest`, the TrueColor fallback | yes |
| `escape` | `prefix(style, bg, fg, truecolor)`, the opening sequence; `reset_end` and `rearmed`, finding and re-arming embedded resets; the 256-entry style-run table derived at compile time from `tables::STYLE_ORDER` | yes |
| `parse` | `Color` from a name or a hex string | yes |
| `env` | the `Environment` trait (variables, stdout-is-a-terminal), its one `std` implementation, and the pure decisions `colorize_decision` and `truecolor_allowed` | boundary + pure |
| `control` | `ShouldColorize` (decision from the environment + an `AtomicU8` override), `SHOULD_COLORIZE: LazyLock`, the free functions | state |
| `display` | `Display for ColoredString`, the only place that combines the above | glue |
| `color`, `style`, `style_ops`, `customcolors`, `colored_string`, `colorize`, `error` | the public types and their impls | yes |
| `windows` | `SetConsoleMode` for `set_virtual_terminal`; the only `unsafe` | I/O |

## Data flow of one `Display`

1. Plain value, `no-color` feature, or `SHOULD_COLORIZE` false (one `LazyLock` load and one
   atomic load): `Formatter::pad(input)`. Nothing else.
2. If a colour is a `TrueColor`, read `COLORTERM` through `env`; otherwise do not.
3. `escape::prefix` fills an `Sgr` from constant tables: the style run for the bit set (one
   fixed-size copy), then background and foreground codes, each a fixed-size copy.
4. `reset_end(input)`: a vectorisable scan for ESC in 64-byte blocks.
5. No reset, no width or precision: write prefix, input, `RESET`. No reset, with a spec:
   prefix, `pad(input)`, `RESET`, which is exactly padding the body. Reset, no spec: write the
   pieces with the prefix after each reset. Reset and a spec: the only case that builds a
   `String`, the re-armed body, then pads it.

## Laws, and where they are enforced

- SBIO: only `env::StdEnvironment` and `windows` touch the process; unit tests drive the
  decisions with a fake environment (`src/env_tests.rs`).
- SSOT: `to_fg_str`, `to_bg_str`, the prefix and the fallback all read `tables`; the padded
  code chunks and the style runs are derived from it at compile time.
- Files of 250 lines or fewer, `#![deny(unsafe_code)]` at the root, `unsafe` only in
  `src/windows.rs` with `#![allow(unsafe_code)]` and a `SAFETY` comment:
  `scripts/guards.sh`, run in CI.
- No `unwrap` on input-reachable paths: the buffer's UTF-8 view and the fixed-size block
  conversion fall back instead of panicking; the only panics are the hex-slicing ones the
  interface requires.
