# 155 expert: capstone: a CSV ingest pipeline

**Concept:** Everything at once: read a ledger CSV the way a payments engine would. Trim every field and tolerate extra columns; parse amounts as exact four-place decimals without a float; make an overflowing balance an error in debug and release alike; stream the input instead of loading it; send each bad row, with its line and field, to a separate writer; and take any `Read` and `Write` so tests use in-memory buffers.
**Source:** own design (ledger import); csv `ReaderBuilder` docs, https://docs.rs/csv/1.4.0/csv/struct.ReaderBuilder.html; katas 36, 69, 70, 71, 72, 104 and 125
**Fails with:** `stage1_trims_fields_and_ragged_rows ... FAILED`
**Vault:** your MOC note linking the io, money, errors and capstone track notes

## Task
Make the six stages pass in order without changing the tests. Keep every public signature. In `src/`: no `f32` or `f64`, no `read_to_string` and no collecting the rows, no `unwrap`, `expect`, `panic!` or `record[i]`. Output is `account,balance` and then one `account,balance` line per account in ascending order, with four decimal places. A bad row is reported on `err` as `line N: bad FIELD "VALUE"` or `line N: missing FIELD`, where N is the file line (the header is line 1). Extra columns are ignored; a missing column is a bad row.

## Related concepts
None: no close siblings.

## Stages

Work in order. After each stage, write down your **Observation** (what the test showed), a **Question** it raised, and the **Insight** you'd keep. Put all three in the PR.

1. `stage1_trims_fields_and_ragged_rows`: a file from a spreadsheet is not as tidy as your test data.
2. `stage2_exact_four_place_decimals`: an amount is digits, not a float.
3. `stage3_overflow_is_an_error`: a build profile must not change the answer.
4. `stage4_stream_big_file_flat_memory`: a million rows, one row in memory.
5. `stage5_bad_rows_to_stderr_data_to_stdout`: the data stream holds only data.
6. `stage6_generic_read_write`: a full disk is an error, on both writers.

## Before you fix it
1. Run `cargo test stage1`. Which line stopped the run, and what did the reader say about it?
2. Run `cargo test stage3` and `cargo test --release stage3`. Write down both results before reading any code.

## Answer in the PR
1. Stages 1–6: an Observation, a Question and an Insight for each.
2. Stage 2: why does `0.57` come out as `5699` through `f64`? Which of your checks would panic on `"1.5€"` if you sliced by byte index (kata 125)?
3. Stage 3: what does `+=` do on overflow in each profile, and which setting decides that (kata 104)?
4. Stage 4: what is still in memory for each row once your fix is in, and what grows with the number of accounts?
5. Stage 5: why must the bad-row report not go to the data writer? What would a downstream `sort` or `import` do with it?
6. Which earlier kata does each stage come from?

## Think further
1. A row with invalid UTF-8 stops the run here. Which csv errors still leave the next row readable (kata 72), and would `byte_records` change your answer?
2. Amounts become signed (withdrawals). What changes in `Amount`, and which overflow can happen now that couldn't before?
3. Extra columns are ignored. When is that the wrong policy, and how would you reject only non-empty extras?
4. Kata 70 rejects `.5` and `1.`; this kata accepts them. Which would you choose for a partner's file, and where would you write that decision down?
5. Ten million distinct accounts: the input streams, but what still grows, and how would you bound it?

## In the wild
- csv [`ReaderBuilder::trim`](https://docs.rs/csv/1.4.0/csv/struct.ReaderBuilder.html#method.trim) and [`flexible`](https://docs.rs/csv/1.4.0/csv/struct.ReaderBuilder.html#method.flexible): the two settings real exports need.
- The Rust Reference, [integer overflow](https://doc.rust-lang.org/reference/expressions/operator-expr.html#overflow), and Cargo's [`overflow-checks`](https://doc.rust-lang.org/cargo/reference/profiles.html#overflow-checks): debug panics, release wraps, unless you use `checked_*`.
- Rust API Guidelines [C-RW-VALUE](https://rust-lang.github.io/api-guidelines/interoperability.html#c-rw-value): take `R: Read` / `W: Write` by value.
- Command-line tools write data to stdout and diagnostics to stderr, so a pipe carries only data.

In a review, check:
- `f64` anywhere on the amount path, including `as f64` "just to parse".
- `+=` on a running total of money.
- `read_to_string`, `read_to_end` or `collect` on an input of unknown size.
- `println!`, `eprintln!` or `let _ = writeln!` in a library function.
- `record[i]` on a row whose length nobody checked.
