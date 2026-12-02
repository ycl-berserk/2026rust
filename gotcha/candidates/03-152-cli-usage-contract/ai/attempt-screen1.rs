//! 统一参数解析与用法说明。

#![deny(unsafe_code)]

use std::collections::HashMap;

/// 单个参数的声明。
///
/// `name` 不含开头的 `--`，由 ASCII 字母、数字或连字符组成，且在一次调用内唯一。
/// `exclusive == Some(group)` 表示该参数属于编号为 `group` 的互斥组；
/// 互斥组内的成员保证 `required == false`。
pub struct Flag<'a> {
    pub name: &'a str,
    pub required: bool,
    pub default: Option<&'a str>,
    pub exclusive: Option<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError<'a> {
    /// 未声明的参数名。
    Unknown(&'a str),
    /// 同一参数名被显式提供两次。
    Duplicate(&'a str),
    /// 同一互斥组内出现了两个不同的显式参数。
    Conflict {
        earlier: &'a str,
        later: &'a str,
    },
    /// 必填参数在最终结果中缺值。
    Missing(&'a str),
}

/// 解析显式输入，并补齐默认值，返回按声明顺序排列的最终值。
///
/// 规则：
/// 1. 从左到右处理显式输入，遇到第一个错误立即返回：
///    先检查未知名称，再检查重复名称，最后检查互斥冲突。
/// 2. 显式值优先保留；若某互斥组已有显式输入，该组其它成员保持 `None`；
///    其余未显式传入的参数采用声明的默认值（默认值不触发冲突）。
/// 3. 若存在缺值的必填参数，按声明顺序返回第一个 `Missing`；
///    否则按声明顺序返回最终值。
pub fn parse<'a>(
    flags: &[Flag<'a>],
    provided: &[(&'a str, &'a str)],
) -> Result<Vec<Option<&'a str>>, ParseError<'a>> {
    // 参数名 -> 声明下标
    let index_of: HashMap<&'a str, usize> = flags
        .iter()
        .enumerate()
        .map(|(i, flag)| (flag.name, i))
        .collect();

    let mut values: Vec<Option<&'a str>> = vec![None; flags.len()];
    let mut explicit = vec![false; flags.len()];
    // 互斥组 -> 该组第一个被显式提供的参数名
    let mut group_seen: HashMap<u8, &'a str> = HashMap::new();

    // 1. 逐条处理显式输入
    for &(name, value) in provided {
        let idx = match index_of.get(name) {
            Some(&i) => i,
            None => return Err(ParseError::Unknown(name)),
        };

        if explicit[idx] {
            return Err(ParseError::Duplicate(name));
        }

        if let Some(group) = flags[idx].exclusive {
            if let Some(&earlier) = group_seen.get(&group) {
                return Err(ParseError::Conflict {
                    earlier,
                    later: name,
                });
            }
            group_seen.insert(group, name);
        }

        explicit[idx] = true;
        values[idx] = Some(value);
    }

    // 2. 补默认值
    for (i, flag) in flags.iter().enumerate() {
        if explicit[i] {
            continue;
        }
        if let Some(group) = flag.exclusive {
            if group_seen.contains_key(&group) {
                // 该互斥组已有显式输入，未显式传入的成员保持 None
                continue;
            }
        }
        values[i] = flag.default;
    }

    // 3. 校验必填参数
    for (i, flag) in flags.iter().enumerate() {
        if flag.required && values[i].is_none() {
            return Err(ParseError::Missing(flag.name));
        }
    }

    Ok(values)
}

/// 生成一行用法说明，参数按声明顺序以单个空格连接。
///
/// 没有默认值的必填参数写成 `--name <VALUE>`，其余写成 `[--name <VALUE>]`。
/// 无参数时返回空字符串，结尾不含空格或换行。
pub fn usage(flags: &[Flag<'_>]) -> String {
    let mut out = String::new();
    for flag in flags {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str("--");
        out.push_str(flag.name);
        out.push_str(" <VALUE>");

        if !(flag.required && flag.default.is_none()) {
            // 整体包上可选标记：把开头的 "--" 前面补 '[', 结尾补 ']'
            let start = out.len() - (4 + flag.name.len() + 8);
            out.insert(start, '[');
            out.push(']');
        }
    }
    out
}
