pub fn subslice_range<T>(parent: &[T], sub: &[T]) -> Option<std::ops::Range<usize>> {
    parent.subslice_range(sub).map(|r| r.start..r.end)
}
