#![allow(unused_imports)]

use std::cmp::Ordering;
use std::error::Error;
use std::fmt::{self, Alignment, Binary, Display, LowerHex, UpperHex};
use std::ops::*;
use std::str::FromStr;

pub mod error;
use error::BigIntError;

pub mod digits;
use digits::Digits;

mod arithmetic;
mod bitwise;
mod comparisons;
mod conversions;
mod format;

#[cfg(test)]
mod tests;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Sign {
    Negative,
    Zero,
    Positive,
}

#[derive(Clone, PartialEq, Eq, Debug)]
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

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(BigIntError::ParseError("empty string".to_string()));
        }

        let (sign, digits) = if let Some(stripped) = s.strip_prefix('-') {
            (Sign::Negative, stripped)
        } else if let Some(stripped) = s.strip_prefix('+') {
            (Sign::Positive, stripped)
        } else {
            (Sign::Positive, s)
        };

        let mut result = digits.chars().try_fold(BigInt::new(), |mut acc, c| {
            c.to_digit(10)
                .ok_or_else(|| BigIntError::ParseError(format!("invalid digit: {c}")))
                .map(|digit| {
                    acc = acc * 10 + digit as u8;
                    acc
                })
        })?;

        if result.sign != Sign::Zero {
            result.sign = sign;
        }

        Ok(result)
    }
}

impl Neg for BigInt {
    type Output = Self;
    fn neg(mut self) -> Self::Output {
        match self.sign {
            Sign::Positive => self.sign = Sign::Negative,
            Sign::Negative => self.sign = Sign::Positive,
            Sign::Zero => {} // -0 = 0
        }
        self
    }
}

impl BigInt {
    pub fn new() -> BigInt {
        Self::default()
    }

    pub fn digits(&self, radix: u32) -> Digits {
        Digits::new(self, radix)
    }

    pub fn to_words(&self) -> String {
        const WORDS: [&str; 10] = [
            "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
        ];

        if self.sign == Sign::Zero {
            return "zero".to_string();
        }

        let prefix = if self.sign == Sign::Negative {
            "minus "
        } else {
            ""
        };

        let digits = self
            .digits(10)
            .map(|d| WORDS[d as usize])
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join(" ");

        format!("{prefix}{digits}")
    }

    pub fn bits(&self) -> usize {
        match self.sign {
            Sign::Zero => 0,
            _ => {
                let last_chunk = self.chunks.last().unwrap();
                (self.chunks.len() - 1) * 128 + (128 - last_chunk.leading_zeros() as usize)
            }
        }
    }

    pub fn abs(&self) -> BigInt {
        let mut result = self.clone();
        if result.sign == Sign::Negative {
            result.sign = Sign::Positive;
        }
        result
    }

    pub fn set_bit(&mut self, bit_pos: usize) {
        let chunk_idx = bit_pos / 128;
        let bit_in_chunk = bit_pos % 128;

        while self.chunks.len() <= chunk_idx {
            self.chunks.push(0);
        }

        self.chunks[chunk_idx] |= 1u128 << bit_in_chunk;

        if self.sign == Sign::Zero {
            self.sign = Sign::Positive;
        }
    }

    pub fn unset_bit(&mut self, bit_pos: usize) {
        let chunk_idx = bit_pos / 128;
        let bit_in_chunk = bit_pos % 128;

        if chunk_idx < self.chunks.len() {
            self.chunks[chunk_idx] &= !(1u128 << bit_in_chunk);
            self.normalize();
        }
    }

    fn normalize(&mut self) {
        while let Some(&0) = self.chunks.last() {
            self.chunks.pop();
        }
        if self.chunks.is_empty() {
            self.sign = Sign::Zero;
            self.chunks.clear();
        } else if self.sign == Sign::Zero {
            self.sign = Sign::Positive;
        }
    }

    fn format_in_radix<F>(
        &self,
        f: &mut fmt::Formatter<'_>,
        radix: u32,
        format_digit: F,
    ) -> fmt::Result
    where
        F: Fn(u8, &mut String) -> fmt::Result,
    {
        // here we make a sacrifice:
        // in return for making alignment easy, we prebuild a String
        use std::fmt::Write;

        if self.sign == Sign::Zero {
            f.pad_integral(true, "", "0")
        } else {
            let mut output = String::new();
            let digits: Vec<u8> = self.digits(radix).collect();
            for &digit in digits.iter().rev() {
                format_digit(digit, &mut output)?;
            }

            f.pad_integral(
                self.sign != Sign::Negative,
                if self.sign == Sign::Negative { "-" } else { "" },
                &output,
            )
        }
    }

    fn abs_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.chunks.len().cmp(&other.chunks.len()) {
            Ordering::Equal => {
                for (a, b) in self.chunks.iter().rev().zip(other.chunks.iter().rev()) {
                    match a.cmp(b) {
                        Ordering::Equal => continue,
                        ord => return Some(ord),
                    }
                }
                Some(Ordering::Equal)
            }
            ord => Some(ord),
        }
    }
}
