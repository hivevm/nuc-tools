//! The rules and the plain-rules sensor held to the cases of the template's fixture tables.
//! Verifies: TEST-copied-tables-record-the-bash Q-2
//!
//! `tests/tables/` holds the tables of the template's checks `nuc` ports, and the table of its
//! sensor `plain-rules`, copied byte for byte from the newest release it ports, and
//! `tests/tables.blobs` the blob of each at that release's tag. For each case, this test builds
//! the tree its table's header and its steps describe through the real git CLI, as the template's
//! self-test of the check builds it, runs `nuc check`, or `nuc sense plain-rules` for the table of
//! that sensor, and compares the exit and the expected key and subjects as the header reads them.
//! Every case that does not agree stands in `tests/tables.cases`, pending on the ticket that ports
//! it, not ported (ARCH-rules-ported-or-declared), or decided by an ADR in force. A line of a table
//! that is no case, blank line, or comment stops the read and names the line.
//!
//! The trees of the record and the GitHub tables are built without the runner
//! `scripts/check-all.sh` their headers name, which `nuc` refuses on any tree
//! (API-floor-at-v0-16-0), and a step that removes it removes nothing; a case whose steps
//! write the runner stands in the list as decided by that ADR, and must still exit 2 with the key
//! `check/run:floor`.
//! Beside what the tables describe, a case's tree gets what `nuc` needs and the bash does not: a
//! `nuc.toml`, which `.git/info/exclude` keeps from git's list of files as the parity harness did,
//! and, in the tables whose tree has no README, one naming the release `unreleased`, staged where
//! the table stages its files; and, in the record table's tree, a stand-in `scripts/check-docs.sh`
//! that holds only the rule keys of the header of the copies' release, which the bash reads from
//! its own script and `docs/adr-refs` from the tree's. `nuc.toml` turns on the case's rule, or, for
//! a case of every check and in the tables that name no rule, every rule of the table's area `nuc`
//! knows; a rule `nuc` does not know is refused, and the case does not agree. The rules run as
//! `unreleased`, the newest release `nuc` knows, which is the release of the copies once the port
//! reaches it; until then, a case that release changed stands as pending. The scripts the steps of
//! `check-shell.txt` write are stand-ins with the kind's name, and the copy of the template's
//! `scripts/lib/` that table's tree holds is left out: `nuc` runs no script and reads no file below
//! `scripts/lib/` (ARCH-rules-ported-or-declared). In that table `nuc` runs the three rules of the
//! area it ports, `shell/mode`, `shell/sed-in-place`, and `shell/grep-q-pipefail`. The tree of
//! `check-devcontainer.txt` is written as its header describes it and staged nowhere, since the
//! bash's tree is not under git; a case that passes expects the key of the bash's line of a
//! passing check, which `nuc` does not print, and stands in the list as decided, where it must
//! still exit 0 without a finding of its area.
//! The tree of `check-hooks.txt` holds the five hooks as the shims of a release of nuc-tools the
//! table of `hooks/pin` carries, a blob list of that release pinning them with its `hook/` rules,
//! which are those of the template's list of the copies' release, and its `nuc.toml`,
//! staged nowhere; its `nuc.toml` and the placeholder `<rules>` name `hooks/pin` and `hooks/toml`
//! beside the `hook/` rules, since `nuc` runs only the rules the file names. Its passing cases
//! stand in the list as the Dev Container table's do, and a case whose `nuc.toml` `nuc` refuses
//! stands as decided by the ADR on those refusals.
//! The tree of `check-budget.txt` is written as its header describes it, with the stand-in README
//! and a `nuc.toml` that turns on `budget/list` and `budget/size`, but its list, the header's
//! `scripts/budget.txt`, lies at `docs/budget.txt`, where a tree without the runner holds it, and
//! the case's subjects name it there (API-check-lists-hold-every-gate). It is staged nowhere,
//! since the bash's tree is not under git; its passing cases stand in the list as the Dev
//! Container table's do.
//! The tree of `check-boundary.txt` is written as its header describes it, with the stand-in
//! README, which replaces the README a step writes, and a `nuc.toml` that turns on
//! `boundary/core`, and staged nowhere, since the bash's tree is not under git; its passing cases
//! stand in the list as the Dev Container table's do.
//! The tree of `check-github.txt`, the table of the GitHub adapter, whose lines open with their
//! rule as the record table's do, is written as its header describes it, with the stand-in README,
//! and staged, since the bash's tree is.
//! The tree of `plain-rules.txt` gets a `nuc.toml` that turns on no rule and no README, so that the
//! sensor reports as the newest release `nuc` knows; its step `takeup` copies the `NUC-` ADRs and
//! `AGENTS.md` of this repository, as the template's self-test copies its own. Every tree
//! starts on the branch `main`, which the bash of the traceability, the shell, and the Dev
//! Container tables leaves to git's default and no case reads. The trees hold
//! symbolic links, so the cases run on Unix; the pins and the list are held on every platform.

// The runner and its helpers serve the cases alone, which run on Unix only; elsewhere they stand
// unused, and the pins and the judgement still compile and run.
#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Output;

use support::{Fixture, stderr, stdout};

/// The copies, by file name under `tests/tables/`.
const TABLES: [(&str, &str); 9] = [
    (
        "check-docs-record.txt",
        include_str!("tables/check-docs-record.txt"),
    ),
    (
        "check-traceability.txt",
        include_str!("tables/check-traceability.txt"),
    ),
    ("check-shell.txt", include_str!("tables/check-shell.txt")),
    (
        "check-devcontainer.txt",
        include_str!("tables/check-devcontainer.txt"),
    ),
    ("plain-rules.txt", include_str!("tables/plain-rules.txt")),
    ("check-hooks.txt", include_str!("tables/check-hooks.txt")),
    ("check-budget.txt", include_str!("tables/check-budget.txt")),
    (
        "check-boundary.txt",
        include_str!("tables/check-boundary.txt"),
    ),
    ("check-github.txt", include_str!("tables/check-github.txt")),
];
const BLOBS: &str = include_str!("tables.blobs");
const CASES: &str = include_str!("tables.cases");

/// The lines of a list kept beside this test, comments and blank lines left out.
fn entries(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

#[test]
fn each_copy_is_the_blob_its_line_names() {
    let dir = support::sources::root().join("tests/tables");
    let mut listed = Vec::new();
    for line in entries(BLOBS) {
        let fields: Vec<&str> = line.split(' ').collect();
        let [release, blob, name] = fields[..] else {
            panic!("tests/tables.blobs: '{line}' is not '<release> <blob> <file>'");
        };
        // A host adapter's table is named by its path, its copy by the file's name.
        let name = match name.split('/').collect::<Vec<_>>()[..] {
            [file] | ["host", _, "fixtures", file] => file,
            _ => panic!(
                "tests/tables.blobs: '{name}' is no file of scripts/fixtures/ or of a host's"
            ),
        };
        assert!(
            release.starts_with('v') && blob.len() == 40,
            "tests/tables.blobs: '{line}'"
        );
        let output = support::git_in(&dir, &["hash-object", "--", name]);
        assert!(output.status.success(), "{name}: {}", stderr(&output));
        assert_eq!(
            stdout(&output).trim(),
            blob,
            "tests/tables/{name} is not the blob tests/tables.blobs names: copy it anew from the \
             template's tag {release}, never edit it"
        );
        listed.push(name.to_owned());
    }
    let mut copies: Vec<String> = fs::read_dir(&dir)
        .expect("tests/tables/ is read")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    copies.sort();
    listed.sort();
    assert_eq!(
        copies, listed,
        "a copy without its line, or a line without its copy"
    );
    let mut embedded: Vec<String> = TABLES.iter().map(|(name, _)| (*name).to_owned()).collect();
    embedded.sort();
    assert_eq!(
        embedded, listed,
        "this test reads another set of tables than the list names"
    );
}

/// Each copy under `tests/tables/`, and the copy of the last runner, is marked
/// `linguist-generated` by `.gitattributes`, so that `docs/adr-refs` leaves the identifiers of the
/// bash it records alone.
/// Verifies: TEST-copied-tables-record-the-bash
#[test]
fn each_copy_is_marked_linguist_generated() {
    let root = support::sources::root();
    let mut paths: Vec<String> = fs::read_dir(root.join("tests/tables"))
        .expect("tests/tables/ is read")
        .map(|entry| {
            let name = entry.expect("an entry").file_name();
            format!("tests/tables/{}", name.to_string_lossy())
        })
        .collect();
    paths.sort();
    paths.push(format!("tests/runners/{}", support::gate::LAST_RUNNER.0));
    let mut args = vec!["check-attr", "linguist-generated", "--"];
    args.extend(paths.iter().map(String::as_str));
    let output = support::git_in(root, &args);
    assert!(output.status.success(), "{}", stderr(&output));
    let marks = stdout(&output);
    let unmarked: Vec<&str> = marks
        .lines()
        .filter(|line| !line.ends_with(": linguist-generated: set"))
        .collect();
    assert!(
        unmarked.is_empty(),
        "mark each copy 'linguist-generated' in .gitattributes:\n{}",
        unmarked.join("\n")
    );
}

/// One case of a table: its rule, if the table names one, whether it passes, the expected field,
/// its name, and its steps, the table's notation of identifiers read.
#[derive(Debug, Clone)]
struct Case {
    table: &'static str,
    rule: Option<String>,
    pass: bool,
    field: String,
    name: String,
    steps: Vec<String>,
}

/// `table_hyphens` of the template: a colon after two to five capital letters, not preceded by a
/// letter, a digit, or '_', and before a letter or a digit, is a hyphen.
fn hyphens(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = bytes.to_vec();
    for (i, &b) in bytes.iter().enumerate() {
        if b != b':' || !bytes.get(i + 1).is_some_and(u8::is_ascii_alphanumeric) {
            continue;
        }
        let caps = bytes[..i]
            .iter()
            .rev()
            .take_while(|b| b.is_ascii_uppercase())
            .count();
        let start = i - caps;
        let free =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        if (2..=5).contains(&caps) && free {
            out[i] = b'-';
        }
    }
    String::from_utf8(out).expect("UTF-8 stays UTF-8")
}

/// What a line of a table is, as `table_row` of the template's self-test reads it: a case its
/// reader runs, a line it skips, or an error that names the line. A blank line, or one that starts
/// with '#' after any blanks, is a comment; the plain-rules table's glossary lines `= <name> |
/// <line>` are read elsewhere; any other line that is no case stops the run.
fn row(table: &str, number: usize, line: &str) -> Result<bool, String> {
    let fields = line.split_once(" | ").map(|(first, _)| first);
    let ruled = match table {
        "check-docs-record.txt" => Some("docs/"),
        "check-github.txt" => Some("github/"),
        _ => None,
    };
    let case = if let Some(area) = ruled {
        fields.is_some_and(|rule| {
            (rule == "all" && area == "docs/")
                || rule.strip_prefix(area).is_some_and(|name| {
                    !name.is_empty()
                        && name
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                })
        })
    } else {
        fields.is_some_and(|want| want == "pass" || want == "fail")
    };
    if case {
        return Ok(true);
    }
    let rest = line.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
    let glossary = table == "plain-rules.txt"
        && fields
            .and_then(|first| first.strip_prefix("= "))
            .is_some_and(|name| !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase()));
    if rest.is_empty() || rest.starts_with('#') || glossary {
        return Ok(false);
    }
    Err(format!(
        "fixture table tests/tables/{table}:{number}: a line that is no row, blank, or comment: {line}"
    ))
}

