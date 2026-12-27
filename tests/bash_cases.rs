//! The unit tests held to the cases of the template's bash self-tests that keep them inline.
//!
//! Verifies: API-releases-from-v0-15-0
//!
//! The copies of the template's fixture tables hold the rules to the template's cases
//! (`tests/tables.rs`). A self-test that keeps its cases inline, without a table, has none, so a
//! rule's unit tests copy its cases instead, as the convention "A port copies the bash, quirks
//! included" of `docs/CONVENTIONS.md` asks. `tests/bash_cases.tsv`, the list kept beside this test,
//! names each case of such a self-test at the release that brings it, as its `expect` line writes
//! it, with the rule whose part of the bash it tries, or `-` and the reason no rule of `nuc`
//! decides it. At v0.16.0, the release of the copies, no self-test of a check `nuc` ports keeps its
//! cases inline without a table beside them, and the few `scripts/test-check-docs.sh` keeps, since
//! no row can hold them, are not listed here: the cases of `scripts/test-check-hooks.sh` stand in
//! its table `check-hooks.txt`, so the list and [`SCRIPTS`] are empty. A
//! unit test under `src/` that copies a case says so in a comment `// bash: <name>`. The test fails
//! on an `expect` line whose name it cannot read, on a case the list leaves out or a row whose case
//! the scripts lack, on a case of a rule no such comment in that rule's module names, and on a
//! comment that names no case of the list. A name the script assembles, as the one of a case inside
//! a loop, is listed and named as the script writes it. It fails as well on a list under
//! `tests/bash_cases/` frozen at a release before v0.16.0, the earliest `nuc` decides, whose cases
//! describe behaviour no tree reaches.

mod support;

use std::collections::BTreeSet;
use std::fs;

use nuc::config::Version;
use nuc::rules;
use support::sources::{root, rule_id, rule_modules, rust_files};

const LIST: &str = include_str!("bash_cases.tsv");

/// The self-tests whose cases the list holds, each with the release its case lines are frozen at.
/// Those lines stand under [`FROZEN`] as `<name without .sh>.<release>`: the scripts under
/// `scripts/` follow the release this repository carries, which `nuc` need not port.
const SCRIPTS: [(&str, &str); 0] = [];

/// The directory of the frozen case lines.
const FROZEN: &str = "tests/bash_cases";

/// What keeps each file of [`FROZEN`], given by its name, from being a list this test may hold: a
/// name that does not end in its release, `.v<major>-<minor>-<patch>`, or a release before the
/// earliest `nuc` decides, the first of `rules::RELEASES` (API-releases-from-v0-15-0).
fn frozen_too_early(names: &[String]) -> Vec<String> {
    let floor = rules::RELEASES[0];
    let mut found = Vec::new();
    for name in names {
        let release = name.rsplit_once(".v").and_then(|(_, release)| {
            let parts: Vec<u64> = release
                .split('-')
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?;
            let [major, minor, patch] = <[u64; 3]>::try_from(parts).ok()?;
            Some(Version(major, minor, patch))
        });
        match release {
            None => found.push(format!(
                "{FROZEN}/{name}: the name does not end in its release, '.v<major>-<minor>-<patch>'"
            )),
            Some(release) if release < floor => found.push(format!(
                "{FROZEN}/{name}: frozen at v{release}, before v{floor}, the earliest release nuc decides"
            )),
            Some(_) => {}
        }
    }
    found
}

/// The comment that names the case a unit test copies.
const NAMES: &str = "// bash: ";

/// A row of the list: the script, the case, and its rule, `None` for a case no rule decides.
#[derive(Debug, PartialEq, Eq)]
struct Row {
    script: String,
    case: String,
    rule: Option<String>,
}

