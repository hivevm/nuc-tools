//! The draft and the message of `nuc branch handoff`, the pure parts of its core.
//! Verifies: API-branch-handoff-fills-measures

use super::*;

const DRAFT_TEXT: &str = "docs(handoff): the work\n\n## Summary\n\nWhat.\n\n## Proof\n\n\
                          - Tests: t\n- Measures: review rounds 2 | repeats 1\n\n## Review\n\nDone.\n";

/// A draft is read around its one Measures line, with a trailing trailer Lane: taken apart (§2).
#[test]
fn a_draft_is_read_around_its_measures_line() {
    let draft = draft(DRAFT_TEXT.as_bytes()).expect("a draft");
    assert_eq!(draft.rounds, 2);
    assert_eq!(draft.repeats, 1);
    assert!(draft.before.ends_with("- Tests: t"), "{:?}", draft.before);
    assert!(draft.after.starts_with("\n## Review"), "{:?}", draft.after);
    assert_eq!(draft.lane, None);

    let laned = format!("{DRAFT_TEXT}\nLane: risky\n");
    let draft = super::draft(laned.as_bytes()).expect("a draft with a lane");
    assert_eq!(draft.lane.as_deref(), Some("risky"));
    let trailing = format!("{DRAFT_TEXT}\nLane: risky\n\n\n");
    let draft = super::draft(trailing.as_bytes()).expect("a lane before blank lines");
    assert_eq!(draft.lane.as_deref(), Some("risky"));
    assert!(!draft.after.contains("Lane:"), "{:?}", draft.after);
}

/// A draft without its Measures line, with two, with one out of form, or with a trailer nuc
/// writes, is refused, each saying why (§2).
#[test]
fn a_draft_out_of_form_is_refused() {
    let cases = [
        (
            DRAFT_TEXT.replace("- Measures: review rounds 2 | repeats 1\n", ""),
            "0 Measures:",
        ),
        (
            DRAFT_TEXT.replace(
                "## Review",
                "- Measures: review rounds 1 | repeats 0\n\n## Review",
            ),
            "2 Measures:",
        ),
        (
            DRAFT_TEXT.replace(
                "review rounds 2 | repeats 1",
                "checks 3 s | review rounds 2",
            ),
            "not in the form",
        ),
        (
            format!("{DRAFT_TEXT}\nReviewed-tree: abc\n"),
            "Reviewed-tree: abc",
        ),
        (
            DRAFT_TEXT.replace("## Review", "Lane: normal\n\n## Review"),
            "trailer Lane:",
        ),
    ];
    for (text, says) in cases {
        let why = draft(text.as_bytes()).expect_err(&text);
        assert!(why.contains(says), "{why}");
    }
    assert!(draft(b"\xff").is_err());
}

/// The message fills the Measures line in the form of the hand-off and ends in the trailers, the
/// lane first; `tokens -` where none were counted (§3, §4).
#[test]
fn the_message_fills_the_measures_line_and_the_trailers() {
    let draft = draft(DRAFT_TEXT.as_bytes()).expect("a draft");
    let text = message(
        &draft,
        42,
        Some((10, 2000)),
        Some("normal"),
        "tree1",
        "base1",
    );
    assert!(
        text.contains(
            "\n- Measures: checks 42 s | review rounds 2 | repeats 1 | tokens 10 + 2000 cached\n"
        ),
        "{text}"
    );
    assert!(
        text.ends_with("Done.\n\nLane: normal\nReviewed-tree: tree1\nReviewed-base: base1\n"),
        "{text}"
    );
    let text = message(&draft, 1, None, None, "t", "b");
    assert!(text.contains("| tokens -\n"), "{text}");
    assert!(
        text.ends_with("\n\nReviewed-tree: t\nReviewed-base: b\n"),
        "{text}"
    );
}
