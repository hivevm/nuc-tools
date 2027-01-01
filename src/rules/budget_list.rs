//! The rule `budget/list` of the template's `scripts/check-budget.sh`: the list
//! `docs/budget.txt` exists, each of its lines that is no comment is `<count> <item>`, each line
//! names an item of the rule text, and each item has a line. It holds the template's tree, where
//! `TEMPLATE-SETUP.md` is a file, and reports nothing on a derived project's. A superseded or
//! rejected `NUC-` ADR is no item (API-budget-silent-on-derived-trees).

use std::collections::BTreeSet;

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::budget::{ADR, Line, item, lines, no_items, words};
use crate::finding::Finding;

pub const RULE_ID: &str = "budget/list";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["absent", "malformed", "gone", "missing"],
    explain: "The list docs/budget.txt holds one line '<count> <item>' per item of the template's \
              rule text: AGENTS.md, each skill under .agents/skills/ with all its Markdown files, \
              and the Decision and Enforcement of each NUC- ADR in force; a superseded or rejected \
              ADR is no rule, and so no item (API-budget-silent-on-derived-trees). A comment and a \
              blank line are skipped. Each line names an item and each item has a line, since a \
              list that drifts from the items holds no budget. On the template's tree, where \
              TEMPLATE-SETUP.md exists, the rule reports every finding; on a derived project's \
              tree, without it, the rule reports nothing, a missing list and a malformed line \
              among them, since the project does not own the text the list counts.",
    decides: &[
        "NUC-rule-text-is-budgeted §1",
        "OPS-template-rule-text-is-budgeted §1",
    ],
    reads: &[Input::Budget, Input::SetupFile],
    since: EARLIEST,
    check,
};

fn finding(reason: &'static str, file: &str, line: Option<usize>, message: String) -> Finding {
    Finding {
        rule: RULE_ID,
        reason,
        file: file.to_owned(),
        line,
        message,
    }
}

