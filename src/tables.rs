//! The single source of every code and name tinto writes or reads. Everything else derives
//! from these tables: `to_fg_str`, `to_bg_str`, the escape prefix, the nearest-colour fallback
//! and string parsing.

use crate::{Color, Styles};

/// One of the sixteen basic colours: its SGR codes and its reference RGB. Indexed by
/// [`Color::basic_index`].
pub(crate) struct Basic {
    // Read only by the compile-time order check below, which rustc before 1.8x does not
    // count as a use.
    #[allow(dead_code)]
    pub color: Color,
    pub fg: &'static str,
    pub bg: &'static str,
    pub rgb: [u8; 3],
}

const fn basic(color: Color, fg: &'static str, bg: &'static str, rgb: [u8; 3]) -> Basic {
    Basic { color, fg, bg, rgb }
}

/// The basic colours in declaration order, which is also the tie-break order of the
/// nearest-colour search. RGB is the xterm default palette.
pub(crate) const BASIC: [Basic; 16] = [
    basic(Color::Black, "30", "40", [0, 0, 0]),
    basic(Color::Red, "31", "41", [205, 0, 0]),
    basic(Color::Green, "32", "42", [0, 205, 0]),
    basic(Color::Yellow, "33", "43", [205, 205, 0]),
    basic(Color::Blue, "34", "44", [0, 0, 238]),
    basic(Color::Magenta, "35", "45", [205, 0, 205]),
    basic(Color::Cyan, "36", "46", [0, 205, 205]),
    basic(Color::White, "37", "47", [229, 229, 229]),
    basic(Color::BrightBlack, "90", "100", [127, 127, 127]),
    basic(Color::BrightRed, "91", "101", [255, 0, 0]),
    basic(Color::BrightGreen, "92", "102", [0, 255, 0]),
    basic(Color::BrightYellow, "93", "103", [255, 255, 0]),
    basic(Color::BrightBlue, "94", "104", [92, 92, 255]),
    basic(Color::BrightMagenta, "95", "105", [255, 0, 255]),
    basic(Color::BrightCyan, "96", "106", [0, 255, 255]),
    basic(Color::BrightWhite, "97", "107", [255, 255, 255]),
];

// Every row must sit at its colour's `basic_index`, or the crate does not compile.
const _: () = {
    let mut i = 0;
    while i < BASIC.len() {
        match BASIC[i].color.basic_index() {
            Some(at) if at == i => {}
            _ => panic!("BASIC row out of declaration order"),
        }
        i += 1;
    }
};

/// The style switches in the order their codes are written, with each code.
pub(crate) const STYLE_ORDER: [(Styles, &str); 8] = [
    (Styles::Bold, "1"),
    (Styles::Dimmed, "2"),
    (Styles::Underline, "4"),
    (Styles::Reversed, "7"),
    (Styles::Italic, "3"),
    (Styles::Blink, "5"),
    (Styles::Hidden, "8"),
    (Styles::Strikethrough, "9"),
];

/// Colour names accepted by `Color::from_str`, compared after lower-casing.
pub(crate) const NAMES: [(&str, Color); 17] = [
    ("black", Color::Black),
    ("red", Color::Red),
    ("green", Color::Green),
    ("yellow", Color::Yellow),
    ("blue", Color::Blue),
    ("magenta", Color::Magenta),
    ("purple", Color::Magenta),
    ("cyan", Color::Cyan),
    ("white", Color::White),
    ("bright black", Color::BrightBlack),
    ("bright red", Color::BrightRed),
    ("bright green", Color::BrightGreen),
    ("bright yellow", Color::BrightYellow),
    ("bright blue", Color::BrightBlue),
    ("bright magenta", Color::BrightMagenta),
    ("bright cyan", Color::BrightCyan),
    ("bright white", Color::BrightWhite),
];

/// SGR introducer and the reset that ends every escaped value.
pub(crate) const CSI: &str = "\x1b[";
pub(crate) const RESET: &str = "\x1b[0m";
