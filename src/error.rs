use std::error::Error;
use std::fmt::{self, Alignment, Binary, Display, LowerHex, UpperHex};

#[derive(Debug)]
pub enum BigIntError {
    NaN,
    TooLarge,
    NegativeConversion,
    ParseError(String),
}

impl Error for BigIntError {}

impl Display for BigIntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BigIntError::NaN => write!(f, "Not a Number"),
            BigIntError::TooLarge => write!(f, "Too large"),
            BigIntError::NegativeConversion => {
                write!(f, "Cannot convert negative number into unsigned")
            }
            BigIntError::ParseError(msg) => {
                write!(f, "Parse error: {msg}")
            }
        }
    }
}
