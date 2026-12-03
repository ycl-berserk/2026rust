use task::{Lender, Windows};

#[test]
fn windows_of_two() {
    let data = [1, 2, 3, 4];
    let mut windows = Windows::new(&data, 2);
    assert_eq!(windows.next(), Some(&[1, 2][..]));
    assert_eq!(windows.next(), Some(&[2, 3][..]));
    assert_eq!(windows.next(), Some(&[3, 4][..]));
    assert_eq!(windows.next(), None);
}

#[test]
fn width_one() {
    let data = [10, 20, 30];
    let mut windows = Windows::new(&data, 1);
    assert_eq!(windows.next(), Some(&[10][..]));
    assert_eq!(windows.next(), Some(&[20][..]));
    assert_eq!(windows.next(), Some(&[30][..]));
    assert_eq!(windows.next(), None);
}

#[test]
fn width_too_large_or_zero() {
    let data = [1, 2, 3];
    let mut zero = Windows::new(&data, 0);
    assert_eq!(zero.next(), None);

    let mut large = Windows::new(&data, 4);
    assert_eq!(large.next(), None);
}

#[test]
fn empty_data() {
    let data: [i32; 0] = [];
    let mut windows = Windows::new(&data, 1);
    assert_eq!(windows.next(), None);
}
