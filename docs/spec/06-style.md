# 06 — `Style` and `Styles`

## Model

`Style` is a set of the eight style switches. Observable through `Debug` as one `u8`:

| `Styles` variant | bit (Debug value) | SGR code | position in escape output |
|---|---|---|---|
| `Clear` | 0 (no bit) | — | — |
| `Bold` | 1 | `1` | 1st |
| `Underline` | 2 | `4` | 3rd |
| `Reversed` | 4 | `7` | 4th |
| `Italic` | 8 | `3` | 5th |
| `Blink` | 16 | `5` | 6th |
| `Hidden` | 32 | `8` | 7th |
| `Dimmed` | 64 | `2` | 2nd |
| `Strikethrough` | 128 | `9` | 8th |

The output order (bold, dimmed, underline, reversed, italic, blink, hidden, strikethrough) differs
from both the bit order and the numeric code order, and must be reproduced exactly.

`Style::default()` = empty set = `Style(0)`. `Style::from(Styles::Clear)` = `Style(0)`.

## `Styles::Clear` is special

- As a switch it has no bit: `add(Clear)`, `remove(Clear)`, `| Clear`, and `Clear` items in
  `from_iter` change nothing.
- `contains(Styles::Clear)` returns **true for every Style** (empty, partial and full). One
  model that gives this: `contains(s)` is "all bits of `s` are set", and Clear has no bits.
- `!Styles::Clear` = `Style(255)`. `Styles::Clear & x` = `Style(0)`.

## Methods

| call | effect |
|---|---|
| `s.contains(t)` | `t`'s bit is set (`Clear` → always true) |
| `s.add(t)` | set the bit (in place, `&mut self`) |
| `s.remove(t)` | clear the bit (in place) |
| `s.bold()`, `.dimmed()`, `.underline()`, `.reversed()`, `.italic()`, `.blink()`, `.hidden()`, `.strikethrough()` | return `s` with that bit set (by value). All eight together → `Style(255)`. |
| `Style::from(t)` / `Style::from(&t)` | the one-bit set |
| `Style::from_iter(iter)` / `iter.collect::<Style>()` | union, starting empty. Duplicates are harmless. An empty iterator gives `Style(0)`. |
| `Style::default()` | `Style(0)` |

## Operators

Every binary operator yields a `Style`. Operands can be `Style`, `&Style`, `Styles` and
`&Styles` in any combination (see 01b for the impl list). A `Styles` operand acts as its
one-bit set.

| operator | meaning | examples |
|---|---|---|
| `a \| b` | union | `Styles::Bold \| Styles::Italic` = `Style(9)` |
| `a & b` | intersection | `Styles::Bold & Styles::Italic` = `Style(0)`; `Bold & Bold` = `Style(1)` |
| `a ^ b` | symmetric difference | `(Bold \| Italic) ^ Bold` = `Style(8)` |
| `!a` | complement within the 8 bits | `!Styles::Bold` = `Style(254)`; `!(Bold \| Italic)` = `Style(246)` |
| `s \|= x`, `s &= x`, `s ^= x` | in-place forms; `x` can be Style, &Style, Styles, &Styles | |

Rust precedence applies as usual (`!` binds tighter than `&`, then `^`, then `|`). The rustdoc
example "remove two switches" works as `style &= !Style::from_iter([Hidden, Strikethrough])`.

## Equality

`PartialEq`/`Eq` compare the bit sets: `Style::default() == Style::from(Styles::Clear)`.
`Styles` compares variants.

## How a ColoredString uses its Style

- `ColoredString.style` is a public `Style` field and can be assigned directly. Any value
  (including `!Style::default()`) is rendered with the code order above:
  `!Style::default()` → `\x1b[1;2;4;7;3;5;8;9m`.
- Style methods on `ColoredString` (`bold()` etc.) add one bit. They never remove bits and never
  touch colours.
- `clear()` / `normal()` / `clear_style()` set `style` back to `Style::default()`. `clear()`
  and `normal()` also reset both colours, while `clear_style()` keeps them.
