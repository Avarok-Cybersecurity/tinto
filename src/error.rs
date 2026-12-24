//! `Box<dyn Error>` from a `ColoredString`.

use std::error::Error;
use std::fmt;

use crate::ColoredString;

/// The boxed error: formats its value when displayed, with no format spec, so the colour
/// decision is the one in force at display time.
struct ColoredError(ColoredString);

impl fmt::Display for ColoredError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Debug for ColoredError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for ColoredError {}

impl From<ColoredString> for Box<dyn Error> {
    fn from(cs: ColoredString) -> Self {
        Box::new(ColoredError(cs))
    }
}
