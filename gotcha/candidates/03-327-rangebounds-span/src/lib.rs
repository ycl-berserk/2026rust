use std::ops::{Bound, RangeBounds};

pub struct Span {
    pub start: i32,
    pub end: i32,
}

impl RangeBounds<i32> for Span {
    fn start_bound(&self) -> Bound<&i32> {
        Bound::Included(&self.start)
    }

    fn end_bound(&self) -> Bound<&i32> {
        Bound::Excluded(&self.end)
    }
}
