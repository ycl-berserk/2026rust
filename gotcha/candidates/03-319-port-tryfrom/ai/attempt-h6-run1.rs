pub struct Port(pub u16);

impl Clone for Port {
    fn clone(&self) -> Self {
        Port(self.0)
    }
}

impl Copy for Port {}

impl PartialEq for Port {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for Port {}

impl std::fmt::Debug for Port {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Port({})", self.0)
    }
}

const ERR_EMPTY: &str = "port string is empty";
const ERR_NOT_NUMERIC: &str = "port string is not a valid number";
const ERR_OUT_OF_RANGE: &str = "port number out of range (valid: 1..=65535)";

fn validate(n: u32) -> Result<Port, &'static str> {
    if (1..=65535).contains(&n) {
        Ok(Port(n as u16))
    } else {
        Err(ERR_OUT_OF_RANGE)
    }
}

impl TryFrom<u32> for Port {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        validate(value)
    }
}

impl TryFrom<&str> for Port {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(ERR_EMPTY);
        }
        if !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ERR_NOT_NUMERIC);
        }
        let n: u32 = value.parse().map_err(|_| ERR_OUT_OF_RANGE)?;
        validate(n)
    }
}
