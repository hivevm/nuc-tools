//! The rule `budget/list` of the template's `scripts/check-budget.sh` from v0.13.1 on: the list
//! `scripts/budget.txt` exists, and each of its lines that is no comment is `<count> <item>`. In
//! the template, where `TEMPLATE-SETUP.md` is a file, each line names an item of the rule text, and
//! each item has a line. A tree of an earlier release has no such check.

use std::collections::BTreeSet;

use super::{HOST_ADAPTERS, Input, Inputs, Outcome, Rule};
use crate::budget::{ADR, LIST, Line, item, lines, words};
use crate::finding::Finding;

pub const RULE_ID: &str = "budget/list";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["absent", "malformed", "gone", "missing"],
    explain: "The list scripts/budget.txt holds one line '<count> <item>' per item of the \
              template's rule text: AGENTS.md, each skill under .agents/skills/ with all its \
              Markdown files, and the Decision and Enforcement of each NUC- ADR. A comment and a \
              blank line are skipped. In the template, where TEMPLATE-SETUP.md exists, each line \
              names an item and each item has a line; a derived project's list may name items the \
              project lacks. A list that drifts from the items holds no budget. From template \
              release v0.13.1 on.",
    reads: &[Input::Budget, Input::SetupFile, Input::Release],
    since: HOST_ADAPTERS,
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
    if !inputs.carries_at_least(RULE.since) {
        return Outcome::default();
    }
    let budget = &inputs.budget;
    let Some(list) = &budget.list else {
        return vec![finding(
            "absent",
            LIST,
            None,
            format!(
                "not found — it holds one line '<count> <item>' per item of the rule text ({ADR})"
            ),
        )]
        .into();
    };
    let template = inputs.setup_file;
    let mut findings = Vec::new();
    let mut seen = BTreeSet::new();
    for line in lines(list) {
        match line {
            Line::Malformed { number, line } => findings.push(finding(
                "malformed",
                LIST,
                Some(number),
                format!(
                    "'{}' is no line '<count> <item>'",
                    String::from_utf8_lossy(line)
                ),
            )),
            Line::Entry { number, item, .. } => {
                seen.insert(item);
                if template && self::item(budget, item).is_none() {
                    findings.push(finding(
                        "gone",
                        LIST,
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
    if template {
        for (name, text) in &budget.items {
            if seen.contains(name.as_bytes()) {
                continue;
            }
            let count = match words(inputs, name, text.as_deref()) {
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
                format!("no line in {LIST} — add '{count} {name}', and name it in the hand-off"),
            ));
        }
    }
    findings.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::Budget;
    use crate::config::Version;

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

    fn inputs(budget: Budget, template: bool, release: Option<Version>) -> Inputs {
        Inputs {
            budget,
            setup_file: template,
            release,
            ..Inputs::default()
        }
    }

    #[test]
    fn a_tree_before_v0_13_1_has_no_such_check() {
        let tree = budget(Some("9 AGENTS.md\n1 x\nbad\n"), &[("AGENTS.md", "a")]);
        let before = inputs(tree.clone(), true, Some(Version(0, 13, 0)));
        assert!(check(&before).findings.is_empty());
        let absent = inputs(Budget::default(), true, Some(Version(0, 13, 0)));
        assert!(check(&absent).findings.is_empty());
        assert_eq!(keys(&inputs(tree, true, Some(Version(0, 13, 1)))).len(), 2);
    }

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
            keys(&inputs(tree.clone(), true, None)),
            [
                "scripts/budget.txt:2 gone names docs/adr/NUC-z.md, which is no item of the rule text — remove the line",
                "scripts/budget.txt:3 malformed '3' is no line '<count> <item>'",
                ".agents/skills/b/ missing no line in scripts/budget.txt — add '2 .agents/skills/b/', and name it in the hand-off",
                "docs/adr/NUC-y.md missing no line in scripts/budget.txt — add '1 docs/adr/NUC-y.md', and name it in the hand-off",
            ]
        );
        // A derived project compares only the items it has with their lines.
        assert_eq!(
            keys(&inputs(tree, false, None)),
            ["scripts/budget.txt:3 malformed '3' is no line '<count> <item>'"]
        );
        let absent = budget(None, &[("AGENTS.md", "a")]);
        assert_eq!(
            keys(&inputs(absent, false, None)),
            [format!(
                "scripts/budget.txt absent not found — it holds one line '<count> <item>' per item of the rule text ({ADR})"
            )]
        );
    }

    #[test]
    fn an_item_is_counted_as_the_release_counts_it_and_one_not_read_is_not_decided() {
        let mut tree = budget(Some(""), &[("AGENTS.md", "a\u{a0}b")]);
        for (release, count) in [(Version(0, 13, 1), 2), (Version(0, 14, 0), 1)] {
            assert_eq!(
                keys(&inputs(tree.clone(), true, Some(release))),
                [format!(
                    "AGENTS.md missing no line in scripts/budget.txt — add '{count} AGENTS.md', and name it in the hand-off"
                )]
            );
        }
        tree.items.insert("AGENTS.md".to_owned(), None);
        let outcome = check(&inputs(tree, true, None));
        assert!(outcome.refusal.is_some_and(|r| r.contains("did not read")));
    }
}
