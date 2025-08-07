use std::fmt::{self, Binary, Display, LowerHex, Octal, UpperHex, Write};

use crate::BigInt;

impl Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.format_in_radix(f, 10, |digit, f| write!(f, "{digit}"))
    }
}

impl Binary for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.format_in_radix(f, 2, |digit, f| write!(f, "{digit:b}"))
    }
}

impl Octal for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.format_in_radix(f, 8, |digit, f| write!(f, "{digit:o}"))
    }
}

impl UpperHex for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.format_in_radix(f, 16, |digit, f| write!(f, "{digit:X}"))
    }
}

impl LowerHex for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.format_in_radix(f, 16, |digit, f| write!(f, "{digit:x}"))
    }
}
