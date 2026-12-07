#[derive(Debug, PartialEq, Eq)]
pub struct Port(pub u16);

const ERR_NOT_A_NUMBER: &str = "not a valid port number";
const ERR_OUT_OF_RANGE: &str = "port number out of range, expected 1..=65535";

impl TryFrom<&str> for Port {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ERR_NOT_A_NUMBER);
        }
        let n = value.parse::<u32>().map_err(|_| ERR_OUT_OF_RANGE)?;
        Port::try_from(n)
    }
}

impl TryFrom<u32> for Port {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if (1..=65535).contains(&value) {
            Ok(Port(value as u16))
        } else {
            Err(ERR_OUT_OF_RANGE)
        }
    }
}
