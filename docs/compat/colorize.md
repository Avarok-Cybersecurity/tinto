# Colorize

The trait, its two impls and its 55 methods, in declaration order. Every method takes `self` by value and returns `ColoredString`.

| item | status | how proved / note |
|---|---|---|
| `pub trait Colorize: Sized` | same | not dyn-compatible; generic methods; declared in the spec's order |
| `impl Colorize for &str` | same | copies the text into a new `String`; golden, differential |
| `impl Colorize for ColoredString` | same | changes only the named attribute; golden, differential |
| no `impl Colorize for String` | same | `String` works through auto-deref (`tests/api.rs`) |
| `Colorize::black` | same | golden, differential |
| `Colorize::red` | same | golden, differential |
| `Colorize::green` | same | golden, differential |
| `Colorize::yellow` | same | golden, differential |
| `Colorize::blue` | same | golden, differential |
| `Colorize::magenta` | same | golden, differential |
| `Colorize::purple` | same | golden, differential; Magenta codes |
| `Colorize::cyan` | same | golden, differential |
| `Colorize::white` | same | golden, differential |
| `Colorize::bright_black` | same | golden, differential |
| `Colorize::bright_red` | same | golden, differential |
| `Colorize::bright_green` | same | golden, differential |
| `Colorize::bright_yellow` | same | golden, differential |
| `Colorize::bright_blue` | same | golden, differential |
| `Colorize::bright_magenta` | same | golden, differential |
| `Colorize::bright_purple` | same | golden, differential; BrightMagenta codes |
| `Colorize::bright_cyan` | same | golden, differential |
| `Colorize::bright_white` | same | golden, differential |
| `Colorize::truecolor(r, g, b)` | same | golden, differential |
| `Colorize::custom_color<C: Into<CustomColor>>` | same | golden, differential |
| `Colorize::ansi_color<T: Into<u8>>` | same | golden, differential |
| `Colorize::color<C: Into<Color>> (required)` | same | golden, differential |
| `Colorize::on_black` | same | golden, differential |
| `Colorize::on_red` | same | golden, differential |
| `Colorize::on_green` | same | golden, differential |
| `Colorize::on_yellow` | same | golden, differential |
| `Colorize::on_blue` | same | golden, differential |
| `Colorize::on_magenta` | same | golden, differential |
| `Colorize::on_purple` | same | golden, differential; Magenta codes |
| `Colorize::on_cyan` | same | golden, differential |
| `Colorize::on_white` | same | golden, differential |
| `Colorize::on_bright_black` | same | golden, differential |
| `Colorize::on_bright_red` | same | golden, differential |
| `Colorize::on_bright_green` | same | golden, differential |
| `Colorize::on_bright_yellow` | same | golden, differential |
| `Colorize::on_bright_blue` | same | golden, differential |
| `Colorize::on_bright_magenta` | same | golden, differential |
| `Colorize::on_bright_purple` | same | golden, differential; BrightMagenta codes |
| `Colorize::on_bright_cyan` | same | golden, differential |
| `Colorize::on_bright_white` | same | golden, differential |
| `Colorize::on_truecolor(r, g, b)` | same | golden, differential |
| `Colorize::on_custom_color<C: Into<CustomColor>>` | same | golden, differential |
| `Colorize::on_ansi_color<T: Into<u8>>` | same | golden, differential |
| `Colorize::on_color<C: Into<Color>> (required)` | same | golden, differential |
| `Colorize::clear (required)` | same | golden, differential |
| `Colorize::normal (required)` | same | golden, differential |
| `Colorize::bold (required)` | same | golden, differential |
| `Colorize::dimmed (required)` | same | golden, differential |
| `Colorize::italic (required)` | same | golden, differential |
| `Colorize::underline (required)` | same | golden, differential |
| `Colorize::blink (required)` | same | golden, differential |
| `Colorize::reverse` (required; `#[deprecated(since = "1.5.2", note = "Users should use reversed instead")]`) | same | golden, differential |
| `Colorize::reversed (required)` | same | golden, differential |
| `Colorize::hidden (required)` | same | golden, differential |
| `Colorize::strikethrough (required)` | same | golden, differential |
