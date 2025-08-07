use std::cmp::Ordering;
use std::ops::*;

use crate::{BigInt, Sign};

impl<T: Into<BigInt>> Add<T> for BigInt {
    type Output = Self;
    fn add(self, rhs: T) -> Self::Output {
        let other = rhs.into();

        use Sign::*;
        match (&self.sign, &other.sign) {
            (Zero, _) => other,
            (_, Zero) => self,
            (Positive, Positive) | (Negative, Negative) => {
                let mut result = self.add_abs(&other);
                result.sign = self.sign; // Both same sign
                result
            }
            (Positive, Negative) => self.sub_abs(&other),
            (Negative, Positive) => other.sub_abs(&self),
        }
    }
}

impl<T: Into<BigInt>> Sub<T> for BigInt {
    type Output = Self;
    fn sub(self, rhs: T) -> Self::Output {
        self + (-rhs.into())
    }
}

impl<T: Into<BigInt>> Mul<T> for BigInt {
    type Output = Self;
    fn mul(self, rhs: T) -> Self::Output {
        let other = rhs.into();

        if self.sign == Sign::Zero || other.sign == Sign::Zero {
            return BigInt::new();
        }

        let mut result = self.mul_abs(&other);
        result.sign = if self.sign == other.sign {
            Sign::Positive
        } else {
            Sign::Negative
        };
        result
    }
}

impl<T: Into<BigInt>> Div<T> for BigInt {
    type Output = Self;
    fn div(self, rhs: T) -> Self::Output {
        let other = rhs.into();
        self.div_rem(&other).0
    }
}

impl<T: Into<BigInt>> Rem<T> for BigInt {
    type Output = Self;
    fn rem(self, rhs: T) -> Self::Output {
        let other = rhs.into();
        self.div_rem(&other).1
    }
}

// TODO: These could be deduplicated but meh
impl<T: Into<BigInt>> Shl<T> for BigInt {
    type Output = Self;
    fn shl(mut self, rhs: T) -> Self::Output {
        let shift = rhs.into();

        if self.sign == Sign::Zero || shift.sign == Sign::Zero {
            return self;
        }
        if shift.sign == Sign::Negative {
            return self >> (-shift);
        }

        // Convert shift amount to usize (panic if too large)
        let shift_bits = shift.chunks[0] as usize;
        let chunk_shift = shift_bits / 128;
        let bit_shift = shift_bits % 128;

        if chunk_shift > 0 {
            let mut new_chunks = vec![0; chunk_shift];
            new_chunks.extend(&self.chunks);
            self.chunks = new_chunks;
        }

        if bit_shift > 0 {
            let mut carry = 0u128;
            for chunk in &mut self.chunks {
                let new_carry = *chunk >> (128 - bit_shift);
                *chunk = (*chunk << bit_shift) | carry;
                carry = new_carry;
            }
            if carry != 0 {
                self.chunks.push(carry);
            }
        }

        self
    }
}

impl<T: Into<BigInt>> Shr<T> for BigInt {
    type Output = Self;
    fn shr(mut self, rhs: T) -> Self::Output {
        let shift = rhs.into();

        if self.sign == Sign::Zero || shift.sign == Sign::Zero {
            return self;
        }
        if shift.sign == Sign::Negative {
            return self << (-shift);
        }

        // Convert shift amount to usize
        let shift_bits = shift.chunks[0] as usize;
        let chunk_shift = shift_bits / 128;
        let bit_shift = shift_bits % 128;

        if chunk_shift >= self.chunks.len() {
            return BigInt::new();
        }

        self.chunks.drain(0..chunk_shift);

        if bit_shift > 0 {
            let mut carry = 0u128;
            for chunk in self.chunks.iter_mut().rev() {
                let new_carry = *chunk << (128 - bit_shift);
                *chunk = (*chunk >> bit_shift) | carry;
                carry = new_carry;
            }
        }

        self.normalize();
        self
    }
}

#[macro_export]
macro_rules! impl_assign_op {
    ($(($assign_trait:ident, $assign_method:ident, $op_trait:ident),)*) => {
        $(
            impl<T: Into<BigInt>> $assign_trait<T> for BigInt {
                fn $assign_method(&mut self, rhs: T) {
                    *self = self.clone().$op_trait(rhs);
                }
            }
        )*
    };
}

