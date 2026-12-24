# 03 — Width, fill, alignment, precision; Debug output

## Display with a format spec

`ColoredString`'s `Display` behaves as if the body string (see 02) were passed to
`Formatter::pad`, then wrapped in the escape prefix and suffix:

```
escaped form:  "\x1b[<params>m" + pad(body_after_reset_rearming) + "\x1b[0m"
plain form:    pad(input)
```

Consequences, all observed:

- **Padding goes inside the escapes.** `format!("{:>5}", "a".red())` →
  `\x1b[31m    a\x1b[0m`. The fill characters are coloured, so a background colour covers
  the padding.
- **Width counts only the body, not the escape bytes of the prefix or suffix.** The visible
  column width is therefore right for ordinary input.
- **Width and precision count `char`s** (Unicode scalar values), as `str` formatting does:
  `"héllo"` is 5 wide and `"日本"` is 2 wide (East Asian width is not considered).
  `{:>6}` on `"日本語"` adds 3 spaces.
- **Precision truncates the body to N chars before padding.** `{:.3}` of `"hello".red()` gives
  `\x1b[31mhel\x1b[0m`. `{:-<12.2}` of `"abcd".red()` gives `\x1b[31mab----------\x1b[0m`.
- **Re-arming of embedded resets happens before width and precision**, so inserted escape
  chars count. With `input = "a\x1b[0mb"` in red, the body is
  `a\x1b[0m\x1b[31mb` (11 chars). `{:>12}` adds one space, and `{:.5}` cuts after `a\x1b[0m`,
  giving `\x1b[31ma\x1b[0m\x1b[0m`. `{:.4}` gives `\x1b[31ma\x1b[0\x1b[0m`. A precision can cut
  an escape sequence in half. Only the inserted text counts. The prefix and suffix never do.
- **With colour off, or a plain value**, the output is exactly `format!(spec, input.as_str())`:
  `{:>5}` of `"a".red()` with colour off → `"    a"`. Embedded escapes are not re-armed when
  colour is off.
- Fill/alignment defaults are those of `str`: left-aligned, space fill.
- `{:05}`: the `0` flag behaves as for `str` (ignored for padding char, width 5 still
  applies, left-aligned): `\x1b[31ma    \x1b[0m`.
- `{:+}` and `{:#}` have no effect: `\x1b[31ma\x1b[0m`.
- `{:.0}` gives an empty body but still writes prefix and suffix: `\x1b[31m\x1b[0m`.
- `{:0}` and `{:<0}` (width 0) change nothing.
- Empty input with width: `{:5}` of `"".red()` → `\x1b[31m     \x1b[0m`.
- Dynamic width works as usual: `format!("{:>w$}", "a".red(), w = 4)` →
  `\x1b[31m   a\x1b[0m`.
- The `Box<dyn Error>` made from a ColoredString **ignores** the format spec (01b-api-impls.md).

The full example set (94 pairs, both colour states) is in `03b-formatting-examples.md`.

## Debug

All `Debug` impls are derived, so standard derive formatting applies, including `{:#?}`
pretty-printing and the way a format spec is forwarded to leaf fields.

- `ColoredString` → `ColoredString { input: <str Debug>, fgcolor: <Option<Color> Debug>,
  bgcolor: <…>, style: Style(<u8>) }`. Field order: input, fgcolor, bgcolor, style. The `input`
  uses `str`'s Debug, so ESC shows as `\u{1b}` and quotes and newlines are escaped. Debug does
  not depend on colour state and never writes escapes.
- `Color` → `Red`, `BrightWhite`, `AnsiColor(42)`, `TrueColor { r: 1, g: 2, b: 3 }`.
- `Style` → `Style(0)` … `Style(255)`. It is a derived tuple struct around a `u8`, so a width
  spec pads the inner number: `{:>12?}` of `Style::default()` → `Style(           0)`, and
  `{:>60?}` on a ColoredString pads the number inside `style: Style(…)`. (Unit variants such as
  `Color::Red` or `Styles::Bold` ignore width: `{:>8?}` → `Red`.)
- `Styles` → `Clear`, `Bold`, `Dimmed`, `Underline`, `Reversed`, `Italic`, `Blink`, `Hidden`,
  `Strikethrough`.
- `CustomColor` → `CustomColor { r: 1, g: 2, b: 3 }`.
- `Result<Color, ()>` from parsing → `Ok(Red)` / `Err(())`.
- `ShouldColorize` has no Debug.

Bit values visible through `Style` Debug: Bold 1, Underline 2, Reversed 4, Italic 8, Blink 16,
Hidden 32, Dimmed 64, Strikethrough 128.

### Generated Debug examples

