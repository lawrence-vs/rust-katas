//! Ingest a ledger CSV: one balance per account, bad rows reported, never a float.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Write};
use std::str::FromStr;

use csv::{ReaderBuilder, StringRecord};

/// Decimal places in an amount.
pub const SCALE: usize = 4;
/// Minor units in one whole unit (10^SCALE).
pub const UNITS_PER_WHOLE: u64 = 10_000;

/// An amount in ten-thousandths: `Amount(15_000)` is 1.5000.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Amount(pub u64);

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}.{:04}",
            self.0 / UNITS_PER_WHOLE,
            self.0 % UNITS_PER_WHOLE
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AmountError {
    #[error("amount is empty")]
    Empty,
    #[error("amount must be digits with at most one '.'")]
    Malformed,
    #[error("amount may contain only ASCII digits and one '.'")]
    InvalidDigit,
    #[error("amount has more than 4 decimal places")]
    TooManyDecimals,
    #[error("amount is too large")]
    Overflow,
}

#[derive(Debug, thiserror::Error)]
pub enum IngestError {
    #[error("reading or writing failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("reading the csv failed: {0}")]
    Csv(#[from] csv::Error),
    #[error("line {line}: the balance of account {account} would overflow")]
    Overflow { line: u64, account: u32 },
}

impl FromStr for Amount {
    type Err = AmountError;

    /// Parses `"1.5"`, `".5"` or `"1."` into ten-thousandths.
    /// CLUE: Stage 2. What is 0.57 as an `f64`, exactly? Which characters can an amount contain, and how many digits may follow the '.'?
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value: f64 = s.trim().parse().map_err(|_| AmountError::InvalidDigit)?;
        Ok(Amount((value * 10_000.0) as u64))
    }
}

#[derive(Debug)]
struct Row {
    account: u32,
    amount: Amount,
}

#[derive(Debug, thiserror::Error)]
enum RowError {
    #[error("bad row")]
    Bad,
}

fn parse_row(record: &StringRecord) -> Result<Row, RowError> {
    record[0].parse::<u64>().map_err(|_| RowError::Bad)?;
    let account = record[1].parse().map_err(|_| RowError::Bad)?;
    let amount = record[2].parse().map_err(|_| RowError::Bad)?;
    Ok(Row { account, amount })
}

/// Reads `id,account,amount` rows from `input` and writes `account,balance` to `out`, one line per account in order.
/// Each bad row is skipped and reported on `err` as `line N: bad FIELD "VALUE"` or `line N: missing FIELD`.
/// CLUE: Stage 1. What does a field look like before parsing, and what does the reader do with a row that has four fields under a three-field header? Look at what `csv::ReaderBuilder` can be told.
/// CLUE: Stage 3. Run `cargo test stage3`, then `cargo test --release stage3`. Why do they disagree, and which `u64` method says "this didn't fit" in both?
/// CLUE: Stage 4. How big is `text` for a million rows? What type does `from_reader` already accept?
/// CLUE: Stage 5. Which writer gets the bad-row line, and what does `record[2]` do on a row with two fields?
/// CLUE: Stage 6. Where does `let _ =` send the error from a full disk?
pub fn run<R: Read, W: Write, E: Write>(
    mut input: R,
    mut out: W,
    _err: E,
) -> Result<(), IngestError> {
    let mut text = String::new();
    input.read_to_string(&mut text)?;
    let mut rdr = ReaderBuilder::new().from_reader(text.as_bytes());
    let mut balances: BTreeMap<u32, Amount> = BTreeMap::new();
    for result in rdr.records() {
        let record = result?;
        let line = record.position().map_or(0, |p| p.line());
        let row = match parse_row(&record) {
            Ok(row) => row,
            Err(bad) => {
                writeln!(out, "line {line}: {bad}")?;
                continue;
            }
        };
        let balance = balances.entry(row.account).or_default();
        balance.0 += row.amount.0;
    }
    let _ = writeln!(out, "account,balance");
    for (account, balance) in &balances {
        let _ = writeln!(out, "{account},{balance}");
    }
    Ok(())
}
