use task::panic_message;

#[test]
fn no_panic() {
    assert_eq!(panic_message(|| {}), None);
}

#[test]
fn static_str_payload() {
    assert_eq!(panic_message(|| panic!("boom")), Some("boom".to_string()));
}

#[test]
fn formatted_payload() {
    assert_eq!(
        panic_message(|| panic!("code {}", 42)),
        Some("code 42".to_string())
    );
}

#[test]
fn owned_string_payload() {
    assert_eq!(
        panic_message(|| std::panic::panic_any(String::from("owned"))),
        Some("owned".to_string())
    );
}

#[test]
fn non_string_payload() {
    assert_eq!(panic_message(|| std::panic::panic_any(123u32)), None);
}

#[test]
fn hook_still_works_after() {
    assert_eq!(panic_message(|| panic!("first")), Some("first".to_string()));
    assert_eq!(panic_message(|| panic!("second")), Some("second".to_string()));
}
