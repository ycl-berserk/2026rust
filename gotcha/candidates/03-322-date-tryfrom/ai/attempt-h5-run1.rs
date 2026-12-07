pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn validate(year: i32, month: u8, day: u8) -> Result<Date, &'static str> {
    if year < 1 || year > 9999 {
        return Err("year out of range: must be in 1..=9999");
    }
    if month < 1 || month > 12 {
        return Err("month out of range: must be in 1..=12");
    }
    if day < 1 {
        return Err("day out of range: must be at least 1");
    }
    let max = days_in_month(year, month);
    if day > max {
        return Err("day out of range: not a valid day for the given month/year");
    }
    Ok(Date { year, month, day })
}

impl TryFrom<(i32, u8, u8)> for Date {
    type Error = &'static str;

    fn try_from(value: (i32, u8, u8)) -> Result<Self, Self::Error> {
        validate(value.0, value.1, value.2)
    }
}

impl TryFrom<[i32; 3]> for Date {
    type Error = &'static str;

    fn try_from(value: [i32; 3]) -> Result<Self, Self::Error> {
        let month = if value[1] < 0 || value[1] > u8::MAX as i32 {
            return Err("month out of range: must be in 1..=12");
        } else {
            value[1] as u8
        };
        let day = if value[2] < 0 || value[2] > u8::MAX as i32 {
            return Err("day out of range: must be at least 1");
        } else {
            value[2] as u8
        };
        validate(value[0], month, day)
    }
}
