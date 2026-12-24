# Style and Styles

Methods, variants and the 64 operator impls.

| item | status | how proved / note |
|---|---|---|
| `pub struct Style(u8)` (private field) | same | `Debug` is `Style(n)`; golden |
| `Style::contains(self, Styles) -> bool` | same | `Clear` always true; golden, differential |
| `Style::add(&mut self, Styles)` | same | golden, differential |
| `Style::remove(&mut self, Styles)` | same | golden, differential |
| `Style::bold(self) -> Self` | same | golden |
| `Style::dimmed(self) -> Self` | same | golden |
| `Style::underline(self) -> Self` | same | golden |
| `Style::reversed(self) -> Self` | same | golden |
| `Style::italic(self) -> Self` | same | golden |
| `Style::blink(self) -> Self` | same | golden |
| `Style::hidden(self) -> Self` | same | golden |
| `Style::strikethrough(self) -> Self` | same | golden |
| `Style`: `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Default` | same | derived; golden |
| `impl From<Styles> for Style` | same | golden |
| `impl From<&Styles> for Style` | same | golden |
| `impl FromIterator<Styles> for Style` | same | golden |
| `pub enum Styles` | same | 9 variants in declaration order |
| variant `Styles::Clear` | same | golden |
| variant `Styles::Bold` | same | golden |
| variant `Styles::Dimmed` | same | golden |
| variant `Styles::Underline` | same | golden |
| variant `Styles::Reversed` | same | golden |
| variant `Styles::Italic` | same | golden |
| variant `Styles::Blink` | same | golden |
| variant `Styles::Hidden` | same | golden |
| variant `Styles::Strikethrough` | same | golden |
| `Styles`: `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq` | same | derived; golden |
| `impl BitOr<Style> for Style` | same | `Output = Style`; golden, differential |
| `impl BitOr<&Style> for Style` | same | `Output = Style`; golden, differential |
| `impl BitOr<Styles> for Style` | same | `Output = Style`; golden, differential |
| `impl BitOr<&Styles> for Style` | same | `Output = Style`; golden, differential |
| `impl BitOr<Style> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitOr<&Style> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitOr<Styles> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitOr<&Styles> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitOr<Style> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitOr<&Style> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitOr<Styles> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitOr<&Styles> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitOr<Style> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitOr<&Style> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitOr<Styles> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitOr<&Styles> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitAnd<Style> for Style` | same | `Output = Style`; golden, differential |
| `impl BitAnd<&Style> for Style` | same | `Output = Style`; golden, differential |
| `impl BitAnd<Styles> for Style` | same | `Output = Style`; golden, differential |
| `impl BitAnd<&Styles> for Style` | same | `Output = Style`; golden, differential |
| `impl BitAnd<Style> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitAnd<&Style> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitAnd<Styles> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitAnd<&Styles> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitAnd<Style> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitAnd<&Style> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitAnd<Styles> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitAnd<&Styles> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitAnd<Style> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitAnd<&Style> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitAnd<Styles> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitAnd<&Styles> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitXor<Style> for Style` | same | `Output = Style`; golden, differential |
| `impl BitXor<&Style> for Style` | same | `Output = Style`; golden, differential |
| `impl BitXor<Styles> for Style` | same | `Output = Style`; golden, differential |
| `impl BitXor<&Styles> for Style` | same | `Output = Style`; golden, differential |
| `impl BitXor<Style> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitXor<&Style> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitXor<Styles> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitXor<&Styles> for &Style` | same | `Output = Style`; golden, differential |
| `impl BitXor<Style> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitXor<&Style> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitXor<Styles> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitXor<&Styles> for Styles` | same | `Output = Style`; golden, differential |
| `impl BitXor<Style> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitXor<&Style> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitXor<Styles> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitXor<&Styles> for &Styles` | same | `Output = Style`; golden, differential |
| `impl BitOrAssign<Style> for Style` | same | parameter `other`; golden, differential |
| `impl BitOrAssign<&Style> for Style` | same | parameter `other`; golden, differential |
| `impl BitOrAssign<Styles> for Style` | same | parameter `other`; golden, differential |
| `impl BitOrAssign<&Styles> for Style` | same | parameter `other`; golden, differential |
| `impl BitAndAssign<Style> for Style` | same | parameter `other`; golden, differential |
| `impl BitAndAssign<&Style> for Style` | same | parameter `other`; golden, differential |
| `impl BitAndAssign<Styles> for Style` | same | parameter `other`; golden, differential |
| `impl BitAndAssign<&Styles> for Style` | same | parameter `other`; golden, differential |
| `impl BitXorAssign<Style> for Style` | same | parameter `other`; golden, differential |
| `impl BitXorAssign<&Style> for Style` | same | parameter `other`; golden, differential |
| `impl BitXorAssign<Styles> for Style` | same | parameter `other`; golden, differential |
| `impl BitXorAssign<&Styles> for Style` | same | parameter `other`; golden, differential |
| `impl Not for Style` | same | complement over 8 bits; golden, differential |
| `impl Not for &Style` | same | complement over 8 bits; golden, differential |
| `impl Not for Styles` | same | complement over 8 bits; golden, differential |
| `impl Not for &Styles` | same | complement over 8 bits; golden, differential |
| no `*Assign` on `Styles`, no `Default`/`From<Style>` on `Styles`, no `Hash` | same | none implemented |
