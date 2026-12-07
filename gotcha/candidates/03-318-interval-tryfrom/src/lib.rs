#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i32,
    pub end: i32,
}

impl TryFrom<(i32, i32)> for Interval {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        if value.0 <= value.1 {
            Ok(Interval {
                start: value.0,
                end: value.1,
            })
        } else {
            Err("start must not exceed end")
        }
    }
}

impl TryFrom<[i32; 2]> for Interval {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        Interval::try_from((value[0], value[1]))
    }
}
