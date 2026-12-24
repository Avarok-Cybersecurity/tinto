//! Differential tests against colored 3.1.1, used as a black-box oracle: random values,
//! method orders, format specs, colour states and COLORTERM values must give the same
//! Display and Debug bytes; colour strings must parse (or panic) the same way.
// The operators are tested on references on purpose.
#![allow(clippy::op_ref)]

#[path = "differential/model.rs"]
mod model;
#[path = "differential/parse.rs"]
mod parse;
#[path = "differential/strategy.rs"]
mod strategy;

use std::sync::{Mutex, MutexGuard, PoisonError};

use model::style_from_bits;
use proptest::prelude::*;
use strategy::{col, recipe};

/// Every test here changes process-wide state: COLORTERM and both crates' overrides.
static SERIAL: Mutex<()> = Mutex::new(());

pub fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(PoisonError::into_inner)
}

const COLORTERMS: [Option<&str>; 4] = [Some("truecolor"), None, Some("24bit"), Some("TRUECOLOR")];

fn environment(colour: bool, colorterm: Option<&str>) {
    match colorterm {
        Some(v) => std::env::set_var("COLORTERM", v),
        None => std::env::remove_var("COLORTERM"),
    }
    tinto::control::set_override(colour);
    // Under tinto's `no-color` feature the expected output is colored's colour-off output.
    colored::control::set_override(colour && !cfg!(feature = "no-color"));
}

/// Formats `$v` with the format spec numbered `$i`, width `$w` and precision `$p`.
macro_rules! spec {
    ($i:expr, $v:expr, $w:expr, $p:expr) => {
        match $i {
            0 => format!("{}", $v),
            1 => format!("{:w$}", $v, w = $w),
            2 => format!("{:.p$}", $v, p = $p),
            3 => format!("{:w$.p$}", $v, w = $w, p = $p),
            4 => format!("{:<w$}", $v, w = $w),
            5 => format!("{:>w$}", $v, w = $w),
            6 => format!("{:^w$}", $v, w = $w),
            7 => format!("{:*<w$.p$}", $v, w = $w, p = $p),
            8 => format!("{:*>w$}", $v, w = $w),
            9 => format!("{:-^w$.p$}", $v, w = $w, p = $p),
            10 => format!("{:日>w$}", $v, w = $w),
            11 => format!("{:日^w$.p$}", $v, w = $w, p = $p),
            12 => format!("{:05}", $v),
            13 => format!("{:+}", $v),
            14 => format!("{:#}", $v),
            15 => format!("{:>w$.p$}|{}", $v, $v, w = $w, p = $p),
            16 => format!("{:?}", $v),
            17 => format!("{:#?}", $v),
            18 => format!("{:>w$?}", $v, w = $w),
            _ => unreachable!(),
        }
    };
}
const SPECS: usize = 19;

proptest! {
    #[test]
    fn display_and_debug_match(
        recipe in recipe(),
        spec in 0..SPECS,
        width in 0usize..24,
        precision in 0usize..16,
        colour in any::<bool>(),
        colorterm in 0..COLORTERMS.len(),
    ) {
        let _serial = serial();
        environment(colour, COLORTERMS[colorterm]);
        let (ours, theirs) = (recipe.tinto(), recipe.colored());
        prop_assert_eq!(spec!(spec, ours, width, precision), spec!(spec, theirs, width, precision));
        prop_assert_eq!(ours.is_plain(), theirs.is_plain());
        prop_assert_eq!(ours.to_string(), theirs.to_string());
        let (ours, theirs): (Box<dyn std::error::Error>, Box<dyn std::error::Error>) =
            (ours.into(), theirs.into());
        prop_assert_eq!(format!("{:>9}|{:?}", ours, ours), format!("{:>9}|{:?}", theirs, theirs));
    }

    #[test]
    fn code_strings_match(colour in col(), colorterm in 0..COLORTERMS.len()) {
        let _serial = serial();
        environment(true, COLORTERMS[colorterm]);
        let (ours, theirs) = (colour.tinto(), colour.colored());
        prop_assert_eq!(ours.to_fg_str(), theirs.to_fg_str());
        prop_assert_eq!(ours.to_bg_str(), theirs.to_bg_str());
        prop_assert_eq!(format!("{ours:?}"), format!("{theirs:?}"));
    }

    #[test]
    fn style_sets_match(a in any::<u8>(), b in any::<u8>(), which in 0u8..9) {
        let (ta, tb) = (style_from_bits!(tinto, a), style_from_bits!(tinto, b));
        let (ca, cb) = (style_from_bits!(colored, a), style_from_bits!(colored, b));
        let ours = format!("{:?} {:?} {:?} {:?} {:?}", ta, ta | tb, ta & tb, ta ^ &tb, !ta);
        let theirs = format!("{:?} {:?} {:?} {:?} {:?}", ca, ca | cb, ca & cb, ca ^ &cb, !ca);
        prop_assert_eq!(ours, theirs);
        let styles = |k: u8| -> (tinto::Styles, colored::Styles) {
            use tinto::Styles as T;
            use colored::Styles as C;
            [(T::Clear, C::Clear), (T::Bold, C::Bold), (T::Dimmed, C::Dimmed),
             (T::Underline, C::Underline), (T::Reversed, C::Reversed), (T::Italic, C::Italic),
             (T::Blink, C::Blink), (T::Hidden, C::Hidden), (T::Strikethrough, C::Strikethrough)]
                [usize::from(k)]
        };
        let (ts, cs) = styles(which);
        prop_assert_eq!(ta.contains(ts), ca.contains(cs));
        let (mut tm, mut cm) = (ta, ca);
        tm.remove(ts);
        cm.remove(cs);
        tm ^= ts;
        cm ^= cs;
        prop_assert_eq!(format!("{tm:?} {:?}", ts | tb), format!("{cm:?} {:?}", cs | cb));
    }
}
