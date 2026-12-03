use std::rc::Rc;
use task::map_rc;

#[test]
fn unique_reuses_allocation_for_same_layout() {
    let rc = Rc::new(5u64);
    let addr = Rc::as_ptr(&rc) as usize;
    let mapped = map_rc(rc, |x| x * 2);
    assert_eq!(*mapped, 10);
    assert_eq!(Rc::as_ptr(&mapped) as usize, addr);
}

#[test]
fn shared_keeps_original_and_reallocates() {
    let rc = Rc::new(5u64);
    let keep = Rc::clone(&rc);
    let mapped = map_rc(rc, |x| x * 2);
    assert_eq!(*mapped, 10);
    assert_eq!(*keep, 5);
    assert_ne!(Rc::as_ptr(&mapped) as usize, Rc::as_ptr(&keep) as usize);
}

#[test]
fn different_layout_still_maps() {
    let rc = Rc::new(3u8);
    let mapped = map_rc(rc, |x| String::from("v") + &x.to_string());
    assert_eq!(&*mapped, "v3");
}
