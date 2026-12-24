# 01 — Public API, part 1: items and inherent methods

Taken from rustdoc JSON (docs.rs build of 3.1.1 for x86_64-unknown-linux-gnu, plus a local
rustdoc JSON build for x86_64-pc-windows-gnu and one with `--features no-color`). Every name
and signature here is part of the interface. Trait impls are listed in `01b-api-impls.md`.

## Crate root

### `pub trait Colorize: Sized`

The trait is not dyn-compatible: it has generic methods and requires `Sized`. It is implemented
for exactly two types: `ColoredString` and `&str` (with an elided lifetime, `impl Colorize for &str`).
There is **no** impl for `String`. `String::from("x").green()` still compiles, because
method lookup auto-derefs `String` to `str` and then auto-refs it to `&str`. The same applies to
`&String`, `Box<str>`, etc. A replacement must not add more impls (a `String` impl would change
which impl method lookup picks, and would be observable as a semver difference).

Every method takes `self` by value and returns `ColoredString`.

Required methods (no default body; each impl provides them):

| signature |
|---|
| `fn color<S: Into<Color>>(self, color: S) -> ColoredString` |
| `fn on_color<S: Into<Color>>(self, color: S) -> ColoredString` |
| `fn clear(self) -> ColoredString` |
| `fn normal(self) -> ColoredString` |
| `fn bold(self) -> ColoredString` |
| `fn dimmed(self) -> ColoredString` |
| `fn italic(self) -> ColoredString` |
| `fn underline(self) -> ColoredString` |
| `fn blink(self) -> ColoredString` |
| `fn reverse(self) -> ColoredString` — `#[deprecated(since = "1.5.2", note = "Users should use reversed instead")]` |
| `fn reversed(self) -> ColoredString` |
| `fn hidden(self) -> ColoredString` |
| `fn strikethrough(self) -> ColoredString` |

In the trait declaration the generic parameter of `color` and `on_color` is spelled
`C: Into<Color>`. Both impls spell it `S: Into<Color>`. The name does not matter to callers.

Provided methods (default bodies, in declaration order):

| signature | equivalent behaviour |
|---|---|
| `fn black(self) -> ColoredString` | `self.color(Color::Black)` |
| `fn red(self)` | `Color::Red` |
| `fn green(self)` | `Color::Green` |
| `fn yellow(self)` | `Color::Yellow` |
| `fn blue(self)` | `Color::Blue` |
| `fn magenta(self)` | `Color::Magenta` |
| `fn purple(self)` | `Color::Magenta` (alias) |
| `fn cyan(self)` | `Color::Cyan` |
| `fn white(self)` | `Color::White` |
| `fn bright_black(self)` … `fn bright_white(self)` | `Color::BrightBlack` … `Color::BrightWhite` |
| `fn bright_purple(self)` | `Color::BrightMagenta` (alias) |
| `fn truecolor(self, r: u8, g: u8, b: u8) -> ColoredString` | `Color::TrueColor { r, g, b }` |
| `fn custom_color<C: Into<CustomColor>>(self, color: C) -> ColoredString` | `Color::TrueColor` with the CustomColor's r, g, b |
| `fn ansi_color<T: Into<u8>>(self, color: T) -> ColoredString` | `Color::AnsiColor(color.into())` |
| `fn on_black(self)` … `fn on_white(self)`, `on_purple` | background with the same colours |
| `fn on_bright_black(self)` … `fn on_bright_white(self)`, `on_bright_purple` | background bright |
| `fn on_truecolor(self, r: u8, g: u8, b: u8) -> ColoredString` | background TrueColor |
| `fn on_custom_color<C: Into<CustomColor>>(self, color: C) -> ColoredString` | background TrueColor |
| `fn on_ansi_color<T: Into<u8>>(self, color: T) -> ColoredString` | background AnsiColor |

The bright list, in order: `bright_black, bright_red, bright_green, bright_yellow, bright_blue,
bright_magenta, bright_purple, bright_cyan, bright_white`. The background lists use the same
order with the prefix `on_` / `on_bright_`. The full declaration order of all 55 methods:
black, red, green, yellow, blue, magenta, purple, cyan, white, bright_black, bright_red,
bright_green, bright_yellow, bright_blue, bright_magenta, bright_purple, bright_cyan,
bright_white, truecolor, custom_color, ansi_color, color, on_black, on_red, on_green,
on_yellow, on_blue, on_magenta, on_purple, on_cyan, on_white, on_bright_black, on_bright_red,
on_bright_green, on_bright_yellow, on_bright_blue, on_bright_magenta, on_bright_purple,
on_bright_cyan, on_bright_white, on_truecolor, on_custom_color, on_ansi_color, on_color,
clear, normal, bold, dimmed, italic, underline, blink, reverse, reversed, hidden,
strikethrough.

