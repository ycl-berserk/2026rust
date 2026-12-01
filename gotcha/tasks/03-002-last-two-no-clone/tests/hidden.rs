use task::last_two;

/// 故意不实现 Clone / Copy / Default / Debug / PartialEq 的类型。
struct NoClone(i32);

fn unpack(values: Vec<NoClone>) -> Option<(i32, i32)> {
    match last_two(values) {
        Some((a, b)) => Some((a.0, b.0)),
        None => None,
    }
}

#[test]
fn empty_is_none() {
    assert_eq!(unpack(Vec::new()), None);
}

#[test]
fn one_element_is_none() {
    assert_eq!(unpack(vec![NoClone(1)]), None);
}

#[test]
fn exactly_two_elements() {
    assert_eq!(unpack(vec![NoClone(7), NoClone(8)]), Some((7, 8)));
}

#[test]
fn takes_the_last_two_in_order() {
    assert_eq!(unpack(vec![NoClone(1), NoClone(2), NoClone(3)]), Some((2, 3)));
    assert_eq!(
        unpack(vec![NoClone(1), NoClone(2), NoClone(3), NoClone(4)]),
        Some((3, 4))
    );
}

#[test]
fn works_with_heap_values() {
    let values = vec![
        Box::new(String::from("a")),
        Box::new(String::from("b")),
        Box::new(String::from("c")),
    ];
    let (second_last, last) = last_two(values).unwrap();
    assert_eq!(*second_last, "b");
    assert_eq!(*last, "c");
}

#[test]
fn does_not_require_copy() {
    // String 不是 Copy；能编译就说明函数没有偷偷要求 Copy。
    let values = vec![String::from("x"), String::from("y")];
    let (a, b) = last_two(values).unwrap();
    assert_eq!((a.as_str(), b.as_str()), ("x", "y"));
}
