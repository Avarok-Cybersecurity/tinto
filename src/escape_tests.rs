use super::*;
use crate::Styles;

fn p(style: Style, bg: Option<Color>, fg: Option<Color>) -> String {
    prefix(style, bg, fg, true).as_str().to_owned()
}

#[test]
fn groups_in_order_with_single_separators() {
    let none = Style::default();
    assert_eq!(p(none, None, Some(Color::Red)), "\x1b[31m");
    assert_eq!(p(none, Some(Color::Blue), None), "\x1b[44m");
    assert_eq!(p(none, Some(Color::Blue), Some(Color::Red)), "\x1b[44;31m");
    assert_eq!(
        p(Style::from(Styles::Bold), None, Some(Color::Red)),
        "\x1b[1;31m"
    );
    assert_eq!(
        p(
            Styles::Bold | Styles::Italic,
            Some(Color::Blue),
            Some(Color::Red)
        ),
        "\x1b[1;3;44;31m"
    );
    assert_eq!(p(Style::from(Styles::Hidden), None, None), "\x1b[8m");
}

#[test]
fn style_codes_follow_the_output_order_not_the_bits() {
    assert_eq!(p(!Style::default(), None, None), "\x1b[1;2;4;7;3;5;8;9m");
    assert_eq!(
        p(Styles::Reversed | Styles::Underline, None, None),
        "\x1b[4;7m"
    );
    for bits in 0..=255u8 {
        let style = Style::from_bits(bits);
        let expected: Vec<&str> = STYLE_ORDER
            .iter()
            .filter(|(s, _)| style.contains(*s))
            .map(|&(_, code)| code)
            .collect();
        let (run, len) = &STYLE_RUNS[usize::from(bits)];
        assert_eq!(
            &run[..usize::from(*len)],
            expected.join(";").as_bytes(),
            "bits {bits}"
        );
    }
}

#[test]
fn the_longest_prefix_fits() {
    let white = Some(Color::TrueColor {
        r: 255,
        g: 255,
        b: 255,
    });
    let longest = p(!Style::default(), white, white);
    assert_eq!(
        longest,
        "\x1b[1;2;4;7;3;5;8;9;48;2;255;255;255;38;2;255;255;255m"
    );
    assert!(longest.len() <= crate::code::SGR_CAPACITY);
}

#[test]
fn only_the_exact_reset_is_found() {
    assert_eq!(reset_end("abc"), None);
    assert_eq!(reset_end("a\x1b[0mb"), Some(5));
    assert_eq!(reset_end("\x1b[m\x1b[00m\x1b[39m\x1b"), None);
    assert_eq!(reset_end("\x1b\x1b[0m"), Some(5));
}

fn rearm(input: &str) -> String {
    let mut out = String::new();
    rearmed(input, "<P>", |piece| {
        out.push_str(piece);
        Ok::<(), ()>(())
    })
    .unwrap();
    out
}

#[test]
fn every_reset_is_followed_by_the_prefix() {
    assert_eq!(rearm("plain"), "plain");
    assert_eq!(rearm("a\x1b[0mb"), "a\x1b[0m<P>b");
    assert_eq!(rearm("\x1b[0m\x1b[0m"), "\x1b[0m<P>\x1b[0m<P>");
    assert_eq!(rearm("ab\x1b[0m"), "ab\x1b[0m<P>");
}

#[test]
fn esc_is_found_in_every_position_of_long_text() {
    for len in [0, 1, 31, 32, 33, 64, 100] {
        let mut text = vec![b'x'; len];
        assert_eq!(find_esc(&text), None);
        for at in 0..len {
            text[at] = 0x1b;
            assert_eq!(find_esc(&text), Some(at), "len {len} at {at}");
            text[at] = b'x';
        }
    }
}
