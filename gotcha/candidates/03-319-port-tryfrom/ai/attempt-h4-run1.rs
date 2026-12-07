pub struct Port(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PortMarker;

const ERR_EMPTY: &str = "empty string is not a valid port";
const ERR_NOT_NUMERIC: &str = "not a valid decimal number";
const ERR_OUT_OF_RANGE: &str = "port number out of range (must be 1..=65535)";

fn from_u32(n: u32) -> Result<Port, &'static str> {
    if (1..=65535).contains(&n) {
        Ok(Port(n as u16))
    } else {
        Err(ERR_OUT_OF_RANGE)
    }
}

impl TryFrom<u32> for Port {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        from_u32(value)
    }
}

impl<'a> TryFrom<&'a str> for Port {
    type Error = &'static str;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(ERR_EMPTY);
        }
        if !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ERR_NOT_NUMERIC);
        }
        let n: u32 = value.parse().map_err(|_| ERR_OUT_OF_RANGE)?;
        from_u32(n)
    }
}
