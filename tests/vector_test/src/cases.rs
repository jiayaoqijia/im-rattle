// Copyright 2026 The im-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, so what it writes says where they differ. No line depends on the order of the pairs,
// which depends on the hasher.

use crate::map::{contains_key, copy, get, insert, is_empty, len, new, remove, unit, update, without, Map};

pub const GROUPS: usize = 5;

pub const NAMES: [&str; 5] = [
    "insert, remove, get",
    "update, without, clones",
    "many keys",
    "unit, is_empty, contains",
    "a clone changed apart",
];

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn shown(value: Option<u64>) -> String {
    match value {
        Some(v) => format!("some {}", v),
        None => "none".to_string(),
    }
}

// What a map gives for the keys from 0 to `keys`: their number and a sum of their values.
fn summary(map: &Map, keys: u64) -> String {
    let mut found: u64 = 0;
    let mut sum: u64 = 0;
    let mut key = 0;
    while key < keys {
        if let Some(value) = get(map, key) {
            found += 1;
            sum = sum.wrapping_mul(31).wrapping_add(value ^ key);
        }
        key += 1;
    }
    format!("len {} found {} sum {}", len(map), found, sum)
}

pub fn group(number: usize) -> Vec<String> {
    let mut random = Random { state: number as u64 + 1 };
    let mut out = Vec::new();
    match number {
        0 => changes(&mut random, &mut out),
        1 => versions(&mut random, &mut out),
        2 => many(&mut random, &mut out),
        3 => small(&mut random, &mut out),
        _ => apart(&mut random, &mut out),
    }
    out
}

// Random `insert`, `remove` and `get` on keys below a bound, so that many of them meet a key that is there.
fn changes(random: &mut Random, out: &mut Vec<String>) {
    let mut round = 0;
    while round < 100 {
        let keys = 1 + random.below(200);
        let mut map = new();
        let mut step = 0;
        while step < 300 {
            let key = random.below(keys);
            let value = random.next();
            match random.below(3) {
                0 => {
                    let old = insert(&mut map, key, value);
                    out.push(format!("insert {} {} gives {}, len {}", key, value, shown(old), len(&map)));
                }
                1 => {
                    let old = remove(&mut map, key);
                    out.push(format!("remove {} gives {}, len {}", key, shown(old), len(&map)));
                }
                _ => out.push(format!("get {} gives {}", key, shown(get(&map, key)))),
            }
            step += 1;
        }
        out.push(summary(&map, keys));
        round += 1;
    }
}

// New versions by `update` and `without` from random older ones, which stay as they were.
fn versions(random: &mut Random, out: &mut Vec<String>) {
    let mut round = 0;
    while round < 50 {
        let keys = 1 + random.below(100);
        let mut maps: Vec<Map> = Vec::new();
        maps.push(new());
        let mut step = 0;
        while step < 200 {
            let from = random.below(maps.len() as u64) as usize;
            let key = random.below(keys);
            let next = if random.below(3) == 0 {
                without(&maps[from], key)
            } else {
                update(&maps[from], key, random.next())
            };
            maps.push(next);
            let which = random.below(maps.len() as u64) as usize;
            let probe = random.below(keys);
            out.push(format!(
                "version {} from {}: get {} of version {} gives {}",
                maps.len() - 1,
                from,
                probe,
                which,
                shown(get(&maps[which], probe))
            ));
            step += 1;
        }
        let mut i = 0;
        while i < maps.len() {
            out.push(format!("version {}: {}", i, summary(&maps[i], keys)));
            i += 1;
        }
        round += 1;
    }
}

// Many keys from the whole range, then half of them taken out: the trie goes several levels deep.
fn many(random: &mut Random, out: &mut Vec<String>) {
    let mut round = 0;
    while round < 4 {
        let mut map = new();
        let mut keys: Vec<u64> = Vec::new();
        let count = 20000 + random.below(20000);
        let mut i = 0;
        while i < count {
            let key = random.next();
            keys.push(key);
            let old = insert(&mut map, key, i);
            if old.is_some() {
                out.push(format!("insert {} gives {}", key, shown(old)));
            }
            i += 1;
        }
        out.push(format!("inserted {}, len {}", count, len(&map)));
        let mut hits: u64 = 0;
        let mut j = 0;
        while j < keys.len() {
            if get(&map, keys[j]) == Some(j as u64) {
                hits += 1;
            }
            j += 2;
        }
        out.push(format!("found {} of every other key", hits));
        let mut k = 0;
        let mut taken: u64 = 0;
        while k < keys.len() {
            if remove(&mut map, keys[k]).is_some() {
                taken += 1;
            }
            k += 2;
        }
        let mut left: u64 = 0;
        let mut m = 0;
        while m < keys.len() {
            if contains_key(&map, keys[m]) {
                left += 1;
            }
            m += 1;
        }
        out.push(format!("removed {}, len {}, left {}", taken, len(&map), left));
        round += 1;
    }
}

// Maps of one pair, and the empty map.
fn small(random: &mut Random, out: &mut Vec<String>) {
    let mut round = 0;
    while round < 2000 {
        let key = random.below(50);
        let value = random.next();
        let mut map = unit(key, value);
        let other = random.below(50);
        out.push(format!(
            "unit {} {}: len {} empty {} contains {} {} contains {} {}",
            key,
            value,
            len(&map),
            is_empty(&map),
            key,
            contains_key(&map, key),
            other,
            contains_key(&map, other)
        ));
        let gone = remove(&mut map, other);
        out.push(format!("remove {} gives {}, empty {}", other, shown(gone), is_empty(&map)));
        round += 1;
    }
}

// A clone, changed by `insert` and `remove`, and the map it came from, which stays as it was.
fn apart(random: &mut Random, out: &mut Vec<String>) {
    let mut round = 0;
    while round < 100 {
        let keys = 1 + random.below(300);
        let mut map = new();
        let mut i = 0;
        while i < keys {
            insert(&mut map, random.below(keys), random.next());
            i += 1;
        }
        let before = summary(&map, keys);
        let mut other = copy(&map);
        let mut step = 0;
        while step < 50 {
            let key = random.below(keys);
            if random.below(2) == 0 {
                insert(&mut other, key, random.next());
            } else {
                remove(&mut other, key);
            }
            step += 1;
        }
        out.push(format!("original {}", summary(&map, keys)));
        out.push(format!("unchanged {}", before == summary(&map, keys)));
        out.push(format!("clone {}", summary(&other, keys)));
        round += 1;
    }
}
