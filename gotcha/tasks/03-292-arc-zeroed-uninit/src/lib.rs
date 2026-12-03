use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::Arc;

pub fn alloc_zeroed_arc_slice(len: usize) -> Arc<[MaybeUninit<u64>]> {
    Arc::new_zeroed_slice(len)
}

pub fn alloc_zeroed_rc_block() -> Rc<MaybeUninit<[u8; 64]>> {
    Rc::new_zeroed()
}
