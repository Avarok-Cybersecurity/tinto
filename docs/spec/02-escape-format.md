# 02 — Exact bytes written by `Display for ColoredString`

`\x1b` = byte 0x1B. All rules were derived from black-box output. The examples tables are in
`02b-escape-examples.md` (164 generated pairs), and every row also appears in `golden.json`.

## Decision: plain or escaped

`Display::fmt` writes the **plain form** when any of these holds:

1. the `no-color` cargo feature is enabled;
2. the global decision `control::SHOULD_COLORIZE.should_colorize()` is `false` at the time
   `fmt` runs (it is checked on every call, so changing the override between two `format!`
   calls changes the output of the same value);
3. the value is plain: `fgcolor == None && bgcolor == None && style == Style::default()`
   (same test as `is_plain()`).

The plain form writes `input` through the normal `str` padding rules (`Formatter::pad`
semantics: width, fill, alignment and precision honoured, with width and precision counted in
`char`s). With no format spec it is just `input`, byte for byte. Embedded escape sequences in
`input` pass through unchanged in the plain form.

Otherwise the **escaped form** is written:

```
ESC '[' <params> 'm'   <body>   ESC '[' '0' 'm'
```

## `<params>`: order and separators

`<params>` is a `;`-separated list made of three groups, always in this order:

1. **style codes** — one code per switch that is set, in this fixed order (independent of the
   order the methods were called in):

   | order | switch | code |
   |---|---|---|
   | 1 | Bold | `1` |
   | 2 | Dimmed | `2` |
   | 3 | Underline | `4` |
   | 4 | Reversed | `7` |
   | 5 | Italic | `3` |
   | 6 | Blink | `5` |
   | 7 | Hidden | `8` |
   | 8 | Strikethrough | `9` |

   Note that the code order is *not* numeric: italic (3) comes after underline (4) and
   reversed (7). All eight together give `1;2;4;7;3;5;8;9`.
2. **background** — `bgcolor.to_bg_str()` if `bgcolor` is `Some`.
3. **foreground** — `fgcolor.to_fg_str()` if `fgcolor` is `Some`.

Present groups are joined with a single `;`. There is no leading or trailing `;` and no empty
parameter. Examples: fg only `\x1b[31m`; bg only `\x1b[44m`; bg+fg `\x1b[44;31m`;
style+fg `\x1b[1;31m`; style+bg+fg `\x1b[1;44;31m`; two styles + bg + fg `\x1b[1;3;44;31m`.

Background comes **before** foreground, whatever the call order (`"a".red().on_blue()` and
`"a".on_blue().red()` both give `\x1b[44;31ma\x1b[0m`).

## Colour codes

| Color | fg (`to_fg_str`) | bg (`to_bg_str`) |
|---|---|---|
| Black | `30` | `40` |
| Red | `31` | `41` |
| Green | `32` | `42` |
| Yellow | `33` | `43` |
| Blue | `34` | `44` |
| Magenta | `35` | `45` |
| Cyan | `36` | `46` |
| White | `37` | `47` |
| BrightBlack | `90` | `100` |
| BrightRed | `91` | `101` |
| BrightGreen | `92` | `102` |
| BrightYellow | `93` | `103` |
| BrightBlue | `94` | `104` |
| BrightMagenta | `95` | `105` |
| BrightCyan | `96` | `106` |
| BrightWhite | `97` | `107` |
| AnsiColor(n) | `38;5;n` | `48;5;n` |
| TrueColor{r,g,b}, COLORTERM ∈ {`truecolor`,`24bit`} | `38;2;r;g;b` | `48;2;r;g;b` |
| TrueColor{r,g,b}, any other COLORTERM or unset | code of the nearest basic colour | nearest basic colour's bg code |

Numbers are plain decimal with no padding (`38;5;7`, `38;2;0;87;183`). `AnsiColor(n)` is
never downgraded, whatever COLORTERM says. `purple`/`on_purple` produce Magenta codes.

### TrueColor fallback (COLORTERM not exactly `truecolor` or `24bit`)

