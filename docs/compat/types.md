# ColoredString, Color, CustomColor

Fields, inherent methods and trait impls.

| item | status | how proved / note |
|---|---|---|
| `#[non_exhaustive] pub struct ColoredString` | same | fields public, struct literal only inside the crate |
| field `input: String` | same | golden |
| field `fgcolor: Option<Color>` | same | golden |
| field `bgcolor: Option<Color>` | same | golden |
| field `style: Style` | same | golden |
| `fgcolor(&self) -> Option<Color>` | same | `#[deprecated(note = "Deprecated due to the exposing of the fgcolor struct field.")]`; returns the foreground (`tests/api.rs`) |
| `bgcolor(&self) -> Option<Color>` | same | `#[deprecated(note = "Deprecated due to the exposing of the bgcolor struct field.")]` |
| `style(&self) -> Style` | same | `#[deprecated(note = "Deprecated due to the exposing of the style struct field.")]` |
| `clear_fgcolor(&mut self)` | same | golden, differential |
| `clear_bgcolor(&mut self)` | same | golden, differential |
| `clear_style(&mut self)` | same | golden, differential |
| `is_plain(&self) -> bool` | same | golden, differential |
| `impl Clone` | same | derived |
| `impl Debug` (derived) | same | field order input, fgcolor, bgcolor, style; golden, differential (`{:?}`, `{:#?}`, `{:>w$?}`) |
| `impl Default` (derived) | same | golden |
| `impl PartialEq, Eq` (derived) | same | all four fields; `tests/api.rs` |
| `impl Deref<Target = str>` | same | `tests/api.rs` |
| `impl DerefMut` | same | golden (`make_ascii_uppercase`), `tests/api.rs` |
| `impl From<String>` | same | moves the `String`, no copy; plain |
| `impl<'a> From<&'a str>` | same | copies; plain |
| `impl Display` | same | [behaviours](behaviours.md); golden, differential, upstream suite |
| `impl From<ColoredString> for Box<dyn Error>` | same | lazy formatting, ignores the format spec, `Debug` = `Display`, `source()` is `None`; golden, differential, `tests/api.rs` |
| auto traits Send, Sync, Unpin, UnwindSafe, RefUnwindSafe, Freeze | same | `tests/api.rs` (Freeze by construction: no interior mutability) |
| `pub enum Color` (no `#[repr]`) | same | 18 variants in declaration order |
| variant `Color::Black` | same | golden, differential |
| variant `Color::Red` | same | golden, differential |
| variant `Color::Green` | same | golden, differential |
| variant `Color::Yellow` | same | golden, differential |
| variant `Color::Blue` | same | golden, differential |
| variant `Color::Magenta` | same | golden, differential |
| variant `Color::Cyan` | same | golden, differential |
| variant `Color::White` | same | golden, differential |
| variant `Color::BrightBlack` | same | golden, differential |
| variant `Color::BrightRed` | same | golden, differential |
| variant `Color::BrightGreen` | same | golden, differential |
| variant `Color::BrightYellow` | same | golden, differential |
| variant `Color::BrightBlue` | same | golden, differential |
| variant `Color::BrightMagenta` | same | golden, differential |
| variant `Color::BrightCyan` | same | golden, differential |
| variant `Color::BrightWhite` | same | golden, differential |
| variant `Color::AnsiColor(u8)` | same | golden, differential |
| variant `Color::TrueColor { r: u8, g: u8, b: u8 }` | same | golden, differential |
| `Color::to_fg_str(&self) -> Cow<'static, str>` | same | static text for basic colours; COLORTERM read per call for TrueColor; golden, differential |
| `Color::to_bg_str(&self) -> Cow<'static, str>` | same | golden, differential |
| `Color`: `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq` | same | derived; golden |
| `impl FromStr for Color` (`type Err = ()`) | same | names after Unicode lower-casing, hex after lower-casing, byte-offset panics; golden, differential (with `catch_unwind`) |
| `impl From<&str> for Color` | same | error → `White`; golden, differential |
| `impl From<String> for Color` | same | same as `From<&str>`; golden, differential |
| `pub struct CustomColor { pub r, pub g, pub b }` | same | not non_exhaustive |
| `CustomColor::new` (`const fn`) | same | golden |
| `CustomColor`: `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq` | same | derived; golden |
| `impl From<(u8, u8, u8)> for CustomColor` | same | golden |
| no `Hash`, `PartialOrd`, `Ord`, `Display` (except ColoredString), serde, `Default` on Color/CustomColor | same | none implemented |
