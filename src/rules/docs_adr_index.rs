//! Check 1 of the template's `scripts/check-docs.sh`: every ADR is listed once
//! in the index `docs/adr/README.md`, every row names a file that exists, the status and the
//! *Applies to* the row shows are the file's, and a row sits in the table its status belongs to.

use std::collections::BTreeSet;

use super::{EARLIEST, Input, Inputs, Rule};
use crate::adr::{self, show};
use crate::bash;
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/adr-index";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &[
        "absent",
        "twice",
        "unlisted",
        "link",
        "above",
        "below",
        "missing",
        "nostatus",
        "status",
        "noapplies",
        "applies",
        "base",
    ],
    explain: "Every ADR in docs/adr/ is listed once in the index docs/adr/README.md, with the \
              status and the 'Applies to' its file states, and every row links a file that \
              exists. A superseded or rejected row sits below the 'Superseded and rejected' \
              heading, an accepted or proposed one above it. The index routes a reader from a \
              change to the ADRs that bind it, so a row that misstates what its ADR governs, or \
              stands in the wrong table, misroutes them. A row links '<CAT>-<slug>.md' of its own \
              identifier, and the index lists no ADR of the base.",
    decides: &["NUC-adrs-are-named-by-category §5"],
    reads: &[Input::Adr],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

const INDEX: &str = "docs/adr/README.md";

/// One row of the index: the file it links, its *Applies to* cell, its status emoji, its line.
struct Row {
    key: String,
    file: String,
    applies: Vec<u8>,
    status: Option<&'static str>,
    line: usize,
    archive: bool,
}

fn finding(reason: &'static str, file: &str, line: Option<usize>, message: String) -> Finding {
    Finding {
        rule: RULE_ID,
        reason,
        file: file.to_owned(),
        line,
        message,
    }
}

/// The file each row of the index links, as the shell resolves them for the rule.
pub fn targets(index: &[u8]) -> Vec<String> {
    rows(index).into_iter().map(|row| row.file).collect()
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    let Some(index) = inputs.adr.get("README.md") else {
        return vec![finding(
            "absent",
            INDEX,
            None,
            "ADR index not found: docs/adr/README.md".to_owned(),
        )];
    };
    let rows = rows(index);
    let mut found: Vec<Finding> = rows.iter().flat_map(row_findings).collect();
    let mut seen = BTreeSet::new();
    for row in &rows {
        if !seen.insert(row.file.as_str()) {
            found.push(finding("twice", INDEX, Some(row.line), format!(
                "ADR index: lists '{}' twice — keep the row that matches the file, delete the other",
                row.file
            )));
        }
    }
    // The files of the record, named by category, the base left out: a numbered file is no ADR
    // of the record, which docs/adr-identifiers reports.
    let names = adr::category_names(&inputs.adr)
        .into_iter()
        .filter(|name| !name.starts_with("NUC-"))
        .collect::<BTreeSet<_>>();
    for name in names {
        if !seen.contains(name) {
            found.push(finding(
                "unlisted",
                INDEX,
                None,
                format!("ADR index: file '{name}' exists but is not listed in the index"),
            ));
        }
    }
    for row in &rows {
        let target = inputs.adr_targets.get(&row.file).and_then(Option::as_deref);
        found.extend(file_findings(target, row));
    }
    found
}

/// The rows of the index, as the bash's row pattern finds them in the lines `read` reads.
fn rows(index: &[u8]) -> Vec<Row> {
    let mut archive = false;
    let mut rows = Vec::new();
    for (i, line) in bash::read_lines(index).into_iter().enumerate() {
        if is_archive_heading(line) {
            archive = true;
            continue;
        }
        let Some((key, target)) = row_link(line) else {
            continue;
        };
        let cells: Vec<&[u8]> = line.split(|&b| b == b'|').collect();
        let file = target.split(|&b| b == b'#').next().unwrap_or(target);
        rows.push(Row {
            key: show(key),
            file: show(file),
            applies: bash::trim(cells.get(3).copied().unwrap_or(b"")).to_vec(),
            status: adr::status_emoji(line).0,
            line: i + 1,
            archive,
        });
    }
    rows
}

/// Whether the line is the heading `#… Superseded and rejected`.
fn is_archive_heading(line: &[u8]) -> bool {
    let hashes = line.iter().take_while(|&&b| b == b'#').count();
    let rest = &line[hashes..];
    let spaces = rest.iter().take_while(|&&b| bash::is_space(b)).count();
    let words = &rest[spaces..];
    let end = words
        .iter()
        .rposition(|&b| !bash::is_space(b))
        .map_or(0, |i| i + 1);
    hashes > 0 && spaces > 0 && &words[..end] == b"Superseded and rejected"
}

