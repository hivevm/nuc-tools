//! The rule `budget/size` of the template's `scripts/check-budget.sh`: each item of the rule text
//! that a line of `scripts/budget.txt` names has the count of words the line records, counted by
//! bytes, the count read as bash's arithmetic reads it.

use super::{Input, Inputs, Outcome, Rule};
use crate::budget::{ADR, Line, is_base_item, item, lines, words};
use crate::finding::Finding;

pub const RULE_ID: &str = "budget/size";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["over", "under"],
    explain: "Each item of the template's rule text that a line of the list names has \
              the count of words the line records: AGENTS.md, each skill under .agents/skills/ \
              with all its Markdown files together, and the Decision and Enforcement of each NUC- \
              ADR without their headings. A word is a run of bytes between ASCII white \
              space. A rise \
              waits for the human to accept it, and a cut lowers its line in the change that \
              makes it, so the rule text grows only on purpose. The list is scripts/budget.txt, \
              and from template release v0.15.0, on a tree without scripts/check-all.sh, \
              docs/budget.txt; there, in a project without TEMPLATE-SETUP.md, only the base \
              counts, AGENTS.md and the NUC- ADRs.",
    reads: &[Input::Budget, Input::SetupFile],
    // The list and its items come with the check of the list, from the same release.
    since: super::budget_list::RULE.since,
    check,
};

fn finding(reason: &'static str, file: &str, message: String) -> Finding {
    Finding {
        rule: RULE_ID,
        reason,
        file: file.to_owned(),
        line: None,
        message,
    }
}

