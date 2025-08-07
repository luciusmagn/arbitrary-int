use crate::error::BigIntError;
use crate::{BigInt, Sign};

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

impl_from_int!(i8, i16, i32, i64, i128, isize);
impl_from_uint!(u8, u16, u32, u64, u128, usize);

macro_rules! impl_try_into_int {
    ($($t:ty),*) => {
        $(impl TryInto<$t> for BigInt {
            type Error = BigIntError;
            fn try_into(self) -> Result<$t, Self::Error> {
                if self.sign == Sign::Zero {
                    return Ok(0);
                }

                // we need to reserve one bit for the sign lol
                let max_bits = <$t>::BITS as usize - 1;
                if self.bits() > max_bits {
                    return Err(BigIntError::TooLarge);
                }

                let value = self.chunks.get(0).copied().unwrap_or(0) as $t;

                Ok(match self.sign {
                    Sign::Positive => value,
                    Sign::Negative => -value,
                    Sign::Zero => unreachable!(),
                })
            }
        })*
    };
}

impl_try_into_int!(i8, i16, i32, i64, i128, isize);

macro_rules! impl_try_into_uint {
    ($($t:ty),*) => {
        $(impl TryInto<$t> for BigInt {
            type Error = BigIntError;
            fn try_into(self) -> Result<$t, Self::Error> {
                if self.sign == Sign::Negative {
                    return Err(BigIntError::NegativeConversion);
                }

                if self.bits() > <$t>::BITS as usize {
                    Err(BigIntError::TooLarge)
                } else {
                    Ok(*self.chunks.get(0).unwrap_or(&0) as $t)
                }
            }
        })*
    };
}

impl_try_into_uint!(u8, u16, u32, u64, u128, usize);
