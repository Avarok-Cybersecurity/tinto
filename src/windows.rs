//! The one call into the Windows console API. This is the only module allowed `unsafe`.
#![allow(unsafe_code)]

use windows_sys::Win32::System::Console::{
    GetConsoleMode, GetStdHandle, SetConsoleMode, CONSOLE_MODE, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    STD_OUTPUT_HANDLE,
};

/// Sets or clears `ENABLE_VIRTUAL_TERMINAL_PROCESSING` on the standard-output console.
/// Does nothing when standard output is not a console.
pub(crate) fn set_virtual_terminal(use_virtual: bool) {
    // SAFETY: GetStdHandle takes a constant and returns a handle or INVALID_HANDLE_VALUE /
    // null; GetConsoleMode only writes the local `mode` through a valid pointer and fails
    // cleanly on a non-console handle, in which case we return before SetConsoleMode, which
    // takes the handle and a plain integer by value.
    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode: CONSOLE_MODE = 0;
        if GetConsoleMode(handle, &mut mode) == 0 {
            return;
        }
        let mode = if use_virtual {
            mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING
        } else {
            mode & !ENABLE_VIRTUAL_TERMINAL_PROCESSING
        };
        SetConsoleMode(handle, mode);
    }
}
