use std::collections::HashMap;
use std::mem;
use std::rc::Rc;

/// One cache element.
///
/// The key is stored behind a shared handle so that the hash map and the list
/// node can refer to the very same key value without ever requiring `K: Clone`.
struct Entry<K, V> {
    key: Rc<K>,
    value: V,
    /// index of the *newer* neighbour (closer to `head`); `None` at `head`
    prev: Option<usize>,
    /// index of the *older* neighbour (closer to `tail`); `None` at `tail`
    next: Option<usize>,
}

/// An LRU cache that requires neither `K: Clone` nor `V: Clone`.
///
/// The list runs from `head` (most recently used) to `tail` (least recently
/// used); `iter()` therefore yields items from most to least recently used.
pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<Rc<K>, usize>,
    nodes: Vec<Option<Entry<K, V>>>,
    head: Option<usize>,
    tail: Option<usize>,
    /// recycled slots of `nodes`
    free: Vec<usize>,
}

impl<K: Eq + std::hash::Hash, V> LruCache<K, V> {
    /// Creates a cache with the given capacity. A capacity of `0` produces a
    /// cache that never stores anything.
    pub fn new(capacity: usize) -> LruCache<K, V> {
        LruCache {
            capacity,
            map: HashMap::new(),
            nodes: Vec::new(),
            head: None,
            tail: None,
            free: Vec::new(),
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns a reference to the value and marks the key as most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = self.map.get(key).copied()?;
        self.touch(idx);
        match self.nodes.get(idx) {
            Some(Some(entry)) => Some(&entry.value),
            _ => None,
        }
    }

    /// Returns a mutable reference to the value and marks the key as most
    /// recently used.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let idx = self.map.get(key).copied()?;
        self.touch(idx);
        match self.nodes.get_mut(idx) {
            Some(Some(entry)) => Some(&mut entry.value),
            _ => None,
        }
    }

    /// Returns a reference to the value **without** changing the recency order.
    pub fn peek(&self, key: &K) -> Option<&V> {
        let idx = self.map.get(key).copied()?;
        match self.nodes.get(idx) {
            Some(Some(entry)) => Some(&entry.value),
            _ => None,
        }
    }

    /// Inserts or replaces a value.
    ///
    /// * existing key: the value is replaced, the key becomes the most recently
    ///   used one and the old value is returned;
    /// * new key, cache not full: the entry is inserted, `None` is returned;
    /// * new key, cache full: the least recently used entry is evicted first,
    ///   then the new one is inserted and `None` is returned;
    /// * `capacity == 0`: nothing is stored and `Some(value)` is returned.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if self.capacity == 0 {
            return Some(value);
        }

        if let Some(idx) = self.map.get(&key).copied() {
            if let Some(Some(entry)) = self.nodes.get_mut(idx) {
                let old = mem::replace(&mut entry.value, value);
                self.touch(idx);
                return Some(old);
            }
            // Defensive: stale index, drop it and fall through to insertion.
            self.map.remove(&key);
        }

        if self.map.len() == self.capacity {
            if let Some(lru) = self.tail {
                self.evict(lru);
            }
        }

        let key = Rc::new(key);
        let idx = match self.free.pop() {
            Some(idx) => idx,
            None => {
                self.nodes.push(None);
                self.nodes.len() - 1
            }
        };
        self.nodes[idx] = Some(Entry {
            key: Rc::clone(&key),
            value,
            prev: None,
            next: None,
        });
        self.map.insert(key, idx);
        self.push_front(idx);
        None
    }

    /// Removes a key from the cache and returns its value.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = self.map.remove(key)?;
        self.unlink(idx);
        self.take_node(idx).map(|entry| entry.value)
    }

    /// Removes every element from the cache.
    pub fn clear(&mut self) {
        self.map.clear();
        self.nodes.clear();
        self.free.clear();
        self.head = None;
        self.tail = None;
    }

    /// Iterates from the most recently used entry to the least recently used one.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        Iter {
            cache: self,
            next: self.head,
        }
    }

    // ------------------------------------------------------------------
    // internals
    // ------------------------------------------------------------------

    /// Marks `idx` as the most recently used element.
    fn touch(&mut self, idx: usize) {
        if self.head == Some(idx) {
            return;
        }
        self.unlink(idx);
        self.push_front(idx);
    }

    /// Detaches the node at `idx` from the list (the slot keeps its data).
    fn unlink(&mut self, idx: usize) {
        let (prev, next) = match self.nodes.get(idx) {
            Some(Some(entry)) => (entry.prev, entry.next),
            _ => return,
        };

        if let Some(prev) = prev {
            if let Some(Some(node)) = self.nodes.get_mut(prev) {
                node.next = next;
            }
        } else {
            self.head = next;
        }

        if let Some(next) = next {
            if let Some(Some(node)) = self.nodes.get_mut(next) {
                node.prev = prev;
            }
        } else {
            self.tail = prev;
        }

        if let Some(Some(node)) = self.nodes.get_mut(idx) {
            node.prev = None;
            node.next = None;
        }
    }

    /// Makes the node at `idx` the head (most recently used) of the list.
    fn push_front(&mut self, idx: usize) {
        let head = self.head;
        match self.nodes.get_mut(idx) {
            Some(Some(node)) => {
                node.prev = None;
                node.next = head;
            }
            _ => return,
        }

        if let Some(head) = head {
            if let Some(Some(node)) = self.nodes.get_mut(head) {
                node.prev = Some(idx);
            }
        } else {
            self.tail = Some(idx);
        }
        self.head = Some(idx);
    }

    /// Takes the entry out of its slot and recycles the slot.
    fn take_node(&mut self, idx: usize) -> Option<Entry<K, V>> {
        let entry = self.nodes.get_mut(idx).and_then(|slot| slot.take());
        if entry.is_some() {
            self.free.push(idx);
        }
        entry
    }

    /// Unlinks and drops the least/most (any) element stored at `idx`.
    fn evict(&mut self, idx: usize) -> Option<V> {
        self.unlink(idx);
        match self.take_node(idx) {
            Some(entry) => {
                self.map.remove(&entry.key);
                Some(entry.value)
            }
            None => None,
        }
    }
}

/// Iterator over `(&K, &V)` pairs, ordered from most to least recently used.
struct Iter<'a, K, V> {
    cache: &'a LruCache<K, V>,
    next: Option<usize>,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let idx = self.next?;
        let cache = self.cache;
        let entry = match cache.nodes.get(idx) {
            Some(Some(entry)) => entry,
            _ => return None,
        };
        let item = (&*entry.key, &entry.value);
        self.next = entry.next;
        Some(item)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, None)
    }
}
