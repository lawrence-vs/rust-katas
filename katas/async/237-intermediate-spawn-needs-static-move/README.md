# 237 intermediate: a spawned task that borrows the request body

**Concept:** `tokio::spawn` takes `F: Future + Send + 'static`: the task may outlive the function that spawned it, so it cannot borrow that function's locals. The task can own its data (`async move`), share ownership (`Arc<T>`), or not be spawned at all (`tokio::join!` polls futures on the current task, so they may borrow). Scenario (not a reported incident): a request handler spawns two background jobs that read the request buffer, then reports the buffer's length.
**Source:** Tokio tutorial, Spawning, https://tokio.rs/tokio/tutorial/spawning; Rust async book, https://rust-lang.github.io/async-book/
**Fails with:** `E0373`
**Vault:** your note on the `'static` bound on spawned tasks

## Task
Make `cargo test` pass without changing the test. Keep `handle`'s signature. Don't copy the body: no `.clone()`, `.to_vec()` or `.to_owned()` on `body` or its bytes. `Arc::clone(&x)` is allowed: it copies a pointer and bumps a count, not the bytes.

## Before you fix it
1. `cargo build -p kata-async-237`: how many E0373 errors does the build print, and which variable does it name?
2. Do what the `help:` says on both blocks and build again. Which error replaces it, and on which line?

## Answer in the PR
1. `handle` awaits both jobs before it returns. Why does `tokio::spawn` still need `'static`?
2. Which fix did you pick: shared ownership with spawned tasks, or no spawn at all? What does the other one cost (allocation, reference count, running on other threads)?
3. Why does adding `move` alone not fix this kata?

## Related concepts
### `std::thread::scope`
Spawns OS threads that are always joined before the scope ends. Its main use is parallel work over borrowed data without `'static`.
```rust
let v = vec![1, 2, 3];
std::thread::scope(|s| { s.spawn(|| v.len()); });
```
### `tokio::task::JoinSet`
A set of spawned tasks you await as they finish. Its main use is a dynamic number of background tasks that are aborted when the set is dropped.
```rust
let mut set = tokio::task::JoinSet::new();
set.spawn(async { 1 });
while let Some(r) = set.join_next().await { let _ = r; }
```
### `tokio::task::spawn_blocking`
Runs a blocking closure on tokio's blocking thread pool. Its main use is CPU-heavy or blocking I/O work that must not stall the async workers; it has the same `'static` bound.
```rust
let n = tokio::task::spawn_blocking(|| 2 + 2).await;
```

## Read further
- **Read:** Tokio tutorial, Spawning, "`'static` bound", https://tokio.rs/tokio/tutorial/spawning
- **Learn:** a spawned task is owned by the runtime, not by the caller, so everything it holds must live as long as it might.
- **Gap:** the page shows `async move` but does not name E0373, and does not compare `Arc` with `join!` as alternatives; this kata needs both.
- **Next:** kata 17 (spawn and send results back), kata 68 (accidentally not Send), kata 219 (token cache).

## Think further
1. `move` vs `Arc<T>` vs `join!`: what does each cost?
2. Why `'static` and not a scoped lifetime tied to `handle`?
3. What changes for `std::thread::scope`?

## In the wild
- [tokio `spawn`](https://docs.rs/tokio/1.53.3/tokio/task/fn.spawn.html): read the bounds on `F`.
- [rustc E0373](https://doc.rust-lang.org/error_codes/E0373.html): the error this kata triggers.
- [tokio `join!`](https://docs.rs/tokio/1.53.3/tokio/macro.join.html): "runs all futures on the same task".
- [std `Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html): what `Arc::clone` copies and what it does not.

In a review, check:
- `tokio::spawn(async { ... })` without `move` that names a local: it will not compile, and the quick fix is often a full `.clone()` of a large buffer.
- `.clone()` of a large `Vec` or `String` just to satisfy `'static`.
- Tasks spawned and then awaited right away in the same function: `join!` may be enough.
