# 235 advanced: a waker kept from the first poll

**Concept:** A leaf future must wake the waker from its most recent poll. The task polling it can change between polls (a `select!` that moved on, a future handed to another task), so a waker saved once can belong to a task that no longer waits.
**Source:** Rust async book, "Wakeups" timer example; Futures Explained, "Waker and Context"; [`Waker::will_wake`](https://doc.rust-lang.org/std/task/struct.Waker.html#method.will_wake)
**Fails with:** `wake_reaches_latest_waker`
**Vault:** your note on wakers

## Task
Make `cargo test` pass without changing the tests. Std only in `src/`; no `unwrap`, `expect` or `panic!` in `src/`; no `wake_by_ref()` from `poll`; no clone of the waker when the stored one would already wake the same task.

## Related concepts

### `std::task::Wake`
Builds a `Waker` from an `Arc` with no unsafe. Main use: test wakers and simple executors.
```rust
struct W;
impl Wake for W { fn wake(self: Arc<Self>) {} }
let w = Waker::from(Arc::new(W));
```

### `futures::task::AtomicWaker`
A lock-free slot for one waker, registered on every poll. Main use: leaf futures shared across threads.
```rust
let slot = AtomicWaker::new();
slot.wake();
```

### `tokio::sync::Notify`
A ready-made wake-up primitive. Main use: signalling a waiter without writing `poll`.
```rust
let n = Notify::new();
n.notify_one();
```

## Before you fix it
1. Which assertion fails, and how many times was A woken?
2. After the second poll, whose waker is in the slot?

## Answer in the PR
1. Walk `wake_reaches_latest_waker` through the starter: which waker goes into the slot on each poll?
2. Why does `a_moved_future_still_finishes` hang, when task one's waker was woken?
3. What does `will_wake` let you skip, and what goes wrong if it gives a false negative?
4. Why does `same_waker_repolled_is_woken_once` pass on the starter?

## Read further
- Where to read: Rust async book, "Wakeups" timer example; Futures Explained, "Waker and Context" and the leaf-future `poll`.
- Gap: both sources state the rule (only the waker from the most recent poll should be woken) but show no bug caused by breaking it; this kata is that bug.
- Scenario (not a reported incident): a future polled from different tasks across a `select!`, or a moved task, keeps waking a task that no longer awaits it, so the real task hangs.

## Think further
1. Why can the executor hand a different waker on a later poll?
2. When is `will_wake` safe to skip the replace?
3. What happens if `fire` runs before the first `Pending`?

## In the wild
- [`std::task::Waker`](https://doc.rust-lang.org/std/task/struct.Waker.html): the handle a task hands to a future.
- [futures `AtomicWaker`](https://docs.rs/futures/0.3.31/futures/task/struct.AtomicWaker.html): a lock-free slot for the latest waker.
- [tokio `sync::oneshot`](https://docs.rs/tokio/1.53.3/tokio/sync/oneshot/index.html): a production one-shot receiver that this kata's `Delay` stands in for.

In a review, check:
- The waker saved only when the slot is empty.
- `wake()` called under a lock.
- A hand-written `poll` where an `async fn` would do.

Related katas: 66 (a hand-written future that never wakes), 65 (a frame lost to select!).
