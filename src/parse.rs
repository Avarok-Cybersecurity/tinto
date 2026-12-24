//! Pure parsing of colour names and `#rgb` / `#rrggbb` hex strings.

use crate::tables::NAMES;
use crate::Color;

/// Parses a colour name (case-insensitive, Unicode lower-casing) or a hex colour.
///
/// Hex channels are cut at byte offsets, so a multi-byte character straddling a channel
/// boundary panics like any out-of-boundary `str` slice. That panic is part of the interface
/// being matched (docs/spec/07-edge-cases.md).
pub(crate) fn parse_color(src: &str) -> Result<Color, ()> {
    if src.starts_with('#') {
        return parse_hex(src);
    }
    if src.is_ascii() {
        return NAMES
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(src))
            .map(|&(_, color)| color)
            .ok_or(());
    }
    let lower = src.to_lowercase();
    NAMES
        .iter()
        .find(|(name, _)| *name == lower)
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
