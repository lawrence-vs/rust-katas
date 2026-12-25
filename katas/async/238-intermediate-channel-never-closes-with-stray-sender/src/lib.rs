use std::time::Duration;

use tokio::sync::mpsc;
use tokio::task::JoinHandle;

/// Lets other code add to the total while the jobs run.
pub struct Reporter {
    /// CLUE: a channel closes only when every `Sender` is gone. Does this field count?
    tx: mpsc::Sender<u64>,
}

impl Reporter {
    /// Adds `n` to the total. Returns `false` if the manager no longer listens.
    pub async fn report(&self, n: u64) -> bool {
        self.tx.send(n).await.is_ok()
    }
}

pub struct Run {
    /// Ends with the sum of every job and every accepted report.
    pub manager: JoinHandle<u64>,
    pub reporter: Reporter,
}

/// Spawns one worker per job: worker `j` sleeps `j` ms, then sends `j`.
///
/// CLUE: `drop(tx)` runs below. Count the `Sender`s still alive after the last worker returns.
pub fn start(jobs: Vec<u64>) -> Run {
    let (tx, mut rx) = mpsc::channel(8);
    let reporter = Reporter { tx: tx.clone() };
    for job in jobs {
        let tx = tx.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(job)).await;
            tx.send(job).await.is_ok()
        });
    }
    drop(tx);
    let manager = tokio::spawn(async move {
        let mut total = 0u64;
        while let Some(n) = rx.recv().await {
            total = total.saturating_add(n);
        }
        total
    });
    Run { manager, reporter }
}
