//! The `Colorize` trait: colour and style methods on `&str` and `ColoredString`.

use crate::{Color, ColoredString, CustomColor, Styles};

/// Colour and style methods. Each returns a [`ColoredString`]; on a `ColoredString` it
/// changes only the attribute named and keeps the rest.
#[allow(missing_docs)]
pub trait Colorize: Sized {
    fn black(self) -> ColoredString {
        self.color(Color::Black)
    }
    fn red(self) -> ColoredString {
        self.color(Color::Red)
    }
    fn green(self) -> ColoredString {
        self.color(Color::Green)
    }
    fn yellow(self) -> ColoredString {
        self.color(Color::Yellow)
    }
    fn blue(self) -> ColoredString {
        self.color(Color::Blue)
    }
    fn magenta(self) -> ColoredString {
        self.color(Color::Magenta)
    }
    fn purple(self) -> ColoredString {
        self.color(Color::Magenta)
    }
    fn cyan(self) -> ColoredString {
        self.color(Color::Cyan)
    }
    fn white(self) -> ColoredString {
        self.color(Color::White)
    }
    fn bright_black(self) -> ColoredString {
        self.color(Color::BrightBlack)
    }
    fn bright_red(self) -> ColoredString {
        self.color(Color::BrightRed)
    }
    fn bright_green(self) -> ColoredString {
        self.color(Color::BrightGreen)
    }
    fn bright_yellow(self) -> ColoredString {
        self.color(Color::BrightYellow)
    }
    fn bright_blue(self) -> ColoredString {
        self.color(Color::BrightBlue)
    }
    fn bright_magenta(self) -> ColoredString {
        self.color(Color::BrightMagenta)
    }
    fn bright_purple(self) -> ColoredString {
        self.color(Color::BrightMagenta)
    }
    fn bright_cyan(self) -> ColoredString {
        self.color(Color::BrightCyan)
    }
    fn bright_white(self) -> ColoredString {
        self.color(Color::BrightWhite)
    }
    fn truecolor(self, r: u8, g: u8, b: u8) -> ColoredString {
        self.color(Color::TrueColor { r, g, b })
    }
    fn custom_color<C: Into<CustomColor>>(self, color: C) -> ColoredString {
        let CustomColor { r, g, b } = color.into();
        self.truecolor(r, g, b)
    }
    fn ansi_color<T: Into<u8>>(self, color: T) -> ColoredString {
        self.color(Color::AnsiColor(color.into()))
    }
    fn color<C: Into<Color>>(self, color: C) -> ColoredString;
    fn on_black(self) -> ColoredString {
        self.on_color(Color::Black)
    }
    fn on_red(self) -> ColoredString {
        self.on_color(Color::Red)
    }
    fn on_green(self) -> ColoredString {
        self.on_color(Color::Green)
    }
    fn on_yellow(self) -> ColoredString {
        self.on_color(Color::Yellow)
    }
    fn on_blue(self) -> ColoredString {
        self.on_color(Color::Blue)
    }
    fn on_magenta(self) -> ColoredString {
        self.on_color(Color::Magenta)
    }
    fn on_purple(self) -> ColoredString {
        self.on_color(Color::Magenta)
    }
    fn on_cyan(self) -> ColoredString {
        self.on_color(Color::Cyan)
    }
    fn on_white(self) -> ColoredString {
        self.on_color(Color::White)
    }
    fn on_bright_black(self) -> ColoredString {
        self.on_color(Color::BrightBlack)
    }
    fn on_bright_red(self) -> ColoredString {
        self.on_color(Color::BrightRed)
    }
    fn on_bright_green(self) -> ColoredString {
        self.on_color(Color::BrightGreen)
    }
    fn on_bright_yellow(self) -> ColoredString {
        self.on_color(Color::BrightYellow)
    }
    fn on_bright_blue(self) -> ColoredString {
        self.on_color(Color::BrightBlue)
    }
    fn on_bright_magenta(self) -> ColoredString {
        self.on_color(Color::BrightMagenta)
    }
    fn on_bright_purple(self) -> ColoredString {
        self.on_color(Color::BrightMagenta)
    }
    fn on_bright_cyan(self) -> ColoredString {
        self.on_color(Color::BrightCyan)
    }
    fn on_bright_white(self) -> ColoredString {
        self.on_color(Color::BrightWhite)
    }
    fn on_truecolor(self, r: u8, g: u8, b: u8) -> ColoredString {
        self.on_color(Color::TrueColor { r, g, b })
    }
    fn on_custom_color<C: Into<CustomColor>>(self, color: C) -> ColoredString {
        let CustomColor { r, g, b } = color.into();
        self.on_truecolor(r, g, b)
    }
    fn on_ansi_color<T: Into<u8>>(self, color: T) -> ColoredString {
        self.on_color(Color::AnsiColor(color.into()))
    }
    fn on_color<C: Into<Color>>(self, color: C) -> ColoredString;
    fn clear(self) -> ColoredString;
    fn normal(self) -> ColoredString;
    fn bold(self) -> ColoredString;
    fn dimmed(self) -> ColoredString;
    fn italic(self) -> ColoredString;
    fn underline(self) -> ColoredString;
    fn blink(self) -> ColoredString;
    #[deprecated(since = "1.5.2", note = "Users should use reversed instead")]
    fn reverse(self) -> ColoredString;
    fn reversed(self) -> ColoredString;
    fn hidden(self) -> ColoredString;
    fn strikethrough(self) -> ColoredString;
}

