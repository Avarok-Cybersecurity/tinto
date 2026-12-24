//! 24-bit colours given as red, green and blue channels.

/// A 24-bit colour. Passing one to [`Colorize::custom_color`](crate::Colorize::custom_color)
/// gives a [`Color::TrueColor`](crate::Color::TrueColor).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CustomColor {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl CustomColor {
    /// A colour from its three channels.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        CustomColor { r, g, b }
    }
}

impl From<(u8, u8, u8)> for CustomColor {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        CustomColor { r, g, b }
    }
}
