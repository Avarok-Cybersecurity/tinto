//! Pure escape assembly: the opening SGR sequence of a value, and locating the resets in its
//! input that have to be re-armed.

use crate::code::{Layer, Sgr};
use crate::tables::{CSI, RESET, STYLE_ORDER};
use crate::{Color, Style};

/// The longest style run, `1;2;4;7;3;5;8;9`.
const STYLE_RUN_MAX: usize = 15;

/// For every bit set, its style codes in output order, joined by `;`. Derived at compile
/// time from [`STYLE_ORDER`].
const STYLE_RUNS: [([u8; STYLE_RUN_MAX], u8); 256] = style_runs();

const fn style_runs() -> [([u8; STYLE_RUN_MAX], u8); 256] {
    let mut runs = [([0u8; STYLE_RUN_MAX], 0u8); 256];
    let mut bits = 0;
    while bits < 256 {
        let mut len = 0;
        let mut i = 0;
        while i < STYLE_ORDER.len() {
            let (style, code) = STYLE_ORDER[i];
            if bits & style.bit() as usize != 0 {
                if len > 0 {
                    runs[bits].0[len] = b';';
                    len += 1;
                }
                let code = code.as_bytes();
                let mut j = 0;
                while j < code.len() {
                    runs[bits].0[len] = code[j];
                    len += 1;
                    j += 1;
                }
            }
            i += 1;
        }
        runs[bits].1 = len as u8;
        bits += 1;
    }
    runs
}

/// `ESC [ <styles> ; <background> ; <foreground> m`, with absent groups and their separators
/// left out. `truecolor` says whether a `TrueColor` may be written as 24-bit.
pub(crate) fn prefix(style: Style, bg: Option<Color>, fg: Option<Color>, truecolor: bool) -> Sgr {
    let mut sgr = Sgr::new();
    sgr.push(CSI);
    let (run, len) = &STYLE_RUNS[usize::from(style.bits())];
    sgr.push_bytes(&run[..usize::from(*len)]);
    let mut separate = *len > 0;
    for (color, layer) in [(bg, Layer::Bg), (fg, Layer::Fg)] {
        if let Some(color) = color {
            if separate {
                sgr.push(";");
            }
            sgr.push_color(color, layer, truecolor);
            separate = true;
        }
    }
    sgr.push("m");
    sgr
}

/// The byte offset just past the first reset (`ESC [ 0 m`) in `text`, if any.
pub(crate) fn reset_end(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut from = 0;
    while let Some(i) = text[from..].find('\x1b') {
        let at = from + i;
        if bytes[at..].starts_with(RESET.as_bytes()) {
            return Some(at + RESET.len());
        }
        from = at + 1;
    }
    None
}

/// Calls `emit` with the pieces of `input` with `prefix` written again after every reset.
pub(crate) fn rearmed<E>(
    input: &str,
    prefix: &str,
    mut emit: impl FnMut(&str) -> Result<(), E>,
) -> Result<(), E> {
    let mut rest = input;
    while let Some(end) = reset_end(rest) {
        emit(&rest[..end])?;
        emit(prefix)?;
        rest = &rest[end..];
    }
    emit(rest)
}

#[cfg(test)]
#[path = "escape_tests.rs"]
mod tests;
