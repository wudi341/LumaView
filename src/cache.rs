//! Weighted LRU for a small working set. Cap the number of tiny entries as
//! well as their combined decoded byte count. Front is most recently used.
use std::collections::VecDeque;

#[derive(Debug)]
pub struct Cache<K, V> {
    entries: VecDeque<(K, V, usize)>,
    bytes: usize,
    budget: usize,
    max_entries: usize,
}

impl<K: Eq, V> Cache<K, V> {
    pub fn new(budget: usize, max_entries: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            bytes: 0,
            budget,
            max_entries,
        }
    }

    pub fn used(&self) -> usize {
        self.bytes
    }
    pub fn budget(&self) -> usize {
        self.budget
    }

    pub fn resize(&mut self, budget: usize) {
        self.budget = budget;
        self.trim();
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        let index = self.entries.iter().position(|(k, _, _)| k == key)?;
        if index != 0 {
            let entry = self.entries.remove(index)?;
            self.entries.push_front(entry);
        }
        self.entries.front().map(|(_, v, _)| v)
    }

    pub fn remove(&mut self, key: &K) {
        if let Some(index) = self.entries.iter().position(|(k, _, _)| k == key)
            && let Some((_, _, bytes)) = self.entries.remove(index)
        {
            self.bytes -= bytes;
        }
    }

    pub fn retain_keys(&mut self, keep: impl Fn(&K) -> bool) {
        self.entries.retain(|(key, _, bytes)| {
            if keep(key) {
                true
            } else {
                self.bytes -= bytes;
                false
            }
        });
    }

    pub fn put(&mut self, key: K, value: V, bytes: usize) {
        self.remove(&key);
        if bytes > self.budget || self.max_entries == 0 || bytes == 0 {
            return;
        }
        // Make room before adding, even when budget is usize::MAX.
        while self.bytes > self.budget - bytes {
            let Some((_, _, cost)) = self.entries.pop_back() else {
                break;
            };
            self.bytes -= cost;
        }
        self.entries.push_front((key, value, bytes));
        self.bytes += bytes;
        self.trim();
    }

    fn trim(&mut self) {
        while self.bytes > self.budget || self.entries.len() > self.max_entries {
            let Some((_, _, bytes)) = self.entries.pop_back() else {
                break;
            };
            self.bytes -= bytes;
        }
    }

    /// Release older entries after a pause without changing the hard budget.
    /// A small group of recent photos stays warm even in a large viewport.
    pub fn trim_idle(&mut self, bytes: usize, keep: usize) {
        while self.bytes > bytes && self.entries.len() > keep {
            let Some((_, _, cost)) = self.entries.pop_back() else {
                break;
            };
            self.bytes -= cost;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_trim_keeps_recent_photos_and_restores_full_capacity_on_demand() {
        let mut cache = Cache::new(64, 8);
        for n in 0..8 {
            cache.put(n, n, 8);
        }
        assert_eq!(cache.get(&1), Some(&1));
        cache.trim_idle(16, 3);
        assert_eq!(cache.used(), 24);
        for i in [1, 6, 7] {
            assert_eq!(cache.get(&i), Some(&i));
        }
        assert_eq!(cache.get(&5), None);
        cache.put(10, 10, 40);
        assert_eq!(cache.used(), 64);
        cache.trim_idle(64, 1);
        assert_eq!(cache.used(), 64);
    }
    #[test]
    fn hits_promote_and_replacement_reweights() {
        let mut cache = Cache::new(10, 3);
        cache.put(1, "one", 3);
        cache.put(2, "two", 6);
        assert_eq!(cache.get(&1), Some(&"one"));
        cache.put(3, "three", 4);
        assert!(cache.get(&2).is_none());
        assert_eq!(cache.used(), 7);
        cache.put(1, "new", 7);
        assert!(cache.get(&3).is_none());
        assert_eq!(cache.used(), 7);
        cache.put(2, "oversized", 11);
        assert_eq!(cache.used(), 7);
        cache.resize(4);
        assert_eq!(cache.used(), 0);
    }

    #[test]
    fn avoids_counter_overflow() {
        let mut cache = Cache::new(usize::MAX, 5);
        cache.put(1, "full", usize::MAX);
        cache.put(2, "next", 2);
        assert_eq!(cache.used(), 2);
        assert!(cache.get(&1).is_none());
    }

    #[test]
    fn partial_invalidation_preserves_cost_and_order() {
        let mut cache = Cache::new(8, 5);
        for key in 1..=4 {
            cache.put(key, key, 2);
        }
        cache.get(&1);
        cache.retain_keys(|key| key % 2 == 1);
        assert_eq!(cache.used(), 4);
        cache.put(5, 5, 6);
        assert_eq!(cache.used(), 8);
        assert_eq!(cache.get(&3), None);
        assert_eq!(cache.get(&1), Some(&1));
    }

    #[test]
    fn many_tiny_entries_are_bounded() {
        let mut cache = Cache::new(100, 3);
        for i in 0..1000 {
            cache.put(i, i, 1);
        }
        assert_eq!(cache.used(), 3);
        assert_eq!(cache.get(&996), None);
        assert_eq!(cache.get(&997), Some(&997));
        cache.resize(0);
        assert_eq!(cache.used(), 0);
    }
}