/// The name of each case of a self-test, in order: the text between the quotes of each
/// `expect pass "<name>"` or `expect fail "<name>"` on a line, or of `expect 0` or `expect 1`, the
/// exit code a later self-test expects, or the first line that runs one of them with a name in
/// another form, which would drop out of the list and the comments alike.
fn cases(script: &str) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for (i, line) in script.lines().enumerate() {
        for run in ["expect pass", "expect fail", "expect 0", "expect 1"] {
            let Some(at) = line.find(run) else {
                continue;
            };
            let name = line[at + run.len()..]
                .strip_prefix(" \"")
                .and_then(|rest| rest.find('"').map(|end| &rest[..end]))
                .filter(|name| !name.ends_with('\\'));
            match name {
                Some(name) => found.push(name.to_owned()),
                None => return Err(format!("line {}: no name in double quotes: {line}", i + 1)),
            }
        }
    }
    Ok(found)
}

/// The rows of the list, without blank lines and `#` comments, or what makes a line no row.
fn rows(list: &str) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for (i, line) in list.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let row = match fields.as_slice() {
            [script, case, "-", reason] if !reason.trim().is_empty() => Row {
                script: (*script).to_owned(),
                case: (*case).to_owned(),
                rule: None,
            },
            [script, case, rule] if *rule != "-" => Row {
                script: (*script).to_owned(),
                case: (*case).to_owned(),
                rule: Some((*rule).to_owned()),
            },
            _ => {
                return Err(format!(
                    "line {}: not '<script>\\t<case>\\t<rule>' or '<script>\\t<case>\\t-\\t<reason>': {line}",
                    i + 1
                ));
            }
        };
        rows.push(row);
    }
    Ok(rows)
}

/// The case each `// bash: <name>` comment of the source names, with its line number.
fn named(source: &str) -> Vec<(usize, String)> {
    source
        .lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let name = line.trim_start().strip_prefix(NAMES)?;
            Some((i + 1, name.trim_end().to_owned()))
        })
        .collect()
}

/// A `// bash: <name>` comment: where it stands, the case it names, and the `RULE_ID` its module
/// declares, if any.
struct Comment {
    at: String,
    case: String,
    rule: Option<String>,
}

/// What keeps the list, the scripts, and the comments apart: each script given as its file name
/// and its cases.
fn problems(
    scripts: &[(&str, Vec<String>)],
    rows: &[Row],
    comments: &[Comment],
    rule_ids: &BTreeSet<String>,
) -> Vec<String> {
    let mut found = Vec::new();
    let listed: BTreeSet<(&str, &str)> = rows
        .iter()
        .map(|r| (r.script.as_str(), r.case.as_str()))
        .collect();
    let mut seen = BTreeSet::new();
    for row in rows {
        if !seen.insert((row.script.as_str(), row.case.as_str())) {
            found.push(format!("{}: '{}' is listed twice", row.script, row.case));
        }
    }
    let mut written = BTreeSet::new();
    for (script, cases) in scripts {
        for case in cases {
            written.insert((*script, case.as_str()));
            if !listed.contains(&(*script, case.as_str())) {
                found.push(format!("{script}: the case '{case}' is not in the list"));
            }
        }
    }
    let commented: BTreeSet<(&str, &str)> = comments
        .iter()
        .filter_map(|c| Some((c.rule.as_deref()?, c.case.as_str())))
        .collect();
    for row in rows {
        if !written.contains(&(row.script.as_str(), row.case.as_str())) {
            found.push(format!(
                "{}: the list names '{}', which the script lacks",
                row.script, row.case
            ));
        }
        let Some(rule) = &row.rule else {
            continue;
        };
        if !rule_ids.contains(rule) {
            found.push(format!(
                "{}: '{}' is listed for '{rule}', which is no rule of nuc",
                row.script, row.case
            ));
        } else if !commented.contains(&(rule.as_str(), row.case.as_str())) {
            found.push(format!(
                "{rule}: no unit test of the rule names the case '{}' of {} in a '{NAMES}<name>' comment",
                row.case, row.script
            ));
        }
    }
    let names: BTreeSet<&str> = rows.iter().map(|r| r.case.as_str()).collect();
    for c in comments {
        if !names.contains(c.case.as_str()) {
            found.push(format!("{}: names '{}', no case of the list", c.at, c.case));
        }
    }
    found
}

