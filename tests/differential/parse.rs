//! Colour parsing against the oracle, including the inputs that make it panic.

use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::str::FromStr;
use std::sync::Once;

use proptest::prelude::*;

thread_local! {
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

/// Silences the panic message of an expected panic on this thread, and nothing else.
fn quietly<T>(f: impl FnOnce() -> T) -> std::thread::Result<T> {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let default = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !QUIET.with(Cell::get) {
                default(info);
            }
        }));
    });
    QUIET.with(|q| q.set(true));
    let result = catch_unwind(AssertUnwindSafe(f));
    QUIET.with(|q| q.set(false));
    result
}

/// Ok(Debug of the colour), Err(()), or "panic", as one comparable string.
fn outcome<C: std::fmt::Debug>(f: impl FnOnce() -> C) -> String {
    match quietly(f) {
        Ok(value) => format!("{value:?}"),
        Err(_) => "panic".to_owned(),
    }
}

fn colour_text() -> impl Strategy<Value = String> {
    // Ⱥ, İ, ẞ, Ω (ohm) and K (kelvin) change byte length when lower-cased.
    let hexish = "[0-9a-fA-F+\\-gé€😀 #ȺİẞΩK]{0,7}".prop_map(|s| format!("#{s}"));
    let name = prop_oneof![
        Just("black"),
        Just("red"),
        Just("purple"),
        Just("bright red"),
        Just("bright purple"),
        Just("bright  blue"),
        Just("grey"),
        Just("white"),
        Just("bright magenta"),
    ];
    let cased = (name, any::<u64>()).prop_map(|(n, mask)| {
        n.chars()
            .enumerate()
            .map(|(i, c)| {
                if mask >> (i % 64) & 1 == 1 {
                    c.to_ascii_uppercase()
                } else {
                    c
                }
            })
            .collect::<String>()
    });
    let decorated = (
        cased.clone(),
        prop_oneof![Just(""), Just(" "), Just("\n"), Just("\u{212A}"), Just("_")],
    )
        .prop_map(|(n, d)| format!("{n}{d}"));
    prop_oneof![
        3 => hexish,
        2 => cased,
        1 => decorated,
        1 => "\\PC{0,8}",
        1 => "[bBlLaAcCkK\u{212A}\u{130}]{4,6}",
    ]
}

proptest! {
    #[test]
    fn parsing_matches(text in colour_text()) {
        let _serial = crate::serial();
        prop_assert_eq!(
            outcome(|| tinto::Color::from_str(&text)),
            outcome(|| colored::Color::from_str(&text)),
            "from_str({:?})", text
        );
        prop_assert_eq!(
            outcome(|| tinto::Color::from(text.as_str())),
            outcome(|| colored::Color::from(text.as_str()))
        );
        prop_assert_eq!(
            outcome(|| tinto::Color::from(text.clone())),
            outcome(|| colored::Color::from(text.clone()))
        );
    }
}