fn check(inputs: &Inputs) -> Outcome {
    // A derived tree gets no finding (API-budget-silent-on-derived-trees §4).
    if !inputs.setup_file {
        return Outcome::default();
    }
    let budget = &inputs.budget;
    let at = crate::budget::LIST;
    let Some(list) = &budget.list else {
        return vec![finding(
            "absent",
            at,
            None,
            format!(
                "not found — it holds one line '<count> <item>' per item of the rule text ({ADR})"
            ),
        )]
        .into();
    };
    let no_items = no_items(budget);
    let mut findings = Vec::new();
    let mut seen = BTreeSet::new();
    for line in lines(list) {
        match line {
            Line::Malformed { number, line } => findings.push(finding(
                "malformed",
                at,
                Some(number),
                format!(
                    "'{}' is no line '<count> <item>'",
                    String::from_utf8_lossy(line)
                ),
            )),
            Line::Entry { number, item, .. } => {
                seen.insert(item);
                if self::item(budget, &no_items, item).is_none() {
                    findings.push(finding(
                        "gone",
                        at,
                        Some(number),
                        format!(
                            "names {}, which is no item of the rule text — remove the line",
                            String::from_utf8_lossy(item)
                        ),
                    ));
                }
            }
        }
    }
    for (name, text) in &budget.items {
        if seen.contains(name.as_bytes()) || no_items.contains(name) {
            continue;
        }
        let count = match words(name, text.as_deref()) {
            Ok(count) => count,
            Err(refusal) => {
                return Outcome {
                    refusal: Some(refusal),
                    ..Outcome::default()
                };
            }
        };
        findings.push(finding(
            "missing",
            name,
            None,
            format!("no line in {at} — add '{count} {name}', and name it in the hand-off"),
        ));
    }
    findings.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::Budget;

    /// The items with their texts, each counted.
    fn budget(list: Option<&str>, items: &[(&str, &str)]) -> Budget {
        Budget {
            list: list.map(|list| list.as_bytes().to_vec()),
            items: items
                .iter()
                .map(|(name, text)| ((*name).to_owned(), Some(text.as_bytes().to_vec())))
                .collect(),
        }
    }

    fn keys(inputs: &Inputs) -> Vec<String> {
        let outcome = check(inputs);
        assert_eq!(outcome.refusal, None);
        outcome
            .findings
            .iter()
            .map(|f| {
                let line = f.line.map(|n| format!(":{n}")).unwrap_or_default();
                format!("{}{line} {} {}", f.file, f.reason, f.message)
            })
            .collect()
    }

    fn inputs(budget: Budget, template: bool) -> Inputs {
        Inputs {
            budget,
            setup_file: template,
            ..Inputs::default()
        }
    }

    /// Verifies: API-budget-silent-on-derived-trees
    #[test]
    fn the_template_names_each_item_and_each_line_an_item() {
        let tree = budget(
            Some("1 AGENTS.md\n4 docs/adr/NUC-z.md\n3\n"),
            &[
                ("AGENTS.md", "a"),
                (".agents/skills/b/", "x y"),
                ("docs/adr/NUC-y.md", "# T\n## Decision\nd\n"),
            ],
        );
        assert_eq!(
            keys(&inputs(tree.clone(), true)),
            [
                "docs/budget.txt:2 gone names docs/adr/NUC-z.md, which is no item of the rule text — remove the line",
                "docs/budget.txt:3 malformed '3' is no line '<count> <item>'",
                ".agents/skills/b/ missing no line in docs/budget.txt — add '2 .agents/skills/b/', and name it in the hand-off",
                "docs/adr/NUC-y.md missing no line in docs/budget.txt — add '1 docs/adr/NUC-y.md', and name it in the hand-off",
            ]
        );
        // A derived project gets no finding, a malformed line and a missing list among them.
        assert!(keys(&inputs(tree, false)).is_empty());
        let absent = budget(None, &[("AGENTS.md", "a")]);
        assert!(keys(&inputs(absent, false)).is_empty());
    }

    #[test]
    fn an_item_is_counted_by_bytes_and_one_not_read_is_not_decided() {
        let mut tree = budget(Some(""), &[("AGENTS.md", "a\u{a0}b")]);
        assert_eq!(
            keys(&inputs(tree.clone(), true)),
            [
                "AGENTS.md missing no line in docs/budget.txt — add '1 AGENTS.md', and name it in the hand-off"
            ]
        );
        tree.items.insert("AGENTS.md".to_owned(), None);
        let outcome = check(&inputs(tree, true));
        assert!(outcome.refusal.is_some_and(|r| r.contains("did not read")));
    }

    /// On a tree held to the list `nuc` carries, the list is `docs/budget.txt`: in the template
    /// the rule reports it `absent` without it, and each finding of a list names it; a derived
    /// project gets neither finding.
    /// Verifies: API-check-lists-hold-all-gates, API-budget-silent-on-derived-trees
    #[test]
    fn a_moved_list_is_read_and_named_at_docs_budget_txt() {
        let tree = budget(None, &[("AGENTS.md", "a")]);
        let held = |tree| inputs(tree, true);
        assert_eq!(
            keys(&held(tree.clone())),
            [format!(
                "docs/budget.txt absent not found — it holds one line '<count> <item>' per item of the rule text ({ADR})"
            )]
        );
        assert!(keys(&inputs(tree.clone(), false)).is_empty());
        let tree = Budget {
            list: Some(b"3\n1 AGENTS.md\n".to_vec()),
            ..tree
        };
        assert_eq!(
            keys(&held(tree.clone())),
            ["docs/budget.txt:1 malformed '3' is no line '<count> <item>'"]
        );
        assert!(keys(&inputs(tree, false)).is_empty());
    }

    /// The items of a template whose `NUC-y` reads superseded and whose `NUC-r` reads rejected,
    /// beside `NUC-x` in force, with the list.
    fn superseded_record(list: &str) -> Budget {
        let adr = |status: &str| format!("# T\n\n- **Status:** {status}\n\n## Decision\nd\n");
        let (x, y, r) = (
            adr("🟢 accepted"),
            adr("⚪ superseded by [NUC-x](NUC-x.md)"),
            adr("🔴 rejected"),
        );
        budget(
            Some(list),
            &[
                ("docs/adr/NUC-x.md", &x),
                ("docs/adr/NUC-y.md", &y),
                ("docs/adr/NUC-r.md", &r),
            ],
        )
    }

    /// Verifies: API-budget-silent-on-derived-trees
    #[test]
    fn a_superseded_or_rejected_adr_is_no_item() {
        let held = |list: &str, template: bool| keys(&inputs(superseded_record(list), template));
        // The template needs no line of an ADR that is no item.
        assert!(held("7 docs/adr/NUC-x.md\n", true).is_empty());
        // A line of one fails as a line of a deleted file does.
        assert_eq!(
            held(
                "7 docs/adr/NUC-x.md\n7 docs/adr/NUC-y.md\n7 docs/adr/NUC-r.md\n",
                true
            ),
            [
                "docs/budget.txt:2 gone names docs/adr/NUC-y.md, which is no item of the rule text \
                 — remove the line",
                "docs/budget.txt:3 gone names docs/adr/NUC-r.md, which is no item of the rule text \
                 — remove the line",
            ]
        );
        // A derived project's line of one passes.
        assert!(held("7 docs/adr/NUC-x.md\n7 docs/adr/NUC-y.md\n", false).is_empty());
        // An ADR in force without its line in the template fails as before.
        assert_eq!(
            held("", true),
            [
                "docs/adr/NUC-x.md missing no line in docs/budget.txt — add '1 docs/adr/NUC-x.md', \
                 and name it in the hand-off"
            ]
        );
    }

    /// A project in its setup still has `TEMPLATE-SETUP.md`, and is read as the template until the
    /// setup removes it, as its bash reads it: its own skill without a line is missing, with the
    /// list at docs/budget.txt too, since the rule reads no release. A pin.
    /// Verifies: API-check-lists-hold-all-gates
    /// Verifies: API-budget-silent-on-derived-trees
    #[test]
    fn a_project_in_its_setup_is_read_as_the_template() {
        let tree = budget(
            Some("1 AGENTS.md\n2 .agents/skills/s/\n"),
            &[
                ("AGENTS.md", "a"),
                (".agents/skills/s/", "changed by the project"),
                (".agents/skills/own/", "the project's own"),
            ],
        );
        let held = inputs(tree, true);
        let found = keys(&held);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(".agents/skills/own/ missing no line in docs/budget.txt"),
            "{found:?}"
        );
    }
}
