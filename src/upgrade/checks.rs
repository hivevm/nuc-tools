//! The declared checks of `nuc.toml` that name a file the take-up deletes
//! (API-upgrade-drops-unchanged-template-tables): a check whose program the release deletes is
//! dropped whole; one an interpreter runs on a deleted file is left to the hand; any other loses
//! each deleted argument; and a table this reading cannot edit so is left to the hand. The text is
//! read by its lines, as `config` reads it: a `[[check]]` table runs to the next header, its
//! strings are plain, without escapes, and a `#` outside a string opens a comment.

use std::collections::BTreeSet;

use crate::finding::Finding;

use super::{BOTH, CHECK, Change, FILE, Plan, UNLINTED};

/// The file the checks stand in.
pub const TOML: &str = "nuc.toml";

/// The programs that run the file after them, compared by their basename.
pub const INTERPRETERS: [&str; 9] = [
    "bash", "sh", "dash", "zsh", "python", "python3", "node", "perl", "ruby",
];

/// The checks as the take-up leaves them: the new text, the judgments on the tables it dropped or
/// cannot edit, the label of each table it would edit or drop, and the label of each table it
/// would edit, drop, or list, in the file's order.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Checks {
    pub text: String,
    pub judgments: Vec<Finding>,
    pub edited: Vec<String>,
    pub touched: Vec<String>,
}

/// A string of an array: the line it stands on, its byte range there, quotes included, and its
/// value.
#[derive(Debug, Clone)]
struct Item {
    line: usize,
    start: usize,
    end: usize,
    value: String,
}

/// An array of strings over one line or more: its items, and whether a line of it carries a
/// comment; none where it is no array of plain strings in the form `config` reads.
struct Array {
    items: Vec<Item>,
    commented: BTreeSet<usize>,
}

/// The line without a comment that starts outside a string, as `config` strips it.
fn code(line: &str) -> &str {
    let mut in_string = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..i],
            _ => {}
        }
    }
    line
}

/// The key of a line `key = value`, and the offset of its value.
fn key(line: &str) -> Option<(&str, usize)> {
    let code = code(line);
    let at = code.find('=')?;
    let value = at + 1 + (code[at + 1..].len() - code[at + 1..].trim_start().len());
    Some((code[..at].trim(), value))
}

/// The array that opens at `value` of line `first`, read across the lines after it up to its `]`.
fn array(lines: &[&str], first: usize, value: usize) -> Option<(Array, usize)> {
    let mut items = Vec::new();
    let mut commented = BTreeSet::new();
    let mut opened = false;
    let mut at = first;
    loop {
        let line = *lines.get(at)?;
        let code = code(line);
        if code.len() < line.len() {
            commented.insert(at);
        }
        let mut i = if at == first { value } else { 0 };
        let bytes = code.as_bytes();
        while i < bytes.len() {
            match bytes[i] {
                b'[' if !opened => opened = true,
                b']' if opened => {
                    return code[i + 1..]
                        .trim()
                        .is_empty()
                        .then_some((Array { items, commented }, at));
                }
                b'"' if opened => {
                    let close = code[i + 1..].find('"')? + i + 1;
                    let value = &code[i + 1..close];
                    if value.contains('\\') {
                        return None;
                    }
                    items.push(Item {
                        line: at,
                        start: i,
                        end: close + 1,
                        value: value.to_owned(),
                    });
                    i = close;
                }
                b',' | b' ' | b'\t' | b'\r' if opened => {}
                _ => return None,
            }
            i += 1;
        }
        if !opened {
            return None;
        }
        at += 1;
    }
}

/// The basename of a program.
fn basename(word: &str) -> &str {
    word.rsplit(['/', '\\']).next().unwrap_or(word)
}

/// Whether the string names a path of `deleted`, byte for byte or after a leading `./`.
fn names(value: &str, deleted: &BTreeSet<&str>) -> bool {
    deleted.contains(value)
        || value
            .strip_prefix("./")
            .is_some_and(|v| deleted.contains(v))
}

