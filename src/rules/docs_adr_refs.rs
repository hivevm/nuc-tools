//! Check 5 of the template's `scripts/check-docs.sh`: every `<CAT>-<slug>` reference in a text file
//! of the repository names an ADR file that exists in `docs/adr/`, and each rule key of the
//! script an ADR in force names is one its header lists. The template and the superseded and
//! rejected ADRs are not read. From v0.13.0 on, a citation of a superseded or rejected ADR outside
//! `docs/adr/` names on its line, outside a code span, the successor its status names; a file
//! `.gitattributes` marks `linguist-generated` is exempt. From v0.14.0 on, an identifier no file
//! matches fails at most once a line too.

use super::{CHECK_TABLES, EARLIEST, Input, Inputs, READABLE_JSON, Rule};
use crate::adr::{self, show};
use crate::bash;
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/adr-refs";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["unmatched", "unlisted", "inactive"],
    explain: "Every '<CAT>-<slug>' reference of a category of the record in a text file names an \
              ADR file that exists in docs/adr/. A follow-up that does not exist yet is described \
              by topic, never by an identifier. A reference has no letter, digit, '-', or '_' \
              beside it, and a code span of Markdown is not read. The template and superseded or \
              rejected ADRs are not read: they describe a state of the repository that does not \
              exist. Each rule key of scripts/check-docs.sh the Applies to of an ADR in force \
              names is one the script's header lists, an old key included; a tree without the \
              script has no header to hold it to. From template release v0.13.0 on, a citation of \
              a superseded or rejected ADR outside docs/adr/ names on its line, outside a code \
              span, the successor its status names; a rejected ADR has none, so its citation \
              fails. docs/SPECIFICATION.md is no exception, and only a human lands its change. A \
              file .gitattributes marks 'linguist-generated' is exempt. From v0.14.0 on, each \
              identifier fails at most once a line.",
    reads: &[
        Input::Adr,
        Input::TextFiles,
        Input::RuleKeys,
        Input::Generated,
        Input::Release,
    ],
    since: EARLIEST,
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

