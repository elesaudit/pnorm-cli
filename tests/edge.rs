#[path = "../src/normalize.rs"]
mod normalize;

use normalize::{normalize, PathError};

#[test]
fn empty_input_is_rejected() {
    assert_eq!(normalize("").unwrap_err(), PathError::Empty);
}

#[test]
fn nul_byte_is_rejected() {
    assert_eq!(normalize("a\0b").unwrap_err(), PathError::NulByte);
}

#[test]
fn trailing_separators_are_dropped() {
    assert_eq!(normalize("logs//").unwrap().text, "logs");
}

#[test]
fn single_dot_stays_relative() {
    let out = normalize(".").unwrap();
    assert_eq!(out.text, ".");
    assert!(!out.had_parent);
    assert!(!out.escaped);
}
