# 04 — Colour parsing and code strings

## `impl FromStr for Color` (`type Err = ()`)

The rules below were inferred from the observed results. Every listed case is in `golden.json`.

1. **Hex form**: the input starts with `#`.
   - If the input is exactly 7 **bytes** long (`#` + 6), bytes 1..3, 3..5 and 5..7 are each
     parsed as a base-16 `u8` with the semantics of `u8::from_str_radix(_, 16)`. That function
     accepts an optional leading `+`, so `#+1+2+3` → `TrueColor { r: 1, g: 2, b: 3 }` and
     `#+f+f+f` → `(15,15,15)`. A `-` sign or any non-hex char gives `Err(())`. Upper and lower
     case hex digits are both accepted (`#aBcDeF` → `(171,205,239)`).
   - If the input is exactly 4 bytes long (`#` + 3), each of bytes 1, 2 and 3 is parsed alone as
     one hex digit `d`, and the channel value is `d * 17` (the digit repeated: `#fd0` →
     `(255,221,0)`, `#abc` → `(170,187,204)`). A lone `+` is not a digit, so `#+12` → `Err`.
   - Any other length (`#`, `#12`, `#1234`, `#12345`, `#1234567`, `#00ff00ff`) → `Err(())`.
   - Leading or trailing whitespace is not trimmed: `" #abc"` and `"#fd0 "` → `Err`.
     `"##fd0"` → `Err`.
   - **Byte slicing can panic** on non-ASCII input. The length test and the slice positions
     are in bytes, so if a slice boundary falls inside a multi-byte UTF-8 char, the call
     **panics** (a str slicing panic) instead of returning `Err`. Observed panics: `"#éa"`,
     `"#aé"`, `"#€"` (4 bytes), `"#😀ab"`, `"#a😀b"`, `"#ab😀"` (7 bytes). Observed `Err` without a
     panic, because every boundary fell on a char boundary: `"#abécd"`, `"#éabcd"`,
     `"#abcdé"`, `"#éé"` (5 bytes), `"#a€"` (5 bytes), `"#😀"` (5 bytes). For exact
     parity, `From<&str>` panics in the same cases (it calls the same parser). See 07.
2. **Name form**: otherwise, the whole input is lower-cased with Unicode `to_lowercase`
   (the KELVIN SIGN `U+212A` lower-cases to `k`, so `"blac\u{212A}"` → `Ok(Black)`) and then
   compared for exact equality with this table:

   | accepted (after lowercasing) | result |
   |---|---|
   | `black` | `Black` |
   | `red` | `Red` |
   | `green` | `Green` |
   | `yellow` | `Yellow` |
   | `blue` | `Blue` |
   | `magenta`, `purple` | `Magenta` |
   | `cyan` | `Cyan` |
   | `white` | `White` |
   | `bright black` | `BrightBlack` |
   | `bright red` | `BrightRed` |
   | `bright green` | `BrightGreen` |
   | `bright yellow` | `BrightYellow` |
   | `bright blue` | `BrightBlue` |
   | `bright magenta` | `BrightMagenta` |
   | `bright cyan` | `BrightCyan` |
   | `bright white` | `BrightWhite` |

   Anything else → `Err(())`. In particular these are **rejected**:
   - `grey`, `gray`, `bright grey`, `bright gray` (no grey alias at all);
   - `bright purple` (the purple alias exists only for the plain colour);
   - every underscore or joined spelling: `bright_red`, `brightred`, `bright-red`;
   - two spaces, tab or NBSP between the words; leading or trailing whitespace; a trailing `\n`;
   - empty string, numbers (`0`, `9`, `255`), `rgb(1,2,3)`, `1,2,3`, `38;5;9`;
   - `normal`, `default`, `none`, `clear`, `reset`, `orange`, `pink`, `light red`, `dark red`;
   - names without `#` that look like hex (`0057B7`).

   Case-insensitive: `RED`, `Red`, `rEd`, `BRIGHT RED`, `Bright Red`, `bRiGhT bLuE`, `Purple`
   are accepted.

