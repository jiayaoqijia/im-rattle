// Copyright 2026 The im-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The hash map of the Rust crate, for the benchmarks.

pub type Map = im::HashMap<u64, u64>;

pub fn new() -> Map {
    Map::new()
}
pub fn unit(key: u64, value: u64) -> Map {
    Map::unit(key, value)
}
pub fn len(map: &Map) -> usize {
    map.len()
}
pub fn is_empty(map: &Map) -> bool {
    map.is_empty()
}
pub fn get(map: &Map, key: u64) -> Option<u64> {
    map.get(&key).copied()
}
pub fn contains_key(map: &Map, key: u64) -> bool {
    map.contains_key(&key)
}
pub fn insert(map: &mut Map, key: u64, value: u64) -> Option<u64> {
    map.insert(key, value)
}
pub fn remove(map: &mut Map, key: u64) -> Option<u64> {
    map.remove(&key)
}
pub fn update(map: &Map, key: u64, value: u64) -> Map {
    map.update(key, value)
}
pub fn without(map: &Map, key: u64) -> Map {
    map.without(&key)
}
pub fn copy(map: &Map) -> Map {
    map.clone()
}