/// The cases of a table, read as the template's self-test reads them, or the first line that is
/// no case, blank line, or comment.
fn cases(table: &'static str, text: &str) -> Result<Vec<Case>, String> {
    let mut found = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let record = matches!(table, "check-docs-record.txt" | "check-github.txt");
        if !row(table, number + 1, line)? {
            continue;
        }
        // The plain-rules sensor's self-test reads every `NUC:` as `NUC-`, inside a word too; the
        // hooks table's self-test reads its lines as written.
        let line = match table {
            "plain-rules.txt" => line.replace("NUC:", "NUC-"),
            "check-hooks.txt" => line.to_owned(),
            _ => hyphens(line),
        };
        let mut fields = line.split(" | ");
        let rule = record.then(|| fields.next().expect("a rule").to_owned());
        let want = fields.next().expect("pass or fail");
        let field = fields.next().expect("a field").to_owned();
        let name = fields.next().expect("a name").to_owned();
        let tree = fields.collect::<Vec<_>>().join(" | ");
        let steps = if tree == "-" {
            Vec::new()
        } else {
            tree.split("; ")
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        };
        assert!(
            want == "pass" || want == "fail",
            "{table}: {name}: '{want}'"
        );
        assert!(
            want == "pass" || field != "-",
            "{table}: the failing case '{name}' names no key"
        );
        found.push(Case {
            table,
            rule,
            pass: want == "pass",
            field,
            name,
            steps,
        });
    }
    if found.is_empty() {
        return Err(format!("{table}: no case read"));
    }
    Ok(found)
}

/// `table_datum` of the template: whether the text holds the subject with neither an ASCII letter,
/// a digit, '-', nor '_' on either side; the text after the first such place, where the next
/// subject is looked for.
fn datum<'a>(text: &'a str, subject: &str) -> Option<&'a str> {
    let inner = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    let mut from = 0;
    while let Some(at) = text[from..].find(subject).map(|at| at + from) {
        let end = at + subject.len();
        let before = text[..at].bytes().last().is_some_and(inner);
        let after = text[end..].bytes().next().is_some_and(inner);
        if !before && !after {
            return Some(&text[end..]);
        }
        from = at + subject.chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// `table_holds` of the template: whether the output meets the field of a case.
fn holds(output: &str, field: &str) -> bool {
    if field == "-" {
        return true;
    }
    let negated = field.starts_with('!');
    let parts: Vec<&str> = field.trim_start_matches('!').split(" @ ").collect();
    let key = parts[0];
    let well_formed = key.split_once(':').is_some_and(|(rule, reason)| {
        rule.split_once('/').is_some_and(|(area, name)| {
            !area.is_empty()
                && area.bytes().all(|b| b.is_ascii_lowercase())
                && !name.is_empty()
                && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
        }) && !reason.is_empty()
            && reason.bytes().all(|b| b.is_ascii_lowercase())
    }) && parts[1..].iter().all(|s| {
        !s.is_empty()
            && ((s.starts_with('"')
                && s.ends_with('"')
                && s.len() > 2
                && !s[1..s.len() - 1].contains('"'))
                || (!s.contains(' ') && !s.contains('"')))
    });
    assert!(
        well_formed,
        "fixture table: '{field}' is no key and subjects"
    );
    let found = output.lines().any(|line| {
        let Some(mut rest) = line.strip_suffix(&format!("[{key}]")) else {
            return false;
        };
        parts[1..].iter().all(|subject| match datum(rest, subject) {
            Some(after) => {
                rest = after;
                true
            }
            None => false,
        })
    });
    found != negated
}

/// What one run of a case gave.
struct Run {
    output: Output,
    agrees: bool,
}

/// The status of an ADR as the tables write it.
fn status_of(status: &str) -> String {
    match status {
        "accepted" => "🟢 accepted".to_owned(),
        "proposed" => "🟡 proposed".to_owned(),
        "rejected" => "🔴 rejected".to_owned(),
        other => format!(
            "⚪ superseded by {}",
            other
                .strip_prefix("superseded:")
                .expect("a status of the tables")
        ),
    }
}

/// The text of a step as the record table reads it: each `\n` a line break, each `<prose N>` N
/// characters of `word ` repeated.
fn table_text(text: &str) -> String {
    let mut text = text.replace("\\n", "\n");
    while let Some(at) = text.find("<prose ") {
        let end = at + text[at..].find('>').expect("a closed placeholder");
        let n: usize = text[at + 7..end].parse().expect("a number of characters");
        let prose: String = "word ".repeat(n / 5 + 1).chars().take(n).collect();
        text.replace_range(at..=end, &prose);
    }
    text
}

/// The bytes of a file of the fixture.
fn read(fixture: &Fixture, path: &str) -> String {
    fs::read_to_string(fixture.root().join(path)).unwrap_or_default()
}

/// The file with its lines edited by `edit`, which gets each line and returns its replacement,
/// each line ended by a line break as awk writes it.
fn rewrite(fixture: &Fixture, path: &str, edit: impl FnMut(&str) -> Vec<String>) {
    assert!(
        fixture.root().join(path).is_file(),
        "fixture table: no file {path} to edit"
    );
    let text = read(fixture, path);
    let mut out: Vec<String> = text.lines().flat_map(edit).collect();
    if !text.is_empty() {
        out.push(String::new());
    }
    fixture.write(path, &out.join("\n"));
}

/// The text inserted as lines before the first line that starts with the prefix, as
/// `insert_before` of the template's self-test.
fn insert_before(fixture: &Fixture, path: &str, prefix: &str, text: &str) {
    let mut done = false;
    rewrite(fixture, path, |line| {
        if !done && line.starts_with(prefix) {
            done = true;
            vec![text.to_owned(), line.to_owned()]
        } else {
            vec![line.to_owned()]
        }
    });
}

/// The line `<path>  # added` after the first line of the Project Layout block naming AGENTS.md.
fn layout(fixture: &Fixture, path: &str) {
    let mut done = false;
    rewrite(fixture, "CONTRIBUTING.md", |line| {
        let mut out = vec![line.to_owned()];
        if !done && line.split_whitespace().next() == Some("AGENTS.md") {
            done = true;
            out.push(format!("{path}  # added"));
        }
        out
    });
}

/// Git in the fixture, which must succeed.
fn git(fixture: &Fixture, args: &[&str]) -> String {
    let output = fixture.git(args);
    assert!(output.status.success(), "git {args:?}: {}", stderr(&output));
    stdout(&output)
}

/// The fixture of the record table: the self-test's repository, its first ADR removed and its
/// index the record's.
fn record_base(fixture: &Fixture) {
    fixture
        .write("AGENTS.md", "# Agent Guide\n\n## 1. Principles\n\nBe simple.\n\n## 2. Rules\n\nFollow them.\n")
        .write("README.md", "# Fixture\n\n## Template\n\n- **Template release:** unreleased\n")
        .write(
            "CONTRIBUTING.md",
            "# Contributing\n\n## Project Layout\n\n```\n\
             README.md             # for those who use it\n\
             CONTRIBUTING.md       # this file\n\
             AGENTS.md             # the rule file\n\
             docs/adr/             # decisions\n\
             scripts/              # the checks\n\
             .github/              # the workflows\n\
             .agents/skills/       # the skills\n\
             .claude/skills/       # their pointers\n\
             ```\n\n## Repository settings\n\n<!-- required-checks begin -->\n`docs`\n\
             <!-- required-checks end -->\n",
        )
        .write(".github/workflows/checks.yml", "jobs:\n  docs:\n    steps:\n      - run: bash scripts/check-all.sh\n")
        .write("scripts/check-docs.sh", STAND_IN_HEADER)
        .write(
            "docs/adr/template.md",
            "# <CAT>-<slug>: title\n\n- **Status:** 🟡 proposed\n\n*Complete the header and delete this paragraph.*\n",
        );
    let mut rows = String::new();
    for role in ["harness", "toolchain"] {
        let id = format!("{}-fixture-{role}", "OPS");
        fixture.write(
            &format!("docs/adr/{id}.md"),
            &format!("# {id}: decision\n\n- **Status:** 🟢 accepted\n- **Role:** {role}\n- **Applies to:** everything\n"),
        );
        rows.push_str(&format!(
            "| [{id}]({id}.md) | Decision | everything | 🟢 accepted |\n"
        ));
    }
    let table = "| ADR | Title | Applies to | Status |\n|-----|-------|------------|--------|\n";
    fixture.write(
        "docs/adr/README.md",
        &format!(
            "# ADRs\n\n### Categories\n\n- **NUC** — the template.\n\n### Binding\n\n{table}{rows}\
             ### Superseded and rejected\n\n{table}"
        ),
    );
    fixture.write(
        ".agents/skills/review/SKILL.md",
        "---\nname: review\ndescription: Review a change.\n---\n\n# Review\n",
    );
    symlink(
        "../../.agents/skills/review",
        &fixture.root().join(".claude/skills/review"),
    );
}

#[cfg(unix)]
fn symlink(target: &str, at: &Path) {
    fs::create_dir_all(at.parent().expect("a parent")).expect("directories");
    std::os::unix::fs::symlink(target, at).expect("linked");
}

#[cfg(not(unix))]
fn symlink(_: &str, _: &Path) {
    unreachable!("the cases run on Unix");
}

/// A step of the record table, split as `step` of the template's self-test splits it.
struct Step<'a> {
    op: &'a str,
    id: &'a str,
    arg: &'a str,
    rest: &'a str,
    text: &'a str,
    file: String,
}