- The comparison with `truecolor`/`24bit` is exact and case-sensitive. `TRUECOLOR`, `24BIT`,
  `TrueColor`, `" truecolor"`, `"truecolor "`, `""`, `1` and unset all fall back.
- COLORTERM is read **on every conversion**. Changing it with `std::env::set_var` mid-process
  takes effect on the next `Display` or `to_fg_str` call. It is not cached in
  `SHOULD_COLORIZE`. A value that is not valid UTF-8 counts as not truecolor.
- The replacement is the basic colour (one of the 16 above) whose reference RGB has the
  smallest squared Euclidean distance to (r, g, b). The reference palette is the xterm
  default palette:

  | Color | RGB | | Color | RGB |
  |---|---|---|---|---|
  | Black | 0,0,0 | | BrightBlack | 127,127,127 |
  | Red | 205,0,0 | | BrightRed | 255,0,0 |
  | Green | 0,205,0 | | BrightGreen | 0,255,0 |
  | Yellow | 205,205,0 | | BrightYellow | 255,255,0 |
  | Blue | 0,0,238 | | BrightBlue | 92,92,255 |
  | Magenta | 205,0,205 | | BrightMagenta | 255,0,255 |
  | Cyan | 0,205,205 | | BrightCyan | 0,255,255 |
  | White | 229,229,229 | | BrightWhite | 255,255,255 |

- **Ties** go to the colour that comes first in the order Black, Red, Green, Yellow, Blue,
  Magenta, Cyan, White, BrightBlack, BrightRed, … BrightWhite. Example: (0,0,119) is equally
  far from Black and Blue and maps to Black (`30`). (0,0,120) maps to Blue (`34`).
- The background uses the same nearest colour and adds 10.
- Evidence: this model reproduced the crate's output with **zero** mismatches for all 140,608
  points of the 0..=255 cube in steps of 5, 200,000 random points, and 2,655 exact tie points
  (where first-in-order always won). Black-box only. The formula is inferred, not read.

## `<body>`: the input with resets re-armed

The body is `input` with **every** occurrence of the exact 4-byte sequence `\x1b[0m` replaced
by `\x1b[0m` followed by the same opening sequence (`\x1b[<params>m`). So text that already
contains a reset (for example a nested coloured string that was formatted first) does not lose
the outer colour after the inner reset. Only `\x1b[0m` is matched. `\x1b[m`, `\x1b[00m`,
`\x1b[39m` and other SGR sequences are left alone. A reset at the very end of `input` is also
re-armed, which leaves an empty `\x1b[..m\x1b[0m` pair at the end.

Example (red, `input = "a\x1b[0mb"`): `\x1b[31m` + `a\x1b[0m\x1b[31mb` + `\x1b[0m`.

Nested use: `format!("x{}y", "in".red()).blue()` gives
`\x1b[34mx\x1b[31min\x1b[0m\x1b[34my\x1b[0m`.

**Padding and precision apply to the body after the replacement** (see 03-formatting.md). The
body is written with `Formatter::pad` semantics: the inserted escape characters count toward
width and precision like any other `char`s, and precision can cut through an escape
sequence.

## Suffix

The escaped form always ends with `\x1b[0m`, even when the body is empty. So `"".red()`
gives `\x1b[31m\x1b[0m`. Precision `.0` gives `\x1b[31m\x1b[0m` as well.

## Summary of the method results

| expression | result |
|---|---|
| `X.red().blue()` | last foreground wins: `\x1b[34m…` |
| `X.on_red().on_blue()` | last background wins |
| `X.bold().bold()` | `\x1b[1m…` (switch set once) |
| `X.bold().italic().bold()` | `\x1b[1;3m…` |
| `X.clear()` / `X.normal()` | plain form (all attributes dropped, input kept) |
| `X.red().clear().bold()` | only `\x1b[1m` (clear does not stick; later calls add again) |
| `ColoredString::from(s)` / `ColoredString::default()` | plain form |
| `X.reverse()` | same as `reversed()`: `\x1b[7m…` |

## No other output

`Display` never writes a terminal title, cursor movement, "reset foreground" (`39`/`49`),
or a leading reset. It writes nothing other than the bytes described above, and it never
consults `TERM`.
