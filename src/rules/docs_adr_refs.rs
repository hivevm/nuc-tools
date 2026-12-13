//! Check 5 of the template's `scripts/check-docs.sh`: every `<CAT>-<slug>` reference in a text file
//! of the repository names an ADR file that exists in `docs/adr/`, and each rule key of the
//! script an ADR in force names is one its header lists. The template and the superseded and
//! rejected ADRs are not read.

use super::{Input, Inputs, Rule};
use crate::adr::{self, show};
use crate::bash;
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/adr-refs";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["unmatched", "unlisted"],
    explain: "Every '<CAT>-<slug>' reference of a category of the record in a text file names an \
              ADR file that exists in docs/adr/. A follow-up that does not exist yet is described \
              by topic, never by an identifier. A reference has no letter, digit, '-', or '_' \
              beside it, and a code span of Markdown is not read. The template and superseded or \
              rejected ADRs are not read: they describe a state of the repository that does not \
              exist. Each rule key of scripts/check-docs.sh the Applies to of an ADR in force \
              names is one the script's header lists, an old key included; a tree without the \
              script has no header to hold it to.",
    reads: &[Input::Adr, Input::TextFiles, Input::RuleKeys],
    check: |inputs| check(inputs).into(),
};

/// The rule keys of `scripts/check-docs.sh` that the *Applies to* of an ADR in force names and the
/// script's header does not list; a tree without the script has no header, as the bash, which
/// reads its own, has one wherever it runs, and none is reported.
fn unlisted_keys(inputs: &Inputs) -> Vec<Finding> {
    let Some(keys) = &inputs.rule_keys else {
        return Vec::new();
    };
    let listed = |key: &str| keys.contains(key);
    let mut found = Vec::new();
    for (name, header) in adr::named_headers(&inputs.adr) {
        let applies = header.field("Applies to").unwrap_or(b"");
        let status = header.field("Status").unwrap_or(b"");
        if !bash::contains(applies, b"the rule")
            || bash::contains(status, "⚪".as_bytes())
            || bash::contains(status, "🔴".as_bytes())
        {
            continue;
        }
        for (path, keys) in adr::rule_paths(applies) {
            if path != "scripts/check-docs.sh" {
                continue;
            }
            // The bash splits the keys at spaces, as an unquoted `$keys` splits.
            let words = keys.iter().flat_map(|key| key.split([' ', '\t', '\n']));
            for key in words.filter(|key| !key.is_empty() && !listed(key)) {
                found.push(Finding {
                    rule: RULE_ID,
                    reason: "unlisted",
                    file: format!("docs/adr/{name}"),
                    line: None,
                    message: format!(
                        "Applies to names the rule '{key}' of scripts/check-docs.sh, which its \
                         header does not list"
                    ),
                });
            }
        }
    }
    found
}

/// Each `<CAT>-<slug>` of a category of the record, with no word character beside it and outside
/// the code spans of a Markdown line, names an ADR file of the record; and each rule key of
/// `scripts/check-docs.sh` an ADR in force names is one its header lists.
fn check(inputs: &Inputs) -> Vec<Finding> {
    let known: std::collections::BTreeSet<&str> = adr::category_names(&inputs.adr)
        .into_iter()
        .map(|name| name.strip_suffix(".md").unwrap_or(name))
        .collect();
    let categories = adr::categories(inputs.adr.get("README.md").map(Vec::as_slice));
    let inactive = adr::named_inactive_paths(&inputs.adr);
    let mut found = Vec::new();
    for (path, text) in &inputs.text_files {
        if path == "docs/adr/template.md" || inactive.contains(path.as_str()) {
            continue;
        }
        for (n, raw) in bash::awk_lines(text).into_iter().enumerate() {
            if !adr::holds_reference(raw, &categories) {
                continue;
            }
            let line = if path.ends_with(".md") {
                adr::code_spans_out(raw)
            } else {
                raw.to_vec()
            };
            for reference in adr::named_references(&line, &categories) {
                let reference = show(reference);
                if !known.contains(reference.as_str()) {
                    found.push(Finding {
                        rule: RULE_ID,
                        reason: "unmatched",
                        file: path.clone(),
                        line: Some(n + 1),
                        message: format!(
                            "reference '{reference}' matches no ADR file in docs/adr/"
                        ),
                    });
                }
            }
        }
    }
    found.extend(unlisted_keys(inputs));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_names_an_adr_file_and_the_template_and_inactive_adrs_are_not_read() {
        use crate::testing::cat_id;
        let (a, gone) = (cat_id("SEC", "a-rule"), cat_id("SEC", "gone-rule"));
        let mut inputs = Inputs::default();
        let mut add = |path: String, text: String| {
            if let Some(name) = path.strip_prefix("docs/adr/") {
                inputs
                    .adr
                    .insert(name.to_owned(), text.clone().into_bytes());
            }
            inputs.text_files.insert(path, text.into_bytes());
        };
        let cites = format!("See {a} and {gone}.\n");
        add(
            format!("docs/adr/{a}.md"),
            format!("# {a}: x\n\n- **Status:** 🟢 accepted\n"),
        );
        add("README.md".to_owned(), cites.clone());
        add("docs/adr/template.md".to_owned(), cites.clone());
        for (slug, status) in [("old-rule", "⚪ superseded"), ("no-rule", "🔴 rejected")] {
            add(
                format!("docs/adr/{}.md", cat_id("SEC", slug)),
                format!("- **Status:** {status}\n{cites}"),
            );
        }
        let found: Vec<(String, Option<usize>, String)> = check(&inputs)
            .into_iter()
            .map(|f| (f.file, f.line, f.message))
            .collect();
        assert_eq!(
            found,
            [(
                "README.md".to_owned(),
                Some(1),
                format!("reference '{gone}' matches no ADR file in docs/adr/")
            )]
        );
    }

    #[test]
    fn a_rule_key_of_check_docs_is_one_its_header_lists() {
        use crate::testing::cat_id;
        let adr = |status: &str, applies: &str| {
            format!("# x\n\n- **Status:** {status}\n- **Applies to:** {applies}\n").into_bytes()
        };
        let keyed = "the rules `docs/links` and `docs/no-such-key` of `scripts/check-docs.sh`, \
                     the rule `build/x` of `scripts/check-build.sh`";
        let run = |keys: Option<&[&str]>| -> Vec<String> {
            let inputs = Inputs {
                adr: [
                    (
                        format!("{}.md", cat_id("SEC", "a-rule")),
                        adr("🟢 accepted", keyed),
                    ),
                    (
                        format!("{}.md", cat_id("SEC", "b-rule")),
                        adr("🔴 rejected", keyed),
                    ),
                ]
                .into(),
                rule_keys: keys.map(|k| k.iter().map(|k| (*k).to_owned()).collect()),
                ..Inputs::default()
            };
            check(&inputs)
                .into_iter()
                .map(|f| format!("{} {}: {}", f.reason, f.file, f.message))
                .collect()
        };
        let missing = format!(
            "unlisted docs/adr/{}.md: Applies to names the rule 'docs/no-such-key' of \
             scripts/check-docs.sh, which its header does not list",
            cat_id("SEC", "a-rule")
        );
        assert!(run(None).is_empty());
        assert_eq!(run(Some(&["docs/links"])), [missing.as_str()]);
        assert!(run(Some(&["docs/links", "docs/no-such-key"])).is_empty());
    }
}
