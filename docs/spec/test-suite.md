# Running colored's own tests against tinto, without reading them

Nobody on the tinto side may open these files. The procedure below only copies and compiles
them, and records pass/fail counts. Whoever runs it reports test names and outcomes, never file
contents.

## What exists at tag `v3.1.1` (from the GitHub tree listing only)

Repository: `https://github.com/colored-rs/colored` (old URL `mackwic/colored` redirects).
Tag `v3.1.1`. File listing via
`gh api 'repos/colored-rs/colored/git/trees/v3.1.1?recursive=1'`:

| path | bytes | kind |
|---|---|---|
| `tests/ansi_term_compat.rs` | 4356 | integration test (black-box, uses the public API plus dev-dep `ansiterm 0.12`) |
| `examples/as_error.rs` | 138 | example binary |
| `examples/control.rs` | 1661 | example binary |
| `examples/custom_colors.rs` | 302 | example binary |
| `examples/dynamic_colors.rs` | 367 | example binary |
| `examples/most_simple.rs` | 584 | example binary |
| `examples/nested_colors.rs` | 431 | example binary |
| `src/snapshots/colored__tests__it_works.snap` | 640 | insta snapshot for unit test `tests::it_works` in `src/lib.rs` |
| `src/snapshots/colored__tests__it_works_no_color.snap` | 303 | snapshot for `tests::it_works_no_color` in `src/lib.rs` |
| `src/snapshots/colored__customcolors__tests__main.snap` | 144 | snapshot for `customcolors::tests::main` in `src/customcolors.rs` |
| `src/{lib,color,control,customcolors,style,error,formatters}.rs` | — | implementation; also hold inline `#[cfg(test)]` unit tests (not usable, see below) |

Test function names inside `tests/ansi_term_compat.rs` are not visible from the listing. The
runner discovers them with `cargo test -- --list` (prints names only).

CI (`.github/workflows/test.yml`, read because it is configuration, not test source) runs
`cargo test` on ubuntu/windows/macos with stable, beta and 1.80, with environment
**`CLICOLOR_FORCE=1`** and **`COLORTERM=truecolor`**. Use the same environment, because without it
the truecolor and colour-on assertions fail on a non-tty (upstream issue #181).

## Procedure (blind)

```sh
set -eu
WORK=$(mktemp -d)                 # fresh, empty directory for untrusted downloads
git -c advice.detachedHead=false clone --quiet --depth 1 --branch v3.1.1 https://github.com/colored-rs/colored "$WORK/colored"
H="$WORK/harness"; mkdir -p "$H/tests" "$H/examples" "$H/src"
cp "$WORK/colored/tests/ansi_term_compat.rs" "$H/tests/"
cp "$WORK/colored/examples/"*.rs "$H/examples/"
echo '' > "$H/src/lib.rs"
cat > "$H/Cargo.toml" <<EOF
[package]
name = "colored-compat-harness"
version = "0.0.0"
edition = "2021"
publish = false

[dev-dependencies]
colored = { package = "tinto", path = "/ABSOLUTE/PATH/TO/tinto" }
ansiterm = "0.12"
EOF
cd "$H"
CLICOLOR_FORCE=1 COLORTERM=truecolor CARGO_BUILD_JOBS=4 cargo test --tests --examples -- --list
CLICOLOR_FORCE=1 COLORTERM=truecolor CARGO_BUILD_JOBS=4 cargo test --tests --examples
for e in as_error control custom_colors dynamic_colors most_simple nested_colors; do
  CLICOLOR_FORCE=1 COLORTERM=truecolor cargo run -q --example "$e" > "/tmp/tinto-$e.out" 2>&1 || echo "example $e exit $?"
done
```

- The dependency key is `colored` and the package is `tinto`, so `use colored::*;` inside the
  copied files resolves to tinto. tinto must therefore publish its library target under the
  crate name `tinto`, and the alias does the rest. No source edits are needed.
- To get an oracle for the examples, run the same harness a second time with
  `colored = "=3.1.1"` and `diff` the two sets of example outputs byte for byte. Neither side
  reads the example sources.
- Run the tests single-threaded too (`-- --test-threads=1`). The global override is shared
  across tests.
- Optional MSRV check: `cargo +1.80 test` (tinto should keep MSRV ≤ 1.80, as colored does).

## Validation of this procedure

The procedure was run (2026-12-23) with `colored = "=3.1.1"` in place of tinto, capturing only
the summary lines. `tests/ansi_term_compat.rs` contains **27 tests, and all 27 pass** with
`CLICOLOR_FORCE=1 COLORTERM=truecolor`. The six examples compile (they contribute 0 tests).
tinto should reach 27/27 in the same harness.

## What cannot be run blind

- The unit tests inline in `src/*.rs` (including the three insta snapshot tests named above)
  use crate-private items via `super::*` and are compiled into the implementation files. They
  cannot be pulled out without opening those files, so they are out of scope. The snapshot
  files are test data and must not be opened either. Their behaviour is covered by
  `golden.json` and the doc-test checks below.
- Doc tests: colored's rustdoc examples (visible on docs.rs, used for this spec in paraphrase
  only) can be run against tinto without copying them into tinto's source. Extract the
  ```` ```rust ```` / ```` ``` ```` blocks from the docs.rs rustdoc JSON
  (`https://docs.rs/crate/colored/3.1.1/json`, zstd-compressed, field `docs` of each item),
  write each one as `tests/doc_<n>.rs` wrapped in `#[test] fn t() { … }`, drop the leading
  `# ` from hidden lines, and run it in the same harness.

## Also run

`golden.json` (this directory): for each case, set COLORTERM as given (`null` = unset), call
`colored::control::set_override(colorized)`, evaluate `expr` and format it with `fmt`, and
compare to `out`. Expressions are Rust 2021 (`std::env::set_var` is safe there), and a few
deliberately call `set_override` themselves. Run cases sequentially in one thread, in file
order.
