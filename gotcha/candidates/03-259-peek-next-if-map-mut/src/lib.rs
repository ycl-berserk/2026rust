use std::iter::Peekable;

pub fn next_if_map_mut<I, R, F>(iter: &mut Peekable<I>, f: F) -> Option<R>
where
    I: Iterator,
    F: FnOnce(&mut I::Item) -> Option<R>,
{
    iter.next_if_map_mut(f)
}