const INDEX: &str = "docs/adr/README.md";

/// The runner of the template before v0.15.0, which the tables' trees hold and `nuc` refuses on
/// any tree (API-floor-at-v0-16-0): the trees are built without it.
const RUNNER: &str = "scripts/check-all.sh";

/// One step of the record table, as `step` of the template's self-test; the short hash of the
/// last delete, for `<deleted>`.
fn record_step(fixture: &Fixture, step: &str, deleted: &mut String) {
    let mut words = step.split_whitespace();
    let op = words.next().expect("a step");
    let id = words.next().unwrap_or("");
    let arg = words.next().unwrap_or("");
    let rest = step
        .strip_prefix(op)
        .and_then(|r| r.strip_prefix(' '))
        .map(|r| {
            r.strip_prefix(id)
                .and_then(|r| r.strip_prefix(' '))
                .unwrap_or("")
        })
        .unwrap_or("");
    let s = Step {
        op,
        id,
        arg,
        rest,
        text: step,
        file: format!("docs/adr/{id}.md"),
    };
    let done = record_entry(fixture, &s, deleted)
        || record_file(fixture, &s, deleted)
        || record_git(fixture, &s, deleted);
    assert!(done, "fixture table: unknown step '{op}'");
}

/// A step on an ADR and its row; whether the step is one.
fn record_entry(fixture: &Fixture, s: &Step, deleted: &mut String) -> bool {
    let Step {
        op, id, arg, rest, ..
    } = *s;
    let (file, index) = (s.file.clone(), INDEX);
    match op {
        "adr" => {
            record_step(fixture, &format!("file {id} {arg}"), deleted);
            let table = if arg.starts_with("superseded:") || arg == "rejected" {
                "archive"
            } else {
                "binding"
            };
            record_step(fixture, &format!("row {table} {id} {arg}"), deleted);
        }
        "file" => {
            fixture.write(
                &file,
                &format!(
                    "# {id}: decision\n\n- **Status:** {}\n- **Applies to:** everything\n\n## Decision\n\nWe will.\n",
                    status_of(arg)
                ),
            );
        }
        "row" => {
            let mut rest = rest.split_whitespace();
            let (key, status) = (rest.next().expect("an id"), rest.next().expect("a status"));
            let row = format!(
                "| [{key}]({key}.md) | Decision | everything | {} |",
                status_of(status)
            );
            if id == "binding" {
                insert_before(fixture, index, "### Superseded", &row);
            } else {
                let text = read(fixture, index);
                fixture.write(index, &format!("{text}{row}\n"));
            }
        }
        "field" => {
            let value = rest.strip_prefix(arg).map(str::trim_start).unwrap_or("");
            insert_before(
                fixture,
                &file,
                "- **Applies to:**",
                &format!("- **{arg}:** {value}"),
            );
        }
        "status" => rewrite(fixture, &file, |line| {
            vec![if line.starts_with("- **Status:** ") {
                format!("- **Status:** {}", status_of(arg))
            } else {
                line.to_owned()
            }]
        }),
        "applies" => {
            for path in [file.as_str(), index] {
                let row = format!("| [{id}]({id}.md) |");
                rewrite(fixture, path, |line| {
                    let mut line = line.to_owned();
                    if line.starts_with("- **Applies to:**") {
                        line = format!("- **Applies to:** {rest}");
                    }
                    if line.starts_with(&row)
                        && let Some(at) = line.find("| everything |")
                    {
                        line = format!("{}{rest}{}", &line[..at + 2], &line[at + 12..]);
                    }
                    vec![line]
                });
            }
        }
        "supersedes" => supersedes(fixture, &file, arg),
        "heading" => {
            let mut first = true;
            rewrite(fixture, &file, |line| {
                let out = if first {
                    rest.to_owned()
                } else {
                    line.to_owned()
                };
                first = false;
                vec![out]
            });
        }
        _ => return false,
    }
    true
}

/// A Supersedes field before Applies to, linking each identifier of the comma-separated list; one
/// after '+' on a continuation line.
fn supersedes(fixture: &Fixture, file: &str, arg: &str) {
    let mut list = "- **Supersedes:**".to_owned();
    let mut sep = String::new();
    for item in arg.split(',') {
        let item = match item.strip_prefix('+') {
            Some(item) => {
                sep.push_str("\n  ");
                item
            }
            None => item,
        };
        list.push_str(&format!("{sep} [{item}]({item}.md)"));
        sep = ",".to_owned();
    }
    insert_before(fixture, file, "- **Applies to:**", &list);
}

/// A step on a file of the tree; whether the step is one.
fn record_file(fixture: &Fixture, s: &Step, deleted: &mut String) -> bool {
    let Step {
        op,
        id,
        arg,
        rest,
        text: step,
        ..
    } = *s;
    let index = INDEX;
    match op {
        "text" => {
            let text = read(fixture, id);
            fixture.write(id, &format!("{text}{}\n", table_text(rest)));
        }
        "write" => drop(fixture.write(id, &table_text(rest))),
        "edit" => {
            let (old, new) = match rest.strip_suffix(" =>") {
                Some(old) => (old, None),
                None => rest
                    .split_once(" => ")
                    .map(|(o, n)| (o, Some(n)))
                    .expect("old => new"),
            };
            let mut done = false;
            rewrite(fixture, id, |line| {
                if !done && line.starts_with(old) {
                    done = true;
                    new.map(str::to_owned).into_iter().collect()
                } else {
                    vec![line.to_owned()]
                }
            });
            assert!(done, "fixture table: no line of {id} starts with '{old}'");
        }
        // The base holds no runner, which the floor refuses, so its removal removes nothing.
        "rm" if id == RUNNER => {}
        "rm" => {
            let path = fixture.root().join(id);
            if path.is_dir() && !path.is_symlink() {
                fs::remove_dir_all(&path).expect("removed");
            } else {
                fs::remove_file(&path).expect("removed");
            }
        }
        "link" => symlink(arg, &fixture.root().join(id)),
        "layout" => layout(fixture, id),
        "category" => insert_before(
            fixture,
            index,
            "### Binding",
            &format!("- **{id}** — a category of the project."),
        ),
        "blobs" => blobs(fixture),
        "release" => record_step(
            fixture,
            &format!(
                "edit README.md - **Template release:** => - **Template release:** {}",
                &step[8..]
            ),
            deleted,
        ),
        "setup" => {
            fixture.write("TEMPLATE-SETUP.md", "# Template setup\n");
            layout(fixture, "TEMPLATE-SETUP.md");
        }
        "skill" => drop(fixture.write(".agents/skills/review/SKILL.md", &unescape(&step[6..]))),
        _ => return false,
    }
    true
}

/// A step on git's history; whether the step is one.
fn record_git(fixture: &Fixture, s: &Step, deleted: &mut String) -> bool {
    let Step { op, id, .. } = *s;
    let (file, index) = (s.file.clone(), INDEX);
    match op {
        "commit" => {
            git(fixture, &["add", "-A"]);
            git(fixture, &["commit", "-q", "-m", "commit"]);
        }
        "delete" => {
            git(fixture, &["rm", "-q", &file]);
            let row = format!("| [{id}]");
            rewrite(fixture, index, |line| {
                if line.starts_with(&row) {
                    Vec::new()
                } else {
                    vec![line.to_owned()]
                }
            });
            record_step(fixture, "commit", deleted);
            *deleted = git(fixture, &["rev-parse", "--short", "HEAD"])
                .trim()
                .to_owned();
        }
        "branch" => drop(git(fixture, &["switch", "-q", "-c", id])),
        "back" => drop(git(fixture, &["switch", "-q", "-"])),
        "rename" => drop(git(fixture, &["branch", "-q", "-m", id])),
        "merge" => drop(git(fixture, &["merge", "-q", "--no-ff", "-m", "merge", id])),
        _ => return false,
    }
    true
}

/// The text as `printf '%b'` reads it: `\n`, `\t`, and `\\`.
fn unescape(text: &str) -> String {
    text.replace("\\\\", "\u{0}")
        .replace("\\n", "\n")
        .replace("\\t", "\t")
        .replace('\u{0}', "\\")
}

/// `docs/adr/NUC.blobs` as `adr_blobs` of the template writes it: each `NUC-` file of the record
/// in byte order, then AGENTS.md, a line `<blob> <name>` each; empty without a `NUC-` file.
fn blobs(fixture: &Fixture) {
    let dir = fixture.root().join("docs/adr");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .expect("the record is read")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| n.starts_with("NUC-") && n.ends_with(".md") && dir.join(n).is_file())
        .collect();
    names.sort();
    let mut list = String::new();
    if !names.is_empty() {
        if fixture.root().join("AGENTS.md").is_file() {
            names.push("../../AGENTS.md".to_owned());
        }
        for name in &names {
            let blob = stdout(&support::git_in(&dir, &["hash-object", "--", name]));
            list.push_str(&format!(
                "{} {}\n",
                blob.trim(),
                name.trim_start_matches("../../")
            ));
        }
    }
    fixture.write("docs/adr/NUC.blobs", &list);
}

/// One step of the traceability table.
fn traceability_step(fixture: &Fixture, step: &str) {
    let (op, rest) = step.split_once(' ').unwrap_or((step, ""));
    match op {
        "spec" => drop(fixture.write(
            "docs/SPECIFICATION.md",
            &format!(
                "# Specification\n\n## Goals / Success Criteria\n\n- {rest}\n\n## Quality Goals\n\n\
                 - **Q-1** — fast enough.\n\n## Non-Goals\n\n- none\n"
            ),
        )),
        "adr" => {
            let (id, status) = rest.split_once(' ').expect("an id and a status");
            fixture.write(
                &format!("docs/adr/{id}.md"),
                &format!(
                    "# {id}: decision\n\n- **Status:** {}\n\n## Enforcement\n\nReview only.\n",
                    status_of(status)
                ),
            );
        }
        "mark" => {
            let (file, ids) = rest.split_once(' ').expect("a file and ids");
            fixture.write(file, &format!("{}: {ids}\n", "Verifies"));
        }
        "file" => drop(fixture.write(rest, "text\n")),
        "text" => {
            let (file, lines) = rest.split_once(' ').unwrap_or((rest, ""));
            fixture.write(file, &format!("{}\n", lines.replace(" ⏎ ", "\n")));
        }
        _ => panic!("fixture table: unknown step '{op}'"),
    }
}

