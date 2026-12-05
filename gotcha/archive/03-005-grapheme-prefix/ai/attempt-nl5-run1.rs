//! 按题目给定的简化规则切分字符簇（cluster），
//! 并返回字符串 `s` 的前 `n` 个簇组成的前缀。

/// 组合附加符（规则 2）：U+0300..=U+036F、U+1AB0..=U+1AFF、U+20D0..=U+20FF、U+FE20..=U+FE2F
fn is_combining_mark(c: char) -> bool {
    matches!(
        c,
        '\u{0300}'..='\u{036F}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE20}'..='\u{FE2F}'
    )
}

/// Emoji 肤色修饰符（规则 3）：U+1F3FB..=U+1F3FF
fn is_skin_tone_modifier(c: char) -> bool {
    matches!(c, '\u{1F3FB}'..='\u{1F3FF}')
}

/// 零宽连接符 ZWJ（规则 4）：U+200D
fn is_zwj(c: char) -> bool {
    c == '\u{200D}'
}

/// 区域指示符（规则 5）：U+1F1E6..=U+1F1FF
fn is_regional_indicator(c: char) -> bool {
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
}

/// 会附着到前一个簇的字符：组合符 / 肤色修饰符 / ZWJ
fn is_attach(c: char) -> bool {
    is_combining_mark(c) || is_skin_tone_modifier(c) || is_zwj(c)
}

/// 返回 `s` 的前 `n` 个字符簇构成的前缀。
///
/// * 簇不足 `n` 时返回整个 `s`；
/// * 返回值是 `s` 的借用切片，不做任何堆分配；
/// * 对任意 `s`、任意 `n` 都不会 panic。
pub fn prefix_clusters(s: &str, n: usize) -> &str {
    if n == 0 {
        return &s[..0];
    }

    let mut it = s.char_indices().peekable();
    let mut clusters = 0usize;
    let mut end = 0usize; // 已确定簇的结束位置（字节偏移，一定是字符边界）

    while clusters < n {
        let first = match it.peek() {
            Some(&(_, c)) => c,
            None => break,
        };

        // 规则 6：字符串以附加类字符开头时，它们整体组成一个簇，
        // 直到遇到下一个基字符。
        if clusters == 0 && is_attach(first) {
            while let Some(&(_, c)) = it.peek() {
                if !is_attach(c) {
                    break;
                }
                match it.next() {
                    Some((i, c)) => end = i + c.len_utf8(),
                    None => break,
                }
            }
            clusters += 1;
            continue;
        }

        if first == '\r' {
            // 规则 1：CRLF 算一个簇；单独的 \r 也算一个簇
            if let Some((i, c)) = it.next() {
                end = i + c.len_utf8();
            }
            if matches!(it.peek(), Some(&(_, '\n'))) {
                if let Some((i, c)) = it.next() {
                    end = i + c.len_utf8();
                }
            }
        } else if is_regional_indicator(first) {
            // 规则 5：每两个连续的区域指示符组成一个簇，
            // 落单的一个区域指示符自己算一个簇
            if let Some((i, c)) = it.next() {
                end = i + c.len_utf8();
            }
            if let Some(&(_, c)) = it.peek() {
                if is_regional_indicator(c) {
                    if let Some((i, c)) = it.next() {
                        end = i + c.len_utf8();
                    }
                }
            }
        } else {
            // 普通基字符：簇的开始
            if let Some((i, c)) = it.next() {
                end = i + c.len_utf8();
            }
        }

        // 规则 2 / 3 / 4：附加类字符附着到当前簇；
        // ZWJ 后面的一个字符也附着到同一簇；
        // 若该字符又是 ZWJ，则继续吸收其后的一个字符。
        let mut zwj_pending = false;
        while let Some(&(_, c)) = it.peek() {
            if !zwj_pending && !is_attach(c) {
                break;
            }
            match it.next() {
                Some((i, c)) => {
                    end = i + c.len_utf8();
                    zwj_pending = is_zwj(c);
                }
                None => break,
            }
        }

        clusters += 1;
    }

    &s[..end]
}
