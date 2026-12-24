//! Proptest strategies for the model.

use proptest::prelude::*;

use super::model::{Col, Op, Recipe, METHODS};

pub fn col() -> impl Strategy<Value = Col> {
    prop_oneof![
        (0u8..16).prop_map(Col::Basic),
        any::<u8>().prop_map(Col::Ansi),
        any::<(u8, u8, u8)>().prop_map(|(r, g, b)| Col::True(r, g, b)),
    ]
}

pub fn op() -> impl Strategy<Value = Op> {
    let names = prop_oneof![
        Just("red".to_owned()),
        Just("Bright Blue".to_owned()),
        Just("#0057B7".to_owned()),
        Just("#fd0".to_owned()),
        Just("zorglub".to_owned()),
        Just("purple".to_owned()),
    ];
    let rgb = any::<(u8, u8, u8)>();
    prop_oneof![
        6 => (0..METHODS).prop_map(Op::Method),
        1 => col().prop_map(Op::Color),
        1 => col().prop_map(Op::OnColor),
        1 => names.clone().prop_map(Op::ColorName),
        1 => names.prop_map(Op::OnColorName),
        1 => rgb.prop_map(|(r, g, b)| Op::Truecolor(r, g, b)),
        1 => rgb.prop_map(|(r, g, b)| Op::OnTruecolor(r, g, b)),
        1 => rgb.prop_map(|(r, g, b)| Op::Custom(r, g, b)),
        1 => rgb.prop_map(|(r, g, b)| Op::OnCustom(r, g, b)),
        1 => any::<u8>().prop_map(Op::Ansi),
        1 => any::<u8>().prop_map(Op::OnAnsi),
        1 => Just(Op::ClearFg),
        1 => Just(Op::ClearBg),
        1 => Just(Op::ClearStyle),
        1 => any::<u8>().prop_map(Op::SetStyle),
        1 => proptest::option::of(col()).prop_map(Op::SetFg),
    ]
}

pub fn text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        3 => "[a-z ]{1,4}",
        2 => Just("\x1b[0m".to_owned()),
        1 => prop_oneof![Just("\x1b["), Just("\x1b"), Just("m"), Just("\x1b[m"), Just("\x1b[31m")]
            .prop_map(str::to_owned),
        2 => "[é日🦀\n\t\0]{1,2}",
        1 => "\\PC{1,3}",
    ];
    proptest::collection::vec(piece, 0..8).prop_map(|p| p.concat())
}

pub fn recipe() -> impl Strategy<Value = Recipe> {
    (text(), any::<bool>(), proptest::collection::vec(op(), 0..8)).prop_map(
        |(text, from_str, ops)| Recipe {
            text,
            from_str,
            ops,
        },
    )
}
