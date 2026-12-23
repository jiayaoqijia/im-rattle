# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each version of a map behaves as a map from keys to values.** A contract sees a `HashMap` as the list of its pairs,
in the order of the trie. `get` and `contains_key` give what `found` gives for the key; `insert` puts a pair in, in the
place of the pair with an equal key, and gives back that pair's value; `remove` takes the pair of the key out and
gives back its value; `len` counts the pairs. `Puts` and `Removes` in [`specs/Map.antt`](im/specs/Map.antt) say for
every other key that it finds what it found before, and how the length changed. This holds for every type of key and
value and every sequence of calls.

**A version is never changed by another.** `update` and `without` take `&self` and give a new map, so the old one is
as it was, and `clone` gives a map with the same pairs. Inside, a change goes through `Rc::make_mut`, whose contract
says that the node it gives is the old one or a clone of it. The `ExactClone` laws of the keys and values, and the
`Clone` impls of the entries here, which are proved, make that clone equal to the node.

**The trie is sound after every call.** Every pair sits in the slot that the bits of its key's hash pick, at each level
down; a single pair keeps its key's hash; the keys of a collision node all have its hash, differ, and are at least
two; a child is only above the last level; and the size field counts the pairs. So no two keys of a map are equal.

**They don't panic, and always end.** Only `insert` and `update` can panic, when a map would hold 2^64 pairs, as
their contracts say. Running out of memory ends the program. Dropping a map ends, also when its trie is deep and
shared. The proof assumes that the destructors and the `clone` of your keys and values end and don't panic.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the map needs its own build, and gets its own proof.

## What the proofs assume of your types

| Law | Carried by |
|:--|:--|
| `==` on keys is an equivalence | Rattle's `Eq`, which `Hash` asks for |
| Equal keys hash alike | Rattle's `Hash` |
| The hasher gives a key the same hash each time | `SteadyHasher`, in this crate. `FoldState` has it |
| A clone of a key or a value equals its original | `Clone`'s member `exact`, which `ExactClone` asks the prover for |

Each type proves its own laws when it is built. If a hasher gives bad hashes, the map is as correct and slower.

## What is only tested

| Part | Test |
|:--|:--|
| That it gives the same answers as the Rust crate 15.1.0 | The vector test, with the cases in [README.md](README.md#tests). The contracts say nothing of the crate |
| The benchmark program | It is built and proved like the others, and its times are measured |

## What is missing

| Part of the crate | Why |
|:--|:--|
| `Vector`, its RRB tree, and `OrdMap`, its B-tree | Not ported. Each is a port of its own size |
| `HashSet` and `OrdSet` | Not ported. They would follow from the maps |
| Iterators, `entry`, `get_mut`, `update_with`, `alter`, the unions and intersections, `retain`, `PartialEq` | Not ported. The README lists them all |
| `Arc`, so that a map can go to another thread | This port shares its nodes through `Rc`, as the crate's sibling `im-rc` does |

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? A call should take time in proportion to the depth of the trie | [Benchmarks](README.md#benchmarks), and nothing is proved |
| How much memory does it use, and how much do versions share? | Nothing. The proofs say that a version holds its pairs, not that it shares nodes |
| Are pairs dropped as soon as no version holds them, and once? | Nothing |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |
| Is it hard to make the keys collide? | No. `FoldState` has a fixed seed, so whoever picks the keys can make them all fall into one collision node, and the map slows down to a list. Use a hasher with a secret seed for keys that others choose |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library, among them that of
  `Rc::make_mut`.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a copy of this repository, with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
