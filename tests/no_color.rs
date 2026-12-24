//! The `no-color` feature: no escape sequence, ever; everything else unchanged.
#![cfg(feature = "no-color")]

use tinto::control::{self, ShouldColorize, SHOULD_COLORIZE};
use tinto::*;

#[test]
fn display_is_plain_even_when_forced_on() {
    control::set_override(true);
    assert!(SHOULD_COLORIZE.should_colorize());
    let value = "a\x1b[0mb".red().on_blue().bold();
    assert_eq!(format!("{value}"), "a\x1b[0mb");
    assert_eq!(format!("{:>8.4}|", "hello".truecolor(1, 2, 3)), "    hell|");
    assert_eq!(Color::Red.to_fg_str(), "31");
    assert!(!value.is_plain());
    assert!(ShouldColorize::default().should_colorize());
    let boxed: Box<dyn std::error::Error> = "boom".red().into();
    assert_eq!(format!("{boxed} {boxed:?}"), "boom boom");
}
