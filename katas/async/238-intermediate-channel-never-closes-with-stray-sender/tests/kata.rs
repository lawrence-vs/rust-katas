use std::time::Duration;

use kata_async_238::start;
use tokio::time::timeout;

#[tokio::test(start_paused = true)]
async fn manager_loop_ends_after_last_worker() {
    let run = start(vec![1, 2, 3]);
    let total = timeout(Duration::from_secs(5), run.manager).await;
    assert!(
        matches!(total, Ok(Ok(6))),
        "manager still waiting on recv() after every worker finished: {total:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn report_counts_while_workers_run() {
    let run = start(vec![10, 20]);
    assert!(
        run.reporter.report(5).await,
        "report refused while workers were still running"
    );
    let total = timeout(Duration::from_secs(5), run.manager).await;
    assert!(matches!(total, Ok(Ok(35))), "total was {total:?}, want 35");
}

#[tokio::test(start_paused = true)]
async fn report_after_run_ends_is_refused() {
    let run = start(vec![1]);
    let total = timeout(Duration::from_secs(5), run.manager).await;
    assert!(matches!(total, Ok(Ok(1))), "total was {total:?}, want 1");
    assert!(
        !run.reporter.report(7).await,
        "report accepted after the manager stopped"
    );
}
