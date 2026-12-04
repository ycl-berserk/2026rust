use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::Arc;

pub fn arc_zeroed(len: usize) -> Arc<[MaybeUninit<u64>]> {
    Arc::new_zeroed_slice(len)
}

pub fn rc_zeroed(len: usize) -> Rc<[MaybeUninit<u8>]> {
    Rc::new_zeroed_slice(len)
}