`ansi_color` accepts anything `Into<u8>`, so `bool` works too (`true` gives `AnsiColor(1)`).

Semantics of the methods (both impls):
- On `&str`, a new `ColoredString` is created with `input` = the text copied into a fresh
  `String`, and the one attribute set.
- On `ColoredString`, the receiver is modified and returned. Fields not touched are kept.
- `color(c)` sets `fgcolor = Some(c.into())`, replacing any earlier foreground.
  `on_color(c)` sets `bgcolor`.
- A style method adds its switch to `style`. Adding is idempotent: `.bold().bold()` is the
  same as `.bold()`.
- `clear()` and `normal()` are identical. Both reset `fgcolor = None`, `bgcolor = None` and
  `style = Style::default()`, and keep `input`.
- `reverse()` and `reversed()` are identical (both add `Styles::Reversed`).

### `pub struct ColoredString` — `#[non_exhaustive]`

Public fields, in declaration order. Field docs are paraphrased.

| field | type | meaning |
|---|---|---|
| `input` | `String` | the plain text |
| `fgcolor` | `Option<Color>` | foreground; `None` = terminal default |
| `bgcolor` | `Option<Color>` | background; `None` = no special background |
| `style` | `Style` | style switches |

Because of `#[non_exhaustive]`, other crates cannot build it with a struct literal and must use
`From`, `Default` or `Colorize`. They can read and assign the fields, though.

Inherent methods:

| signature | behaviour |
|---|---|
| `pub fn fgcolor(&self) -> Option<Color>` | returns the `fgcolor` field. `#[deprecated(note = "Deprecated due to the exposing of the fgcolor struct field.")]` (no `since`). Its rustdoc headline wrongly says "background", but it returns the foreground. |
| `pub fn bgcolor(&self) -> Option<Color>` | returns `bgcolor`. `#[deprecated(note = "Deprecated due to the exposing of the bgcolor struct field.")]` |
| `pub fn style(&self) -> Style` | returns `style`. `#[deprecated(note = "Deprecated due to the exposing of the style struct field.")]` |
| `pub fn clear_fgcolor(&mut self)` | sets `fgcolor = None` |
| `pub fn clear_bgcolor(&mut self)` | sets `bgcolor = None` |
| `pub fn clear_style(&mut self)` | sets `style = Style::default()` |
| `pub fn is_plain(&self) -> bool` | `true` iff `fgcolor` is `None`, `bgcolor` is `None` and `style` equals `Style::default()` (no switch set). It does not depend on whether colour is enabled. |

Note: the three getters are deprecated methods named like the fields. Field access
`c.fgcolor` and method call `c.fgcolor()` both compile.

### `pub enum Color` (path `colored::Color`)

Doc: "The 8 standard colors." Variants, in declaration order (discriminants are implicit; no
`#[repr]`):

`Black, Red, Green, Yellow, Blue, Magenta, Cyan, White, BrightBlack, BrightRed, BrightGreen,
BrightYellow, BrightBlue, BrightMagenta, BrightCyan, BrightWhite, AnsiColor(u8),
TrueColor { r: u8, g: u8, b: u8 }`

There is no `Purple` variant. "purple" is only an alias in the Colorize method names and in
string parsing.

Inherent methods:

| signature | behaviour |
|---|---|
| `pub fn to_fg_str(&self) -> Cow<'static, str>` | the SGR parameter text for this colour as a foreground, with no ESC, `[` or `m`. Table in `04-color-parsing.md`. Basic colours are `Cow::Borrowed`-like static text. `AnsiColor(n)` gives `"38;5;n"`. `TrueColor` gives `"38;2;r;g;b"` when COLORTERM is truecolor/24bit, else the nearest basic colour's code. It does not check whether colour is enabled. |
| `pub fn to_bg_str(&self) -> Cow<'static, str>` | the same for background: basic +10 (`40`–`47`, `100`–`107`), `"48;5;n"`, `"48;2;r;g;b"`. |

(`Cow` is `std::borrow::Cow`.)

### `pub struct Style` (path `colored::Style`)

