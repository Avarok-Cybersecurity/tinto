//! Terminal colours and text styles for strings, written as ECMA-48 SGR escape sequences.
//!
//! tinto implements the public interface of the `colored` crate, version 3.1.1: the same
//! names, paths, signatures and trait impls, and the same output bytes. Formatting a value
//! does not allocate.
//!
//! ```
//! use tinto::*;
//! # if cfg!(feature = "no-color") { return; }
//!
//! control::set_override(true);
//! assert_eq!("warning".yellow().bold().to_string(), "\x1b[1;33mwarning\x1b[0m");
//! assert_eq!(format!("{:>6}", "ok".green()), "\x1b[32m    ok\x1b[0m");
//!
//! control::set_override(false);
//! assert_eq!("warning".yellow().bold().to_string(), "warning");
//! ```
//!
//! To switch from `colored` without touching the code, rename the dependency:
//! `colored = { package = "tinto", version = "=0.1.0" }`.
//!
//! # When colour is written
//!
//! [`control::SHOULD_COLORIZE`] decides, once per process and on first use, from
//! `CLICOLOR_FORCE`, `NO_COLOR`, `CLICOLOR` and whether standard output is a terminal;
//! [`control::set_override`] replaces that decision at any time. A [`Color::TrueColor`] is
//! written as 24-bit colour only when `COLORTERM` is `truecolor` or `24bit` at format time,
//! and as the nearest of the sixteen basic colours otherwise. The `no-color` feature turns
//! every escape sequence off.
#![deny(unsafe_code)]
#![warn(missing_docs)]

mod code;
mod color;
mod colored_string;
mod colorize;
pub mod control;
pub mod customcolors;
mod display;
mod env;
mod error;
mod escape;
mod parse;
mod style;
mod style_ops;
mod tables;
#[cfg(windows)]
mod windows;

pub use color::Color;
pub use colored_string::ColoredString;
pub use colorize::Colorize;
pub use customcolors::CustomColor;
pub use style::{Style, Styles};
