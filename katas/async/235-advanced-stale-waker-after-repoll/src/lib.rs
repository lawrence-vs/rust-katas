//! A delay that a timer fires by hand: one task awaits `Delay`, the timer
//! calls `Timer::fire`. Std only; tokio drives one test.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

struct Shared {
    fired: bool,
    waker: Option<Waker>,
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Makes a connected pair: fire one side, await the other.
pub fn delay() -> (Timer, Delay) {
    let shared = Arc::new(Mutex::new(Shared {
        fired: false,
        waker: None,
    }));
    (
        Timer {
            shared: Arc::clone(&shared),
        },
        Delay { shared },
    )
}

pub struct Timer {
    shared: Arc<Mutex<Shared>>,
}

impl Timer {
    /// Fires the delay once; consumes self.
    ///
    /// CLUE: Which poll put this waker in the slot?
    pub fn fire(self) {
        let waker = {
            let mut s = lock(&self.shared);
            s.fired = true;
            s.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

pub struct Delay {
    shared: Arc<Mutex<Shared>>,
}

impl Future for Delay {
    type Output = ();

    /// CLUE: The second poll brings a different `cx`. What happens to it here?
    /// CLUE: Who is waiting on this future now, the task that polled first or the one that polled last?
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut s = lock(&self.shared);
        if s.fired {
            return Poll::Ready(());
        }
        if s.waker.is_none() {
            s.waker = Some(cx.waker().clone());
        }
        Poll::Pending
    }
}
