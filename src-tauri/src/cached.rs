use std::{collections::HashMap, hash::Hash, mem};

use chrono::{DateTime, TimeDelta, Utc};
use tokio::sync::{Mutex, MutexGuard};

#[derive(Debug, Clone)]
pub struct Ttl<T> {
    inner: T,
    created_at: DateTime<Utc>,
    ttl: TimeDelta,
}

impl<T> Ttl<T> {
    pub fn new(inner: T, ttl: TimeDelta) -> Self {
        Self {
            inner,
            created_at: Utc::now(),
            ttl,
        }
    }

    pub fn cached(&self) -> Option<&T> {
        if Utc::now() - self.created_at > self.ttl {
            None
        } else {
            Some(&self.inner)
        }
    }

    pub fn replace(&mut self, inner: T) -> T {
        let original = mem::replace(&mut self.inner, inner);
        self.created_at = Utc::now();
        original
    }

    pub fn invalidate(&mut self) {
        self.ttl = TimeDelta::zero();
    }
}

pub struct TtlMap<K, V> {
    inner: Mutex<HashMap<K, Ttl<V>>>,
}

impl<K, V> TtlMap<K, V> {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
        }
    }

    pub async fn lock(&self) -> MutexGuard<'_, HashMap<K, Ttl<V>>> {
        self.inner.lock().await
    }
}

impl<K: Hash + Eq, V> TtlMap<K, V> {
    pub async fn invalidate(&mut self, key: &K) {
        let mut lock = self.lock().await;
        lock.retain(|k, _| k != key);
    }
}

impl<K: Hash + Eq, V: Clone> TtlMap<K, V> {
    pub async fn get_cloned(&self, key: &K) -> Option<V> {
        let mut map = self.inner.lock().await;
        map.retain(|_, v| v.cached().is_some());
        let ttl = map.get(key);

        match ttl {
            None => None,
            Some(ttl) => ttl.cached().cloned(),
        }
    }

    pub async fn set(&mut self, key: K, value: V, ttl: TimeDelta) {
        let mut map = self.inner.lock().await;
        let cloned = value.clone();
        map.entry(key)
            .and_modify(move |ttl| {
                ttl.replace(cloned);
            })
            .or_insert_with(move || Ttl::new(value, ttl));
    }
}
