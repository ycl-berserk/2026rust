//! 1.91 的 `BTreeSet::extract_if(range, pred)`。

use std::collections::BTreeSet;
use std::ops::Range;

fn is_even(value: &i32) -> bool {
    value % 2 == 0
}

pub fn drain_range(
    set: &mut BTreeSet<i32>,
    lo: i32,
    hi: i32,
) -> std::collections::btree_set::ExtractIf<'_, i32, Range<i32>, fn(&i32) -> bool> {
    set.extract_if(lo..hi, is_even)
}
