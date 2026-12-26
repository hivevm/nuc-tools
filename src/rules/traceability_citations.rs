//! Part 3 of the template's `scripts/check-traceability.sh`: every identifier a `Verifies:`
//! marker cites names an ADR of `docs/adr/` that is in force, or a criterion of
//! `docs/SPECIFICATION.md` (ADR-0002). `and` joins the identifiers of a marker, and a marker split
//! over two lines fails (NUC-decisions-cite-tests §2). From v0.15.0, on a tree held to the list
//! `nuc` carries, a marker that names one identifier twice fails
//! (API-citations-refuse-a-repeated-identifier).

use super::{EARLIEST, Input, Inputs, LAST_MARKER, Outcome, Rule};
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
              mark or none, fails as split, since that line cites nothing. Up to template release \
              v0.14.3 the rest of a line after its first marker is read for the split; from \
              v0.14.4, the rest after its last. From v0.15.0, on a tree held to the list nuc \
              carries, a marker that names one identifier twice fails as repeated: the repeat is \
              the trace of a move of citations nobody finished reading.",
    reads: &[
        Input::Markers,
        Input::Adr,
        Input::Specification,
        Input::Release,
    ],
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
    let mut found: Vec<Finding> =
        traceability::split(&inputs.markers, inputs.carries_at_least(LAST_MARKER))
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
    if inputs.held_to_list() {
        found.extend(
            traceability::repeated(&inputs.markers)
                .into_iter()
                .map(|citation| Finding {
                    rule: RULE_ID,
                    reason: "repeated",
                    file: citation.file,
                    line: Some(citation.line),
                    message: format!(
                        "names '{}' twice in one marker — cite it once \
                         (API-citations-refuse-a-repeated-identifier)",
                        citation.id
                    ),
                }),
        );
    }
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

    /// The findings of a tree of `release`, held to the list where it carries no runner, as the
    /// shell reads it.
    fn repeated_at(
        release: Option<crate::config::Version>,
        runner: bool,
        files: &[(&str, &str)],
    ) -> Vec<String> {
        let mut found = inputs(
            &spec(&["**G-1** — it works."], Q1),
            &[(1, "🟢 accepted")],
            files,
        );
        found.release = release;
        found.held = crate::rules::held_of(release, runner);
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

    // Verifies: API-citations-refuse-a-repeated-identifier
    #[test]
    fn from_v0_15_0_a_marker_that_names_one_identifier_twice_fails_once_per_identifier() {
        let v0_15_0 = Some(crate::config::Version(0, 15, 0));
        let text = format!(
            "{}{}",
            mark(&format!("G-1, {}, G-1 and {} G-1", id(1), id(1))),
            mark("G-1")
        );
        let why = |name: &str| {
            format!(
                "t.rs:1: names '{name}' twice in one marker — cite it once \
                 (API-citations-refuse-a-repeated-identifier) [traceability/citations:repeated]"
            )
        };
        assert_eq!(
            repeated_at(v0_15_0, false, &[("t.rs", &text)]),
            [why("G-1"), why(&id(1))]
        );
        // Unreleased is held to the newest list, as a tree of v0.15.0 is.
        assert_eq!(repeated_at(None, false, &[("t.rs", &text)]).len(), 2);
        // Two markers that each name G-1 once pass, on one line and on two, in one file or two.
        let twice = format!("{} {}", mark("G-1").trim_end(), mark("G-1"));
        let files = [
            ("a.rs", twice.as_str()),
            ("b.rs", text.lines().nth(1).unwrap()),
        ];
        assert_eq!(repeated_at(v0_15_0, false, &files), Vec::<String>::new());
    }

    /// A marker reads one line: an identifier repeated on the comment line after a split marker
    /// fails as `split`, at the marker's line, and not as `repeated`
    /// (API-citations-refuse-a-repeated-identifier §2).
    // Verifies: API-citations-refuse-a-repeated-identifier
    #[test]
    fn a_repeat_on_the_line_after_a_split_marker_fails_as_split_alone() {
        let v0_15_0 = Some(crate::config::Version(0, 15, 0));
        let text = format!("# {}# G-1\n", mark("G-1,"));
        let found = repeated_at(v0_15_0, false, &[("t.sh", &text)]);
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

    /// A tree that carries its runner is decided as its bash, which reads no repeat: v0.14.4,
    /// the last release the rule's row names, v0.14.5, the release just before the list, and
    /// v0.15.0 with the runner, which is held to no list (a pin).
    #[test]
    fn a_tree_with_its_runner_passes_a_repeated_identifier_as_its_bash_does() {
        let text = mark("G-1, G-1");
        for (release, runner) in [
            (Some(LAST_MARKER), true),
            (Some(crate::config::Version(0, 14, 5)), true),
            (Some(crate::config::Version(0, 15, 0)), true),
        ] {
            assert_eq!(
                repeated_at(release, runner, &[("t.rs", &text)]),
                Vec::<String>::new()
            );
        }
    }
}
