#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fraction {
    pub numerator: i32,
    pub denominator: i32,
}

impl TryFrom<(i32, i32)> for Fraction {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        if value.1 == 0 {
            Err("denominator must not be zero")
        } else {
            Ok(Fraction {
                numerator: value.0,
                denominator: value.1,
            })
        }
    }
}

impl TryFrom<[i32; 2]> for Fraction {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        Fraction::try_from((value[0], value[1]))
    }
}
