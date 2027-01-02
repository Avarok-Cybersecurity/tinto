//! Any text, coloured by any sequence of calls and written with any width and precision, gives the
//! bytes that the colored crate gives; without colour, the text comes out as a plain `str` does.
#![no_main]
use arbitrary::{Arbitrary, Result, Unstructured};
use libfuzzer_sys::fuzz_target;

#[path = "../cuts.rs"]
mod cuts;
#[path = "../../tests/differential/model.rs"]
mod model;
use model::{Col, Op, Recipe, METHODS};

fn colour(u: &mut Unstructured) -> Result<Col> {
    Ok(match u.int_in_range(0..=2)? {
        0 => Col::Basic(u.int_in_range(0..=15)?),
        1 => Col::Ansi(u8::arbitrary(u)?),
        _ => Col::True(u8::arbitrary(u)?, u8::arbitrary(u)?, u8::arbitrary(u)?),
    })
}

fn name(u: &mut Unstructured) -> Result<String> {
    Ok(Some(<&str>::arbitrary(u)?)
        .filter(|name| !cuts::inside_a_letter(name))
        .unwrap_or("red")
        .into())
}

fn op(u: &mut Unstructured) -> Result<Op> {
    let kind = u.int_in_range(0..=15)?;
    let (r, g, b) = Arbitrary::arbitrary(u)?;
    Ok(match kind {
        0 => Op::Color(colour(u)?),
        1 => Op::OnColor(colour(u)?),
        2 => Op::ColorName(name(u)?),
        3 => Op::OnColorName(name(u)?),
        4 => Op::Truecolor(r, g, b),
        5 => Op::OnTruecolor(r, g, b),
        6 => Op::Custom(r, g, b),
        7 => Op::OnCustom(r, g, b),
        8 => Op::Ansi(r),
        9 => Op::OnAnsi(r),
        10 => Op::ClearFg,
        11 => Op::ClearBg,
        12 => Op::ClearStyle,
        13 => Op::SetStyle(r),
        14 => Op::SetFg(u.ratio(1, 2)?.then(|| colour(u)).transpose()?),
        _ => Op::Method(r % METHODS),
    })
}

#[derive(Debug)]
struct Case {
    recipe: Recipe,
    width: usize,
    precision: usize,
    colour: bool,
    truecolor: bool,
}

impl<'a> Arbitrary<'a> for Case {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self> {
        let [colour, truecolor, from_str] = Arbitrary::arbitrary(u)?;
        let (width, precision) = (u.int_in_range(0..=40)?, u.int_in_range(0..=40)?);
        let count = u.int_in_range(0..=6)?;
        let ops = (0..count).map(|_| op(u)).collect::<Result<_>>()?;
        let text = String::from_utf8_lossy(u.bytes(u.len())?).into_owned();
        Ok(Case {
            recipe: Recipe {
                text,
                from_str,
                ops,
            },
            width,
            precision,
            colour,
            truecolor,
        })
    }
}

/// The value written in several ways, one after the other.
macro_rules! written {
    ($v:expr, $w:expr, $p:expr) => {
        format!(
            "{0}|{0:w$}|{0:.p$}|{0:*<w$.p$}|{0:日>w$}|{0:-^w$.p$}|{0:05}|{0:#}|{0:?}",
            $v,
            w = $w,
            p = $p
        )
    };
}

fuzz_target!(|case: Case| {
    let Case {
        recipe,
        width,
        precision,
        colour,
        truecolor,
    } = case;
    std::env::set_var("COLORTERM", if truecolor { "truecolor" } else { "ansi" });
    tinto::control::set_override(colour);
    colored::control::set_override(colour);
    let (ours, theirs) = (recipe.tinto(), recipe.colored());
    assert_eq!(
        written!(ours, width, precision),
        written!(theirs, width, precision)
    );
    assert_eq!(ours.is_plain(), theirs.is_plain());
    if !colour {
        let text: &str = &ours;
        assert_eq!(
            format!("{ours:*^width$.precision$}"),
            format!("{text:*^width$.precision$}")
        );
    }
});
