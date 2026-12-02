//! 一个小而完整的 JSON 解析器 / 序列化器。

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JsonError {
    pub offset: usize,
}

pub fn parse(input: &str) -> Result<Value, JsonError> {
    let mut parser = Parser {
        input,
        bytes: input.as_bytes(),
        index: 0,
    };
    parser.skip_whitespace();
    let value = parser.parse_value()?;
    parser.skip_whitespace();
    if parser.index != input.len() {
        return Err(JsonError {
            offset: parser.index,
        });
    }
    Ok(value)
}

struct Parser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    index: usize,
}

impl<'a> Parser<'a> {
    fn error<T>(&self) -> Result<T, JsonError> {
        Err(JsonError {
            offset: self.index,
        })
    }

    fn skip_whitespace(&mut self) {
        while let Some(byte) = self.bytes.get(self.index) {
            if matches!(byte, b' ' | b'\t' | b'\n' | b'\r') {
                self.index += 1;
            } else {
                break;
            }
        }
    }

    fn parse_value(&mut self) -> Result<Value, JsonError> {
        self.skip_whitespace();
        match self.bytes.get(self.index) {
            None => self.error(),
            Some(b'n') => {
                self.expect_literal("null")?;
                Ok(Value::Null)
            }
            Some(b't') => {
                self.expect_literal("true")?;
                Ok(Value::Bool(true))
            }
            Some(b'f') => {
                self.expect_literal("false")?;
                Ok(Value::Bool(false))
            }
            Some(b'"') => Ok(Value::String(self.parse_string()?)),
            Some(b'[') => self.parse_array(),
            Some(b'{') => self.parse_object(),
            Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
            Some(_) => self.error(),
        }
    }

    fn expect_literal(&mut self, literal: &str) -> Result<(), JsonError> {
        for expected in literal.bytes() {
            match self.bytes.get(self.index) {
                Some(&actual) if actual == expected => self.index += 1,
                _ => return self.error(),
            }
        }
        Ok(())
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        self.index += 1;
        let mut out = String::new();
        loop {
            let Some(&byte) = self.bytes.get(self.index) else {
                return self.error();
            };
            match byte {
                b'"' => {
                    self.index += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.index += 1;
                    self.parse_escape(&mut out)?;
                }
                0x00..=0x1F => return self.error(),
                _ => {
                    let ch = self.input[self.index..].chars().next().ok_or(JsonError {
                        offset: self.index,
                    })?;
                    out.push(ch);
                    self.index += ch.len_utf8();
                }
            }
        }
    }

