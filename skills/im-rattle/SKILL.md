---
name: im-rattle
description: "Use im-rattle, a proved persistent hash map for Rattle, as the `HashMap` of the Rust crate `im`: a hash array mapped trie whose nodes are shared, so a clone is cheap and `update` or `without` gives a new version and leaves the old one as it was. Use when Rattle code (.rt files) needs to keep old versions of a map, undo, snapshots or cheap copies, when porting Rust code that uses `im::HashMap` or `im_rc::HashMap`, or when a proof has to say that a change to one version leaves another alone."
license: GPL-3.0-only
---

# im-rattle

A `HashMap<K, V>` is a persistent map. A clone shares every node, and a change copies only the nodes on the path to
the key, through `Rc::make_mut`. `update` and `without` give a new map and leave the old one as it was. The contracts
are proved, and they say what each call does to the pairs of each version, so your own proofs can build on them.

Only the `HashMap` of the crate is here. `Vector`, `OrdMap`, `HashSet`, `OrdSet` and the iterators are missing. The
nodes are shared through `Rc`, so a map stays on one thread.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `im-rattle`. If there is none, clone `https://github.com/jiayaoqijia/im-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "im_rattle")
   local_path_override(module_name = "im_rattle", path = "../im-rattle")
   ```

3. Add `"@im_rattle//im"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract that is proved with this library's contracts. Copy from
it, since every build of the library checks it.

## Call it

```rattle
use im::HashMap;

let mut map: HashMap<u64, u64> = HashMap::new();   // FoldState as the hasher
map.insert(1, 10);                                 // None, or Some(old value)
let next = map.update(2, 20);                      // a new map; `map` stays as it was
let less = next.without(&1);                       // a new map without key 1
let value = next.get(&2);                          // Some(&20)
let gone = map.remove(&1);                         // Some(10)
let copy = next.clone();                           // shares every node
```

There are also `unit`, `with_hasher`, `len`, `is_empty` and `contains_key`. `K` needs `Hash`, and the methods that
change a map need `K` and `V` to be `Clone + ExactClone + Drop`. A custom hasher needs `SteadyHasher`, from this
crate, which says that it gives a key the same hash each time.

## Prove with it

A contract sees a map as the list of its pairs, `List (K × V)`, in an order that depends on the hashes, so say what a
key finds and not where a pair is. The words are in `Rattle.im.specs`:

| Word | Meaning |
|:--|:--|
| `found test pairs` | The first pair whose key passes `test`, as an `Option (K × V)` |
| `lookup test pairs` | Its value, as an `Option V`: what `get` gives |
| `Puts eq key value old new` | For each `other`, `new` finds `(key, value)` if `eq key other`, else what `old` found; the length grew by one unless the key was there |
| `Removes eq test old new` | For each `other`, `new` finds nothing if `test other`, else what `old` found; the length shrank by one if a key passed |

The test of a key is `K-PartialEq.eq key`. After `let next = map.update(k, v)`, the fact
`known.update.ensures.value` is `Puts K-PartialEq.eq k v map.now next`; its field `.pairs other` gives what `next`
finds for `other`. `map` itself is `&`, so it is the same as before the call.

The default tactic often needs nothing more. This function in [`example`](../../example) is proved without one line of
proof:

```rattle
pub fn reprice<K: Hash + Clone + ExactClone + Drop>(prices: &HashMap<K, u64>, item: K, price: u64) -> HashMap<K, u64>
    ensures { lookup (K-PartialEq.eq item) result ≡ Some price }
{
    prices.update(item, price)
}
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes a while.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
