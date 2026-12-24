# Sources and provenance

Target: crate `colored`, version **3.1.1** (crates.io checksum
`faf9468729b8cbcea668e36183cb69d317348c2e08e994829fb56ebfdfbaac34`), git tag `v3.1.1`
(commit `5204a26619e10fda0adc77f07588811d6102a40d`). Collected 2026-12-23.

## Documents read

| source | URL | used for |
|---|---|---|
| crates.io version metadata | https://crates.io/api/v1/crates/colored/3.1.1 | version, licence, MSRV, features, publish date |
| crates.io dependency list | https://crates.io/api/v1/crates/colored/3.1.1/dependencies | dependencies and targets |
| docs.rs rustdoc JSON (x86_64-unknown-linux-gnu) | https://docs.rs/crate/colored/3.1.1/json | every public item, signature, trait impl, deprecation and doc text. Spans in the JSON name source files and lines but contain no source text. Only signatures and docs were used. |
| docs.rs crate page | https://docs.rs/crate/colored/3.1.1 | build targets (only Linux docs are hosted) |
| README.md at tag | https://raw.githubusercontent.com/mackwic/colored/v3.1.1/README.md | usage, env precedence statement, hex colours, white default |
| CHANGELOG.md at tag | https://raw.githubusercontent.com/mackwic/colored/v3.1.1/CHANGELOG.md | history: deprecations, ansi_color, lazy_static removal |
| Cargo.toml at tag | https://raw.githubusercontent.com/mackwic/colored/v3.1.1/Cargo.toml | features, deps, MSRV, lints |
| CI workflow at tag | https://raw.githubusercontent.com/colored-rs/colored/v3.1.1/.github/workflows/test.yml | test environment (`CLICOLOR_FORCE=1`, `COLORTERM=truecolor`) and toolchains. Configuration, not test source. |
| repository file listing | `gh api repos/mackwic/colored/git/trees/v3.1.1?recursive=1` (and colored-rs/colored) | names and sizes of test, example and snapshot files |
| tag list | `gh api repos/mackwic/colored/tags` | tag name |
| GitHub issue discussions (text only) | https://github.com/colored-rs/colored/issues/180, /181, /195, /152; issue search for "performance", "allocation", "COLORTERM", "NO_COLOR", "truecolor" | truecolor-detection context, snapshot test COLORTERM dependence, absence of perf claims |
| ECMA-48 SGR, no-color.org, bixense.com/clicolors | (general knowledge of the standards) | terminology and the comparison noted in 05 |

Two extra rustdoc JSON files were generated locally from the published crate with
`RUSTC_BOOTSTRAP=1 cargo rustdoc -p colored --target <t> -- -Z unstable-options --output-format json`:
one for `x86_64-pc-windows-gnu` (to see the Windows-only `set_virtual_terminal`) and one with
the `no-color` feature (to confirm the API does not change). rustdoc read the crate as the
compiler does. Only the generated JSON (signatures and doc text, the same information docs.rs
publishes) was read.

## Black-box harness

Scratch cargo project `spec-colored` (edition 2021) under the session scratchpad, depending on
`colored = "=3.1.1"` and `serde_json`. A second project, `spec-colored-nocolor`, depends on
`colored` with `features = ["no-color"]`. Built with `CARGO_BUILD_JOBS=4`, rustc 1.100.1 on
aarch64-apple-darwin (Apple M3 Max). Binaries, all written for this spec:

| binary | purpose |
|---|---|
| `probe1`, `probe2`, `probe3`, `fmtprobe`, `styleprobe`, `claims`, `prec`, `edge`, `sweep`, `clr` | print `stringify!(expr)`, the format spec and `{:?}` of `format!(spec, expr)` for hand-picked expressions |
| `grid`, `rgbq` | dump TrueColor fallback codes for an RGB grid (step 5, 140,608 points), 200,000 random points and 2,655 tie points. A Python fit then compared candidate palettes (xterm, VGA, Windows 10, Terminal.app, half-intensity); xterm with squared Euclidean distance and first-wins ties matched every point. |
| `parse`, `parse2`, `kelvin` | `FromStr`/`From` results for ~140 strings, with `catch_unwind` to find panics |
| `envprobe`, `env1` | `ShouldColorize::from_env()` / `default()` for 216 env combinations and extra edge values. Run with stdout as a pipe and as a pseudo-terminal (a small Python `os.openpty` launcher, with stdout and stderr tested separately) |
| `ctl` | lifecycle of `SHOULD_COLORIZE`, overrides, threads, laziness. Also run under `no-color` |
| `errprobe` | `Box<dyn Error>` conversion behaviour |
| `allocs` | counting `#[global_allocator]`, allocations per operation |
| `timing` | ns/op loops |
| `golden` | generates `golden.json` (688 cases). Each case sets `set_override(colorized)` and COLORTERM, then records `format!(fmt, expr)`. The output was confirmed identical whether the generator's stdout was a pipe or a tty, and with `CLICOLOR_FORCE=1 NO_COLOR=1` in the environment. |

The colored test harness procedure in `test-suite.md` was run once with colored itself as the
dependency. Only pass/fail summary lines were captured (27/27 passed).

## golden.json format

An array of objects `{ "expr", "colorized", "colorterm", "fmt", "out" }`. `expr` is a Rust
expression (as produced by `stringify!`, so it may contain newlines and normalised spacing)
using only the public API and `std`, valid with `use colored::*;` and
`use colored::control::ShouldColorize;` in scope, edition 2021. `colorized` is the value passed
to `control::set_override` before evaluation. `colorterm` is the `COLORTERM` value set before
evaluation (`null` = removed). This key was added to the requested schema because TrueColor
output depends on it. `fmt` is the format string applied to the expression's value. `out` is
the exact output.

## Clean-room statement

No implementation or test source of `colored` was read for this spec. That covers the
GitHub `src/` and `tests/` files, the copy cargo downloaded into `~/.cargo/registry`, the
docs.rs source view, the `src/snapshots/*.snap` files, the example sources, and any blog post
quoting the code. The `git clone` in the harness validation was copied and compiled
mechanically, without opening any file. Every behaviour described comes from documentation
text, signatures, the manifest, CI configuration, issue discussion text, or output the
harness produced. No code from any source was pasted into the spec. API names, signatures and
output strings are reproduced as interface facts.
