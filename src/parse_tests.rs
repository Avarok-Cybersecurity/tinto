use super::*;

fn tc(r: u8, g: u8, b: u8) -> Result<Color, ()> {
    Ok(Color::TrueColor { r, g, b })
}

#[test]
fn names_are_case_insensitive() {
    assert_eq!(parse_color("red"), Ok(Color::Red));
    assert_eq!(parse_color("bRiGhT bLuE"), Ok(Color::BrightBlue));
    assert_eq!(parse_color("Purple"), Ok(Color::Magenta));
    assert_eq!(parse_color("blac\u{212A}"), Ok(Color::Black));
}

#[test]
fn names_that_are_rejected() {
    for bad in [
        "grey",
        "bright purple",
        "bright_red",
        "bright  red",
        " red",
        "red\n",
        "",
        "0",
        "normal",
    ] {
        assert_eq!(parse_color(bad), Err(()), "{bad:?}");
    }
    assert_eq!(parse_color("r\u{e9}d"), Err(()));
}

#[test]
fn hex_forms() {
    assert_eq!(parse_color("#0057B7"), tc(0, 87, 183));
    assert_eq!(parse_color("#fd0"), tc(255, 221, 0));
    assert_eq!(parse_color("#+1+2+3"), tc(1, 2, 3));
    for bad in [
        "#", "#12", "#1234", "#12345", "#1234567", "#gggggg", "#+12", "#-1-2-3", "##fd0", "#fd0 ",
    ] {
        assert_eq!(parse_color(bad), Err(()), "{bad:?}");
    }
}

#[test]
fn hex_cut_inside_a_character_panics() {
    for bad in [
        "#\u{e9}a",
        "#a\u{e9}",
        "#\u{20ac}",
        "#\u{1f600}ab",
        "#a\u{1f600}b",
        "#ab\u{1f600}",
    ] {
        assert!(
            std::panic::catch_unwind(|| parse_color(bad)).is_err(),
            "{bad:?}"
        );
    }
    for fine in [
        "#ab\u{e9}cd",
        "#\u{e9}abcd",
        "#abcd\u{e9}",
        "#\u{e9}\u{e9}",
        "#a\u{20ac}",
    ] {
        assert_eq!(parse_color(fine), Err(()), "{fine:?}");
    }
}

#[test]
fn hex_is_cut_after_lower_casing() {
    // U+023A is 2 bytes and lower-cases to U+2C65, 3 bytes: the 6-byte input becomes 7.
    assert!(std::panic::catch_unwind(|| parse_color("#\u{23a}  0")).is_err());
    assert_eq!(parse_color("#\u{23a}0"), Err(()));
}