/// A judgment of reason `check` on `nuc.toml`, at the line given.
fn judged(line: Option<usize>, message: String) -> Finding {
    Finding {
        rule: FILE.id,
        reason: CHECK,
        file: TOML.to_owned(),
        line,
        message,
    }
}

/// The table of `[[check]]` at line `start`, up to `end`: its label, its run, and its files.
struct Table {
    start: usize,
    end: usize,
    label: String,
    run: Option<Option<(Array, usize)>>,
    files: Option<Option<(Array, usize)>>,
    run_text: String,
}

/// Each `[[check]]` table of the lines.
fn tables(lines: &[&str]) -> Vec<Table> {
    let starts: Vec<usize> = (0..lines.len())
        .filter(|&n| code(lines[n]).trim() == "[[check]]")
        .collect();
    starts
        .iter()
        .map(|&start| {
            let end = (start + 1..lines.len())
                .find(|&n| code(lines[n]).trim().starts_with('['))
                .unwrap_or(lines.len());
            let mut table = Table {
                start,
                end,
                label: String::new(),
                run: None,
                files: None,
                run_text: String::new(),
            };
            for n in start + 1..end {
                let Some((name, value)) = key(lines[n]) else {
                    continue;
                };
                match name {
                    "label" => {
                        let text = code(lines[n])[value..].trim();
                        table.label = text.trim_matches('"').to_owned();
                    }
                    "run" if table.run.is_none() => {
                        let read = array(lines, n, value);
                        let last = read.as_ref().map_or(n, |(_, last)| *last);
                        table.run_text = lines[n..=last.min(end - 1)].join("\n");
                        table.run = Some(read);
                    }
                    "files" if table.files.is_none() => table.files = Some(array(lines, n, value)),
                    _ => {}
                }
            }
            table
        })
        .collect()
}

/// The declared checks of `text` as the take-up leaves them, `deleted` the paths it deletes
/// (API-upgrade-drops-unchanged-template-tables).
pub fn drop_deleted(text: &str, deleted: &BTreeSet<&str>) -> Checks {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out: Vec<Option<String>> = lines.iter().map(|line| Some((*line).to_owned())).collect();
    let mut checks = Checks::default();
    for table in tables(&lines) {
        let before = (checks.edited.len(), checks.judgments.len());
        decide(&lines, &table, deleted, &mut out, &mut checks);
        if before != (checks.edited.len(), checks.judgments.len()) {
            checks.touched.push(table.label.clone());
        }
    }
    checks.text = out.into_iter().flatten().collect::<Vec<_>>().join("\n");
    checks
}

/// The index of the program among the strings of the run: the first, or where it is `env`, the
/// first after it that neither starts with `-` nor holds `=`.
fn program(run: &Array) -> Option<usize> {
    match run.items.first() {
        Some(first) if basename(&first.value) == "env" => run
            .items
            .iter()
            .skip(1)
            .position(|i| !i.value.starts_with('-') && !i.value.contains('='))
            .map(|p| p + 1),
        Some(_) => Some(0),
        None => None,
    }
}

/// The lines a dropped table spans: from the comment lines right above its `[[check]]` line
/// through the line that ends its last value, `last` the line that ends its run.
fn span(lines: &[&str], table: &Table, last: usize) -> std::ops::RangeInclusive<usize> {
    let above = (0..table.start)
        .rev()
        .take_while(|&n| lines[n].trim_start().starts_with('#'))
        .last()
        .unwrap_or(table.start);
    let through = (table.start..table.end)
        .rev()
        .find(|&n| !code(lines[n]).trim().is_empty())
        .unwrap_or(table.start)
        .max(last);
    above..=through
}

