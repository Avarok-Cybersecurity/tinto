# 01b — Public API, part 2: trait implementations

The lists are complete apart from the standard blanket impls every type gets (`Any`, `Borrow`,
`BorrowMut`, `From<T> for T`, `Into`, `TryFrom`, `TryInto`, plus `ToOwned` and
`CloneToUninit` for `Clone` types, `ToString` for `Display` types, and `Receiver` for `Deref`
types).

Wherever rustdoc shows a `StructuralPartialEq` impl, `PartialEq` is derived, and so is
structural equality, so `match`-ing on constants works. The `Debug` impls whose signature
rustdoc shows as `fmt(&self, f: &mut $crate::fmt::Formatter<'_>)` are derived. Their exact output
is in `03-formatting.md`.

**No type implements `Hash`, `PartialOrd`, `Ord`, `Display` (except ColoredString), or `serde`
traits.** Do not add them. Each would be visible to `cargo semver-checks` and to users. (Adding
`Hash` would be harmless at run time, but parity is the goal.)

## Auto traits (all types)

| type | Send | Sync | Unpin | UnwindSafe | RefUnwindSafe | Freeze |
|---|---|---|---|---|---|---|
| ColoredString | yes | yes | yes | yes | yes | yes |
| Color | yes | yes | yes | yes | yes | yes |
| Style | yes | yes | yes | yes | yes | yes |
| Styles | yes | yes | yes | yes | yes | yes |
| CustomColor | yes | yes | yes | yes | yes | yes |
| ShouldColorize | yes | yes | yes | yes | yes | **no** (interior mutability; must stay Sync) |

## `ColoredString`

| impl | notes |
|---|---|
| `Clone` | field-wise |
| `Debug` (derived) | `ColoredString { input: "…", fgcolor: …, bgcolor: …, style: Style(n) }` |
| `Default` (derived) | `input: ""`, `fgcolor: None`, `bgcolor: None`, `style: Style::default()` |
| `PartialEq`, `Eq` (derived) | all four fields compared. Colour on/off does not matter. |
| `Deref<Target = str>` | `fn deref(&self) -> &str`, gives `&self.input` |
| `DerefMut` | `fn deref_mut(&mut self) -> &mut str`, gives `&mut self.input[..]`. Allows `make_ascii_uppercase()` etc. while keeping colours. |
| `From<String>` | `fn from(s: String) -> Self`. Takes the String with no copy (zero allocations observed). Plain (no colours, no style). |
| `impl<'a> From<&'a str>` | `fn from(s: &'a str) -> Self`. Copies into a new String. Plain. |
| `Colorize` | see 01-api.md |
| `Display` | `fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result`. See 02/03. |
| `From<ColoredString> for Box<dyn Error>` | `fn from(cs: ColoredString) -> Self` — see below |

Via blanket impls it also has `ToString` (gives the Display output, so the escapes depend on the
colour state when `to_string()` is called), plus `ToOwned`, `Receiver`, etc.

Not implemented: `PartialEq<str>`, `PartialEq<&str>`, `AsRef<str>`, `Borrow<str>`, `Add`,
`Hash`, `From<&String>`, `From<char>`, `FromStr`, `Error`. (`ColoredString` itself is *not* an
`Error`. Only the `Box<dyn Error>` conversion exists.)

### `From<ColoredString> for Box<dyn Error>`

What the box does (observed):
- It keeps the ColoredString and formats it *lazily*. A box created while colour was on
  prints plain text if colour is off at display time, and the reverse also holds.
- `Display` of the box writes exactly what `format!("{}", cs)` would write *with no format
  spec*. Width/fill/precision given to the box are **ignored**: `format!("{:>10}|", boxed)` →
  `"\x1b[31mboom\x1b[0m|"` (colour on) or `"boom|"` (colour off).
- `Debug` of the box writes the same text as its `Display` (no quotes, no struct name). So
  `Err::<(), Box<dyn Error>>("x".blue().into())` debug-prints as `Err(\x1b[34mx\x1b[0m)`.
- `source()` returns `None`.

The concrete type inside the box is private and cannot be named. Only `Box<dyn Error>` is a
target. There is no `From<ColoredString> for Box<dyn Error + Send + Sync>`.

## `Color`

| impl | notes |
|---|---|
| `Clone`, `Copy` | |
| `Debug` (derived) | `Red`, `BrightWhite`, `AnsiColor(42)`, `TrueColor { r: 1, g: 2, b: 3 }` |
| `PartialEq`, `Eq` (derived) | |
| `From<&str>` | `fn from(src: &str) -> Self`. Parses like FromStr, and **any error becomes `Color::White`**. |
| `From<String>` | `fn from(src: String) -> Self`. Same as From<&str>. |
| `FromStr` | `type Err = ();` `fn from_str(src: &str) -> Result<Self, ()>` |

