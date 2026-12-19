//! The rule `docs/check-tables` of the template's `scripts/check-docs.sh` from v0.13.0 on: every
//! check whose text holds a rule key has a fixture table of its cases, and its self-test names one
//! on a line that is no comment, so that a port of the checks is held to the same cases. At v0.13.0
//! the checks are those of `scripts/`; from v0.13.1 on, those of each subdirectory of
//! `scripts/host/` as well. A tree of an earlier release has no such check.

use super::{CHECK_TABLES, HOST_ADAPTERS, Input, Inputs, Rule};
use crate::bash::is_space;
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/check-tables";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["absent", "untested", "unread"],
    explain: "Every check <dir>/check-<name>.sh but check-all.sh whose text holds a rule key, \
              '[<area>/<rule>:<reason>]', has a table <dir>/fixtures/check-<name>.txt or \
              check-<name>-*.txt, and its self-test <dir>/test-check-<name>.sh names one on a \
              line that is no comment. A port of the checks is then held to the same cases. The \
              directory is scripts/, and from template release v0.13.1 on also each subdirectory \
              of scripts/host/, a host's adapter. A check without a key, such as the one that runs \
              a project's toolchain, has no case a table could state. A check may be a symbolic \
              link. A table check-<name>-<more>.txt is not check-<name>'s where a longer-named \
              check owns it, as check-<name>-<more>.sh owns check-<name>-<more>.txt and \
              check-<name>-<more>-*.txt. From template release v0.13.0 on.",
    reads: &[Input::CheckTables, Input::Release],
    since: CHECK_TABLES,
    check: |inputs| check(inputs).into(),
};

/// The directory of the template's own checks, the one the rule reads at v0.13.0.
pub const SCRIPTS: &str = "scripts";

/// The local runner, which is no check with cases of its own, whatever its text holds.
pub const RUNNER: &str = "check-all";

/// What the shell reads for the rule: each directory of checks that holds one, `scripts` and, from
/// v0.13.1 on, each subdirectory of `scripts/host/`, in the order of the C locale.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Checks {
    pub dirs: Vec<ChecksDir>,
}

/// A directory of checks, as `tables_in_dir` of the bash reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChecksDir {
    /// The directory by its path from the root, such as `scripts` or `scripts/host/github`.
    pub dir: String,
    /// The name of each check `<dir>/check-*.sh`, a file or a symbolic link, without `.sh`, in
    /// the order of the C locale: all of them decide who owns a table.
    pub names: Vec<String>,
    /// Each check but the runner that is a file, a link followed, and whose text holds a rule key,
    /// in the order of `names`.
    pub keyed: Vec<Keyed>,
}

/// A check whose text holds a rule key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keyed {
    /// Its name, such as `check-docs`.
    pub name: String,
    /// Each table of its name that is a file, a link followed, by its path from the root:
    /// `<dir>/fixtures/<name>.txt`, then each `<dir>/fixtures/<name>-*.txt` in the order of the C
    /// locale, owned by a longer-named check or not.
    pub tables: Vec<String>,
    /// The text of its self-test `<dir>/test-<name>.sh`, where that is a file and the check has a
    /// table of its own; none otherwise.
    pub test: Option<Vec<u8>>,
}

/// Whether the text holds a rule key, `\[[a-z]+/[a-z-]+:[a-z]+\]` as `grep -E` in the C locale
/// finds it. The key spans no line, so the bytes are searched whole.
pub fn is_keyed(text: &[u8]) -> bool {
    let run = |at: usize, class: &dyn Fn(u8) -> bool| {
        text[at..].iter().take_while(|&&b| class(b)).count()
    };
    let lower = |b: u8| b.is_ascii_lowercase();
    let lower_or_dash = |b: u8| b.is_ascii_lowercase() || b == b'-';
    (0..text.len()).filter(|&i| text[i] == b'[').any(|i| {
        let mut at = i + 1;
        for (class, end) in [
            (&lower as &dyn Fn(u8) -> bool, b'/'),
            (&lower_or_dash, b':'),
            (&lower, b']'),
        ] {
            let len = run(at, class);
            if len == 0 || text.get(at + len) != Some(&end) {
                return false;
            }
            at += len + 1;
        }
        true
    })
}

