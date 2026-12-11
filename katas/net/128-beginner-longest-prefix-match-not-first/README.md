# 128 beginner: longest prefix match, not first match

**Concept:** A router sends a packet to the most specific route that contains the address, whatever the table order. A mask built by shifting a `u32` breaks at /0, because shifting by the full width of the type overflows.
**Source:** Mastering Rust, how IP routing works (idea only; no text or code copied)
**Fails with:** `attempt to shift left with overflow`
**Vault:** your note on longest-prefix match

## Task
Make `cargo test` pass without changing the test. In `src/`: no `unwrap`, `expect` or `panic!`. The result must not depend on the order of the table.

## Related concepts
### `u32::checked_shl`
Shifts a `u32` and returns `None` when the shift amount is the width of the type or more, instead of panicking. Use it when the amount comes from outside.
```rust
let x: u32 = 1;
assert_eq!(x.checked_shl(3), Some(8));
assert_eq!(x.checked_shl(32), None);
```
### `u32::wrapping_shl`
Shifts a `u32` and reduces the shift amount modulo 32 first, so it never panics. The amount wraps, so a shift by 32 becomes a shift by 0.
```rust
let x: u32 = 1;
assert_eq!(x.wrapping_shl(33), 2);
```
### `Iterator::position`
Returns the index of the first item that matches. Use it when you need where a match sits, not which entry is best.
```rust
let v = [3, 8, 5];
assert_eq!(v.iter().position(|&x| x > 4), Some(1));
```

## Before you fix it
1. Run `cargo test`. Which tests panic, and with what message?
2. With `[192/8 -> a, 192.168.1.0/24 -> b]`, what does `find` return for `192.168.1.33`, and why?
3. What is `32 - 0` in the type `mask` uses, and how many bits does that type have?

## Answer in the PR
1. Why is first match wrong when entries overlap?
2. Why does shifting a `u32` by 32 panic in a debug build, and what does it do in a release build?
3. Which tie rule does your fix use when two entries have the same prefix length?
4. What does scanning every entry cost compared with stopping at the first match? When is that cost fine?

## Think further
1. Two entries have the same prefix and different next hops. Which one should win, and where would you enforce that rule?
2. A config file gives `prefix = 33`. What should happen, and where should it be rejected?
3. Sort the table by prefix length, longest first, once, then use `find`. What changes in the cost, and what changes when the table is edited?
4. For a table with a million entries, what data structure makes lookup fast? Think about a trie.

## In the wild
- [`u32::checked_shl`](https://doc.rust-lang.org/std/primitive.u32.html#method.checked_shl) and [`Ipv4Addr`](https://doc.rust-lang.org/std/net/struct.Ipv4Addr.html) in the standard library.
- A gateway loads its route table from config. A catch-all `0.0.0.0/0` entry crashes the lookup in a debug build, and a broad entry listed first sends traffic for a narrower network to the wrong upstream.
