//! 按题目给定的简化规则切分字符簇（cluster）。

/// 组合附加符：U+0300..=U+036F、U+1AB0..=U+1AFF、U+20D0..=U+20FF、U+FE20..=U+FE2F
fn is_combining_mark(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
    )
}

/// Emoji 肤色修饰符：U+1F3FB..=U+1F3FF
fn is_skin_tone(c: char) -> bool {
    matches!(c as u32, 0x1F3FB..=0x1F3FF)
}

/// 零宽连接符 ZWJ：U+200D
fn is_zwj(c: char) -> bool {
    c == '\u{200D}'
}

/// 区域指示符：U+1F1E6..=U+1F1FF
fn is_regional_indicator(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

/// “附加类”字符：组合附加符 / 肤色修饰符 / ZWJ（规则 2、3、4）
fn is_attachment(c: char) -> bool {
    is_combining_mark(c) || is_skin_tone(c) || is_zwj(c)
}

/// 返回 `s` 的前 `n` 个字符簇组成的前缀（借用 `s`，不分配内存）。
///
/// 簇不足 `n` 个时返回整个 `s`；`n == 0` 时返回空串。
/// 对任意输入都不会 panic。
pub fn prefix_clusters(s: &str, n: usize) -> &str {
    if n == 0 {
        return "";
    }

    let mut iter = s.char_indices().peekable();
    let mut clusters: usize = 0;   // 已完成的簇数
    let mut end: usize = 0;        // 已完成簇的结束字节偏移（一定是字符边界）
    let mut leading: bool = true;  // 是否仍处于“开头附加簇”阶段（规则 6）
    let mut zwj_next: bool = false; // 上一个字符是 ZWJ，其后一个字符必须附着（规则 4）

    while let Some((idx, c)) = iter.next() {
        // 判断字符 c 是否开启一个新簇
        let starts_new = if leading {
            if is_attachment(c) {
                // 规则 6：开头的附加类字符先组成一个簇，直到下一个基字符
                clusters == 0
            } else {
                leading = false;
                true
            }
        } else {
            // 其余情况：附加类字符 / ZWJ 之后的一个字符附着到前一个簇
            clusters == 0 || !(zwj_next || is_attachment(c))
        };

        if starts_new {
            if clusters >= n {
                // 已经凑够 n 个簇，返回到此为止的前缀
                return &s[..end];
            }
            clusters += 1;
        }

        let mut last = idx + c.len_utf8();
        let mut next_zwj = is_zwj(c);

        if c == '\r' {
            // 规则 1：CRLF 两个字符算一个簇
            if iter.peek().map(|&(_, ch)| ch) == Some('\n') {
                if let Some((j, ch)) = iter.next() {
                    last = j + ch.len_utf8();
                }
                next_zwj = false;
            }
        } else if starts_new && is_regional_indicator(c) {
            // 规则 5：两个连续的区域指示符组成一个簇；落单的自成一个簇
            let next_ri = iter.peek().map(|&(_, ch)| ch);
            if next_ri.map_or(false, is_regional_indicator) {
                if let Some((j, ch)) = iter.next() {
                    last = j + ch.len_utf8();
                }
                next_zwj = false;
            }
        }

        zwj_next = next_zwj;
        end = last;
    }

    &s[..end]
}
