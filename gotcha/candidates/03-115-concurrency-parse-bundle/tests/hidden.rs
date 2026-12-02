
mod registry_tests {
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use task::Registry;

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn registry_is_send_and_sync() {
    assert_send_sync::<Registry>();
}

#[test]
fn priority_then_subscription_order() {
    let registry = Registry::new();
    let log = Arc::new(Mutex::new(Vec::new()));

    for (priority, label) in [(1, "a"), (5, "b"), (1, "c"), (5, "d"), (3, "e")] {
        let log = Arc::clone(&log);
        registry.subscribe(priority, move |_| {
            log.lock().unwrap().push(label);
        });
    }

    registry.emit(0);
    assert_eq!(*log.lock().unwrap(), vec!["b", "d", "e", "a", "c"]);
}

#[test]
fn subscribing_inside_callback_waits_for_next_emit() {
    let registry = Arc::new(Registry::new());
    let inner_calls = Arc::new(AtomicUsize::new(0));
    let subscribed = Arc::new(AtomicBool::new(false));

    {
        let registry_for_callback = Arc::clone(&registry);
        let inner_calls = Arc::clone(&inner_calls);
        let subscribed = Arc::clone(&subscribed);
        registry.subscribe(0, move |_| {
            if !subscribed.swap(true, Ordering::SeqCst) {
                let inner_calls = Arc::clone(&inner_calls);
                registry_for_callback.subscribe(0, move |_| {
                    inner_calls.fetch_add(1, Ordering::SeqCst);
                });
            }
        });
    }

    registry.emit(1);
    assert_eq!(inner_calls.load(Ordering::SeqCst), 0);

    registry.emit(2);
    assert_eq!(inner_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn unsubscribing_inside_callback_still_finishes_current_emit() {
    let registry = Arc::new(Registry::new());
    let b_calls = Arc::new(AtomicUsize::new(0));

    let b_id = {
        let b_calls = Arc::clone(&b_calls);
        registry.subscribe(0, move |_| {
            b_calls.fetch_add(1, Ordering::SeqCst);
        })
    };

    {
        let registry_for_callback = Arc::clone(&registry);
        registry.subscribe(0, move |_| registry_for_callback.unsubscribe(b_id));
    }

    registry.emit(1);
    assert_eq!(b_calls.load(Ordering::SeqCst), 1);

    registry.emit(2);
    assert_eq!(b_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn callback_can_unsubscribe_itself() {
    let registry = Arc::new(Registry::new());
    let calls = Arc::new(AtomicUsize::new(0));
    let id_slot = Arc::new(Mutex::new(None));

    {
        let registry_for_callback = Arc::clone(&registry);
        let calls = Arc::clone(&calls);
        let id_slot_for_callback = Arc::clone(&id_slot);
        let id = registry.subscribe(0, move |_| {
            calls.fetch_add(1, Ordering::SeqCst);
            if let Some(id) = *id_slot_for_callback.lock().unwrap() {
                registry_for_callback.unsubscribe(id);
            }
        });
        *id_slot.lock().unwrap() = Some(id);
    }

    registry.emit(1);
    registry.emit(2);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn recursive_emit_does_not_deadlock() {
    let registry = Arc::new(Registry::new());
    let log = Arc::new(Mutex::new(Vec::new()));
    let recursed = Arc::new(AtomicBool::new(false));

    {
        let registry_for_callback = Arc::clone(&registry);
        let log_for_callback = Arc::clone(&log);
        let recursed = Arc::clone(&recursed);
        registry.subscribe(0, move |value| {
            if !recursed.swap(true, Ordering::SeqCst) {
                registry_for_callback.emit(value + 1);
            }
            log_for_callback.lock().unwrap().push(value);
        });
    }

    {
        let log_for_callback = Arc::clone(&log);
        registry.subscribe(0, move |value| {
            log_for_callback.lock().unwrap().push(value);
        });
    }

    registry.emit(1);
    assert_eq!(*log.lock().unwrap(), vec![2, 2, 1, 1]);
}

#[test]
fn concurrent_emits_call_every_snapshot() {
    let registry = Arc::new(Registry::new());
    let calls = Arc::new(AtomicUsize::new(0));

    for _ in 0..3 {
        let calls = Arc::clone(&calls);
        registry.subscribe(0, move |_| {
            calls.fetch_add(1, Ordering::SeqCst);
        });
    }

    let mut handles = Vec::new();
    for _ in 0..4 {
        let registry = Arc::clone(&registry);
        handles.push(std::thread::spawn(move || registry.emit(7)));
    }
    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(calls.load(Ordering::SeqCst), 12);
}

#[test]
fn unknown_unsubscribe_is_noop() {
    let registry = Registry::new();
    registry.unsubscribe(999);
    registry.unsubscribe(0);
    registry.emit(1);
}

#[test]
fn negative_priorities_are_ordered() {
    let registry = Registry::new();
    let log = Arc::new(Mutex::new(Vec::new()));

    for (priority, label) in [(-5, "neg5"), (0, "zero"), (-1, "neg1"), (5, "pos5")] {
        let log = Arc::clone(&log);
        registry.subscribe(priority, move |_| {
            log.lock().unwrap().push(label);
        });
    }

    registry.emit(0);
    assert_eq!(*log.lock().unwrap(), vec!["pos5", "zero", "neg1", "neg5"]);
}

}

mod config_tests {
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
