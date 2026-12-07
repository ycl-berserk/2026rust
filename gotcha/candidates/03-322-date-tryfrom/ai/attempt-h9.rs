#[derive(Debug, PartialEq, Eq)]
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
    if !(1..=9999).contains(&year) {
        return Err("year out of range (1..=9999)");
    }
    if !(1..=12).contains(&month) {
        return Err("month out of range (1..=12)");
    }
    if day == 0 {
        return Err("day must be at least 1");
    }
    let max_day = days_in_month(year, month);
    if day > max_day {
        return Err("day out of range for the given month");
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
        let year = value[0];
        if !(1..=12).contains(&value[1]) || !(1..=12).contains(&value[2]) && value[2] < 0 {
            return Err("month or day out of range");
        }
        if value[1] < 1 || value[1] > 12 {
            return Err("month out of range (1..=12)");
        }
        if value[2] < 1 || value[2] > 31 {
            return Err("day out of range");
        }
        validate(year, value[1] as u8, value[2] as u8)
    }
}