#[test]
fn each_case_of_a_rule_is_named_by_a_unit_test_that_copies_it() {
    let root = root();
    let scripts: Vec<(&str, Vec<String>)> = SCRIPTS
        .iter()
        .map(|(name, release)| {
            let frozen = format!("{}.{release}", name.trim_end_matches(".sh"));
            let text = fs::read_to_string(root.join(FROZEN).join(frozen))
                .expect("the self-test is readable");
            (
                *name,
                cases(&text).unwrap_or_else(|e| panic!("{name}: {e}")),
            )
        })
        .collect();
    let rows = rows(LIST).expect("the list is well formed");
    let files = rust_files(&root.join("src"), None);
    let rule_modules = rule_modules();
    let mut comments = Vec::new();
    let mut rule_ids = BTreeSet::new();
    for file in &files {
        let text = fs::read_to_string(file).expect("the source is readable");
        let shown = file
            .strip_prefix(root)
            .unwrap_or(file)
            .display()
            .to_string();
        let rule = rule_id(&text);
        if rule_modules.contains(file)
            && let Some(id) = &rule
        {
            rule_ids.insert(id.clone());
        }
        for (line, case) in named(&text) {
            comments.push(Comment {
                at: format!("{shown}:{line}"),
                case,
                rule: rule.clone(),
            });
        }
    }
    let found = problems(&scripts, &rows, &comments, &rule_ids);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn no_list_is_frozen_before_the_earliest_release_nuc_decides() {
    // Without a list, git keeps no directory of them.
    let Ok(dir) = fs::read_dir(root().join(FROZEN)) else {
        return;
    };
    let names: Vec<String> = dir
        .map(|entry| {
            entry
                .expect("the entry is readable")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let found = frozen_too_early(&names);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn a_list_frozen_before_v0_16_0_fails_naming_its_release() {
    let names = [
        "test-check-docs.v0-8-1",
        "test-check-hooks.v0-14-2",
        "test-check-x.v0-15-0",
        "test-check-x.v0-14-1",
        "test-check-x.v1-0-0",
        "test-check-x",
        "test-check-x.v0-11",
    ]
    .map(str::to_owned);
    assert_eq!(
        frozen_too_early(&names),
        [
            "tests/bash_cases/test-check-docs.v0-8-1: frozen at v0.8.1, before v0.16.0, \
             the earliest release nuc decides",
            "tests/bash_cases/test-check-hooks.v0-14-2: frozen at v0.14.2, before v0.16.0, \
             the earliest release nuc decides",
            "tests/bash_cases/test-check-x.v0-15-0: frozen at v0.15.0, before v0.16.0, \
             the earliest release nuc decides",
            "tests/bash_cases/test-check-x.v0-14-1: frozen at v0.14.1, before v0.16.0, \
             the earliest release nuc decides",
            "tests/bash_cases/test-check-x: the name does not end in its release, \
             '.v<major>-<minor>-<patch>'",
            "tests/bash_cases/test-check-x.v0-11: the name does not end in its release, \
             '.v<major>-<minor>-<patch>'",
        ]
    );
}

const SCRIPT: &str = "expect() {\n  local want=\"$1\"\n}\n\
                      expect pass \"a baseline\" \"$d\"\n\
                      GITHUB_BASE_REF=\"\" expect fail \"a case of ${x}\" \"$d\" \"needle\"\n\
                      # no case here\n";

fn row(case: &str, rule: Option<&str>) -> Row {
    Row {
        script: "t.sh".to_owned(),
        case: case.to_owned(),
        rule: rule.map(str::to_owned),
    }
}

fn ids() -> BTreeSet<String> {
    ["docs/a".to_owned()].into_iter().collect()
}

#[test]
fn a_case_name_is_read_as_the_expect_line_writes_it() {
    assert_eq!(
        cases(SCRIPT),
        Ok(vec!["a baseline".to_owned(), "a case of ${x}".to_owned()])
    );
    assert_eq!(
        cases(
            "GIT_CONFIG_COUNT=0 expect 0 \"by its exit\" \"$d\" \"a/b:c\"\nexpect 1 \"one\" \"$d\"\n"
        ),
        Ok(vec!["by its exit".to_owned(), "one".to_owned()])
    );
}

#[test]
fn a_name_in_another_form_is_refused() {
    for line in [
        "expect pass 'single' \"$d\"",
        "expect fail \\\n  \"continued\" \"$d\"",
        "expect pass \"a \\\"quoted\\\" name\" \"$d\"",
        "expect fail \"unclosed",
        "expect 1 'single' \"$d\"",
    ] {
        assert!(cases(line).is_err(), "{line}");
    }
}

#[test]
fn the_list_reads_a_rule_or_a_reason_and_refuses_anything_else() {
    let list = "# a comment\n\nt.sh\ta\tdocs/a\nt.sh\tb\t-\twhy\n";
    assert_eq!(
        rows(list),
        Ok(vec![row("a", Some("docs/a")), row("b", None)])
    );
    assert!(rows("t.sh\tb\t-\n").is_err());
    assert!(rows("t.sh\tb\n").is_err());
    assert!(rows("t.sh\tb\tdocs/a\twhy\n").is_err());
}

#[test]
fn a_comment_names_its_case_at_its_line() {
    let source = "fn f() {\n    // bash: a baseline\n    /// bash: no comment of this kind\n}\n";
    assert_eq!(named(source), [(2, "a baseline".to_owned())]);
}

#[test]
fn a_case_missing_from_the_list_or_from_the_unit_tests_is_found() {
    let scripts = [("t.sh", cases(SCRIPT).unwrap())];
    let comment = |n: &str, rule: &str| Comment {
        at: "src/x.rs:1".to_owned(),
        case: n.to_owned(),
        rule: Some(rule.to_owned()),
    };
    let all = [
        row("a baseline", None),
        row("a case of ${x}", Some("docs/a")),
    ];
    assert_eq!(
        problems(
            &scripts,
            &all,
            &[comment("a case of ${x}", "docs/a")],
            &ids()
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        problems(
            &scripts,
            &all[..1],
            &[comment("a case of ${x}", "docs/a")],
            &ids()
        ),
        [
            "t.sh: the case 'a case of ${x}' is not in the list",
            "src/x.rs:1: names 'a case of ${x}', no case of the list",
        ]
    );
    let missing = [
        "docs/a: no unit test of the rule names the case 'a case of ${x}' of t.sh in a '// bash: <name>' comment",
    ];
    assert_eq!(problems(&scripts, &all, &[], &ids()), missing);
    assert_eq!(
        problems(
            &scripts,
            &all,
            &[comment("a case of ${x}", "docs/b")],
            &ids()
        ),
        missing
    );
}

#[test]
fn a_row_the_scripts_lack_a_rule_nuc_lacks_and_a_row_twice_are_found() {
    let scripts = [("t.sh", cases(SCRIPT).unwrap())];
    let rows = [
        row("a baseline", None),
        row("a baseline", None),
        row("a case of ${x}", Some("docs/b")),
        row("gone", None),
    ];
    assert_eq!(
        problems(&scripts, &rows, &[], &ids()),
        [
            "t.sh: 'a baseline' is listed twice",
            "t.sh: 'a case of ${x}' is listed for 'docs/b', which is no rule of nuc",
            "t.sh: the list names 'gone', which the script lacks",
        ]
    );
}
