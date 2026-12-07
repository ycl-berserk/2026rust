#[derive(Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i32,
    pub end: i32,
}

impl std::convert::TryFrom<(i32, i32)> for Interval {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        let (start, end) = value;
        if start <= end {
            Ok(Interval { start, end })
        } else {
            Err("start must be less than or equal to end")
        }
    }
}

impl std::convert::TryFrom<[i32; 2]> for Interval {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        <Interval as std::convert::TryFrom<(i32, i32)>>::try_from((value[0], value[1]))
    }
}