| expression | fmt | col | output |
|---|---|---|---|
| `"a".red()` | `{:?}` | on | `ColoredString { input: "a", fgcolor: Some(Red), bgcolor: None, style: Style(0) }` |
| `"a".red()` | `{:?}` | off | `ColoredString { input: "a", fgcolor: Some(Red), bgcolor: None, style: Style(0) }` |
| `"a".red().on_blue().bold()` | `{:?}` | on | `ColoredString { input: "a", fgcolor: Some(Red), bgcolor: Some(Blue), style: Style(1) }` |
| `"a".red().on_blue().bold()` | `{:?}` | off | `ColoredString { input: "a", fgcolor: Some(Red), bgcolor: Some(Blue), style: Style(1) }` |
| `"a".truecolor(1, 2, 3)` | `{:?}` | on | `ColoredString { input: "a", fgcolor: Some(TrueColor { r: 1, g: 2, b: 3 }), bgcolor: None, style: Style(0) }` |
| `"a".truecolor(1, 2, 3)` | `{:?}` | off | `ColoredString { input: "a", fgcolor: Some(TrueColor { r: 1, g: 2, b: 3 }), bgcolor: None, style: Style(0) }` |
| `"a".ansi_color(5)` | `{:?}` | on | `ColoredString { input: "a", fgcolor: Some(AnsiColor(5)), bgcolor: None, style: Style(0) }` |
| `"a".ansi_color(5)` | `{:?}` | off | `ColoredString { input: "a", fgcolor: Some(AnsiColor(5)), bgcolor: None, style: Style(0) }` |
| `"a".on_custom_color((7, 8, 9))` | `{:?}` | on | `ColoredString { input: "a", fgcolor: None, bgcolor: Some(TrueColor { r: 7, g: 8, b: 9 }), style: Style(0) }` |
| `"a".on_custom_color((7, 8, 9))` | `{:?}` | off | `ColoredString { input: "a", fgcolor: None, bgcolor: Some(TrueColor { r: 7, g: 8, b: 9 }), style: Style(0) }` |
| `ColoredString::default()` | `{:?}` | on | `ColoredString { input: "", fgcolor: None, bgcolor: None, style: Style(0) }` |
| `ColoredString::default()` | `{:?}` | off | `ColoredString { input: "", fgcolor: None, bgcolor: None, style: Style(0) }` |
| `"q\"\n".italic()` | `{:?}` | on | `ColoredString { input: "q\\"\\n", fgcolor: None, bgcolor: None, style: Style(8) }` |
| `"q\"\n".italic()` | `{:?}` | off | `ColoredString { input: "q\\"\\n", fgcolor: None, bgcolor: None, style: Style(8) }` |
| `"a\x1b[0mb".red()` | `{:?}` | on | `ColoredString { input: "a\\u{1b}[0mb", fgcolor: Some(Red), bgcolor: None, style: Style(0) }` |
| `"a\x1b[0mb".red()` | `{:?}` | off | `ColoredString { input: "a\\u{1b}[0mb", fgcolor: Some(Red), bgcolor: None, style: Style(0) }` |
| `Color::Red` | `{:?}` | on | `Red` |
| `Color::Red` | `{:?}` | off | `Red` |
| `Color::BrightWhite` | `{:?}` | on | `BrightWhite` |
| `Color::BrightWhite` | `{:?}` | off | `BrightWhite` |
| `Color::AnsiColor(42)` | `{:?}` | on | `AnsiColor(42)` |
| `Color::AnsiColor(42)` | `{:?}` | off | `AnsiColor(42)` |
| `Color::TrueColor { r: 1, g: 2, b: 3 }` | `{:?}` | on | `TrueColor { r: 1, g: 2, b: 3 }` |
| `Color::TrueColor { r: 1, g: 2, b: 3 }` | `{:?}` | off | `TrueColor { r: 1, g: 2, b: 3 }` |
| `CustomColor::new(1, 2, 3)` | `{:?}` | on | `CustomColor { r: 1, g: 2, b: 3 }` |
| `CustomColor::new(1, 2, 3)` | `{:?}` | off | `CustomColor { r: 1, g: 2, b: 3 }` |
| `"a".red().on_blue().bold()` | `{:#?}` | on | `ColoredString {\n    input: "a",\n    fgcolor: Some(\n        Red,\n    ),\n    bgcolor: Some(\n        Blue,\n    ),\n    style: Style(\n        1,\n    ),\n}` |
| `Color::TrueColor { r: 1, g: 2, b: 3 }` | `{:#?}` | on | `TrueColor {\n    r: 1,\n    g: 2,\n    b: 3,\n}` |
| `CustomColor::new(1, 2, 3)` | `{:#?}` | on | `CustomColor {\n    r: 1,\n    g: 2,\n    b: 3,\n}` |
| `"a".red()` | `{:>60?}` | on | `ColoredString { input: "a", fgcolor: Some(Red), bgcolor: None, style: Style(                                                           0) }` |
| `Color::Red` | `{:>12?}` | on | `Red` |
| `(Styles::Bold \| Styles::Italic) ^ Styles::Bold` | `{:?}` | on | `Style(8)` |
| `{ let mut s = !Style::default(); s &= !Style::from_iter([Styles::Hidden, Styles::Strikethrough]); s }` | `{:?}` | on | `Style(95)` |
| `{ let mut s = Style::from(Styles::Bold); s ^= &Style::from(Styles::Reversed); s }` | `{:?}` | on | `Style(5)` |
| `Color::from("red")` | `{:?}` | on | `Red` |
| `Color::from("bright blue")` | `{:?}` | on | `BrightBlue` |
| `Color::from("grey")` | `{:?}` | on | `White` |
| `Color::from("bright_red")` | `{:?}` | on | `White` |
| `Color::from("")` | `{:?}` | on | `White` |
| `Color::from("#010203")` | `{:?}` | on | `TrueColor { r: 1, g: 2, b: 3 }` |
| `Color::from("#12")` | `{:?}` | on | `White` |
| `Color::from(String::from("cyan"))` | `{:?}` | on | `Cyan` |
| `Color::from(String::from("nope"))` | `{:?}` | on | `White` |
| `Color::from(String::from("#fff"))` | `{:?}` | on | `TrueColor { r: 255, g: 255, b: 255 }` |