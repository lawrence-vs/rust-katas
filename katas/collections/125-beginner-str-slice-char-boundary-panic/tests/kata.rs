use kata_collections_125::{char_count, first_char};

#[test]
fn first_char_of_a_cyrillic_word_is_two_bytes() {
    assert_eq!(first_char("Здравствуйте"), "З");
}

#[test]
fn char_count_counts_characters_not_bytes() {
    assert_eq!(char_count("Здравствуйте"), 12);
}

#[test]
fn ascii_is_one_byte_per_char() {
    assert_eq!(first_char("ada"), "a");
    assert_eq!(char_count("ada"), 3);
}

#[test]
fn empty_note() {
    assert_eq!(first_char(""), "");
    assert_eq!(char_count(""), 0);
}
