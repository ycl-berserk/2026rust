#[inline]
pub fn next_if_map_mut<I, R, F>(
    iter: &mut std::iter::Peekable<I>,
    f: F,
) -> Option<R>
where
    I: Iterator,
    F: FnOnce(&mut I::Item) -> Option<R>,
{
    // peek_mut 直接借出窥视槽里的元素，f 的修改原地落在迭代器内部，
    // 无需克隆、也无需把元素搬出来再放回去。
    let mapped = {
        let mut peeked = iter.peek_mut()?;
        f(&mut *peeked)
    };
    // 到这里 peeked 已经放下：元素（连同 f 的修改）仍留在窥视槽中。

    match mapped {
        Some(r) => {
            // f 成功：真正消耗该元素，之后 next()/peek() 看到的是它的后继。
            let _ = iter.next();
            Some(r)
        }
        // f 失败：元素原地保留（带着 f 的修改），下次 next()/peek() 最先看到它。
        None => None,
    }
}