impl_assign_op! {
    (AddAssign, add_assign, add),
    (SubAssign, sub_assign, sub),
    (MulAssign, mul_assign, mul),
    (DivAssign, div_assign, div),
    (RemAssign, rem_assign, rem),
    (ShlAssign, shl_assign, shl),
    (ShrAssign, shr_assign, shr),
}

impl BigInt {
    fn add_abs(&self, other: &BigInt) -> BigInt {
        let mut result = BigInt::new();
        let mut carry = 0u128;

        let max_len = self.chunks.len().max(other.chunks.len());
        result.chunks.reserve(max_len + 1);

        for i in 0..max_len {
            let a = self.chunks.get(i).copied().unwrap_or(0);
            let b = other.chunks.get(i).copied().unwrap_or(0);

            let (sum, overflow1) = a.overflowing_add(b);
            let (sum, overflow2) = sum.overflowing_add(carry);

            result.chunks.push(sum);
            carry = (overflow1 || overflow2) as u128;
        }

        if carry != 0 {
            result.chunks.push(carry);
        }

        result.sign = Sign::Positive;
        result
    }

    fn sub_abs(&self, other: &BigInt) -> BigInt {
        if self.abs_cmp(other) == Some(Ordering::Less) {
            let mut result = other.sub_abs(self);
            result.sign = Sign::Negative;
            return result;
        }

        let mut result = BigInt::new();
        let mut borrow = 0u128;

        for i in 0..self.chunks.len() {
            let a = self.chunks[i];
            let b = other.chunks.get(i).copied().unwrap_or(0);

            let (diff, underflow1) = a.overflowing_sub(b);
            let (diff, underflow2) = diff.overflowing_sub(borrow);

            result.chunks.push(diff);
            borrow = (underflow1 || underflow2) as u128;
        }

        result.normalize();
        result
    }

    fn mul_abs(&self, other: &BigInt) -> BigInt {
        let mut result = BigInt::new();
        result
            .chunks
            .resize(self.chunks.len() + other.chunks.len(), 0);

        for i in 0..self.chunks.len() {
            let mut carry = 0u128;
            for j in 0..other.chunks.len() {
                // Full 256-bit multiplication: a * b = (high << 128) + low
                let a = self.chunks[i];
                let b = other.chunks[j];

                // Split into 64-bit halves for manual wide multiplication
                let a_low = a as u64;
                let a_high = (a >> 64) as u64;
                let b_low = b as u64;
                let b_high = (b >> 64) as u64;

                let ll = (a_low as u128) * (b_low as u128);
                let lh = (a_low as u128) * (b_high as u128);
                let hl = (a_high as u128) * (b_low as u128);
                let hh = (a_high as u128) * (b_high as u128);

                let mid = lh + hl;
                let low = ll + (mid << 64);
                let high = hh + (mid >> 64) + if low < ll { 1 } else { 0 };

                let pos = i + j;
                let (sum, overflow) = result.chunks[pos].overflowing_add(low);
                let (sum, overflow2) = sum.overflowing_add(carry);

                result.chunks[pos] = sum;
                carry = high + (overflow as u128) + (overflow2 as u128);
            }

            if carry != 0 {
                result.chunks[i + other.chunks.len()] = carry;
            }
        }

        result.normalize();
        result
    }

    pub fn div_rem(&self, divisor: &BigInt) -> (BigInt, BigInt) {
        if divisor.sign == Sign::Zero {
            panic!("division by zero");
        }
        if self.sign == Sign::Zero {
            return (BigInt::new(), BigInt::new());
        }

        let mut quotient = BigInt::new();
        let mut remainder = self.abs();
        let divisor_abs = divisor.abs();

        if remainder < divisor_abs {
            return (BigInt::new(), self.clone());
        }

        // binary lawngg division
        let shift = remainder.bits() - divisor_abs.bits();
        let mut divisor_shifted = divisor_abs << shift;

        for i in (0..=shift).rev() {
            if remainder >= divisor_shifted {
                remainder -= divisor_shifted.clone();
                quotient.set_bit(i);
            }
            divisor_shifted >>= 1;
        }

        quotient.sign = if self.sign == divisor.sign {
            Sign::Positive
        } else {
            Sign::Negative
        };
        remainder.sign = self.sign;
        remainder.normalize();

        (quotient, remainder)
    }
}
