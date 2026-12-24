# REFRESH — crates:colored

Project name **tinto** (crate `tinto`, repo Avarok-Cybersecurity/tinto, site tinto.avarok.net).
Chosen through /auto-refresh-software on 2026-12-24 (shortlist-2026-12-24.md #1); run by a
software-refresher agent.

## Target facts (phase 0, 2026-12-24)
- crates.io `colored` 3.1.1 (released 2026-01-16), licence field `MPL-2.0`, LICENSE file MPL-2.0.
  Repo github.com/colored-rs/colored, ~2k stars, 55 open issues.
- Reach: 20,353,880 downloads/month (scan.mjs, 2026-12-24); ~11.4k runtime dependents (lib.rs),
  including asn1-rs, ark-std, mockito, fern, simd-json, codspeed.
- Public API (vetting, rustdoc signatures only): `Colorize` trait (~55 methods) for `&str` and
  `ColoredString`; `ColoredString` is `#[non_exhaustive]` with public fields `input: String`,
  `fgcolor`, `bgcolor`, `style`; `Color` (18 variants incl. `AnsiColor(u8)`, `TrueColor`);
  `Style` (11 methods + bit operators); `Styles`; `CustomColor`; module `control`
  (`ShouldColorize`, `set_override`, `unset_override`, `SHOULD_COLORIZE`). Env precedence
  observed: `CLICOLOR_FORCE`, then `NO_COLOR`, then `CLICOLOR` with a tty check.
- Test suite: `tests/ansi_term_compat.rs` (149 lines) runs black-box against a replacement; the
  rest is inline in source (not readable under the clean room).
- Black-box timing (vetting, Apple M3 Max, 1 thread, fat LTO):
  `"hello".red().bold().on_blue()` then `write!`: **200.5 ns, 13 allocations/op**; build only
  10.9 ns (1 alloc); format of a built value 190.3 ns (12 allocs); owo-colors 46.3 ns (0);
  hand-written `write!` 14.6 ns; hand-written `push_str` 3.8 ns.

**Phase 0 gate: GO.** Mechanism: no allocation on the format path. Compute the SGR sequence
(`ESC [ <style codes>;<bg>;<fg> m`) from a precomputed table of code strings straight into the
`fmt::Formatter`, padding/width applied without an intermediate String; building keeps the one
`String` the public `input` field forces. Predicted ≥ 8× on format, ≥ 2× on build + format.

## Licence verdict (phase 1)
LICENSE file at 3.1.1: MPL-2.0 (weak / file copyleft); registry field agrees → **full clean
room** (references/clean-room.md §1).
- Implementer: this agent (software-refresher) and its implementation subagents. None opens the
  source of colored (GitHub, docs.rs [src] view, ~/.cargo/registry, vendored copies, test files).
  colored is used only as a black-box oracle (dev-dependency of the differential test and bench).
- Spec agent: a separate Opus agent briefed with clean-room.md §2; writes docs/spec/ and
  docs/spec/SOURCES.md, committed before any implementation.
- `tests/ansi_term_compat.rs` and colored's inline tests: run only in CI from a pinned fetch;
  implementers read pass/fail and assertion messages only.
- Permissive references implementers may read: ECMA-48 (SGR), owo-colors (MIT), ansi_term
  (MIT), the NO_COLOR / CLICOLOR conventions (no-color.org, bixense.com/clicolors).

## Phase 2 — name (2026-12-24)
| Candidate | crates.io (sparse index) | repo Avarok-Cybersecurity/<n> | <n>.avarok.net | note |
|---|---|---|---|---|
| tincture, tinct, chromata, rubric, rubrica, pigment, lacquer, vermilion, madder, cinnabar | taken | free | none | |
| kroma | free | free | none | rejected: phonetically "chroma"; Kroma is a blockchain network |
| hueline, inkjar, huemark, dyestuff, gamboge, swatchly | free | free | none | weaker |
| **tinto** | free (404) | free | none | chosen: "dyed / tinted"; web search: no software of that name (tintify, tinter are different) |
No name resembling "colored" (clean-room.md §3).

## Phase 2 — brand (2026-12-24)
Mark: an escape bracket `[` in the shared purple, then three rounded "runs of styled text"
(accent, purple, accent): the shape of a coloured terminal line. scripts/brand-mark.mjs from
assets/palette.json (SSOT); viewed at 16 and 256 px on white and #0c0a18. og-image by
scripts/brand-og.mjs, rsvg-convert 1200×630, checked visually.
Accent: blue, light #1d4ed8 / dark #7aa2ff. Distinct from vortex/heic-rs (green), glance
(amber), perennial (rose), heapdex/swath (cyan).
contrastTable (template lib/contrast.mjs, makePalette): 140 rows, 0 failing, assertContrast ok;
accent minimum light 5.82:1 (glass/orb1), dark 4.84:1 (glass/orb2).

## Gates
| Phase | Gate | State | Evidence |
|---|---|---|---|
| 0 | mechanism + small API | green | this file |
| 1 | licence verdict; spec before code | green | spec #1 (1c1d376) merged before the first implementation commit ec8df3a |
| 2 | name free; contrast passes | green | above; assets/ |
| 3 | every public item in COMPAT | green | docs/COMPAT.md + docs/compat/*.md: every item and trait impl "same" (128 items + 64 operator impls) |
| 4 | upstream suite passes; CI green | green | colored 3.1.1 tests/ansi_term_compat.rs 27/27 + 6/6 examples byte-identical (upstream-suite run 51515796740); golden 688/688; proptest differential; zero-alloc test; 20 negative controls in docs/design/04-proof.md. PR #2 first head failed test windows-latest (COLORTERM allocation count is std's on Windows); fixed in efd5f64, whose first run passed all 16 checks |
| 5 | headline >= 2x | green | build+format 5.11x (39.4 vs 201 ns, 1 thread), 4.87x at 4 threads, 6.66x at 16; bench/results/2026-12-24-apple-m3-max.jsonl (120 lines, load <= 7.55) |
| 6 | check-repo.sh complete | green | "complete", 0 missing |
| 7 | site dry run | green | PR #2 run 51515796677 (Build and gate, dry run) |
| 8 | actionlint; tag check | green | actionlint clean; release.yml from the template; env crates-io (v* tags, no reviewer); bootstrap test 47/47 |
| 9 | career.json | green | tbraun96/tbraun96#22 merged (stats pinned to 0b8db3d) |
| 10 | launch | partial | repo public; PR #2 merged 0b8db3d; main CI + upstream suite green (attempt 2: attempt 1 was never started, private-repo Actions billing limit); site live (run 51517258440: deploy + verify green; /, llms.txt, sitemap.xml, robots.txt 200; markdown twin served); footer PRs in the 8 other repos; tag v0.1.0 pushed. **crates.io first publish failed**: release run 51517415311, bootstrap job, `cargo publish` got HTTP 500 Internal Server Error from crates.io (no incident listed; crate absent). Not re-run (owner rule) |

## Benchmark headline (JSONL)
`{"contender":"tinto","workload":"build_format","threads":1,"nsPerOp":39.4 median}` vs colored 201.3 median: bench/results/2026-12-24-apple-m3-max.jsonl, rows workload=build_format threads=1 (5 reps each).

## Roles
- Spec agent: separate Opus agent (dirty side).
- Implementer: software-refresher (lead) and one Opus implementation subagent (clean side); both worked from docs/spec/ only.
- Vetting: two read-only Opus agents (no source read).