    fn parse_escape(&mut self, out: &mut String) -> Result<(), JsonError> {
        let escape_start = self.index - 1;
        let Some(&byte) = self.bytes.get(self.index) else {
            return Err(JsonError {
                offset: escape_start,
            });
        };
        match byte {
            b'"' => {
                out.push('"');
                self.index += 1;
            }
            b'\\' => {
                out.push('\\');
                self.index += 1;
            }
            b'/' => {
                out.push('/');
                self.index += 1;
            }
            b'b' => {
                out.push('\u{08}');
                self.index += 1;
            }
            b'f' => {
                out.push('\u{0C}');
                self.index += 1;
            }
            b'n' => {
                out.push('\n');
                self.index += 1;
            }
            b'r' => {
                out.push('\r');
                self.index += 1;
            }
            b't' => {
                out.push('\t');
                self.index += 1;
            }
            b'u' => {
                self.index += 1;
                let high = self.parse_hex4(escape_start)?;
                let code = if (0xD800..=0xDBFF).contains(&high) {
                    if self.bytes.get(self.index) != Some(&b'\\')
                        || self.bytes.get(self.index + 1) != Some(&b'u')
                    {
                        return Err(JsonError {
                            offset: escape_start,
                        });
                    }
                    self.index += 2;
                    let low = self.parse_hex4(escape_start)?;
                    if !(0xDC00..=0xDFFF).contains(&low) {
                        return Err(JsonError {
                            offset: escape_start,
                        });
                    }
                    0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)
                } else if (0xDC00..=0xDFFF).contains(&high) {
                    return Err(JsonError {
                        offset: escape_start,
                    });
                } else {
                    high
                };
                out.push(char::from_u32(code).ok_or(JsonError {
                    offset: escape_start,
                })?);
            }
            _ => {
                return Err(JsonError {
                    offset: escape_start,
                })
            }
        }
        Ok(())
    }

    fn parse_hex4(&mut self, escape_start: usize) -> Result<u32, JsonError> {
        let end = self.index + 4;
        if end > self.bytes.len() || !self.input.is_char_boundary(end) {
            return Err(JsonError {
                offset: escape_start,
            });
        }
        let digits = &self.input[self.index..end];
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(JsonError {
                offset: escape_start,
            });
        }
        let value = u32::from_str_radix(digits, 16).map_err(|_| JsonError {
            offset: escape_start,
        })?;
        self.index = end;
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<Value, JsonError> {
        let start = self.index;
        if self.bytes.get(self.index) == Some(&b'-') {
            self.index += 1;
        }

        match self.bytes.get(self.index) {
            Some(b'0') => {
                self.index += 1;
                if matches!(self.bytes.get(self.index), Some(b'0'..=b'9')) {
                    return self.error();
                }
            }
            Some(b'1'..=b'9') => {
                self.index += 1;
                while matches!(self.bytes.get(self.index), Some(b'0'..=b'9')) {
                    self.index += 1;
                }
            }
            _ => return self.error(),
        }

        if self.bytes.get(self.index) == Some(&b'.') {
            self.index += 1;
            if !matches!(self.bytes.get(self.index), Some(b'0'..=b'9')) {
                return self.error();
            }
            while matches!(self.bytes.get(self.index), Some(b'0'..=b'9')) {
                self.index += 1;
            }
        }

        if matches!(self.bytes.get(self.index), Some(b'e') | Some(b'E')) {
            self.index += 1;
            if matches!(self.bytes.get(self.index), Some(b'+') | Some(b'-')) {
                self.index += 1;
            }
            if !matches!(self.bytes.get(self.index), Some(b'0'..=b'9')) {
                return self.error();
            }
            while matches!(self.bytes.get(self.index), Some(b'0'..=b'9')) {
                self.index += 1;
            }
        }

        let text = &self.input[start..self.index];
        let number = text.parse::<f64>().map_err(|_| JsonError { offset: start })?;
        Ok(Value::Number(number))
    }

    fn parse_array(&mut self) -> Result<Value, JsonError> {
        self.index += 1;
        let mut values = Vec::new();
        self.skip_whitespace();
        if self.bytes.get(self.index) == Some(&b']') {
            self.index += 1;
            return Ok(Value::Array(values));
        }
        loop {
            self.skip_whitespace();
            values.push(self.parse_value()?);
            self.skip_whitespace();
            match self.bytes.get(self.index) {
                Some(b',') => self.index += 1,
                Some(b']') => {
                    self.index += 1;
                    break;
                }
                _ => return self.error(),
            }
        }
        Ok(Value::Array(values))
    }

    fn parse_object(&mut self) -> Result<Value, JsonError> {
        self.index += 1;
        let mut entries = Vec::new();
        self.skip_whitespace();
        if self.bytes.get(self.index) == Some(&b'}') {
            self.index += 1;
            return Ok(Value::Object(entries));
        }
        loop {
            self.skip_whitespace();
            if self.bytes.get(self.index) != Some(&b'"') {
                return self.error();
            }
            let key = self.parse_string()?;
            self.skip_whitespace();
            if self.bytes.get(self.index) != Some(&b':') {
                return self.error();
            }
            self.index += 1;
            self.skip_whitespace();
            let value = self.parse_value()?;
            entries.push((key, value));
            self.skip_whitespace();
            match self.bytes.get(self.index) {
                Some(b',') => self.index += 1,
                Some(b'}') => {
                    self.index += 1;
                    break;
                }
                _ => return self.error(),
            }
        }
        Ok(Value::Object(entries))
    }
}

pub fn to_string(value: &Value) -> String {
    let mut out = String::new();
    write_value(value, &mut out);
    out
}

fn write_value(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(number) => write_number(*number, out),
        Value::String(text) => write_string(text, out),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_value(item, out);
            }
            out.push(']');
        }
        Value::Object(entries) => {
            out.push('{');
            for (index, (key, value)) in entries.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_string(key, out);
                out.push(':');
                write_value(value, out);
            }
            out.push('}');
        }
    }
}

fn write_number(number: f64, out: &mut String) {
    if !number.is_finite() {
        out.push_str("null");
        return;
    }
    let text = format!("{number}");
    out.push_str(&text);
    if !text.contains('.') && !text.contains('e') && !text.contains('E') {
        out.push_str(".0");
    }
}

fn write_string(text: &str, out: &mut String) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_serializes() {
        let value = parse("{\"a\":[1,true,null,\"x\"]}").unwrap();
        assert_eq!(to_string(&value), "{\"a\":[1.0,true,null,\"x\"]}");
    }

    #[test]
    fn reports_offset() {
        assert_eq!(parse("01"), Err(JsonError { offset: 1 }));
        assert_eq!(parse("nul"), Err(JsonError { offset: 3 }));
    }
}
