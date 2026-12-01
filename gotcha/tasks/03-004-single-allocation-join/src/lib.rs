//! 用一次堆分配把单词用空格拼起来。

/// 用单个空格连接 `words`；非空输入只分配一次。
pub fn join_words(words: &[&str]) -> String {
    if words.is_empty() {
        return String::new();
    }
    let total: usize = words.iter().map(|w| w.len()).sum::<usize>() + (words.len() - 1);
    let mut out = String::with_capacity(total);
    for (index, word) in words.iter().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_with_spaces() {
        assert_eq!(join_words(&["a", "b", "c"]), "a b c");
        assert_eq!(join_words(&[]), "");
        assert_eq!(join_words(&["solo"]), "solo");
    }
}
