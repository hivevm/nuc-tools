//! Parts 2 and 4 of the template's `scripts/check-traceability.sh`: every accepted ADR is cited by
//! a `Verifies:` marker or declared not mechanically decidable with a reason, and the criteria no
//! marker cites are pending work, named in the summary and never a finding (ADR-0002). `and` joins
//! the identifiers of a marker, and each identifier after a clause is read
//! (API-markers-read-each-identifier).

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::adr;
use crate::bash;
use crate::finding::Finding;
use crate::traceability;
use std::collections::BTreeSet;

pub const RULE_ID: &str = "traceability/coverage";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["unreasoned", "uncited"],
    explain: "Every accepted ADR is cited by at least one 'Verifies:' marker in a file git does \
         not ignore that is not Markdown, unless its Enforcement section carries a paragraph \
         starting '**Not mechanically decidable:**' followed by the reason. A decision no test \
         verifies is one nobody notices breaking; one no test can decide says why, so that \
         the gap is a choice and not an oversight. Proposed ADRs are out of scope, and the \
         criteria of the specification no test cites yet are listed in the summary as \
         pending work, never as a finding. The ADRs are those named by category, each cited \
         by its name. A marker joins its identifiers by spaces, commas, or 'and'. The \
         exemption counts in the section Enforcement alone. A NUC- ADR a test of nuc cites \
         counts as cited where its file is the blob docs/adr/NUC.blobs lists.",
    decides: &[
        "NUC-decisions-cite-tests §3",
        "NUC-decisions-cite-tests §4",
        "NUC-decisions-cite-tests §5",
        "API-markers-read-each-identifier",
    ],
    reads: &[
        Input::Markers,
        Input::Adr,
        Input::Specification,
        Input::Base,
    ],
    since: EARLIEST,
    check: outcome,
};

/// The `NUC-` ADRs a `Verifies:` marker of this repository's tests cites: on a tree held to a list
/// `nuc` carries, the template's tests are gone with its scripts, and these tests of `nuc` cite
/// the ADR in their place (API-check-lists-hold-all-gates §5). One set stands for every
/// release with a list, since an ADR a release lacks has no file the blob list names, and counts
/// for nothing. `tests/releases.rs` holds the set to the markers. The old ADR of a successor
/// `src/explain.rs` lists counts where the set holds the successor.
pub const CITED_BY_NUC: &[&str] = &[
    "NUC-checks-run-by-nuc",
    "NUC-container-hides-host-daemon",
    "NUC-decisions-are-proposed-then-accepted",
    "NUC-decisions-cite-tests",
    "NUC-documents-are-fixed",
    "NUC-hooks-and-index-run-nuc",
    "NUC-releases-are-semver-tags",
];

/// The label of the exemption, at the start of a line.
const EXEMPTION: &[u8] = b"**Not mechanically decidable:**";

/// The findings of the rule, and the criteria no test cites yet as a note, the way the bash's
/// closing line names them; they are pending work and change no exit code (ADR-0002).
fn outcome(inputs: &Inputs) -> Outcome {
    if let Some(refusal) = traceability::unspaced(&inputs.markers) {
        return Outcome {
            refusal: Some(refusal),
            ..Outcome::default()
        };
    }
    let pending = pending(inputs);
    let notes = if pending.is_empty() {
        Vec::new()
    } else {
        vec![format!(
            "{} criteria without a test: {}",
            pending.len(),
            pending.join(" ")
        )]
    };
    Outcome {
        notes,
        ..check(inputs).into()
    }
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    let mut cited = cited(inputs);
    cited.extend(cited_by_nuc(&inputs.base));
    let mut findings = Vec::new();
    let mut accepted = Vec::new();
    let mut exempt = BTreeSet::new();
    for (name, header) in adr::named_headers(&inputs.adr) {
        let status = header.field("Status").unwrap_or(b"");
        if !bash::contains(status, "🟢".as_bytes()) {
            continue;
        }
        let id = name.strip_suffix(".md").unwrap_or(name).to_owned();
        match exemption(&inputs.adr[name]) {
            Exemption::None => {}
            Exemption::Reasoned => {
                exempt.insert(id.clone());
            }
            Exemption::Unreasoned => findings.push(Finding {
                rule: RULE_ID,
                reason: "unreasoned",
                file: format!("docs/adr/{name}"),
                line: None,
                message: "'Not mechanically decidable' declared without a reason — the \
                          paragraph has to say why no test can decide it"
                    .to_owned(),
            }),
        }
        accepted.push((id, name));
    }
    // The bash's message names no file; the finding names the ADR's, where an editor can go.
    for (id, name) in accepted {
        if !exempt.contains(&id) && !cited.contains(&id) {
            findings.push(Finding {
                rule: RULE_ID,
                reason: "uncited",
                file: format!("docs/adr/{name}"),
                line: None,
                message: format!(
                    "{id} is accepted but no test cites it — add a 'Verifies' marker or declare \
                     it not mechanically decidable in its Enforcement section"
                ),
            });
        }
    }
    findings
}