There is no parse that yields `AnsiColor`.

## `impl From<&str> for Color` and `impl From<String> for Color`

`Color::from(s)` returns the `FromStr` result, or **`Color::White` on error**. The README
says: "this will default to white". `From<String>` gives exactly the same result as
`From<&str>` on the same text (checked for every input in the probe set). Because
`Colorize::color`/`on_color` take `impl Into<Color>`, `"x".color("zorglub")` is white
(`\x1b[37m`), and `"x".on_color("bright_red")` is a white background (`\x1b[47m`).

## Code strings: `to_fg_str` / `to_bg_str`

`fn to_fg_str(&self) -> Cow<'static, str>` and `fn to_bg_str(&self) -> Cow<'static, str>`
return only the SGR parameters (the text between `\x1b[` and `m`). The values are the table
in `02-escape-format.md`. Observed:

- They **do not** consult the colour override or `SHOULD_COLORIZE`: with colour off,
  `Color::Red.to_fg_str()` is still `"31"`.
- For `TrueColor` they read `COLORTERM` on each call. With `truecolor` or `24bit` they give
  `"38;2;r;g;b"` / `"48;2;r;g;b"`, and otherwise the nearest basic colour's code (palette and
  tie rule in 02).
- `AnsiColor(n)` → `"38;5;n"` / `"48;5;n"` always.
- Allocation (measured): basic colours 0 allocations (static text); `AnsiColor` 1;
  `TrueColor` 2 with truecolor COLORTERM and 1 without.

### Generated code-string cases

