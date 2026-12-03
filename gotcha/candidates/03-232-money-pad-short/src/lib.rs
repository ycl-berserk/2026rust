use std::fmt;

pub struct Money(pub i64);

fn group(mut value: u64) -> String {
    if value == 0 {
        return "0".to_string();
    }
    let mut parts = Vec::new();
    while value > 0 {
        parts.push((value % 1000) as u16);
        value /= 1000;
    }
    let mut out = String::new();
    for (index, part) in parts.iter().rev().enumerate() {
        if index > 0 {
            out.push(',');
        }
        if index == 0 {
            out.push_str(&part.to_string());
        } else {
            out.push_str(&format!("{part:03}"));
        }
    }
    out
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let negative = self.0 < 0;
        let magnitude = self.0.unsigned_abs();
        let whole = magnitude / 100;
        let fraction = magnitude % 100;
        let body = format!("{}.{fraction:02}", group(whole));

        if f.sign_aware_zero_pad() {
            f.pad_integral(!negative, "", &body)
        } else if f.sign_plus() {
            let sign = if negative { "-" } else { "+" };
            f.pad(&format!("{sign}{body}"))
        } else {
            f.pad(&format!("{}{body}", if negative { "-" } else { "" }))
        }
    }
}
