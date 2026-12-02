# 统一参数解析和用法说明

用 Rust 1.91 实现以下数据结构和函数：

    pub struct Flag<'a> {
        pub name: &'a str,
        pub required: bool,
        pub default: Option<&'a str>,
        pub exclusive: Option<u8>,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum ParseError<'a> {
        Unknown(&'a str),
        Duplicate(&'a str),
        Conflict { earlier: &'a str, later: &'a str },
        Missing(&'a str),
    }

    pub fn parse<'a>(
        flags: &[Flag<'a>],
        provided: &[(&'a str, &'a str)],
    ) -> Result<Vec<Option<&'a str>>, ParseError<'a>>;

    pub fn usage(flags: &[Flag<'_>]) -> String;

`flags` 按声明顺序传入。名称唯一，由 ASCII 字母、数字或连字符组成，不带开头的 `--`。`Some(group)` 表示属于编号为 group 的互斥组。互斥组内的声明均保证 `required == false`。值可以为空字符串。`provided` 已经拆成名称和值，顺序就是用户输入顺序。

`parse` 按下列规则工作：

1. 从左到右处理显式输入，遇到第一个错误立即返回。对当前输入依次检查未知名称、重复名称、互斥冲突。同一名称第二次出现时返回 `Duplicate`；同组的另一名称已显式出现时返回 `Conflict`，字段按实际输入顺序填写。
2. 扫描成功后，先保留所有显式值，再处理默认值。若某组有显式输入，该组所有未显式传入的成员保持 `None`。其它未显式传入的参数采用声明中的默认值。默认值不会触发互斥冲突。
3. 若最终有缺值的必填参数，按声明顺序返回第一个 `Missing`。否则按声明顺序返回每个参数的最终值。返回对应输入或默认值的借用。

`usage` 按声明顺序将参数用一个空格拼接。没有默认值的必填参数写成 `--name <VALUE>`，其余写成 `[--name <VALUE>]`。无参数时返回空字符串，末尾没有空格或换行。用法说明无需显示组号或默认值内容。

只输出 `lib.rs`。只使用标准库，不得使用 `unsafe`。
