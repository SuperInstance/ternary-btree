# ternary-btree

A pedagogical implementation of the **ternary B-tree** — a balanced search tree where every internal node stores up to two keys and branches three ways.

---

## What Problem Does This Solve?

Binary search trees branch twice per node. A ternary B-tree branches **three** times, letting us pack more keys into each node and reducing tree height.

### Why Ternary?

Each node holds at most 2 keys and has at most 3 children. Entries are kept in the leaves (B+ style) and internal keys only steer the search. In other words this is a **2-3 tree**. It is for learning, not for speed: use `std::collections::BTreeMap` for real work.

### Splitting and Merging

An insert goes down to a leaf. A node left with 3 keys splits in two and hands a separator to its parent, all the way to the root if need be.

A delete removes the entry from its leaf. A node left with no key borrows from a sibling (**rotation**) or joins one (**merging**). An empty root is dropped.

---

## Mathematical Complexity Analysis

| Operation | Plain BST (worst) | This tree |
|-----------|-------------------|-----------|
| Search    | O(n)              | O(log n)  |
| Insert    | O(n)              | O(log n)  |
| Delete    | O(n)              | O(log n)  |
| Range     | O(n)              | O(log n + k) |

**Space:** O(n). Each entry is stored once; internal nodes hold copies of some keys.

### Height

Three-way branching is the best case, not a promise. Every internal node has at least 2 children and every leaf at least 1 entry, so the *h* levels below the root satisfy

$$2^h \leq n$$

that is, $h \leq \log_2 n$. With every node full it is about $\log_3 n$.

---

## Architecture

### Node Layout

```text
         Internal Node
   ┌─────────────────────┐
   │   k0      │   k1    │   (keys, sorted)
   ├───────────┼─────────┤
   │ left │ middle │ right │  (3 child pointers)
   └──────┴────────┴───────┘

   left   → keys < k0
   middle → k0 ≤ keys < k1
   right  → keys ≥ k1
```

### Tree Example

```text
                      [50 | 80]
                    /     |     \
             (10 25)   (50 65)   (80 95)      leaves hold the entries
```

### Invariants

1. Every node has **1 or 2 keys** (only an empty tree has none).
2. Every internal node has **exactly `keys.len() + 1` children**.
3. All keys in a child subtree satisfy the ternary partition relative to the parent keys.
4. All leaf nodes reside at the **same depth** (perfect balance).

---

## Getting Started

```rust
use ternary_btree::TernaryBTree;

fn main() {
    let mut tree = TernaryBTree::new();

    // Insert some key-value pairs
    tree.insert("ferris", 42);
    tree.insert("crab", 7);
    tree.insert("rust", 2021);

    // Search
    assert_eq!(tree.search(&"ferris"), Some(&42));
    assert_eq!(tree.search(&"missing"), None);

    // Range query
    let r = tree.range(&"crab", &"rust");
    println!("{:?}", r); // [("crab", 7), ("ferris", 42), ("rust", 2021)]

    // Iterate in sorted order
    for (k, v) in tree.iter() {
        println!("{} → {}", k, v);
    }

    // Delete
    assert!(tree.delete(&"crab"));
    assert!(tree.search(&"crab").is_none());
}
```

---

## Running the Tests

Run the full suite with:

```bash
cargo test
```

The unit tests each check one thing. `tests/faults.rs` also compares 20,000 random runs of inserts and deletes with `BTreeMap`.

| Test | What It Verifies |
|------|-----------------|
| `test_empty_tree` | An empty tree has length 0 and returns `None` on search. |
| `test_single_insert_search` | One insertion can be found immediately. |
| `test_multiple_inserts_sequential` | Sequential keys (0..10) are all retrievable. |
| `test_multiple_inserts_reverse` | Reverse-order insertion still produces a valid tree. |
| `test_update_existing_key` | Re-inserting the same key overwrites the value without growing `len`. |
| `test_delete_existing` | Removing a key makes it unreachable and decrements `len`. |
| `test_delete_nonexistent` | Deleting a missing key returns `false` and leaves the tree untouched. |
| `test_delete_all` | Removing every entry yields an empty tree. |
| `test_range_query` | `range(5, 10)` returns exactly the keys 5 through 10 inclusive. |
| `test_range_empty` | A range with no matching keys returns an empty vector. |
| `test_iter_sorted` | `iter()` always yields keys in strictly ascending order. |
| `test_root_split` | Inserting a third key triggers the first root split. |
| `test_negative_and_zero_keys` | Signed integers (including −1 and 0) are handled correctly. |
| `test_large_tree` | 200 insertions and lookups exercise deep tree structures. |
| `test_delete_and_reinsert` | A deleted key can be inserted again with a new value. |
| `test_invariants_and_height_bound` | Key counts, equal leaf depth and the height bound hold through 20,000 operations. |

---

## Related Crates

Explore the broader ternary ecosystem on crates.io:

- [`ternary-tree`](https://crates.io/crates/ternary-tree) — General-purpose ternary tree structures.
- [`ternary-compression`](https://crates.io/crates/ternary-compression) — Data compression using ternary alphabets.
- [`ternary-memory`](https://crates.io/crates/ternary-memory) — Short-term, long-term and episodic memory for agents.
- [`ternary-tensor`](https://crates.io/crates/ternary-tensor) — Ternary-valued tensors for machine learning.

---

## License

MIT

## Install

```bash
cargo add ternary-btree@0.1.2
```

**Latest release:** [0.1.2](https://docs.rs/ternary-btree/0.1.2) · [source](https://github.com/SuperInstance/ternary-btree) · [changelog](https://github.com/SuperInstance/ternary-btree/blob/main/CHANGELOG.md)

## Version history

| Version | Released | What changed |
|---|---|---|
| 0.1.2 | 2026-12-25 | Licence: MIT, everywhere and only MIT. Visitor-facing README. |
| 0.1.0 | 2026-06-11 | See the changelog. |
