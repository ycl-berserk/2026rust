use std::ops::Range;

pub fn substr_range(s: &str, sub: &str) -> Option<Range<usize>> {
    // 通过地址判断 sub 是否落在 s 的字节区间内
    let base = s.as_ptr() as usize;
    let p = sub.as_ptr() as usize;

    // sub 起始地址不在 s 之前（防止 usize 下溢）
    let start = p.checked_sub(base)?;
    // 防止加法溢出
    let end = start.checked_add(sub.len())?;

    // sub 的字节区间必须整体落在 s 的字节区间内
    if end > s.len() {
        return None;
    }

    // start / end 必须是 s 的字符边界（同一字节边界），内容也必须一致
    if s.get(start..end)? != sub {
        return None;
    }

    Some(start..end)
}