/// The tables of the check `name` that no longer-named check of `names` owns, in their order: a
/// table `<name>-<more>.txt` is the check `<other>`'s where `<other>` starts with `<name>-` and the
/// table's name is `<other>` or starts with `<other>-`.
pub fn own_tables<'a>(name: &str, names: &[String], tables: &'a [String]) -> Vec<&'a String> {
    let longer = format!("{name}-");
    tables
        .iter()
        .filter(|table| {
            let file = table.rsplit('/').next().unwrap_or(table);
            let base = file.strip_suffix(".txt").unwrap_or(file);
            !names.iter().any(|other| {
                other.starts_with(&longer)
                    && (base == other
                        || base
                            .strip_prefix(other.as_str())
                            .is_some_and(|rest| rest.starts_with('-')))
            })
        })
        .collect()
}

/// Whether a line of the self-test that is no comment, as `grep -v '^[[:space:]]*#'` keeps it in
/// the C locale, names one of the tables, as `grep -qF` finds a fixed string in it.
fn names_a_table(test: &[u8], tables: &[&String]) -> bool {
    test.split(|&b| b == b'\n')
        .filter(|line| line.iter().find(|&&b| !is_space(b)) != Some(&b'#'))
        .any(|line| {
            tables
                .iter()
                .any(|table| line.windows(table.len()).any(|w| w == table.as_bytes()))
        })
}

