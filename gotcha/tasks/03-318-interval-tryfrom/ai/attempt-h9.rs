#[derive(Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i32,
    pub end: i32,
}

const INVALID_INTERVAL: &str = "start must be less than or equal to end";

impl TryFrom<(i32, i32)> for Interval {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        let (start, end) = value;
        if start <= end {
            Ok(Interval { start, end })
        } else {
            Err(INVALID_INTERVAL)
        }
    }
}

impl TryFrom<[i32; 2]> for Interval {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        let [start, end] = value;
        if start <= end {
            Ok(Interval { start, end })
        } else {
            Err(INVALID_INTERVAL)
        }
    }
}
