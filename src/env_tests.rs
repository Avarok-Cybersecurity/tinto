use super::*;
use std::cell::Cell;
use std::collections::HashMap;

/// A fixed environment that records whether the terminal was asked about.
struct FakeEnvironment {
    vars: HashMap<&'static str, &'static str>,
    tty: bool,
    asked_tty: Cell<bool>,
}

impl FakeEnvironment {
    fn new(vars: &[(&'static str, &'static str)], tty: bool) -> Self {
        FakeEnvironment {
            vars: vars.iter().copied().collect(),
            tty,
            asked_tty: Cell::new(false),
        }
    }
}

impl Environment for FakeEnvironment {
    fn var(&self, key: &str) -> Option<String> {
        self.vars.get(key).map(|v| (*v).to_owned())
    }

    fn stdout_is_terminal(&self) -> bool {
        self.asked_tty.set(true);
        self.tty
    }
}

fn decide(vars: &[(&'static str, &'static str)], tty: bool) -> bool {
    colorize_from(&FakeEnvironment::new(vars, tty))
}

#[test]
fn nothing_set_follows_the_terminal() {
    assert!(!decide(&[], false));
    assert!(decide(&[], true));
    assert!(decide(&[("CLICOLOR", ""), ("CLICOLOR_FORCE", "0")], true));
}

#[test]
fn clicolor_force_wins_unless_zero() {
    for v in ["", "1", "yes", "false", "00", " 0"] {
        assert!(
            decide(
                &[("CLICOLOR_FORCE", v), ("NO_COLOR", "1"), ("CLICOLOR", "0")],
                false
            ),
            "{v:?}"
        );
    }
    assert!(!decide(&[("CLICOLOR_FORCE", "0"), ("NO_COLOR", "")], true));
}

#[test]
fn any_no_color_turns_colour_off() {
    for v in ["", "0", "1"] {
        assert!(!decide(&[("NO_COLOR", v)], true), "{v:?}");
    }
}

#[test]
fn clicolor_zero_turns_colour_off_and_nothing_else_does() {
    assert!(!decide(&[("CLICOLOR", "0")], true));
    for v in ["", "1", "00", " 0", "false"] {
        assert!(decide(&[("CLICOLOR", v)], true), "{v:?}");
    }
}

#[test]
fn the_terminal_is_asked_only_when_the_variables_leave_it_open() {
    let env = FakeEnvironment::new(&[("NO_COLOR", "1")], true);
    assert!(!colorize_from(&env));
    assert!(!env.asked_tty.get());
}

#[test]
fn truecolor_needs_an_exact_value() {
    assert!(truecolor_allowed(Some("truecolor")));
    assert!(truecolor_allowed(Some("24bit")));
    for v in [
        "TRUECOLOR",
        "24BIT",
        "TrueColor",
        " truecolor",
        "truecolor ",
        "",
        "1",
    ] {
        assert!(!truecolor_allowed(Some(v)), "{v:?}");
    }
    assert!(!truecolor_allowed(None));
    assert!(colorterm_is_truecolor(&FakeEnvironment::new(
        &[("COLORTERM", "24bit")],
        false
    )));
    assert!(!colorterm_is_truecolor(&FakeEnvironment::new(&[], false)));
}
