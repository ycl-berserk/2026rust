use std::collections::VecDeque;

pub fn retain_back<T>(deque: &mut VecDeque<T>, len: usize) {
    let current = deque.len();
    if len >= current {
        return;
    }
    let dropped = current - len;
    drop(deque.drain(..dropped));
}

#[cfg(test)]
mod tests {
    use super::retain_back;
    use std::collections::VecDeque;

    #[test]
    fn keeps_last_elements_in_order() {
        let mut d: VecDeque<i32> = (1..=5).collect();
        retain_back(&mut d, 2);
        assert_eq!(d.iter().copied().collect::<Vec<_>>(), vec![4, 5]);
    }

    #[test]
    fn no_op_when_len_at_least_current() {
        let mut d: VecDeque<i32> = (1..=3).collect();
        retain_back(&mut d, 3);
        assert_eq!(d.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
        retain_back(&mut d, 10);
        assert_eq!(d.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn zero_len_clears() {
        let mut d: VecDeque<String> = ["a", "b"].into_iter().map(String::from).collect();
        retain_back(&mut d, 0);
        assert!(d.is_empty());
    }

    #[test]
    fn wrapped_deque_works() {
        let mut d: VecDeque<i32> = VecDeque::with_capacity(4);
        for i in 0..6 {
            d.push_back(i);
        }
        d.pop_front();
        d.pop_front();
        assert_eq!(d.iter().copied().collect::<Vec<_>>(), vec![2, 3, 4, 5]);
        retain_back(&mut d, 1);
        assert_eq!(d.iter().copied().collect::<Vec<_>>(), vec![5]);
    }
}