fn check(inputs: &Inputs) -> Outcome {
    let budget = &inputs.budget;
    let Some(list) = &budget.list else {
        return Outcome::default();
    };
    let at = budget.path();
    // A project held to the list counts only the base, the template's in every project
    // (API-rules-read-list-without-scripts).
    let base_only = inputs.held_to_list() && !inputs.setup_file;
    let mut findings = Vec::new();
    for line in lines(list) {
        let Line::Entry {
            want, item: name, ..
        } = line
        else {
            continue;
        };
        let Some((name, text)) = item(budget, name) else {
            continue;
        };
        if base_only && !is_base_item(name) {
            continue;
        }
        let got = match words(name, text) {
            Ok(got) => got,
            Err(refusal) => {
                return Outcome {
                    refusal: Some(refusal),
                    ..Outcome::default()
                };
            }
        };
        // A count bash's arithmetic cannot read, as 08, makes both tests false.
        let Some(value) = crate::bash::bash_number(want) else {
            continue;
        };
        let got_value = i64::try_from(got).unwrap_or(i64::MAX);
        let want = String::from_utf8_lossy(want);
        if got_value > value {
            findings.push(finding(
                "over",
                name,
                format!(
                    "{got} words over its line of {want} — a rise is the human's to accept: raise \
                     the line in {at} and name it in the hand-off ({ADR})"
                ),
            ));
        } else if got_value < value {
            findings.push(finding(
                "under",
                name,
                format!(
                    "{got} words under its line of {want} — record the cut: lower the line in \
                     {at} to {got}"
                ),
            ));
        }
    }
    findings.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::Budget;

    fn inputs(list: &str, items: &[(&str, &str)]) -> Inputs {
        Inputs {
            budget: Budget {
                list: Some(list.as_bytes().to_vec()),
                items: items
                    .iter()
                    .map(|(name, text)| ((*name).to_owned(), Some(text.as_bytes().to_vec())))
                    .collect(),
                moved: false,
            },
            ..Inputs::default()
        }
    }

    fn keys(inputs: &Inputs) -> Vec<String> {
        let outcome = check(inputs);
        assert_eq!(outcome.refusal, None);
        outcome
            .findings
            .iter()
            .map(|f| format!("{} {} {}", f.file, f.reason, f.message))
            .collect()
    }

    #[test]
    fn a_count_that_differs_from_its_line_fails_either_way() {
        let items = [
            ("AGENTS.md", "a b c"),
            (".agents/skills/a/", "w w w w w"),
            (
                "docs/adr/NUC-x.md",
                "# T\n## Context\nc c\n## Decision\nd d d d\n",
            ),
        ];
        let list = "3 AGENTS.md\n4 .agents/skills/a/\n3 docs/adr/NUC-x.md\n9 docs/adr/NUC-z.md\n";
        assert_eq!(
            keys(&inputs(list, &items)),
            [
                format!(
                    ".agents/skills/a/ over 5 words over its line of 4 — a rise is the human's to \
                     accept: raise the line in scripts/budget.txt and name it in the hand-off ({ADR})"
                ),
                format!(
                    "docs/adr/NUC-x.md over 4 words over its line of 3 — a rise is the human's to \
                     accept: raise the line in scripts/budget.txt and name it in the hand-off ({ADR})"
                ),
            ]
        );
        assert_eq!(
            keys(&inputs("4 AGENTS.md\n", &items)),
            [
                "AGENTS.md under 3 words under its line of 4 — record the cut: lower the line in \
                 scripts/budget.txt to 3"
            ]
        );
    }

    #[test]
    fn a_count_is_read_as_bash_s_arithmetic_reads_it() {
        let items = [("AGENTS.md", "a b c d e f g h i j")];
        // 012 is octal 10, 08 makes both tests false, and 2^64 + 10 wraps to 10.
        let list = "012 AGENTS.md\n08 AGENTS.md\n18446744073709551626 AGENTS.md\n";
        assert!(keys(&inputs(list, &items)).is_empty());
        let over = keys(&inputs(
            "011 AGENTS.md\n18446744073709551616 AGENTS.md\n",
            &items,
        ));
        assert_eq!(over.len(), 2);
        assert!(over[0].contains("10 words over its line of 011 "));
        assert!(over[1].contains("10 words over its line of 18446744073709551616 "));
    }

    #[test]
    fn a_no_break_space_is_part_of_a_word() {
        let items = [("AGENTS.md", "a\u{a0}b voilàx")];
        let newest = inputs("2 AGENTS.md\n", &items);
        assert!(keys(&newest).is_empty());
    }

    /// On a tree held to the list `nuc` carries without `TEMPLATE-SETUP.md`, a line of a skill is
    /// skipped and a line of the base still counts; in the template, and on v0.14.5, each counts.
    /// Verifies: API-rules-read-list-without-scripts
    #[test]
    fn a_project_held_to_the_list_counts_only_the_base() {
        let items = [("AGENTS.md", "a"), (".agents/skills/a/", "w w w")];
        let list = "2 AGENTS.md
1 .agents/skills/a/
";
        let mut held = inputs(list, &items);
        held.release = Some(crate::rules::WITHOUT_SCRIPTS);
        held.without_runner = true;
        let found = keys(&held);
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("AGENTS.md under"), "{found:?}");
        held.setup_file = true;
        assert_eq!(keys(&held).len(), 2);
        held.setup_file = false;
        held.release = Some(crate::rules::EARLIEST);
        assert_eq!(keys(&held).len(), 2);
    }

    /// On a tree held to the list `nuc` carries, the list is `docs/budget.txt`, and the findings
    /// name it.
    /// Verifies: API-rules-read-list-without-scripts
    #[test]
    fn a_moved_list_is_named_by_its_path() {
        let mut inputs = inputs("2 AGENTS.md\n", &[("AGENTS.md", "a")]);
        inputs.budget.moved = true;
        assert_eq!(
            keys(&inputs),
            [
                "AGENTS.md under 1 words under its line of 2 — record the cut: lower the line in docs/budget.txt to 1"
            ]
        );
    }

    /// A project in its setup still has `TEMPLATE-SETUP.md`, and is read as the template until the
    /// setup removes it: a skill of the template it changed counts in full, on a tree held to the
    /// list too. A pin.
    /// Verifies: API-rules-read-list-without-scripts
    #[test]
    fn a_project_in_its_setup_counts_every_line() {
        let items = [
            ("AGENTS.md", "a"),
            (".agents/skills/s/", "changed by the project"),
            (".agents/skills/own/", "the project's own"),
        ];
        let mut held = inputs("1 AGENTS.md\n2 .agents/skills/s/\n", &items);
        held.release = Some(crate::rules::WITHOUT_SCRIPTS);
        held.without_runner = true;
        held.setup_file = true;
        let found = keys(&held);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(".agents/skills/s/ over 4 words"),
            "{found:?}"
        );
    }
}
