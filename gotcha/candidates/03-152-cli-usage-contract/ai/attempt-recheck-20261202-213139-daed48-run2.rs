//! 统一参数解析与用法说明。

/// 一个命令行参数的声明。
///
/// `name` 不含开头的 `--`，在一次调用中唯一。
/// `exclusive == Some(group)` 表示该参数属于编号为 `group` 的互斥组；
/// 互斥组内的成员保证 `required == false`。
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
    /// 输入了未声明的参数名。
    Unknown(&'a str),
    /// 同一参数名在输入中出现了第二次。
    Duplicate(&'a str),
    /// 互斥组内两个不同名称都显式出现过。
    /// `earlier` 为先出现者，`later` 为后出现者。
    Conflict {
        earlier: &'a str,
        later: &'a str,
    },
    /// 最终仍缺值的必填参数。
    Missing(&'a str),
}

/// 解析用户输入。
///
/// 返回值按声明顺序给出，每个元素是该参数的最终值（显式值或默认值），
/// 未获得值的参数为 `None`。
pub fn parse<'a>(
    flags: &[Flag<'a>],
    provided: &[(&'a str, &'a str)],
) -> Result<Vec<Option<&'a str>>, ParseError<'a>> {
    let mut values: Vec<Option<&'a str>> = vec![None; flags.len()];
    // 显式输入的参数下标，按用户输入顺序记录。
    let mut order: Vec<usize> = Vec::new();

    // 1. 从左到右处理显式输入。
    for &(name, value) in provided {
        // 1a. 未知名称。
        let idx = match flags.iter().position(|flag| flag.name == name) {
            Some(i) => i,
            None => return Err(ParseError::Unknown(name)),
        };

        // 1b. 重复名称。
        if order.contains(&idx) {
            return Err(ParseError::Duplicate(name));
        }

        // 1c. 互斥冲突：同组的另一名称已显式出现。
        if let Some(group) = flags[idx].exclusive {
            if let Some(&earlier_idx) = order
                .iter()
                .find(|&&j| flags[j].exclusive == Some(group) && j != idx)
            {
                return Err(ParseError::Conflict {
                    earlier: flags[earlier_idx].name,
                    later: name,
                });
            }
        }

        order.push(idx);
        values[idx] = Some(value);
    }

    // 2. 处理默认值：被显式使用的互斥组会压制同组其它成员。
    for i in 0..flags.len() {
        if values[i].is_some() {
            continue;
        }
        let suppressed = match flags[i].exclusive {
            Some(group) => order.iter().any(|&j| flags[j].exclusive == Some(group)),
            None => false,
        };
        if !suppressed {
            values[i] = flags[i].default;
        }
    }

    // 3. 校验必填参数，按声明顺序返回第一个缺失者。
    for i in 0..flags.len() {
        if flags[i].required && values[i].is_none() {
            return Err(ParseError::Missing(flags[i].name));
        }
    }

    Ok(values)
}

/// 生成一行用法说明：各参数声明之间以单个空格分隔，
/// 无参数时返回空字符串，末尾不含空格或换行。
pub fn usage(flags: &[Flag<'_>]) -> String {
    flags
        .iter()
        .map(|flag| {
            let spec = format!("--{} <VALUE>", flag.name);
            if flag.required && flag.default.is_none() {
                spec
            } else {
                format!("[{}]", spec)
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags() -> Vec<Flag<'static>> {
        vec![
            Flag {
                name: "config",
                required: true,
                default: None,
                exclusive: None,
            },
            Flag {
                name: "verbose",
                required: false,
                default: Some("0"),
                exclusive: None,
            },
            Flag {
                name: "fast",
                required: false,
                default: None,
                exclusive: Some(1),
            },
            Flag {
                name: "small",
                required: false,
                default: Some("yes"),
                exclusive: Some(1),
            },
        ]
    }

    #[test]
    fn unknown_flag() {
        assert_eq!(
            parse(&flags(), &[("nope", "x")]),
            Err(ParseError::Unknown("nope"))
        );
    }

    #[test]
    fn duplicate_flag() {
        assert_eq!(
            parse(&flags(), &[("config", "a"), ("config", "b")]),
            Err(ParseError::Duplicate("config"))
        );
    }

    #[test]
    fn conflict_reports_input_order() {
        assert_eq!(
            parse(&flags(), &[("small", "x"), ("fast", "y")]),
            Err(ParseError::Conflict {
                earlier: "small",
                later: "fast"
            })
        );
    }

    #[test]
    fn group_members_stay_none_when_group_used() {
        assert_eq!(
            parse(&flags(), &[("config", "c"), ("fast", "")]),
            Ok(vec![Some("c"), Some("0"), Some(""), None])
        );
    }

    #[test]
    fn defaults_apply_without_group_use() {
        assert_eq!(
            parse(&flags(), &[("config", "c")]),
            Ok(vec![Some("c"), Some("0"), None, Some("yes")])
        );
    }

    #[test]
    fn missing_required_in_declaration_order() {
        assert_eq!(parse(&flags(), &[]), Err(ParseError::Missing("config")));
    }

    #[test]
    fn usage_line() {
        assert_eq!(
            usage(&flags()),
            "--config <VALUE> [--verbose <VALUE>] [--fast <VALUE>] [--small <VALUE>]"
        );
        assert_eq!(usage(&[]), "");
    }
}
