use kata_capstone_155::{Amount, AmountError, IngestError, run};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::{self, Cursor, Read, Write};

// Counts live bytes on the current thread only, so parallel tests don't add noise.
thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static LIVE: Cell<isize> = const { Cell::new(0) };
    static PEAK: Cell<isize> = const { Cell::new(0) };
}

struct PeakOnThisThread;

fn record(delta: isize) {
    let _ = TRACKING.try_with(|t| {
        if t.get() {
            let _ = LIVE.try_with(|live| {
                live.set(live.get() + delta);
                let _ = PEAK.try_with(|peak| {
                    if live.get() > peak.get() {
                        peak.set(live.get());
                    }
                });
            });
        }
    });
}

unsafe impl GlobalAlloc for PeakOnThisThread {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            record(layout.size() as isize);
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        record(-(layout.size() as isize));
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            record(new_size as isize - layout.size() as isize);
        }
        p
    }
}

#[global_allocator]
static ALLOC: PeakOnThisThread = PeakOnThisThread;

fn start_tracking() {
    LIVE.with(|l| l.set(0));
    PEAK.with(|p| p.set(0));
    TRACKING.with(|t| t.set(true));
}

fn stop_tracking() -> isize {
    TRACKING.with(|t| t.set(false));
    PEAK.with(|p| p.get())
}

/// A reader that writes one CSV row at a time into a reused line buffer.
struct GeneratedRows {
    rows: u64,
    next: u64,
    line: Vec<u8>,
    pos: usize,
}

impl GeneratedRows {
    fn new(rows: u64) -> Self {
        GeneratedRows {
            rows,
            next: 0,
            line: Vec::with_capacity(64),
            pos: 0,
        }
    }
}