| expression | fmt | col | COLORTERM | output |
|---|---|---|---|---|
| `Color::Black.to_fg_str()` | `{}` | on | `truecolor` | `30` |
| `Color::Red.to_fg_str()` | `{}` | on | `truecolor` | `31` |
| `Color::Green.to_fg_str()` | `{}` | on | `truecolor` | `32` |
| `Color::Yellow.to_fg_str()` | `{}` | on | `truecolor` | `33` |
| `Color::Blue.to_fg_str()` | `{}` | on | `truecolor` | `34` |
| `Color::Magenta.to_fg_str()` | `{}` | on | `truecolor` | `35` |
| `Color::Cyan.to_fg_str()` | `{}` | on | `truecolor` | `36` |
| `Color::White.to_fg_str()` | `{}` | on | `truecolor` | `37` |
| `Color::BrightBlack.to_fg_str()` | `{}` | on | `truecolor` | `90` |
| `Color::BrightRed.to_fg_str()` | `{}` | on | `truecolor` | `91` |
| `Color::BrightGreen.to_fg_str()` | `{}` | on | `truecolor` | `92` |
| `Color::BrightYellow.to_fg_str()` | `{}` | on | `truecolor` | `93` |
| `Color::BrightBlue.to_fg_str()` | `{}` | on | `truecolor` | `94` |
| `Color::BrightMagenta.to_fg_str()` | `{}` | on | `truecolor` | `95` |
| `Color::BrightCyan.to_fg_str()` | `{}` | on | `truecolor` | `96` |
| `Color::BrightWhite.to_fg_str()` | `{}` | on | `truecolor` | `97` |
| `Color::AnsiColor(0).to_fg_str()` | `{}` | on | `truecolor` | `38;5;0` |
| `Color::AnsiColor(255).to_fg_str()` | `{}` | on | `truecolor` | `38;5;255` |
| `Color::TrueColor { r: 1, g: 2, b: 3 }.to_fg_str()` | `{}` | on | `truecolor` | `38;2;1;2;3` |
| `Color::Black.to_bg_str()` | `{}` | on | `truecolor` | `40` |
| `Color::Red.to_bg_str()` | `{}` | on | `truecolor` | `41` |
| `Color::Green.to_bg_str()` | `{}` | on | `truecolor` | `42` |
| `Color::Yellow.to_bg_str()` | `{}` | on | `truecolor` | `43` |
| `Color::Blue.to_bg_str()` | `{}` | on | `truecolor` | `44` |
| `Color::Magenta.to_bg_str()` | `{}` | on | `truecolor` | `45` |
| `Color::Cyan.to_bg_str()` | `{}` | on | `truecolor` | `46` |
| `Color::White.to_bg_str()` | `{}` | on | `truecolor` | `47` |
| `Color::BrightBlack.to_bg_str()` | `{}` | on | `truecolor` | `100` |
| `Color::BrightRed.to_bg_str()` | `{}` | on | `truecolor` | `101` |
| `Color::BrightGreen.to_bg_str()` | `{}` | on | `truecolor` | `102` |
| `Color::BrightYellow.to_bg_str()` | `{}` | on | `truecolor` | `103` |
| `Color::BrightBlue.to_bg_str()` | `{}` | on | `truecolor` | `104` |
| `Color::BrightMagenta.to_bg_str()` | `{}` | on | `truecolor` | `105` |
| `Color::BrightCyan.to_bg_str()` | `{}` | on | `truecolor` | `106` |
| `Color::BrightWhite.to_bg_str()` | `{}` | on | `truecolor` | `107` |
| `Color::AnsiColor(0).to_bg_str()` | `{}` | on | `truecolor` | `48;5;0` |
| `Color::AnsiColor(255).to_bg_str()` | `{}` | on | `truecolor` | `48;5;255` |
| `Color::TrueColor { r: 1, g: 2, b: 3 }.to_bg_str()` | `{}` | on | `truecolor` | `48;2;1;2;3` |
| `Color::Red.to_fg_str()` | `{}` | off | `truecolor` | `31` |
| `Color::TrueColor { r: 255, g: 0, b: 0 }.to_bg_str()` | `{}` | off | `truecolor` | `48;2;255;0;0` |
| `Color::Red.to_fg_str()` | `{:?}` | on | `truecolor` | `"31"` |
| `Color::TrueColor { r: 1, g: 2, b: 3 }.to_bg_str()` | `{:?}` | on | `truecolor` | `"48;2;1;2;3"` |
| `Color::TrueColor { r: 1, g: 2, b: 3 }.to_fg_str()` | `{}` | on | unset | `30` |
| `Color::TrueColor { r: 1, g: 2, b: 3 }.to_bg_str()` | `{}` | on | unset | `40` |
| `Color::AnsiColor(77).to_fg_str()` | `{}` | on | unset | `38;5;77` |

### Generated parsing cases (`{:?}` of the result)

