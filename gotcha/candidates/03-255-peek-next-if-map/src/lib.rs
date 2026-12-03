use std::iter::Peekable;

pub fn next_if_map<I, R, F>(iter: &mut Peekable<I>, f: F) -> Option<R>
where
    I: Iterator,
    F: FnOnce(I::Item) -> Result<R, I::Item>,
{
    iter.next_if_map(f)
}
