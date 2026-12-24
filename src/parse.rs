//! Pure parsing of colour names and `#rgb` / `#rrggbb` hex strings.

use crate::tables::NAMES;
use crate::Color;

/// Parses a colour name or a hex colour, both after Unicode lower-casing of the whole input.
///
/// Hex channels are cut at byte offsets of the lower-cased text, so a multi-byte character
/// straddling a channel boundary panics like any out-of-boundary `str` slice. Lower-casing
/// can change the byte length (`Ⱥ` is 2 bytes, `ⱥ` is 3). That panic is part of the interface
/// being matched (docs/spec/07-edge-cases.md, and the oracle in tests/differential).
pub(crate) fn parse_color(src: &str) -> Result<Color, ()> {
    if src.is_ascii() {
        // ASCII lower-casing keeps every byte offset and hex digits are case-insensitive,
        // so the input can be used as it is.
        return parse_lowercase(src, |name| name.eq_ignore_ascii_case(src));
    }
    let lower = src.to_lowercase();
    parse_lowercase(&lower, |name| name == lower)
}

fn parse_lowercase(lower: &str, is_name: impl Fn(&str) -> bool) -> Result<Color, ()> {
    if lower.starts_with('#') {
        return parse_hex(lower);
    }
    NAMES
        .iter()
        .find(|(name, _)| is_name(name))
        .map(|&(_, color)| color)
        .ok_or(())
}

fn parse_hex(src: &str) -> Result<Color, ()> {
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&src[range], 16).map_err(drop);
    match src.len() {
        7 => Ok(Color::TrueColor {
            r: channel(1..3)?,
            g: channel(3..5)?,
            b: channel(5..7)?,
        }),
        4 => Ok(Color::TrueColor {
            r: channel(1..2)? * 17,
            g: channel(2..3)? * 17,
            b: channel(3..4)? * 17,
        }),
        _ => Err(()),
    }
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
