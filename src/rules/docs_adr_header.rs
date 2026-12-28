//! Check 7 of the template's `scripts/check-docs.sh`: every ADR writes its header fields
//! as the list item `- **<Name>:** …`, its status line carries exactly one legend emoji with the
//! word that belongs to it, and no ADR keeps the instruction paragraph of `docs/adr/template.md`.

use super::{EARLIEST, Input, Inputs, Rule};
use crate::adr::{self, show};
use crate::bash;
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/adr-header";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["field", "emojis", "word", "instruction"],
    explain: "Every ADR's '**Status:**' line carries exactly one legend emoji and the word that \
              belongs to it, every header field is the list item '- **<Name>:** …' of \
              docs/adr/template.md, and no ADR still contains the template's instruction \
              paragraph. A leftover list of alternatives or a word contradicting its emoji \
              survives the index check, and the word is what a reader believes; a field in \
              another form is skipped by every script that reads the header.",
    decides: &[
        "NUC-adrs-are-named-by-category §1",
        "NUC-adrs-are-named-by-category §2",
    ],
    reads: &[Input::Adr],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// The word that belongs to each emoji of the legend.
fn word_of(emoji: &str) -> &'static str {
    match emoji {
        "🟢" => "accepted",
        "🟡" => "proposed",
        "🔴" => "rejected",
        _ => "superseded",
    }
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    let mut found = Vec::new();
    // The record is named by category, and its header knows the fields Extends, Narrows, and Role.
    for (name, header) in adr::named_headers(&inputs.adr) {
        let path = format!("docs/adr/{name}");
        let at = |line, reason, message: &str| Finding {
            rule: RULE_ID,
            reason,
            file: path.clone(),
            line,
            message: message.to_owned(),
        };
        for stray in &header.stray {
            // '<line number>:<line>' as the awk prints it; the bash names the part before ':'.
            let before = stray.split(|&b| b == b':').next().unwrap_or(stray);
            let line = show(before).parse().ok();
            found.push(at(line, "field", "a header field not written as the list item '- **<Name>:** …' of template.md — every script reads only that form"));
        }
        let status = header.field("Status").unwrap_or(b"");
        if let (Some(emoji), count) = adr::status_emoji(status) {
            let at_emoji = bash::find(status, emoji.as_bytes()).unwrap_or(0);
            let word = bash::first_word(&status[at_emoji + emoji.len()..]);
            let expected = word_of(emoji);
            if count > 1 {
                found.push(at(
                    None,
                    "emojis",
                    &format!("status line carries {count} status emoji — keep exactly one"),
                ));
            } else if word != expected.as_bytes() {
                let word = if word.is_empty() {
                    "<nothing>".to_owned()
                } else {
                    show(word)
                };
                found.push(at(
                    None,
                    "word",
                    &format!("status line reads '{emoji} {word}', but {emoji} means '{expected}'"),
                ));
            }
        }
        if header.needle {
            found.push(at(
                None,
                "instruction",
                "still carries the instruction paragraph from template.md — delete it",
            ));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cat_id;

    const TEMPLATE: &str =
        "# <CAT>-<slug>: T\n\n*Complete the header and delete what does not apply. More.*\n";

    /// A record named by category of the template and its one ADR, `a-rule` of the category SEC,
    /// with the text.
    fn inputs(text: &str) -> Inputs {
        Inputs {
            adr: [
                ("template.md".to_owned(), TEMPLATE.as_bytes().to_vec()),
                (
                    format!("{}.md", cat_id("SEC", "a-rule")),
                    text.as_bytes().to_vec(),
                ),
            ]
            .into(),
            ..Inputs::default()
        }
    }

    fn messages(text: &str) -> Vec<String> {
        check(&inputs(text))
            .into_iter()
            .map(|f| f.message)
            .collect()
    }

    /// The key of each finding, `<rule ID>:<reason>`.
    fn keys(text: &str) -> Vec<String> {
        check(&inputs(text))
            .into_iter()
            .map(|f| format!("{}:{}", f.rule, f.reason))
            .collect()
    }

    #[test]
    fn each_status_and_the_instruction_fail_with_their_key() {
        assert_eq!(
            keys("- **Status:** 🟢 🟡 accepted\n"),
            ["docs/adr-header:emojis"]
        );
        assert_eq!(
            keys("- **Status:** 🟢 proposed\n"),
            ["docs/adr-header:word"]
        );
        assert_eq!(
            keys(
                "- **Status:** 🟢 accepted\n\n*Complete the header and delete what does not apply.*\n"
            ),
            ["docs/adr-header:instruction"]
        );
    }

    #[test]
    fn the_fields_extends_narrows_and_role_count_as_header_fields() {
        let id = cat_id("SEC", "a-rule");
        let text = format!("# {id}: x\n\n**Role:** harness\n- **Status:** 🟡 proposed\n");
        let reasons: Vec<&str> = check(&inputs(&text))
            .into_iter()
            .map(|f| f.reason)
            .collect();
        assert_eq!(reasons, ["field"]);
    }

    #[test]
    fn the_instruction_paragraph_of_the_template_fails() {
        let text =
            "- **Status:** 🟢 accepted\n\n*Complete the header and delete what does not apply.*\n";
        assert_eq!(
            messages(text),
            ["still carries the instruction paragraph from template.md — delete it"]
        );
        assert_eq!(
            messages("- **Status:** 🟢 accepted\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_word_of_the_status_is_split_as_read_splits_it_so_a_carriage_return_stays() {
        assert_eq!(
            messages("- **Status:** 🟢 accepted\r\n"),
            ["status line reads '🟢 accepted\r', but 🟢 means 'accepted'"]
        );
        assert_eq!(
            messages("- **Status:** 🟢\taccepted by X\n"),
            Vec::<String>::new()
        );
    }
}