/// One step of the shell table.
fn shell_step(fixture: &Fixture, step: &str) {
    let mut words = step.splitn(3, ' ');
    let (op, path, rest) = (
        words.next().expect("a step"),
        words.next().expect("a path"),
        words.next().unwrap_or(""),
    );
    match op {
        "script" => drop(fixture.write(
            path,
            &format!("#!/usr/bin/env bash\n# A stand-in of the kind {rest}.\n"),
        )),
        "write" => drop(fixture.write(path, &format!("{rest}\n"))),
        "mode" => {
            git(fixture, &["add", "--", path]);
            let chmod = match rest {
                "100755" => "--chmod=+x",
                "100644" => "--chmod=-x",
                _ => panic!("fixture table: unknown mode '{rest}'"),
            };
            git(fixture, &["update-index", chmod, "--", path]);
        }
        "link" => {
            symlink(rest, &fixture.root().join(path));
            git(fixture, &["add", "--", path]);
        }
        "conflict" => {
            let blob = git(fixture, &["hash-object", "-w", "--", path]);
            let blob = blob.trim();
            let info: String = (1..=3)
                .map(|stage| format!("100644 {blob} {stage}\t{path}\n"))
                .collect();
            let mut child = std::process::Command::new("git")
                .current_dir(fixture.root())
                .args(["update-index", "--index-info"])
                .stdin(std::process::Stdio::piped())
                .spawn()
                .expect("git runs");
            std::io::Write::write_all(&mut child.stdin.take().expect("stdin"), info.as_bytes())
                .expect("written");
            assert!(child.wait().expect("git ends").success());
        }
        _ => panic!("fixture table: unknown step '{op}'"),
    }
}

/// The base fixture of the Dev Container table, and what its steps keep: the Feature, the second
/// Feature, nuc's, the postStartCommand, and the extra lines of devcontainer.json.
struct Devcontainer {
    feature: String,
    nuc: String,
    post: String,
    extras: Vec<String>,
}

/// The postStartCommand of the Dev Container table's base.
const DEVCONTAINER_POST: &str = "{ \"hooks\": \"git config core.hooksPath .githooks\", \"merge\": \
                                 \"git config merge.ff false && git config pull.ff only\", \
                                 \"index\": \"git config merge.adr-index.driver \
                                 '.githooks/merge-adr-index %O %A %B %S %X %Y'\" }";
/// The first Feature of the base.
const DEVCONTAINER_FEATURE: &str = "ghcr.io/devcontainers/features/github-cli:1";
/// The second Feature of the base, nuc's.
const DEVCONTAINER_NUC: &str = "ghcr.io/hivevm/features/nuc:0";

impl Devcontainer {
    fn new() -> Self {
        Self {
            feature: DEVCONTAINER_FEATURE.to_owned(),
            nuc: DEVCONTAINER_NUC.to_owned(),
            post: DEVCONTAINER_POST.to_owned(),
            extras: Vec::new(),
        }
    }

    /// devcontainer.json as the header writes it: the postStartCommand where one is kept, the
    /// extra lines before the features block, and the second Feature where one is kept.
    fn config(&self, fixture: &Fixture) {
        let mut text = String::from(
            "{\n  \"name\": \"fixture\",\n  // A comment: the container has no socket mount.\n  \
             \"image\": \"mcr.microsoft.com/devcontainers/base:debian\",\n",
        );
        if !self.post.is_empty() {
            text.push_str(&format!("  \"postStartCommand\": {},\n", self.post));
        }
        for extra in &self.extras {
            text.push_str(&format!("  {extra}\n"));
        }
        text.push_str("  \"features\": {\n    // The Features.\n");
        if self.nuc.is_empty() {
            text.push_str(&format!("    \"{}\": {{}}\n", self.feature));
        } else {
            text.push_str(&format!(
                "    \"{}\": {{}},\n    \"{}\": {{}}\n",
                self.feature, self.nuc
            ));
        }
        text.push_str("  },\n  \"customizations\": { \"vscode\": { \"extensions\": [] } }\n}\n");
        fixture.write(".devcontainer/devcontainer.json", &text);
    }
}

/// devcontainer-lock.json resolving each id, as the header writes it: at version 1.0.0, at the
/// version after an `=` in `<id>=<version>`, and with no version field after an `=` alone.
fn devcontainer_lock(fixture: &Fixture, ids: &[&str]) {
    let mut text = String::from("{\n  \"features\": {\n");
    for spec in ids {
        let (id, version) = spec.split_once('=').unwrap_or((spec, "1.0.0"));
        let version = match version {
            "" => String::new(),
            version => format!("      \"version\": \"{version}\",\n"),
        };
        text.push_str(&format!(
            "    \"{id}\": {{\n{version}      \"resolved\": \
             \"example@sha256:0000\",\n      \"integrity\": \"sha256:0000\"\n    }},\n"
        ));
    }
    text.push_str("  }\n}\n");
    fixture.write(".devcontainer/devcontainer-lock.json", &text);
}

/// .vscode/settings.json with the json as the value of remote.extensionKind.
fn devcontainer_settings(fixture: &Fixture, kind: &str) {
    fixture.write(
        ".vscode/settings.json",
        &format!(
            "{{\n  // Keep the container-management extension on the host side.\n  \
             \"remote.extensionKind\": {kind}\n}}\n"
        ),
    );
}

/// The tree of a case of the Dev Container table: the base, then each step, `<pad N>` read as N
/// times the letter z, the words of a step split as `read -r op arg` splits them.
fn devcontainer_case(fixture: &Fixture, steps: &[String]) {
    let mut kept = Devcontainer::new();
    kept.config(fixture);
    devcontainer_lock(fixture, &[DEVCONTAINER_FEATURE, DEVCONTAINER_NUC]);
    devcontainer_settings(fixture, "{ \"ms-azuretools.vscode-containers\": [\"ui\"] }");
    for step in steps {
        let mut step = step.clone();
        while let Some(at) = step.find("<pad ") {
            let end = at + step[at..].find('>').expect("a closed placeholder");
            let n: usize = step[at + 5..end].parse().expect("a number of letters");
            step.replace_range(at..=end, &"z".repeat(n));
        }
        let ifs = [' ', '\t', '\n'];
        let trimmed = step.trim_start_matches(ifs);
        let (op, arg) = trimmed.split_once(ifs).unwrap_or((trimmed, ""));
        let arg = arg.trim_matches(ifs);
        match op {
            "rm" => {
                let path = fixture.root().join(arg);
                if path.is_dir() {
                    fs::remove_dir_all(path).expect("the directory is removed");
                } else {
                    fs::remove_file(path).expect("the file is removed");
                }
            }
            "extra" => kept.extras.push(arg.to_owned()),
            "post" => arg.clone_into(&mut kept.post),
            "feature" => arg.clone_into(&mut kept.feature),
            "nuc" => arg.clone_into(&mut kept.nuc),
            "lock" => devcontainer_lock(fixture, &arg.split_whitespace().collect::<Vec<_>>()),
            "settings" => devcontainer_settings(fixture, arg),
            "write" => {
                let path = arg.split(' ').next().expect("a path");
                let text = step
                    .strip_prefix(&format!("write {path} "))
                    .expect("the text after the path");
                fixture.write(path, &text.replace("\\n", "\n"));
            }
            _ => panic!("fixture table: unknown step '{op}'"),
        }
        if matches!(op, "extra" | "post" | "feature" | "nuc") {
            kept.config(fixture);
        }
    }
}

/// The text of each line `= <name> | <line>` of the plain-rules table, by the name, as the
/// self-test's awk prints the second field.
fn plain_glossary(name: &str) -> String {
    let table = TABLES
        .iter()
        .find(|(file, _)| *file == "plain-rules.txt")
        .map(|(_, text)| *text)
        .expect("the plain-rules table");
    let lines: Vec<&str> = table
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(" | ");
            (fields.next() == Some(&format!("= {name}"))).then(|| fields.next().unwrap_or(""))
        })
        .collect();
    lines.join("\n")
}

/// One step of the plain-rules table, as the self-test's `step` applies it.
fn plain_rules_step(fixture: &Fixture, step: &str) {
    let (verb, rest) = step.split_once(' ').unwrap_or((step, ""));
    match verb {
        "add" => {
            let (file, rest) = rest.split_once(' ').expect("a file");
            let (section, text) = rest.split_once(' ').expect("a section and a text");
            let section = if section == "Rules" {
                "1. Rules"
            } else {
                section
            };
            let heading = format!("## {section}");
            let text = text.replace("\\n", "\n");
            rewrite(fixture, file, |line| {
                if line == heading {
                    vec![line.to_owned(), String::new(), text.clone()]
                } else {
                    vec![line.to_owned()]
                }
            });
            git(fixture, &["commit", "-q", "-am", "change"]);
        }
        "glossary" => {
            fixture.write(
                "docs/GLOSSARY.md",
                &format!(
                    "# Glossary\n\nOne term per concept; list under _Avoid:_ the synonyms it displaces.\n\n{}\n",
                    plain_glossary(rest)
                ),
            );
            git(fixture, &["add", "docs/GLOSSARY.md"]);
            git(fixture, &["commit", "-q", "-m", "glossary"]);
        }
        "base" => {
            git(fixture, &["branch", "-f", "main", "HEAD"]);
        }
        "category" => {
            fixture.write(
                "docs/adr/README.md",
                &format!("# ADRs\n\n## Categories\n\n- **{rest}** — K.\n"),
            );
            git(fixture, &["add", "docs/adr/README.md"]);
            git(fixture, &["commit", "-q", "-m", "category"]);
        }
        "rename" => {
            let (from, to) = rest.split_once(' ').expect("two names");
            let (old, new) = (format!("docs/adr/{from}.md"), format!("docs/adr/{to}.md"));
            git(fixture, &["mv", &old, &new]);
            let mut first = true;
            rewrite(fixture, &new, |line| {
                let renamed = match line.strip_prefix(&format!("# {from}:")) {
                    Some(rest) if first => format!("# {to}:{rest}"),
                    _ => line.to_owned(),
                };
                first = false;
                vec![renamed]
            });
            git(fixture, &["commit", "-q", "-am", "rename"]);
        }
        "takeup" => {
            // The NUC- files and AGENTS.md of this repository's working tree, as the template's
            // self-test copies its own over the fixture's; not the template's of the copy's
            // release. The one case that takes them passes whatever they hold, since a finding in
            // a NUC- ADR or in AGENTS.md never fails, so it decides little.
            let root = support::sources::root();
            let adrs = fixture.root().join("docs/adr");
            for entry in fs::read_dir(&adrs).expect("docs/adr/") {
                let path = entry.expect("an entry").path();
                if path
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("NUC-"))
                {
                    fs::remove_file(path).expect("removed");
                }
            }
            for entry in fs::read_dir(root.join("docs/adr")).expect("docs/adr/") {
                let path = entry.expect("an entry").path();
                let name = path.file_name().expect("a name").to_owned();
                if name.to_string_lossy().starts_with("NUC-") {
                    fs::copy(&path, adrs.join(name)).expect("copied");
                }
            }
            fs::copy(root.join("AGENTS.md"), fixture.root().join("AGENTS.md")).expect("copied");
            git(fixture, &["add", "-A"]);
            git(fixture, &["commit", "-q", "-m", "takeup"]);
        }
        "status" | "uncommitted" => {
            let (id, status) = rest.split_once(' ').expect("an id and a status");
            rewrite(fixture, &format!("docs/adr/{id}.md"), |line| {
                vec![if line.starts_with("- **Status:** ") {
                    format!("- **Status:** {status}")
                } else {
                    line.to_owned()
                }]
            });
            if verb == "status" {
                git(fixture, &["commit", "-q", "-am", "status"]);
            }
        }
        other => panic!("plain-rules table: no step '{other}'"),
    }
}