- `clear_fgcolor()` / `clear_bgcolor()` reset only their colour.
- A ColoredString whose style is empty and colours are None is plain and renders with no
  escapes. So setting `style = Style::from(Styles::Clear)` on a plain value still prints plain.

Effect of each clearing operation on each field:

| operation | input | fgcolor | bgcolor | style |
|---|---|---|---|---|
| `clear()` | kept | None | None | empty |
| `normal()` | kept | None | None | empty |
| `clear_fgcolor()` | kept | None | kept | kept |
| `clear_bgcolor()` | kept | kept | None | kept |
| `clear_style()` | kept | kept | kept | empty |

On an already coloured ColoredString: a colour method replaces only that colour, a style method
adds a bit, and everything else is kept. Example: `"a".red().on_blue().bold().italic()` →
`\x1b[1;3;44;31ma\x1b[0m`; `….blue()` → `\x1b[1;44;34ma\x1b[0m`.

### Generated ColoredString field and clearing cases

| expression | col | output |
|---|---|---|
| `{ let mut c = ColoredString::from("a"); c.style = !Style::default(); c }` | on | `\x1b[1;2;4;7;3;5;8;9ma\x1b[0m` |
| `{ let mut c = ColoredString::from("a"); c.style = !Style::default(); c }` | off | `a` |
| `{ let mut c = "a".blue(); c.style = Style::default().italic().dimmed(); c }` | on | `\x1b[2;3;34ma\x1b[0m` |
| `{ let mut c = "a".blue(); c.style = Style::default().italic().dimmed(); c }` | off | `a` |
| `{ let mut c = "a".red(); c.fgcolor = Some(Color::Blue); c }` | on | `\x1b[34ma\x1b[0m` |
| `{ let mut c = "a".red(); c.fgcolor = Some(Color::Blue); c }` | off | `a` |
| `{ let mut c = "a".red(); c.bgcolor = Some(Color::AnsiColor(1)); c }` | on | `\x1b[48;5;1;31ma\x1b[0m` |
| `{ let mut c = "a".red(); c.bgcolor = Some(Color::AnsiColor(1)); c }` | off | `a` |
| `{ let mut c = "a".red(); c.input = String::from("Blue"); c }` | on | `\x1b[31mBlue\x1b[0m` |
| `{ let mut c = "a".red(); c.input = String::from("Blue"); c }` | off | `Blue` |
| `{ let mut c = "a".red(); c.fgcolor = None; c }` | on | `a` |
| `{ let mut c = "a".red(); c.fgcolor = None; c }` | off | `a` |
| `{ let mut c = "a".red().on_blue().bold(); c.clear_fgcolor(); c }` | on | `\x1b[1;44ma\x1b[0m` |
| `{ let mut c = "a".red().on_blue().bold(); c.clear_fgcolor(); c }` | off | `a` |
| `{ let mut c = "a".red().on_blue().bold(); c.clear_bgcolor(); c }` | on | `\x1b[1;31ma\x1b[0m` |
| `{ let mut c = "a".red().on_blue().bold(); c.clear_bgcolor(); c }` | off | `a` |
| `{ let mut c = "a".red().on_blue().bold(); c.clear_style(); c }` | on | `\x1b[44;31ma\x1b[0m` |
| `{ let mut c = "a".red().on_blue().bold(); c.clear_style(); c }` | off | `a` |
| `{ let mut c = "abc".red(); c.make_ascii_uppercase(); c }` | on | `\x1b[31mABC\x1b[0m` |
| `{ let mut c = "abc".red(); c.make_ascii_uppercase(); c }` | off | `ABC` |

### Generated Style / Styles cases (colour state irrelevant)

