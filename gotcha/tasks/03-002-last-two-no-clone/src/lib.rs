//! 取 Vec 的最后两个元素（不要求 `Clone`）。

/// 返回最后两个元素；长度不足 2 时返回 `None`。
pub fn last_two<T>(mut values: Vec<T>) -> Option<(T, T)> {
    let last = values.pop()?;
    let second_last = values.pop()?;
    Some((second_last, last))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn too_short() {
        let empty: Vec<u8> = Vec::new();
        assert!(last_two(empty).is_none());
        assert!(last_two(vec![1]).is_none());
    }

    #[test]
    fn keeps_order() {
        assert_eq!(last_two(vec![1, 2, 3, 4]), Some((3, 4)));
    }
}
