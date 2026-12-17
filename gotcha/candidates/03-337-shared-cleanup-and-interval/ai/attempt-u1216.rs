pub fn lock_both_shared(a: &std::fs::File, b: &std::fs::File) -> std::io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    match b.try_lock_shared() {
        Ok(true) => {
            let res_b = b.unlock();
            let res_a = a.unlock();
            res_b?;
            res_a?;
            Ok(true)
        }
        Ok(false) => {
            a.unlock()?;
            Ok(false)
        }
        Err(err) => {
            let _ = a.unlock();
            Err(err)
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i32,
    pub end: i32,
}

fn interval_from(start: i32, end: i32) -> Result<Interval, &'static str> {
    if start > end {
        Err("start must be less than or equal to end")
    } else {
        Ok(Interval { start, end })
    }
}

impl std::convert::TryFrom<(i32, i32)> for Interval {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        interval_from(value.0, value.1)
    }
}

impl std::convert::TryFrom<[i32; 2]> for Interval {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        interval_from(value[0], value[1])
    }
}
