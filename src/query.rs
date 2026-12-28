//! Layout by the room a part is given, as container queries (`@container`) in the web
//!. A narrow panel does not cut its secondary words to "…" one letter at a time:
//! by one rule they go whole, and the name keeps its room. The rule is the same for every row:
//! the name keeps at least [`NAME_MIN`]; a secondary word (a rate, a count, a parent folder) is
//! shown only when the name still has that much beside it.

/// The least room a name keeps beside its secondary words: six spacing steps (24 px each) — about
/// a dozen letters of the list's text, enough to tell names apart.
pub const NAME_MIN: f32 = 4.0 * crate::standard::scale::SPACE_6;

/// Whether a secondary word `extra` wide (with its gap) goes beside a name in `room`: the name
/// keeps at least [`NAME_MIN`].
pub fn beside(room: f32, extra: f32) -> bool {
    room - extra >= NAME_MIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secondary_word_goes_when_the_name_would_get_too_little() {
        assert!(beside(NAME_MIN + 30.0, 30.0));
        assert!(!beside(NAME_MIN + 29.0, 30.0));
        assert!(
            !beside(40.0, 0.0),
            "a name narrower than the least keeps all the room it has"
        );
    }
}
