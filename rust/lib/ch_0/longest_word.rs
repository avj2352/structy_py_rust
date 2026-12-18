/// Returns the last longest word in O(n) time and O(1) extra space.
pub fn longest_word(sentence: &str) -> &str {
    // Count Unicode characters like Python's len(), instead of UTF-8 bytes.
    sentence
        .split(' ')
        .max_by_key(|word| word.chars().count())
        .unwrap_or_default()
}

#[test]
fn finds_the_last_longest_word() {
    assert_eq!(longest_word("what a wonderful world"), "wonderful");
    assert_eq!(longest_word("have a nice day"), "nice");
    assert_eq!(
        longest_word("the quick brown fox jumped over the lazy dog"),
        "jumped"
    );
    assert_eq!(longest_word("who did eat the ham"), "ham");
    assert_eq!(longest_word("potato"), "potato");
    assert_eq!(longest_word("éé  cat"), "cat");
    assert_eq!(longest_word(""), "");
}
