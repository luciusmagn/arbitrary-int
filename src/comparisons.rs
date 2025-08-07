use std::cmp::Ordering;

use crate::{BigInt, Sign};

macro_rules! impl_partial_eq_int {
    ($($t:ty),*) => {
        $(impl PartialEq<$t> for BigInt {
            fn eq(&self, other: &$t) -> bool {
                self == &BigInt::from(*other)
            }
        })*
    };
}

impl_partial_eq_int!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128);

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        use Sign::*;

        match (&self.sign, &other.sign) {
            (Zero, Zero) => Some(Ordering::Equal),
            (Zero, Positive) | (Negative, Positive) | (Negative, Zero) => Some(Ordering::Less),
            (Positive, Zero) | (Positive, Negative) | (Zero, Negative) => Some(Ordering::Greater),
            (Positive, Positive) => self.abs_cmp(other),
            (Negative, Negative) => other.abs_cmp(self), // flip for negative numbers, hehe
        }
    }
}

macro_rules! impl_partial_ord_int {
    ($($t:ty),*) => {
        $(impl PartialOrd<$t> for BigInt {
            fn partial_cmp(&self, other: &$t) -> Option<Ordering> {
                self.partial_cmp(&BigInt::from(*other))
            }
        })*
    };
}

impl_partial_ord_int!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128);