impl Colorize for ColoredString {
    fn color<S: Into<Color>>(mut self, color: S) -> ColoredString {
        self.fgcolor = Some(color.into());
        self
    }
    fn on_color<S: Into<Color>>(mut self, color: S) -> ColoredString {
        self.bgcolor = Some(color.into());
        self
    }
    fn clear(self) -> ColoredString {
        ColoredString {
            input: self.input,
            ..ColoredString::default()
        }
    }
    fn normal(self) -> ColoredString {
        self.clear()
    }
    fn bold(mut self) -> ColoredString {
        self.style.add(Styles::Bold);
        self
    }
    fn dimmed(mut self) -> ColoredString {
        self.style.add(Styles::Dimmed);
        self
    }
    fn italic(mut self) -> ColoredString {
        self.style.add(Styles::Italic);
        self
    }
    fn underline(mut self) -> ColoredString {
        self.style.add(Styles::Underline);
        self
    }
    fn blink(mut self) -> ColoredString {
        self.style.add(Styles::Blink);
        self
    }
    fn reverse(mut self) -> ColoredString {
        self.style.add(Styles::Reversed);
        self
    }
    fn reversed(mut self) -> ColoredString {
        self.style.add(Styles::Reversed);
        self
    }
    fn hidden(mut self) -> ColoredString {
        self.style.add(Styles::Hidden);
        self
    }
    fn strikethrough(mut self) -> ColoredString {
        self.style.add(Styles::Strikethrough);
        self
    }
}

impl Colorize for &str {
    fn color<S: Into<Color>>(self, color: S) -> ColoredString {
        ColoredString::from(self).color(color)
    }
    fn on_color<S: Into<Color>>(self, color: S) -> ColoredString {
        ColoredString::from(self).on_color(color)
    }
    fn clear(self) -> ColoredString {
        ColoredString::from(self).clear()
    }
    fn normal(self) -> ColoredString {
        ColoredString::from(self).normal()
    }
    fn bold(self) -> ColoredString {
        ColoredString::from(self).bold()
    }
    fn dimmed(self) -> ColoredString {
        ColoredString::from(self).dimmed()
    }
    fn italic(self) -> ColoredString {
        ColoredString::from(self).italic()
    }
    fn underline(self) -> ColoredString {
        ColoredString::from(self).underline()
    }
    fn blink(self) -> ColoredString {
        ColoredString::from(self).blink()
    }
    fn reverse(self) -> ColoredString {
        ColoredString::from(self).reversed()
    }
    fn reversed(self) -> ColoredString {
        ColoredString::from(self).reversed()
    }
    fn hidden(self) -> ColoredString {
        ColoredString::from(self).hidden()
    }
    fn strikethrough(self) -> ColoredString {
        ColoredString::from(self).strikethrough()
    }
}
