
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
use std::task::Waker;
use task::noop_waker;

fn assert_owned(_: Waker) {}

#[test]
fn returns_owned_waker() {
    let waker: Waker = noop_waker();
    assert_owned(waker);
}

#[test]
fn wake_is_noop() {
    let waker = noop_waker();
    waker.wake_by_ref();
    waker.wake_by_ref();
}

#[test]
fn clone_is_usable() {
    let waker = noop_waker();
    let cloned = waker.clone();
    cloned.wake();
    waker.wake_by_ref();
}

#[test]
fn can_move_into_thread() {
    let waker = noop_waker();
    let handle = std::thread::spawn(move || {
        waker.wake_by_ref();
        waker.wake();
    });
    handle.join().unwrap();
}

}

mod part3_tests {
use std::hash::{Hash, Hasher};
use task::LruCache;

struct NoCloneKey(i32);

impl PartialEq for NoCloneKey {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for NoCloneKey {}

impl Hash for NoCloneKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

#[test]
fn basic_put_get_and_eviction() {
    let mut cache = LruCache::new(2);
    assert_eq!(cache.put(NoCloneKey(1), "a"), None);
    assert_eq!(cache.put(NoCloneKey(2), "b"), None);
    assert_eq!(cache.len(), 2);

    // 访问 1，让它变成最近使用；再插入 3 应该淘汰 2。
    assert_eq!(cache.get(&NoCloneKey(1)), Some(&"a"));
    assert_eq!(cache.put(NoCloneKey(3), "c"), None);

    assert_eq!(cache.get(&NoCloneKey(2)), None);
    assert_eq!(cache.get(&NoCloneKey(1)), Some(&"a"));
    assert_eq!(cache.get(&NoCloneKey(3)), Some(&"c"));
}

#[test]
fn put_existing_returns_old_and_updates_recency() {
    let mut cache = LruCache::new(2);
    cache.put(NoCloneKey(1), "a");
    cache.put(NoCloneKey(2), "b");

    assert_eq!(cache.put(NoCloneKey(1), "A"), Some("a"));
    assert_eq!(cache.len(), 2);

    // 1 刚被更新，应该淘汰 2。
    cache.put(NoCloneKey(3), "c");
    assert_eq!(cache.get(&NoCloneKey(2)), None);
    assert_eq!(cache.get(&NoCloneKey(1)), Some(&"A"));
}

#[test]
fn peek_does_not_update_recency() {
    let mut cache = LruCache::new(2);
    cache.put(NoCloneKey(1), "a");
    cache.put(NoCloneKey(2), "b");

    assert_eq!(cache.peek(&NoCloneKey(1)), Some(&"a"));
    cache.put(NoCloneKey(3), "c");

    assert_eq!(cache.get(&NoCloneKey(1)), None);
    assert_eq!(cache.get(&NoCloneKey(2)), Some(&"b"));
}

#[test]
fn get_mut_updates_value_and_recency() {
    let mut cache = LruCache::new(2);
    cache.put(NoCloneKey(1), String::from("a"));
    cache.put(NoCloneKey(2), String::from("b"));

    if let Some(value) = cache.get_mut(&NoCloneKey(1)) {
        value.push('!');
    } else {
        panic!("key 1 应该存在");
    }

    cache.put(NoCloneKey(3), String::from("c"));
    assert_eq!(cache.get(&NoCloneKey(2)), None);
    assert_eq!(
        cache.get(&NoCloneKey(1)).map(|value| value.as_str()),
        Some("a!")
    );
}

#[test]
fn iteration_is_most_recent_first() {
    let mut cache = LruCache::new(3);
    cache.put(NoCloneKey(1), "a");
    cache.put(NoCloneKey(2), "b");
    cache.put(NoCloneKey(3), "c");

    // 顺序：3,2,1
    let keys: Vec<i32> = cache.iter().map(|(key, _)| key.0).collect();
    assert_eq!(keys, vec![3, 2, 1]);

    // 访问 1 后：1,3,2
    let _ = cache.get(&NoCloneKey(1));
    let keys: Vec<i32> = cache.iter().map(|(key, _)| key.0).collect();
    assert_eq!(keys, vec![1, 3, 2]);

    // peek 不改变顺序
    let _ = cache.peek(&NoCloneKey(2));
    let keys: Vec<i32> = cache.iter().map(|(key, _)| key.0).collect();
    assert_eq!(keys, vec![1, 3, 2]);
}

#[test]
fn capacity_zero_stores_nothing() {
    let mut cache = LruCache::new(0);
    assert_eq!(cache.capacity(), 0);
    assert_eq!(cache.len(), 0);
    assert!(cache.is_empty());

    assert_eq!(cache.put(NoCloneKey(1), "a"), Some("a"));
    assert_eq!(cache.get(&NoCloneKey(1)), None);
    assert_eq!(cache.peek(&NoCloneKey(1)), None);
    assert_eq!(cache.len(), 0);
    assert!(cache.iter().next().is_none());
}

#[test]
fn remove_and_clear() {
    let mut cache = LruCache::new(3);
    cache.put(NoCloneKey(1), "a");
    cache.put(NoCloneKey(2), "b");

    assert_eq!(cache.remove(&NoCloneKey(1)), Some("a"));
    assert_eq!(cache.remove(&NoCloneKey(1)), None);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.get(&NoCloneKey(1)), None);

    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.len(), 0);
    assert!(cache.iter().next().is_none());
}

#[test]
fn one_capacity_replaces_immediately() {
    let mut cache = LruCache::new(1);
    cache.put(NoCloneKey(1), "a");
    cache.put(NoCloneKey(2), "b");
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.get(&NoCloneKey(1)), None);
    assert_eq!(cache.get(&NoCloneKey(2)), Some(&"b"));
}

#[test]
fn many_operations_keep_invariants() {
    let mut cache = LruCache::new(4);
    for value in 0..100 {
        cache.put(NoCloneKey(value), value);
        assert!(cache.len() <= 4);
    }

    let keys: Vec<i32> = cache.iter().map(|(key, _)| key.0).collect();
    assert_eq!(keys, vec![99, 98, 97, 96]);
    for key in 96..100 {
        assert_eq!(cache.get(&NoCloneKey(key)), Some(&key));
    }
    for key in 0..96 {
        assert_eq!(cache.get(&NoCloneKey(key)), None);
    }
}

}
