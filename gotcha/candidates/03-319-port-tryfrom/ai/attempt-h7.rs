#[derive(Debug, PartialEq, Eq)]
pub struct Port(pub u16);

const ERR_INVALID_FORMAT: &str = "invalid port number format";
const ERR_OUT_OF_RANGE: &str = "port number out of range (must be 1..=65535)";

impl TryFrom<&str> for Port {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(ERR_INVALID_FORMAT);
        }
        for b in value.bytes() {
            if !b.is_ascii_digit() {
                return Err(ERR_INVALID_FORMAT);
            }
        }
        let n: u32 = value.parse().map_err(|_| ERR_INVALID_FORMAT)?;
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