| expression | fmt | output |
|---|---|---|
| `Style::default()` | `{:?}` | `Style(0)` |
| `Styles::Bold` | `{:?}` | `Bold` |
| `Styles::Clear` | `{:?}` | `Clear` |
| `Style::from(Styles::Strikethrough)` | `{:?}` | `Style(128)` |
| `!Style::default()` | `{:?}` | `Style(255)` |
| `Style::from(Styles::Clear)` | `{:?}` | `Style(0)` |
| `Style::from(Styles::Bold)` | `{:?}` | `Style(1)` |
| `Style::from(Styles::Dimmed)` | `{:?}` | `Style(64)` |
| `Style::from(Styles::Underline)` | `{:?}` | `Style(2)` |
| `Style::from(Styles::Reversed)` | `{:?}` | `Style(4)` |
| `Style::from(Styles::Italic)` | `{:?}` | `Style(8)` |
| `Style::from(Styles::Blink)` | `{:?}` | `Style(16)` |
| `Style::from(Styles::Hidden)` | `{:?}` | `Style(32)` |
| `Style::from(&Styles::Italic)` | `{:?}` | `Style(8)` |
| `!Styles::Clear` | `{:?}` | `Style(255)` |
| `!Styles::Bold` | `{:?}` | `Style(254)` |
| `!Styles::Dimmed` | `{:?}` | `Style(191)` |
| `!Styles::Strikethrough` | `{:?}` | `Style(127)` |
| `!&Styles::Underline` | `{:?}` | `Style(253)` |
| `!Style::from(Styles::Bold)` | `{:?}` | `Style(254)` |
| `!&Style::default()` | `{:?}` | `Style(255)` |
| `Styles::Bold \| Styles::Italic` | `{:?}` | `Style(9)` |
| `Styles::Bold \| Styles::Clear` | `{:?}` | `Style(1)` |
| `Styles::Bold & Styles::Bold` | `{:?}` | `Style(1)` |
| `Styles::Bold & Styles::Italic` | `{:?}` | `Style(0)` |
| `Styles::Bold ^ Styles::Bold` | `{:?}` | `Style(0)` |
| `Styles::Bold ^ Styles::Italic` | `{:?}` | `Style(9)` |
| `(Styles::Bold \| Styles::Italic) ^ Styles::Bold` | `{:?}` | `Style(8)` |
| `!(Styles::Bold \| Styles::Italic)` | `{:?}` | `Style(246)` |
| `Styles::Bold \| &Styles::Hidden` | `{:?}` | `Style(33)` |
| `&Styles::Bold \| Styles::Hidden` | `{:?}` | `Style(33)` |
| `&Styles::Bold & &Styles::Bold` | `{:?}` | `Style(1)` |
| `Styles::Underline \| Style::from(Styles::Blink)` | `{:?}` | `Style(18)` |
| `Styles::Underline & (Styles::Underline \| Styles::Blink)` | `{:?}` | `Style(2)` |
| `Styles::Underline ^ Style::default()` | `{:?}` | `Style(2)` |
| `&Styles::Underline \| &Style::default()` | `{:?}` | `Style(2)` |
| `Style::from(Styles::Bold) \| Styles::Italic` | `{:?}` | `Style(9)` |
| `Style::from(Styles::Bold) \| Style::from(Styles::Dimmed)` | `{:?}` | `Style(65)` |
| `Style::from(Styles::Bold) & Style::from(Styles::Dimmed)` | `{:?}` | `Style(0)` |
| `Style::from(Styles::Bold) ^ Style::from(Styles::Bold)` | `{:?}` | `Style(0)` |
| `Style::from(Styles::Bold) \| &Styles::Italic` | `{:?}` | `Style(9)` |
| `&Style::from(Styles::Bold) \| &Style::from(Styles::Hidden)` | `{:?}` | `Style(33)` |
| `&Style::from(Styles::Bold) ^ Styles::Bold` | `{:?}` | `Style(0)` |
| `Style::from(Styles::Bold) & &Styles::Bold` | `{:?}` | `Style(1)` |
| `Style::default().bold()` | `{:?}` | `Style(1)` |
| `Style::default().dimmed()` | `{:?}` | `Style(64)` |
| `Style::default().underline()` | `{:?}` | `Style(2)` |
| `Style::default().reversed()` | `{:?}` | `Style(4)` |
| `Style::default().italic()` | `{:?}` | `Style(8)` |
| `Style::default().blink()` | `{:?}` | `Style(16)` |
| `Style::default().hidden()` | `{:?}` | `Style(32)` |
| `Style::default().strikethrough()` | `{:?}` | `Style(128)` |
| `Style::default().bold().dimmed().underline().reversed().italic().blink().hidden().strikethrough()` | `{:?}` | `Style(255)` |
| `Style::from_iter([Styles::Bold, Styles::Italic, Styles::Strikethrough])` | `{:?}` | `Style(137)` |
| `Style::from_iter(Vec::<Styles>::new())` | `{:?}` | `Style(0)` |
| `Style::from_iter([Styles::Clear, Styles::Bold])` | `{:?}` | `Style(1)` |
| `[Styles::Hidden, Styles::Hidden].into_iter().collect::<Style>()` | `{:?}` | `Style(32)` |
| `{ let mut s = Style::default(); s.add(Styles::Italic); s }` | `{:?}` | `Style(8)` |
| `{ let mut s = Style::from(Styles::Bold); s.add(Styles::Clear); s }` | `{:?}` | `Style(1)` |
| `{ let mut s = Style::from(Styles::Bold); s.remove(Styles::Bold); s }` | `{:?}` | `Style(0)` |
| `{ let mut s = Style::from(Styles::Bold); s.remove(Styles::Clear); s }` | `{:?}` | `Style(1)` |
| `{ let mut s = Style::default(); s.remove(Styles::Bold); s }` | `{:?}` | `Style(0)` |
| `{ let mut s = Style::from(Styles::Bold); s \|= Styles::Hidden; s }` | `{:?}` | `Style(33)` |
| `{ let mut s = Style::from(Styles::Bold); s \|= &Styles::Hidden; s }` | `{:?}` | `Style(33)` |
| `{ let mut s = Style::from(Styles::Bold); s \|= Style::from(Styles::Blink); s }` | `{:?}` | `Style(17)` |
| `{ let mut s = Style::from(Styles::Bold); s \|= &Style::from(Styles::Blink); s }` | `{:?}` | `Style(17)` |
| `{ let mut s = !Style::default(); s &= Styles::Bold; s }` | `{:?}` | `Style(1)` |
| `{ let mut s = !Style::default(); s &= &Styles::Bold; s }` | `{:?}` | `Style(1)` |
| `{ let mut s = !Style::default(); s &= &Style::from(Styles::Italic); s }` | `{:?}` | `Style(8)` |
| `{ let mut s = Style::from(Styles::Bold); s ^= Styles::Bold; s }` | `{:?}` | `Style(0)` |
| `{ let mut s = Style::from(Styles::Bold); s ^= &Styles::Italic; s }` | `{:?}` | `Style(9)` |
| `{ let mut s = Style::from(Styles::Bold); s ^= Style::from(Styles::Bold); s }` | `{:?}` | `Style(0)` |
| `Style::default().contains(Styles::Clear)` | `{}` | `true` |
| `Style::from(Styles::Bold).contains(Styles::Clear)` | `{}` | `true` |
| `Style::from(Styles::Bold).contains(Styles::Bold)` | `{}` | `true` |
| `Style::from(Styles::Bold).contains(Styles::Italic)` | `{}` | `false` |
| `(!Styles::Bold).contains(Styles::Bold)` | `{}` | `false` |
| `(!Styles::Bold).contains(Styles::Strikethrough)` | `{}` | `true` |
| `"x".bold().italic().style.contains(Styles::Italic)` | `{}` | `true` |
| `"x".bold().italic().style().contains(Styles::Dimmed)` | `{}` | `false` |
| `Style::default() == Style::from(Styles::Clear)` | `{}` | `true` |
| `Styles::Bold == Styles::Bold` | `{}` | `true` |
| `Styles::Bold == Styles::Italic` | `{}` | `false` |
| `Style::default() == Style::default().bold()` | `{}` | `false` |