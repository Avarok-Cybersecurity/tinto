//! The environment boundary: the only place tinto reads environment variables or asks
//! whether standard output is a terminal. The decisions themselves are pure functions.

use std::io::IsTerminal;

/// What tinto needs to know about the process environment.
pub(crate) trait Environment {
    /// The variable's value, or `None` when it is unset or not valid UTF-8.
    fn var(&self, key: &str) -> Option<String>;
    /// Whether standard output is a terminal.
    fn stdout_is_terminal(&self) -> bool;
}

/// The real process environment.
pub(crate) struct StdEnvironment;

impl Environment for StdEnvironment {
    fn var(&self, key: &str) -> Option<String> {
        std::env::var(key).ok()
    }

    fn stdout_is_terminal(&self) -> bool {
        std::io::stdout().is_terminal()
    }
}

/// The colour decision from `CLICOLOR_FORCE`, `NO_COLOR` and `CLICOLOR`, in that precedence.
/// The terminal check runs only when the variables leave the answer open.
pub(crate) fn colorize_decision(
    clicolor_force: Option<&str>,
    no_color: Option<&str>,
    clicolor: Option<&str>,
    stdout_is_terminal: impl FnOnce() -> bool,
) -> bool {
    if clicolor_force.is_some_and(|v| v != "0") {
        return true;
    }
    if no_color.is_some() {
        return false;
    }
    clicolor != Some("0") && stdout_is_terminal()
}

/// [`colorize_decision`] applied to `env`.
pub(crate) fn colorize_from(env: &impl Environment) -> bool {
    colorize_decision(
        env.var("CLICOLOR_FORCE").as_deref(),
        env.var("NO_COLOR").as_deref(),
        env.var("CLICOLOR").as_deref(),
        || env.stdout_is_terminal(),
    )
}

/// Whether a `COLORTERM` value allows 24-bit colour: exactly `truecolor` or `24bit`.
pub(crate) fn truecolor_allowed(colorterm: Option<&str>) -> bool {
    matches!(colorterm, Some("truecolor" | "24bit"))
}

/// [`truecolor_allowed`] applied to `env`.
pub(crate) fn colorterm_is_truecolor(env: &impl Environment) -> bool {
    truecolor_allowed(env.var("COLORTERM").as_deref())
}

#[cfg(test)]
#[path = "env_tests.rs"]
mod tests;
