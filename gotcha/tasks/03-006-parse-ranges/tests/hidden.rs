use std::panic::{catch_unwind, AssertUnwindSafe};
use task::parse_ranges;

fn ok(input: &str) -> Vec<u32> {
    parse_ranges(input).unwrap_or_else(|err| panic!("{input:?} 应该解析成功，却得到 {err}"))
}

#[test]
fn single_numbers_and_ranges() {
    assert_eq!(ok("1"), vec![1]);
    assert_eq!(ok("1,2,3"), vec![1, 2, 3]);
    assert_eq!(ok("1-3"), vec![1, 2, 3]);
    assert_eq!(ok("1-3,5"), vec![1, 2, 3, 5]);
    assert_eq!(ok("3-3"), vec![3]);
    assert_eq!(ok("0"), vec![0]);
}

#[test]
fn keeps_order_and_duplicates() {
    assert_eq!(ok("1-2,2-3"), vec![1, 2, 2, 3]);
    assert_eq!(ok("5,1,5"), vec![5, 1, 5]);
    assert_eq!(ok("2,1-2"), vec![2, 1, 2]);
}

#[test]
fn empty_input_is_ok() {
    assert_eq!(ok(""), Vec::<u32>::new());
    assert_eq!(ok("   "), Vec::<u32>::new());
    assert_eq!(ok("\t\n"), Vec::<u32>::new());
}

#[test]
fn whitespace_around_items_is_ignored() {
    assert_eq!(ok(" 1 , 2-4 ,7 "), vec![1, 2, 3, 4, 7]);
    assert_eq!(ok("\t1-2\t"), vec![1, 2]);
}

#[test]
fn u32_boundaries() {
    assert_eq!(ok("4294967295"), vec![u32::MAX]);
    assert_eq!(ok("4294967295-4294967295"), vec![u32::MAX]);
    assert_eq!(ok("4294967294-4294967295"), vec![u32::MAX - 1, u32::MAX]);
}

#[test]
fn invalid_inputs_return_error_without_panicking() {
    let invalid = [
        "abc",
        "1,,2",
        "1,2,",
        ",1",
        "-1",
        "+1",
        "1-2-3",
        "2-1",
        "1 - ",
        "-",
        "1-",
        "-2",
        "4294967296",
        "1-4294967296",
        "1.5",
        "0x10",
        "  ",
    ];
    for input in invalid {
        if input == "  " {
            // 纯空白是合法的空输入，跳过。
            assert!(parse_ranges(input).is_ok());
            continue;
        }
        let result = catch_unwind(AssertUnwindSafe(|| parse_ranges(input)));
        match result {
            Ok(Err(_)) => {}
            Ok(Ok(values)) => panic!("{input:?} 应该返回错误，却得到 {values:?}"),
            Err(_) => panic!("{input:?} 解析时 panic 了"),
        }
    }
}

#[test]
fn error_type_implements_debug_and_display() {
    let err = parse_ranges("x").unwrap_err();
    assert!(!format!("{err}").is_empty());
    assert!(!format!("{err:?}").is_empty());
}
