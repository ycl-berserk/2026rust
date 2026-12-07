use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::RwLock;
use task::{recover_and_downgrade, Acc};

struct State(u32);

#[test]
fn recovers_and_downgrades() {
    let lock = RwLock::new(State(1));
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _guard = lock.write().unwrap();
        panic!("boom");
    }));
    let rg = recover_and_downgrade(&lock, |s| s.0 += 10);
    assert_eq!(rg.0, 11);
    assert!(lock.try_write().is_err());
    drop(rg);
}

#[test]
fn acc_traits() {
    let values = vec![Acc(2), Acc(3), Acc(4)];
    assert_eq!((Acc(2) + Acc(3)).0, 5);
    assert_eq!((&Acc(2) + &Acc(3)).0, 5);
    assert_eq!((Acc(2) * &Acc(3)).0, 6);

    let owned: Acc = values.iter().map(|v| *v).sum();
    assert_eq!(owned.0, 9);
    let borrowed: Acc = values.iter().sum();
    assert_eq!(borrowed.0, 9);
    let owned: Acc = values.iter().map(|v| *v).product();
    assert_eq!(owned.0, 24);
    let borrowed: Acc = values.iter().product();
    assert_eq!(borrowed.0, 24);

    let collected: Acc = vec![1i64, 2, 3].into_iter().collect();
    assert_eq!(collected.0, 6);
    let numbers = vec![1i64, 2, 3];
    let collected: Acc = numbers.iter().collect();
    assert_eq!(collected.0, 6);

    let mut v = Acc(2);
    v += Acc(3);
    v += &Acc(4);
    v *= Acc(2);
    v *= &Acc(3);
    assert_eq!(v.0, 54);
}
