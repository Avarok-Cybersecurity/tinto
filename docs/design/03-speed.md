# 03 — Speed thesis

Where colored spends its time, the mechanism tinto uses instead, and the predicted and measured result.

## Where the reference spends its time

Black-box measurements of colored 3.1.1 (docs/spec/performance-claims.md and REFRESH.md,
Apple M3 Max, one thread, release, fat LTO):

| operation | colored 3.1.1 | lower bound |
|---|---|---|
| `"hello".red().bold().on_blue()` built | 10.9 ns, 1 allocation | the `input: String` field forces one allocation |
| that value formatted with `write!` | 190.3 ns, 12 allocations | 14.6 ns: the same bytes written by hand |
| build + format | 200.5 ns, 13 allocations | ~25 ns |

Building is already near its floor; formatting is about 13× above it, and the counted
allocations account for most of the gap.

## Mechanism

1. **Prefix from a stack buffer.** The longest possible prefix is
   `ESC [ 1;2;4;7;3;5;8;9;48;2;255;255;255;38;2;255;255;255 m` (53 bytes). It is assembled
   into a fixed `[u8; 64]` from constant tables (style codes in their fixed order, then the
   background, then the foreground), with integers written by a small table-driven formatter.
   No `String`, no `Vec`, no `format!`.
2. **Input written in place.** With no width and no precision, the input is written with one
   `write_str`. If it contains ESC (one fast byte scan), the reset-re-arm rule splits it at each
   `ESC [ 0 m` and writes the prefix again after each; still no allocation.
3. **Padding without a copy.** When the format spec has width or precision and the input has
   no embedded reset, `Formatter::pad` is applied to the input itself between the prefix and
   the suffix, which is exactly the specified semantics. Only the rare case of padding *and*
   an embedded reset builds the re-armed body in a `String` first.
4. **Environment only when it matters.** The global colour decision is a lazily initialised
   value read through an atomic; `COLORTERM` is read only for values holding a `TrueColor`.

## Prediction

Format of a built value: ≥ 8× (190 ns → ≤ 24 ns). Build + format: ≥ 5×. Allocation count on
the format path: 0. Single-threaded by nature; the multi-threaded workload (N threads each
formatting) should scale linearly for tinto, while allocator contention can only hurt the
reference, so the ratio at N threads is at least the single-thread ratio.

## Outcome

Measured (docs/design/05-bench.md, Apple M3 Max, median of 5 processes): format of a built
value 29.1 ns and 0 allocations against 193 ns and 12 (6.6×, short of the 8× prediction:
the three `write_str` calls through the `Formatter` cost about 20 ns on their own); build +
format 39.4 ns and 1 allocation against 201 ns and 13 (5.1×); at 4 and 16 threads 4.9× and
6.7×, the ratio growing with contention as predicted. A 4 KiB input formats in 102 ns
against 541 ns; most of that is the reset scan, which colored's interface requires.
