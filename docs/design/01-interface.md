# 01 Interface

tinto matches the public interface of `colored` 3.1.1 as described in `docs/spec/`: every
public name at the same path, every signature, every trait impl and no extra ones, the same
deprecations, and the same bytes from `Display` and `Debug`. The item-by-item table is
[COMPAT.md](../COMPAT.md).

## Paths

```
tinto
├── Colorize, ColoredString, Color, Style, Styles, CustomColor
├── control: ShouldColorize, SHOULD_COLORIZE, set_override, unset_override,
│            set_virtual_terminal (Windows only)
└── customcolors: CustomColor
```

`colored = { package = "tinto", version = "=0.1.0" }` in `Cargo.toml` is the whole migration:
`use colored::*;` then resolves to tinto. The upstream-suite job does exactly this with
colored's own test file.

## Behaviour that is part of the interface

These look like accidents but are observable, so tinto keeps them:

- `Colorize` is implemented for `&str` and `ColoredString` only; `String` works through
  auto-deref and copies.
- `Color::from(&str)` turns every parse error into `White`.
- A hex colour is cut at byte offsets after the whole input is lower-cased, so some
  non-ASCII inputs panic instead of returning `Err` (spec 04 and 07; the lower-casing step
  was found by the differential test, see [04-proof](04-proof.md)).
- `NO_COLOR=""` turns colour off and `CLICOLOR_FORCE=""` turns it on.
- `Style::contains(Styles::Clear)` is always true.
- Embedded `ESC[0m` resets are followed by the value's own prefix, and width and precision
  count those inserted characters.
- The `Box<dyn Error>` made from a `ColoredString` ignores the format spec and its `Debug`
  is its `Display`.
- `COLORTERM` is read at format time for each value that holds a `TrueColor`; the colour
  decision from the environment is taken once per process, on first use.

## What tinto adds

Nothing public. The differences are internal: no allocation when formatting, and the
environment is read only when the answer can change the output.
