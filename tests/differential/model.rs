//! A crate-neutral description of a coloured value and how to build it in tinto and in
//! colored 3.1.1, the black-box oracle.
#![allow(deprecated)]

/// A colour, built the same way in both crates.
#[derive(Debug, Clone, Copy)]
pub enum Col {
    Basic(u8),
    Ansi(u8),
    True(u8, u8, u8),
}

macro_rules! basic_colours {
    ($krate:ident, $i:expr) => {{
        use $krate::Color::*;
        [
            Black,
            Red,
            Green,
            Yellow,
            Blue,
            Magenta,
            Cyan,
            White,
            BrightBlack,
            BrightRed,
            BrightGreen,
            BrightYellow,
            BrightBlue,
            BrightMagenta,
            BrightCyan,
            BrightWhite,
        ][usize::from($i)]
    }};
}

impl Col {
    pub fn tinto(self) -> tinto::Color {
        match self {
            Col::Basic(i) => basic_colours!(tinto, i),
            Col::Ansi(n) => tinto::Color::AnsiColor(n),
            Col::True(r, g, b) => tinto::Color::TrueColor { r, g, b },
        }
    }

    pub fn colored(self) -> colored::Color {
        match self {
            Col::Basic(i) => basic_colours!(colored, i),
            Col::Ansi(n) => colored::Color::AnsiColor(n),
            Col::True(r, g, b) => colored::Color::TrueColor { r, g, b },
        }
    }
}

/// One method call (or field assignment) on a value.
#[derive(Debug, Clone)]
pub enum Op {
    Method(u8),
    Color(Col),
    OnColor(Col),
    ColorName(String),
    OnColorName(String),
    Truecolor(u8, u8, u8),
    OnTruecolor(u8, u8, u8),
    Custom(u8, u8, u8),
    OnCustom(u8, u8, u8),
    Ansi(u8),
    OnAnsi(u8),
    ClearFg,
    ClearBg,
    ClearStyle,
    SetStyle(u8),
    SetFg(Option<Col>),
}

/// The argument-free Colorize methods, by index, for one crate.
macro_rules! method {
    ($v:expr, $i:expr) => {
        match $i {
            0 => $v.black(),
            1 => $v.red(),
            2 => $v.green(),
            3 => $v.yellow(),
            4 => $v.blue(),
            5 => $v.magenta(),
            6 => $v.purple(),
            7 => $v.cyan(),
            8 => $v.white(),
            9 => $v.bright_black(),
            10 => $v.bright_red(),
            11 => $v.bright_green(),
            12 => $v.bright_yellow(),
            13 => $v.bright_blue(),
            14 => $v.bright_magenta(),
            15 => $v.bright_purple(),
            16 => $v.bright_cyan(),
            17 => $v.bright_white(),
            18 => $v.on_black(),
            19 => $v.on_red(),
            20 => $v.on_green(),
            21 => $v.on_yellow(),
            22 => $v.on_blue(),
            23 => $v.on_magenta(),
            24 => $v.on_purple(),
            25 => $v.on_cyan(),
            26 => $v.on_white(),
            27 => $v.on_bright_black(),
            28 => $v.on_bright_red(),
            29 => $v.on_bright_green(),
            30 => $v.on_bright_yellow(),
            31 => $v.on_bright_blue(),
            32 => $v.on_bright_magenta(),
            33 => $v.on_bright_purple(),
            34 => $v.on_bright_cyan(),
            35 => $v.on_bright_white(),
            36 => $v.clear(),
            37 => $v.normal(),
            38 => $v.bold(),
            39 => $v.dimmed(),
            40 => $v.italic(),
            41 => $v.underline(),
            42 => $v.blink(),
            43 => $v.reverse(),
            44 => $v.reversed(),
            45 => $v.hidden(),
            46 => $v.strikethrough(),
            _ => unreachable!(),
        }
    };
}
pub const METHODS: u8 = 47;

/// Applies `op` in one crate. `$k` is the crate, `$v` a ColoredString of it.
macro_rules! apply {
    ($k:ident, $conv:ident, $v:expr, $op:expr) => {{
        let mut v = $v;
        match $op.clone() {
            Op::Method(i) => method!(v, i),
            Op::Color(c) => v.color(c.$conv()),
            Op::OnColor(c) => v.on_color(c.$conv()),
            Op::ColorName(s) => v.color(s.as_str()),
            Op::OnColorName(s) => v.on_color(s),
            Op::Truecolor(r, g, b) => v.truecolor(r, g, b),
            Op::OnTruecolor(r, g, b) => v.on_truecolor(r, g, b),
            Op::Custom(r, g, b) => v.custom_color((r, g, b)),
            Op::OnCustom(r, g, b) => v.on_custom_color($k::CustomColor::new(r, g, b)),
            Op::Ansi(n) => v.ansi_color(n),
            Op::OnAnsi(n) => v.on_ansi_color(n),
            Op::ClearFg => {
                v.clear_fgcolor();
                v
            }
            Op::ClearBg => {
                v.clear_bgcolor();
                v
            }
            Op::ClearStyle => {
                v.clear_style();
                v
            }
            Op::SetStyle(bits) => {
                v.style = style_from_bits!($k, bits);
                v
            }
            Op::SetFg(c) => {
                v.fgcolor = c.map(Col::$conv);
                v
            }
        }
    }};
}

/// A Style with the given Debug bit value, built through the public API.
macro_rules! style_from_bits {
    ($k:ident, $bits:expr) => {{
        use $k::Styles::*;
        let order = [
            Bold,
            Underline,
            Reversed,
            Italic,
            Blink,
            Hidden,
            Dimmed,
            Strikethrough,
        ];
        (0..8)
            .filter(|i| $bits & (1u8 << i) != 0)
            .map(|i| order[i])
            .collect::<$k::Style>()
    }};
}
pub(crate) use style_from_bits;

/// A value: its text, whether it starts from `&str` (else from `String`), and its calls.
#[derive(Debug, Clone)]
pub struct Recipe {
    pub text: String,
    pub from_str: bool,
    pub ops: Vec<Op>,
}

/// Builds a recipe in one crate; a module per crate keeps one `Colorize` trait in scope.
macro_rules! builder {
    ($m:ident, $k:ident) => {
        pub mod $m {
            use super::{Col, Op, Recipe};
            use $k::Colorize as _;

            pub fn build(r: &Recipe) -> $k::ColoredString {
                let mut ops = r.ops.iter();
                let mut v = match (r.from_str, ops.next()) {
                    (true, Some(Op::Method(i))) => method!(r.text.as_str(), *i),
                    (_, first) => {
                        let v = $k::ColoredString::from(r.text.clone());
                        match first {
                            Some(op) => apply!($k, $k, v, op),
                            None => v,
                        }
                    }
                };
                for op in ops {
                    v = apply!($k, $k, v, op);
                }
                v
            }
        }
    };
}
builder!(build_tinto, tinto);
builder!(build_colored, colored);

impl Recipe {
    pub fn tinto(&self) -> tinto::ColoredString {
        build_tinto::build(self)
    }

    pub fn colored(&self) -> colored::ColoredString {
        build_colored::build(self)
    }
}
