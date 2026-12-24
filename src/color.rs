//! The `Color` enum and its SGR parameter strings.

use std::borrow::Cow;
use std::str::FromStr;

use crate::code::{Layer, Sgr};
use crate::env::{colorterm_is_truecolor, StdEnvironment};
use crate::tables::BASIC;

/// A terminal colour: one of the sixteen basic colours, an entry of the 256-colour palette,
/// or a 24-bit colour.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    AnsiColor(u8),
    TrueColor { r: u8, g: u8, b: u8 },
}

impl Color {
    /// The SGR parameters that select this colour as the foreground, without `ESC [` and `m`.
    ///
    /// A `TrueColor` is written as `38;2;r;g;b` only when `COLORTERM` is `truecolor` or
    /// `24bit`; otherwise the nearest basic colour's code is returned.
    pub fn to_fg_str(&self) -> Cow<'static, str> {
        self.code(Layer::Fg)
    }

    /// The SGR parameters that select this colour as the background (see [`Color::to_fg_str`]).
    pub fn to_bg_str(&self) -> Cow<'static, str> {
        self.code(Layer::Bg)
    }

    fn code(&self, layer: Layer) -> Cow<'static, str> {
        if let Some(i) = self.basic_index() {
            return Cow::Borrowed(layer.basic_code(&BASIC[i]));
        }
        let truecolor = self.is_truecolor() && colorterm_is_truecolor(&StdEnvironment);
        let mut sgr = Sgr::new();
        sgr.push_color(*self, layer, truecolor);
        Cow::Owned(sgr.as_str().to_owned())
    }

    /// Position in [`BASIC`] for the sixteen basic colours.
    pub(crate) const fn basic_index(self) -> Option<usize> {
        Some(match self {
            Color::Black => 0,
            Color::Red => 1,
            Color::Green => 2,
            Color::Yellow => 3,
            Color::Blue => 4,
            Color::Magenta => 5,
            Color::Cyan => 6,
            Color::White => 7,
            Color::BrightBlack => 8,
            Color::BrightRed => 9,
            Color::BrightGreen => 10,
            Color::BrightYellow => 11,
            Color::BrightBlue => 12,
            Color::BrightMagenta => 13,
            Color::BrightCyan => 14,
            Color::BrightWhite => 15,
            Color::AnsiColor(_) | Color::TrueColor { .. } => return None,
        })
    }

    pub(crate) const fn is_truecolor(self) -> bool {
        matches!(self, Color::TrueColor { .. })
    }
}

impl FromStr for Color {
    type Err = ();

    fn from_str(src: &str) -> Result<Self, Self::Err> {
        crate::parse::parse_color(src)
    }
}

impl From<&str> for Color {
    /// Parses like [`FromStr`]; text that is not a colour becomes [`Color::White`].
    fn from(src: &str) -> Self {
        src.parse().unwrap_or(Color::White)
    }
}

impl From<String> for Color {
    /// Same as `Color::from(src.as_str())`.
    fn from(src: String) -> Self {
        Color::from(src.as_str())
    }
}
