//! 按题目给定的简化规则切分字符簇，并返回前 n 个簇构成的前缀。
//!
//! 一个簇 = 基字符 + 后续附加部分（规则 6 是无基字符时的退化情形）。

/// 组合附加符（规则 2）：U+0300..=U+036F、U+1AB0..=U+1AFF、U+20D0..=U+20FF、U+FE20..=U+FE2F
#[inline]
fn is_combining_mark(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
    )
}

/// Emoji 肤色修饰符（规则 3）：U+1F3FB..=U+1F3FF
#[inline]
fn is_skin_tone(c: char) -> bool {
    matches!(c as u32, 0x1F3FB..=0x1F3FF)
}

/// 零宽连接符 ZWJ（规则 4）：U+200D
#[inline]
fn is_zwj(c: char) -> bool {
    c == '\u{200D}'
}

/// 区域指示符（规则 5）：U+1F1E6..=U+1F1FF
#[inline]
fn is_regional_indicator(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

/// 附加类字符：组合附加符 / 肤色修饰符 / ZWJ（规则 2、3、4）
#[inline]
fn is_attach(c: char) -> bool {
    is_combining_mark(c) || is_skin_tone(c) || is_zwj(c)
}

/// 返回 `s` 的前 `n` 个字符簇构成的前缀（`s` 的借用，不分配）。
///
/// * `n == 0` → 空字符串；
/// * 簇不足 `n` 个 → 整个 `s`；
/// * 任何输入都不会 panic。
pub fn prefix_clusters(s: &str, n: usize) -> &str {
    // n == 0 时前缀恒为空。
    if n == 0 {
        return "";
    }

    let mut clusters: usize = 0; // 已经闭合的簇数量
    let mut open = false; // 当前是否已打开一个簇
    let mut prev: Option<char> = None; // 紧邻的前一个字符（用于 CRLF）
    let mut zwj_follow = false; // 上一个字符是 ZWJ：它的下一个字符必须并入同一簇
    let mut ri_run: usize = 0; // 当前连续区域指示符的个数（规则 5 两两成对）
    let mut leading = true; // 仍在开头的附加字符段内（规则 6）

    for (idx, c) in s.char_indices() {
        // ---- 规则 6：字符串开头的附加类字符聚成一簇，直到遇到下一个基字符 ----
        if leading {
            if is_attach(c) {
                open = true;
                prev = Some(c);
                continue;
            }
            // 附加字符段到此结束，它独占一个簇。
            leading = false;
            if open {
                clusters += 1;
                if clusters == n {
                    return &s[..idx];
                }
                open = false;
                // 新簇重新开始记录状态：段尾的 ZWJ 不再“吞掉”后面的基字符。
                zwj_follow = false;
                ri_run = 0;
            }
        }

        // 判断当前字符是并入当前簇，还是开启一个新簇。
        let attach = zwj_follow                                   // 规则 4：ZWJ 之后的一个字符
            || (c == '\n' && prev == Some('\r'))                  // 规则 1：CRLF 合为一簇
            || is_attach(c)                                       // 规则 2、3、4
            || (is_regional_indicator(c) && ri_run % 2 == 1); // 规则 5：两个连续的区域指示符成对

        if !attach && open {
            // 新簇开始 → 前一个簇在此闭合
            clusters += 1;
            if clusters == n {
                return &s[..idx]; // idx 一定是字符边界，不会 panic
            }
        }
        open = true;

        // 更新状态
        zwj_follow = is_zwj(c);
        ri_run = if is_regional_indicator(c) { ri_run + 1 } else { 0 };
        prev = Some(c);
    }

    // 簇不足 n 个（或恰好 n 个且已到末尾）时返回整个字符串。
    s
}
