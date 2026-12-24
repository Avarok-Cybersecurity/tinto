# Performance: claims and observations

## What colored claims

colored makes **no speed claim**. The README and crate docs describe it as "the most simple
way" to add colours and list "Safe rust, easy to use, minimal dependencies, complete test
suite". The CHANGELOG has one performance item: 1.9.1 "Reduce allocations in
`ColoredString` impl (PR#65)". No benchmarks are published in the repository listing (there is
no `benches/` directory at v3.1.1). No GitHub issue matched "performance". The only open
issue about allocation is unrelated (#91, #140: API requests).

## Observed allocation counts (counting global allocator)

Method: a `#[global_allocator]` wrapper around `System` that counts `alloc` and `realloc`
calls and their requested bytes. Each operation was measured alone, writing into a `String`
that had already reserved 4096 bytes (so the sink itself never allocates; the baseline
`write!(buf, "{}", "hello")` shows 0). Release build, rustc 1.100.1, aarch64-apple-darwin.
Counts only. No claims are made about the causes.

| operation | allocations | bytes requested |
|---|---|---|
| build `"hello".red()` | 1 | 5 |
| build `"hello".red().on_blue().bold()` | 1 | 5 |
| build `String::from("hello").red()` (includes making the String) | 2 | 10 |
| `.blue()` on an existing ColoredString | 0 | 0 |
| `ColoredString::from(String)` (String already built) | 0 | 0 |
| write `{}` plain `&str` (baseline) | 0 | 0 |
| write `{}` `"hello".red()`, colour on | 4 | 20 |
| write `{}` `"hello".red().on_blue().bold()`, colour on | 12 | 102 |
| write `{}` `ColoredString::from("hello")` (plain), colour on | 0 | 0 |
| write `{:>10}` `"hello".red()` | 4 | 20 |
| write `{:.3}` `"hello".red()` | 4 | 20 |
| write `{}` `"hello".truecolor(1,2,3)`, COLORTERM=truecolor | 10 | 122 |
| write `{}` `"hello".truecolor(1,2,3)`, COLORTERM unset | 6 | 148 |
| write `{}` `"hello".ansi_color(100)` | 8 | 84 |
| write `{}` `"a\x1b[0mb".red()` (embedded reset) | 7 | 70 |
| write `{}` 300 × `"x"` red | 4 | 20 |
| write `{}` `"hello".red()`, colour **off** | 0 | 0 |
| write `{:>10}` `"hello".red()`, colour off | 0 | 0 |
| write `{}` embedded reset, colour off | 0 | 0 |
| `Color::Red.to_fg_str()` | 0 | 0 |
| `Color::AnsiColor(9).to_fg_str()` | 1 | 10 |
| `Color::TrueColor{..}.to_fg_str()`, COLORTERM=truecolor | 2 | 23 |
| `Color::TrueColor{..}.to_fg_str()`, COLORTERM unset | 1 | 64 |
| `"bright red".parse::<Color>()` | 1 | 10 |
| `"#0057B7".parse::<Color>()` | 1 | 7 |
| `"zorglub".parse::<Color>()` | 1 | 7 |
| `SHOULD_COLORIZE.should_colorize()` (after init) | 0 | 0 |
| `ShouldColorize::from_env()` (env vars unset) | 0 | 0 |

Observations: building costs exactly the one `String` copy of the text. Formatting a coloured
value allocates every time, and the count grows with the number of attributes set but not with
input length (300 chars: same count as 5). Formatting with colour off, or a plain value,
allocates nothing. Parsing a name allocates once.

## Observed timings (indicative only)

Apple M3 Max, release build, single thread, 2,000,000 iterations each, writing into a
pre-reserved String:

| operation | ns/op |
|---|---|
| Display `"hello".red()` | 96.6 |
| Display `"hello".red().on_blue().bold()` | 222.4 |
| Display `"hello".truecolor(1,2,3)` (COLORTERM=truecolor) | 344.8 |
| Display plain ColoredString | 9.2 |
| Display `"hello".red()` with colour off | 9.1 |
| build `"hello".red().on_blue().bold()` | 15.2 |

A separate vetting run (in REFRESH.md, fat LTO) measured 200.5 ns and 13 allocations for build
+ format of `"hello".red().bold().on_blue()`.

## Behaviour that limits optimisation (must be kept)

- `COLORTERM` must be checked at format time for each TrueColor (02). It can be cached only if
  the cache would not be observable. It is observable, because a test can `set_var` between two
  calls.
- `SHOULD_COLORIZE.should_colorize()` must be consulted at every `Display` (override changes
  are seen immediately).
- The reset re-arming and padding must happen as if on the rewritten body (03), but that does
  not require building it in memory when the input contains no `\x1b[0m`.
- `input` is a public `String` field, so building from `&str` must allocate once.
