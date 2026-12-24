# Behaviours

Observable behaviour that is not a single item. Spec file in brackets.

| behaviour | status | how proved / note |
|---|---|---|
| plain form when `no-color`, decision false, or value plain; `Formatter::pad` on the input [02] | same | golden, differential |
| prefix groups: styles in the order 1;2;4;7;3;5;8;9, then background, then foreground, single `;`, no empty parameter [02] | same | golden, differential, unit tests over all 256 style sets |
| basic codes 30–37, 90–97 and +10; `38;5;n` / `48;5;n`; `38;2;r;g;b` / `48;2;r;g;b` [02] | same | golden, differential, unit tests |
| TrueColor only with `COLORTERM` exactly `truecolor` or `24bit`, read at format time; else nearest xterm colour, first wins ties [02] | same | golden, differential, unit tests (ties, brute force) |
| every embedded `ESC[0m` followed by the prefix; nothing else matched [02, 07] | same | golden, differential (random escape fragments) |
| suffix `ESC[0m` always, also for empty input and `{:.0}` [02] | same | golden |
| width, fill, alignment and precision apply to the re-armed body inside the escapes, counted in chars [03] | same | golden, differential (19 format specs, dynamic width and precision) |
| `{:05}`, `{:+}`, `{:#}` as for `str` [03] | same | golden, differential |
| derived `Debug` everywhere, width forwarded to `Style`'s number [03] | same | golden, differential |
| colour decision rules: CLICOLOR_FORCE (not `"0"`) > NO_COLOR (any, even empty) > CLICOLOR `"0"` > stdout is a terminal; non-UTF-8 is unset [05] | same | golden, `src/env_tests.rs` |
| decision taken once, lazily; override seen at every `Display`, across threads [05] | same | golden, `tests/api.rs` |
| name parsing: Unicode lower-casing, exact table, purple alias only for the plain colour [04] | same | golden, differential |
| hex parsing: `#` + 6 or `#` + 3 bytes of the lower-cased input, `from_str_radix` semantics (`+` allowed), panics when a cut falls inside a character [04, 07] | same | golden, differential with `catch_unwind`, unit tests. The spec described the cut on the input itself; the oracle showed it is on the lower-cased input (`"#Ⱥ  0"` panics), which tinto now matches |
| `From<&str>` / `From<String>` for `Color`: errors become `White` [04] | same | golden, differential |
| formatting allocates [performance-claims] | differs (better) | colored allocates 4–12 times per value; tinto allocates nothing (`tests/alloc.rs`), except one allocation for a set `COLORTERM` when a TrueColor is formatted, and the re-armed body when padding meets an embedded reset. Not observable through the API. |
| `to_fg_str` / `to_bg_str` allocation counts [04] | differs (better) | same values; AnsiColor and TrueColor return one `Cow::Owned` built from a stack buffer |
