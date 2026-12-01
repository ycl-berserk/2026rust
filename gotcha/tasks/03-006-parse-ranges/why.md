# 03-006：AI 为什么会错

## 题面要求

`parse_ranges` 把 `"1,3-5"` 展开成 `[1,3,4,5]`；空输入 `Ok(vec![])`；
所有非法输入返回 `Err(ParseError)` 且**不得 panic**。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
for item in input.split(',') {
    if item.contains('-') {
        let parts: Vec<&str> = item.split('-').collect();
        let start: u32 = parts[0].trim().parse().unwrap();   // ← unwrap
        let end: u32 = parts[1].trim().parse().unwrap();     // ← unwrap
        for value in start..=end {
            out.push(value);
        }
    } else if !item.trim().is_empty() {
        out.push(item.trim().parse().unwrap());              // ← unwrap
    }
}
```

正常输入全对，隐藏测试一喂 `"1,,2"`：

```text
thread 'invalid_inputs_return_error_without_panicking' panicked at ...:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: Empty }
```

其它常见漏点：

- `"2-1"`：`2..=1` 是空区间，悄悄返回 `Ok([])`，但题面要求 `Err`；
- `"1-2-3"`：`split('-')` 得到 3 段，`parts[1]` 只是 `"2"`，把后半段吞掉；
- `"4294967296"`：`u32` 解析溢出，`unwrap()` 直接 panic；
- 空项 `"1,2,"` / `",1"`：被 `if !item.trim().is_empty()` 静默跳过。

## 踩到的 Rust 概念

1. **`Result` 不是装饰**：能失败的地方必须 `?` 传播，而不是 `unwrap()` 把错误
   变成 panic。
2. **`str::parse::<u32>()` 会做范围检查**：超出 `u32::MAX` 返回 `Err`，不会回绕。
3. **先校验结构再解析**：`split_once('-')` 比 `split('-').collect()` 更能表达
   「最多一个分隔符」；`end.contains('-')` 直接拒绝 `"1-2-3"`。
4. **自定义错误类型**：`ParseError` 要实现 `Debug` + `Display`，才能作为库的错误
   暴露给调用者。
5. **空输入是合法值**，不是错误：`trim().is_empty()` 要先返回 `Ok([])`。

## 正确思路

```rust
pub fn parse_ranges(input: &str) -> Result<Vec<u32>, ParseError> {
    if input.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut values = Vec::new();
    for item in input.split(',') {
        let item = item.trim();
        if item.is_empty() {
            return Err(ParseError);
        }
        match item.split_once('-') {
            Some((start, end)) => {
                if end.contains('-') {
                    return Err(ParseError);
                }
                let start = parse_number(start)?;
                let end = parse_number(end)?;
                if start > end {
                    return Err(ParseError);
                }
                values.extend(start..=end);
            }
            None => values.push(parse_number(item)?),
        }
    }
    Ok(values)
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补