/// The case of the plain-rules sensor's table: the self-test's repository, main with AGENTS.md and
/// the two ADRs, the branch `work` off it checked out, the steps applied, and the sensor run
/// against main, with `--require` unless a step says `noflag`, and against the branch's head
/// where a step says `head`.
fn plain_rules_case(fixture: &Fixture, case: &Case) -> Run {
    let short = "The human decides.";
    fixture.write(
        "AGENTS.md",
        &format!("# Agent Guide\n\n## 1. Rules\n\n- {short}\n- Old line that says should.\n"),
    );
    let adr = |title: &str| {
        format!(
            "# {title}\n\n- **Status:** 🟢 accepted\n\n## Context\n\n{short}\n\n## Decision\n\n{short}\n\n## Enforcement\n\n{short}\n"
        )
    };
    fixture.write("docs/adr/FIX-rule-x.md", &adr("FIX-rule-x: X"));
    let nuc_y = format!("{}-rule-y", "NUC");
    fixture.write(
        &format!("docs/adr/{nuc_y}.md"),
        &adr(&format!("{nuc_y}: Y")),
    );
    git(fixture, &["add", "-A"]);
    git(fixture, &["commit", "-q", "-m", "start"]);
    git(fixture, &["switch", "-q", "-c", "work"]);
    let (mut require, mut head) = (true, false);
    for step in &case.steps {
        match step.as_str() {
            "noflag" => require = false,
            "head" => head = true,
            _ => plain_rules_step(fixture, step),
        }
    }
    fixture.write("nuc.toml", "minimum = \"0.0.0\"\nrules = []\n");
    let exclude = fixture.root().join(".git/info/exclude");
    let kept = fs::read_to_string(&exclude).unwrap_or_default();
    fs::write(&exclude, format!("{kept}/nuc.toml\n")).expect("the exclude is written");
    let mut args = vec!["sense", "plain-rules"];
    if require {
        args.push("--require");
    }
    args.push("main");
    if head {
        args.push("HEAD");
    }
    let output = fixture.nuc(&args);
    let want = if case.pass { 0 } else { 1 };
    let agrees = output.status.code() == Some(want) && holds(&stdout(&output), &case.field);
    Run { output, agrees }
}

/// The `hook/` rules of the template's `.githooks/nuc.blobs` at the release of the copies, v0.14.5,
/// and the release the list names: one the table of `hooks/pin` carries, whose shims the base
/// writes as the hooks and whose `hook/` rules these are, so that its pin passes that rule; and one
/// older than the running `nuc`, so that a case's newer minimum is not above it, which `nuc`
/// refuses (API-blob-lists-written-and-pinned §16).
const HOOKS_RELEASE: &str = support::SHIMS_RELEASE;
const HOOK_RULES: [&str; 11] = [
    "hook/commit-docs",
    "hook/commit-on-main",
    "hook/concluded-merge-on-feat",
    "hook/main-moves",
    "hook/merge-checks",
    "hook/merge-docs",
    "hook/merge-on-feat",
    "hook/merge-on-main",
    "hook/push-checks",
    "hook/push-fixups",
    "hook/push-to-main",
];

/// The rules `nuc` checks the hooks by, which the template's `nuc.toml` does not name since its
/// bash check runs whatever the file says: each case's `nuc.toml` names them beside the `hook/`
/// rules.
const HOOKS_CHECKS: &str = "\"hooks/pin\", \"hooks/toml\"";

/// `rules_of` of the template's self-test: the `hook/` rules of the fixture's blob list but the one
/// given, quoted and comma-separated, with [`HOOKS_CHECKS`] after them.
fn hook_rules(fixture: &Fixture, but: &str) -> String {
    let mut rules: Vec<String> = read(fixture, ".githooks/nuc.blobs")
        .lines()
        .filter_map(|line| line.strip_prefix("rule "))
        .filter(|rule| *rule != but)
        .map(|rule| format!("\"{rule}\""))
        .collect();
    rules.push(HOOKS_CHECKS.to_owned());
    rules.join(", ")
}

/// `rule_of` of the template's self-test: the last `hook/` rule of the fixture's blob list.
fn hook_rule(fixture: &Fixture) -> String {
    read(fixture, ".githooks/nuc.blobs")
        .lines()
        .filter_map(|line| line.strip_prefix("rule "))
        .next_back()
        .unwrap_or("")
        .to_owned()
}

/// `placeholders` of the template's self-test: the text with each placeholder of the release
/// replaced by the data of the fixture's blob list. As `IFS=. read -r major minor patch` reads it,
/// a list without a release gives empty parts, which the arithmetic reads as 0.
fn hook_placeholders(fixture: &Fixture, text: &str) -> String {
    let release = read(fixture, ".githooks/nuc.blobs")
        .lines()
        .find_map(|line| {
            line.strip_prefix("release ")
                .map(|r| r.trim_start_matches('v').to_owned())
        })
        .unwrap_or_default();
    let mut parts = release.splitn(3, '.');
    let [major, minor, patch] = [(); 3].map(|()| parts.next().unwrap_or("").to_owned());
    let next = |part: &str| part.parse::<u64>().unwrap_or(0) + 1;
    let rule = hook_rule(fixture);
    text.replace("<release>", &format!("{major}.{minor}.{patch}"))
        .replace("<next-patch>", &format!("{major}.{minor}.{}", next(&patch)))
        .replace("<next-minor>", &format!("{major}.{}.0", next(&minor)))
        .replace("<next-major>", &format!("{}.0.0", next(&major)))
        .replace("<rules>", &hook_rules(fixture, ""))
        .replace("<other rules>", &hook_rules(fixture, &rule))
        .replace("<rule>", &rule)
}

/// The base of the hooks table: on `main` with no commit, the five hooks as the shims of
/// [`HOOKS_RELEASE`], the blob list of that release pinning each by the blob git computes and
/// listing its `hook/` rules, and its `nuc.toml`.
fn hooks_base(fixture: &Fixture) {
    let mut list = format!("# The pin\nrelease v{HOOKS_RELEASE}\n");
    for (hook, shim) in support::SHIMS {
        let path = format!(".githooks/{hook}");
        fixture.write(&path, shim);
        list.push_str(&format!(
            "{} {hook}\n",
            git(fixture, &["hash-object", "--", &path]).trim()
        ));
    }
    for rule in HOOK_RULES {
        list.push_str(&format!("rule {rule}\n"));
    }
    fixture.write(".githooks/nuc.blobs", &list);
    let rules: Vec<String> = HOOK_RULES.iter().map(|r| format!("  \"{r}\",")).collect();
    fixture.write(
        "nuc.toml",
        &format!(
            "minimum = \"{HOOKS_RELEASE}\"\nrules = [\n{}\n  {HOOKS_CHECKS},\n]\n",
            rules.join("\n")
        ),
    );
}

/// One step of the hooks table, as `step` of the template's self-test, the words split as
/// `read -r op arg` splits them.
fn hooks_step(fixture: &Fixture, step: &str) {
    let ifs = [' ', '\t', '\n'];
    let trimmed = step.trim_matches(ifs);
    let (op, arg) = trimmed.split_once(ifs).unwrap_or((trimmed, ""));
    let arg = arg.trim_start_matches(ifs);
    let (path, rest) = arg.split_once(' ').unwrap_or((arg, ""));
    let list = ".githooks/nuc.blobs";
    let keep = |keep: &dyn Fn(&[&str]) -> bool| {
        rewrite(fixture, list, |line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            if keep(&words) {
                vec![line.to_owned()]
            } else {
                Vec::new()
            }
        });
    };
    match op {
        "rm" => fs::remove_file(fixture.root().join(arg)).expect("removed"),
        "append" => {
            let text = read(fixture, path);
            fixture.write(path, &format!("{text}{rest}\n"));
        }
        "copy" => {
            fs::copy(fixture.root().join(path), fixture.root().join(rest)).expect("copied");
        }
        "unpin" => keep(&|w| {
            !(w.len() > 1
                && w[0]
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                && w[1] == arg)
        }),
        "unrelease" => keep(&|w| w.first() != Some(&"release")),
        "pin" => {
            let blob = git(
                fixture,
                &["hash-object", "--", &format!(".githooks/{path}")],
            );
            let text = read(fixture, list);
            fixture.write(list, &format!("{text}{} {rest}\n", blob.trim()));
        }
        "write" => {
            let text = hook_placeholders(fixture, rest).replace("\\n", "\n");
            fixture.write(path, &format!("{text}\n"));
        }
        "crlf" => {
            git(fixture, &["config", "core.autocrlf", "true"]);
            let text = read(fixture, arg);
            let crlf: String = text.lines().map(|line| format!("{line}\r\n")).collect();
            fixture.write(arg, &crlf);
        }
        _ => panic!("fixture table: unknown step '{op}'"),
    }
}

