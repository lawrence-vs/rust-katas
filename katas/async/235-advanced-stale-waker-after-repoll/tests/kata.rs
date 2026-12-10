use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

use kata_async_235::delay;
use tokio::task::yield_now;
use tokio::time::timeout;

const BOUND: Duration = Duration::from_secs(5);

#[derive(Default)]
struct Counter(AtomicUsize);

impl Wake for Counter {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl Counter {
    fn hits(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

fn counting() -> (Arc<Counter>, Waker) {
    let counter = Arc::new(Counter::default());
    let waker = Waker::from(Arc::clone(&counter));
    (counter, waker)
}

#[test]
fn wake_reaches_latest_waker() {
    let (timer, mut d) = delay();
    let (a, waker_a) = counting();
    let (b, waker_b) = counting();

    let mut cx = Context::from_waker(&waker_a);
    assert_eq!(Pin::new(&mut d).poll(&mut cx), Poll::Pending);
    let mut cx = Context::from_waker(&waker_b);
    assert_eq!(Pin::new(&mut d).poll(&mut cx), Poll::Pending);

    timer.fire();
    assert_eq!(b.hits(), 1, "the latest waker B was not woken");
    assert_eq!(a.hits(), 0, "the stale waker A was woken");
}

#[test]
fn same_waker_repolled_is_woken_once() {
    let (timer, mut d) = delay();
    let (a, waker_a) = counting();
    let mut cx = Context::from_waker(&waker_a);
    assert_eq!(Pin::new(&mut d).poll(&mut cx), Poll::Pending);
    assert_eq!(Pin::new(&mut d).poll(&mut cx), Poll::Pending);

    timer.fire();
    assert_eq!(a.hits(), 1);
}

#[test]
fn fired_before_first_poll_is_ready() {
    let (timer, mut d) = delay();
    timer.fire();
    let (a, waker_a) = counting();
    let mut cx = Context::from_waker(&waker_a);
    assert_eq!(Pin::new(&mut d).poll(&mut cx), Poll::Ready(()));
    assert_eq!(a.hits(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_spawned_waiter_finishes() {
    let (timer, d) = delay();
    let handle = tokio::spawn(d);
    yield_now().await;
    timer.fire();
    timeout(BOUND, handle)
        .await
        .expect("the waiter was never woken")
        .expect("the waiter task failed");
}

#[tokio::test(start_paused = true)]
async fn a_moved_future_still_finishes() {
    let (timer, d) = delay();
    // task one polls once, gives up and hands the delay back
    // (wrapped in Option: clippy rejects an async block that returns a future)
    let d = tokio::spawn(async move {
        let mut d = d;
        let first = poll_fn(|cx| Poll::Ready(Pin::new(&mut d).poll(cx))).await;
        assert_eq!(first, Poll::Pending);
        Some(d)
    })
    .await
    .expect("task one failed")
    .expect("task one did not hand the delay back");

    // task two awaits it now; task one is gone
    let handle = tokio::spawn(d);
    yield_now().await;
    timer.fire();
    timeout(BOUND, handle)
        .await
        .expect("the moved future was never woken")
        .expect("task two failed");
}
