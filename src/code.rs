//! Pure assembly of SGR parameter text into a fixed stack buffer.

use crate::tables::{Basic, BASIC};
use crate::Color;

/// Capacity of [`Sgr`]. The longest escape prefix tinto writes is
/// `ESC[1;2;4;7;3;5;8;9;48;2;255;255;255;38;2;255;255;255m`, 52 bytes.
pub(crate) const SGR_CAPACITY: usize = 64;

/// Room past the capacity, so that fixed-size chunks can be copied whole and the length
/// advanced by their used part: a constant-size copy compiles to a few moves.
const HEADROOM: usize = 16;

/// A code no longer than four bytes, padded, with its length.
type Padded = ([u8; 4], u8);

const fn padded(code: &str) -> Padded {
    let bytes = code.as_bytes();
    let mut out = [0u8; 4];
    let mut i = 0;
    while i < bytes.len() {
        out[i] = bytes[i];
        i += 1;
    }
    (out, bytes.len() as u8)
}

/// [`BASIC`]'s codes as padded chunks, `[fg, bg]` per colour. Derived at compile time.
const BASIC_PADDED: [[Padded; 2]; 16] = {
    let mut out = [[([0u8; 4], 0u8); 2]; 16];
    let mut i = 0;
    while i < 16 {
        out[i] = [padded(BASIC[i].fg), padded(BASIC[i].bg)];
        i += 1;
    }
    out
};

/// Which layer a colour code selects.
#[derive(Clone, Copy)]
pub(crate) enum Layer {
    Fg,
    Bg,
}

impl Layer {
    pub(crate) const fn basic_code(self, basic: &Basic) -> &'static str {
        match self {
            Layer::Fg => basic.fg,
            Layer::Bg => basic.bg,
        }
    }

    const fn index(self) -> usize {
        match self {
            Layer::Fg => 0,
            Layer::Bg => 1,
        }
    }

    const fn extended(self) -> &'static str {
        match self {
            Layer::Fg => "38",
            Layer::Bg => "48",
        }
    }
}

/// ASCII text built on the stack; never allocates.
pub(crate) struct Sgr {
    buf: [u8; SGR_CAPACITY + HEADROOM],
    len: usize,
}

impl Sgr {
    pub(crate) const fn new() -> Self {
        Sgr {
            buf: [0; SGR_CAPACITY + HEADROOM],
            len: 0,
        }
    }

    pub(crate) fn push(&mut self, text: &str) {
        self.push_bytes(text.as_bytes());
    }

    /// Appends ASCII bytes.
    pub(crate) fn push_bytes(&mut self, ascii: &[u8]) {
        let end = self.len + ascii.len();
        self.buf[self.len..end].copy_from_slice(ascii);
        self.len = end;
    }

    /// Copies all of `chunk` and keeps its first `len` bytes; `N` must not exceed the
    /// headroom.
    pub(crate) fn push_padded<const N: usize>(&mut self, chunk: &[u8; N], len: u8) {
        self.buf[self.len..self.len + N].copy_from_slice(chunk);
        self.len += usize::from(len);
    }

    pub(crate) fn push_u8(&mut self, n: u8) {
        let digit = |d: u8| b'0' + d;
        let (digits, len) = match n {
            0..=9 => ([digit(n), 0, 0], 1),
            10..=99 => ([digit(n / 10), digit(n % 10), 0], 2),
            _ => ([digit(n / 100), digit(n / 10 % 10), digit(n % 10)], 3),
        };
        self.push_padded(&digits, len);
    }

    /// The text so far. Only ASCII is ever pushed, so the conversion cannot fail.
    pub(crate) fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buf[..self.len]).unwrap_or_default()
    }

    /// Appends the parameters of `color` on `layer`. `truecolor` says whether 24-bit colour
    /// may be written; when false a `TrueColor` falls back to the nearest basic colour.
    pub(crate) fn push_color(&mut self, color: Color, layer: Layer, truecolor: bool) {
        match color {
            Color::AnsiColor(n) => {
                self.push(layer.extended());
                self.push(";5;");
                self.push_u8(n);
            }
            Color::TrueColor { r, g, b } if truecolor => {
                self.push(layer.extended());
                self.push(";2;");
                self.push_u8(r);
                self.push(";");
                self.push_u8(g);
                self.push(";");
                self.push_u8(b);
            }
            Color::TrueColor { r, g, b } => self.push_basic(nearest(r, g, b), layer),
            basic => self.push_basic(basic.basic_index().unwrap_or_default(), layer),
        }
    }
}

impl Sgr {
    fn push_basic(&mut self, index: usize, layer: Layer) {
        let (code, len) = &BASIC_PADDED[index][layer.index()];
        self.push_padded(code, *len);
    }
}

/// Index in [`BASIC`] of the colour nearest to (r, g, b) by squared Euclidean distance;
/// ties go to the earlier entry.
pub(crate) fn nearest(r: u8, g: u8, b: u8) -> usize {
    let target = [r, g, b];
    let mut best = 0;
    let mut best_distance = u32::MAX;
    for (i, entry) in BASIC.iter().enumerate() {
        let distance: u32 = entry
            .rgb
            .iter()
            .zip(target)
            .map(|(&p, t)| u32::from(p.abs_diff(t)).pow(2))
            .sum();
        if distance < best_distance {
            best = i;
            best_distance = distance;
        }
    }
    best
}

#[cfg(test)]
#[path = "code_tests.rs"]
mod tests;
