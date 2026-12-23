<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">im-rattle</h1>

<p align="center">
  <strong>A persistent hash map whose versions are proved to keep their own pairs</strong>
  <br />
  The <code>HashMap</code> of the Rust crate <a href="https://github.com/bodil/im-rs"><code>im</code></a>, a hash array mapped trie with shared nodes, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20im%2015.1.0-54%2C462%20cases-blue" alt="tested against im 15.1.0: 54,462 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/bodil/im-rs"><img src="https://img.shields.io/badge/port%20of-im-dea584?logo=rust&amp;logoColor=white" alt="port of: im" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **The crate's `HashMap`, and nothing else of it yet:** `Vector`, `OrdMap`, `HashSet`, `OrdSet` and the iterators
> are **missing**, and so are [other methods](#what-is-missing) of the map. **Proved:** the trie with its shared
> nodes, and what `new`, `unit`, `get`, `contains_key`, `insert`, `remove`, `update`, `without`, `len`, `is_empty`
> and `clone` do to the pairs of each version, for every type of key and value. **Tested, but not proved:** that it
> gives the same answers as the Rust crate. **Limits:** keys and values must be `ExactClone`, so that a copied node
> is proved equal to the one it came from. The default hasher is Rattle's `FoldState`, whose seed is fixed, where the
> crate's is random: whoever picks the keys can make them collide, which makes the map slower but not wrong. It uses
> `Rc`, as the crate's sibling `im-rc` does, so a map stays on one thread.

`im` gives collections that never change in place: a new version shares every part of the old one but the path that
changed, so a clone takes constant time and an update copies a few nodes. This is its `HashMap` in Rattle, with the
crate's hash array mapped trie: 32 slots per node, picked by five bits of a 32-bit hash at a time, a node for the keys
whose hashes are all equal, and nodes shared through `Rc` and copied by `Rc::make_mut` only when another map holds
them. The proofs show that each version behaves as a map from keys to values, and that a change to one leaves all
others as they were.

```rust
use im::HashMap;

let mut monday: HashMap<u64, u64> = HashMap::new();
monday.insert(1, 250);
monday.insert(2, 120);
let tuesday = monday.update(2, 150);          // shares every node off the path to key 2
assert!(monday.get(&2) == Some(&120));         // the old version stays as it was
assert!(tuesday.get(&2) == Some(&150));
let wednesday = tuesday.without(&1);
assert!(wednesday.len() == 1 && tuesday.len() == 2);
```

| Claim | Basis |
|:--|:--|
| Each version is a map: `get` gives the value of the last `insert` of an equal key, unless a `remove` came after. `insert` and `remove` give back the old value. `update` and `without` give a new map and leave the old one as it was. `len` counts the pairs. Nothing panics but `insert` and `update` when a map would hold 2^64 pairs, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| A node that another map shares is copied before a change, and the copy holds the same pairs | **Proved** |
| It gives the same answers as the Rust crate on 54,462 cases | **Tested** |
| `get`, `update` and a clone with an `insert` take about half the time of the crate's, or less | **Measured**, on one machine, with another hasher |
| `Vector`, `OrdMap`, the sets and the iterators | **Missing** |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

**Related work.** Rattle's standard library has a proved `HashMap`, which changes in place and isn't persistent.
hashbrown-rattle, by the same author, has the lemmas about lists of pairs that are reused here.

## Features

- **Proved for every `K` and `V`**: each function does what its contract says, for all inputs and not only for tested
  ones.
- **Persistent**: `update`, `without` and a change to a clone are proved to leave the map they came from as it was.
- **The crate's trie**: 32 slots per node, five bits of the hash per level, a collision node at the bottom, and a
  child with one pair left pulled up a level, as in the crate.
- **Copy on write, proved**: `Rc::make_mut` copies a shared node, and the proofs show that the copy is equal.
- **No `unsafe`**, and **every call ends**: dropping a map, also a deep one, is proved to end.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, beside the `rattle` folder:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it: check every proof, run the example
git clone https://github.com/jiayaoqijia/im-rattle.git
cd im-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate (Rust 1.85 or later), and compare them with the proved program
cargo run --release --manifest-path tests/oracle/Cargo.toml
bazel run //tests/vector_test -- $PWD/tests/vectors/im.txt
```

The first build also checks the proofs of Rattle's standard library, which takes a while. This library's own proofs
take a few minutes more on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "im_rattle")
local_path_override(module_name = "im_rattle", path = "../im-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@im_rattle//im",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a `HashMap` as
the list of its pairs, in the order of the trie, and says nothing of that order, which depends on the hashes. So the
contracts say what `found` gives for each key. [`specs/Map.antt`](im/specs/Map.antt) defines the words. These are the
contracts of `insert` and `without`:

```rust
pub fn insert(&mut self, key: K, value: V) -> Option<V>
    ensures { result ≡ specs.lookup (K-PartialEq.eq key) self.old }
    ensures after { specs.Puts K-PartialEq.eq key value self.old self.new }

pub fn without(&self, key: &K) -> HashMap<K, V, S>
    ensures { specs.Removes K-PartialEq.eq (K-PartialEq.eq key.now) self.now result }
```

`Puts` says that for every key `other`, the new map finds `(key, value)` if `other` equals `key`, and otherwise what
the old map found, and that the length grew by one unless the key was there. `Removes` says the same with nothing for
the key. Since `without` takes `&self`, the map it came from is the same after the call, and the contract of `clone`
says that a clone has the same pairs. Inside, the proofs show that the trie is always sound: every pair sits in the
slot that the bits of its key's hash pick, at each level; the keys of a collision node all have its hash and differ;
and the size field counts the pairs.

```mermaid
flowchart LR
    src["<b>im/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>im/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>im/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `new`, `with_hasher` | An empty map |
| `unit` | A map with that one pair |
| `get`, `contains_key` | The value of the key, or whether there is one |
| `insert` | The pair put in, in the place of the pair with an equal key, whose value comes back. It panics only if the map would hold 2^64 pairs |
| `remove` | The pair of the key taken out, and its value back |
| `update` | A new map with the pair put in, and this one as it was |
| `without` | A new map without the pair of the key, and this one as it was |
| `clone` | A map with the same pairs, which shares every node |
| `len`, `is_empty` | The number of pairs, and whether there are none |

Every call keeps the trie sound. Nothing overflows, and nothing reads outside its memory.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: [`lib.rt`](im/src/lib.rt) and [`specs/Map.antt`](im/specs/Map.antt).
- **The laws of your types.** The proofs use that `==` on keys is an equivalence, that equal keys hash alike, that
  the hasher gives a key the same hash each time, and that `clone` of a key or a value gives an equal one. Rattle's
  traits `Eq`, `Hash`, `SteadyHasher` (here) and `ExactClone` carry these laws, and each type proves its own.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list. RustSec lists no advisory for the Rust crate.

## What it took

Lines, without comments and blank ones, of `im`:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 351 | 206 | 2,375 |

Most of the proof is about the trie: that a pair is found in the slot that its hash picks and nowhere else, that
putting a pair into one slot or taking it out changes what that slot holds and nothing else, and that a collision
node or a child with one pair left becomes that pair. A smaller part is about sharing: the contract of `Rc::make_mut`
says that the node is either the same or a clone, and the `ExactClone` law of the keys and values makes the clone
equal. About a tenth is copied from hashbrown-rattle and bit-vec-rattle. A reader can skip the proofs, since the build
checks them. The contracts and the specification have to be read.

## Design

A map has three fields, as in the crate:

- **The root**, an `Rc` of a node. A node is a `Vec` of 32 slots, each empty or holding an entry.
- **The size**, the number of pairs.
- **The hasher**, which turns a key into 64 bits, of which the low 32 are kept.

An entry is one pair with its key's hash, a collision node with the pairs whose keys have the same 32 bits, or a child
node one level down. At the level of `shift`, the slot of a key is bits `shift` to `shift + 4` of its hash, so the
seven levels use the 32 bits. `insert` walks down from the root, and puts the pair into an empty slot, in the place of
an equal key, or, if another pair is there, into a new child that `merge_values` builds for the two. `remove` walks
down the same way. A collision node or a child left with one pair becomes that pair, as the crate's `remove` does.

```mermaid
flowchart TD
    m1["<b>monday</b><br/>size 3"] --> r1["root"]
    m2["<b>tuesday</b><br/>size 3"] --> r2["root, copied"]
    r1 --> a["slot 4: child"]
    r2 --> a
    r1 --> b1["slot 9: pair 2 = 120"]
    r2 --> b2["slot 9: pair 2 = 150"]
    a --> c["pairs 1 and 3"]
    classDef part fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef new fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class m1,r1,a,b1,c part
    class m2,r2,b2 new
```

Where the crate keeps a node as a `SparseChunk`, a bitmap with only the slots that are full, a node here has all 32,
and an empty slot is `None`. That makes a node larger, and a lookup a plain index.

## API

| Part | `HashMap<K, V, S>` |
|:--|:--|
| Create | `new`, `with_hasher`, `unit` |
| Size | `len`, `is_empty` |
| Look | `get`, `contains_key` |
| Change in place | `insert`, `remove` |
| New versions | `update`, `without`, `clone` |

`K` needs `Hash`, which in Rattle carries `Eq`, and `S` needs `SteadyHasher`, a `BuildHasher` that gives a key the same
hash each time. The methods that change a map need `K` and `V` to be `Clone + ExactClone + Drop`, as the crate needs
`Clone` for them.

### What is missing

- **The other collections**: `Vector`, `OrdMap`, `HashSet` and `OrdSet`. The sets would follow from the maps.
- **Of the map**: `iter`, `keys`, `values`, `iter_mut`, `get_mut`, `entry`, `update_with`, `alter`, `union`,
  `difference`, `intersection`, `extract`, `retain`, `FromIterator`, `Extend`, `Index`, `PartialEq`, `Debug`, the
  pool of nodes and serde.
- **`Arc`**: the crate shares nodes through `Arc`, so that a map can go to another thread. This port uses `Rc`.

## Use it with an AI model

[`skills/im-rattle`](skills/im-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/im-rattle
/plugin install im-rattle@im-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/im-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep every version of a price list in a persistent map, and prove that a change to today's prices leaves
> yesterday's as they were.

## Layout

| Path | What it holds |
|:--|:--|
| [`im/src`](im/src) | The code, with its contracts |
| [`im/specs`](im/specs) | The definitions that the contracts use |
| [`im/proofs`](im/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares with it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 54,462 cases and compares each answer with that of the Rust crate 15.1.0. No case
depends on the order of the pairs, which depends on the hasher. There are 30,000 random calls of `insert`, `remove`
and `get` on keys below a bound, so that many meet a key that is there, each with the length after it; 10,000 versions
made by `update` and `without` from random older ones, each followed by a `get` from a random version, and then
what every version holds; four maps of 20,000 to 40,000 keys from the whole range, so that the trie goes several
levels deep, with half the keys taken out again; 4,000 cases of `unit`, `is_empty` and `contains_key`; and 100
clones changed by `insert` and `remove`, with the map they came from checked to be as it was. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>The proofs refused 28 of 28 planted bugs, 16 of them in a way that counts</b></summary>

Each bug changed one or a few lines of the code and kept its contracts. A refusal counts when the build leaves a
contract goal open, or when a proof stops at a value that the bug made wrong.

| Bug | Where | Refused by |
|:--|:--|:--|
| A slot is picked by six bits of the hash, not five | the slot of a hash | goal `returns` |
| `collision_get` gives the first value, whatever the key | a collision node | goal `returns-then-i-eq0` |
| `collision_remove` takes out the first pair, not that of the key | a collision node | the proof of `collision_remove`, over the index |
| `node_get` looks in a child at the same level, not the next | the trie | goal `node_get-smaller` |
| `merge_values` puts both pairs into the slot of the first | the trie | the proof of `merge_values`, over the slot |
| A new pair in an empty slot keeps half its hash | insert | the proof of `node_insert`, over the hash |
| A new child gets the old pair's hash for the new pair | insert | the proof of `node_insert`, over the hash |
| `take_lone` takes slot 0, not that of the lone pair | remove | the proof of `take_lone`, over the slot |
| `node_remove` looks in a child at the same level, not the next | remove | goal `node_remove-removed-smaller` |
| `get` starts at the second level | get | goal `node_get-requires` |
| `contains_key` says the opposite | contains_key | goal `returns` |
| `insert` counts a key that was there | insert | goal `overflow_add-size` |
| `remove` keeps 16 bits of the hash, not 32 | remove | the proof of `remove`, over the hash |
| `update` leaves out the pair | update | goal `returns` |
| `without` leaves the pair in | without | goal `returns` |
| `len` counts one too many | len | goals `overflow_add-result` and `returns` |

Twelve more are left out of the count. Eleven were refused where a proof names a step or a branch that the bug took
away or changed: `collision_remove` that forgets the place it found, `node_get` that compares no key, `node_insert`
that gives back nothing for a key that was there or drops the old pair at the bottom, `take_lone` that takes the last
pair or also a lone child, `node_remove` that keeps a single pair of the key or leaves the slot of another key empty,
a collision of one pair that keeps the hash of the key taken, and `remove` that doesn't count the pair it took or
gives back nothing. One, `collision_insert` that puts a new key in twice, didn't compile, since it needs a `Clone`
that the function doesn't ask for.

</details>

## Benchmarks

Nanoseconds for one call, with keys and values of 8 bytes, and the lower the better. `Rust` is `im` 15.1.0's
`HashMap`, compiled by rustc 1.97 with LTO, and in the last column also with `-C target-feature=+avx2`, which Rattle
always assumes. Each side uses its default hasher: Rattle's `FoldState` here, and SipHash with a random seed in the
crate, which takes longer for each key. The crate also counts the references of its nodes with atomics, since they are
`Arc`s, and this port's are `Rc`s.

| | Pairs | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|--:|
| `insert`, into a new map | 100 | **42** | 133 | 127 |
|  | 10,000 | **87.5** | 140 | 138 |
|  | 1,000,000 | 653 | **597** | 636 |
| `get` of a key that is there | 100 | **7.36** | 23.5 | 23.5 |
|  | 10,000 | **21.1** | 40.6 | 37.9 |
|  | 1,000,000 | **157** | 300 | 297 |
| `update`, keeping the old map | 100 | **462** | 1,014 | 1,017 |
|  | 10,000 | **1,132** | 2,342 | 2,225 |
|  | 1,000,000 | **2,679** | 7,887 | 6,811 |
| `insert`, then `remove`, of a map that no clone shares | 100 | **102** | 162 | 187 |
|  | 10,000 | **204** | 239 | 225 |
|  | 1,000,000 | 499 | **381** | 418 |
| `clone`, then one `insert` | 100 | **466** | 1,057 | 995 |
|  | 10,000 | **1,110** | 2,362 | 2,318 |
|  | 1,000,000 | **2,411** | 6,111 | 6,522 |

**Where it's slower.** Building a map of a million pairs and an `insert` followed by a `remove` there take 10 to 30%
longer than in the crate. A node here has all 32 slots, so a large trie takes more memory and fits less of it in the
cache; the crate keeps only the full slots. Where a node is copied, as in `update` and in a change to a clone, this
port is faster, but these numbers don't say how much of that comes from the hasher and from `Rc`.

These are the best of five runs on a shared cloud machine, so small differences mean little. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I share a map between threads?

No. The nodes are shared through `Rc`, which is for one thread. The crate `im` uses `Arc` for that.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `im` there.

### Why must keys and values be `ExactClone`?

A change to a shared node first makes a copy of it, and the proofs need the copy to hold the same pairs. Rattle's
`Clone` alone promises less. With `ExactClone` beside it, the prover asks the type's `Clone` to say, by its member
`exact`, that a clone is equal to its original. The numbers and the other `Copy` types do.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //im:im.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/im-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.
