# 238 intermediate: a stray Sender keeps the channel open

**Concept:** An `mpsc` channel closes only when every `Sender` is dropped, and every `clone()` is one more `Sender`. One clone parked in a long-lived struct keeps `recv()` waiting forever, so a `while let Some(..) = rx.recv().await` loop never ends.
**Source:** Tokio tutorial, Channels, "Create the channel", https://tokio.rs/tokio/tutorial/channels
**Fails with:** `manager_loop_ends_after_last_worker`
**Vault:** your note on channel ownership: who holds a Sender

## Task
Make `cargo test` pass without changing the tests or the signatures of `start` and `Reporter::report`. Only `src/lib.rs` changes. A report sent while workers run must still reach the manager.

## Related concepts
### `Receiver::close`
Closes the channel from the receiving side: later `send`s fail, but buffered messages can still be read. Use it to stop taking work while you drain what is queued.
```rust
let (tx, mut rx) = tokio::sync::mpsc::channel::<u32>(4);
rx.close();
assert!(tx.send(1).await.is_err());
```

### `Sender::closed`
A future that completes once the receiver is closed or dropped. Use it so a producer stops when nobody listens.
```rust
tokio::select! {
    _ = tx.closed() => return,
    _ = work() => {}
}
```

### `CancellationToken`
A tokio-util shutdown signal, cloned to every task; `cancel()` wakes every `cancelled()` waiter. Use it when shutdown should be an explicit event, not a side effect of dropped senders.
```rust
let token = CancellationToken::new();
let t = token.clone();
tokio::spawn(async move { t.cancelled().await });
token.cancel();
```

## Before you fix it
1. List every `Sender` that exists when `start` returns, and who owns each one.
2. After the last worker returns, which of them is still alive, and why does that keep `recv()` waiting?

## Answer in the PR
1. Why did `recv()` never return `None`, in terms of who owns which `Sender`?
2. Which fix did you pick, and what does the other option cost (a `Reporter` that does not own a `Sender` all the time, or a manager that stops another way)?
3. Why does the third test want `report` to return `false` after the run ends instead of waiting?

## Think further
1. How would you find which clone is still alive in a large program?
2. Why does `rx.close()` differ from dropping every sender?
3. Should the manager exit on a shutdown signal instead of on channel close?

## Read further
- **Read:** Tokio tutorial, Channels, "Create the channel" (https://tokio.rs/tokio/tutorial/channels).
- **Learn:** a channel closes only when every `Sender` is dropped; each `clone()` counts.
- **Gap:** the page states the all-senders-dropped rule but never says a forgotten clone makes `recv()` wait forever; the test makes you see it.
- **Next:** kata 58 (graceful shutdown); tokio `mpsc` module docs, "Disconnection".

## In the wild
- [tokio `mpsc::Receiver::recv`](https://docs.rs/tokio/1.53.3/tokio/sync/mpsc/struct.Receiver.html#method.recv): read when it returns `None`.
- [tokio `mpsc::Sender`](https://docs.rs/tokio/1.53.3/tokio/sync/mpsc/struct.Sender.html): check which methods make another handle, and whether each handle keeps the channel open.
- [mini-redis `server.rs`](https://github.com/tokio-rs/mini-redis/blob/master/src/server.rs): shutdown waits for a channel to close as the last sender drops.
- Scenario (not a reported incident): shutdown hangs because a long-lived struct, a metrics reporter or an admin handle, holds a forgotten `tx.clone()`.

In a review, check:
- A `Sender<T>` field in a struct that lives as long as the app.
- `while let Some(..) = rx.recv().await` with no other way out of the loop.
- A `JoinHandle` awaited at shutdown with no timeout.
