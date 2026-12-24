//! Switching colour output on and off for the whole process.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::LazyLock;

use crate::env::{colorize_from, StdEnvironment};

const NO_OVERRIDE: u8 = 0;
const FORCED_OFF: u8 = 1;
const FORCED_ON: u8 = 2;

/// Whether colour should be written: a decision taken from the environment when the value
/// is built, which an override set at run time can replace.
pub struct ShouldColorize {
    from_env: bool,
    overridden: AtomicU8,
}

/// The process-wide decision that `Display` for [`ColoredString`](crate::ColoredString)
/// consults. Built from the environment the first time it is used.
pub static SHOULD_COLORIZE: LazyLock<ShouldColorize> = LazyLock::new(ShouldColorize::from_env);

impl Default for ShouldColorize {
    /// Colour on and no override, without looking at the environment.
    fn default() -> Self {
        ShouldColorize::with_decision(true)
    }
}

impl ShouldColorize {
    const fn with_decision(from_env: bool) -> Self {
        ShouldColorize {
            from_env,
            overridden: AtomicU8::new(NO_OVERRIDE),
        }
    }

    /// Reads `CLICOLOR_FORCE`, `NO_COLOR`, `CLICOLOR` and whether standard output is a
    /// terminal now. `CLICOLOR_FORCE` set to anything but `0` turns colour on; otherwise any
    /// `NO_COLOR` turns it off; otherwise colour is on when stdout is a terminal and
    /// `CLICOLOR` is not `0`.
    pub fn from_env() -> Self {
        ShouldColorize::with_decision(colorize_from(&StdEnvironment))
    }

    /// The override if one is set, else the decision taken from the environment.
    pub fn should_colorize(&self) -> bool {
        match self.overridden.load(Ordering::Acquire) {
            NO_OVERRIDE => self.from_env,
            state => state == FORCED_ON,
        }
    }

    /// Forces colour on or off, ignoring the environment.
    pub fn set_override(&self, override_colorize: bool) {
        let state = if override_colorize {
            FORCED_ON
        } else {
            FORCED_OFF
        };
        self.overridden.store(state, Ordering::Release);
    }

    /// Removes the override.
    pub fn unset_override(&self) {
        self.overridden.store(NO_OVERRIDE, Ordering::Release);
    }
}

/// Forces colour on or off for the whole process.
pub fn set_override(override_colorize: bool) {
    SHOULD_COLORIZE.set_override(override_colorize);
}

/// Returns the process to the decision taken from the environment.
pub fn unset_override() {
    SHOULD_COLORIZE.unset_override();
}

/// Turns the Windows console's virtual-terminal processing on or off for standard output,
/// so that consoles which do not interpret escape sequences by default show colour. The
/// result is always `Ok(())`; the type is kept for compatibility.
#[cfg(windows)]
#[allow(clippy::result_unit_err)]
pub fn set_virtual_terminal(use_virtual: bool) -> Result<(), ()> {
    crate::windows::set_virtual_terminal(use_virtual);
    Ok(())
}
