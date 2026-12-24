# 05 — Colour control: `ShouldColorize`, the environment, overrides

## The decision rule of `ShouldColorize::from_env()`

Observed by running a probe with stdout as a pipe and as a pseudo-terminal, over every
combination of {unset, `""`, `"0"`, `"1"`, `"yes"`, `"false"`} for the three variables (216
combinations × 2 tty states), plus extra values.

Steps, in order. The first one that decides wins:

1. **`CLICOLOR_FORCE`**: if it is set to a valid UTF-8 value **other than exactly `"0"`**,
   the result is `true`. That includes the **empty string**, `"false"`, `"yes"`, `"00"` and
   `" 0"`. If it is exactly `"0"`, unset, or not valid UTF-8, go to the next step. (`"0"` does
   *not* force colour off. It just does not force it on.)
2. **`NO_COLOR`**: if it is set to any valid UTF-8 value, **including the empty string** and
   `"0"`, the result is `false`. (This differs from no-color.org, which says an empty value
   should be ignored. Match colored, not the standard.) If unset or not valid UTF-8, go on.
3. **`CLICOLOR` and tty**: if `CLICOLOR` is exactly `"0"`, the result is `false`. Otherwise
   (unset, empty, `"1"`, `"00"`, `" 0"`, `"false"`, non-UTF-8, …) the result is whether
   **standard output** is a terminal.

Precedence in the README's words: "`CLICOLOR_FORCE` overrules `NO_COLOR`, which overrules
`CLICOLOR`".

Tty detection checks **stdout only**. Observed: stdout a pty with stderr a pipe → `true`;
stdout a pipe with stderr a pty → `false`. (The std function `IsTerminal` on `std::io::stdout()`
gives this.) `TERM` is **not** consulted: `TERM=dumb` on a tty still gives `true`. COLORTERM
does not affect this decision (it only affects TrueColor rendering, see 02).

A value that is not valid UTF-8 behaves as unset for all three variables (observed with the
byte 0xFF). The implementation can use `std::env::var(..).ok()`.

Selected truth table (P = stdout is a pipe, T = stdout is a tty):

| CLICOLOR_FORCE | NO_COLOR | CLICOLOR | P | T |
|---|---|---|---|---|
| unset | unset | unset | false | true |
| unset | unset | `""` | false | true |
| unset | unset | `"0"` | false | false |
| unset | unset | `"1"` / `"yes"` / `"false"` | false | true |
| unset | `""` / `"0"` / `"1"` / any | any | false | false |
| `""` / `"1"` / `"yes"` / `"false"` | any | any | true | true |
| `"0"` | unset | unset / `""` / `"1"` | false | true |
| `"0"` | unset | `"0"` | false | false |
| `"0"` | any set | any | false | false |

## `ShouldColorize` value semantics

A `ShouldColorize` holds the environment-derived boolean plus an optional override (three
states: none, forced-true, forced-false).

- `should_colorize(&self)` returns the override if set, else the stored environment result.
  It does **not** re-read the environment. The environment is read once, when `from_env()`
  constructs the value.
- `set_override(&self, b)` stores the override. A later call replaces it.
- `unset_override(&self)` removes the override and goes back to the stored environment result.
  Calling it with no override set does nothing.
- `ShouldColorize::default()` does **not** read the environment. Its environment result is
  `true` and it has no override. So `default().should_colorize()` is `true` even with
  `NO_COLOR` set and stdout a pipe. `set_override(false)` then gives `false`, and
  `unset_override()` gives `true` again.
- All three methods take `&self`, so the type uses interior mutability. It is `Sync` and is used
  through a `static`, so the state must be thread-safe (atomics work). An override set on one
  thread is seen by the others: in the harness, a spawned thread calling
  `set_override(false)` made the main thread's next `Display` plain.

## The global `SHOULD_COLORIZE` and the free functions

- `pub static SHOULD_COLORIZE: LazyLock<ShouldColorize>`, initialised with
  `ShouldColorize::from_env()` **on first access** (first `Display` of a non-plain value,
  first `set_override`, or direct use).
- So the environment is read **once per process, lazily**. Observed:
  - setting `CLICOLOR_FORCE=1` with `std::env::set_var` *before* the first coloured `Display`
    on a pipe gives colour;
  - changing the env vars *after* the first access has no effect on the global (removing
    `CLICOLOR_FORCE` and setting `NO_COLOR=1` later still gives colour);
  - on a pipe with no variables, the first access gives `false`, and a later
    `set_var("CLICOLOR_FORCE","1")` still gives `false`.
- `control::set_override(b)` = `SHOULD_COLORIZE.set_override(b)`.
- `control::unset_override()` = `SHOULD_COLORIZE.unset_override()`.
- `Display for ColoredString` asks `SHOULD_COLORIZE.should_colorize()` on **every** call
  (with the `no-color` feature it never colours, whatever the answer). The decision is made at
  format time, not when the `ColoredString` is built: a value built while colour was on prints
  plain if colour is off when it is formatted, and the reverse also holds.
- `Debug`, `to_fg_str`, `to_bg_str`, `is_plain`, `PartialEq` and the fields do **not**
  depend on the decision.
- Is `from_env()` evaluated per call or cached? Per call. Each `ShouldColorize::from_env()`
  reads the current environment and tty (the 216-row probe built a new value after each
  `set_var` and saw every change).

## Behaviour when colour is off

`Display` writes `input` exactly as `format!(spec, input.as_str())` would: width, fill,
alignment and precision still apply, and nothing else is added. No escape is written, embedded
escapes in `input` pass through unchanged, and no re-arming happens.

## `no-color` feature

With `colored = { features = ["no-color"] }`, every `Display` of a ColoredString is the plain
form (padded) even under `set_override(true)`. `ShouldColorize` itself is unaffected:
`from_env()`, `should_colorize()`, the overrides and `SHOULD_COLORIZE` behave as above (in the
harness `SHOULD_COLORIZE.should_colorize()` returned `true` under `CLICOLOR_FORCE=1` while the
output stayed plain). `to_fg_str()` still returns codes.

## Thread-safety observations

- No data race or panic was seen when one thread set the override while another formatted.
- The override is process-global. Tests that flip it race with each other under the default
  parallel test runner (colored's own CI sets `CLICOLOR_FORCE=1`, see test-suite.md).

## Golden-corpus note

`golden.json` covers only tty-independent cases of `from_env()`: CLICOLOR_FORCE non-"0" set,
NO_COLOR set, or CLICOLOR="0". The cases whose result depends on the tty are in the table
above and cannot be checked from a captured-stdout test.
