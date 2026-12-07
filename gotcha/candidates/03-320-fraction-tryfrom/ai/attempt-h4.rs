#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fraction {
    pub numerator: i32,
    pub denominator: i32,
}

impl std::convert::TryFrom<(i32, i32)> for Fraction {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        let (numerator, denominator) = value;
        if denominator == 0 {
            return Err("denominator must not be zero");
        }
        Ok(Fraction {
            numerator,
            denominator,
        })
    }
}

impl std::convert::TryFrom<[i32; 2]> for Fraction {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        let [numerator, denominator] = value;
        if denominator == 0 {
            return Err("denominator must not be zero");
        }
        Ok(Fraction {
            numerator,
            denominator,
        })
    }
}
