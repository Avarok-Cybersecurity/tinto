//! Set operators on `Style` and `Styles`. Every operand acts as its bit set; every result is
//! a `Style`.

use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not};

use crate::{Style, Styles};

/// The bit set of an operand.
trait Bits: Copy {
    fn bits(self) -> u8;
}

impl Bits for Style {
    fn bits(self) -> u8 {
        Style::bits(self)
    }
}

impl Bits for Styles {
    fn bits(self) -> u8 {
        self.bit()
    }
}

impl<T: Bits> Bits for &T {
    fn bits(self) -> u8 {
        (*self).bits()
    }
}

macro_rules! binary {
    ($trait:ident, $method:ident, $op:tt, $lhs:ty => $($rhs:ty),+) => {$(
        impl $trait<$rhs> for $lhs {
            type Output = Style;

            fn $method(self, rhs: $rhs) -> Style {
                Style::from_bits(Bits::bits(self) $op Bits::bits(rhs))
            }
        }
    )+};
}

macro_rules! all_binary {
    ($trait:ident, $method:ident, $op:tt) => {
        binary!($trait, $method, $op, Style => Style, &Style, Styles, &Styles);
        binary!($trait, $method, $op, &Style => Style, &Style, Styles, &Styles);
        binary!($trait, $method, $op, Styles => Style, &Style, Styles, &Styles);
        binary!($trait, $method, $op, &Styles => Style, &Style, Styles, &Styles);
    };
}

all_binary!(BitOr, bitor, |);
all_binary!(BitAnd, bitand, &);
all_binary!(BitXor, bitxor, ^);

macro_rules! assign {
    ($trait:ident, $method:ident, $op:tt) => {
        assign!(@each $trait, $method, $op, Style, &Style, Styles, &Styles);
    };
    (@each $trait:ident, $method:ident, $op:tt, $($rhs:ty),+) => {$(
        impl $trait<$rhs> for Style {
            fn $method(&mut self, other: $rhs) {
                *self = Style::from_bits(Bits::bits(*self) $op Bits::bits(other));
            }
        }
    )+};
}

assign!(BitOrAssign, bitor_assign, |);
assign!(BitAndAssign, bitand_assign, &);
assign!(BitXorAssign, bitxor_assign, ^);

macro_rules! not {
    ($($ty:ty),+) => {$(
        impl Not for $ty {
            type Output = Style;

            fn not(self) -> Style {
                Style::from_bits(!Bits::bits(self))
            }
        }
    )+};
}

not!(Style, &Style, Styles, &Styles);
