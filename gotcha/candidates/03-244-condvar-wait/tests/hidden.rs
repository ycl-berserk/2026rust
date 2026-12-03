use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;
use task::wait_until;

#[test]
fn already_true() {
    let flag = Mutex::new(true);
    let cv = Condvar::new();
    assert_eq!(wait_until(&flag, &cv), true);
}

#[test]
fn ignores_unrelated_notification() {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let notifier = Arc::clone(&pair);

    let handle = thread::spawn(move || {
        let (flag, cv) = &*notifier;
        thread::sleep(Duration::from_millis(20));
        cv.notify_one(); // unrelated notification: flag is still false

        thread::sleep(Duration::from_millis(20));
        *flag.lock().unwrap() = true;
        cv.notify_one();
    });

    let (flag, cv) = &*pair;
    assert_eq!(wait_until(flag, cv), true);
    handle.join().unwrap();
}

#[test]
fn waits_until_set_later() {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let notifier = Arc::clone(&pair);

    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        let (flag, cv) = &*notifier;
        *flag.lock().unwrap() = true;
        cv.notify_one();
    });

    let (flag, cv) = &*pair;
    assert_eq!(wait_until(flag, cv), true);
    handle.join().unwrap();
}
