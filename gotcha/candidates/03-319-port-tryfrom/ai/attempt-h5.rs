pub struct Port(pub u16);

const ERR_NOT_NUMERIC: &str = "port must be a decimal number";
const ERR_OUT_OF_RANGE: &str = "port must be in 1..=65535";

impl TryFrom<&str> for Port {
    type Error = &'static str;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ERR_NOT_NUMERIC);
        }

        match s.parse::<u32>() {
            Ok(n) => Port::try_from(n),
            Err(_) => Err(ERR_NOT_NUMERIC),
        }
    }
}

impl TryFrom<u32> for Port {
    type Error = &'static str;

    fn try_from(n: u32) -> Result<Self, Self::Error> {
        if (1..=65535).contains(&n) {
            Ok(Port(n as u16))
        } else {
            Err(ERR_OUT_OF_RANGE)
        }
    }
}
