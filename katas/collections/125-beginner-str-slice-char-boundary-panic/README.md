# 125 beginner: str slicing panics off a char boundary

**Concept:** A `str` is UTF-8, so one character can take 1 to 4 bytes. `len()` and range slices (`&s[..n]`) count bytes, while `chars()` counts characters. A byte range that ends inside a character panics, and a count taken from `len()` is a byte count, not a character count. Order notes, display names and log lines arrive in UTF-8, and ASCII test data hides the bug.
**Source:** The Rust Programming Language, ch. 8.2 "Storing UTF-8 Encoded Text with Strings", https://doc.rust-lang.org/book/ch08-02-strings.html (idea only; no text or code copied)
**Fails with:** `is not a char boundary`
**Vault:** your note on str indexing: bytes, not characters

## Task
Make `cargo test` pass without changing the test. In `src/`: no `unwrap`, `expect` or `panic!`. Any byte index you slice at must be a char boundary, and the first character must be sliced out whole. A character count must count characters.

## Related concepts
### `str::is_char_boundary`
Reports whether a byte index is a safe place to cut a `str`, without panicking. Use it to check an offset you got from somewhere else.
```rust
let s = "Здравствуйте";
assert!(s.is_char_boundary(2));
assert!(!s.is_char_boundary(1));
```
### `String::truncate`
Shortens an owned `String` to a byte length in place, and panics if that length is not a char boundary. Use it on a buffer you own.
```rust
let mut s = String::from("ada");
s.truncate(2);
assert_eq!(s, "ad");
```

## Before you fix it
1. Run `cargo test`. Which test panics, and what does the panic say the byte index is inside of?
2. How many bytes is `"З"`, and how many characters is `"Здравствуйте"`? Check with `"З".len()` and `"Здравствуйте".chars().count()`.
3. Which test fails with a wrong value instead of a panic? Predict its numbers before you run it.

## Answer in the PR
1. Why is `"З"` one character but two bytes, and why does `&note[..1]` panic inside it?
2. What does `len()` count, and why is it the wrong number for a column that holds a fixed number of letters?
3. Your `first_char` ends its slice at a byte index. Where does that index come from, and why can it never land inside a character?
4. What does your `char_count` cost compared with `len()`, and when would you still keep a length in bytes?

## Think further
1. `"e\u{301}"` is an `e` plus a combining accent: one letter on screen. How many `char`s is it? What would you need to count what a user sees as letters?
2. A database column holds at most 32 bytes. Which `str` method says whether a byte offset is a safe cut? How would you find the largest safe offset at or below 32?
3. `first_char("")` returns `""` here. Should an empty note return `None` instead? What changes in the signature, and in the callers?
4. Where is `len()` the right answer? Think of buffer sizes and length prefixes on the wire.

## In the wild
- [`str::char_indices`](https://doc.rust-lang.org/std/primitive.str.html#method.char_indices) gives each character with the byte where it starts; [`str::chars`](https://doc.rust-lang.org/std/primitive.str.html#method.chars) gives the characters without offsets.
- [`str::is_char_boundary`](https://doc.rust-lang.org/std/primitive.str.html#method.is_char_boundary) and the "Panics" section of [`String::truncate`](https://doc.rust-lang.org/std/string/struct.String.html#method.truncate).
- Exchange-style: symbols and FIX tags are ASCII, so the bug hides in tests. A trader's display name or a free-text order note in UTF-8 then cuts a fixed-width log column in production and panics the task.
