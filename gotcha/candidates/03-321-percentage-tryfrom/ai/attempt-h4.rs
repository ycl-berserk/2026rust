use std::convert::TryFrom;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percentage(pub u8);

const ERR_OUT_OF_RANGE: &str = "value out of range: expected 0..=100";
const ERR_INVALID_NUMBER: &str = "invalid integer literal";
const ERR_EMPTY_INPUT: &str = "empty input";

impl Percentage {
    fn from_i32(value: i32) -> Result<Self, &'static str> {
        if (0..=100).contains(&value) {
            Ok(Percentage(value as u8))
        } else {
            Err(ERR_OUT_OF_RANGE)
        }
    }
}

impl TryFrom<i32> for Percentage {
    type Error = &'static str;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        Self::from_i32(value)
    }
}

impl TryFrom<&str> for Percentage {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(ERR_EMPTY_INPUT);
        }
        let n: i32 = value.parse().map_err(|_| ERR_INVALID_NUMBER)?;
        Self::from_i32(n)
    }
}
