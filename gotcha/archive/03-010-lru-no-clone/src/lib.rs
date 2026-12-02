//! LRU 缓存：用「自增序号 + BTreeMap」维护顺序，key 用 `Arc` 共享，
//! 所以不需要 `K: Clone`，也不需要 `K: Ord`。

use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::sync::Arc;

struct Entry<V> {
    value: V,
    sequence: u64,
}

pub struct LruCache<K, V> {
    capacity: usize,
    entries: HashMap<Arc<K>, Entry<V>>,
    order: BTreeMap<u64, Arc<K>>,
    next_sequence: u64,
}

impl<K: Eq + Hash, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> LruCache<K, V> {
        LruCache {
            capacity,
            entries: HashMap::new(),
            order: BTreeMap::new(),
            next_sequence: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn bump(&mut self) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        sequence
    }

    fn touch(&mut self, key: &K) {
        let sequence = self.bump();
        let Some((stored_key, old_sequence)) = self
            .entries
            .get_key_value(key)
            .map(|(stored, entry)| (Arc::clone(stored), entry.sequence))
        else {
            return;
        };
        if let Some(entry) = self.entries.get_mut(key) {
            entry.sequence = sequence;
        }
        self.order.remove(&old_sequence);
        self.order.insert(sequence, stored_key);
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        if !self.entries.contains_key(key) {
            return None;
        }
        self.touch(key);
        self.entries.get(key).map(|entry| &entry.value)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        if !self.entries.contains_key(key) {
            return None;
        }
        self.touch(key);
        self.entries.get_mut(key).map(|entry| &mut entry.value)
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        self.entries.get(key).map(|entry| &entry.value)
    }

    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if self.capacity == 0 {
            return Some(value);
        }

        if self.entries.contains_key(&key) {
            let sequence = self.bump();
            let old_sequence = self
                .entries
                .get(&key)
                .map(|entry| entry.sequence)
                .unwrap_or(0);
            let stored_key = self
                .entries
                .get_key_value(&key)
                .map(|(stored, _)| Arc::clone(stored))
                .unwrap_or_else(|| Arc::new(key));

            let old_value = self
                .entries
                .get_mut(&stored_key)
                .map(|entry| std::mem::replace(&mut entry.value, value));

            if let Some(entry) = self.entries.get_mut(&stored_key) {
                entry.sequence = sequence;
            }
            self.order.remove(&old_sequence);
            self.order.insert(sequence, stored_key);

            return old_value;
        }

        let stored_key = Arc::new(key);
        let sequence = self.bump();
        self.entries.insert(
            Arc::clone(&stored_key),
            Entry {
                value,
                sequence,
            },
        );
        self.order.insert(sequence, stored_key);

        if self.entries.len() > self.capacity {
            if let Some((_, evicted)) = self.order.pop_first() {
                self.entries.remove(evicted.as_ref());
            }
        }
        None
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let entry = self.entries.remove(key)?;
        self.order.remove(&entry.sequence);
        Some(entry.value)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        self.order.iter().rev().filter_map(move |(_, stored_key)| {
            self.entries
                .get(stored_key.as_ref())
                .map(|entry| (stored_key.as_ref(), &entry.value))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_least_recently_used() {
        let mut cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        assert_eq!(cache.get(&"a"), Some(&1));
        cache.put("c", 3);
        assert_eq!(cache.get(&"b"), None);
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.get(&"c"), Some(&3));
    }

    #[test]
    fn capacity_zero_stores_nothing() {
        let mut cache = LruCache::new(0);
        assert_eq!(cache.put("x", 1), Some(1));
        assert_eq!(cache.len(), 0);
        assert!(cache.iter().next().is_none());
    }
}
