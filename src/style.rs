//! `Style`, a set of text switches, and `Styles`, one switch.

/// One text style switch. `Clear` stands for "no switch".
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Styles {
    Clear,
    Bold,
    Dimmed,
    Underline,
    Reversed,
    Italic,
    Blink,
    Hidden,
    Strikethrough,
}

impl Styles {
    /// The bit this switch occupies in a [`Style`]; `Clear` has none.
    pub(crate) const fn bit(self) -> u8 {
        match self {
            Styles::Clear => 0,
            Styles::Bold => 1,
            Styles::Underline => 2,
            Styles::Reversed => 4,
            Styles::Italic => 8,
            Styles::Blink => 16,
            Styles::Hidden => 32,
            Styles::Dimmed => 64,
            Styles::Strikethrough => 128,
        }
    }
}

/// A set of [`Styles`] switches. Combine sets with `|`, `&`, `^` and `!`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Style(u8);

impl Style {
    pub(crate) const fn bits(self) -> u8 {
        self.0
    }

    pub(crate) const fn from_bits(bits: u8) -> Self {
        Style(bits)
    }

    /// Whether `style` is switched on. Every set contains [`Styles::Clear`].
    pub fn contains(self, style: Styles) -> bool {
        self.0 & style.bit() == style.bit()
    }

    /// Switches `two` on.
    pub fn add(&mut self, two: Styles) {
        self.0 |= two.bit();
    }

    /// Switches `two` off.
    pub fn remove(&mut self, two: Styles) {
        self.0 &= !two.bit();
    }

    /// This set with bold added.
    pub fn bold(self) -> Self {
        self.with(Styles::Bold)
    }

    /// This set with dimmed added.
    pub fn dimmed(self) -> Self {
        self.with(Styles::Dimmed)
    }

    /// This set with underline added.
    pub fn underline(self) -> Self {
        self.with(Styles::Underline)
    }

    /// This set with reversed added.
    pub fn reversed(self) -> Self {
        self.with(Styles::Reversed)
    }

    /// This set with italic added.
    pub fn italic(self) -> Self {
        self.with(Styles::Italic)
    }

    /// This set with blink added.
    pub fn blink(self) -> Self {
        self.with(Styles::Blink)
    }

    /// This set with hidden added.
    pub fn hidden(self) -> Self {
        self.with(Styles::Hidden)
    }

    /// This set with strikethrough added.
    pub fn strikethrough(self) -> Self {
        self.with(Styles::Strikethrough)
    }

    const fn with(self, style: Styles) -> Self {
        Style(self.0 | style.bit())
    }
}

impl From<Styles> for Style {
    fn from(value: Styles) -> Self {
        Style(value.bit())
    }
}

impl From<&Styles> for Style {
    fn from(value: &Styles) -> Self {
        Style(value.bit())
    }
}

impl FromIterator<Styles> for Style {
    fn from_iter<T: IntoIterator<Item = Styles>>(iter: T) -> Self {
        Style(iter.into_iter().fold(0, |bits, s| bits | s.bit()))
    }
}
