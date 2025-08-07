use crate::{BigInt, Sign};

pub struct Digits {
    value: BigInt,
    radix: u32,
    done: bool,
}

impl Digits {
    pub(crate) fn new(value: &BigInt, radix: u32) -> Self {
        Self {
            value: value.clone(),
            radix,
            done: value.sign == Sign::Zero,
        }
    }
}

impl Iterator for Digits {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let (quotient, remainder) = self.value.div_rem(&self.radix.into());
        let digit = remainder.try_into().unwrap();

        self.value = quotient;
        if self.value.sign == Sign::Zero {
            self.done = true;
        }

        Some(digit)
    }
}
