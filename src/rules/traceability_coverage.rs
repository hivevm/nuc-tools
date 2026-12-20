//! Parts 2 and 4 of the template's `scripts/check-traceability.sh`: every accepted ADR is cited by
//! a `Verifies:` marker or declared not mechanically decidable with a reason, and the criteria no
//! marker cites are pending work, named in the summary and never a finding (ADR-0002). From
//! template release v0.13.0 on, `and` joins the identifiers of a marker.

use super::{CHECK_TABLES, EARLIEST, Input, Inputs, NESTED_FENCES, Outcome, Rule};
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
              by its name. From template release v0.13.0 on, a marker joins its identifiers by \
              spaces, commas, or 'and'. From v0.14.2 on, the exemption counts in the section \
              Enforcement alone; before, anywhere after its heading.",
    reads: &[
        Input::Markers,
        Input::Adr,
        Input::Specification,
        Input::Release,
    ],
    since: EARLIEST,
    check: outcome,
};

/// The label of the exemption, at the start of a line.
const EXEMPTION: &[u8] = b"**Not mechanically decidable:**";

/// The findings of the rule, and the criteria no test cites yet as a note, the way the bash's
/// closing line names them; they are pending work and change no exit code (ADR-0002).
fn outcome(inputs: &Inputs) -> Outcome {
    if let Some(refusal) =
        traceability::unspaced(&inputs.markers, inputs.carries_at_least(CHECK_TABLES))
    {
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
    let cited = cited(inputs);
    let mut findings = Vec::new();
    let mut accepted = Vec::new();
    let mut exempt = BTreeSet::new();
    for (name, header) in adr::named_headers(&inputs.adr) {
        let status = header.field("Status").unwrap_or(b"");
        if !bash::contains(status, "🟢".as_bytes()) {
            continue;
        }
        let id = name.strip_suffix(".md").unwrap_or(name).to_owned();
        match exemption(&inputs.adr[name], inputs.carries_at_least(NESTED_FENCES)) {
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

/// Every identifier a marker cites, whether it names anything or not.
fn cited(inputs: &Inputs) -> BTreeSet<String> {
    traceability::citations(&inputs.markers, inputs.carries_at_least(CHECK_TABLES))
        .into_iter()
        .map(|citation| citation.id)
        .collect()
}

/// What the Enforcement section of an ADR declares about its exemption.
#[derive(Debug, PartialEq, Eq)]
enum Exemption {
    None,
    Reasoned,
    Unreasoned,
}

/// The exemption the ADR declares, read as the bash reads it: the lines from the first one that
/// starts with `## Enforcement` to the end, as `sed -n '/^## Enforcement/,$p'` prints them; a
/// line that starts with the label declares it, and one with a byte that is no space after the
/// label gives the reason. Where `section` says so, as from v0.14.2 on, the lines are those of the
/// section Enforcement alone, as `adr_section` prints them.
fn exemption(text: &[u8], section: bool) -> Exemption {
    let lines = if section {
        adr::section(text, "Enforcement")
    } else {
        let mut lines = bash::awk_lines(text);
        let start = lines.iter().position(|l| l.starts_with(b"## Enforcement"));
        lines.split_off(start.unwrap_or(lines.len()))
    };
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

    // From v0.13.0 on, an identifier a marker joins by `and` counts as cited, criteria and ADRs
    // alike; before, the marker ends at `and`.
    #[test]
    fn from_v0_13_0_an_identifier_joined_by_and_counts_as_cited() {
        use crate::config::Version;
        let review = "Review only.";
        let marks = mark(&format!("G-1 and {} and Q-1", id(1)));
        let mut inputs = inputs(SPEC, &[(1, "🟢 accepted", review)], &marks);
        for release in [Some(Version(0, 13, 0)), None] {
            inputs.release = release;
            assert!(messages(&inputs).is_empty(), "{release:?}");
            assert!(pending(&inputs).is_empty(), "{release:?}");
        }
        inputs.release = Some(Version(0, 12, 3));
        assert_eq!(messages(&inputs), [uncited(1)]);
        assert_eq!(pending(&inputs), ["Q-1"]);
    }

    /// From v0.14.2 on, the exemption counts in the section Enforcement alone, which a heading
    /// inside a fence does not end.
    #[test]
    fn an_exemption_after_the_section_enforcement_counts_no_longer() {
        let after = b"## Enforcement\n\nx\n\n## Notes\n\n**Not mechanically decidable:** why\n";
        assert_eq!(exemption(after, false), Exemption::Reasoned);
        assert_eq!(exemption(after, true), Exemption::None);
        let fenced = b"## Enforcement\n```\n## Notes\n```\n**Not mechanically decidable:** why\n";
        assert_eq!(exemption(fenced, true), Exemption::Reasoned);
        let other = b"## Enforcement of it\n**Not mechanically decidable:** why\n";
        assert_eq!(exemption(other, true), Exemption::None);
    }

    #[test]
    fn the_exemption_is_read_from_the_first_enforcement_heading_to_the_end() {
        assert_eq!(
            exemption(b"**Not mechanically decidable:** early\n", false),
            Exemption::None
        );
        assert_eq!(
            exemption(
                b"## Enforcement of the rule\n**Not mechanically decidable:** \t\r\n",
                false
            ),
            Exemption::Unreasoned
        );
        assert_eq!(
            exemption(
                b"## Enforcement\n**Not mechanically decidable:**\n## Later\n\
                  **Not mechanically decidable:** a reason\n",
                false
            ),
            Exemption::Reasoned
        );
        assert_eq!(
            exemption(
                b"## Enforcement\n **Not mechanically decidable:** indented\n",
                false
            ),
            Exemption::None
        );
        assert_eq!(
            exemption(b"## Enforcement\n**Not mechanically decidable:**x", false),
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

    /// From v0.13.0 the line after a marker split by a comma is read, so a space of a UTF-8 locale
    /// there is not decided; a tree of v0.12.3 reads no such line.
    #[test]
    fn from_v0_13_0_a_space_after_a_split_marker_is_not_decided() {
        use crate::config::Version;
        let marks = format!("# {}#\u{3000}Q-1\n", mark("G-1,"));
        let mut inputs = inputs(SPEC, &[], &marks);
        inputs.release = Some(Version(0, 13, 0));
        assert!((RULE.check)(&inputs).refusal.is_some());
        inputs.release = Some(Version(0, 12, 3));
        assert_eq!((RULE.check)(&inputs).refusal, None);
    }
}
