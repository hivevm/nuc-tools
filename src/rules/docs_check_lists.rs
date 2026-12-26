//! Check 9 of the template's `scripts/check-docs.sh`: `scripts/check-all.sh` runs every script
//! under `scripts/`, by a `run` line, by the host loop, which finds the scripts of each
//! subdirectory of `scripts/host/` by their names, or on an `# On instruction:` line, of the runner
//! for a script of `scripts/`, of its own header for a host's. The workflows and the required
//! checks are the GitHub adapter's, which `github/check-lists` holds.
//!
//! The readings the rule shares with `github/check-lists` stand in `src/check_lists.rs`.

use super::{EARLIEST, Input, Inputs, Rule, read_lines};
use crate::bash;
use crate::check_lists::{CHECK_ALL, comment_value, finding_of, run_line_script, script_at};
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/check-lists";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    // The reasons after "orphan" are those of the workflows and the required checks the rule read
    // before v0.14.2: it reports them nowhere, and they stay known, since a key stays once listed.
    reasons: &[
        "absent",
        "runless",
        "orphan",
        "extra",
        "gate",
        "inline",
        "jobless",
        "matrix",
        "nomatrix",
        "nonworkflow",
        "ungated",
        "unnamed",
        "unreported",
        "unrun",
    ],
    explain: "scripts/check-all.sh runs every script under scripts/: by a 'run' line, a host's \
              script found by its name unless its header says '# On instruction:', or one named \
              on an '# On instruction:' line of check-all.sh. A script the runner does not run is \
              a check nobody runs. The workflows and the required checks are the host adapter's. \
              From template release v0.15.0, which ships no runner, a tree without it is run by \
              the list nuc carries, and the rule reports nothing there.",
    reads: &[Input::CheckLists],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

fn finding(reason: &'static str, file: &str, message: String) -> Finding {
    finding_of(RULE_ID, reason, file, message)
}

/// `check-all.sh` runs every script under `scripts/`, by a `run` line, by the host loop, or on an
/// `# On instruction:` line.
fn check(inputs: &Inputs) -> Vec<Finding> {
    // Without the runner, the list nuc carries runs the checks, and nothing is left to compare
    // (API-rules-read-list-without-scripts §2).
    if inputs.held_to_list() {
        return Vec::new();
    }
    let lists = &inputs.check_lists;
    let Some(all) = &lists.check_all else {
        return vec![finding(
            "absent",
            CHECK_ALL,
            "not found — the check lists cannot be compared".to_owned(),
        )];
    };
    let all_scripts: Vec<&[u8]> = read_lines(all)
        .into_iter()
        .filter_map(run_line_script)
        .collect();
    if all_scripts.is_empty() {
        return vec![finding(
            "runless",
            CHECK_ALL,
            "no 'run <label> <script>' invocations found — the check lists cannot be compared"
                .to_owned(),
        )];
    }
    let on_instruction: Vec<&[u8]> = bash::sed_lines(all)
        .filter_map(on_instruction_script)
        .collect();
    let mut found = Vec::new();
    for name in &lists.scripts {
        let s = format!("scripts/{name}");
        if s == CHECK_ALL {
            continue;
        }
        let runs = all_scripts.contains(&s.as_bytes()) || on_instruction.contains(&s.as_bytes());
        if !runs {
            found.push(finding("orphan", &s, format!(
                "{CHECK_ALL} does not run it — add a 'run' line, or name it on an '# On instruction:' line of {CHECK_ALL}"
            )));
        }
    }
    // The host loop finds a script by its name, a sensor only where its header does not say it
    // runs on instruction; a script it does not find is exempt where its header says so. No `run`
    // line names a script below `scripts/`.
    for host in &lists.hosts {
        if !host.runs() && !host.on_instruction {
            found.push(finding("orphan", &host.path, format!(
                "{CHECK_ALL} does not find it — name it test-, check-, or sensor-*.sh, or say in its header '# On instruction: <why>'"
            )));
        }
    }
    found
}

