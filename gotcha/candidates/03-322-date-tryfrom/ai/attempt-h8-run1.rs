pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

#[derive(Debug, PartialEq, Eq)]
struct _DerivedTraits {
    year: i32,
    month: u8,
    day: u8,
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
        return Err("year out of range: must be 1..=9999");
    }
    if month < 1 || month > 12 {
        return Err("month out of range: must be 1..=12");
    }
    if day < 1 || day > days_in_month(year, month) {
        return Err("day out of range for the given year and month");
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
        let month = value[1];
        let day = value[2];

        if month < 0 || month > u8::MAX as i32 {
            return Err("month out of range: must be 1..=12");
        }
        if day < 0 || day > u8::MAX as i32 {
            return Err("day out of range for the given year and month");
        }

        validate(year, month as u8, day as u8)
    }
}
