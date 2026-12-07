use std::ops::{
    Index, IndexMut, Range, RangeFrom, RangeFull, RangeInclusive, RangeTo,
};

pub struct Numbers(pub Vec<i32>);

impl Index<usize> for Numbers {
    type Output = i32;
    fn index(&self, index: usize) -> &i32 {
        &self.0[index]
    }
}
impl IndexMut<usize> for Numbers {
    fn index_mut(&mut self, index: usize) -> &mut i32 {
        &mut self.0[index]
    }
}

impl Index<Range<usize>> for Numbers {
    type Output = [i32];
    fn index(&self, index: Range<usize>) -> &[i32] {
        &self.0[index]
    }
}
impl IndexMut<Range<usize>> for Numbers {
    fn index_mut(&mut self, index: Range<usize>) -> &mut [i32] {
        &mut self.0[index]
    }
}

impl Index<RangeFrom<usize>> for Numbers {
    type Output = [i32];
    fn index(&self, index: RangeFrom<usize>) -> &[i32] {
        &self.0[index]
    }
}
impl IndexMut<RangeFrom<usize>> for Numbers {
    fn index_mut(&mut self, index: RangeFrom<usize>) -> &mut [i32] {
        &mut self.0[index]
    }
}

impl Index<RangeTo<usize>> for Numbers {
    type Output = [i32];
    fn index(&self, index: RangeTo<usize>) -> &[i32] {
        &self.0[index]
    }
}
impl IndexMut<RangeTo<usize>> for Numbers {
    fn index_mut(&mut self, index: RangeTo<usize>) -> &mut [i32] {
        &mut self.0[index]
    }
}

impl Index<RangeFull> for Numbers {
    type Output = [i32];
    fn index(&self, index: RangeFull) -> &[i32] {
        &self.0[index]
    }
}
impl IndexMut<RangeFull> for Numbers {
    fn index_mut(&mut self, index: RangeFull) -> &mut [i32] {
        &mut self.0[index]
    }
}

impl Index<RangeInclusive<usize>> for Numbers {
    type Output = [i32];
    fn index(&self, index: RangeInclusive<usize>) -> &[i32] {
        &self.0[index]
    }
}
impl IndexMut<RangeInclusive<usize>> for Numbers {
    fn index_mut(&mut self, index: RangeInclusive<usize>) -> &mut [i32] {
        &mut self.0[index]
    }
}
