//! 统一参数解析与用法说明。
//!
//! `Flag` 描述一个命令行参数；`parse` 按声明顺序产出每个参数的最终值，
//! `usage` 生成人类可读的用法说明。

use std::collections::HashMap;

/// 一个参数的声明。
pub struct Flag<'a> {
    /// 参数名，不含开头的 `--`，由 ASCII 字母、数字或连字符组成且唯一。
    pub name: &'a str,
    /// 是否必填。
    pub required: bool,
    /// 声明中的默认值。
    pub default: Option<&'a str>,
    /// 所属互斥组编号（同一编号内的参数互斥）。
    pub exclusive: Option<u8>,
}

/// 解析过程中可能遇到的错误。
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError<'a> {
    /// 输入了未声明的参数名。
    Unknown(&'a str),
    /// 同一参数名被显式输入了多次。
    Duplicate(&'a str),
    /// 同一互斥组内的两个参数都被显式输入。
    Conflict { earlier: &'a str, later: &'a str },
    /// 必填参数最终没有取到值。
    Missing(&'a str),
}

/// 按规则解析用户输入，返回按声明顺序排列的最终值。
pub fn parse<'a>(
    flags: &[Flag<'a>],
    provided: &[(&'a str, &'a str)],
) -> Result<Vec<Option<&'a str>>, ParseError<'a>> {
    // 名称 -> 声明位置。
    let mut by_name: HashMap<&'a str, usize> = HashMap::with_capacity(flags.len());
    for (i, flag) in flags.iter().enumerate() {
        by_name.insert(flag.name, i);
    }

    let n = flags.len();
    let mut values: Vec<Option<&'a str>> = vec![None; n];
    let mut seen: Vec<bool> = vec![false; n];
    // 已显式输入过的互斥组 -> 组内首个出现的参数名。
    let mut group_first: HashMap<u8, &'a str> = HashMap::new();

    // 1. 从左到右处理显式输入，遇到第一个错误立即返回。
    for &(name, value) in provided {
        let idx = match by_name.get(name) {
            Some(&idx) => idx,
            None => return Err(ParseError::Unknown(name)),
        };

        if seen[idx] {
            return Err(ParseError::Duplicate(name));
        }

        if let Some(group) = flags[idx].exclusive {
            if let Some(&earlier) = group_first.get(&group) {
                return Err(ParseError::Conflict {
                    earlier,
                    later: name,
                });
            }
        }

        seen[idx] = true;
        values[idx] = Some(value);
        if let Some(group) = flags[idx].exclusive {
            group_first.entry(group).or_insert(name);
        }
    }

    // 2. 显式值已全部保留，再处理默认值：有显式输入的互斥组保持 None，
    //    其余未显式传入的参数采用声明中的默认值（默认值不触发冲突）。
    for (i, flag) in flags.iter().enumerate() {
        if values[i].is_some() {
            continue;
        }
        let group_taken = match flag.exclusive {
            Some(group) => group_first.contains_key(&group),
            None => false,
        };
        if !group_taken {
            values[i] = flag.default;
        }
    }

    // 3. 必填检查：按声明顺序返回第一个缺值的必填参数。
    for (i, flag) in flags.iter().enumerate() {
        if flag.required && values[i].is_none() {
            return Err(ParseError::Missing(flag.name));
        }
    }

    Ok(values)
}

/// 按声明顺序生成用法说明，参数之间用一个空格分隔。
pub fn usage(flags: &[Flag<'_>]) -> String {
    let mut out = String::new();
    for (i, flag) in flags.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str("--");
        out.push_str(flag.name);
        out.push_str(" <VALUE>");
        if !(flag.required && flag.default.is_none()) {
            // 非必填（或有默认值）的参数用方括号包裹。
            let last = out.len() - flag.name.len() - " --".len() - " <VALUE>".len();
            let _ = last;
            // 重新拼接以保证方括号包裹整个写法。
            out.truncate(out.len() - flag.name.len() - 2 - 8);
            out.push_str("[--");
            out.push_str(flag.name);
            out.push_str(" <VALUE>]");
        }
    }
    out
}
