//! Contract tests the golden corpus cannot express: auto traits, threads, the boxed error.
#![allow(deprecated)]

use std::error::Error;
use std::panic::{RefUnwindSafe, UnwindSafe};

use tinto::control::ShouldColorize;
use tinto::*;

fn auto_traits<T: Send + Sync + Unpin + UnwindSafe + RefUnwindSafe>() {}

#[test]
fn every_public_type_has_the_auto_traits() {
    auto_traits::<ColoredString>();
    auto_traits::<Color>();
    auto_traits::<Style>();
    auto_traits::<Styles>();
    auto_traits::<CustomColor>();
    auto_traits::<ShouldColorize>();
}

#[test]
fn an_override_set_on_one_thread_is_seen_on_another() {
    let shared = ShouldColorize::default();
    std::thread::scope(|s| {
        s.spawn(|| shared.set_override(false));
    });
    assert!(!shared.should_colorize());
    std::thread::scope(|s| {
        s.spawn(|| shared.unset_override());
    });
    assert!(shared.should_colorize());
}

#[test]
fn the_boxed_error_has_no_source() {
    let boxed: Box<dyn Error> = "boom".red().into();
    assert!(boxed.source().is_none());
}

#[test]
fn deref_reaches_the_text_and_keeps_the_colours() {
    let mut value = "abc".red().on_blue();
    assert_eq!(value.len(), 3);
    value.make_ascii_uppercase();
    assert_eq!(value.input, "ABC");
    assert_eq!(value.fgcolor(), Some(Color::Red));
    assert_eq!(value.bgcolor(), Some(Color::Blue));
    assert_eq!(value.style(), Style::default());
}

#[test]
fn every_colorize_method_on_str_matches_the_same_on_colored_string() {
    let plain = || ColoredString::from("t");
    assert_eq!("t".bright_purple(), plain().bright_purple());
    assert_eq!("t".on_bright_purple(), plain().on_bright_purple());
    assert_eq!("t".custom_color((1, 2, 3)), plain().truecolor(1, 2, 3));
    assert_eq!(
        "t".on_custom_color((1, 2, 3)),
        plain().on_truecolor(1, 2, 3)
    );
    assert_eq!("t".ansi_color(true), plain().color(Color::AnsiColor(1)));
    assert_eq!("t".reverse(), plain().reversed());
    assert_eq!(String::from("t").normal(), plain());
}