| expression | output |
|---|---|
| `"black".parse::<Color>()` | `Ok(Black)` |
| `"red".parse::<Color>()` | `Ok(Red)` |
| `"green".parse::<Color>()` | `Ok(Green)` |
| `"yellow".parse::<Color>()` | `Ok(Yellow)` |
| `"blue".parse::<Color>()` | `Ok(Blue)` |
| `"magenta".parse::<Color>()` | `Ok(Magenta)` |
| `"purple".parse::<Color>()` | `Ok(Magenta)` |
| `"cyan".parse::<Color>()` | `Ok(Cyan)` |
| `"white".parse::<Color>()` | `Ok(White)` |
| `"grey".parse::<Color>()` | `Err(())` |
| `"gray".parse::<Color>()` | `Err(())` |
| `"bright black".parse::<Color>()` | `Ok(BrightBlack)` |
| `"bright red".parse::<Color>()` | `Ok(BrightRed)` |
| `"bright green".parse::<Color>()` | `Ok(BrightGreen)` |
| `"bright yellow".parse::<Color>()` | `Ok(BrightYellow)` |
| `"bright blue".parse::<Color>()` | `Ok(BrightBlue)` |
| `"bright magenta".parse::<Color>()` | `Ok(BrightMagenta)` |
| `"bright purple".parse::<Color>()` | `Err(())` |
| `"bright cyan".parse::<Color>()` | `Ok(BrightCyan)` |
| `"bright white".parse::<Color>()` | `Ok(BrightWhite)` |
| `"bright_red".parse::<Color>()` | `Err(())` |
| `"brightred".parse::<Color>()` | `Err(())` |
| `"bright-red".parse::<Color>()` | `Err(())` |
| `"BRIGHT RED".parse::<Color>()` | `Ok(BrightRed)` |
| `"Bright Red".parse::<Color>()` | `Ok(BrightRed)` |
| `"bright red".parse::<Color>()` | `Err(())` |
| `" red".parse::<Color>()` | `Err(())` |
| `"red ".parse::<Color>()` | `Err(())` |
| `"RED".parse::<Color>()` | `Ok(Red)` |
| `"rEd".parse::<Color>()` | `Ok(Red)` |
| `"Purple".parse::<Color>()` | `Ok(Magenta)` |
| `"".parse::<Color>()` | `Err(())` |
| `"zorglub".parse::<Color>()` | `Err(())` |
| `"orange".parse::<Color>()` | `Err(())` |
| `"normal".parse::<Color>()` | `Err(())` |
| `"#000000".parse::<Color>()` | `Ok(TrueColor { r: 0, g: 0, b: 0 })` |
| `"#ffffff".parse::<Color>()` | `Ok(TrueColor { r: 255, g: 255, b: 255 })` |
| `"#0057B7".parse::<Color>()` | `Ok(TrueColor { r: 0, g: 87, b: 183 })` |
| `"#aBcDeF".parse::<Color>()` | `Ok(TrueColor { r: 171, g: 205, b: 239 })` |
| `"#fd0".parse::<Color>()` | `Ok(TrueColor { r: 255, g: 221, b: 0 })` |
| `"#FD0".parse::<Color>()` | `Ok(TrueColor { r: 255, g: 221, b: 0 })` |
| `"#abc".parse::<Color>()` | `Ok(TrueColor { r: 170, g: 187, b: 204 })` |
| `"#12".parse::<Color>()` | `Err(())` |
| `"#1234".parse::<Color>()` | `Err(())` |
| `"#12345".parse::<Color>()` | `Err(())` |
| `"#1234567".parse::<Color>()` | `Err(())` |
| `"#gggggg".parse::<Color>()` | `Err(())` |
| `"#ggg".parse::<Color>()` | `Err(())` |
| `"0057B7".parse::<Color>()` | `Err(())` |
| `"#".parse::<Color>()` | `Err(())` |
| `"##fd0".parse::<Color>()` | `Err(())` |
| `"#fd0 ".parse::<Color>()` | `Err(())` |
| `"#+1+2+3".parse::<Color>()` | `Ok(TrueColor { r: 1, g: 2, b: 3 })` |
| `"#+f+f+f".parse::<Color>()` | `Ok(TrueColor { r: 15, g: 15, b: 15 })` |
| `"#-1-2-3".parse::<Color>()` | `Err(())` |
| `"#+12".parse::<Color>()` | `Err(())` |
| `"#00ff00ff".parse::<Color>()` | `Err(())` |
| `"9".parse::<Color>()` | `Err(())` |
| `"rgb(1,2,3)".parse::<Color>()` | `Err(())` |
| `"#éé".parse::<Color>()` | `Err(())` |
| `"#abécd".parse::<Color>()` | `Err(())` |
| `Color::from("red")` | `Red` |
| `Color::from("bright blue")` | `BrightBlue` |
| `Color::from("grey")` | `White` |
| `Color::from("bright_red")` | `White` |
| `Color::from("")` | `White` |
| `Color::from("#010203")` | `TrueColor { r: 1, g: 2, b: 3 }` |
| `Color::from("#12")` | `White` |
| `Color::from(String::from("cyan"))` | `Cyan` |
| `Color::from(String::from("nope"))` | `White` |
| `Color::from(String::from("#fff"))` | `TrueColor { r: 255, g: 255, b: 255 }` |