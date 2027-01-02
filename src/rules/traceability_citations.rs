//! Part 3 of the template's `scripts/check-traceability.sh`: every identifier a `Verifies:`
//! marker cites names an ADR of `docs/adr/` that is in force, or a criterion of
//! `docs/SPECIFICATION.md` (ADR-0002). `and` joins the identifiers of a marker, and a marker split
//! over two lines fails (NUC-decisions-cite-tests §2). A marker, or a block of markers on lines
//! next to each other that a marker opens, that names one identifier twice with a clause in
//! common, or twice without a clause, fails (API-citations-refuse-repeats-per-block).
//! Each identifier of a marker is read with the clauses after it
//! (API-markers-read-each-identifier).

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::adr;
use crate::bash;
use crate::finding::Finding;
use crate::traceability;
use std::collections::BTreeSet;

pub const RULE_ID: &str = "traceability/citations";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &[
        "missing",
        "inactive",
        "criterion",
        "malformed",
        "split",
        "repeated",
    ],
    explain: "Every identifier a 'Verifies:' marker cites, in a file git does not ignore that is \
              not Markdown, names an ADR that exists in docs/adr/ and is neither superseded nor \
              rejected, or a criterion G-n or Q-n of docs/SPECIFICATION.md. A test that cites \
              what does not exist, or a decision no longer in force, verifies nothing the record \
              still asks for. An ADR is cited by its identifier of category and slug, and a cited \
              word of another form is malformed. A marker joins its identifiers by spaces, commas, or 'and', and stands on one line: one that \
              ends in a comma or 'and', with a line of identifiers only after it, behind a comment \
              mark or none, fails as split, since that line cites nothing. The rest of a line \
              after its last marker is read for the split. A marker, or markers that open lines next to each other, fail as repeated where \
              they name one identifier twice with a clause in common, or twice without a \
              clause: the trace of a move of citations nobody finished reading.",
    decides: &[
        "NUC-decisions-cite-tests §2",
        "NUC-decisions-cite-tests §6",
        "API-markers-read-each-identifier",
    ],
    reads: &[Input::Markers, Input::Adr, Input::Specification],
    since: EARLIEST,
    check: |inputs| match traceability::unspaced(&inputs.markers) {
        Some(refusal) => Outcome {
            refusal: Some(refusal),
            ..Outcome::default()
        },
        None => check(inputs).into(),
    },
};

/// What a cited word must be, as the bash words it.
const MALFORMED: &str = "which is no identifier: <CAT>-<slug> of two to five words, G-n, or Q-n";

/// What a split marker fails with, as the bash words it.
const SPLIT: &str = "a marker split over two lines, whose next line's identifiers it does not cite \
                     — write the marker on one line (NUC-decisions-cite-tests §2)";

/// The findings in the bash's order: by file and line, a split marker before what its line cites.
fn check(inputs: &Inputs) -> Vec<Finding> {
    let mut found: Vec<Finding> = traceability::split(&inputs.markers)
        .into_iter()
        .map(|(file, line)| Finding {
            rule: RULE_ID,
            reason: "split",
            file,
            line: Some(line),
            message: SPLIT.to_owned(),
        })
        .collect();
    found.extend(cited(inputs));
    found.extend(
        traceability::repeated(&inputs.markers)
            .into_iter()
            .map(|citation| Finding {
                rule: RULE_ID,
                reason: "repeated",
                file: citation.file,
                line: Some(citation.line),
                message: format!(
                    "names '{}' twice in one marker or in one block of markers — cite it once \
                     (API-citations-refuse-repeats-per-block)",
                    citation.id
                ),
            }),
    );
    found.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    found
}

/// The findings of the identifiers the markers cite.
fn cited(inputs: &Inputs) -> Vec<Finding> {
    let criteria = traceability::criteria(inputs.specification.as_deref()).ids;
    let (known, inactive) = record(&inputs.adr);
    traceability::citations(&inputs.markers)
        .into_iter()
        .filter_map(|citation| {
            let criterion = citation.id.starts_with(['G', 'Q'])
                && citation.id[1..]
                    .strip_prefix('-')
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
            let (reason, why) = if !criterion && !adr::is_identifier(&citation.id) {
                ("malformed", MALFORMED)
            } else if !criterion {
                if !known.contains(&citation.id) {
                    ("missing", "which does not exist in docs/adr/")
                } else if inactive.contains(&citation.id) {
                    (
                        "inactive",
                        "which is superseded or rejected — a test cannot verify a decision no \
                         longer in force",
                    )
                } else {
                    return None;
                }
            } else if criteria.contains(&citation.id) {
                return None;
            } else {
                (
                    "criterion",
                    "which is not a criterion of docs/SPECIFICATION.md",
                )
            };
            Some(Finding {
                rule: RULE_ID,
                reason,
                file: citation.file,
                line: Some(citation.line),
                message: format!("cites '{}', {why}", citation.id),
            })
        })
        .collect()
}

