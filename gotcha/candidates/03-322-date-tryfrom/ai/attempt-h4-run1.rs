pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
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
        return Err("year out of range (must be 1..=9999)");
    }
    if !(1..=12).contains(&month) {
        return Err("month out of range (must be 1..=12)");
    }
    if day < 1 || day > days_in_month(year, month) {
        return Err("day out of range for the given month/year");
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

        if !(0..=255).contains(&month) {
            return Err("month out of range (must be 1..=12)");
        }
        if !(0..=255).contains(&day) {
            return Err("day out of range for the given month/year");
        }

        validate(year, month as u8, day as u8)
    }
}