/// Whether the line names the word, with none of the word characters `A-Za-z0-9_-` beside it, as
/// `(^|[^$ADR_WORD_CHARS])<word>([^$ADR_WORD_CHARS]|$)` matches in the C locale.
fn names_word(line: &[u8], word: &[u8]) -> bool {
    let is_word = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-';
    (0..line.len().saturating_sub(word.len() - 1)).any(|i| {
        line[i..].starts_with(word)
            && (i == 0 || !is_word(&line[i - 1]))
            && line.get(i + word.len()).is_none_or(|b| !is_word(b))
    })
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
    let headers = adr::named_headers(&inputs.adr);
    let successors = inputs.carries_at_least(CHECK_TABLES);
    let once = inputs.carries_at_least(READABLE_JSON);
    let mut found = Vec::new();
    for (path, text) in &inputs.text_files {
        if path == "docs/adr/template.md" || inactive.contains(path.as_str()) {
            continue;
        }
        // The record keeps its text, and a tool writes a generated file.
        let held = successors && !path.starts_with("docs/adr/") && !inputs.generated.contains(path);
        for (n, raw) in bash::awk_lines(text).into_iter().enumerate() {
            if !adr::holds_reference(raw, &categories) {
                continue;
            }
            let line = if path.ends_with(".md") {
                adr::code_spans_out(raw)
            } else {
                raw.to_vec()
            };
            // Each inactive ADR fails once a line, and from v0.14.0 on each unmatched one.
            let mut seen: Vec<String> = Vec::new();
            for reference in adr::named_references(&line, &categories) {
                let reference = show(reference);
                if !known.contains(reference.as_str()) {
                    if once && seen.contains(&reference) {
                        continue;
                    }
                    seen.push(reference.clone());
                    found.push(Finding {
                        rule: RULE_ID,
                        reason: "unmatched",
                        file: path.clone(),
                        line: Some(n + 1),
                        message: format!(
                            "reference '{reference}' matches no ADR file in docs/adr/"
                        ),
                    });
                    continue;
                }
                let name = format!("{reference}.md");
                if !held
                    || seen.contains(&reference)
                    || !inactive.contains(&format!("docs/adr/{name}"))
                {
                    continue;
                }
                seen.push(reference.clone());
                let status = headers
                    .get(name.as_str())
                    .and_then(|header| header.field("Status"))
                    .unwrap_or(b"");
                let successor = adr::named_successor(status, &categories);
                if successor
                    .as_deref()
                    .is_some_and(|successor| names_word(&line, successor.as_bytes()))
                {
                    continue;
                }
                let mut message = match successor {
                    Some(successor) => format!(
                        "cites '{reference}', which is superseded by {successor} — cite the \
                         successor on this line"
                    ),
                    None => format!(
                        "cites '{reference}', which is rejected — cite the decision in force \
                         instead"
                    ),
                };
                if path == "docs/SPECIFICATION.md" {
                    message.push_str("; only a human lands a change of docs/SPECIFICATION.md");
                }
                message.push_str(" (NUC-adrs-are-named-by-category §6)");
                found.push(Finding {
                    rule: RULE_ID,
                    reason: "inactive",
                    file: path.clone(),
                    line: Some(n + 1),
                    message,
                });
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
    fn an_identifier_no_file_matches_fails_once_a_line_from_v0_14_0_on() {
        use crate::testing::cat_id;
        let (a, b) = (cat_id("SEC", "gone-rule"), cat_id("SEC", "other-rule"));
        let mut inputs = Inputs::default();
        let text = format!("See [{a}]({a}.md) and {b}.\nSee {a}.\n");
        inputs
            .text_files
            .insert("README.md".to_owned(), text.into_bytes());
        let lines = |release| {
            let inputs = Inputs {
                release: Some(release),
                ..inputs.clone()
            };
            let lines: Vec<Option<usize>> = check(&inputs).into_iter().map(|f| f.line).collect();
            lines
        };
        assert_eq!(lines(CHECK_TABLES), [Some(1), Some(1), Some(1), Some(2)]);
        assert_eq!(lines(READABLE_JSON), [Some(1), Some(1), Some(2)]);
    }

    #[test]
    fn from_v0_13_0_a_citation_of_an_inactive_adr_outside_the_record_names_its_successor() {
        use crate::config::Version;
        use crate::testing::cat_id;
        let (old, new, no) = (
            cat_id("SEC", "old-rule"),
            cat_id("SEC", "new-rule"),
            cat_id("SEC", "no-rule"),
        );
        let adr = |id: &str, status: &str| {
            (
                format!("docs/adr/{id}.md"),
                format!("# {id}: x\n\n- **Status:** {status}\n"),
            )
        };
        let files = [
            adr(&old, &format!("⚪ superseded by [{new}]({new}.md)")),
            adr(&new, "🟢 accepted"),
            adr(&no, "🔴 rejected"),
            ("README.md".to_owned(), format!("See {old} and {old}.\n")),
            (
                "docs/plan/p/01-t.md".to_owned(),
                format!("See {old}, now [{new}]({new}.md).\nSee {old}, now `{new}`.\n"),
            ),
            (
                "scripts/lib/note.sh".to_owned(),
                format!("# See {no}, not `{old}`.\n"),
            ),
            ("tools/x.sh".to_owned(), format!("# {old}, now `{new}`.\n")),
            ("docs/SPECIFICATION.md".to_owned(), format!("See {old}.\n")),
            ("CHANGELOG.md".to_owned(), format!("See {old}.\n")),
            ("docs/adr/notes/x.md".to_owned(), format!("See {old}.\n")),
        ];
        let mut inputs = Inputs::default();
        for (path, text) in files {
            if let Some(name) = path.strip_prefix("docs/adr/") {
                inputs
                    .adr
                    .insert(name.to_owned(), text.clone().into_bytes());
            }
            inputs.text_files.insert(path, text.into_bytes());
        }
        inputs.generated.insert("CHANGELOG.md".to_owned());
        let run = |release: Version| -> Vec<String> {
            let inputs = Inputs {
                release: Some(release),
                ..inputs.clone()
            };
            check(&inputs)
                .into_iter()
                .map(|f| {
                    format!(
                        "{}:{}: {} [{}]",
                        f.file,
                        f.line.unwrap_or(0),
                        f.message,
                        f.reason
                    )
                })
                .collect()
        };
        assert!(run(Version(0, 12, 3)).is_empty());
        let superseded = |file: &str, n: usize, more: &str| {
            format!(
                "{file}:{n}: cites '{old}', which is superseded by {new} — cite the successor on \
                 this line{more} (NUC-adrs-are-named-by-category §6) [inactive]"
            )
        };
        assert_eq!(
            run(CHECK_TABLES),
            [
                superseded("README.md", 1, ""),
                superseded(
                    "docs/SPECIFICATION.md",
                    1,
                    "; only a human lands a change of docs/SPECIFICATION.md"
                ),
                superseded("docs/plan/p/01-t.md", 2, ""),
                format!(
                    "scripts/lib/note.sh:1: cites '{no}', which is rejected — cite the decision in \
                     force instead (NUC-adrs-are-named-by-category §6) [inactive]"
                ),
                superseded("scripts/lib/note.sh", 1, ""),
            ]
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
