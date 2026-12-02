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
