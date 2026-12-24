# Crate, modules, control

The crate root, its modules and re-exports, the `control` module and the `no-color` feature, each compared with colored 3.1.1.

| item | status | how proved / note |
|---|---|---|
| crate root re-exports `Colorize`, `ColoredString`, `Color`, `Style`, `Styles`, `CustomColor` | same | golden (all cases use `use colored::*;` with tinto renamed), upstream suite |
| `pub mod control` | same | golden |
| `pub mod customcolors` holding `CustomColor`, also at the root | same | `tests/api.rs`, golden |
| `#![warn(missing_docs)]`; `Colorize`, `Color`, `Styles` allow missing docs | same | tinto documents the types; trait methods and variants carry no text, as in colored |
| feature `no-color` (not default): no escape ever, padding kept, nothing else changes | same | `tests/no_color.rs`, CI runs every test with and without it |
| no other features | same | `Cargo.toml` |
| zero non-Windows runtime dependencies | same | `Cargo.toml`, cargo-deny |
| `windows-sys` on Windows (Win32_Foundation, Win32_System_Console) | same | 0.61; any version that offers the console API is behaviour-equivalent (spec 00) |
| edition 2021, `rust-version = "1.80"` | same | CI MSRV job |
| `unsafe_code` | differs (stricter) | colored warns; tinto denies it at the root and allows it only in `src/windows.rs`. Not observable by callers. |
| `control::ShouldColorize` (private fields; Send, Sync, `!Freeze`) | same | `tests/api.rs`; an `AtomicU8` override gives the interior mutability |
| `ShouldColorize::from_env() -> Self` | same | golden (tty-independent rows), unit tests with a fake environment for every rule including the tty |
| `ShouldColorize::should_colorize(&self) -> bool` | same | golden |
| `ShouldColorize::set_override(&self, bool)` | same | golden, `tests/api.rs` (seen across threads) |
| `ShouldColorize::unset_override(&self)` | same | golden |
| `impl Default for ShouldColorize` (true, no override, ignores the environment) | same | golden |
| no `Clone`, `Copy`, `Debug`, `PartialEq` on `ShouldColorize` | same | none implemented |
| `pub static SHOULD_COLORIZE: LazyLock<ShouldColorize>` (from_env on first access) | same | golden |
| `control::set_override(bool)` | same | golden, differential |
| `control::unset_override()` | same | golden |
| `#[cfg(windows)] control::set_virtual_terminal(bool) -> Result<(), ()>` with `#[allow(clippy::result_unit_err)]`, always `Ok(())` | same | clippy for `x86_64-pc-windows-msvc` and tests on `windows-latest` in CI; sets or clears `ENABLE_VIRTUAL_TERMINAL_PROCESSING` on stdout's console |
