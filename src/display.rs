//! `Display` for `ColoredString`: the escape prefix from a stack buffer, the input written
//! in place with embedded resets re-armed, and the constant reset suffix.

use std::fmt;

use crate::control::SHOULD_COLORIZE;
use crate::env::{colorterm_is_truecolor, StdEnvironment};
use crate::escape::{prefix, rearmed, reset_end};
use crate::tables::RESET;
use crate::ColoredString;

impl fmt::Display for ColoredString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if cfg!(feature = "no-color") || self.is_plain() || !SHOULD_COLORIZE.should_colorize() {
            return f.pad(&self.input);
        }
        let wants_truecolor = self.fgcolor.is_some_and(|c| c.is_truecolor())
            || self.bgcolor.is_some_and(|c| c.is_truecolor());
        let truecolor = wants_truecolor && colorterm_is_truecolor(&StdEnvironment);
        let prefix = prefix(self.style, self.bgcolor, self.fgcolor, truecolor);
        write_escaped(f, prefix.as_str(), &self.input)
    }
}

fn write_escaped(f: &mut fmt::Formatter<'_>, prefix: &str, input: &str) -> fmt::Result {
    f.write_str(prefix)?;
    let padded = f.width().is_some() || f.precision().is_some();
    match (reset_end(input), padded) {
        (None, false) => f.write_str(input)?,
        (None, true) => f.pad(input)?,
        (Some(_), false) => rearmed(input, prefix, |piece| f.write_str(piece))?,
        (Some(_), true) => {
            let mut body = String::with_capacity(input.len() * 2);
            rearmed(input, prefix, |piece| {
                body.push_str(piece);
                Ok::<(), fmt::Error>(())
            })?;
            f.pad(&body)?;
        }
    }
    f.write_str(RESET)
}
