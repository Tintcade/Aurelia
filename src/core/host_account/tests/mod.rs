use super::*;

#[test]
fn only_a_clear_answer_counts() {
    assert_eq!(answer(Some(LICENSED)), Some(true));
    assert_eq!(answer(Some(NOT_LICENSED)), Some(false));
    // Errors, clap's usage exit and signals.
    for code in [Some(NO_ANSWER), Some(1), Some(2), None] {
        assert_eq!(answer(code), None);
    }
}
