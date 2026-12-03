use std::collections::VecDeque;

pub fn retain_back<T>(deque: &mut VecDeque<T>, len: usize) {
    deque.retain_back(len);
}