fn finding(reason: &'static str, file: String, message: String) -> Finding {
    Finding {
        rule: RULE_ID,
        reason,
        file,
        line: None,
        message,
    }
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    if !inputs.carries_at_least(RULE.since) {
        return Vec::new();
    }
    // The checks of a host's adapter come with v0.13.1.
    let host = inputs.carries_at_least(HOST_ADAPTERS);
    let mut found = Vec::new();
    for dir in &inputs.check_tables.dirs {
        if dir.dir != SCRIPTS && !host {
            continue;
        }
        let path = &dir.dir;
        for keyed in &dir.keyed {
            let name = &keyed.name;
            let check = format!("{path}/{name}.sh");
            let test = format!("{path}/test-{name}.sh");
            let own = own_tables(name, &dir.names, &keyed.tables);
            if own.is_empty() {
                found.push(finding(
                    "absent",
                    check,
                    format!(
                        "no table {path}/fixtures/{name}.txt or {name}-*.txt holds its cases — a \
                         check with rule keys writes its cases into a table, so that a port of \
                         the checks is held to them (docs/CONVENTIONS.md)"
                    ),
                ));
            } else if let Some(text) = &keyed.test {
                if !names_a_table(text, &own) {
                    let tables: Vec<&str> = own.iter().map(|t| t.as_str()).collect();
                    found.push(finding(
                        "unread",
                        test,
                        format!(
                            "names no table of {check}, {}, on a line that is no comment — the \
                             self-test reads its cases from the table (docs/CONVENTIONS.md)",
                            tables.join(" ")
                        ),
                    ));
                }
            } else {
                found.push(finding(
                    "untested",
                    check,
                    format!("has a table, but no self-test {test} reads it"),
                ));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Version;

    #[test]
    fn a_rule_key_is_an_area_a_rule_and_a_reason_in_brackets() {
        for keyed in [
            "echo \"[x/rule:why]\"",
            "[docs/adr-refs:inactive]",
            "a [[x/y:z]]",
            "[a/-:b]",
        ] {
            assert!(is_keyed(keyed.as_bytes()), "{keyed}");
        }
        for unkeyed in [
            "make test",
            "[x/rule:why",
            "[X/rule:why]",
            "[x/rule:wh-y]",
            "[x-y/rule:why]",
            "[x/rule]",
            "[/rule:why]",
            "[x/:why]",
            "[x/rule:]",
            "[x/ru\nle:why]",
            "[x/r1:why]",
        ] {
            assert!(!is_keyed(unkeyed.as_bytes()), "{unkeyed}");
        }
    }

    #[test]
    fn a_longer_named_check_owns_its_tables() {
        let names: Vec<String> = ["check-x", "check-x-y"].map(str::to_owned).to_vec();
        let tables: Vec<String> = [
            "scripts/fixtures/check-x.txt",
            "scripts/fixtures/check-x-record.txt",
            "scripts/fixtures/check-x-y.txt",
            "scripts/fixtures/check-x-y-more.txt",
            "scripts/fixtures/check-x-yz.txt",
        ]
        .map(str::to_owned)
        .to_vec();
        assert_eq!(
            own_tables("check-x", &names, &tables),
            [&tables[0], &tables[1], &tables[4]]
        );
        assert_eq!(
            own_tables("check-x-y", &names, &tables[2..]),
            [&tables[2], &tables[3], &tables[4]]
        );
    }

    #[test]
    fn a_comment_line_names_no_table() {
        let tables = ["scripts/fixtures/check-x.txt".to_owned()];
        let own: Vec<&String> = tables.iter().collect();
        assert!(names_a_table(
            b"T=\"$R/scripts/fixtures/check-x.txt\"\n",
            &own
        ));
        assert!(names_a_table(
            b"# c\nrun scripts/fixtures/check-x.txt",
            &own
        ));
        assert!(!names_a_table(
            b"  # Inputs: scripts/fixtures/check-x.txt\n",
            &own
        ));
        assert!(!names_a_table(
            b"\r\t# scripts/fixtures/check-x.txt\n",
            &own
        ));
        assert!(!names_a_table(b"echo \"cases inline\"\n", &own));
        assert!(!names_a_table(b"", &own));
    }

    fn keyed(name: &str, tables: &[&str], test: Option<&str>) -> Keyed {
        Keyed {
            name: name.to_owned(),
            tables: tables.iter().map(|t| (*t).to_owned()).collect(),
            test: test.map(|t| t.as_bytes().to_vec()),
        }
    }

    fn inputs(release: Option<Version>, dirs: Vec<ChecksDir>) -> Inputs {
        Inputs {
            release,
            check_tables: Checks { dirs },
            ..Inputs::default()
        }
    }

    fn reasons(inputs: &Inputs) -> Vec<(&'static str, String, String)> {
        check(inputs)
            .into_iter()
            .map(|f| (f.reason, f.file, f.message))
            .collect()
    }

    #[test]
    fn a_keyed_check_without_a_table_its_self_test_or_a_line_that_names_it_fails() {
        let dir = ChecksDir {
            dir: SCRIPTS.to_owned(),
            names: ["check-a", "check-b", "check-c", "check-d"]
                .map(str::to_owned)
                .to_vec(),
            keyed: vec![
                keyed("check-a", &[], None),
                keyed("check-b", &["scripts/fixtures/check-b.txt"], None),
                keyed(
                    "check-c",
                    &[
                        "scripts/fixtures/check-c.txt",
                        "scripts/fixtures/check-c-more.txt",
                    ],
                    Some("# scripts/fixtures/check-c.txt\n"),
                ),
                keyed(
                    "check-d",
                    &["scripts/fixtures/check-d-record.txt"],
                    Some("T=scripts/fixtures/check-d-record.txt\n"),
                ),
            ],
        };
        let found = reasons(&inputs(Some(CHECK_TABLES), vec![dir]));
        assert_eq!(
            found,
            [
                (
                    "absent",
                    "scripts/check-a.sh".to_owned(),
                    "no table scripts/fixtures/check-a.txt or check-a-*.txt holds its cases — a \
                     check with rule keys writes its cases into a table, so that a port of the \
                     checks is held to them (docs/CONVENTIONS.md)"
                        .to_owned()
                ),
                (
                    "untested",
                    "scripts/check-b.sh".to_owned(),
                    "has a table, but no self-test scripts/test-check-b.sh reads it".to_owned()
                ),
                (
                    "unread",
                    "scripts/test-check-c.sh".to_owned(),
                    "names no table of scripts/check-c.sh, scripts/fixtures/check-c.txt \
                     scripts/fixtures/check-c-more.txt, on a line that is no comment — the \
                     self-test reads its cases from the table (docs/CONVENTIONS.md)"
                        .to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_host_s_checks_count_from_v0_13_1_on_and_no_check_before_v0_13_0() {
        let host = || ChecksDir {
            dir: "scripts/host/github".to_owned(),
            names: vec!["check-github".to_owned()],
            keyed: vec![keyed("check-github", &[], None)],
        };
        let absent = vec![(
            "absent",
            "scripts/host/github/check-github.sh".to_owned(),
            "no table scripts/host/github/fixtures/check-github.txt or check-github-*.txt holds \
             its cases — a check with rule keys writes its cases into a table, so that a port of \
             the checks is held to them (docs/CONVENTIONS.md)"
                .to_owned(),
        )];
        assert_eq!(reasons(&inputs(Some(HOST_ADAPTERS), vec![host()])), absent);
        assert_eq!(reasons(&inputs(None, vec![host()])), absent);
        assert!(reasons(&inputs(Some(CHECK_TABLES), vec![host()])).is_empty());
        let mine = ChecksDir {
            dir: SCRIPTS.to_owned(),
            names: vec!["check-x".to_owned()],
            keyed: vec![keyed("check-x", &[], None)],
        };
        assert!(reasons(&inputs(Some(Version(0, 12, 3)), vec![mine])).is_empty());
    }
}
