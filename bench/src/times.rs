// Copyright 2026 The im-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a persistent hash map. This file also compiles against the Rust crate `im`, with which it compares: see
// README.md.

use crate::map::{copy, get, insert, new, remove, update, Map};
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, size: usize, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<34} {:>8} {:>5}.{:02} ns", name, size, hundredths / 100, hundredths % 100);
}

const STEPS: usize = 2_000_000;

fn key(i: u64) -> u64 {
    i.wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

fn filled(size: usize) -> Map {
    let mut map = new();
    let mut i = 0;
    while i < size {
        insert(&mut map, key(i as u64), i as u64);
        i += 1;
    }
    map
}

// Maps of `size` pairs, built by `insert` from empty.
fn build(size: usize) {
    let rounds = STEPS / size;
    let start = Instant::now();
    let mut round = 0;
    while round < rounds {
        black_box(filled(black_box(size)));
        round += 1;
    }
    report("insert, into a new map", size, start, rounds * size);
}

// `get` of keys that are there.
fn lookups(size: usize) {
    let map = filled(size);
    let start = Instant::now();
    let mut sum: u64 = 0;
    let mut step = 0;
    while step < STEPS {
        if let Some(v) = get(&map, key((step % size) as u64)) {
            sum = sum.wrapping_add(v);
        }
        step += 1;
    }
    black_box(sum);
    report("get, a key that is there", size, start, STEPS);
}

// `update` of a shared map, which copies the path to the key and keeps the old version.
fn updates(size: usize) {
    let map = filled(size);
    let start = Instant::now();
    let mut step = 0;
    while step < STEPS {
        black_box(update(&map, key((step % size) as u64), step as u64));
        step += 1;
    }
    report("update, keeping the old map", size, start, STEPS);
}

// `insert` and then `remove` of a key that is not there, on a map that no clone shares.
fn insert_remove(size: usize) {
    let mut map = filled(size);
    let start = Instant::now();
    let mut step = 0;
    while step < STEPS {
        let k = key((size + step % 1000) as u64);
        insert(&mut map, k, 1);
        black_box(remove(&mut map, k));
        step += 1;
    }
    report("insert, then remove", size, start, STEPS);
}

// A clone, then one `insert` into it.
fn clone_insert(size: usize) {
    let map = filled(size);
    let start = Instant::now();
    let mut step = 0;
    while step < STEPS {
        let mut other = copy(&map);
        insert(&mut other, key((step % size) as u64), 0);
        black_box(other);
        step += 1;
    }
    report("clone, then insert", size, start, STEPS);
}

pub fn all() {
    for size in [100, 10_000, 1_000_000] {
        build(size);
        lookups(size);
        updates(size);
        insert_remove(size);
        clone_insert(size);
    }
}