Not implemented: `Default`, `Display`, `Hash`, `From<CustomColor>`, `From<(u8,u8,u8)>`,
`From<u8>`. So `"x".color(Color::TrueColor{..})` and `"x".color("red")` compile, but
`"x".color((1,2,3))` does not.

## `CustomColor`

| impl | notes |
|---|---|
| `Clone`, `Copy` | |
| `Debug` (derived) | `CustomColor { r: 1, g: 2, b: 3 }` |
| `PartialEq`, `Eq` (derived) | |
| `From<(u8, u8, u8)>` | `fn from((r, g, b): (u8, u8, u8)) -> Self` |

Not implemented: `Default`, `Hash`, `From<Color>`.

## `Style`

| impl | notes |
|---|---|
| `Clone`, `Copy` | |
| `Debug` (derived on a one-field tuple struct around a `u8`) | `Style(0)` … `Style(255)` |
| `PartialEq`, `Eq` (derived) | compares the bit set |
| `Default` | the empty set: `Style(0)` |
| `From<Styles>` | `fn from(value: Styles) -> Self`. A set holding just that switch (`Clear` → empty). |
| `From<&Styles>` | `fn from(value: &Styles) -> Self` |
| `FromIterator<Styles>` | `fn from_iter<T: IntoIterator<Item = Styles>>(iter: T) -> Self`. Union of all items, starting empty. `Clear` items add nothing. |

Operator impls on `Style`, all with `type Output = Style`. `Rhs` means each of `Style`,
`&Style`, `Styles`, `&Styles`. The left side is `Style` or `&Style`.

| trait | impls |
|---|---|
| `BitOr<Rhs>` for `Style` and for `&Style` | 8 impls; result = union |
| `BitAnd<Rhs>` for `Style` and for `&Style` | 8 impls; result = intersection |
| `BitXor<Rhs>` for `Style` and for `&Style` | 8 impls; result = symmetric difference |
| `Not` for `Style` and for `&Style` | complement over all 8 bits (`!Style::default()` = `Style(255)`) |
| `BitOrAssign<Rhs>` for `Style` | 4 impls (`Style`, `&Style`, `Styles`, `&Styles`) |
| `BitAndAssign<Rhs>` for `Style` | 4 impls |
| `BitXorAssign<Rhs>` for `Style` | 4 impls |

(The `BitOr` / `BitAnd` / `BitXor` with no type parameter means `Rhs = Self = Style`. In rustdoc the
by-reference impls declare `type Output = <Style as BitOr>::Output`, which is `Style`.)
The assign methods take the parameter name `other`: `fn bitor_assign(&mut self, other: Style)`.
The binary ones take `rhs`.

## `Styles`

| impl | notes |
|---|---|
| `Clone`, `Copy` | |
| `Debug` (derived) | the variant name: `Clear`, `Bold`, … |
| `PartialEq`, `Eq` (derived) | |

Operators with a `Styles` or `&Styles` left side, all with `Output = Style`:

| trait | right sides |
|---|---|
| `BitOr` | `Styles`, `&Styles`, `Style`, `&Style` (for both `Styles` and `&Styles` on the left: 8 impls) |
| `BitAnd` | same 8 |
| `BitXor` | same 8 |
| `Not` | for `Styles` and `&Styles`; result = complement of the one-switch set (`!Styles::Bold` = `Style(254)`, `!Styles::Clear` = `Style(255)`) |

`Styles` has no `*Assign` impls (it cannot hold a set), no `Default`, no `Hash`, and no
`From<Style>`.

Total operator impls: 24 (Style lhs, binary) + 24 (Styles lhs, binary) + 4 (Not) + 12
(assign) = 64.

## `ShouldColorize`

| impl | notes |
|---|---|
| `Default` | `fn default() -> Self`. **Ignores the environment.** `should_colorize()` returns `true` and no override is set. (Contrast with `from_env()`.) |

Not implemented: `Clone`, `Copy`, `Debug`, `PartialEq`. Methods take `&self`, so it must use
interior mutability that is `Sync` (it sits in a `static`).

## `&str`

`impl Colorize for &str` (the only foreign-type impl).

## Deprecated items (summary)

| item | deprecation |
|---|---|
| `Colorize::reverse` | `since = "1.5.2"`, note `"Users should use reversed instead"` |
| `ColoredString::fgcolor()` | note `"Deprecated due to the exposing of the fgcolor struct field."` |
| `ColoredString::bgcolor()` | note `"Deprecated due to the exposing of the bgcolor struct field."` |
| `ColoredString::style()` | note `"Deprecated due to the exposing of the style struct field."` |

The deprecation notes are user-visible as compiler warnings. Reproduce them verbatim.
