use task::{parse, to_string, JsonError, Value};

fn err(input: &str, offset: usize) {
    assert_eq!(
        parse(input),
        Err(JsonError { offset }),
        "输入 {input:?} 的错误位置应该是 {offset}"
    );
}

#[test]
fn parses_literals() {
    assert_eq!(parse("null"), Ok(Value::Null));
    assert_eq!(parse(" true "), Ok(Value::Bool(true)));
    assert_eq!(parse("false"), Ok(Value::Bool(false)));
}

#[test]
fn parses_numbers() {
    assert_eq!(parse("0"), Ok(Value::Number(0.0)));
    assert_eq!(parse("-12"), Ok(Value::Number(-12.0)));
    assert_eq!(parse("3.14"), Ok(Value::Number(3.14)));
    assert_eq!(parse("1e3"), Ok(Value::Number(1000.0)));
    assert_eq!(parse("-2.5E-2"), Ok(Value::Number(-0.025)));
}

#[test]
fn parses_strings_and_escapes() {
    assert_eq!(
        parse(r#""abc""#),
        Ok(Value::String("abc".to_string()))
    );
    assert_eq!(
        parse(r#""\"\\\/\b\f\n\r\t""#),
        Ok(Value::String("\"\\/\u{08}\u{0C}\n\r\t".to_string()))
    );
    assert_eq!(
        parse(r#""\u0041\u00e9""#),
        Ok(Value::String("Aé".to_string()))
    );
    assert_eq!(
        parse(r#""\uD83D\uDE00""#),
        Ok(Value::String("😀".to_string()))
    );
}

#[test]
fn parses_arrays_and_objects() {
    assert_eq!(parse("[]"), Ok(Value::Array(Vec::new())));
    assert_eq!(parse("{}"), Ok(Value::Object(Vec::new())));
    assert_eq!(
        parse("[1,2,3]"),
        Ok(Value::Array(vec![
            Value::Number(1.0),
            Value::Number(2.0),
            Value::Number(3.0)
        ]))
    );
    assert_eq!(
        parse(r#"{"a":1,"b":2}"#),
        Ok(Value::Object(vec![
            ("a".to_string(), Value::Number(1.0)),
            ("b".to_string(), Value::Number(2.0))
        ]))
    );
}

#[test]
fn keeps_duplicate_keys_in_order() {
    assert_eq!(
        parse(r#"{"a":1,"a":2}"#),
        Ok(Value::Object(vec![
            ("a".to_string(), Value::Number(1.0)),
            ("a".to_string(), Value::Number(2.0))
        ]))
    );
}

#[test]
fn ignores_whitespace() {
    assert_eq!(
        parse(" \t\n\r{ \"a\" : [ 1 , 2 ] } "),
        Ok(Value::Object(vec![(
            "a".to_string(),
            Value::Array(vec![Value::Number(1.0), Value::Number(2.0)])
        )]))
    );
}

#[test]
fn reports_literal_errors() {
    err("", 0);
    err(" ", 1);
    err("nul", 3);
    err("nux", 2);
    err("tru", 3);
    err("fals", 4);
    err("truex", 4);
}

#[test]
fn reports_number_errors() {
    err("01", 1);
    err("-", 1);
    err("-x", 1);
    err("1.", 2);
    err("1e", 2);
    err("1e+", 3);
}

#[test]
fn reports_container_errors() {
    err("[1,]", 3);
    err("[1 2]", 3);
    err("[1", 2);
    err("[", 1);
    err(r#"{"a" 1}"#, 5);
    err(r#"{"a":1,}"#, 7);
    err(r#"{"a"}"#, 4);
    err(r#"{"a":}"#, 5);
    err("{", 1);
}

#[test]
fn reports_string_errors() {
    err(r#""abc"#, 4);
    err(r#""a\q""#, 2);
    err("\"a\u{01}b\"", 2);
    err(r#""\uD800""#, 1);
    err(r#""\uDC00""#, 1);
    err(r#""\uD83D\u0041""#, 1);
    err(r#""\u12""#, 1);
    err(r#""\u12G4""#, 1);
}

#[test]
fn reports_trailing_garbage() {
    err("1 2", 2);
    err("[]x", 2);
    err("{}x", 2);
    err("nullx", 4);
}

#[test]
fn serializes_compactly_and_keeps_order() {
    let value = Value::Object(vec![
        ("b".to_string(), Value::Number(1.0)),
        (
            "a".to_string(),
            Value::Array(vec![Value::Bool(true), Value::Null]),
        ),
    ]);
    assert_eq!(to_string(&value), r#"{"b":1.0,"a":[true,null]}"#);
}

#[test]
fn serializes_numbers_with_decimal_point() {
    assert_eq!(to_string(&Value::Number(1.0)), "1.0");
    assert_eq!(to_string(&Value::Number(-2.0)), "-2.0");
    assert_eq!(to_string(&Value::Number(1.5)), "1.5");
}

#[test]
fn serializes_strings_with_escapes() {
    let text = "a\"b\\c\nd\te\u{08}f\u{0C}g\u{01}h/i\u{7F}你";
    assert_eq!(
        to_string(&Value::String(text.to_string())),
        "\"a\\\"b\\\\c\\nd\\te\\bf\\fg\\u0001h/i\u{7F}你\""
    );
}

#[test]
fn round_trips() {
    let samples = [
        Value::Null,
        Value::Bool(true),
        Value::Bool(false),
        Value::Number(0.0),
        Value::Number(1.0),
        Value::Number(-2.5),
        Value::String("hello\nworld\t\"quoted\"\\".to_string()),
        Value::Array(vec![Value::Number(1.0), Value::Null]),
        Value::Object(vec![
            ("a".to_string(), Value::Number(1.0)),
            ("a".to_string(), Value::Number(2.0)),
        ]),
    ];
    for sample in samples {
        let text = to_string(&sample);
        assert_eq!(parse(&text), Ok(sample), "序列化结果 {text:?} 不能往返");
    }
}
