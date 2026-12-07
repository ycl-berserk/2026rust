use std::mem::MaybeUninit;
use task::take;

#[test]
fn moves_value_and_reuses_allocation() {
    let b = Box::new(12345u64);
    let addr = (&*b as *const u64) as usize;
    let (v, rest) = take(b);
    assert_eq!(v, 12345u64);
    let addr2 = (&*rest as *const MaybeUninit<u64>) as usize;
    assert_eq!(addr, addr2);
}

#[test]
fn works_with_string() {
    let b = Box::new(String::from("hello"));
    let (v, rest) = take(b);
    assert_eq!(v, "hello");
    let _ = rest;
}

#[test]
fn uninit_box_is_writable() {
    let b = Box::new(7u32);
    let (v, mut rest) = take(b);
    assert_eq!(v, 7);
    rest.write(9);
}
