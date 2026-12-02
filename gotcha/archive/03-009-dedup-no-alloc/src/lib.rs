//! 泛型、零分配、保序去重。

pub fn dedup_stable<T: PartialEq>(values: &mut Vec<T>) {
    let mut write = 0;
    for read in 0..values.len() {
        if !values[..write].contains(&values[read]) {
            values.swap(write, read);
            write += 1;
        }
    }
    values.truncate(write);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_first_occurrence_order() {
        let mut values = vec![3, 1, 3, 2, 1, 4];
        dedup_stable(&mut values);
        assert_eq!(values, vec![3, 1, 2, 4]);
    }
}
