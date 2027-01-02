//! Colour names and hex colours, which come from configuration files and command lines: any text is
//! read as the colored crate reads it, alone and given to `color` and `on_color`.
#![no_main]
use libfuzzer_sys::fuzz_target;

#[path = "../cuts.rs"]
mod cuts;

fuzz_target!(|text: &str| {
    if cuts::inside_a_letter(text) {
        return;
    }
    let (ours, theirs) = (text.parse::<tinto::Color>(), text.parse::<colored::Color>());
    assert_eq!(format!("{ours:?}"), format!("{theirs:?}"));
    let (ours, theirs) = (tinto::Color::from(text), colored::Color::from(text));
    assert_eq!(format!("{ours:?}"), format!("{theirs:?}"));
    assert_eq!(ours.to_fg_str(), theirs.to_fg_str());
    assert_eq!(ours.to_bg_str(), theirs.to_bg_str());
});
