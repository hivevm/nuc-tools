//! Check 6 of the template's `scripts/check-docs.sh`: a Markdown link whose text cites
//! an ADR points at that ADR's own file. Only links to ADR files are compared; the template and
//! the superseded and rejected ADRs are not read.

use super::{EARLIEST, Input, Inputs, Rule};
use crate::adr::{self, show};
use crate::finding::Finding;
use crate::markdown;

pub const RULE_ID: &str = "docs/adr-link-targets";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["other"],
    explain: "A Markdown link whose text cites an ADR points at that ADR's own file: the \
              identifier and the file it links name the same decision. Both halves resolve on \
              their own, so a renumbering, a copied line, or a consolidated decision set can leave \
              them naming different ADRs. Only links into ADR files are compared.",
    decides: &["NUC-adrs-are-named-by-category §6"],
    reads: &[Input::Adr, Input::TextFiles],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// Whether the directory of the file joined with the directory of the target is `docs/adr`, read
/// as text with `.` and `..` resolved, as `cd` and `pwd` resolve it where no link is in the way.
fn into_record(file: &str, target: &str) -> bool {
    let mut parts: Vec<&str> = file.split('/').collect();
    parts.pop();
    if let Some((dir, _)) = target.rsplit_once('/') {
        for part in dir.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    if parts.pop().is_none() {
                        return false;
                    }
                }
                part => parts.push(part),
            }
        }
    }
    parts == ["docs", "adr"]
}

/// Whether the name is that of an ADR file as `adr_is_file` reads it:
/// `[A-Za-z]+-[^/]*\.md`, whole.
fn is_named_file(name: &str) -> bool {
    let letters = name.bytes().take_while(u8::is_ascii_alphabetic).count();
    letters > 0
        && name.as_bytes().get(letters) == Some(&b'-')
        && name.len() >= letters + 1 + 3
        && name.ends_with(".md")
        && !name.contains('/')
}

/// A link whose text cites an ADR by `<CAT>-<slug>` and points at an ADR file in `docs/adr/`
/// points at that ADR's own file.
fn check(inputs: &Inputs) -> Vec<Finding> {
    let categories = adr::categories(inputs.adr.get("README.md").map(Vec::as_slice));
    let inactive = adr::named_inactive_paths(&inputs.adr);
    let mut found = Vec::new();
    for (path, text) in &inputs.text_files {
        if !path.ends_with(".md")
            || path == "docs/adr/template.md"
            || inactive.contains(path.as_str())
        {
            continue;
        }
        for (line, link) in markdown::links(text) {
            let Some(id) = adr::named_references(markdown::link_text(link), &categories)
                .first()
                .map(|id| show(id))
            else {
                continue;
            };
            let target = show(markdown::link_target(link));
            let target = target.split('#').next().unwrap_or(&target);
            let base = target.rsplit('/').next().unwrap_or(target);
            if !is_named_file(base) || !into_record(path, target) {
                continue;
            }
            if base.strip_suffix(".md") != Some(id.as_str()) {
                found.push(Finding {
                    rule: RULE_ID,
                    reason: "other",
                    file: path.clone(),
                    line: Some(line),
                    message: format!("link '{}' cites {id} but points at '{base}'", show(link)),
                });
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cat_id;

    /// The findings on the files given, each under `docs/adr/` an ADR of the record too.
    fn found(files: &[(&str, &str)]) -> Vec<(String, String)> {
        let mut inputs = Inputs::default();
        for (path, text) in files {
            inputs
                .text_files
                .insert((*path).to_owned(), text.as_bytes().to_vec());
            if let Some(name) = path.strip_prefix("docs/adr/") {
                inputs.adr.insert(name.to_owned(), text.as_bytes().to_vec());
            }
        }
        check(&inputs)
            .into_iter()
            .map(|f| (f.file, f.message))
            .collect()
    }

    #[test]
    fn a_link_points_at_the_file_of_the_first_adr_its_text_cites() {
        let (a, b) = (cat_id("SEC", "a-rule"), cat_id("SEC", "b-rule"));
        let right = format!("[{a}](adr/{a}.md#context)\n");
        assert_eq!(found(&[("docs/x.md", &right)]), []);
        let wrong = format!("[{a} and {b}](adr/{b}.md)\n");
        assert_eq!(
            found(&[("docs/x.md", &wrong)]),
            [(
                "docs/x.md".to_owned(),
                format!("link '[{a} and {b}](adr/{b}.md)' cites {a} but points at '{b}.md'")
            )]
        );
    }

    #[test]
    fn only_a_link_to_an_adr_file_of_the_record_is_compared() {
        let (a, b) = (cat_id("SEC", "a-rule"), cat_id("SEC", "b-rule"));
        let text = format!("[{a}](adr/README.md) [{a}](adr/0001-x.md) [{a}](guide/{b}.md)\n");
        assert_eq!(found(&[("docs/x.md", &text)]), []);
    }

    #[test]
    fn the_template_a_file_that_is_no_markdown_and_an_inactive_adr_are_not_read() {
        let (a, b) = (cat_id("SEC", "a-rule"), cat_id("SEC", "b-rule"));
        let wrong = format!("[{a}]({b}.md)\n");
        let superseded = format!("- **Status:** ⚪ superseded by {b}\n{wrong}");
        let rejected = format!("- **Status:** 🔴 rejected\n{wrong}");
        let script = format!("[{a}](../docs/adr/{b}.md)\n");
        let old = format!("docs/adr/{}.md", cat_id("SEC", "old-rule"));
        let gone = format!("docs/adr/{}.md", cat_id("SEC", "gone-rule"));
        assert_eq!(
            found(&[
                ("docs/adr/template.md", &wrong),
                (&old, &superseded),
                (&gone, &rejected),
                ("scripts/x.sh", &script),
            ]),
            []
        );
    }
}
