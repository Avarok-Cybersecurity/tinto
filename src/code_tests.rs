use super::*;

fn fg(color: Color, truecolor: bool) -> String {
    let mut sgr = Sgr::new();
    sgr.push_color(color, Layer::Fg, truecolor);
    sgr.as_str().to_owned()
}

fn bg(color: Color, truecolor: bool) -> String {
    let mut sgr = Sgr::new();
    sgr.push_color(color, Layer::Bg, truecolor);
    sgr.as_str().to_owned()
}

#[test]
fn decimal_writer_covers_every_u8() {
    for n in 0..=255u8 {
        let mut sgr = Sgr::new();
        sgr.push_u8(n);
        assert_eq!(sgr.as_str(), n.to_string());
    }
}

#[test]
fn basic_codes() {
    assert_eq!(fg(Color::Black, true), "30");
    assert_eq!(fg(Color::White, false), "37");
    assert_eq!(fg(Color::BrightBlack, true), "90");
    assert_eq!(bg(Color::BrightWhite, true), "107");
    assert_eq!(bg(Color::Red, false), "41");
}

#[test]
fn extended_codes() {
    assert_eq!(fg(Color::AnsiColor(7), false), "38;5;7");
    assert_eq!(bg(Color::AnsiColor(255), true), "48;5;255");
    assert_eq!(
        fg(
            Color::TrueColor {
                r: 0,
                g: 87,
                b: 183
            },
            true
        ),
        "38;2;0;87;183"
    );
    assert_eq!(
        bg(
            Color::TrueColor {
                r: 255,
                g: 255,
                b: 255
            },
            true
        ),
        "48;2;255;255;255"
    );
}

#[test]
fn truecolor_falls_back_to_the_nearest_basic_colour() {
    assert_eq!(fg(Color::TrueColor { r: 1, g: 2, b: 3 }, false), "30");
    assert_eq!(bg(Color::TrueColor { r: 1, g: 2, b: 3 }, false), "40");
    assert_eq!(fg(Color::TrueColor { r: 250, g: 1, b: 1 }, false), "91");
}

#[test]
fn every_palette_entry_is_its_own_nearest() {
    for (i, entry) in BASIC.iter().enumerate() {
        let [r, g, b] = entry.rgb;
        assert_eq!(nearest(r, g, b), i);
    }
}

#[test]
fn ties_go_to_the_earlier_colour() {
    // (0,0,119): 119^2 from Black and from Blue (238 - 119 = 119).
    assert_eq!(nearest(0, 0, 119), 0);
    assert_eq!(nearest(0, 0, 120), 4);
}

#[test]
fn nearest_matches_a_brute_force_search() {
    for r in (0..=255u8).step_by(15) {
        for g in (0..=255u8).step_by(17) {
            for b in (0..=255u8).step_by(51) {
                let distance = |rgb: [u8; 3]| -> i64 {
                    let d = |p: u8, t: u8| (i64::from(p) - i64::from(t)).pow(2);
                    d(rgb[0], r) + d(rgb[1], g) + d(rgb[2], b)
                };
                let best = (0..16)
                    .min_by_key(|&i| (distance(BASIC[i].rgb), i))
                    .unwrap();
                assert_eq!(nearest(r, g, b), best, "({r},{g},{b})");
            }
        }
    }
}