/// The identifiers of the ADR files named by category, each its name, and those of the files
/// whose status line carries 🔴 or ⚪ but not 🟢, as the bash's `case` sorts them.
fn record(dir: &adr::Dir) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut known = BTreeSet::new();
    let mut inactive = BTreeSet::new();
    for (name, header) in adr::named_headers(dir) {
        let id = name.strip_suffix(".md").unwrap_or(name).to_owned();
        let status = header.field("Status").unwrap_or(b"");
        if !bash::contains(status, "🟢".as_bytes())
            && (bash::contains(status, "🔴".as_bytes()) || bash::contains(status, "⚪".as_bytes()))
        {
            inactive.insert(id.clone());
        }
        known.insert(id);
    }
    (known, inactive)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{adr_id, cat_id, mark};

    /// The identifier of the ADR the tests call `n`.
    fn id(n: u32) -> String {
        cat_id("SEC", &format!("decision-{n}"))
    }

    fn adr_file(n: u32, status: &str) -> (String, Vec<u8>) {
        (
            format!("{}.md", id(n)),
            format!("# {}: decision\n\n- **Status:** {status}\n", id(n)).into_bytes(),
        )
    }

    fn inputs(spec: &str, adrs: &[(u32, &str)], files: &[(&str, &str)]) -> Inputs {
        Inputs {
            specification: Some(spec.as_bytes().to_vec()),
            adr: adrs.iter().map(|&(n, s)| adr_file(n, s)).collect(),
            markers: files
                .iter()
                .map(|&(f, text)| (f.to_owned(), text.as_bytes().to_vec()))
                .collect(),
            ..Inputs::default()
        }
    }

    const SPEC: &str = "## Goals / Success Criteria\n\n- **G-1** — it works.\n\n\
                        ## Quality Goals\n\n- **Q-1** — fast enough.\n";

    fn messages(inputs: &Inputs) -> Vec<String> {
        check(inputs)
            .into_iter()
            .map(|f| format!("{}:{}: {}", f.file, f.line.unwrap(), f.message))
            .collect()
    }

    /// The specification of the template's fixtures, with the goals given and the quality goal
    /// given.
    fn spec(goals: &[&str], quality: &str) -> String {
        let goals: String = goals.iter().map(|g| format!("- {g}\n")).collect();
        format!(
            "# Specification\n\n## Goals / Success Criteria\n\n{goals}\n## Quality Goals\n\n\
             {quality}\n\n## Non-Goals\n\n- none\n"
        )
    }

    const Q1: &str = "- **Q-1** — fast enough.";

    #[test]
    fn a_citation_names_an_adr_in_force_or_a_criterion() {
        let g1 = spec(&["**G-1** — it works."], Q1);
        let g2 = spec(&["**G-1** — it works.", "**G-2** — it also works."], Q1);
        let text = format!("{}{}", mark(&id(1)), mark("G-1"));
        assert!(
            messages(&inputs(
                &g1,
                &[(1, "🟢 accepted")],
                &[("tests/t.txt", &text)]
            ))
            .is_empty()
        );
        let text = mark(&format!("{}, G-1 G-2", id(1)));
        assert!(
            messages(&inputs(
                &g2,
                &[(1, "🟢 accepted")],
                &[("tests/t.txt", &text)]
            ))
            .is_empty()
        );
        // A G-n filed under Quality Goals is still a criterion a marker may cite.
        let wrong = spec(
            &["**G-1** — it works."],
            "- **G-2** — a goal filed under quality.",
        );
        let text = mark("G-1 G-2");
        assert!(
            messages(&inputs(
                &wrong,
                &[(1, "🟡 proposed")],
                &[("tests/t.txt", &text)]
            ))
            .is_empty()
        );
        assert_eq!(
            messages(&inputs(
                &g1,
                &[(1, "🟡 proposed")],
                &[("tests/t.txt", &mark("G-1 G-9"))]
            )),
            ["tests/t.txt:1: cites 'G-9', which is not a criterion of docs/SPECIFICATION.md"]
        );
        let text = mark(&format!("G-1 {}", id(42)));
        assert_eq!(
            messages(&inputs(
                &g1,
                &[(1, "🟡 proposed")],
                &[("tests/t.txt", &text)]
            )),
            [format!(
                "tests/t.txt:1: cites '{}', which does not exist in docs/adr/",
                id(42)
            )]
        );
        let superseded = format!("⚪ superseded by {}", id(2));
        let text = mark(&format!("G-1 {} {}", id(1), id(2)));
        assert_eq!(
            messages(&inputs(
                &g1,
                &[(1, &superseded), (2, "🟢 accepted")],
                &[("tests/t.txt", &text)]
            )),
            [format!(
                "tests/t.txt:1: cites '{}', which is superseded or rejected — a test cannot \
                 verify a decision no longer in force",
                id(1)
            )]
        );
    }

    #[test]
    fn a_status_with_green_is_in_force_and_one_without_a_status_line_is_known() {
        let (known, inactive) = record(
            &[
                adr_file(1, "🟢 accepted, once ⚪"),
                adr_file(2, "🔴 rejected"),
                (
                    format!("{}.md", id(3)),
                    format!("# {}: x\n", id(3)).into_bytes(),
                ),
                (
                    "0004-x.md".to_owned(),
                    "- **Status:** 🔴\n".as_bytes().to_vec(),
                ),
            ]
            .into_iter()
            .collect(),
        );
        assert_eq!(known.into_iter().collect::<Vec<_>>(), [id(1), id(2), id(3)]);
        assert_eq!(inactive.into_iter().collect::<Vec<_>>(), [id(2)]);
    }

    #[test]
    fn without_a_specification_every_criterion_cited_is_reported() {
        let mut inputs = inputs(SPEC, &[], &[("t.rs", &mark("G-1"))]);
        inputs.specification = None;
        assert_eq!(
            messages(&inputs),
            ["t.rs:1: cites 'G-1', which is not a criterion of docs/SPECIFICATION.md"]
        );
    }

    #[test]
    fn an_adr_is_cited_by_its_name_and_another_form_is_malformed() {
        let (new, old) = (cat_id("SEC", "new-rule"), cat_id("SEC", "old-rule"));
        let marks = format!(
            "{} {} {} {} {} {} {}",
            new,
            old,
            cat_id("SEC", "gone-away"),
            cat_id("SEC", "gone"),
            cat_id("API", "a-b-c-d-e-f"),
            adr_id(1),
            "G-1 Q-9"
        );
        let inputs = Inputs {
            specification: Some(spec(&["**G-1** — it works."], Q1).into_bytes()),
            adr: [
                (format!("{new}.md"), "- **Status:** 🟢 accepted\n"),
                (format!("{old}.md"), "- **Status:** ⚪ superseded\n"),
                ("0001-decision.md".to_owned(), "- **Status:** 🟢 accepted\n"),
            ]
            .into_iter()
            .map(|(n, t)| (n, t.as_bytes().to_vec()))
            .collect(),
            markers: [("tests/t.txt".to_owned(), mark(&marks).into_bytes())].into(),
            ..Inputs::default()
        };
        let found: Vec<(&str, String)> = check(&inputs)
            .into_iter()
            .map(|f| (f.reason, f.message))
            .collect();
        let why = "which is no identifier: <CAT>-<slug> of two to five words, G-n, or Q-n";
        assert_eq!(
            found,
            [
                (
                    "inactive",
                    format!(
                        "cites '{old}', which is superseded or rejected — a test cannot verify a \
                         decision no longer in force"
                    )
                ),
                (
                    "missing",
                    format!(
                        "cites '{}', which does not exist in docs/adr/",
                        cat_id("SEC", "gone-away")
                    )
                ),
                (
                    "malformed",
                    format!("cites '{}', {why}", cat_id("SEC", "gone"))
                ),
                (
                    "malformed",
                    format!("cites '{}', {why}", cat_id("API", "a-b-c-d-e-f"))
                ),
                ("malformed", format!("cites '{}', {why}", adr_id(1))),
                (
                    "criterion",
                    "cites 'Q-9', which is not a criterion of docs/SPECIFICATION.md".to_owned()
                ),
            ]
        );
    }

    // A split marker fails before what its line cites, and `and` joins the identifiers of a
    // marker.
    #[test]
    fn a_split_marker_fails_and_and_joins_the_identifiers() {
        let g1 = spec(&["**G-1** — it works."], Q1);
        let text = format!(
            "# {}# {}\n# {}",
            mark("G-1, G-9,"),
            id(1),
            mark(&format!("G-1 and {}", id(42)))
        );
        let found = inputs(&g1, &[(1, "🟢 accepted")], &[("t.sh", &text)]);
        let reasons: Vec<_> = check(&found)
            .into_iter()
            .map(|f| (f.reason, f.line.unwrap()))
            .collect();
        assert_eq!(reasons, [("split", 1), ("criterion", 1), ("missing", 3)]);
        let found = inputs(&g1, &[], &[("t.sh", &text)]);
        assert_eq!(
            check(&found)[0].message,
            "a marker split over two lines, whose next line's identifiers it does not cite — \
             write the marker on one line (NUC-decisions-cite-tests §2)"
        );
    }

    /// The line after a marker split by a comma is read, so a space of a UTF-8 locale there is not
    /// decided.
    #[test]
    fn a_space_after_a_split_marker_is_not_decided() {
        let text = format!("# {}#\u{3000}Q-1\n", mark("G-1,"));
        let inputs = inputs(SPEC, &[], &[("t.sh", &text)]);
        assert!((RULE.check)(&inputs).refusal.is_some());
    }

    /// The findings of a tree, as the shell reads it.
    fn repeated(files: &[(&str, &str)]) -> Vec<String> {
        let found = inputs(
            &spec(&["**G-1** — it works."], Q1),
            &[(1, "🟢 accepted")],
            files,
        );
        check(&found)
            .into_iter()
            .map(|f| {
                format!(
                    "{}:{}: {} [{}:{}]",
                    f.file,
                    f.line.unwrap(),
                    f.message,
                    f.rule,
                    f.reason
                )
            })
            .collect()
    }

    /// The message of a finding `repeated` on `name` at `file:line`, with its key.
    fn repeat(at: &str, name: &str) -> String {
        format!(
            "{at}: names '{name}' twice in one marker or in one block of markers — cite it once \
             (API-citations-refuse-repeats-per-block) [traceability/citations:repeated]"
        )
    }

    // Verifies: API-citations-refuse-repeats-per-block
    #[test]
    fn a_marker_that_names_one_identifier_twice_fails_once_per_identifier() {
        let text = format!(
            "{}{}",
            mark(&format!("G-1, {}, G-1 and {} G-1", id(1), id(1))),
            mark("G-1")
        );
        assert_eq!(
            repeated(&[("t.rs", &text)]),
            [repeat("t.rs:1", "G-1"), repeat("t.rs:1", &id(1))]
        );
        // Two markers that each name G-1 once pass on one line, and in two files.
        let twice = format!("{} {}", mark("G-1").trim_end(), mark("G-1"));
        let files = [
            ("a.rs", twice.as_str()),
            ("b.rs", text.lines().nth(1).unwrap()),
        ];
        assert_eq!(repeated(&files), Vec::<String>::new());
    }

    /// Markers on lines next to each other, each opening its line behind a comment mark, are one
    /// block, and an identifier the block names twice fails at the first marker that repeats it.
    // Verifies: API-citations-refuse-repeats-per-block
    #[test]
    fn markers_on_lines_next_to_each_other_name_an_identifier_once() {
        let text = format!(
            "/// A test.\n/// {}/// {}#[test]\n",
            mark("G-1"),
            mark("G-1, Q-1")
        );
        assert_eq!(repeated(&[("t.rs", &text)]), [repeat("t.rs:3", "G-1")]);
        // Each comment mark of one to three characters, or none, opens a line.
        for lead in ["", "  ", "// ", "# ", "-- ", "\t%%% "] {
            let text = format!("{lead}{}{lead}{}", mark("G-1"), mark("Q-1 G-1"));
            assert_eq!(
                repeated(&[("t.rs", &text)]),
                [repeat("t.rs:2", "G-1")],
                "{lead:?}"
            );
        }
        // One finding for each identifier the block repeats, however often.
        let text = format!(
            "# {}# {}# {}",
            mark(&format!("G-1 {}", id(1))),
            mark("G-1"),
            mark(&format!("{} G-1", id(1)))
        );
        assert_eq!(
            repeated(&[("t.sh", &text)]),
            [repeat("t.sh:2", "G-1"), repeat("t.sh:3", &id(1))]
        );
    }

    /// One identifier with two different clauses, or with a clause and without one, is no
    /// repeat; with a clause in common it is, in one block as in one marker.
    // Verifies: API-citations-refuse-repeats-per-block
    #[test]
    fn a_repeat_names_one_identifier_with_a_clause_in_common_or_without_a_clause() {
        let a = id(1);
        let pass = [
            format!(
                "/// {}/// {}",
                mark(&format!("{a} \u{a7}2")),
                mark(&format!("{a} \u{a7}4"))
            ),
            format!("/// {}/// {}", mark(&a), mark(&format!("{a} \u{a7}2"))),
            mark(&format!("{a} \u{a7}2, {a} \u{a7}4")),
            mark(&format!("G-1, {a} \u{a7}2, \u{a7}5")),
        ];
        for text in pass {
            assert_eq!(repeated(&[("t.rs", &text)]), Vec::<String>::new(), "{text}");
        }
        for (first, second) in [
            (format!("{a} \u{a7}2, \u{a7}4"), format!("{a} \u{a7}4")),
            (format!("{a} \u{a7}4"), format!("G-1 {a} \u{a7}1, \u{a7}4")),
            (a.clone(), a.clone()),
        ] {
            let text = format!("/// {}/// {}", mark(&first), mark(&second));
            assert_eq!(
                repeated(&[("t.rs", &text)]),
                [repeat("t.rs:2", &a)],
                "{first} / {second}"
            );
        }
    }

    /// A line that no marker opens ends the block and joins none: two markers that each name G-1
    /// once pass in two blocks, and lines whose markers stand after other text, as the lines of a
    /// fixture table, pass.
    // Verifies: API-citations-refuse-repeats-per-block
    #[test]
    fn markers_in_two_blocks_or_after_other_text_pass() {
        for text in [
            format!("// {}//\n// {}", mark("G-1"), mark("G-1")),
            format!("// {}#[test]\n// {}", mark("G-1"), mark("G-1")),
            format!("fail | x | {}fail | y | {}", mark("G-1"), mark("G-1")),
            format!("// {}x {}", mark("G-1"), mark("G-1")),
            format!("// {}// x {}", mark("G-1"), mark("G-1")),
            format!("// {}abcd {}", mark("G-1"), mark("G-1")),
            format!("// {}//// {}", mark("G-1"), mark("G-1")),
        ] {
            assert_eq!(repeated(&[("t.rs", &text)]), Vec::<String>::new(), "{text}");
        }
        // A further marker on a line a marker opens is read on its own, as one marker.
        let text = format!(
            "// {}// {} {}",
            mark("G-1"),
            mark("Q-1").trim_end(),
            mark("G-1, G-1")
        );
        assert_eq!(repeated(&[("t.rs", &text)]), [repeat("t.rs:2", "G-1")]);
        let text = format!(
            "// {}// {} {}",
            mark("G-1"),
            mark("Q-1").trim_end(),
            mark("G-1")
        );
        assert_eq!(repeated(&[("t.rs", &text)]), Vec::<String>::new());
    }

    /// A marker reads one line: an identifier repeated on the comment line after a split marker
    /// fails as `split`, at the marker's line, and not as `repeated`
    /// (API-citations-refuse-repeats-per-block §2).
    // Verifies: API-citations-refuse-repeats-per-block
    #[test]
    fn a_repeat_on_the_line_after_a_split_marker_fails_as_split_alone() {
        let text = format!("# {}# G-1\n", mark("G-1,"));
        let found = repeated(&[("t.sh", &text)]);
        assert!(
            found
                .iter()
                .any(|f| f.starts_with("t.sh:1: ") && f.ends_with(":split]")),
            "{found:?}"
        );
        assert!(
            !found.iter().any(|f| f.ends_with(":repeated]")),
            "{found:?}"
        );
    }
}
