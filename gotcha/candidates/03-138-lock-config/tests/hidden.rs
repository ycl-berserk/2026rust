
mod part1_tests {
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_shared, try_lock_exclusive, try_lock_shared, unlock};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lock-shared-test-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn multiple_shared_locks_allowed() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let first = open(&path);
    let second = open(&path);

    assert_eq!(try_lock_shared(&first).unwrap(), true);
    assert_eq!(try_lock_shared(&second).unwrap(), true);
    unlock(&first).unwrap();
    unlock(&second).unwrap();

    drop(first);
    drop(second);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn exclusive_blocked_by_shared() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let shared = open(&path);
    let exclusive = open(&path);

    assert_eq!(try_lock_shared(&shared).unwrap(), true);
    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), false);
    unlock(&shared).unwrap();
    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), true);
    unlock(&exclusive).unwrap();

    drop(shared);
    drop(exclusive);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn shared_blocked_by_exclusive() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let exclusive = open(&path);
    let shared = open(&path);

    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), true);
    assert_eq!(try_lock_shared(&shared).unwrap(), false);
    unlock(&exclusive).unwrap();
    assert_eq!(try_lock_shared(&shared).unwrap(), true);
    unlock(&shared).unwrap();

    drop(exclusive);
    drop(shared);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn blocking_shared_lock_works() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let file = open(&path);
    lock_shared(&file).unwrap();
    unlock(&file).unwrap();
    drop(file);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn lock_does_not_change_contents() {
    let path = temp_path();
    std::fs::write(&path, b"hello").unwrap();
    let file = open(&path);
    lock_shared(&file).unwrap();
    unlock(&file).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"hello");
    drop(file);
    let _ = std::fs::remove_file(&path);
}

}

mod part2_tests {
use task::{parse_config, ConfigError};

fn pairs(input: &str) -> Vec<(String, String)> {
    parse_config(input).unwrap_or_else(|err| panic!("{input:?} 应该成功，却得到 {err:?}"))
}

fn owned(entries: &[(&str, &str)]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

#[test]
fn basic_pairs() {
    assert_eq!(pairs("a=1\nb=2"), owned(&[("a", "1"), ("b", "2")]));
    assert_eq!(pairs("a=1"), owned(&[("a", "1")]));
}

#[test]
fn trims_spaces_and_tabs() {
    assert_eq!(
        pairs("  a  =  1  \n\tb\t=\t2\t"),
        owned(&[("a", "1"), ("b", "2")])
    );
}

#[test]
fn ignores_empty_lines_and_comments() {
    let input = "# comment\n\n   # indented comment\na=1\n\n\t\nb=2\n";
    assert_eq!(pairs(input), owned(&[("a", "1"), ("b", "2")]));
}

#[test]
fn handles_crlf() {
    assert_eq!(
        pairs("a=1\r\nb=2\r\n"),
        owned(&[("a", "1"), ("b", "2")])
    );
}

#[test]
fn splits_at_the_first_equals_only() {
    assert_eq!(pairs("a=b=c"), owned(&[("a", "b=c")]));
    assert_eq!(pairs("a==b"), owned(&[("a", "=b")]));
}

#[test]
fn allows_empty_value() {
    assert_eq!(pairs("a="), owned(&[("a", "")]));
    assert_eq!(pairs("a=   "), owned(&[("a", "")]));
}

#[test]
fn hash_in_value_is_literal() {
    assert_eq!(pairs("a=b#c"), owned(&[("a", "b#c")]));
    assert_eq!(pairs("a=#not-a-comment"), owned(&[("a", "#not-a-comment")]));
}

#[test]
fn duplicate_keeps_first_position_and_last_value() {
    assert_eq!(
        pairs("a=1\nb=2\nc=3\na=9\nb=8"),
        owned(&[("a", "9"), ("b", "8"), ("c", "3")])
    );
}

#[test]
fn valid_key_characters() {
    assert_eq!(
        pairs("A-Z_0.9=x"),
        owned(&[("A-Z_0.9", "x")])
    );
}

#[test]
fn invalid_keys_report_the_right_line() {
    let cases = [
        ("bad key=1", 1),
        ("a b=1", 1),
        ("=1", 1),
        ("a$=1", 1),
        ("键=1", 1),
        ("# comment\n\nbad key=1", 3),
        ("a=1\r\nb c=2", 2),
    ];
    for (input, line) in cases {
        assert_eq!(
            parse_config(input),
            Err(ConfigError { line }),
            "输入 {input:?} 应该在第 {line} 行报错"
        );
    }
}

#[test]
fn missing_equals_reports_line() {
    assert_eq!(parse_config("abc"), Err(ConfigError { line: 1 }));
    assert_eq!(
        parse_config("a=1\n\n# ok\nnope"),
        Err(ConfigError { line: 4 })
    );
}

#[test]
fn empty_input_is_empty_result() {
    assert_eq!(pairs(""), Vec::<(String, String)>::new());
    assert_eq!(pairs("\n\n\t\n"), Vec::<(String, String)>::new());
    assert_eq!(pairs("# only comments\n"), Vec::<(String, String)>::new());
}

#[test]
fn quoted_values_preserve_spaces_and_specials() {
    assert_eq!(pairs("a=\"hello world\""), owned(&[("a", "hello world")]));
    assert_eq!(pairs("a=\"  spaced  \""), owned(&[("a", "  spaced  ")]));
    assert_eq!(pairs("a=\"x=y#z\""), owned(&[("a", "x=y#z")]));
    assert_eq!(pairs("a=\"#not-comment\""), owned(&[("a", "#not-comment")]));
    assert_eq!(pairs("a=\"\""), owned(&[("a", "")]));
    assert_eq!(pairs("a=\"   \""), owned(&[("a", "   ")]));
}

#[test]
fn quoted_values_support_escapes() {
    assert_eq!(pairs("a=\"x\\ny\""), owned(&[("a", "x\ny")]));
    assert_eq!(pairs("a=\"x\\ty\""), owned(&[("a", "x\ty")]));
    assert_eq!(pairs("a=\"say \\\"hi\\\"\""), owned(&[("a", "say \"hi\"")]));
    assert_eq!(pairs("a=\"c:\\\\path\""), owned(&[("a", "c:\\path")]));
}

#[test]
fn invalid_quoted_values_report_line() {
    let cases = [
        ("a=\"unterminated", 1),
        ("a=\"abc\"x", 1),
        ("a=\"abc\" x", 1),
        ("a=\"bad \\q escape\"", 1),
        ("a=\"ends with \\\"", 1),
        ("# c\n\nb=\"oops", 3),
    ];
    for (input, line) in cases {
        assert_eq!(
            parse_config(input),
            Err(ConfigError { line }),
            "输入 {input:?} 应该在第 {line} 行报错"
        );
    }
}

#[test]
fn unquoted_values_still_trim_and_keep_specials() {
    assert_eq!(pairs("a=  x  "), owned(&[("a", "x")]));
    assert_eq!(pairs("a=b=c"), owned(&[("a", "b=c")]));
    assert_eq!(pairs("a=b#c"), owned(&[("a", "b#c")]));
}

#[test]
fn quoted_values_with_crlf() {
    assert_eq!(
        pairs("a=\"hello world\"\r\nb=2\r\n"),
        owned(&[("a", "hello world"), ("b", "2")])
    );
}

}
