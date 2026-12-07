#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Percentage(pub u8);

impl TryFrom<i32> for Percentage {
    type Error = &'static str;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if (0..=100).contains(&value) {
            Ok(Percentage(value as u8))
        } else {
            Err("percentage out of range")
        }
    }
}

impl TryFrom<&str> for Percentage {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let number: i32 = value.parse().map_err(|_| "not a number")?;
        Percentage::try_from(number)
    }
}
