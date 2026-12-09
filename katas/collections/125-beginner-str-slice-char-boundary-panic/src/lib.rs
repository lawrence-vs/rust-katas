/// The first character of an order note, as text, for a one-letter tag.
/// CLUE: A range on a `str` counts bytes. How many bytes does the first letter of a Cyrillic word take?
/// CLUE: What does the range end have to land on for the slice to be valid UTF-8?
pub fn first_char(note: &str) -> &str {
    &note[..1]
}

/// How many characters a note has, for a column that holds a fixed number of letters.
/// CLUE: What does `len()` count on a `str`, and what does the column count?
pub fn char_count(note: &str) -> usize {
    note.len()
}