/// The one table as the take-up leaves it: dropped, edited, or judged, into `out` and `checks`.
fn decide(
    lines: &[&str],
    table: &Table,
    deleted: &BTreeSet<&str>,
    out: &mut [Option<String>],
    checks: &mut Checks,
) {
    let at = Some(table.start + 1);
    let label = &table.label;
    let files_deleted: Vec<&str> = match &table.files {
        Some(Some((files, _))) => files
            .items
            .iter()
            .filter(|item| names(&item.value, deleted))
            .map(|item| item.value.as_str())
            .collect(),
        _ => Vec::new(),
    };
    let Some(Some((run, last))) = &table.run else {
        // A run of no form this reading takes, which names a deleted path in quotes.
        let quoted: Vec<&str> = deleted
            .iter()
            .filter(|path| table.run_text.contains(&format!("\"{path}\"")))
            .copied()
            .collect();
        if !quoted.is_empty() {
            checks.judgments.push(judged(
                at,
                format!(
                    "the check '{label}' names {}, which the release deletes, in a run nuc \
                     upgrade cannot edit; edit or drop the table by hand",
                    quoted.join(", ")
                ),
            ));
        }
        return;
    };
    let gone: Vec<&Item> = run
        .items
        .iter()
        .filter(|i| names(&i.value, deleted))
        .collect();
    if gone.is_empty() && files_deleted.is_empty() {
        return;
    }
    let mut named: Vec<&str> = gone.iter().map(|i| i.value.as_str()).collect();
    let command_at = program(run);
    let command = command_at.map(|p| &run.items[p]);
    if let Some(command) = command.filter(|p| names(&p.value, deleted)) {
        for slot in &mut out[span(lines, table, *last)] {
            *slot = None;
        }
        checks.edited.push(label.clone());
        checks.judgments.push(judged(
            None,
            format!(
                "the check '{label}' runs {}, which the release deletes; nuc upgrade dropped its \
                 table",
                command.value
            ),
        ));
        return;
    }
    let after = command_at.map_or(0, |p| p + 1);
    if command.is_some_and(|p| INTERPRETERS.contains(&basename(&p.value)))
        && run.items[after..].iter().any(|i| names(&i.value, deleted))
    {
        checks.judgments.push(judged(
            at,
            format!(
                "the check '{label}' runs {} on {}, which the release deletes; nuc upgrade cannot \
                 tell the script from its arguments, so edit or drop the table by hand",
                command.map_or("", |p| p.value.as_str()),
                named.join(", ")
            ),
        ));
        return;
    }
    if !files_deleted.is_empty() || gone.iter().any(|i| run.commented.contains(&i.line)) {
        named.extend(files_deleted);
        checks.judgments.push(judged(
            at,
            format!(
                "the check '{label}' names {}, which the release deletes, where nuc upgrade cannot \
                 edit it; edit the table by hand",
                named.join(", ")
            ),
        ));
        return;
    }
    drop_items(out, run, &gone);
    checks.edited.push(label.clone());
}

/// The `nuc.toml` the plan leaves, `text`, with the checks that name a file the plan deletes edited
/// (API-upgrade-drops-unchanged-template-tables): the bytes to write where they change, and the
/// judgments of reason `check` added to the plan. Where `nuc.toml` carries a judgment of reason
/// `both` on its rest, without a line, nothing of it is edited, and that judgment's message names
/// each check this would edit, drop, or list; a judgment of another reason on it does not stop the
/// edit (API-upgrade-drops-unchanged-template-tables).
///
/// Where `readable`, the reading of `config`, reads the text and not the edited one, nothing is
/// edited, and one judgment on `nuc.toml` names the checks to edit by hand.
pub fn declared(
    plan: &mut Plan,
    text: Option<&[u8]>,
    readable: impl Fn(&str) -> bool,
) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(text?).ok()?;
    let deleted: BTreeSet<&str> = plan
        .changes
        .iter()
        .filter(|(_, change)| **change == Change::Delete)
        .map(|(path, _)| path.as_str())
        .collect();
    if deleted.is_empty() {
        return None;
    }
    let checks = drop_deleted(text, &deleted);
    let earlier = |judgment: &Finding| {
        judgment.rule == FILE.id
            && judgment.file == TOML
            && judgment.reason == BOTH
            && judgment.line.is_none()
    };
    if plan.judgments.iter().any(earlier) {
        if !checks.touched.is_empty() {
            let named: Vec<String> = checks.touched.iter().map(|l| format!("'{l}'")).collect();
            let sentence = format!(
                "; the release deletes files its checks name, which nuc upgrade left as they \
                 are: {}",
                named.join(", ")
            );
            for judgment in plan.judgments.iter_mut().filter(|j| earlier(j)) {
                judgment.message.push_str(&sentence);
            }
        }
        return None;
    }
    plan.judgments.extend(checks.judgments);
    if checks.text == text {
        return None;
    }
    if readable(text) && !readable(&checks.text) {
        let named: Vec<String> = checks.edited.iter().map(|l| format!("'{l}'")).collect();
        plan.judgments.push(judged(
            None,
            format!(
                "the release deletes files the checks {} name, and nuc upgrade cannot edit them \
                 so that nuc reads the file; edit them by hand",
                named.join(", ")
            ),
        ));
        return None;
    }
    Some(checks.text.into_bytes())
}