/// The script an `# On instruction:` line names, `scripts/[A-Za-z0-9._-]*\.sh`.
fn on_instruction_script(line: &[u8]) -> Option<&[u8]> {
    script_at(comment_value(line, b"On instruction:")?, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_lists::CheckLists;

    const ALL: &str = "#!/usr/bin/env bash\nrun \"Docs\" scripts/check-docs.sh\n";

    struct Tree {
        release: Option<crate::config::Version>,
        hosts: Vec<crate::host::Script>,
        all: Option<String>,
        scripts: Vec<String>,
    }

    impl Tree {
        fn new() -> Self {
            Self {
                release: Some(EARLIEST),
                hosts: Vec::new(),
                all: Some(ALL.to_owned()),
                scripts: vec!["check-all.sh".to_owned(), "check-docs.sh".to_owned()],
            }
        }

        fn messages(&self) -> Vec<String> {
            let inputs = Inputs {
                release: self.release,
                held: crate::rules::held_of(self.release, self.all.is_some()),
                check_lists: CheckLists {
                    check_all: self.all.clone().map(String::into_bytes),
                    scripts: self.scripts.clone(),
                    hosts: self.hosts.clone(),
                    ..CheckLists::default()
                },
                ..Inputs::default()
            };
            check(&inputs)
                .into_iter()
                .map(|f| format!("{}: {}", f.file, f.message))
                .collect()
        }
    }

    fn host(path: &str, on_instruction: bool) -> crate::host::Script {
        crate::host::Script {
            path: path.to_owned(),
            on_instruction,
        }
    }

    /// The workflows and the required checks are the adapter's: only a script the runner does
    /// not run fails.
    #[test]
    fn only_the_runner_is_held_to_the_scripts() {
        let mut tree = Tree::new();
        tree.all = Some(format!("{ALL}run \"Shell\" scripts/check-shell.sh\n"));
        tree.scripts.push("check-shell.sh".to_owned());
        tree.scripts.push("sensor-x.sh".to_owned());
        assert_eq!(
            tree.messages(),
            [
                "scripts/sensor-x.sh: scripts/check-all.sh does not run it — add a 'run' line, or name it on an '# On instruction:' line of scripts/check-all.sh"
            ]
        );
        tree.all = Some(format!(
            "{ALL}run \"Shell\" scripts/check-shell.sh\n# On instruction: scripts/sensor-x.sh\n"
        ));
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.all = None;
        assert_eq!(
            tree.messages(),
            ["scripts/check-all.sh: not found — the check lists cannot be compared"]
        );
        tree.all = Some("# no run line\n".to_owned());
        assert_eq!(
            tree.messages(),
            [
                "scripts/check-all.sh: no 'run <label> <script>' invocations found — the check lists cannot be compared"
            ]
        );
    }

    /// The host loop finds a host's script by its name, and one it does not find fails unless its
    /// header says it runs on instruction.
    #[test]
    fn a_host_s_script_the_loop_does_not_find_fails_unless_its_header_says_on_instruction() {
        let mut tree = Tree::new();
        tree.hosts = vec![
            host("scripts/host/a/check-a.sh", false),
            host("scripts/host/a/deploy.sh", false),
            host("scripts/host/a/notes.sh", true),
            host("scripts/host/a/sensor-a.sh", true),
            host("scripts/host/a/test-check-a.sh", false),
        ];
        assert_eq!(
            tree.messages(),
            [
                "scripts/host/a/deploy.sh: scripts/check-all.sh does not find it — name it test-, check-, or sensor-*.sh, or say in its header '# On instruction: <why>'"
            ]
        );
    }

    /// On a tree of v0.15.0 without the runner, the rule reports nothing, a script no list runs
    /// included, and so does one of `unreleased`, held to the newest list; with the runner it reads
    /// the runner as before, and on a tree of v0.14.5 without it, the runner is `absent`.
    /// Verifies: API-rules-read-list-without-scripts API-releases-from-v0-15-0
    #[test]
    fn without_the_runner_a_tree_of_v0_15_0_reports_nothing() {
        let absent = ["scripts/check-all.sh: not found — the check lists cannot be compared"];
        let release = Some(crate::rules::WITHOUT_SCRIPTS);
        let mut tree = Tree::new();
        tree.release = release;
        tree.all = None;
        tree.scripts = vec!["sensor-x.sh".to_owned()];
        assert_eq!(tree.messages(), Vec::<String>::new(), "{release:?}");
        tree.all = Some(ALL.to_owned());
        assert_eq!(
            tree.messages(),
            [
                "scripts/sensor-x.sh: scripts/check-all.sh does not run it — add a 'run' line, or name it on an '# On instruction:' line of scripts/check-all.sh"
            ],
            "{release:?}"
        );
        let mut tree = Tree::new();
        tree.release = Some(crate::rules::GATE_CI_STEP);
        tree.all = None;
        assert_eq!(tree.messages(), absent);
        tree.release = None;
        assert_eq!(tree.messages(), Vec::<String>::new());
    }
}
