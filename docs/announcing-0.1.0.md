# Announcing tinto 0.1.0: a drop-in replacement for colored that formats 5.11× faster

tinto 0.1.0 is a drop-in replacement for the Rust colored crate 3.1: building and formatting `"hello".red().bold().on_blue()` is 5.11× faster than with colored 3.1.1 (39.4 ns against 201 ns, one thread, Apple M3 Max), with byte-for-byte the same output.

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the Citadel Protocol. Published 2026-12-24.

tinto adds ANSI colours and text styles to Rust strings, `"error".red().bold()`, under the same
`Colorize` trait, types, module paths, signatures, environment rules and output bytes as
[colored](https://crates.io/crates/colored) 3.1.1. colored's own integration test and examples pass
unmodified against it. Formatting a built value allocates nothing, where colored allocates 12
times. Add it with `tinto = "0.1"` ([crates.io](https://crates.io/crates/tinto),
[docs.rs](https://docs.rs/tinto)); it needs Rust 1.80 or newer, like colored 3.1, and is licensed
MIT OR Apache-2.0.

## What is tinto?

tinto colours terminal text. It implements colored 3.1.1's public interface: the `Colorize` trait
and its 55 methods for `&str` and `ColoredString`, the `ColoredString`, `Color`, `Style`, `Styles`
and `CustomColor` types, the `control` module and the `no-color` feature. Colour follows the
environment exactly as colored's does: on when stdout is a terminal, off for `NO_COLOR`, forced on
by `CLICOLOR_FORCE`, and overridable with `control::set_override(true)`.

```rust
use tinto::*;

fn main() {
    println!("{}: {} is {}", "warning".yellow().bold(), "disk".cyan(), "92% full".red().on_black());
    println!("[{:^10}]", "ok".black().on_green()); // padding sits inside the colour
    println!("{}", "tinto".truecolor(29, 78, 216).italic());
}
```

Coloured output sits on paths people rarely think of as hot: loggers, test reporters, progress
lines, command-line tools that print thousands of rows. That is where the formatting cost shows.

tinto is an independent implementation of colored 3.1's interface, written from a behavioural
specification of it. It owes that interface, its test suite and its examples to colored and its
authors.

## How do I switch from colored to tinto?

Change one line in Cargo.toml. No `use` line or call site has to change:

```diff
 [dependencies]
- colored = "3"
+ colored = { package = "tinto", version = "=0.1.0" }
```

`use colored::*;` keeps working. Or depend on `tinto` and change the imports to `use tinto::*;`.
Every public item of colored 3.1.1 has a row in
[the compatibility notes](https://tinto.avarok.net/docs/compat/), and every row reads "same".

## How much faster is tinto than colored?

On one thread, 5.11× for building and formatting a styled value, 6.64× for formatting a value
already built, and 3.13× for a realistic log line. On 4 threads the headline workload is 4.87×
faster, and on 16 threads 6.66×.

| workload | threads | tinto 0.1.0 | allocs | colored 3.1.1 | allocs | colored ÷ tinto |
|---|---:|---:|---:|---:|---:|---:|
| format a built value | 1 | 29.1 ns | 0 | 193 ns | 12 | 6.64× |
| build and format | 1 | 39.4 ns | 1 | 201 ns | 13 | 5.11× |
| log line | 1 | 157 ns | 3 | 493 ns | 27 | 3.13× |
| a 4 KiB value | 1 | 102 ns | 0 | 541 ns | 4 | 5.30× |
| padded to a width | 1 | 53.1 ns | 0 | 120 ns | 4 | 2.27× |
| true colour | 1 | 60.7 ns | 1 | 329 ns | 10 | 5.43× |
| build and format | 4 | 44.2 ns | 1 | 216 ns | 13 | 4.87× |
| build and format | 16 | 47.5 ns | 1 | 317 ns | 13 | 6.66× |

Time and allocations per operation. A ratio above 1× means tinto is faster. "Build and format"
makes `"hello".red().bold().on_blue()` and formats it; its one allocation in tinto is the `String`
that holds the text, which colored's public `input` field requires. "Format a built value"
formats that value made once beforehand. The log line is one `write!` of a dimmed timestamp, a
right-aligned bold green level, a cyan target and a plain message.

## Is tinto faster than owo-colors?

No. [owo-colors](https://crates.io/crates/owo-colors) 4.4.2 is faster than tinto on seven of the
eight rows; tinto is ahead only on formatting a built value.

| workload | threads | tinto 0.1.0 | owo-colors 4.4.2 | owo-colors ÷ tinto |
|---|---:|---:|---:|---:|
| format a built value | 1 | 29.1 ns | 31.8 ns | 1.09× |
| build and format | 1 | 39.4 ns | 31.2 ns | 0.79× |
| log line | 1 | 157 ns | 90.2 ns | 0.57× |
| a 4 KiB value | 1 | 102 ns | 71.6 ns | 0.70× |
| padded to a width | 1 | 53.1 ns | 47.9 ns | 0.90× |
| true colour | 1 | 60.7 ns | 54.9 ns | 0.91× |
| build and format | 4 | 44.2 ns | 32.3 ns | 0.73× |
| build and format | 16 | 47.5 ns | 31.4 ns | 0.66× |

owo-colors has a different API (`OwoColorize`) and different output, and it does less work: it
never decides at run time whether to colour, does not re-arm the colour after a nested reset, and
does not copy the text into a `String`. It is a good choice for new code that wants its API. tinto
is for code already written against colored, which keeps colored's API and output and gets faster.

## Why is it faster?

colored builds the escape sequence in heap strings every time a coloured value is formatted.
tinto does not allocate on that path:

- **The prefix is built on the stack.** On `Display`, tinto assembles `ESC [ styles ; background ;
  foreground m` into a 64-byte stack buffer from constant code tables.
- **The text is written in place.** The input goes to the formatter with one `write_str`. A single
  byte scan finds any embedded `ESC[0m`, after which the colour is re-armed, as colored does.
- **Padding uses the formatter.** Width and precision go through `Formatter::pad` on the input
  itself, so the padding sits inside the colour, as in colored, without an intermediate `String`.
- **The environment is read only when it matters.** `COLORTERM` is read only for true-colour
  values, the only ones whose output depends on it.

The design is written up in [the design notes](https://tinto.avarok.net/docs/design/).

## How was it measured?

Everything ran on one machine: an Apple M3 Max (16 cores, 64 GB), Darwin 27.2.0 arm64, with rustc
1.100.1. The benchmark binary measures tinto 0.1.0, colored 3.1.1 and owo-colors 4.4.2. Before
timing, each process formats the workload once with tinto and once with colored and exits with an
error unless the two outputs are byte-identical.

Each cell is the median of 5 fresh processes, and each process reports the median of 5 timed runs
after a warm-up. Allocations are counted by a counting global allocator in an untimed pass. With
4 or 16 threads, all threads start together and the figure is time per operation per thread, so
perfect scaling would keep it equal to the one-thread figure. A ratio is the other crate's time
divided by tinto's. The raw data is one JSON line per measurement in
[`bench/results/2026-12-24-apple-m3-max.jsonl`](https://github.com/Avarok-Cybersecurity/tinto/blob/HEAD/bench/results/2026-12-24-apple-m3-max.jsonl),
and `node bench/drive.mjs` reproduces it. The method is in
[the benchmark chapter](https://tinto.avarok.net/docs/design/05-bench/).

## How do we know it is a drop-in replacement?

- **colored's own tests.** colored 3.1.1's integration test (`tests/ansi_term_compat.rs`, 27
  tests) and its 6 examples run unmodified against tinto in CI, with tinto renamed to `colored`.
  All 27 tests pass, and the examples' output is byte-for-byte the same as colored's.
- **A behaviour corpus.** 688 recorded behaviours of colored 3.1.1 run as one test each, padding
  and `Debug` text included.
- **Differential property tests.** Random text, random chains of `Colorize` calls and random
  format specs are formatted by both crates, with colour on and off, and the outputs compared.
- **An allocation test.** A counting allocator checks that formatting a built value allocates
  nothing.

CI runs the tests on Linux, macOS and Windows, checks the minimum Rust version 1.80, and builds for
`wasm32-unknown-unknown`.

## What do these numbers not prove?

- **owo-colors is faster.** owo-colors 4.4.2 beats tinto on seven of eight rows (0.57× to 0.91×);
  tinto's claim is against colored.
- **One machine.** Every number comes from one Apple M3 Max under macOS. Linux, Windows and
  x86-64 were not benchmarked, although CI tests all three systems.
- **Building still allocates once.** Making a `ColoredString` copies the text into a `String`, as
  colored's public `input` field requires; only formatting is allocation-free.
- **True colour with `COLORTERM` set allocates once**, because the standard library returns
  environment variables as owned strings. On Windows, reading it allocates even when it is unset.
- **Not every colored test was run.** colored's inline unit and snapshot tests live inside its
  source, which this implementation does not read, so they were not run. The behaviour corpus and
  the differential tests cover that ground instead.
- **The Windows console call was not exercised.** `control::set_virtual_terminal` is built and
  linted in CI but was not run on a real Windows console.

## Who builds tinto?

[tinto](https://tinto.avarok.net) is an open-source project of
[Avarok Cybersecurity](https://avarok.net), written by Thomas Braun. Avarok's main product is
[Citadel Workspace](https://work.avarok.net), a post-quantum, peer-to-peer collaborative workspace
built on the Citadel Protocol. tinto owes its interface, its test suite and its examples to colored
and its authors.

The source, issues and changelog are on
[GitHub](https://github.com/Avarok-Cybersecurity/tinto). Release notes and benchmark updates are
posted on [X at @tbraun96](https://x.com/tbraun96).