impl Read for GeneratedRows {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.pos == self.line.len() {
            self.line.clear();
            self.pos = 0;
            if self.next == 0 {
                self.line.extend_from_slice(b"id,account,amount\n");
                self.next = 1;
            } else {
                let i = self.next - 1;
                if i >= self.rows {
                    return Ok(0);
                }
                writeln!(self.line, "{i},{},1.5", i % 10)?;
                self.next += 1;
            }
        }
        let n = buf.len().min(self.line.len() - self.pos);
        buf[..n].copy_from_slice(&self.line[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}

/// A writer whose every write fails, like a full disk.
struct Full;

impl Write for Full {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("disk full"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn ingest(input: &[u8]) -> (Result<(), IngestError>, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = run(input, &mut out, &mut err);
    (
        result,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn stage1_trims_fields_and_ragged_rows() {
    let input =
        b"id , account , amount\r\n 1 , 1 , 1.5 \r\n2,1,2\r\n3,2,0.25,\r\n4,2,0.25,late fee\r\n";
    let (result, out, err) = ingest(input);
    assert!(
        result.is_ok(),
        "a padded or ragged row stopped the run: {result:?}"
    );
    assert_eq!(out, "account,balance\n1,3.5000\n2,0.5000\n");
    assert_eq!(err, "");
}

#[test]
fn stage2_exact_four_place_decimals() {
    let ok: &[(&str, u64)] = &[
        ("1.0", 10_000),
        (".5", 5_000),
        ("1.", 10_000),
        ("0.57", 5_700),
        ("12", 120_000),
        ("0.0001", 1),
        ("007.25", 72_500),
        ("1844674407370955.1615", u64::MAX),
    ];
    for &(input, units) in ok {
        assert_eq!(
            input.parse::<Amount>(),
            Ok(Amount(units)),
            "{input:?} should parse"
        );
    }

    let bad: &[(&str, AmountError)] = &[
        ("1.23456", AmountError::TooManyDecimals),
        ("1e3", AmountError::InvalidDigit),
        ("-1", AmountError::InvalidDigit),
        ("+1", AmountError::InvalidDigit),
        ("NaN", AmountError::InvalidDigit),
        ("1.5€", AmountError::InvalidDigit),
        ("", AmountError::Empty),
        (".", AmountError::Malformed),
        ("1.2.3", AmountError::Malformed),
        ("1844674407370955.1616", AmountError::Overflow),
        ("99999999999999999999", AmountError::Overflow),
    ];
    for &(input, want) in bad {
        assert_eq!(
            input.parse::<Amount>(),
            Err(want),
            "{input:?} should be {want:?}"
        );
    }

    let (result, out, err) = ingest(b"id,account,amount\n1,1,0.57\n2,1,.5\n3,1,1.\n");
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(out, "account,balance\n1,2.0700\n");
    assert_eq!(err, "");
}

#[test]
fn stage3_overflow_is_an_error() {
    let (result, out, _) =
        ingest(b"id,account,amount\n1,7,1000000000000000\n2,7,1000000000000000\n");
    assert!(
        matches!(
            &result,
            Err(IngestError::Overflow {
                line: 3,
                account: 7
            })
        ),
        "two huge amounts must overflow on line 3, got {result:?}"
    );
    assert_eq!(out, "");

    let (result, out, _) = ingest(b"id,account,amount\n1,9,1844674407370955.1615\n2,9,0.0001\n");
    assert!(
        matches!(
            &result,
            Err(IngestError::Overflow {
                line: 3,
                account: 9
            })
        ),
        "a sum at u64::MAX plus one must overflow, got {result:?}"
    );
    assert_eq!(out, "");

    let (result, out, _) = ingest(b"id,account,amount\n1,8,1844674407370955.1615\n");
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(out, "account,balance\n8,1844674407370955.1615\n");
}

#[test]
fn stage4_stream_big_file_flat_memory() {
    const ROWS: u64 = 1_000_000;
    const LIMIT: isize = 1 << 20;

    let rows = GeneratedRows::new(ROWS);
    let mut out = Vec::with_capacity(4096);
    let mut err = Vec::new();

    start_tracking();
    let result = run(rows, &mut out, &mut err);
    let peak = stop_tracking();

    assert!(result.is_ok(), "{result:?}");
    let mut expected = String::from("account,balance\n");
    for a in 0..10 {
        expected.push_str(&format!("{a},150000.0000\n"));
    }
    assert_eq!(String::from_utf8(out).unwrap(), expected);
    assert_eq!(err, b"");
    assert!(
        peak < LIMIT,
        "peak allocation grew with the file: {peak} bytes live at once for {ROWS} rows (limit {LIMIT})"
    );
}

#[test]
fn stage5_bad_rows_to_stderr_data_to_stdout() {
    let input = b"id,account,amount\n1,1,1.5\n2,1,abc\n3,2\n4,2,2.25\nx,3,1.0\n6,3,\n7,3,0.25\n";
    let (result, out, err) = ingest(input);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        out, "account,balance\n1,1.5000\n2,2.2500\n3,0.2500\n",
        "the data writer holds only good output"
    );
    assert_eq!(
        err,
        "line 3: bad amount \"abc\"\nline 4: missing amount\nline 6: bad id \"x\"\nline 7: bad amount \"\"\n"
    );
}

#[test]
fn stage6_generic_read_write() {
    let mut out = Vec::new();
    let result = run(
        Cursor::new(b"id,account,amount\n1,1,1.5\n".to_vec()),
        &mut out,
        io::sink(),
    );
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "account,balance\n1,1.5000\n"
    );

    let result = run(&b"id,account,amount\n1,1,1.5\n"[..], Full, io::sink());
    assert!(
        matches!(&result, Err(IngestError::Io(_))),
        "a failing data writer was ignored: {result:?}"
    );

    let result = run(&b"id,account,amount\n1,1,abc\n"[..], io::sink(), Full);
    assert!(
        matches!(&result, Err(IngestError::Io(_))),
        "a failing error writer was ignored: {result:?}"
    );
}
