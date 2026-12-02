//! 1.86 起 `f64` 提供 `next_up` / `next_down`。

pub fn next_after(value: f64, toward_positive: bool) -> f64 {
    if toward_positive {
        value.next_up()
    } else {
        value.next_down()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_step_from_one() {
        assert_eq!(next_after(1.0, true), 1.0000000000000002);
        assert_eq!(next_after(1.0, false), 0.9999999999999999);
    }
}
