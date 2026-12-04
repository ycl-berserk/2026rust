use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;
use task::update_and_downgrade;

struct State(u32); // no Clone/Default/Debug

#[test]
fn downgrade_is_atomic_and_blocks_waiting_writers() {
    let lock = Arc::new(RwLock::new(State(10)));
    // First check downgrade without waiting writer: try_read succeeds, try_write fails
    {
        let wg = lock.write().unwrap();
        let rg = update_and_downgrade(wg, |s| assert_eq!(s.0, 10));
        assert_eq!(rg.0, 10);
        assert!(lock.try_write().is_err());
        let r2 = lock.try_read().unwrap();
        assert_eq!(r2.0, 10);
    }

    let guard = lock.write().unwrap();

    let writer_started = Arc::new(AtomicBool::new(false));
    let writer_entered = Arc::new(AtomicBool::new(false));

    let lock2 = lock.clone();
    let ws = writer_started.clone();
    let we = writer_entered.clone();
    let handle = thread::spawn(move || {
        ws.store(true, Ordering::SeqCst);
        let mut wg = lock2.write().unwrap();
        we.store(true, Ordering::SeqCst);
        wg.0 = 999;
    });

    while !writer_started.load(Ordering::SeqCst) {
        thread::yield_now();
    }
    thread::sleep(Duration::from_millis(30));

    let rguard = update_and_downgrade(guard, |s| s.0 += 32);
    thread::sleep(Duration::from_millis(30));

    // Writer must NOT have entered during downgrade, and lock must still block try_write
    assert!(!writer_entered.load(Ordering::SeqCst));
    assert!(lock.try_write().is_err());
    assert_eq!(rguard.0, 42);
    drop(rguard);

    handle.join().unwrap();
    assert!(writer_entered.load(Ordering::SeqCst));
    assert_eq!(lock.read().unwrap().0, 999);
}