/// The key and the link target of a row `| [<key>](<target>)`: the key letters, a hyphen, and more,
/// as `\[([A-Za-z]+-[^]]+)\]` reads it.
fn row_link(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let rest = line.strip_prefix(b"|")?;
    let rest = &rest[rest.iter().take_while(|&&b| bash::is_space(b)).count()..];
    let rest = rest.strip_prefix(b"[")?;
    let close = rest.iter().position(|&b| b == b']')?;
    let key = &rest[..close];
    let letters = key.iter().take_while(|b| b.is_ascii_alphabetic()).count();
    if !(letters > 0 && key.get(letters) == Some(&b'-') && key.len() > letters + 1) {
        return None;
    }
    let target = rest[close + 1..].strip_prefix(b"(")?;
    let end = target.iter().position(|&b| b == b')')?;
    (end > 0).then(|| (key, &target[..end]))
}

/// What the row itself gets wrong: a row of the base, a link to another file than `<id>.md`, and
/// the table it sits in.
fn row_findings(row: &Row) -> Vec<Finding> {
    let mut found = Vec::new();
    let line = Some(row.line);
    let key = &row.key;
    if key.starts_with("NUC-") {
        found.push(finding(
            "base",
            INDEX,
            line,
            format!(
                "ADR index: lists {key}, an ADR of the base — the index links the base in one \
                 line and lists no NUC- ADR (NUC-adrs-are-named-by-category §5)"
            ),
        ));
    }
    if row.file != format!("{key}.md") {
        found.push(finding(
            "link",
            INDEX,
            line,
            format!(
                "ADR index: row for {key} links to '{}', not to '{key}.md'",
                row.file
            ),
        ));
    }
    match row.status {
        Some(e @ ("⚪" | "🔴")) if !row.archive => found.push(finding("above", INDEX, line, format!(
            "ADR index: row for {key} is {e} but sits above the 'Superseded and rejected' heading — move it there, a session reads the first table as binding"
        ))),
        Some(e @ ("🟢" | "🟡")) if row.archive => found.push(finding("below", INDEX, line, format!(
            "ADR index: row for {key} is {e} but sits below the 'Superseded and rejected' heading — move it up, a binding decision there is never read"
        ))),
        _ => {}
    }
    found
}

