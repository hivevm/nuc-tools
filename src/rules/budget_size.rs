//! The rule `budget/size` of the template's `scripts/check-budget.sh` from v0.13.1 on: each item
//! of the rule text that a line of `scripts/budget.txt` names has the count of words the line
//! records, as `wc -w` counts them before v0.14.0 and by bytes from it on, the count read as bash's
//! arithmetic reads it. A tree of an earlier release has no such check.

use super::{Input, Inputs, Outcome, Rule};
use crate::budget::{ADR, LIST, Line, item, lines, words};
use crate::finding::Finding;

pub const RULE_ID: &str = "budget/size";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["over", "under"],
    explain: "Each item of the template's rule text that a line of scripts/budget.txt names has \
              the count of words the line records: AGENTS.md, each skill under .agents/skills/ \
              with all its Markdown files together, and the Decision and Enforcement of each NUC- \
              ADR without their headings. A word is a run of bytes between ASCII white \
              space; before v0.14.0 it is what wc -w of GNU coreutils 9.5 or later counts under \
              LC_ALL=C, the byte 0xA0 a delimiter as a no-break space. A rise \
              waits for the human to accept it, and a cut lowers its line in the change that \
              makes it, so the rule text grows only on purpose. From template release v0.13.1 on.",
    reads: &[Input::Budget, Input::Release],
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
    if !inputs.carries_at_least(RULE.since) {
        return Outcome::default();
    }
    let budget = &inputs.budget;
    let Some(list) = &budget.list else {
        return Outcome::default();
    };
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
        let got = match words(inputs, name, text) {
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
                     the line in {LIST} and name it in the hand-off ({ADR})"
                ),
            ));
        } else if got_value < value {
            findings.push(finding(
                "under",
                name,
                format!(
                    "{got} words under its line of {want} — record the cut: lower the line in \
                     {LIST} to {got}"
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
    use crate::config::Version;

    fn inputs(list: &str, items: &[(&str, &str)], release: Option<Version>) -> Inputs {
        Inputs {
            budget: Budget {
                list: Some(list.as_bytes().to_vec()),
                items: items
                    .iter()
                    .map(|(name, text)| ((*name).to_owned(), Some(text.as_bytes().to_vec())))
                    .collect(),
            },
            release,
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
            keys(&inputs(list, &items, None)),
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
            keys(&inputs("4 AGENTS.md\n", &items, None)),
            [
                "AGENTS.md under 3 words under its line of 4 — record the cut: lower the line in \
                 scripts/budget.txt to 3"
            ]
        );
        assert!(keys(&inputs("9 AGENTS.md\n", &items, Some(Version(0, 13, 0)))).is_empty());
    }

    #[test]
    fn a_count_is_read_as_bash_s_arithmetic_reads_it() {
        let items = [("AGENTS.md", "a b c d e f g h i j")];
        // 012 is octal 10, 08 makes both tests false, and 2^64 + 10 wraps to 10.
        let list = "012 AGENTS.md\n08 AGENTS.md\n18446744073709551626 AGENTS.md\n";
        assert!(keys(&inputs(list, &items, None)).is_empty());
        let over = keys(&inputs(
            "011 AGENTS.md\n18446744073709551616 AGENTS.md\n",
            &items,
            None,
        ));
        assert_eq!(over.len(), 2);
        assert!(over[0].contains("10 words over its line of 011 "));
        assert!(over[1].contains("10 words over its line of 18446744073709551616 "));
    }

    #[test]
    fn a_no_break_space_parts_words_up_to_v0_13_3_and_is_part_of_one_from_v0_14_0() {
        assert_eq!(
            keys(&inputs(
                "1 AGENTS.md\n",
                &[("AGENTS.md", "a\u{a0}b voilàx")],
                Some(Version(0, 13, 1))
            )),
            [format!(
                "AGENTS.md over 4 words over its line of 1 — a rise is the human's to accept: \
                 raise the line in scripts/budget.txt and name it in the hand-off ({ADR})"
            )]
        );
        let items = [("AGENTS.md", "a\u{a0}b voilàx")];
        let newest = inputs("2 AGENTS.md\n", &items, Some(Version(0, 14, 0)));
        assert!(keys(&newest).is_empty());
    }
}