/// Each of the `kept` files that a table of `have`, the project's `nuc.toml`, names in its `run`,
/// and no table of `left`, the one the plan leaves: a judgment `unlinted` that names the labels of
/// those tables (API-upgrade-names-what-it-leaves). A file already judged under `upgrade/file`
/// carries that reason alone, as `sourced` comes first. A table names a file where a string of its
/// run equals the path, byte for byte or after a leading `./`.
pub fn unlinted(plan: &mut Plan, kept: &BTreeSet<String>, have: &str, left: &str) {
    let (have, left) = (
        have.split('\n').collect::<Vec<_>>(),
        left.split('\n').collect::<Vec<_>>(),
    );
    let (have, left) = (tables(&have), tables(&left));
    let linted = |file: &str, tables: &[Table]| -> Vec<String> {
        let one = BTreeSet::from([file]);
        tables
            .iter()
            .filter(|table| match &table.run {
                Some(Some((run, _))) => run.items.iter().any(|i| names(&i.value, &one)),
                _ => false,
            })
            .map(|table| table.label.clone())
            .collect()
    };
    for file in kept {
        let judged = plan
            .judgments
            .iter()
            .any(|j| j.rule == FILE.id && j.file == *file);
        let labels: Vec<String> = linted(file, &have)
            .into_iter()
            .map(|label| format!("'{label}'"))
            .collect();
        if judged || labels.is_empty() || !linted(file, &left).is_empty() {
            continue;
        }
        plan.judgments.push(Finding {
            rule: FILE.id,
            reason: UNLINTED,
            file: file.clone(),
            line: None,
            message: format!(
                "kept for an own script that sources it, and only the checks {} of nuc.toml \
                 named it, which the take-up leaves out; lint it in a check of the project's own, \
                 or leave it unlinted",
                labels.join(", ")
            ),
        });
    }
}

