use std::ops::*;

use crate::{BigInt, Sign, impl_assign_op};

impl<T: Into<BigInt>> BitAnd<T> for BigInt {
    type Output = Self;
    fn bitand(self, rhs: T) -> Self::Output {
        self.bitwise_op(&rhs.into(), |a, b| a & b)
    }
}

impl<T: Into<BigInt>> BitOr<T> for BigInt {
    type Output = Self;
    fn bitor(self, rhs: T) -> Self::Output {
        self.bitwise_op(&rhs.into(), |a, b| a | b)
    }
}

impl<T: Into<BigInt>> BitXor<T> for BigInt {
    type Output = Self;
    fn bitxor(self, rhs: T) -> Self::Output {
        self.bitwise_op(&rhs.into(), |a, b| a ^ b)
    }
}

impl_assign_op! {
    (BitAndAssign, bitand_assign, bitand),
    (BitOrAssign, bitor_assign, bitor),
    (BitXorAssign, bitxor_assign, bitxor),
}

impl BigInt {
    fn bitwise_op<F>(&self, other: &BigInt, op: F) -> BigInt
    where
        F: Fn(u128, u128) -> u128,
    {
        let max_len = self.chunks.len().max(other.chunks.len());
        let mut result = BigInt::new();
        result.chunks.reserve(max_len);

        for i in 0..max_len {
            let a = self.chunks.get(i).copied().unwrap_or(0);
            let b = other.chunks.get(i).copied().unwrap_or(0);
            result.chunks.push(op(a, b));
        }

        result.normalize();
        if !result.chunks.is_empty() {
            result.sign = Sign::Positive;
        }
        result
    }
}
