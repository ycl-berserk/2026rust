//! 统一参数解析和用法说明。

/// 单个参数的声明。
///
/// `name` 不带前导 `--`，由 ASCII 字母、数字或连字符组成，且在一次调用中唯一。
/// `Some(group)` 表示该参数属于编号为 `group` 的互斥组；
/// 同组内声明的参数保证 `required == false`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag<'a> {
    pub name: &'a str,
    pub required: bool,
    pub default: Option<&'a str>,
    pub exclusive: Option<u8>,
}

/// 解析过程中可能出现的错误。
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError<'a> {
    Unknown(&'a str),
    Duplicate(&'a str),
    Conflict { earlier: &'a str, later: &'a str },
    Missing(&'a str),
}

/// 按声明顺序解析显式输入与默认值。
///
/// 处理流程：
/// 1. 从左到右扫描 `provided`，对每一项依次检查：未知名称、重复名称、互斥冲突；
///    遇到第一个错误立即返回。
/// 2. 保留所有显式值；互斥组中已有显式输入时，该组其余成员保持 `None`；
///    其余未显式传入的参数采用声明中的默认值（默认值不触发互斥冲突）。
/// 3. 若最终有缺值的必填参数，按声明顺序返回第一个 `Missing`；
///    否则按声明顺序返回每个参数的最终值。
pub fn parse<'a>(
    flags: &[Flag<'a>],
    provided: &[(&'a str, &'a str)],
) -> Result<Vec<Option<&'a str>>, ParseError<'a>> {
    // 最终结果，按声明顺序排列。
    let mut result: Vec<Option<&'a str>> = vec![None; flags.len()];
    // 已显式出现的输入，记录 (声明下标, 用户输入的名称)，保持输入顺序。
    let mut seen: Vec<(usize, &'a str)> = Vec::new();

    for &(name, value) in provided {
        // 1) 未知名称
        let idx = match flags.iter().position(|flag| flag.name == name) {
            Some(i) => i,
            None => return Err(ParseError::Unknown(name)),
        };

        // 2) 重复名称
        if seen.iter().any(|&(i, _)| i == idx) {
            return Err(ParseError::Duplicate(name));
        }

        // 3) 互斥冲突：同组的另一名称已在更早的输入中显式出现
        if let Some(group) = flags[idx].exclusive {
            for &(earlier_idx, earlier_name) in &seen {
                if flags[earlier_idx].exclusive == Some(group) {
                    return Err(ParseError::Conflict {
                        earlier: earlier_name,
                        later: name,
                    });
                }
            }
        }

        seen.push((idx, name));
        result[idx] = Some(value);
    }

    // 处理默认值：互斥组已有显式输入时，同组其余成员保持 None。
    for (i, flag) in flags.iter().enumerate() {
        if result[i].is_some() {
            continue;
        }
        let group_taken = match flag.exclusive {
            Some(group) => seen
                .iter()
                .any(|&(j, _)| flags[j].exclusive == Some(group)),
            None => false,
        };
        if !group_taken {
            result[i] = flag.default;
        }
    }

    // 必填参数缺值检查，按声明顺序取第一个。
    for (i, flag) in flags.iter().enumerate() {
        if flag.required && result[i].is_none() {
            return Err(ParseError::Missing(flag.name));
        }
    }

    Ok(result)
}

/// 生成单行用法说明，按声明顺序以一个空格拼接。
///
/// 没有默认值的必填参数写作 `--name <VALUE>`，其余写作 `[--name <VALUE>]`。
/// 无参数时返回空字符串；结尾没有空格或换行。
pub fn usage(flags: &[Flag<'_>]) -> String {
    flags
        .iter()
        .map(|flag| {
            if flag.required && flag.default.is_none() {
                format!("--{} <VALUE>", flag.name)
            } else {
                format!("[--{} <VALUE>]", flag.name)
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}
