use std::sync::Arc;
use task::map_arc;

#[test]
fn unique_reuses_allocation_for_same_layout() {
    let arc = Arc::new(5u64);
    let addr = Arc::as_ptr(&arc) as usize;
    let mapped = map_arc(arc, |x| x * 2);
    assert_eq!(*mapped, 10);
    assert_eq!(Arc::as_ptr(&mapped) as usize, addr);
}

#[test]
fn shared_keeps_original_and_reallocates() {
    let arc = Arc::new(5u64);
    let keep = Arc::clone(&arc);
    let mapped = map_arc(arc, |x| x * 2);
    assert_eq!(*mapped, 10);
    assert_eq!(*keep, 5);
    assert_ne!(Arc::as_ptr(&mapped) as usize, Arc::as_ptr(&keep) as usize);
}

#[test]
fn different_layout_still_maps() {
    let arc = Arc::new(3u8);
    let mapped = map_arc(arc, |x| String::from("v") + &x.to_string());
    assert_eq!(&*mapped, "v3");
}
