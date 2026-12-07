#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port(pub u16);

impl TryFrom<&str> for Port {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let number: u32 = value.parse().map_err(|_| "not a number")?;
        Port::try_from(number)
    }
}

impl TryFrom<u32> for Port {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if (1..=65535).contains(&value) {
            Ok(Port(value as u16))
        } else {
            Err("port out of range")
        }
    }
}
