//! `ColoredString`: text plus the colours and style it is written with.

use std::ops::{Deref, DerefMut};

use crate::{Color, Style};

/// Text with an optional foreground, an optional background and a set of style switches.
///
/// `Display` writes the text inside one escape sequence and a reset when colour is on (see
/// [`control`](crate::control)), and the text alone otherwise. Width, fill, alignment and
/// precision apply to the text, inside the escapes.
#[non_exhaustive]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColoredString {
    /// The text.
    pub input: String,
    /// The foreground colour; `None` keeps the terminal's.
    pub fgcolor: Option<Color>,
    /// The background colour; `None` keeps the terminal's.
    pub bgcolor: Option<Color>,
    /// The style switches.
    pub style: Style,
}

impl ColoredString {
    /// The foreground colour.
    #[deprecated(note = "Deprecated due to the exposing of the fgcolor struct field.")]
    pub fn fgcolor(&self) -> Option<Color> {
        self.fgcolor
    }

    /// The background colour.
    #[deprecated(note = "Deprecated due to the exposing of the bgcolor struct field.")]
    pub fn bgcolor(&self) -> Option<Color> {
        self.bgcolor
    }

    /// The style switches.
    #[deprecated(note = "Deprecated due to the exposing of the style struct field.")]
    pub fn style(&self) -> Style {
        self.style
    }

    /// Removes the foreground colour.
    pub fn clear_fgcolor(&mut self) {
        self.fgcolor = None;
    }

    /// Removes the background colour.
    pub fn clear_bgcolor(&mut self) {
        self.bgcolor = None;
    }

    /// Removes every style switch.
    pub fn clear_style(&mut self) {
        self.style = Style::default();
    }

    /// Whether there is nothing to apply: no colours and no style switch.
    pub fn is_plain(&self) -> bool {
        self.fgcolor.is_none() && self.bgcolor.is_none() && self.style == Style::default()
    }
}

impl Deref for ColoredString {
    type Target = str;

    fn deref(&self) -> &str {
        &self.input
    }
}

impl DerefMut for ColoredString {
    fn deref_mut(&mut self) -> &mut str {
        &mut self.input[..]
    }
}

impl From<String> for ColoredString {
    /// Plain text, taking the `String` without copying it.
    fn from(s: String) -> Self {
        ColoredString {
            input: s,
            ..ColoredString::default()
        }
    }
}

impl<'a> From<&'a str> for ColoredString {
    /// Plain text, copied.
    fn from(s: &'a str) -> Self {
        ColoredString::from(String::from(s))
    }
}