/// What the row and the file it links disagree on: the file's existence, status, and *Applies
/// to*. A file with a NUL byte is binary to grep, which then prints no field.
fn file_findings(file: Option<&[u8]>, row: &Row) -> Vec<Finding> {
    let Some(text) = file else {
        return vec![finding(
            "missing",
            INDEX,
            Some(row.line),
            format!(
                "ADR index: lists '{}', but no such ADR file exists",
                row.file
            ),
        )];
    };
    let header = if text.contains(&0) {
        adr::Header::default()
    } else {
        adr::header(text, None)
    };
    let path = format!("docs/adr/{}", row.file);
    let mut found = Vec::new();
    match adr::status_emoji(header.field("Status").unwrap_or(b"")).0 {
        None => found.push(finding(
            "nostatus",
            &path,
            None,
            "no '**Status:**' line with a status emoji found".to_owned(),
        )),
        Some(e) if Some(e) != row.status => found.push(finding(
            "status",
            INDEX,
            Some(row.line),
            format!(
                "ADR index: status for '{}' is {} in the index but {e} in the file",
                row.file,
                row.status.unwrap_or("<none>")
            ),
        )),
        Some(_) => {}
    }
    let applies = bash::trim(adr::after_applies_label(
        header.field("Applies to").unwrap_or(b""),
    ));
    if applies.is_empty() {
        found.push(finding(
            "noapplies",
            &path,
            None,
            "no '**Applies to:**' line naming what the decision constrains".to_owned(),
        ));
    } else if applies != row.applies.as_slice() {
        let shown = if row.applies.is_empty() {
            "<none>".to_owned()
        } else {
            show(&row.applies)
        };
        found.push(finding(
            "applies",
            INDEX,
            Some(row.line),
            format!(
                "ADR index: 'Applies to' for '{}' is '{shown}' in the index but '{}' in the file",
                row.file,
                show(applies)
            ),
        ));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cat_id;

    const HEAD: &str = "| ADR | Title | Applies to | Status |\n|---|---|---|---|\n";

    /// The identifier of `a-rule` of the category SEC, and its file name.
    fn a() -> (String, String) {
        let id = cat_id("SEC", "a-rule");
        let file = format!("{id}.md");
        (id, file)
    }

    fn adr_file(status: &str, applies: &str) -> Vec<u8> {
        let (id, _) = a();
        format!("# {id}: T\n\n- **Status:** {status}\n- **Applies to:** {applies}\n\n## Context\n")
            .into_bytes()
    }

    /// The inputs of an index and the ADR files, each a target too, as the shell resolves them.
    fn dir(index: &[u8], files: &[(&str, Vec<u8>)]) -> Inputs {
        let mut inputs = Inputs::default();
        for (name, text) in files {
            inputs.adr.insert((*name).to_owned(), text.clone());
        }
        inputs.adr.insert("README.md".to_owned(), index.to_vec());
        for target in targets(index) {
            let text = files
                .iter()
                .find(|(n, _)| *n == target)
                .map(|(_, t)| t.clone());
            inputs.adr_targets.insert(target, text);
        }
        inputs
    }

    /// The index of one row of `a-rule` of the category SEC, its link target, Applies to, and
    /// status as given.
    fn row(target: &str, applies: &str, status: &str) -> String {
        let (id, _) = a();
        format!("{HEAD}| [{id}]({target}) | T | {applies} | {status} |\n")
    }

    fn messages(inputs: &Inputs) -> Vec<String> {
        check(inputs).into_iter().map(|f| f.message).collect()
    }

    /// The key of each finding, `<rule ID>:<reason>`.
    fn keys(inputs: &Inputs) -> Vec<String> {
        check(inputs)
            .into_iter()
            .map(|f| format!("{}:{}", f.rule, f.reason))
            .collect()
    }

    #[test]
    fn a_missing_index_fails() {
        assert_eq!(
            messages(&Inputs::default()),
            ["ADR index not found: docs/adr/README.md"]
        );
        assert_eq!(keys(&Inputs::default()), ["docs/adr-index:absent"]);
    }

    #[test]
    fn a_numbered_file_is_no_adr_the_index_lists() {
        let mut inputs = Inputs::default();
        let head = "| ADR | Title | Applies to | Status |\n|-----|-------|------------|--------|\n";
        inputs
            .adr
            .insert("README.md".to_owned(), head.as_bytes().to_vec());
        inputs
            .adr
            .insert("0001-old.md".to_owned(), b"# old\n".to_vec());
        assert_eq!(messages(&inputs), Vec::<String>::new());
    }

    #[test]
    fn the_status_and_the_applies_to_of_a_row_are_its_file_s() {
        let (_, file) = a();
        let files = [(file.as_str(), adr_file("🟢 accepted", "every commit"))];
        let index = row(&file, "every commit", "🟢 accepted");
        assert_eq!(
            messages(&dir(index.as_bytes(), &files)),
            Vec::<String>::new()
        );
        let index = row(&file, "other", "🟡 proposed");
        assert_eq!(
            messages(&dir(index.as_bytes(), &files)),
            [
                format!("ADR index: status for '{file}' is 🟡 in the index but 🟢 in the file"),
                format!(
                    "ADR index: 'Applies to' for '{file}' is 'other' in the index but 'every \
                     commit' in the file"
                ),
            ]
        );
        assert_eq!(
            keys(&dir(index.as_bytes(), &files)),
            ["docs/adr-index:status", "docs/adr-index:applies"]
        );
    }

    #[test]
    fn a_row_that_links_another_file_fails_at_the_index() {
        let (id, file) = a();
        let files = [(file.as_str(), adr_file("🟢 accepted", "every commit"))];
        let index = format!("{HEAD}| [{id}](other.md) | T | every commit | 🟢 accepted |\n");
        let keys = keys(&dir(index.as_bytes(), &files));
        assert!(keys.iter().any(|k| k == "docs/adr-index:link"), "{keys:?}");
    }

    #[test]
    fn a_file_without_status_or_applies_fails_at_the_file() {
        let (id, file) = a();
        let index = row(&file, "x", "🟢");
        let heading = format!("# {id}: T\n").into_bytes();
        let found: Vec<(String, String)> = check(&dir(index.as_bytes(), &[(&file, heading)]))
            .into_iter()
            .map(|f| (format!("{}:{}", f.rule, f.reason), f.file))
            .collect();
        let path = format!("docs/adr/{file}");
        assert_eq!(
            found,
            [
                ("docs/adr-index:nostatus".to_owned(), path.clone()),
                ("docs/adr-index:noapplies".to_owned(), path)
            ]
        );
    }

    #[test]
    fn the_cell_is_split_at_pipes_and_trimmed_and_a_link_anchor_is_dropped() {
        let (id, file) = a();
        let index =
            format!("{HEAD}|  [{id}]({file}#context) | T |  every commit\t | 🟢 accepted |\n");
        let files = [(file.as_str(), adr_file("🟢 accepted", "every commit"))];
        assert_eq!(
            messages(&dir(index.as_bytes(), &files)),
            Vec::<String>::new()
        );
    }

    #[test]
    fn an_unterminated_last_row_is_not_read_as_bash_s_read_drops_it() {
        let (_, file) = a();
        let index = row(&file, "every commit", "🟢 accepted");
        let index = index.strip_suffix('\n').expect("a row ends in a newline");
        let files = [(file.as_str(), adr_file("🟢 accepted", "every commit"))];
        assert_eq!(
            messages(&dir(index.as_bytes(), &files)),
            [format!(
                "ADR index: file '{file}' exists but is not listed in the index"
            )]
        );
    }

    #[test]
    fn a_target_with_a_nul_byte_is_binary_to_grep_and_names_no_field() {
        let (_, file) = a();
        let index = row(&file, "every commit", "🟢");
        let mut binary = adr_file("🟢 accepted", "every commit");
        binary.push(0);
        let reasons: Vec<&str> = check(&dir(index.as_bytes(), &[(&file, binary)]))
            .into_iter()
            .map(|f| f.reason)
            .collect();
        assert_eq!(reasons, ["nostatus", "noapplies"]);
    }
}
