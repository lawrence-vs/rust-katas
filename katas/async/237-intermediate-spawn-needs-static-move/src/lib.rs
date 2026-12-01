use tokio::task::JoinError;

/// What the handler reports for one request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Receipt {
    pub len: usize,
    pub checksum: u64,
    pub lines: usize,
}

/// Sum of every byte.
pub fn checksum(body: &[u8]) -> u64 {
    body.iter().map(|&b| u64::from(b)).sum()
}

/// Number of `\n` bytes.
pub fn count_lines(body: &[u8]) -> usize {
    body.iter().filter(|&&b| b == b'\n').count()
}

/// Runs two background jobs over the request body and reports on it.
/// CLUE: `tokio::spawn` may keep a task running after `handle` returns. What would `&body` point at then?
/// CLUE: Do what the `help:` under E0373 says, then build again. Which line breaks next, and why?
/// CLUE: Both jobs and the receipt only read `body`. Must it have exactly one owner, and must the jobs be spawned at all?
pub async fn handle(body: Vec<u8>) -> Result<Receipt, JoinError> {
    let sum_job = tokio::spawn(async { checksum(&body) });
    let lines_job = tokio::spawn(async { count_lines(&body) });
    let sum = sum_job.await?;
    let lines = lines_job.await?;
    Ok(Receipt {
        len: body.len(),
        checksum: sum,
        lines,
    })
}