/// Each item of `gone` dropped from the lines of `out` with its comma: the comma before it where
/// an item stands before it on its line, else the comma after it, else the comma after the item
/// before it on an earlier line. Cuts that overlap are joined. A line left with nothing but blanks
/// goes.
fn drop_items(out: &mut [Option<String>], run: &Array, gone: &[&Item]) {
    let mut cuts: Vec<(usize, usize, usize)> = Vec::new();
    for item in gone {
        let line = out[item.line].as_deref().unwrap_or("");
        let index = run
            .items
            .iter()
            .position(|i| i.line == item.line && i.start == item.start);
        let before = index.and_then(|n| n.checked_sub(1)).map(|n| &run.items[n]);
        if let Some(prev) = before.filter(|prev| prev.line == item.line) {
            cuts.push((item.line, prev.end, item.end));
            continue;
        }
        let after = line[item.end..].trim_start_matches([' ', '\t']);
        if let Some(tail) = after.strip_prefix(',') {
            let end = line.len() - tail.trim_start_matches([' ', '\t']).len();
            cuts.push((item.line, item.start, end));
            continue;
        }
        if let Some(prev) = before {
            let prev_line = out[prev.line].as_deref().unwrap_or("");
            if let Some(comma) = prev_line[prev.end..].find(',') {
                cuts.push((prev.line, prev.end + comma, prev.end + comma + 1));
            }
        }
        cuts.push((item.line, item.start, item.end));
    }
    // Joined where they overlap, then cut from the last back, so that the offsets before stand.
    cuts.sort_unstable();
    let mut joined: Vec<(usize, usize, usize)> = Vec::new();
    for cut in cuts {
        match joined.last_mut() {
            Some(last) if last.0 == cut.0 && cut.1 <= last.2 => last.2 = last.2.max(cut.2),
            _ => joined.push(cut),
        }
    }
    for (line, start, end) in joined.into_iter().rev() {
        if let Some(text) = out[line].as_mut() {
            text.replace_range(start..end, "");
        }
    }
    for item in gone {
        if out[item.line]
            .as_deref()
            .is_some_and(|l| l.trim().is_empty())
        {
            out[item.line] = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deleted<'a>(paths: &[&'a str]) -> BTreeSet<&'a str> {
        paths.iter().copied().collect()
    }

    const HEAD: &str = "minimum = \"0.16.0\"\nrules = []\n";

    /// A kept file that only a table the plan leaves out named is `unlinted`, by each label; one a
    /// table the plan leaves names is not, nor is one judged already, nor one no table named.
    /// Verifies: API-upgrade-names-what-it-leaves
    #[test]
    fn a_kept_file_whose_only_tables_the_plan_leaves_out_is_unlinted() {
        let table =
            |label: &str, run: &str| format!("\n[[check]]\nlabel = \"{label}\"\nrun = [{run}]\n");
        let have = format!(
            "{HEAD}{}{}{}",
            table("ShellCheck", "\"shellcheck\", \"lib/a.sh\", \"./lib/b.sh\""),
            table("Lint", "\"shellcheck\", \"lib/a.sh\""),
            table(
                "Own",
                "\"shellcheck\", \"lib/b.sh\", \"lib/c.sh\", \"lib/d.sh\""
            ),
        );
        // A run of no form this reading takes names no file.
        let have = format!("{have}\n[[check]]\nlabel = \"Odd\"\nrun = \"shellcheck lib/e.sh\"\n");
        let left = format!("{HEAD}{}", table("Own", "\"shellcheck\", \"lib/b.sh\""));
        let kept: BTreeSet<String> = ["lib/a.sh", "lib/b.sh", "lib/c.sh", "lib/e.sh", "lib/d.sh"]
            .map(str::to_owned)
            .into();
        let mut plan = Plan::default();
        plan.judgments.push(Finding {
            rule: FILE.id,
            reason: super::super::SOURCED,
            file: "lib/d.sh".to_owned(),
            line: Some(2),
            message: String::new(),
        });
        unlinted(&mut plan, &kept, &have, &left);
        let judged: Vec<(&str, &str, Option<usize>)> = plan.judgments[1..]
            .iter()
            .map(|j| (j.file.as_str(), j.reason, j.line))
            .collect();
        assert_eq!(
            judged,
            [("lib/a.sh", UNLINTED, None), ("lib/c.sh", UNLINTED, None)]
        );
        assert!(plan.judgments[1].message.contains("'ShellCheck', 'Lint'"));
        assert!(plan.judgments[2].message.contains("'Own'"));
    }

    /// Verifies: API-upgrade-drops-unchanged-template-tables
    #[test]
    fn a_deleted_argument_is_dropped_with_its_comma() {
        let text = format!(
            "{HEAD}\n[[check]]\nlabel = \"Lint\"\nrun = [\"shellcheck\", \"-x\", \"a.sh\", \"b.sh\"]\n"
        );
        let checks = drop_deleted(&text, &deleted(&["a.sh"]));
        assert!(
            checks
                .text
                .contains("run = [\"shellcheck\", \"-x\", \"b.sh\"]"),
            "{}",
            checks.text
        );
        assert!(checks.judgments.is_empty());
        assert_eq!(checks.edited, ["Lint"]);
        let checks = drop_deleted(&text, &deleted(&["b.sh"]));
        assert!(
            checks
                .text
                .contains("run = [\"shellcheck\", \"-x\", \"a.sh\"]"),
            "{}",
            checks.text
        );
        let checks = drop_deleted(&text, &deleted(&["a.sh", "b.sh"]));
        assert!(
            checks.text.contains("run = [\"shellcheck\", \"-x\"]"),
            "{}",
            checks.text
        );
        // Over lines, the last of them dropped with the comma before it.
        let text = format!(
            "{HEAD}\n[[check]]\nlabel = \"Lint\"\nrun = [\n  \"shellcheck\",\n  \"./a.sh\",\n  \"b.sh\"\n]\n"
        );
        let checks = drop_deleted(&text, &deleted(&["a.sh"]));
        assert!(
            checks
                .text
                .contains("run = [\n  \"shellcheck\",\n  \"b.sh\"\n]"),
            "{}",
            checks.text
        );
        let checks = drop_deleted(&text, &deleted(&["b.sh"]));
        assert!(
            checks
                .text
                .contains("run = [\n  \"shellcheck\",\n  \"./a.sh\"\n]"),
            "{}",
            checks.text
        );
    }

    /// Verifies: API-upgrade-drops-unchanged-template-tables
    #[test]
    fn an_interpreter_on_a_deleted_file_is_left_to_the_hand() {
        for run in [
            "[\"bash\", \"x.sh\", \"docs/a.md\"]",
            "[\"env\", \"-i\", \"A=1\", \"/usr/bin/bash\", \"x.sh\"]",
        ] {
            let text = format!("{HEAD}\n[[check]]\nlabel = \"X\"\nrun = {run}\n");
            let checks = drop_deleted(&text, &deleted(&["x.sh"]));
            assert_eq!(checks.text, text, "{run}");
            assert_eq!(checks.judgments.len(), 1, "{run}");
            let judgment = &checks.judgments[0];
            assert_eq!((judgment.reason, judgment.line), (CHECK, Some(4)));
            assert!(judgment.message.contains("x.sh"), "{}", judgment.message);
            assert!(checks.edited.is_empty());
        }
    }

    /// Verifies: API-upgrade-drops-unchanged-template-tables
    #[test]
    fn a_deleted_program_drops_its_table_with_its_comments() {
        let text = format!(
            "{HEAD}\n# Keep.\n[[check]]\nlabel = \"Kept\"\nrun = [\"make\"]\n\n# The old check.\n[[check]]\nlabel = \"Old\"\nrun = [\"scripts/old.sh\"]\nfiles = [\"*.md\"]\n\n[[check]]\nlabel = \"Last\"\nrun = [\"make\", \"x\"]\n"
        );
        let checks = drop_deleted(&text, &deleted(&["scripts/old.sh"]));
        assert_eq!(
            checks.text,
            format!(
                "{HEAD}\n# Keep.\n[[check]]\nlabel = \"Kept\"\nrun = [\"make\"]\n\n\n[[check]]\nlabel = \"Last\"\nrun = [\"make\", \"x\"]\n"
            )
        );
        assert_eq!(checks.judgments.len(), 1);
        assert_eq!(checks.judgments[0].line, None);
        assert!(checks.judgments[0].message.contains("'Old'"));
    }

    /// Verifies: API-upgrade-drops-unchanged-template-tables
    #[test]
    fn a_table_it_cannot_edit_is_left_to_the_hand() {
        for (table, paths) in [
            ("run = [\"make\", \"a.sh\"] # why\n", &["a.sh"][..]),
            ("run = [\"make\"]\nfiles = [\"a.sh\"]\n", &["a.sh"]),
            ("run = \"a.sh\"\n", &["a.sh"]),
            ("run = [\"make\", \"a\\\\b\", \"a.sh\"]\n", &["a.sh"]),
        ] {
            let text = format!("{HEAD}\n[[check]]\nlabel = \"X\"\n{table}");
            let checks = drop_deleted(&text, &deleted(paths));
            assert_eq!(checks.text, text, "{table}");
            assert_eq!(checks.judgments.len(), 1, "{table}");
            assert_eq!(checks.judgments[0].line, Some(4), "{table}");
        }
        // Nothing deleted, nothing changed.
        let text = format!("{HEAD}\n[[check]]\nlabel = \"X\"\nrun = [\"make\"]\n");
        assert_eq!(drop_deleted(&text, &deleted(&["y"])).text, text);
    }

    /// Verifies: API-upgrade-drops-unchanged-template-tables
    #[test]
    fn a_toml_judged_for_an_earlier_reason_is_left_and_names_the_checks() {
        let text =
            format!("{HEAD}\n[[check]]\nlabel = \"Lint\"\nrun = [\"shellcheck\", \"a.sh\"]\n");
        let mut plan = Plan::default();
        plan.changes.insert("a.sh".to_owned(), Change::Delete);
        assert_eq!(
            declared(&mut plan, Some(text.as_bytes()), |_| true).as_deref(),
            Some(
                format!("{HEAD}\n[[check]]\nlabel = \"Lint\"\nrun = [\"shellcheck\"]\n").as_bytes()
            )
        );
        plan.judgments.push(Finding {
            rule: FILE.id,
            reason: super::super::BOTH,
            file: TOML.to_owned(),
            line: None,
            message: "both".to_owned(),
        });
        assert_eq!(declared(&mut plan, Some(text.as_bytes()), |_| true), None);
        assert_eq!(plan.judgments.len(), 1);
        assert!(
            plan.judgments[0].message.ends_with(": 'Lint'"),
            "{}",
            plan.judgments[0].message
        );
    }

    /// Verifies: API-upgrade-drops-unchanged-template-tables
    #[test]
    fn an_edit_nuc_would_not_read_is_left_to_the_hand() {
        let text = "minimum = \"0.16.0\"\nrules = []\n\n[[check]]\nlabel = \"Lint\"\n\
                    run = [\"shellcheck\"\n  , \"a.sh\"\n  , \"b.sh\"\n]\n";
        let readable =
            |text: &str| crate::config::read(text, crate::config::Version(0, 16, 1)).is_ok();
        assert!(readable(text));
        let mut plan = Plan::default();
        plan.changes.insert("a.sh".to_owned(), Change::Delete);
        assert_eq!(declared(&mut plan, Some(text.as_bytes()), readable), None);
        assert_eq!(plan.judgments.len(), 1);
        assert_eq!(
            (plan.judgments[0].reason, plan.judgments[0].line),
            (CHECK, None)
        );
        assert!(
            plan.judgments[0].message.contains("'Lint'"),
            "{}",
            plan.judgments[0].message
        );
    }

    /// Verifies: API-upgrade-drops-unchanged-template-tables
    #[test]
    fn only_a_both_on_the_rest_leaves_the_checks_unedited_and_names_each_it_would_touch() {
        let text = format!(
            "{HEAD}\n[[check]]\nlabel = \"Lint\"\nrun = [\"shellcheck\", \"a.sh\"]\n\
             \n[[check]]\nlabel = \"Bash\"\nrun = [\"bash\", \"a.sh\"]\n"
        );
        let edited = format!(
            "{HEAD}\n[[check]]\nlabel = \"Lint\"\nrun = [\"shellcheck\"]\n\
             \n[[check]]\nlabel = \"Bash\"\nrun = [\"bash\", \"a.sh\"]\n"
        );
        let judged = |reason: &'static str, line: Option<usize>| {
            let mut plan = Plan::default();
            plan.changes.insert("a.sh".to_owned(), Change::Delete);
            plan.judgments.push(Finding {
                rule: FILE.id,
                reason,
                file: TOML.to_owned(),
                line,
                message: "judged".to_owned(),
            });
            plan
        };
        for (reason, line) in [
            (super::super::BOTH, Some(1)),
            (super::super::KEPT, None),
            (super::super::SETUP, None),
        ] {
            let mut plan = judged(reason, line);
            assert_eq!(
                declared(&mut plan, Some(text.as_bytes()), |_| true).as_deref(),
                Some(edited.as_bytes()),
                "{reason}"
            );
            assert_eq!(plan.judgments.len(), 2, "{reason}: {:?}", plan.judgments);
        }
        let mut plan = judged(super::super::BOTH, None);
        assert_eq!(declared(&mut plan, Some(text.as_bytes()), |_| true), None);
        assert_eq!(plan.judgments.len(), 1);
        let message = &plan.judgments[0].message;
        assert!(message.ends_with(": 'Lint', 'Bash'"), "{message}");
    }
}
