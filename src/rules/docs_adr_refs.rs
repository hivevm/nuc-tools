//! Check 5 of the template's `scripts/check-docs.sh`: every `<CAT>-<slug>` reference in a text file
//! of the repository names an ADR file that exists in `docs/adr/`, and each rule key of the
//! script an ADR in force names is one its header lists. The template and the superseded and
//! rejected ADRs are not read. A citation of a superseded or rejected ADR outside `docs/adr/` names
//! on its line, outside a code span, the successor its status names; a file `.gitattributes` marks
//! `linguist-generated` is not read, nor a hook the blob list of the hooks pins. An identifier no
//! file matches fails at most once a line too.
//! From v0.14.4, a sentence of a proposed ADR that cites another ADR and holds the word proposed or
//! accepted fails as well. A reference no file matches passes where it names a `NUC-` ADR moved
//! whole whose `OPS-` home the tree holds, or where ` of hivevm/nuc-tools` qualifies it
//! (API-adr-refs-reads-qualified-homes).

use super::{EARLIEST, Input, Inputs, Rule};
use crate::adr::{self, show};
use crate::bash;
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/adr-refs";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["unmatched", "unlisted", "inactive", "status"],
    explain: "Every '<CAT>-<slug>' reference of a record category in a text file names an ADR file \
              in docs/adr/. A reference has no letter, digit, '-', or '_' beside it, and a \
              Markdown code span is not read. The template and superseded or rejected ADRs are not \
              read. Each rule key of scripts/check-docs.sh the Applies to of an ADR in force names \
              is one the script's header lists, an old key included; a tree without the script \
              has no header. A citation of a superseded or rejected ADR outside docs/adr/ names \
              on its line, outside a code span, the successor its status names; a rejected ADR \
              has none, so its citation fails. docs/SPECIFICATION.md is no exception; only a \
              human lands its change. A file .gitattributes marks 'linguist-generated' is not \
              read, nor a pinned hook. Each identifier fails at most once a line. A proposed ADR \
              fails a sentence that cites another ADR and holds 'proposed' or 'accepted'. A NUC- \
              ADR moved whole passes where docs/adr/ holds its OPS- home. A reference followed \
              by ' of hivevm/nuc-tools' passes.",
    decides: &[
        "NUC-adrs-are-named-by-category §6",
        "API-adr-refs-reads-qualified-homes",
    ],
    reads: &[
        Input::Adr,
        Input::TextFiles,
        Input::RuleKeys,
        Input::Generated,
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
    let mut found = Vec::new();
    for (path, text) in &inputs.text_files {
        // A generated file keeps the words of another tree, which a later release may outlive
        // (API-floor-at-v0-16-0 §13); the hooks the pin holds are no text file of the tree.
        if path == "docs/adr/template.md"
            || inactive.contains(path.as_str())
            || inputs.generated.contains(path)
        {
            continue;
        }
        // The record keeps its text.
        let held = !path.starts_with("docs/adr/");
        for (n, raw) in bash::awk_lines(text).into_iter().enumerate() {
            if !adr::holds_reference(raw, &categories) {
                continue;
            }
            let line = if path.ends_with(".md") {
                adr::code_spans_out(raw)
            } else {
                raw.to_vec()
            };
            // Each inactive ADR fails once a line, and each unmatched one.
            let mut seen: Vec<String> = Vec::new();
            for named in adr::named_references(&line, &categories) {
                let reference = show(named);
                if !known.contains(reference.as_str()) {
                    let end = named.as_ptr() as usize - line.as_ptr() as usize + named.len();
                    if seen.contains(&reference)
                        || moved_home_held(&reference, &known)
                        || qualified(&line[end..])
                    {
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
    found.extend(status_words(inputs, &categories));
    found.extend(unlisted_keys(inputs));
    found
}

/// Whether `reference` names an ADR moved whole whose `OPS-` home is an ADR file of the tree, so
/// that a mention of it names that file (API-adr-refs-reads-qualified-homes §1, §3).
fn moved_home_held(reference: &str, known: &std::collections::BTreeSet<&str>) -> bool {
    crate::explain::MOVED_WHOLE
        .iter()
        .any(|(adr, home)| *adr == reference && known.contains(home))
}

/// The qualifier that names this repository as the home of a reference
/// (API-adr-refs-reads-qualified-homes §3).
const QUALIFIER: &[u8] = b" of hivevm/nuc-tools";

/// Whether the bytes after a reference qualify it: its clause ` §<digits>` where it has one, one
/// backtick where a code span ends, then [`QUALIFIER`], and after it none of a letter, a digit,
/// `_`, `-`, and `/` (API-adr-refs-reads-qualified-homes §3).
fn qualified(after: &[u8]) -> bool {
    let mut rest = after;
    if let Some(clause) = rest.strip_prefix(" §".as_bytes()) {
        let digits = clause.iter().take_while(|b| b.is_ascii_digit()).count();
        if digits > 0 {
            rest = &clause[digits..];
        }
    }
    rest = rest.strip_prefix(b"`").unwrap_or(rest);
    rest.strip_prefix(QUALIFIER).is_some_and(|tail| {
        tail.first()
            .is_none_or(|&b| !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'/')))
    })
}

/// Each sentence below the header of a proposed ADR that cites another ADR and holds the word
/// `proposed` or `accepted`, as `status_words` of the bash finds it, by the line the sentence
/// starts on and the first other ADR it cites (NUC-adrs-are-named-by-category §6).
fn status_words(inputs: &Inputs, categories: &[String]) -> Vec<Finding> {
    let mut found = Vec::new();
    for (name, header) in adr::named_headers(&inputs.adr) {
        if !header
            .field("Status")
            .is_some_and(|status| bash::contains(status, "🟡".as_bytes()))
        {
            continue;
        }
        let own = name.strip_suffix(".md").unwrap_or(name);
        for (line, other) in sentences_naming_status(&inputs.adr[name], own, categories) {
            found.push(Finding {
                rule: RULE_ID,
                reason: "status",
                file: format!("docs/adr/{name}"),
                line: Some(line),
                message: format!(
                    "cites {other} in a sentence that holds 'proposed' or 'accepted', a status \
                     that moves while accepted text does not — cite it by its identifier alone, \
                     and move the word to another sentence (NUC-adrs-are-named-by-category §6)"
                ),
            });
        }
    }
    found
}

/// The runs of prose of an ADR below its header, each with the line it starts on, as the awk of
/// `status_words` gathers them: a paragraph, a list item, a heading, a table row, and fenced code
/// end a run, and the header ends at the first `## ` line.
fn prose_runs(text: &[u8]) -> Vec<(usize, Vec<u8>)> {
    let mut runs = Vec::new();
    let mut fence = crate::markdown::Fence::default();
    let mut buf: Option<(usize, Vec<u8>)> = None;
    let mut head = true;
    for (n, line) in bash::awk_lines(text).into_iter().enumerate() {
        let fenced = fence.fenced(line) != 0;
        if head && !line.starts_with(b"## ") {
            continue;
        }
        head = false;
        let rest = &line[line.iter().take_while(|&&b| bash::is_space(b)).count()..];
        if fenced || line.starts_with(b"#") || rest.starts_with(b"|") || rest.is_empty() {
            runs.extend(buf.take());
            continue;
        }
        if list_item(rest) {
            runs.extend(buf.take());
        }
        match &mut buf {
            Some((_, text)) => {
                text.push(b'\n');
                text.extend_from_slice(line);
            }
            None => buf = Some((n + 1, line.to_vec())),
        }
    }
    runs.extend(buf);
    runs
}

/// Whether the line, its leading blanks taken off, opens a list item: `-`, `*`, `+`, or digits and
/// `.`, then a blank.
fn list_item(rest: &[u8]) -> bool {
    let mark = match rest.first() {
        Some(b'-' | b'*' | b'+') => 1,
        _ => {
            let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
            if digits == 0 || rest.get(digits) != Some(&b'.') {
                return false;
            }
            digits + 1
        }
    };
    rest.get(mark).is_some_and(|&b| bash::is_space(b))
}

/// The sentences of a run, each with its offset in lines from the run's first: a sentence ends
/// after `.`, `!`, or `?`, any closing `)`, `"`, or `'`, and a blank or a line break.
fn sentences(run: &[u8]) -> Vec<(usize, &[u8])> {
    let mut out = Vec::new();
    let (mut rest, mut at) = (run, 0);
    while !rest.is_empty() {
        let end = (0..rest.len())
            .find_map(|i| {
                if !matches!(rest[i], b'.' | b'!' | b'?') {
                    return None;
                }
                let close = rest[i + 1..]
                    .iter()
                    .take_while(|b| matches!(b, b')' | b'"' | b'\''))
                    .count();
                matches!(rest.get(i + 1 + close), Some(b' ' | b'\n')).then_some(i + close + 2)
            })
            .unwrap_or(rest.len());
        let (sentence, tail) = rest.split_at(end);
        out.push((at, sentence));
        at += sentence.iter().filter(|&&b| b == b'\n').count();
        rest = tail;
    }
    out
}

/// The sentence with each code span, two backticks and what stands between, put as a blank, and
/// each link target `](…)` as `]`, as the two `gsub` of `judge` do.
fn stripped(sentence: &[u8]) -> Vec<u8> {
    let mut spans = Vec::new();
    let mut rest = sentence;
    while let Some(open) = rest.iter().position(|&b| b == b'`') {
        let Some(close) = rest[open + 1..].iter().position(|&b| b == b'`') else {
            break;
        };
        spans.extend_from_slice(&rest[..open]);
        spans.push(b' ');
        rest = &rest[open + 1 + close + 1..];
    }
    spans.extend_from_slice(rest);
    let mut out = Vec::new();
    let mut i = 0;
    while i < spans.len() {
        if spans[i..].starts_with(b"](")
            && let Some(close) = spans[i + 2..].iter().position(|&b| b == b')')
        {
            out.push(b']');
            i += 2 + close + 1;
            continue;
        }
        out.push(spans[i]);
        i += 1;
    }
    out
}

/// Each sentence of the ADR's prose that cites an ADR other than `own` and holds the word
/// `proposed` or `accepted` outside the identifiers, by its line and the first other ADR it cites.
fn sentences_naming_status(text: &[u8], own: &str, categories: &[String]) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (start, run) in prose_runs(text) {
        for (offset, sentence) in sentences(&run) {
            let s = stripped(sentence);
            let references = adr::named_references(&s, categories);
            let Some(other) = references
                .iter()
                .map(|r| show(r))
                .find(|reference| reference != own)
            else {
                continue;
            };
            // The words of the sentence with each identifier put as a blank, in lower case.
            let mut words = Vec::new();
            let mut at = 0;
            for reference in &references {
                let begin = reference.as_ptr() as usize - s.as_ptr() as usize;
                words.extend_from_slice(&s[at..begin]);
                words.push(b' ');
                at = begin + reference.len();
            }
            words.extend_from_slice(&s[at..]);
            words.make_ascii_lowercase();
            if [&b"proposed"[..], b"accepted"]
                .iter()
                .any(|w| holds_word(&words, w))
            {
                found.push((start + offset, other));
            }
        }
    }
    found
}

/// Whether the word stands in the text with no ASCII letter beside it.
fn holds_word(text: &[u8], word: &[u8]) -> bool {
    (0..=text.len().saturating_sub(word.len())).any(|i| {
        text[i..].starts_with(word)
            && (i == 0 || !text[i - 1].is_ascii_lowercase())
            && text
                .get(i + word.len())
                .is_none_or(|b| !b.is_ascii_lowercase())
    })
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
    fn an_identifier_no_file_matches_fails_once_a_line() {
        use crate::testing::cat_id;
        let (a, b) = (cat_id("SEC", "gone-rule"), cat_id("SEC", "other-rule"));
        let mut inputs = Inputs::default();
        let text = format!("See [{a}]({a}.md) and {b}.\nSee {a}.\n");
        inputs
            .text_files
            .insert("README.md".to_owned(), text.into_bytes());
        let lines: Vec<Option<usize>> = check(&inputs).into_iter().map(|f| f.line).collect();
        assert_eq!(lines, [Some(1), Some(1), Some(2)]);
    }

    #[test]
    fn a_citation_of_an_inactive_adr_outside_the_record_names_its_successor() {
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
        let run = || -> Vec<String> {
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
        let superseded = |file: &str, n: usize, more: &str| {
            format!(
                "{file}:{n}: cites '{old}', which is superseded by {new} — cite the successor on \
                 this line{more} (NUC-adrs-are-named-by-category §6) [inactive]"
            )
        };
        assert_eq!(
            run(),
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

    /// The sentences the bash `status_words` of v0.14.4 names in an ADR, by its line and the
    /// first other ADR it cites, as the bash printed them for the same text: the header above the
    /// first `## ` is skipped; a heading, a table row, a blank line, a line of `\r` alone, and
    /// fenced code end a run; a list item starts one; a sentence ends after `.`, `!`, or `?` and
    /// any closing `)`, `"`, or `'`; a code span and a link target are not read, an unclosed one
    /// is; the own identifier and a word that holds `accepted` inside it do not count.
    #[test]
    fn a_status_word_in_a_sentence_citing_another_adr_is_named_as_the_bash_names_it() {
        let text = "# SEC:own-rule: x\n\nThis header line cites OPS:a-rule, which is accepted.\n\n\
                    ## Context\n\nOPS:b-rule is accepted! Fine here. OPS:c-rule (is \"proposed\".)\n\
                    Next sentence.\n# heading cites OPS:d-rule proposed\n\
                    | table OPS:e-rule accepted |\nRun of OPS:f-rule\n12. a list item proposed\n\
                    and `OPS:g-rule accepted` is code. See [x](OPS:h-rule.md) accepted?\n\
                    An unclosed `OPS:i-rule accepted.\nLink ](OPS:j-rule accepted.\r\n\r\n\
                    OPS:k-rule\r\nis accepted.\r\nSEC:own-rule is accepted. unaccepted OPS:l-rule.\n\
                    ```\nOPS:m-rule accepted.\n```\nOPS:n-rule-accepted proposed.\n"
            .replace("OPS:", "OPS-")
            .replace("SEC:", "SEC-");
        let categories: Vec<String> = ["NUC", "SEC", "OPS", "API"].map(String::from).to_vec();
        let found = sentences_naming_status(
            text.as_bytes(),
            &crate::testing::cat_id("SEC", "own-rule"),
            &categories,
        );
        let want: Vec<(usize, String)> = [
            (7, "b-rule"),
            (7, "c-rule"),
            (14, "i-rule"),
            (15, "j-rule"),
            (17, "k-rule"),
            (23, "n-rule-accepted"),
        ]
        .into_iter()
        .map(|(line, slug)| (line, crate::testing::cat_id("OPS", slug)))
        .collect();
        assert_eq!(found, want);
    }

    /// A proposed ADR fails a sentence that cites another ADR and holds its status.
    #[test]
    fn a_status_word_fails() {
        use crate::testing::cat_id;
        let (own, other) = (cat_id("SEC", "own-rule"), cat_id("SEC", "other-rule"));
        let mut inputs = Inputs::default();
        for (id, status, body) in [
            (
                &own,
                "🟡 proposed",
                format!("## Context\n\nIt follows {other}, which is accepted.\n"),
            ),
            (&other, "🟢 accepted", String::new()),
        ] {
            let text = format!("# {id}: x\n\n- **Status:** {status}\n\n{body}");
            inputs
                .adr
                .insert(format!("{id}.md"), text.clone().into_bytes());
            inputs
                .text_files
                .insert(format!("docs/adr/{id}.md"), text.into_bytes());
        }
        let found = check(&inputs)
            .into_iter()
            .map(|f| (f.reason, f.file, f.line))
            .collect::<Vec<_>>();
        assert_eq!(found, [("status", format!("docs/adr/{own}.md"), Some(7))]);
    }
}
