fn is_even(x: &i32) -> bool {
    x % 2 == 0
}

pub fn drain_range(
    set: &mut std::collections::BTreeSet<i32>,
    lo: i32,
    hi: i32,
) -> std::collections::btree_set::ExtractIf<'_, i32, std::ops::Range<i32>, fn(&i32) -> bool> {
    // lo >= hi 时退化为等价空区间 a..a（合法且不会 panic）
    let range = if lo < hi { lo..hi } else { lo..lo };
    set.extract_if(range, is_even as fn(&i32) -> bool)
}
