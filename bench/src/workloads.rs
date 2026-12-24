//! The workloads, each written once per contender as a closure that clears a reused `String`
//! and writes into it. Values marked "built" are built once, outside the timed loop.

use std::fmt::Write;

pub const WORKLOADS: [&str; 6] = [
    "format_built",
    "build_format",
    "log_line",
    "long_4k",
    "width_pad",
    "truecolor",
];

pub const LOG_TIME: &str = "2026-12-24T10:15:42.123Z";
pub const LOG_TARGET: &str = "server::http";
pub const LOG_MESSAGE: &str = "GET /api/v1/items 200 in 3.2 ms";

/// About 4 KiB of ordinary text with no escape sequence in it.
pub fn long_text() -> String {
    let line = "The quick brown fox jumps over the lazy dog; pack my box with five dozen jugs.\n";
    line.repeat(4096 / line.len() + 1)[..4096].to_owned()
}

macro_rules! colored_like {
    ($name:ident, $k:ident) => {
        /// Runs `$k`'s closure for `workload` through `run`.
        pub fn $name<R>(workload: &str, run: impl Runner<R>) -> Option<R> {
            use $k::Colorize;
            let built = "hello".red().bold().on_blue();
            let long = long_text().as_str().green();
            let narrow = "hello".red();
            let truecolor = "hello".truecolor(255, 128, 0);
            Some(match workload {
                "format_built" => run.run(move |b: &mut String| write!(b, "{built}").unwrap()),
                "build_format" => run
                    .run(|b: &mut String| write!(b, "{}", "hello".red().bold().on_blue()).unwrap()),
                "log_line" => run.run(|b: &mut String| {
                    write!(
                        b,
                        "{} {:>5} {}: {}",
                        LOG_TIME.dimmed(),
                        "INFO".green().bold(),
                        LOG_TARGET.cyan(),
                        LOG_MESSAGE
                    )
                    .unwrap()
                }),
                "long_4k" => run.run(move |b: &mut String| write!(b, "{long}").unwrap()),
                "width_pad" => run.run(move |b: &mut String| write!(b, "{narrow:>20}").unwrap()),
                "truecolor" => run.run(move |b: &mut String| write!(b, "{truecolor}").unwrap()),
                _ => return None,
            })
        }
    };
}

/// Receives a workload's closure; generic so every closure is measured monomorphised.
pub trait Runner<R> {
    fn run<F: Fn(&mut String) + Sync>(self, op: F) -> R;
}

colored_like!(tinto, tinto);
colored_like!(colored, colored);

/// owo-colors: the same escape codes through one `Style` (its zero-cost form), with no
/// run-time colour decision and no re-arming of embedded resets.
pub fn owo<R>(workload: &str, run: impl Runner<R>) -> Option<R> {
    use owo_colors::{OwoColorize, Style};
    let style = Style::new().red().bold().on_blue();
    let long = long_text();
    Some(match workload {
        "format_built" => {
            let built = "hello".style(style);
            run.run(move |b: &mut String| write!(b, "{built}").unwrap())
        }
        "build_format" => {
            run.run(move |b: &mut String| write!(b, "{}", "hello".style(style)).unwrap())
        }
        "log_line" => run.run(|b: &mut String| {
            write!(
                b,
                "{} {:>5} {}: {}",
                LOG_TIME.dimmed(),
                "INFO".style(Style::new().green().bold()),
                LOG_TARGET.cyan(),
                LOG_MESSAGE
            )
            .unwrap()
        }),
        "long_4k" => run.run(move |b: &mut String| write!(b, "{}", long.as_str().green()).unwrap()),
        "width_pad" => run.run(|b: &mut String| write!(b, "{:>20}", "hello".red()).unwrap()),
        "truecolor" => {
            run.run(|b: &mut String| write!(b, "{}", "hello".truecolor(255, 128, 0)).unwrap())
        }
        _ => return None,
    })
}