/// The criteria no marker cites, in the order of the specification, each as often as it is
/// listed: the pending work the bash's closing line names.
fn pending(inputs: &Inputs) -> Vec<String> {
    let cited = cited(inputs);
    traceability::criteria(inputs.specification.as_deref())
        .ids
        .into_iter()
        .filter(|id| !cited.contains(id))
        .collect()
}

/// The `NUC-` ADRs the tests of `nuc` cite, on a tree held to the list `nuc` carries: each its
/// set holds whose file is the blob `docs/adr/NUC.blobs` lists for it, the ADR on the checks among
/// them (#229, point 3). A `NUC-` ADR the project changed counts only by a marker of the tree.
pub fn cited_by_nuc(base: &super::docs_base_blobs::Base) -> Vec<String> {
    let (Ok(blobs), Some(list)) = (&base.blobs, &base.list) else {
        return Vec::new();
    };
    let listed = crate::adr::base_list(list);
    // No ADR counts by the markers of another (API-citations-name-homes-in-force §10).
    blobs
        .iter()
        .filter(|(name, blob)| listed.get(name) == Some(blob))
        .filter_map(|(name, _)| name.strip_suffix(".md"))
        .filter(|id| CITED_BY_NUC.contains(id))
        .map(str::to_owned)
        .collect()
}

/// Every identifier a marker cites, whether it names anything or not.
fn cited(inputs: &Inputs) -> BTreeSet<String> {
    traceability::citations(&inputs.markers)
        .into_iter()
        .map(|citation| citation.id)
        .collect()
}

/// What the Enforcement section of an ADR declares about its exemption.
#[derive(Debug, PartialEq, Eq)]
pub enum Exemption {
    None,
    Reasoned,
    Unreasoned,
}

