use task::RingBuffer;

fn contents<T: Copy>(buffer: &RingBuffer<T>) -> Vec<T> {
    buffer.iter().copied().collect()
}

#[test]
fn starts_empty() {
    let buffer: RingBuffer<i32> = RingBuffer::new(4);
    assert_eq!(buffer.len(), 0);
    assert!(buffer.is_empty());
    assert_eq!(buffer.iter().count(), 0);
}

#[test]
fn appends_until_full() {
    let mut buffer = RingBuffer::new(4);
    buffer.push(10);
    buffer.push(20);
    buffer.push(30);
    assert_eq!(contents(&buffer), vec![10, 20, 30]);
    assert_eq!(buffer.len(), 3);
    assert!(!buffer.is_empty());
}

#[test]
fn overwrites_oldest_when_full() {
    let mut buffer = RingBuffer::new(3);
    for value in 1..=3 {
        buffer.push(value);
    }
    assert_eq!(contents(&buffer), vec![1, 2, 3]);

    buffer.push(4);
    assert_eq!(contents(&buffer), vec![2, 3, 4]);
    assert_eq!(buffer.len(), 3);

    buffer.push(5);
    assert_eq!(contents(&buffer), vec![3, 4, 5]);

    buffer.push(6);
    buffer.push(7);
    assert_eq!(contents(&buffer), vec![5, 6, 7]);
}

#[test]
fn capacity_one() {
    let mut buffer = RingBuffer::new(1);
    buffer.push("a");
    assert_eq!(buffer.iter().copied().collect::<Vec<_>>(), vec!["a"]);
    buffer.push("b");
    assert_eq!(buffer.iter().copied().collect::<Vec<_>>(), vec!["b"]);
    buffer.push("c");
    buffer.push("d");
    assert_eq!(buffer.iter().copied().collect::<Vec<_>>(), vec!["d"]);
    assert_eq!(buffer.len(), 1);
}

#[test]
fn zero_capacity_is_a_noop() {
    let mut buffer: RingBuffer<String> = RingBuffer::new(0);
    buffer.push(String::from("x"));
    buffer.push(String::from("y"));
    assert_eq!(buffer.len(), 0);
    assert!(buffer.is_empty());
    assert_eq!(buffer.iter().count(), 0);
}

#[test]
fn works_without_clone_bound() {
    struct NoClone(i32);
    let mut buffer = RingBuffer::new(2);
    buffer.push(NoClone(1));
    buffer.push(NoClone(2));
    buffer.push(NoClone(3));
    let values: Vec<i32> = buffer.iter().map(|item| item.0).collect();
    assert_eq!(values, vec![2, 3]);
}

#[test]
fn many_wraps_keep_the_last_capacity_elements() {
    let mut buffer = RingBuffer::new(5);
    for value in 0..1_000 {
        buffer.push(value);
        assert!(buffer.len() <= 5);
    }
    assert_eq!(contents(&buffer), vec![995, 996, 997, 998, 999]);
}