/// The case of the hooks table: its base, its steps, and `nuc check` with the rules its `nuc.toml`
/// names, `<rule>` in the field read as the last `hook/` rule of the blob list.
fn hooks_case(fixture: &Fixture, case: &Case) -> Run {
    hooks_base(fixture);
    // As the template's self-test, `<rule>` is read from the blob list before the steps.
    let field = case.field.replace("<rule>", &hook_rule(fixture));
    for step in &case.steps {
        hooks_step(fixture, step);
    }
    // The template's tree has no README, which `nuc` needs to run at all; nothing is staged.
    fixture.write("README.md", STAND_IN_README);
    let output = fixture.nuc(&["check"]);
    let want = if case.pass { 0 } else { 1 };
    let agrees = output.status.code() == Some(want) && holds(&stdout(&output), &field);
    Run { output, agrees }
}

/// `n_words` of the budget table's self-test: <n> words 'w' on one line.
fn n_words(n: &str) -> String {
    let n: usize = n.parse().expect("a number of words");
    format!("{}\n", "w ".repeat(n))
}

/// The bytes `printf '%b'` writes for the text: the escapes of the budget table, `\xHH` and the
/// white space of C.
fn escaped_bytes(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = text.bytes();
    while let Some(b) = rest.next() {
        out.push(match b {
            b'\\' => match rest.next().expect("an escape") {
                b'n' => b'\n',
                b't' => b'\t',
                b'r' => b'\r',
                b'v' => 0x0b,
                b'f' => 0x0c,
                b'x' => {
                    let hex = [rest.next().expect("a digit"), rest.next().expect("a digit")];
                    let hex = std::str::from_utf8(&hex).expect("two digits");
                    u8::from_str_radix(hex, 16).expect("two hexadecimal digits")
                }
                other => panic!("fixture table: unknown escape '{}'", char::from(other)),
            },
            b => b,
        });
    }
    out
}

/// One step of the budget table, as `step` of the template's self-test, the words split as
/// `read -r op arg` and `read -r path n` split them.
fn budget_step(fixture: &Fixture, step: &str) {
    let ifs = [' ', '\t', '\n'];
    let trimmed = step.trim_matches(ifs);
    let (op, arg) = trimmed.split_once(ifs).unwrap_or((trimmed, ""));
    let arg = arg.trim_start_matches(ifs);
    let (path, n) = arg.split_once(ifs).unwrap_or((arg, ""));
    let n = n.trim_matches(ifs);
    let list = BUDGET_LIST;
    match op {
        "template" => {
            fixture.write("TEMPLATE-SETUP.md", "");
        }
        "file" => {
            fixture.write(path, &n_words(n));
        }
        "text" => {
            fixture.write(path, "");
            fs::write(fixture.root().join(path), escaped_bytes(n)).expect("written");
        }
        "adr" => {
            let name = path.rsplit('/').next().expect("a name");
            let five = n_words("5");
            let text = format!(
                "# {name}: t\n\n## Context\n{five}\n## Decision\n{}\n## Consequences\n{five}\n\
                 ## Enforcement\n",
                n_words(n)
            );
            fixture.write(path, &text);
        }
        "line" => {
            let text = read(fixture, list);
            fixture.write(list, &format!("{text}{arg}\n"));
        }
        "nolist" => fs::remove_file(fixture.root().join(list)).expect("removed"),
        _ => panic!("fixture table: unknown step '{op}'"),
    }
}

/// The list of the budget table's header, `scripts/budget.txt`, at the path the trees from
/// v0.15.0 on hold it, which the case's tree holds it at and its subjects name in its place
/// (API-check-lists-hold-every-gate).
const BUDGET_LIST: &str = "docs/budget.txt";

/// The case of the budget table: an empty list, its steps, and `nuc check` with the two rules of
/// the budget check. The bash reads `scripts/budget.txt` on the tree of its runner, while a tree
/// of `unreleased`, which has no runner, holds the list at [`BUDGET_LIST`]; the case's tree holds
/// it there, and its subjects name it there. The template's tree is not under git, so nothing is
/// staged.
fn budget_case(fixture: &Fixture, case: &Case) -> Run {
    fixture.write(BUDGET_LIST, "");
    for step in &case.steps {
        budget_step(fixture, step);
    }
    fixture.write("README.md", STAND_IN_README);
    fixture.write(
        "nuc.toml",
        "minimum = \"0.0.0\"\nrules = [\"budget/list\", \"budget/size\"]\n",
    );
    let output = fixture.nuc(&["check"]);
    let want = if case.pass { 0 } else { 1 };
    let field = case.field.replace("scripts/budget.txt", BUDGET_LIST);
    let agrees = output.status.code() == Some(want) && holds(&stdout(&output), &field);
    Run { output, agrees }
}

/// The case of the boundary table: its steps, each `line <path> <text>` appending the line to the
/// file as `step` of the template's self-test splits it, and `nuc check` with `boundary/core`. The
/// template's tree is not under git, so nothing is staged.
fn boundary_case(fixture: &Fixture, case: &Case) -> Run {
    for step in &case.steps {
        let (op, arg) = step.split_once(' ').unwrap_or((step, ""));
        assert_eq!(op, "line", "fixture table: unknown step '{op}'");
        let path = arg.split(' ').next().unwrap_or(arg);
        let text = arg.strip_prefix(&format!("{path} ")).unwrap_or(arg);
        let kept = read(fixture, path);
        fixture.write(path, &format!("{kept}{text}\n"));
    }
    fixture.write("README.md", STAND_IN_README);
    fixture.write(
        "nuc.toml",
        "minimum = \"0.0.0\"\nrules = [\"boundary/core\"]\n",
    );
    let output = fixture.nuc(&["check"]);
    let want = if case.pass { 0 } else { 1 };
    let agrees = output.status.code() == Some(want) && holds(&stdout(&output), &case.field);
    Run { output, agrees }
}

/// The case of the GitHub adapter's table: the base its header describes, its gate step `nuc gate
/// --ci` in place of the runner's call, since no tree from v0.15.0 on has the runner
/// (API-floor-at-v0-16-0 §1), its steps, which are steps of the record table too, and the
/// stand-in README, all staged. A case that writes the runner's call itself stays decided.
fn github_tree(fixture: &Fixture, steps: &[String]) {
    fixture
        .write(
            "CONTRIBUTING.md",
            "# Contributing\n\n## Repository settings\n\n<!-- required-checks begin -->\n`docs`\n\
             <!-- required-checks end -->\n",
        )
        .write(
            ".github/workflows/checks.yml",
            "jobs:\n  docs:\n    steps:\n      - run: nuc gate --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\"\n",
        );
    for step in steps {
        match step.split(' ').next().unwrap_or("") {
            "setup" => drop(fixture.write("TEMPLATE-SETUP.md", "# Template setup\n")),
            "text" | "write" | "edit" | "rm" => record_step(fixture, step, &mut String::new()),
            op => panic!("fixture table: unknown step '{op}'"),
        }
    }
    fixture.write("README.md", STAND_IN_README);
    git(fixture, &["add", "-A"]);
}

/// The rules a case turns on.
fn rules_of(case: &Case) -> Vec<String> {
    let area = match case.table {
        "check-docs-record.txt" => "docs/",
        "check-traceability.txt" => "traceability/",
        "check-devcontainer.txt" => "devcontainer/",
        _ => "shell/",
    };
    match case.rule.as_deref() {
        Some(rule) if rule != "all" => vec![rule.to_owned()],
        _ => nuc::rules::ALL
            .iter()
            .map(|rule| rule.id)
            .filter(|id| id.starts_with(area))
            .map(str::to_owned)
            .collect(),
    }
}

/// The README of the tables whose tree has none, which `nuc` needs to run at all.
const STAND_IN_README: &str = "# Fixture\n\n- **Template release:** unreleased\n";

/// The rule keys of the header of the template's `scripts/check-docs.sh` at the release of the
/// copies, v0.14.5, which the bash reads from its own script and `docs/adr-refs` reads from the
/// tree's: the record table's tree holds them as a stand-in script.
const STAND_IN_HEADER: &str = "#!/usr/bin/env bash\n\
#   docs/adr-index\n#   docs/adr-identifiers (was: docs/adr-numbering)\n#   docs/links\n\
#   docs/section-refs\n#   docs/adr-refs\n#   docs/adr-link-targets\n#   docs/adr-header\n\
#   docs/adr-supersessions\n#   docs/check-lists\n#   docs/check-tables\n\
#   docs/project-layout\n\
#   docs/skill-pointers\n#   docs/base-blobs\n#   docs/template-identity\n\
#   docs/opens-no-issue\n#   docs/template-release\n#   docs/prose-width\nset -uo pipefail\n";

/// Build the case's tree, run `nuc check` on it, and decide whether it agrees; for the plain-rules
/// sensor's table, `nuc sense plain-rules`.
fn run(case: &Case, n: usize) -> Run {
    let fixture = Fixture::new(&format!("table-{n}"));
    if case.table == "plain-rules.txt" {
        return plain_rules_case(&fixture, case);
    }
    if case.table == "check-hooks.txt" {
        return hooks_case(&fixture, case);
    }
    if case.table == "check-budget.txt" {
        return budget_case(&fixture, case);
    }
    if case.table == "check-boundary.txt" {
        return boundary_case(&fixture, case);
    }
    let mut deleted = String::new();
    match case.table {
        "check-docs-record.txt" => {
            record_base(&fixture);
            for step in &case.steps {
                record_step(&fixture, step, &mut deleted);
            }
            git(&fixture, &["add", "-A"]);
        }
        "check-github.txt" => github_tree(&fixture, &case.steps),
        "check-devcontainer.txt" => {
            devcontainer_case(&fixture, &case.steps);
            // The bash's tree is not under git, so nothing is staged.
            fixture.write("README.md", STAND_IN_README);
        }
        "check-traceability.txt" => {
            fs::create_dir_all(fixture.root().join("docs/adr")).expect("docs/adr/");
            fs::create_dir_all(fixture.root().join("tests")).expect("tests/");
            for step in &case.steps {
                traceability_step(&fixture, step);
            }
            fixture.write("README.md", STAND_IN_README);
            git(&fixture, &["add", "-A"]);
        }
        _ => {
            fixture.write(".gitignore", "build/\n");
            fixture.write(".shellcheckrc", "disable=SC1091,SC2154\n");
            for step in &case.steps {
                shell_step(&fixture, step);
            }
            // The bash stages nothing in this table, so neither is the README.
            fixture.write("README.md", STAND_IN_README);
        }
    }
    let rules: Vec<String> = rules_of(case).iter().map(|r| format!("\"{r}\"")).collect();
    // A minimum the case writes is what its rule reads; the rules stay those of the case.
    let written = fs::read_to_string(fixture.root().join("nuc.toml")).unwrap_or_default();
    let minimum = written
        .lines()
        .find_map(|line| line.strip_prefix("minimum = \"")?.split('"').next())
        .unwrap_or("0.0.0");
    fixture.write(
        "nuc.toml",
        &format!("minimum = \"{minimum}\"\nrules = [{}]\n", rules.join(", ")),
    );
    let exclude = fixture.root().join(".git/info/exclude");
    let kept = fs::read_to_string(&exclude).unwrap_or_default();
    fs::write(&exclude, format!("{kept}/nuc.toml\n")).expect("the exclude is written");
    let output = fixture.nuc(&["check"]);
    let field = case.field.replace("<deleted>", &deleted);
    let want = if case.pass { 0 } else { 1 };
    let agrees = output.status.code() == Some(want) && holds(&stdout(&output), &field);
    Run { output, agrees }
}

