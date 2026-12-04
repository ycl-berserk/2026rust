pub fn subslice_range<T>(parent: &[T], sub: &[T]) -> Option<std::ops::Range<usize>> {
    let size = std::mem::size_of::<T>();
    assert!(size != 0, "zero-sized types are not supported");

    let p_start = parent.as_ptr() as usize;
    let s_start = sub.as_ptr() as usize;

    if s_start < p_start {
        return None;
    }

    let offset = s_start - p_start;
    if offset % size != 0 {
        return None;
    }

    let start = offset / size;
    let end = start.checked_add(sub.len())?;
    if end > parent.len() {
        return None;
    }

    Some(start..end)
}
