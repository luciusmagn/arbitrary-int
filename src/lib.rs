#![allow(unused_imports)]

use num_traits::{Pow, ToPrimitive, Zero};
use std::cmp::Ordering;
use std::error::Error;
use std::fmt::{self, Alignment, Binary, Display, LowerHex, UpperHex};
use std::ops::*;
use std::str::FromStr;

pub mod error;
use error::BigIntError;

pub mod digits;
use digits::Digits;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Sign {
    Negative,
    Zero,
    Positive,
}

#[derive(Clone, Eq, Debug)]
pub struct BigInt {
    pub sign: Sign,
    pub chunks: Vec<u128>,
}

impl Default for BigInt {
    fn default() -> Self {
        Self {
            sign: Sign::Zero,
            chunks: vec![],
        }
    }
}

impl FromStr for BigInt {
    type Err = BigIntError;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

macro_rules! impl_from_int {
    ($($t:ty),*) => {
        $(impl From<$t> for BigInt {
            fn from(val: $t) -> Self {
                if val == 0 {
                    Self::new()
                } else if val > 0 {
                    Self {
                        sign: Sign::Positive,
                        chunks: vec![val as u128]
                    }
                } else {
                    Self {
                        sign: Sign::Negative,
                        chunks: vec![(-val) as u128]
                    }
                }
            }
        })*
    };
}

macro_rules! impl_from_uint {
    ($($t:ty),*) => {
        $(impl From<$t> for BigInt {
            fn from(val: $t) -> Self {
                if val == 0 {
                    Self::new()
                } else {
                    Self {
                        sign: Sign::Positive,
                        chunks: vec![val as u128]
                    }
                }
            }
        })*
    };
}

impl_from_int!(i8, i16, i32, i64, i128);
impl_from_uint!(u8, u16, u32, u64, u128);

macro_rules! impl_try_into_int {
    ($($t:ty),*) => {
        $(impl TryInto<$t> for BigInt {
            type Error = BigIntError;
            fn try_into(self) -> Result<$t, Self::Error> { todo!() }
        })*
    };
}

impl_try_into_int!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128);

impl Display for BigInt {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl Binary for BigInt {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl UpperHex for BigInt {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl LowerHex for BigInt {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl PartialEq for BigInt {
    fn eq(&self, _other: &BigInt) -> bool {
        todo!()
    }
}

macro_rules! impl_partial_eq_int {
    ($($t:ty),*) => {
        $(impl PartialEq<$t> for BigInt {
            fn eq(&self, _other: &$t) -> bool { todo!() }
        })*
    };
}

impl_partial_eq_int!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128);

impl PartialEq<&str> for BigInt {
    fn eq(&self, _other: &&str) -> bool {
        todo!()
    }
}

impl Neg for BigInt {
    type Output = Self;
    fn neg(self) -> Self::Output {
        todo!()
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, _other: &Self) -> Option<Ordering> {
        todo!()
    }
}

macro_rules! impl_partial_ord_int {
    ($($t:ty),*) => {
        $(impl PartialOrd<$t> for BigInt {
            fn partial_cmp(&self, _other: &$t) -> Option<Ordering> { todo!() }
        })*
    };
}

impl_partial_ord_int!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128);

impl PartialOrd<&str> for BigInt {
    fn partial_cmp(&self, _other: &&str) -> Option<Ordering> {
        todo!()
    }
}

macro_rules! impl_arith_ops {
    ($($trait:ident, $method:ident, $assign_trait:ident, $assign_method:ident),*) => {
        $(
            impl<T: Into<BigInt>> $trait<T> for BigInt {
                type Output = Self;
                fn $method(self, _rhs: T) -> Self::Output { todo!() }
            }

            impl<T: Into<BigInt>> $assign_trait<T> for BigInt {
                fn $assign_method(&mut self, _rhs: T) { todo!() }
            }
        )*
    };
}

impl_arith_ops!(
    Add, add, AddAssign, add_assign, Sub, sub, SubAssign, sub_assign, Mul, mul, MulAssign,
    mul_assign, Div, div, DivAssign, div_assign, Rem, rem, RemAssign, rem_assign
);

impl<T: Into<BigInt>> Pow<T> for BigInt {
    type Output = Self;
    fn pow(self, _rhs: T) -> Self::Output {
        todo!()
    }
}

macro_rules! impl_bit_ops {
    ($($trait:ident, $method:ident, $assign_trait:ident, $assign_method:ident),*) => {
        $(
            impl<T: Into<BigInt>> $trait<T> for BigInt {
                type Output = Self;
                fn $method(self, _rhs: T) -> Self::Output { todo!() }
            }

            impl<T: Into<BigInt>> $assign_trait<T> for BigInt {
                fn $assign_method(&mut self, _rhs: T) { todo!() }
            }
        )*
    };
}

impl_bit_ops!(
    BitAnd,
    bitand,
    BitAndAssign,
    bitand_assign,
    BitOr,
    bitor,
    BitOrAssign,
    bitor_assign,
    BitXor,
    bitxor,
    BitXorAssign,
    bitxor_assign,
    Shl,
    shl,
    ShlAssign,
    shl_assign,
    Shr,
    shr,
    ShrAssign,
    shr_assign
);

impl BigInt {
    pub fn new() -> BigInt {
        Self::default()
    }

    pub fn digits(&self, radix: u32) -> Digits {
        Digits::new(self, radix)
    }

    pub fn to_words(&self) -> String {
        todo!()
    }
}