/// The rule a case stands under in the list: its table's rule, else the rule of its key, else the
/// table's area.
fn listed_rule(case: &Case) -> String {
    case.rule.clone().unwrap_or_else(|| {
        let key = case.field.trim_start_matches('!');
        key.split(':').next().filter(|_| key != "-").map_or_else(
            || {
                if case.table == "plain-rules.txt" {
                    "rules".to_owned()
                } else if case.table == "check-shell.txt" {
                    "shell".to_owned()
                } else {
                    "traceability".to_owned()
                }
            },
            str::to_owned,
        )
    })
}

/// What a run of a case decided, for `judge`.
struct Verdict<'a> {
    table: &'a str,
    name: &'a str,
    rule: &'a str,
    pass: bool,
    agrees: bool,
}

/// The problems of one case against its line of `tests/tables.cases`, if it has one: a case that
/// does not agree and is not listed; a listed pending case that agrees; a line under another rule;
/// a pending case whose ticket is not a file under `docs/plan/`; a case not ported of a rule `nuc`
/// ports; a failing case of a rule `nuc` leaves to the bash that does not stand as not ported; and
/// a status of neither form.
fn judge(
    case: &Verdict,
    entry: Option<(String, String)>,
    exists: &dyn Fn(&str) -> bool,
    in_force: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let Verdict {
        table,
        name,
        rule,
        pass,
        agrees,
    } = *case;
    let at = format!("{table} | {name}");
    let unported_rule = NOT_PORTED.contains(&rule);
    let must_be_unported = !pass && unported_rule;
    let Some((listed, status)) = entry else {
        return if agrees && !must_be_unported {
            Vec::new()
        } else {
            vec![format!(
                "{at} | {rule} | pending <ticket>  — does not agree"
            )]
        };
    };
    let mut problems = Vec::new();
    if listed != rule {
        problems.push(format!("{at}: listed under {listed}, its rule is {rule}"));
    }
    if let Some(ticket) = status.strip_prefix("pending ") {
        if agrees {
            problems.push(format!(
                "{at}: agrees now — take it out of tests/tables.cases"
            ));
        }
        if !ticket.starts_with("docs/plan/") || !exists(ticket) {
            problems.push(format!(
                "{at}: pending on {ticket}, which is no ticket under docs/plan/ — its port has landed, so the case agrees or the port is not done"
            ));
        }
    } else if status.starts_with("not ported ") {
        if !unported_rule {
            problems.push(format!("{at}: not ported, but {rule} is a rule nuc ports"));
        }
    } else if let Some(decided) = status.strip_prefix("decided by ") {
        let (adr, reason) = decided.split_once(' ').unwrap_or((decided, ""));
        if agrees {
            problems.push(format!(
                "{at}: agrees now — take it out of tests/tables.cases"
            ));
        }
        if !reason.chars().any(char::is_alphanumeric) {
            problems.push(format!(
                "{at}: decided by {adr}, but the line gives no reason"
            ));
        }
        if !in_force(adr) {
            problems.push(format!(
                "{at}: decided by {adr}, which is no accepted ADR of docs/adr/ — the case is pending again, or another ADR decides it"
            ));
        }
    } else {
        problems.push(format!(
            "{at}: '{status}' is neither 'pending <ticket>', 'not ported <reason>', nor 'decided by <ADR> <reason>'"
        ));
    }
    if must_be_unported && !status.starts_with("not ported ") {
        problems.push(format!(
            "{at}: a case of {rule}, which nuc leaves to the bash, stands only as not ported"
        ));
    }
    problems
}

/// The ADR by which `nuc` prints no line for a passing check.
const UNPRINTED_PASS: &str = "API-command-line-explains-clauses";

/// What a passing case decided by [`UNPRINTED_PASS`] still holds `nuc` to, where it expects the
/// key of the bash's line of a passing check, `<area>/check:<word>`, which `nuc` does not print:
/// exit 0, and no finding of the area. None where the run meets it, or the case is no such case,
/// as one an ADR decides to refuse is not.
fn decided_pass(case: &Case, status: Option<&str>, code: Option<i32>, out: &str) -> Option<String> {
    let area = case.field.split_once("/check:").map(|(area, _)| area)?;
    let decided = status
        .and_then(|s| s.strip_prefix("decided by "))
        .and_then(|s| s.split(' ').next());
    if !case.pass || decided != Some(UNPRINTED_PASS) {
        return None;
    }
    let finding = out
        .lines()
        .find(|line| line.contains(&format!(" [{area}/")));
    match (code, finding) {
        (Some(0), None) => None,
        (_, Some(line)) => Some(format!(
            "a passing case reports a finding of {area}/: {line}"
        )),
        (code, None) => Some(format!("a passing case exits {code:?}, not 0")),
    }
}

/// The ADR by which `nuc` refuses a `nuc.toml` it cannot take, with exit 2 and a key
/// `config/toml:<reason>` on the standard error.
const REFUSED: &str = "API-toml-minimum-rules-workflows";

/// What a case decided by [`REFUSED`] still holds `nuc` to: its line names the key of the refusal,
/// and the run exits 2 with that key on the standard error. None where the run meets it, or the
/// case is no such case.
fn decided_refusal(status: Option<&str>, code: Option<i32>, err: &str) -> Option<String> {
    let reason = status?.strip_prefix(&format!("decided by {REFUSED} "))?;
    let Some(word) = reason.split_once("config/toml:").map(|(_, rest)| {
        rest.chars()
            .take_while(char::is_ascii_lowercase)
            .collect::<String>()
    }) else {
        return Some(format!(
            "decided by {REFUSED}, but its line names no key config/toml:<reason>"
        ));
    };
    let key = format!("[config/toml:{word}]");
    (code != Some(2) || !err.contains(&key)).then(|| {
        format!("a case refused as {key} exits {code:?} without that key on the standard error")
    })
}

/// The ADR by which `nuc` refuses a tree that holds the runner, with exit 2 and the key
/// `check/run:floor` on the standard error.
const FLOOR: &str = "API-floor-at-v0-16-0";

/// The key of that refusal.
const FLOOR_KEY: &str = "[check/run:floor]";

/// What a case decided by [`FLOOR`] as refused still holds `nuc` to: where its line names the key
/// of the refusal, the run exits 2 with that key on the standard error. None where the run meets
/// it, or the case is no such case.
fn decided_floor(status: Option<&str>, code: Option<i32>, err: &str) -> Option<String> {
    let reason = status?.strip_prefix(&format!("decided by {FLOOR} "))?;
    let key = FLOOR_KEY.trim_matches(['[', ']']);
    if !reason.contains(key) {
        return None;
    }
    (code != Some(2) || !err.contains(FLOOR_KEY)).then(|| {
        format!(
            "a case refused as {FLOOR_KEY} exits {code:?} without that key on the standard error"
        )
    })
}

/// The rules `nuc` leaves to the bash (ARCH-rules-ported-or-declared).
const NOT_PORTED: [&str; 2] = ["shell/bash-floor", "shell/root"];