/// The exemption the ADR declares, read as the bash reads it: the lines of the section
/// Enforcement, as `adr_section` prints them; a line that starts with the label declares it, and
/// one with a byte that is no space after the label gives the reason.
pub fn exemption(text: &[u8]) -> Exemption {
    let lines = adr::section(text, "Enforcement");
    let mut declared = Exemption::None;
    for line in lines {
        if let Some(rest) = line.strip_prefix(EXEMPTION) {
            if rest.iter().any(|&b| !bash::is_space(b)) {
                return Exemption::Reasoned;
            }
            declared = Exemption::Unreasoned;
        }
    }
    declared
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::traceability_sensor_tests::CHECKS_ADR;
    use crate::testing::{cat_id, mark};

    /// The identifier of the ADR the tests call `n`.
    fn id(n: u32) -> String {
        cat_id("SEC", &format!("decision-{n}"))
    }

    /// An ADR as the template's fixture table writes it, with the Enforcement section given.
    fn adr_file(n: u32, status: &str, enforcement: &str) -> (String, Vec<u8>) {
        (
            format!("{}.md", id(n)),
            format!(
                "# {}: decision {n}\n\n- **Status:** {status}\n\n## Decision\n\nWe will.\n\n\
                 ## Enforcement\n\n{enforcement}\n",
                id(n)
            )
            .into_bytes(),
        )
    }

    fn inputs(spec: &str, adrs: &[(u32, &str, &str)], marks: &str) -> Inputs {
        Inputs {
            specification: Some(spec.as_bytes().to_vec()),
            adr: adrs.iter().map(|&(n, s, e)| adr_file(n, s, e)).collect(),
            markers: [("tests/t.txt".to_owned(), marks.as_bytes().to_vec())]
                .into_iter()
                .collect(),
            ..Inputs::default()
        }
    }

    const SPEC: &str = "# Specification\n\n## Goals / Success Criteria\n\n- **G-1** — it works.\n\n\
                        ## Quality Goals\n\n- **Q-1** — fast enough.\n\n## Non-Goals\n\n- none\n";

    fn messages(inputs: &Inputs) -> Vec<String> {
        check(inputs)
            .into_iter()
            .map(|f| format!("{}: {}", f.file, f.message))
            .collect()
    }

    fn uncited(n: u32) -> String {
        format!(
            "docs/adr/{0}.md: {0} is accepted but no test cites it — add a 'Verifies' marker or \
             declare it not mechanically decidable in its Enforcement section",
            id(n)
        )
    }

    #[test]
    fn an_accepted_adr_is_cited_or_declared_not_decidable_with_a_reason() {
        let review = "Review only.";
        let both = format!("{}{}", mark(&id(1)), mark("G-1"));
        assert!(messages(&inputs(SPEC, &[(1, "🟢 accepted", review)], &both)).is_empty());
        assert_eq!(
            messages(&inputs(SPEC, &[(1, "🟢 accepted", review)], &mark("G-1"))),
            [uncited(1)]
        );
        assert!(messages(&inputs(SPEC, &[(1, "🟡 proposed", review)], &mark("G-1"))).is_empty());
        let reasoned = "**Not mechanically decidable:** it is a judgement call.";
        assert!(messages(&inputs(SPEC, &[(1, "🟢 accepted", reasoned)], &mark("G-1"))).is_empty());
        let bare = "**Not mechanically decidable:**";
        assert_eq!(
            messages(&inputs(SPEC, &[(1, "🟢 accepted", bare)], &mark("G-1"))),
            [
                format!(
                    "docs/adr/{}.md: 'Not mechanically decidable' declared without a reason — the \
                     paragraph has to say why no test can decide it",
                    id(1)
                ),
                uncited(1)
            ]
        );
        let keys: Vec<String> = check(&inputs(SPEC, &[(1, "🟢 accepted", bare)], &mark("G-1")))
            .into_iter()
            .map(|f| format!("{}:{}", f.rule, f.reason))
            .collect();
        assert_eq!(
            keys,
            [
                "traceability/coverage:unreasoned",
                "traceability/coverage:uncited"
            ]
        );
    }

    #[test]
    fn criteria_without_a_test_are_pending_in_the_order_of_the_specification() {
        let review = "Review only.";
        let inputs = inputs(SPEC, &[(1, "🟢 accepted", review)], &mark(&id(1)));
        assert!(messages(&inputs).is_empty());
        assert_eq!(pending(&inputs), ["G-1", "Q-1"]);
        let spec = SPEC.replace("- **Q-1** — fast enough.", "- **Q-1** — a.\n- **G-1** — b.");
        let twice = Inputs {
            specification: Some(spec.into_bytes()),
            ..inputs.clone()
        };
        assert_eq!(pending(&twice), ["G-1", "Q-1", "G-1"]);
    }

    #[test]
    fn a_citation_counts_whatever_it_names_and_only_where_a_marker_is() {
        // An accepted ADR named only in a document, or by a citation that also names nothing
        // known, counts as cited only by the marker.
        let review = "Review only.";
        let marks = mark(&format!("{} G-9", id(1)));
        assert!(messages(&inputs(SPEC, &[(1, "🟢 accepted", review)], &marks)).is_empty());
        let named = format!("See {} in the text.\n", id(1));
        assert_eq!(
            messages(&inputs(SPEC, &[(1, "🟢 accepted", review)], &named)),
            [uncited(1)]
        );
    }

    // An identifier a marker joins by `and` counts as cited, criteria and ADRs alike.
    #[test]
    fn an_identifier_joined_by_and_counts_as_cited() {
        let review = "Review only.";
        let marks = mark(&format!("G-1 and {} and Q-1", id(1)));
        let inputs = inputs(SPEC, &[(1, "🟢 accepted", review)], &marks);
        assert!(messages(&inputs).is_empty());
        assert!(pending(&inputs).is_empty());
    }

    /// The exemption counts in the section Enforcement alone, which a heading inside a fence does
    /// not end.
    #[test]
    fn an_exemption_after_the_section_enforcement_counts_not() {
        let after = b"## Enforcement\n\nx\n\n## Notes\n\n**Not mechanically decidable:** why\n";
        assert_eq!(exemption(after), Exemption::None);
        let fenced = b"## Enforcement\n```\n## Notes\n```\n**Not mechanically decidable:** why\n";
        assert_eq!(exemption(fenced), Exemption::Reasoned);
        let other = b"## Enforcement of it\n**Not mechanically decidable:** why\n";
        assert_eq!(exemption(other), Exemption::None);
    }

    #[test]
    fn the_exemption_is_read_in_the_section_enforcement() {
        assert_eq!(
            exemption(b"**Not mechanically decidable:** early\n"),
            Exemption::None
        );
        assert_eq!(
            exemption(b"## Enforcement\n**Not mechanically decidable:** \t\r\n"),
            Exemption::Unreasoned
        );
        assert_eq!(
            exemption(
                b"## Enforcement\n**Not mechanically decidable:**\n## Later\n\
                  **Not mechanically decidable:** a reason\n"
            ),
            Exemption::Unreasoned
        );
        assert_eq!(
            exemption(b"## Enforcement\n **Not mechanically decidable:** indented\n"),
            Exemption::None
        );
        assert_eq!(
            exemption(b"## Enforcement\n**Not mechanically decidable:**x"),
            Exemption::Reasoned
        );
    }

    #[test]
    fn an_accepted_adr_only_a_proposed_adr_s_test_cites_is_uncited() {
        let review = "Review only.";
        let inputs = inputs(
            SPEC,
            &[(1, "🟢 accepted", review), (2, "🟡 proposed", review)],
            &mark(&id(2)),
        );
        assert_eq!(messages(&inputs), [uncited(1)]);
    }

    #[test]
    fn the_criteria_without_a_test_are_its_note_and_no_finding() {
        let outcome = outcome(&inputs(SPEC, &[], ""));
        assert_eq!(outcome.refusal, None);
        assert_eq!(outcome.notes, ["2 criteria without a test: G-1 Q-1"]);
        assert!(outcome.notes.iter().all(|note| !note.ends_with('.')));
    }

    #[test]
    fn only_the_adrs_named_by_category_are_held() {
        let mut inputs = inputs(SPEC, &[(1, "🟢 accepted", "Review only.")], "");
        inputs.adr.insert(
            "0001-decision.md".to_owned(),
            "- **Status:** 🟢 accepted\n".as_bytes().to_vec(),
        );
        assert_eq!(messages(&inputs), [uncited(1)]);
    }

    /// The line after a marker split by a comma is read, so a space of a UTF-8 locale there is not
    /// decided.
    #[test]
    fn a_space_after_a_split_marker_is_not_decided() {
        let marks = format!("# {}#\u{3000}Q-1\n", mark("G-1,"));
        let inputs = inputs(SPEC, &[], &marks);
        assert!((RULE.check)(&inputs).refusal.is_some());
    }

    /// An accepted `NUC-` ADR no marker cites counts as
    /// cited where the set of `nuc` holds it and its file is the listed blob. It is uncited where
    /// its blob differs, and where the set does not hold it.
    /// Verifies: API-check-lists-hold-all-gates
    #[test]
    fn a_nuc_adr_the_tests_of_nuc_cite_counts_on_a_tree_held_to_the_list() {
        let cited = CITED_BY_NUC[0];
        let other = cat_id("NUC", "no-test-of-nuc");
        let adr = |id: &str| {
            (
                format!("{id}.md"),
                format!(
                    "# {id}: d\n\n- **Status:** 🟢 accepted\n\n## Decision\n\nWe will.\n\n\
                     ## Enforcement\n\nA test.\n"
                )
                .into_bytes(),
            )
        };
        let uncited = |id: &str| {
            format!(
                "docs/adr/{id}.md: {id} is accepted but no test cites it — add a 'Verifies' marker \
                 or declare it not mechanically decidable in its Enforcement section"
            )
        };
        let tree = |listed: &str| {
            let mut inputs = inputs(SPEC, &[], "");
            inputs.adr = [adr(cited), adr(&other)].into_iter().collect();
            inputs.base = crate::rules::docs_base_blobs::Base {
                blobs: Ok(vec![
                    (format!("{cited}.md"), "b1".to_owned()),
                    (format!("{other}.md"), "b2".to_owned()),
                ]),
                list: Some(format!("{listed} {cited}.md\nb2 {other}.md\n").into_bytes()),
            };
            messages(&inputs)
        };
        assert_eq!(tree("b1"), [uncited(&other)]);
        assert_eq!(tree("b0"), [uncited(cited), uncited(&other)]);
    }

    /// The old ADR of the hooks counts by no marker of its successor: on a tree that holds it as a
    /// listed blob, it is uncited, though the set holds the successor.
    /// Verifies: API-citations-name-homes-in-force §10
    #[test]
    fn the_old_adr_of_the_hooks_counts_by_no_marker_of_its_successor() {
        let old = cat_id("NUC", "hooks-run-nuc");
        assert!(CITED_BY_NUC.contains(&"NUC-hooks-and-index-run-nuc"));
        let mut inputs = inputs(SPEC, &[], "");
        inputs.adr = [(
            format!("{old}.md"),
            format!(
                "# {old}: d\n\n- **Status:** 🟢 accepted\n\n## Decision\n\nWe will.\n\n\
                 ## Enforcement\n\nA test.\n"
            )
            .into_bytes(),
        )]
        .into_iter()
        .collect();
        inputs.base = crate::rules::docs_base_blobs::Base {
            blobs: Ok(vec![(format!("{old}.md"), "b1".to_owned())]),
            list: Some(format!("b1 {old}.md\n").into_bytes()),
        };
        assert_eq!(
            messages(&inputs),
            [format!(
                "docs/adr/{old}.md: {old} is accepted but no test cites it — add a 'Verifies' \
                 marker or declare it not mechanically decidable in its Enforcement section"
            )]
        );
    }

    /// The ADR on the checks counts by the tests of `nuc` where its file is the listed blob, on
    /// every tree, whatever else the record holds: no project is asked to cite it. One the project
    /// changed counts only by a marker of the tree (#229, point 3).
    #[test]
    fn the_adr_on_the_checks_counts_by_the_tests_of_nuc() {
        let old = cat_id("NUC", "checks-are-bash");
        let adr = |id: &str, status: &str| {
            (
                format!("{id}.md"),
                format!(
                    "# {id}: d\n\n- **Status:** {status}\n\n## Decision\n\nWe will.\n\n\
                     ## Enforcement\n\nA test.\n"
                )
                .into_bytes(),
            )
        };
        let uncited = format!(
            "docs/adr/{CHECKS_ADR}.md: {CHECKS_ADR} is accepted but no test cites it — add \
             a 'Verifies' marker or declare it not mechanically decidable in its Enforcement \
             section"
        );
        let tree = |old_status: Option<&str>, listed: &str| {
            let mut inputs = inputs(SPEC, &[], "");
            inputs.adr = old_status
                .map(|status| adr(&old, status))
                .into_iter()
                .chain([adr(CHECKS_ADR, "🟢 accepted")])
                .collect();
            inputs.base = crate::rules::docs_base_blobs::Base {
                blobs: Ok(vec![(format!("{CHECKS_ADR}.md"), "b2".to_owned())]),
                list: Some(format!("{listed} {CHECKS_ADR}.md\n").into_bytes()),
            };
            messages(&inputs)
        };
        let superseded = format!("⚪ superseded by [{CHECKS_ADR}]({CHECKS_ADR}.md)");
        assert!(tree(Some(&superseded), "b2").is_empty());
        assert!(tree(None, "b2").is_empty());
        // The old ADR still in force beside it no longer keeps the ADR on the checks from counting:
        // only the old one, which no test cites, is uncited.
        let found = tree(Some("🟢 accepted"), "b2");
        assert!(
            found.len() == 1 && found[0].starts_with(&format!("docs/adr/{old}.md:")),
            "{found:?}"
        );
        assert_eq!(tree(None, "b0"), std::slice::from_ref(&uncited));
    }
}
