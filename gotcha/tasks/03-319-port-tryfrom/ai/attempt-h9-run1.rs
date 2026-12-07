#[derive(Debug, PartialEq, Eq)]
pub struct Port(pub u16);

const ERR_PORT_RANGE: &'static str = "port number must be in 1..=65535";
const ERR_PORT_PARSE: &'static str = "invalid port number";

impl TryFrom<&str> for Port {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ERR_PORT_PARSE);
        }

        match value.parse::<u32>() {
            Ok(n) => Port::try_from(n),
            Err(_) => Err(ERR_PORT_PARSE),
        }
    }
}

impl TryFrom<u32> for Port {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value >= 1 && value <= u16::MAX as u32 {
            Ok(Port(value as u16))
        } else {
            Err(ERR_PORT_RANGE)
        }
    }
}