/// Each case of the copies agrees with `nuc` or stands in `tests/tables.cases`, and each case
/// decided otherwise names an ADR in force with its reason. The cases of `check-hooks.txt` run on a
/// base whose pin passes `hooks/pin`, so that none moves for the base.
/// Verifies: DEV-checks-change-here-against-copies, API-blob-lists-written-and-pinned
#[cfg(unix)]
#[test]
fn every_case_agrees_or_is_listed() {
    let all: Vec<Case> = TABLES
        .iter()
        .flat_map(|(name, text)| cases(name, text).unwrap_or_else(|e| panic!("{e}")))
        .collect();
    let mut listed: BTreeMap<(String, String), (String, String)> = BTreeMap::new();
    for line in entries(CASES) {
        let fields: Vec<&str> = line.split(" | ").collect();
        let [table, name, rule, status] = fields[..] else {
            panic!("tests/tables.cases: '{line}' is not '<table> | <name> | <rule> | <status>'");
        };
        let fresh = listed.insert(
            (table.to_owned(), name.to_owned()),
            (rule.to_owned(), status.to_owned()),
        );
        assert!(
            fresh.is_none(),
            "tests/tables.cases: '{table} | {name}' is listed twice"
        );
    }
    let runs: Vec<(Case, Run)> = std::thread::scope(|scope| {
        let chunks: Vec<_> = all
            .chunks(all.len().div_ceil(8))
            .enumerate()
            .map(|(c, chunk)| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .enumerate()
                        .map(|(i, case)| (case.clone(), run(case, c * 1000 + i)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        chunks
            .into_iter()
            .flat_map(|h| h.join().expect("a chunk runs"))
            .collect()
    });
    let root = support::sources::root();
    // An ADR in force for a decided case: its file under docs/adr/, its status line accepted.
    let accepted = |adr: &str| {
        !adr.contains('/')
            && fs::read_to_string(root.join(format!("docs/adr/{adr}.md"))).is_ok_and(|text| {
                text.lines()
                    .find(|l| l.starts_with("- **Status:**"))
                    .is_some_and(|l| l.contains("🟢"))
            })
    };
    let mut problems = Vec::new();
    for (case, run) in &runs {
        let table = case.table.trim_end_matches(".txt");
        let entry = listed.remove(&(table.to_owned(), case.name.clone()));
        let rule = listed_rule(case);
        let verdict = Verdict {
            table,
            name: &case.name,
            rule: &rule,
            pass: case.pass,
            agrees: run.agrees,
        };
        let exists = |ticket: &str| root.join(ticket).is_file();
        let status = entry.as_ref().map(|(_, status)| status.as_str());
        let (code, err) = (run.output.status.code(), stderr(&run.output));
        let decided = [
            decided_pass(case, status, code, &stdout(&run.output)),
            decided_refusal(status, code, &err),
            decided_floor(status, code, &err),
        ];
        for problem in decided.into_iter().flatten() {
            problems.push(format!("{table} | {}: {problem}", case.name));
        }
        for problem in judge(&verdict, entry, &exists, &accepted) {
            problems.push(if problem.ends_with("does not agree") {
                format!(
                    "{problem}: exit {:?}\n      stdout: {}\n      stderr: {}",
                    run.output.status.code(),
                    stdout(&run.output).trim().replace('\n', "\n              "),
                    stderr(&run.output).trim().lines().last().unwrap_or("")
                )
            } else {
                problem
            });
        }
    }
    for ((table, name), _) in listed {
        problems.push(format!(
            "{table} | {name}: tests/tables.cases names no case of the copies"
        ));
    }
    assert!(
        problems.is_empty(),
        "{} problem(s):\n  {}",
        problems.len(),
        problems.join("\n  ")
    );
}

#[test]
fn a_decided_passing_case_still_exits_0_without_a_finding_of_its_area() {
    let case = Case {
        table: "check-devcontainer.txt",
        rule: None,
        pass: true,
        field: "devcontainer/check:passed @ 2".to_owned(),
        name: "n".to_owned(),
        steps: Vec::new(),
    };
    let status = format!("decided by {UNPRINTED_PASS} r");
    let decided = Some(status.as_str());
    assert_eq!(decided_pass(&case, decided, Some(0), ""), None);
    assert!(decided_pass(&case, decided, Some(1), "").is_some());
    let found = "a.json: devcontainer/lock: m [devcontainer/lock:tag]";
    assert!(decided_pass(&case, decided, Some(0), found).is_some());
    // Another case, one not decided, or one another ADR decides, as one it refuses, is the
    // judge's alone.
    assert_eq!(decided_pass(&case, None, Some(1), ""), None);
    let refused = format!("decided by {}-{} r", "API", "x-y");
    assert_eq!(decided_pass(&case, Some(&refused), Some(2), ""), None);
    let failing = Case {
        pass: false,
        ..case.clone()
    };
    assert_eq!(decided_pass(&failing, decided, Some(1), found), None);
    let keyed = Case {
        field: "devcontainer/lock:tag".to_owned(),
        ..case
    };
    assert_eq!(decided_pass(&keyed, decided, Some(1), found), None);
}

#[test]
fn a_refused_case_still_exits_2_with_the_key_its_line_names() {
    let status =
        format!("decided by {REFUSED} nuc refuses it as config/toml:missing, before a rule");
    let decided = Some(status.as_str());
    let err = "nuc: nuc.toml: not found — m [config/toml:missing]\n";
    assert_eq!(decided_refusal(decided, Some(2), err), None);
    assert!(decided_refusal(decided, Some(0), "").is_some());
    assert!(decided_refusal(decided, Some(2), "nuc: m [config/toml:old]\n").is_some());
    let keyless = format!("decided by {REFUSED} nuc refuses it");
    assert!(decided_refusal(Some(&keyless), Some(2), err).is_some());
    // A case another ADR decides, or none, is not held here.
    let other = format!("decided by {UNPRINTED_PASS} r");
    assert_eq!(decided_refusal(Some(&other), Some(0), ""), None);
    assert_eq!(decided_refusal(None, Some(1), ""), None);
}

#[test]
fn a_case_refused_by_the_floor_still_exits_2_with_its_key() {
    let status = format!("decided by {FLOOR} the tree holds the runner, check/run:floor");
    let decided = Some(status.as_str());
    let err = format!("nuc: scripts/check-all.sh: m — not decided {FLOOR_KEY}\n");
    assert_eq!(decided_floor(decided, Some(2), &err), None);
    assert!(decided_floor(decided, Some(1), &err).is_some());
    assert!(decided_floor(decided, Some(2), "nuc: m [config/toml:old]\n").is_some());
    // A line of that ADR that names no refusal, another ADR's, or none, is not held here.
    let unrefused = format!("decided by {FLOOR} the link names the runner");
    assert_eq!(decided_floor(Some(&unrefused), Some(1), ""), None);
    let other = format!("decided by {UNPRINTED_PASS} r");
    assert_eq!(decided_floor(Some(&other), Some(0), ""), None);
    assert_eq!(decided_floor(None, Some(1), ""), None);
}

#[test]
fn a_case_is_judged_against_its_line_as_the_decision_asks() {
    let ticket = "docs/plan/x/01-y.md";
    // Cargo.toml exists, so that only the prefix refuses it as a ticket.
    let exists = |t: &str| t == ticket || t == "Cargo.toml";
    let adr = format!("{}-{}", "API", "x-y");
    let in_force = |a: &str| a == adr;
    let pending = format!("pending {ticket}");
    let case = |rule, agrees| Verdict {
        table: "t",
        name: "n",
        rule,
        pass: false,
        agrees,
    };
    let line = |rule: &str, status: &str| Some((rule.to_owned(), status.to_owned()));
    // Agreeing and unlisted, not agreeing and pending on a ticket that exists, or not ported: none.
    assert!(judge(&case("docs/a", true), None, &exists, &in_force).is_empty());
    assert!(
        judge(
            &case("docs/a", false),
            line("docs/a", &pending),
            &exists,
            &in_force
        )
        .is_empty()
    );
    assert!(
        judge(
            &case("shell/root", false),
            line("shell/root", "not ported r"),
            &exists,
            &in_force
        )
        .is_empty()
    );
    // Three failures of the decision's Enforcement, and the rest of the list's rules; a line that
    // names no case is held by the loop over the lines left, a copy's byte by the pin's test.
    let problem = |c: Verdict, e, needle: &str| {
        let found = judge(&c, e, &exists, &in_force);
        assert!(
            found.iter().any(|p| p.contains(needle)),
            "{needle}: {found:?}"
        );
    };
    problem(case("docs/a", false), None, "does not agree");
    problem(case("docs/a", true), line("docs/a", &pending), "agrees now");
    problem(
        case("docs/a", false),
        line("docs/a", "pending docs/plan/x/02-gone.md"),
        "no ticket under docs/plan/",
    );
    problem(
        case("docs/a", false),
        line("docs/a", "pending Cargo.toml"),
        "no ticket under docs/plan/",
    );
    problem(
        case("docs/a", false),
        line("docs/b", &pending),
        "listed under docs/b",
    );
    problem(
        case("docs/a", false),
        line("docs/a", "not ported r"),
        "is a rule nuc ports",
    );
    problem(case("shell/root", false), None, "does not agree");
    problem(
        case("shell/root", false),
        line("shell/root", &pending),
        "stands only as not ported",
    );
    problem(case("docs/a", false), line("docs/a", "later"), "neither");
    // A case an ADR in force decides otherwise: listed with that ADR and why, while it does not
    // agree and the ADR is accepted.
    let decided = format!("decided by {adr} it says so");
    assert!(
        judge(
            &case("docs/a", false),
            line("docs/a", &decided),
            &exists,
            &in_force
        )
        .is_empty()
    );
    problem(case("docs/a", true), line("docs/a", &decided), "agrees now");
    problem(
        case("docs/a", false),
        line("docs/a", &format!("decided by {adr}")),
        "gives no reason",
    );
    problem(
        case("docs/a", false),
        line("docs/a", &format!("decided by {}-{} r", "API", "gone-away")),
        "no accepted ADR",
    );
}

#[test]
fn the_notation_and_the_matching_read_as_the_template_reads_them() {
    assert_eq!(
        hyphens("SEC:a-rule and NUC:b xSEC:c AB:1 A:b ABCDEF:g"),
        // Assembled, so that the gate's bash checks read no reference here.
        format!("{0}-a-rule and NUC-b x{0}:c AB-1 A:b ABCDEF:g", "SEC")
    );
    assert_eq!(
        hyphens("docs/adr-identifiers:taken @ OPS:old-rule.md"),
        format!("docs/adr-identifiers:taken @ {}-old-rule.md", "OPS")
    );
    let out = "docs/a-rule-two.md: x: docs/a-rule.md names 12 and 2 [docs/x:why]";
    assert!(holds(out, "docs/x:why @ docs/a-rule.md @ 2"));
    assert!(!holds(out, "docs/x:why @ 2 @ docs/a-rule.md"));
    assert!(holds(out, "!docs/x:why @ 2 @ docs/a-rule.md"));
    assert!(!holds(out, "docs/x:other"));
    assert!(holds(out, "-"));
    assert_eq!(table_text("a\\nb <prose 7>"), "a\nb word wo");
    assert_eq!(unescape("a\\nb\\\\n"), "a\nb\\n");
}

#[test]
fn a_line_that_is_no_case_stops_the_read_naming_it_and_a_blank_line_is_a_comment() {
    let shell = "# a comment\n\n   \n  # an indented comment\npass | - | a case | -\n";
    let read = cases("check-shell.txt", shell).expect("blank lines and comments pass");
    assert_eq!(read.len(), 1);
    let stray = format!("{shell}pass - a case without its bars\n");
    assert_eq!(
        cases("check-shell.txt", &stray).map(|c| c.len()),
        Err(
            "fixture table tests/tables/check-shell.txt:6: a line that is no row, blank, or \
             comment: pass - a case without its bars"
                .to_owned()
        )
    );
    // A record row's first field is its rule; a glossary line stands only in the plain-rules table.
    let record = "docs/links | pass | - | a case | -\nall | pass | - | another | -\n";
    assert_eq!(
        cases("check-docs-record.txt", record).map(|c| c.len()),
        Ok(2)
    );
    let host = "github/check-lists | pass | - | a case | -\n";
    assert_eq!(cases("check-github.txt", host).map(|c| c.len()), Ok(1));
    assert!(cases("check-docs-record.txt", host).is_err());
    let wrong = "docs/Links | pass | - | a case | -\n";
    assert!(cases("check-docs-record.txt", wrong).is_err());
    let glossary = "= hook | - **Hook** — a git hook.\npass | - | a case | -\n";
    assert_eq!(cases("plain-rules.txt", glossary).map(|c| c.len()), Ok(1));
    assert!(cases("check-hooks.txt", glossary).is_err());
}
