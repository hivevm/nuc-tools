//! The rule `budget/size` of the template's `scripts/check-budget.sh`: each item of the rule text
//! that a line of `docs/budget.txt` names has the count of words the line records, counted by
//! bytes, the count read as bash's arithmetic reads it. A line of a superseded or rejected `NUC-`
//! ADR, which is no item, is not counted. It counts on the template's tree, where
//! `TEMPLATE-SETUP.md` is a file, and counts nothing on a derived project's
//! (API-budget-silent-on-derived-trees).

use super::{Input, Inputs, Outcome, Rule};
use crate::budget::{ADR, Line, item, lines, no_items, words};
use crate::finding::Finding;

pub const RULE_ID: &str = "budget/size";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["over", "under"],
    explain: "Each item of the template's rule text that a line of the list names has the count of \
              words the line records: AGENTS.md, each skill under .agents/skills/ with all its \
              Markdown files together, and the Decision and Enforcement of each NUC- ADR in force \
              without their headings; a line of a superseded or rejected ADR is not counted \
              (API-budget-silent-on-derived-trees). A word is a run of bytes between ASCII white \
              space. A rise waits for the human to accept it, and a cut lowers its line in the \
              change that makes it, so the rule text grows only on purpose. The list is \
              docs/budget.txt. On the template's tree, where TEMPLATE-SETUP.md exists, the rule \
              reports every finding; on a derived project's tree, without it, the rule reports \
              nothing and counts no item, since the project does not own the text the list \
              counts.",
    decides: &[
        "NUC-rule-text-is-budgeted §1",
        "OPS-template-rule-text-is-budgeted §1",
    ],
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
    // A derived tree counts no item (API-budget-silent-on-derived-trees §4).
    if !inputs.setup_file {
        return Outcome::default();
    }
    let budget = &inputs.budget;
    let Some(list) = &budget.list else {
        return Outcome::default();
    };
    let at = crate::budget::LIST;
    let no_items = no_items(budget);
    let mut findings = Vec::new();
    for line in lines(list) {
        let Line::Entry {
            want, item: name, ..
        } = line
        else {
            continue;
        };
        let Some((name, text)) = item(budget, &no_items, name) else {
            continue;
        };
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

    /// The template's tree, which counts every item a line names.
    fn inputs(list: &str, items: &[(&str, &str)]) -> Inputs {
        Inputs {
            setup_file: true,
            budget: Budget {
                list: Some(list.as_bytes().to_vec()),
                items: items
                    .iter()
                    .map(|(name, text)| ((*name).to_owned(), Some(text.as_bytes().to_vec())))
                    .collect(),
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
                     accept: raise the line in docs/budget.txt and name it in the hand-off ({ADR})"
                ),
                format!(
                    "docs/adr/NUC-x.md over 4 words over its line of 3 — a rise is the human's to \
                     accept: raise the line in docs/budget.txt and name it in the hand-off ({ADR})"
                ),
            ]
        );
        assert_eq!(
            keys(&inputs("4 AGENTS.md\n", &items)),
            [
                "AGENTS.md under 3 words under its line of 4 — record the cut: lower the line in \
                 docs/budget.txt to 3"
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

    /// A line that names a superseded or rejected ADR is not counted in the template, and a derived
    /// project counts no line at all.
    /// Verifies: API-budget-silent-on-derived-trees
    #[test]
    fn a_line_of_an_adr_that_is_no_item_is_not_counted() {
        let adr = |status: &str| format!("# T\n\n- **Status:** {status}\n\n## Decision\nd d\n");
        let files = [
            ("NUC-x.md", adr("🟢 accepted")),
            ("NUC-y.md", adr("⚪ superseded by [NUC-x](NUC-x.md)")),
            ("NUC-r.md", adr("🔴 rejected")),
        ];
        let items: Vec<(String, &str)> = files
            .iter()
            .map(|(name, text)| (format!("docs/adr/{name}"), text.as_str()))
            .collect();
        let items: Vec<(&str, &str)> = items.iter().map(|(n, t)| (n.as_str(), *t)).collect();
        let list = "9 docs/adr/NUC-x.md\n9 docs/adr/NUC-y.md\n9 docs/adr/NUC-r.md\n";
        let mut held = inputs(list, &items);
        let found = keys(&held);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("docs/adr/NUC-x.md under"), "{found:?}");
        held.setup_file = false;
        assert!(keys(&held).is_empty());
    }

    /// Without `TEMPLATE-SETUP.md`, a derived project counts no item: a line of the base or of a
    /// skill whose item rose, or fell, reports nothing; in the template each counts.
    /// Verifies: API-budget-silent-on-derived-trees, API-check-lists-hold-all-gates
    #[test]
    fn a_derived_tree_counts_no_item() {
        let items = [("AGENTS.md", "a"), (".agents/skills/a/", "w w w")];
        let list = "2 AGENTS.md\n1 .agents/skills/a/\n";
        let mut held = inputs(list, &items);
        assert_eq!(keys(&held).len(), 2);
        held.setup_file = false;
        assert!(keys(&held).is_empty());
    }

    /// On a tree held to the list `nuc` carries, the list is `docs/budget.txt`, and the findings
    /// name it.
    /// Verifies: API-check-lists-hold-all-gates
    #[test]
    fn a_moved_list_is_named_by_its_path() {
        let inputs = inputs("2 AGENTS.md\n", &[("AGENTS.md", "a")]);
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
    /// Verifies: API-check-lists-hold-all-gates
    /// Verifies: API-budget-silent-on-derived-trees
    #[test]
    fn a_project_in_its_setup_counts_every_line() {
        let items = [
            ("AGENTS.md", "a"),
            (".agents/skills/s/", "changed by the project"),
            (".agents/skills/own/", "the project's own"),
        ];
        let mut held = inputs("1 AGENTS.md\n2 .agents/skills/s/\n", &items);
        held.setup_file = true;
        let found = keys(&held);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(".agents/skills/s/ over 4 words"),
            "{found:?}"
        );
    }
}
