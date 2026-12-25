use kata_async_237::{Receipt, handle};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn receipt_for_a_small_body() {
    let r = handle(b"ab\ncd\n".to_vec()).await.expect("no job panicked");
    assert_eq!(
        r,
        Receipt {
            len: 6,
            checksum: 414,
            lines: 2
        }
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn receipt_for_a_large_body() {
    let body: Vec<u8> = (0..100_000)
        .map(|i| if i % 10 == 9 { b'\n' } else { b'x' })
        .collect();
    let r = handle(body).await.expect("no job panicked");
    assert_eq!(
        r,
        Receipt {
            len: 100_000,
            checksum: 10_900_000,
            lines: 10_000
        }
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn receipt_for_an_empty_body() {
    let r = handle(Vec::new()).await.expect("no job panicked");
    assert_eq!(
        r,
        Receipt {
            len: 0,
            checksum: 0,
            lines: 0
        }
    );
}
