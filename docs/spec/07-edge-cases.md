# 07 — Edge cases and surprises

All observed with the harness (colour on and `COLORTERM=truecolor` unless stated).

## Panics

1. **Hex colour strings with multi-byte UTF-8 can panic.** `"#éa".parse::<Color>()`,
   `Color::from("#éa")`, `Color::from(String::from("#€"))` and `"x".color("#éa")` all panic with
   a str-slicing panic (byte index not on a char boundary). It happens when the input starts
   with `#`, its byte length is 4 or 7, and a byte slice boundary (1|2|3|4 for length 4,
   1|3|5|7 for length 7) falls inside a char. Details and the list of panicking and
   non-panicking inputs are in 04. A faithful replacement must panic in exactly these cases.
   This is decided: keep the panic, for parity.
2. No other panics were found. Display with any input (NUL bytes, 1,000,000 chars, embedded
   escapes, lone ESC), any precision or width, empty strings, every `u8` for `ansi_color`, and
   all of `truecolor`'s 0..=255 range was exercised without one.

## Truecolor depends on `COLORTERM` at format time

`"t".truecolor(1, 2, 3)` prints `\x1b[38;2;1;2;3mt\x1b[0m` only when `COLORTERM` is exactly
`truecolor` or `24bit` when `fmt` runs. Otherwise it prints `\x1b[30mt\x1b[0m` (nearest
basic colour). Tests that compare truecolor output must pin COLORTERM. colored's own CI sets
`COLORTERM: "truecolor"`. Upstream issue #181 notes that their snapshot tests fail without it.

## `NO_COLOR=""` disables colour

Contrary to no-color.org, an *empty* `NO_COLOR` disables colour (05). `CLICOLOR_FORCE=""`
enables it. `CLICOLOR_FORCE=0` does not disable anything.

## Input that already contains escapes

- Only the exact bytes `\x1b[0m` are treated specially, and only in the escaped form. Each one
  is followed by a copy of the opening sequence, so the outer style resumes. A trailing reset
  leaves an empty `\x1b[…m\x1b[0m` pair, and a run of N resets gives N copies:
  `"\x1b[0m\x1b[0m\x1b[0m".red()` → `\x1b[31m` + 3 × (`\x1b[0m\x1b[31m`) + `\x1b[0m`.
- Any other escape (`\x1b[m`, `\x1b[00m`, `\x1b[39m`, `\x1b[31m`) passes through untouched.
- Colour off or plain value: nothing is changed.
- Width and precision count the inserted re-arm characters, so a coloured string with embedded
  resets pads less than its plain form, and precision can cut inside an escape sequence
  (03-formatting.md).
- Nesting: `format!("x{}y", "in".red()).blue()` gives
  `\x1b[34mx\x1b[31min\x1b[0m\x1b[34my\x1b[0m`.

## Newlines and control characters

`\n`, `\r\n`, `\t` and `\0` are written as they are inside one escape pair. No per-line
re-arming: `"a\nb".red()` → `\x1b[31ma\nb\x1b[0m`.

## Unicode width and precision

Width and precision count chars, not display columns and not bytes. `"日本".green()` with
`{:>6}` gets 4 spaces even though it occupies 4 terminal columns. Precision never splits a char:
`{:.3}` of 100,000 × `"é"` gives exactly `ééé`.

## Empty and zero

- `"".red()` → `\x1b[31m\x1b[0m` (the pair is written even for empty input).
- `"".normal()`, `ColoredString::default()` → empty output.
- `{:.0}` → only the escape pair. `{:0}`, `{:<0}` → no change. Width smaller than the text
  (`{:>3}` of `"abcdef"`) → no truncation.

## Both colours equal, or extreme values

`"x".red().on_red()` → `\x1b[41;31mx\x1b[0m` (no deduplication). `ansi_color(0)` /
`on_ansi_color(255)` → `\x1b[48;5;255;38;5;0mx\x1b[0m`.

## Methods that look like they toggle

`bold().bold()` does not toggle off, and `reversed().reversed()` keeps Reversed. Style methods only
add. `clear()` is not "sticky": `"X".red().clear().bold()` → `\x1b[1mX\x1b[0m`.

## `Style::contains(Styles::Clear)` is always true

Even for `!Style::default()` and for an empty Style (06).

## Deprecated getters shadow nothing

`c.fgcolor` (field) and `c.fgcolor()` (deprecated method) both exist and return the same
value. Note the method's doc comment says "background", which is wrong. The behaviour returns
the foreground.

## `From<&str> for Color` hides errors

`"x".color("bright_red")` silently gives white (`\x1b[37m`). Only `parse()` reports the error.

## Override is global and lazy

The first coloured `Display` freezes the environment-derived decision for the process (05).
`set_var` after that point has no effect except through `set_override`. Tests in one process
share the override.

## `Box<dyn Error>` ignores format specs

`format!("{:>10}", boxed_err)` is not padded, and the error's `Debug` equals its `Display`
(01b).

## String receivers

`String::from("s").green()` works through auto-deref (no `Colorize for String` impl) and copies
the text into a new `String` (one allocation for the copy). Use `ColoredString::from(string)`
to move a `String` in without copying.

## Very long input

1,000,000 chars red → output length 1,000,009 (5-byte prefix `\x1b[31m` plus a 4-byte suffix).
Display allocations do not grow with input length (performance-claims.md).
