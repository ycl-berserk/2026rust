use task::map_box;

#[test]
fn reuses_allocation_for_same_layout() {
    let b = Box::new(41u64);
    let addr = (&*b as *const u64) as usize;
    let mapped = map_box(b, |x| x + 1);
    assert_eq!(*mapped, 42);
    assert_eq!((&*mapped as *const u64) as usize, addr);
}

#[test]
fn different_layout_still_maps() {
    let b = Box::new(7u8);
    let mapped = map_box(b, |x| u64::from(x) * 3);
    assert_eq!(*mapped, 21);
}

#[test]
fn maps_string_to_len() {
    let b = Box::new(String::from("hello"));
    let mapped = map_box(b, |s| s.len());
    assert_eq!(*mapped, 5);
}
