use task::non_null_ref;

#[test]
fn points_to_same_value() {
    let value = 42u64;
    let ptr = non_null_ref(&value);
    assert_eq!(ptr.as_ptr(), &value as *const u64 as *mut u64);
    assert_eq!(unsafe { *ptr.as_ptr() }, 42);
}

#[test]
fn works_for_string() {
    let value = String::from("hello");
    let ptr = non_null_ref(&value);
    assert_eq!(ptr.as_ptr(), &value as *const String as *mut String);
}
