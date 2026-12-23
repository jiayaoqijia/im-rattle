# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `im`

Copyright 2017 Bodil Stokke, under the [Mozilla Public License 2.0](licenses/im/LICENCE.md). Its
[repository](https://github.com/bodil/im-rs) lists who wrote it. This is an altered version of its design, and not the
original.

| Files | Follow |
|:--|:--|
| `im/src/lib.rt` | The interface of version 15.1.0 of its `HashMap` (`src/hash/map.rs`): the names, the signatures and what each method does. Its hash array mapped trie (`src/nodes/hamt.rs`): 32 slots per node, five bits of a 32-bit hash per level, the three kinds of entry, `merge_values`, the collision node, and the way `insert` and `remove` walk down and copy a shared node with `make_mut`, and pull a lone pair up a level |

The code is written anew, and has no `unsafe`. `tests/oracle` and `bench/rust` depend on the crate, and `cargo`
downloads it. No copy of it is in this repository.

## Lemmas from other ports

The first four lemmas of [`im/proofs/Lists.antt`](im/proofs/Lists.antt) are those of hashbrown-rattle's
`proofs/Pairs.antt`, and `for_keys` in [`im/proofs/Hashing.antt`](im/proofs/Hashing.antt) is from its
`proofs/Tables.antt`. `checked` and `refused` in [`im/proofs/Mapping.antt`](im/proofs/Mapping.antt) are from
bit-vec-rattle. Both are by the same author and under the same license, GPL-3.0-only.

The benchmark and the vector test follow those of ringbuf-rattle and priority-queue-rattle, by the same author.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the
[Apache License 2.0](licenses/rattle/LICENSE). They aren't part of this repository, but a program that you build
contains parts of them.