A tuple struct with one private field (shown in rustdoc as `pub struct Style(/* private fields */)`).
Its observable `Debug` is `Style(<u8 decimal>)`, so the field is a `u8` bit set, and
`derive(Debug)` formats it (width flags apply to the inner number, see `03-formatting.md`). Bit values:
Bold=1, Underline=2, Reversed=4, Italic=8, Blink=16, Hidden=32, Dimmed=64, Strikethrough=128.
Clear=0.

Inherent methods:

| signature | behaviour |
|---|---|
| `pub fn contains(self, style: Styles) -> bool` | `true` if the switch is on. **`contains(Styles::Clear)` is always `true`**, for any Style, including the empty one and the full one. |
| `pub fn add(&mut self, two: Styles)` | turns the switch on (`Clear` has no effect) |
| `pub fn remove(&mut self, two: Styles)` | turns the switch off (`Clear` has no effect; removing an absent switch has no effect) |
| `pub fn bold(self) -> Self` | adds Bold, returns the result |
| `pub fn dimmed(self) -> Self` | adds Dimmed |
| `pub fn underline(self) -> Self` | adds Underline |
| `pub fn reversed(self) -> Self` | adds Reversed |
| `pub fn italic(self) -> Self` | adds Italic |
| `pub fn blink(self) -> Self` | adds Blink |
| `pub fn hidden(self) -> Self` | adds Hidden |
| `pub fn strikethrough(self) -> Self` | adds Strikethrough |

(Declaration order: contains, add, remove, bold, dimmed, underline, reversed, italic, blink,
hidden, strikethrough. No `reverse`, `clear` or `normal` on Style.)

### `pub enum Styles` (path `colored::Styles`)

Variants in declaration order: `Clear, Bold, Dimmed, Underline, Reversed, Italic, Blink, Hidden,
Strikethrough`. No data, no explicit discriminants.

### `pub struct CustomColor` (paths `colored::CustomColor`, `colored::customcolors::CustomColor`)

Doc: a custom colour that produces a true colour in the output. Public fields `r: u8`, `g: u8`,
`b: u8` (in that order, doc "Red"/"Green"/"Blue"), and it is not non_exhaustive, so
`CustomColor { r: 1, g: 2, b: 3 }` works from other crates.

| signature | behaviour |
|---|---|
| `pub const fn new(r: u8, g: u8, b: u8) -> Self` | builds it (const fn) |

## Module `colored::control`

Doc: "A couple of functions to enable and disable coloring."

### `pub struct ShouldColorize`

Doc: a flag for whether colouring should happen. Only private fields
(`pub struct ShouldColorize { /* private fields */ }`). Auto traits: Send + Sync, but `!Freeze`
(it has interior mutability). Every method takes `&self`, including the override setters.

| signature | behaviour (details in 05-control.md) |
|---|---|
| `pub fn from_env() -> Self` | reads `CLICOLOR_FORCE`, `NO_COLOR`, `CLICOLOR` and whether stdout is a tty, right now, and builds a value with no override |
| `pub fn should_colorize(&self) -> bool` | the override if one is set, else the decision derived from the environment |
| `pub fn set_override(&self, override_colorize: bool)` | forces true/false and ignores the environment |
| `pub fn unset_override(&self)` | removes the override |

### `pub static SHOULD_COLORIZE: std::sync::LazyLock<ShouldColorize>`

Doc: "The persistent ShouldColorize." It is initialised with `ShouldColorize::from_env()` on
first access, and this global instance is what `Display` consults.

### `pub fn set_override(override_colorize: bool)`
Equivalent to `SHOULD_COLORIZE.set_override(override_colorize)`. Doc mentions `example/control.rs`.

### `pub fn unset_override()`
Equivalent to `SHOULD_COLORIZE.unset_override()`.

### `#[cfg(windows)] pub fn set_virtual_terminal(use_virtual: bool) -> Result<(), ()>`
Windows only. Always returns `Ok(())`. See 00-overview.md.

## Module `colored::customcolors`

Doc: "Custom colors support." Contains only `CustomColor` (above).

## Item count

Public named items: 3 modules (root, `control`, `customcolors`); 7 types (`Colorize`,
`ColoredString`, `Color`, `Style`, `Styles`, `CustomColor`, `ShouldColorize`); 1 static; 3
free functions (one Windows-only); 55 trait methods; 7 + 2 + 11 + 1 + 4 = 25 inherent methods;
4 + 3 = 7 public fields; 18 + 9 = 27 enum variants. That makes 128 named items, before trait impls.
