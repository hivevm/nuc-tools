//! git under a cleared environment. Q-9
//! Verifies: SEC-git-transport-on-users-route
//!
//! `nuc hook` decides on the repository it runs in as well, and does not decide where git hands it
//! another git directory.
//!
//! With `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, and `GIT_CONFIG_PARAMETERS` pointing at a
//! decoy repository, `nuc` reports on the repository it runs in and leaves the decoy untouched.
//! A git stand-in, first on the `PATH`, records the environment and the arguments `nuc` gives git:
//! nothing outside the allowlist, `-C` on every call, and each key of `git_cli.neutralized`.
//! A second stand-in passes each call on to git: every diff of every sensor carries the guards, and
//! no command the repository's configuration names runs.

mod support;

use std::process::Output;

use support::{CONFIG, Fixture, README, snapshot, stderr, stdout};

/// `nuc check` in the fixture, with the parent's environment and the decoy variables set, as an
/// inherited environment would carry them, and the tests' `HOME` over the parent's
/// (TEST-fixtures-keep-own-home).
fn check_with_decoy(fixture: &Fixture, decoy: &Fixture) -> Output {
    let git_dir = decoy.root().join(".git");
    support::nuc_with_parent_env()
        .current_dir(fixture.root())
        .arg("check")
        .env("HOME", support::home())
        .env("GIT_DIR", &git_dir)
        .env("GIT_WORK_TREE", decoy.root())
        .env("GIT_INDEX_FILE", git_dir.join("index"))
        .env(
            "GIT_CONFIG_PARAMETERS",
            "'core.hooksPath'='/nonexistent-decoy-hooks'",
        )
        .output()
        .expect("nuc runs")
}

#[test]
fn a_decoy_in_the_environment_is_neither_read_nor_touched() {
    let target = Fixture::project("decoy-target", CONFIG, README);
    let decoy = Fixture::project("decoy", CONFIG, "no release line\n");
    let before = snapshot(decoy.root());
    let output = check_with_decoy(&target, &decoy);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let after = snapshot(decoy.root());
    assert!(
        after == before,
        "the decoy changed: {:?}",
        support::changed(&before, &after)
    );
}

#[test]
fn the_repository_run_in_is_the_one_reported() {
    let target = Fixture::project("decoy-reported", CONFIG, "no release line\n");
    let decoy = Fixture::project("decoy-clean", CONFIG, README);
    let before = snapshot(decoy.root());
    let output = check_with_decoy(&target, &decoy);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stdout(&output).starts_with("README.md: docs/template-release: "));
    let after = snapshot(decoy.root());
    assert!(
        after == before,
        "the decoy changed: {:?}",
        support::changed(&before, &after)
    );
}

/// `nuc hook pre-commit` in the fixture, with the decoy variables set as given and the tests'
/// `HOME` over the parent's.
fn hook_with(fixture: &Fixture, vars: &[(&str, std::ffi::OsString)]) -> Output {
    let mut command = support::nuc_with_parent_env();
    command
        .current_dir(fixture.root())
        .args(["hook", "pre-commit"])
        .env("HOME", support::home());
    for (key, value) in vars {
        command.env(key, value);
    }
    command.output().expect("nuc runs")
}

#[test]
fn nuc_hook_decides_on_the_repository_run_in_or_not_at_all() {
    // No nuc.toml, so every hook rule is on.
    let target = Fixture::new("decoy-hook");
    target.git(&["commit", "-q", "--allow-empty", "-m", "init"]);
    let decoy = Fixture::project("decoy-hook-decoy", CONFIG, README);
    decoy.git(&["switch", "-q", "-c", "feature"]);
    let git_dir = decoy.root().join(".git");
    let before = snapshot(decoy.root());
    // The index and the configuration of another repository: the hook still decides on its own.
    let output = hook_with(
        &target,
        &[
            ("GIT_INDEX_FILE", git_dir.join("index").into_os_string()),
            (
                "GIT_CONFIG_PARAMETERS",
                "'core.hooksPath'='/nonexistent-decoy-hooks'".into(),
            ),
        ],
    );
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stdout(&output).starts_with("refs/heads/main: hook/commit-on-main: "));
    // Another git directory: the decoy's branch would pass, so the hook does not decide.
    let output = hook_with(
        &target,
        &[
            ("GIT_DIR", git_dir.clone().into_os_string()),
            ("GIT_WORK_TREE", decoy.root().as_os_str().to_owned()),
        ],
    );
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("not decided"),
        "{}",
        stderr(&output)
    );
    let after = snapshot(decoy.root());
    assert!(
        after == before,
        "the decoy changed: {:?}",
        support::changed(&before, &after)
    );
}

#[cfg(unix)]
mod stand_in {
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    use super::support::{CONFIG, Fixture, README, sensor_of, stderr, stdout};

    const NEUTRALIZED: &str = include_str!("git_cli.neutralized");

    /// What `nuc` passes; and what `/bin/sh` adds to the environment of the commands it starts.
    const ALLOWED: &[&str] = &[
        "PATH",
        "HOME",
        "LC_ALL",
        "GIT_TERMINAL_PROMPT",
        "GIT_OPTIONAL_LOCKS",
    ];
    const SHELL_ADDED: &[&str] = &["PWD", "OLDPWD", "SHLVL", "_"];

    /// The separator the stand-in writes after each call, a line no environment or argument has.
    const END: &str = "--- end of call ---";

    /// A `git` in `dir` that answers `--version` as git 2.45.0 does, appends the environment and
    /// arguments of every other call beside itself, each call ended by [`END`], and answers
    /// `rev-parse --show-toplevel` with `root`.
    fn stand_in(dir: &Path, root: &Path) {
        let d = dir.display();
        let script = format!(
            "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo 'git version 2.45.0'; exit 0; }}\n{{ /usr/bin/env; printf '%s\\n' '{END}'; }} >> '{d}/env'\n{{ for arg in \"$@\"; do printf '%s\\n' \"$arg\"; done; printf '%s\\n' '{END}'; }} >> '{d}/args'\nprintf '%s\\n' '{}'\n",
            root.display()
        );
        let git = dir.join("git");
        crate::support::write_script(&git, &script);
    }

    /// What the stand-in wrote to `file`, one list of lines per call.
    fn calls(dir: &Path, file: &str) -> Vec<Vec<String>> {
        let text = fs::read_to_string(dir.join(file)).expect("the stand-in ran");
        let mut calls = vec![Vec::new()];
        for line in text.lines() {
            if line == END {
                calls.push(Vec::new());
            } else {
                calls
                    .last_mut()
                    .expect("one call is open")
                    .push(line.to_owned());
            }
        }
        calls.pop();
        calls
    }

    #[test]
    fn git_gets_the_allowlist_minus_c_and_every_neutralized_key() {
        let fixture = Fixture::project("stand-in", CONFIG, README);
        let bin = Fixture::new("stand-in-bin");
        stand_in(bin.root(), fixture.root());
        let path = format!(
            "{}:{}",
            bin.root().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let output = super::support::nuc_with_parent_env()
            .current_dir(fixture.root())
            .arg("check")
            .env("HOME", super::support::home())
            .env("PATH", path)
            .env("GIT_DIR", "/decoy")
            .env("CANARY_TOKEN", "do-not-pass")
            .output()
            .expect("nuc runs");
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

        let envs = calls(bin.root(), "env");
        let argses = calls(bin.root(), "args");
        assert!(!envs.is_empty(), "nuc made no git call");
        assert_eq!(envs.len(), argses.len());
        let keys: Vec<&str> = NEUTRALIZED
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect();
        assert!(!keys.is_empty());
        for (env, args) in envs.iter().zip(&argses) {
            for line in env {
                let name = line.split('=').next().unwrap_or_default();
                assert!(
                    ALLOWED.contains(&name) || SHELL_ADDED.contains(&name),
                    "git got '{name}', outside the allowlist, in the call {args:?}"
                );
            }
            for set in ["LC_ALL=C", "GIT_TERMINAL_PROMPT=0", "GIT_OPTIONAL_LOCKS=0"] {
                assert!(
                    env.iter().any(|line| line == set),
                    "git did not get {set}: {args:?}"
                );
            }
            assert_eq!(
                args.get(..2).map(|first| first.join(" ")).as_deref(),
                Some("--no-lazy-fetch -C"),
                "the call does not open with --no-lazy-fetch and -C: {args:?}"
            );
            for key in &keys {
                assert!(
                    args.windows(2)
                        .any(|pair| pair[0] == "-c" && pair[1] == *key),
                    "the call lacks -c {key}: {args:?}"
                );
            }
        }
    }

    /// The git on the `PATH`, as the tests find it.
    fn real_git() -> String {
        let out = Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .expect("sh runs")
            .stdout;
        String::from_utf8(out).expect("UTF-8").trim().to_owned()
    }

    /// A script that creates the canary wherever it runs, and passes its input or its first
    /// argument through, as a filter, a textconv driver, or a diff command of the repository would.
    fn bait(path: &Path, canary: &Path) -> String {
        let script = format!(
            "#!/bin/sh\ntouch '{}'\nif [ -n \"$1\" ]; then cat \"$1\"; else cat; fi\nexit 0\n",
            canary.display()
        );
        crate::support::write_script(path, &script);
        path.to_str().expect("UTF-8").to_owned()
    }

    /// The git command of a call, past `--no-lazy-fetch`, `-C`, and each `-c`, and whether the
    /// call names the repository by `-C`.
    fn command_of(args: &[String]) -> (Option<&str>, bool) {
        let mut repo = false;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--no-lazy-fetch" => {}
                "-C" => {
                    repo = true;
                    rest.next();
                }
                "-c" => {
                    rest.next();
                }
                command => return (Some(command), repo),
            }
        }
        (None, repo)
    }

    /// Whether a call shows a diff, which a driver of the repository could produce: a `diff`, a
    /// `diff-tree`, a `show`, or a `log` that shows patches or searches them.
    fn shows_a_diff(command: &str, args: &[String]) -> bool {
        match command {
            "diff" | "diff-tree" | "show" => true,
            "log" => args
                .iter()
                .any(|arg| arg == "-p" || arg == "--patch" || arg.starts_with("-G")),
            _ => false,
        }
    }

    /// Every sensor `nuc sense` ports, as it names them for a name it does not know.
    fn sensors(fixture: &Fixture) -> Vec<String> {
        let output = fixture.nuc(&["sense", "no-such-sensor"]);
        let text = stderr(&output);
        let list = text
            .split_once("it ports ")
            .and_then(|(_, rest)| rest.split_once(" — "))
            .map(|(list, _)| list)
            .unwrap_or_else(|| panic!("no list of sensors: {text}"));
        list.split(", ").map(str::to_owned).collect()
    }

    /// A repository whose configuration names a command for the diffs a sensor could start: a
    /// clean and a process filter, a textconv driver, and a diff command, all on the paths
    /// `*.txt`, which no commit changes, and `diff.submodule`, each the bait that creates the
    /// canary. An external diff, and a driver on a path whose hunks decide, under which a sensor is
    /// not decided, have their tests in `tests/contract.rs`. `feature` changes a file of rules, a
    /// test, a source, a backlog entry, a script an ADR binds by one of its checks, and the text
    /// of an ADR together with a source, and a commit follows.
    /// The working tree changes the file of rules and the script again, and
    /// has a path under the filter, older than the index, whose stat alone changed where `dirty`
    /// says so, on which binding-adrs is not decided.
    fn baited(dirty: bool) -> (Fixture, std::path::PathBuf) {
        let fixture = Fixture::project("stand-in-sensors", CONFIG, README);
        fixture
            .write(".gitattributes", "*.txt diff=bait filter=bait\n")
            .write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n")
            .write("tests/a_test.rs", "fn a() {}\n")
            .write("data.txt", "data\n")
            .write(
                "docs/ARCHITECTURE.md",
                "# A\n\n**Last design revision:** 2026-01-01, due after 9 changes.\n",
            )
            .write(
                "docs/adr/FIX-a-rule.md",
                "# FIX-a-rule: X\n\n- **Status:** 🟢 accepted\n- **Applies to:** `src/`\n",
            )
            .write(
                "docs/adr/FIX-b-rule.md",
                "# FIX-b-rule: Y\n\n- **Status:** 🟢 accepted\n- **Applies to:** the rule `a/b` of `scripts/check-a.sh`\n",
            )
            .write("scripts/check-a.sh", "x\n");
        set_mtime(
            &fixture.root().join("data.txt"),
            std::time::SystemTime::now() - std::time::Duration::from_secs(120),
        );
        fixture.commit("start");
        fixture.git(&["switch", "-q", "-c", "feature"]);
        fixture
            .write(
                "AGENTS.md",
                "# Agent Guide\n\n- The human decides.\n- The session should read it.\n",
            )
            .write("tests/a_test.rs", "#[ignore]\nfn a() {}\n")
            .write("src/a.rs", "a\n")
            .write("docs/backlog/an-entry.md", "# An entry\n")
            .write("scripts/check-a.sh", "x\ny\n")
            .write(
                "docs/adr/FIX-a-rule.md",
                "# FIX-a-rule: X2\n\n- **Status:** 🟢 accepted\n- **Applies to:** `src/`\n",
            )
            .commit("change");
        fixture.write("src/a.rs", "a\nb\n").commit("fix");
        fixture.write(
            "AGENTS.md",
            "# Agent Guide\n\n- The human decides.\n- The session should read it.\n- More.\n",
        );
        fixture.write("scripts/check-a.sh", "x\ny\nz\n");
        if dirty {
            // Its stat changed, its bytes not: git reads it again, through its filter where one
            // runs.
            set_mtime(
                &fixture.root().join("data.txt"),
                std::time::SystemTime::now() + std::time::Duration::from_secs(60),
            );
        }
        let canary = fixture.root().join(".git").join("canary");
        let script = bait(&fixture.root().join(".git").join("bait.sh"), &canary);
        for key in [
            "filter.bait.clean",
            "filter.bait.process",
            "diff.bait.textconv",
            "diff.bait.command",
        ] {
            fixture.git(&["config", key, &script]);
        }
        fixture.git(&["config", "diff.submodule", "log"]);
        (fixture, canary)
    }

    /// The file's modification time set to `at`.
    fn set_mtime(path: &Path, at: std::time::SystemTime) {
        fs::File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(at))
            .expect("the mtime is set");
    }

    /// A `git` in `dir` that appends the environment and the arguments of every call beside itself,
    /// each call ended by [`END`], and runs the real git with them; and the `PATH` that finds it
    /// first.
    fn recording_stand_in(dir: &Path) -> String {
        let d = dir.display();
        let git = dir.join("git");
        crate::support::write_script(
            &git,
            &format!(
                "#!/bin/sh\n{{ /usr/bin/env; printf '%s\\n' '{END}'; }} >> '{d}/env'\n{{ for arg in \"$@\"; do printf '%s\\n' \"$arg\"; done; printf '%s\\n' '{END}'; }} >> '{d}/args'\nexec '{}' \"$@\"\n",
                real_git()
            ),
        );
        format!("{d}:{}", std::env::var("PATH").unwrap_or_default())
    }

    /// The diff calls among `calls`, each checked: every call that names the repository carries
    /// each key of `git_cli.neutralized`, and every diff the guards.
    fn diffs_checked<'c>(run: &str, calls: &'c [Vec<String>]) -> Vec<&'c Vec<String>> {
        let keys: Vec<&str> = NEUTRALIZED
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect();
        let mut diffs = Vec::new();
        for call in calls {
            let (command, repo) = command_of(call);
            if !repo {
                continue;
            }
            for key in &keys {
                assert!(
                    call.windows(2)
                        .any(|pair| pair[0] == "-c" && pair[1] == *key),
                    "{run}: the call lacks -c {key}: {call:?}"
                );
            }
            if !command.is_some_and(|command| shows_a_diff(command, call)) {
                continue;
            }
            diffs.push(call);
            for guard in ["--no-ext-diff", "--no-textconv"] {
                assert!(
                    call.iter().any(|arg| arg == guard),
                    "{run}: the diff lacks {guard}: {call:?}"
                );
            }
        }
        diffs
    }

    /// A sensor, its arguments, and the diffs it must start.
    type Run<'a> = (&'a str, &'a [&'a str], &'a [(&'a str, &'a str)]);

    /// Every diff of every sensor carries the guards, with a head and on the working tree, and no
    /// command the repository's configuration names runs. The stand-in records each call and runs
    /// the real git, so that a guard missing from a call runs the bait, and the canary is created.
    /// Verifies: SEC-repository-commands-neutralized-in-submodules
    #[test]
    fn every_diff_of_every_sensor_carries_the_guards() {
        let (fixture, canary) = baited(true);
        let bin = Fixture::new("stand-in-sensors-bin");
        let path = recording_stand_in(bin.root());
        // Each sensor, and each that reads a change with a head and on the working tree, with the
        // diffs it must start: the command, and an argument that starts as given. Together they
        // are every call site of a diff in `shell::sense`.
        let name_and_hunks: &[(&str, &str)] = &[("diff", "--name-status"), ("diff", "-U0")];
        let runs: &[Run] = &[
            ("action-refs", &[], &[]),
            (
                "adr-text",
                &["main", "feature"],
                &[("diff-tree", "--name-status"), ("diff-tree", "-U0")],
            ),
            ("backlog", &[], &[("diff", "--diff-filter=A")]),
            (
                "binding-adrs",
                &["main", "feature"],
                &[("diff", "--name-only"), ("diff", "-U0")],
            ),
            // Refused before its diffs: the path under the filter is stat-dirty.
            ("binding-adrs", &["main"], &[]),
            ("plain-rules", &["main", "feature"], name_and_hunks),
            ("plain-rules", &["main"], name_and_hunks),
            ("plan-frontier", &[], &[]),
            (
                "review-binding",
                &["main", "feature"],
                &[("diff-tree", "-p"), ("diff-tree", "--name-only")],
            ),
            ("revision-due", &[], &[("log", "-G")]),
            ("tests-kept", &["main", "feature"], name_and_hunks),
            // They start no diff: rule-load runs the port of binding-adrs with --path, and
            // citations lists and reads the files as traceability/coverage does.
            ("work-measures", &[], &[]),
            ("release-notes", &[], &[]),
            ("citations", &[], &[]),
            ("rule-load", &[], &[]),
            // It reports nothing on a tree without .github/, and starts neither gh nor git.
            ("repo-settings", &[], &[]),
        ];
        for sensor in sensors(&fixture) {
            assert!(
                runs.iter().any(|(name, _, _)| *name == sensor),
                "the test runs no {sensor}"
            );
        }
        for (sensor, args, expected) in runs {
            let run = format!("{sensor} {args:?}");
            let _ = fs::remove_file(bin.root().join("args"));
            let output = fixture.nuc_with(
                &[("PATH", path.as_str())],
                &[&["sense", sensor][..], args].concat(),
            );
            let refused = *sensor == "binding-adrs" && args == &["main"];
            assert!(
                if refused {
                    output.status.code() == Some(2)
                        && stderr(&output).ends_with("[sense/binding-adrs:filter]\n")
                } else if *sensor == "repo-settings" {
                    output.status.code() == Some(0) && output.stdout.is_empty()
                } else {
                    matches!(output.status.code(), Some(0 | 1))
                },
                "{run}: {}",
                stderr(&output)
            );
            assert!(!canary.exists(), "{run} ran a command of the repository");
            let calls = calls(bin.root(), "args");
            let diffs = diffs_checked(&run, &calls);
            for (command, start) in *expected {
                assert!(
                    diffs.iter().any(|call| {
                        command_of(call).0 == Some(*command)
                            && call.iter().any(|arg| arg.starts_with(start))
                    }),
                    "{run} started no {command} with {start}: {diffs:?}"
                );
            }
        }
    }

    /// On a working tree whose path under the filter is older than the index and unchanged,
    /// binding-adrs reads the change, and each diff of it that may read the working tree carries
    /// the keys that keep git from running the filter: the guard for a file touched after the
    /// check that refuses a stat-dirty one.
    /// Verifies: SEC-repository-commands-neutralized-in-submodules
    #[test]
    fn binding_adrs_on_a_clean_tree_neutralizes_the_filter_on_each_diff() {
        let (fixture, canary) = baited(false);
        let bin = Fixture::new("stand-in-clean-bin");
        let path = recording_stand_in(bin.root());
        let output = fixture.nuc_with(
            &[("PATH", path.as_str())],
            &["sense", "binding-adrs", "main"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(
            !canary.exists(),
            "binding-adrs ran a command of the repository"
        );
        let calls = calls(bin.root(), "args");
        let diffs = diffs_checked("binding-adrs [\"main\"]", &calls);
        for start in ["--name-only", "-U0"] {
            let diff = diffs
                .iter()
                .find(|call| call.iter().any(|arg| arg == start))
                .unwrap_or_else(|| panic!("no diff with {start}: {diffs:?}"));
            for key in ["filter.bait.process=", "filter.bait.required=false"] {
                assert!(
                    diff.windows(2)
                        .any(|pair| pair[0] == "-c" && pair[1] == key),
                    "the diff with {start} lacks -c {key}: {diff:?}"
                );
            }
        }
    }

    /// Checks that each step among `calls` that switches, merges, rebases, fetches, or pushes
    /// leaves the submodules alone: `submodule.recurse` of the repository would have it check one
    /// out under its own configuration, behind the refusal of a submodule checked out.
    fn steps_leave_the_submodules_alone(calls: &[Vec<String>]) {
        let steps: Vec<&Vec<String>> = calls
            .iter()
            .filter(|call| {
                command_of(call).0.is_some_and(|command| {
                    ["switch", "merge", "rebase", "fetch", "push"].contains(&command)
                })
            })
            .collect();
        assert!(steps.len() >= 4, "too few steps: {steps:?}");
        for step in steps {
            assert!(
                step.windows(2)
                    .any(|pair| pair[0] == "-c" && pair[1] == "submodule.recurse=false"),
                "the step lacks -c submodule.recurse=false: {step:?}"
            );
        }
    }

    /// Whether a call allows a transport, a `protocol.<name>.allow` beside `protocol.allow=never`.
    fn allows(call: &[String]) -> bool {
        call.windows(2).any(|pair| {
            pair[0] == "-c" && pair[1].starts_with("protocol.") && pair[1] != "protocol.allow=never"
        })
    }

    /// Checks the environment of each call against its arguments: no variable outside the
    /// allowlist, and `SSH_AUTH_SOCK` beside it on the calls that allow a transport alone.
    fn transport_environments_checked(envs: &[Vec<String>], calls: &[Vec<String>]) {
        for (env, call) in envs.iter().zip(calls) {
            let names: Vec<&str> = env
                .iter()
                .map(|line| line.split('=').next().unwrap_or_default())
                .collect();
            for name in &names {
                assert!(
                    ALLOWED.contains(name)
                        || SHELL_ADDED.contains(name)
                        || *name == "SSH_AUTH_SOCK",
                    "git got '{name}', outside the allowlist, in the call {call:?}"
                );
            }
            assert_eq!(
                names.contains(&"SSH_AUTH_SOCK"),
                allows(call),
                "SSH_AUTH_SOCK is passed to the transport alone: {call:?}"
            );
        }
    }

    /// A repository with a ticket on `main`, pushed to a local bare remote beside it, and an
    /// identity of its own: what `nuc branch claim` claims on a remote.
    fn claimable(name: &str) -> Fixture {
        let checkout = Fixture::project(name, crate::support::branch::NO_RULES, README);
        checkout
            .write("docs/plan/s/01-first.md", "# Ticket: first\n")
            .commit("plan");
        checkout.git(&["config", "user.name", "Fixture"]);
        checkout.git(&["config", "user.email", "fixture@example.invalid"]);
        let origin = checkout.root().join(".git").join("origin.git");
        let origin = origin.to_str().expect("a UTF-8 path");
        checkout.git(&["init", "-q", "--bare", "-b", "main", origin]);
        checkout.git(&["remote", "add", "origin", origin]);
        checkout.git(&["push", "-q", "origin", "main"]);
        checkout
    }

    /// A diverged branch on a tree of `readme`, its head a hand-off commit: `nuc branch ready`
    /// asks git whether that commit is empty, a diff too.
    fn handed(name: &str, readme: &str) -> crate::support::branch::Diverged {
        let handed = crate::support::branch::Diverged::new(name, readme, false);
        let message = format!(
            "docs(handoff): the work\n\n- Measures: checks 1 s | review rounds 1 | repeats 0 | \
             tokens -\n\nReviewed-tree: {}",
            stdout(&handed.checkout.git(&["rev-parse", "HEAD^{tree}"])).trim()
        );
        handed
            .checkout
            .git(&["commit", "-q", "--allow-empty", "-m", &message]);
        handed
    }

    /// Every call of `nuc branch ready`, `nuc branch drop`, `nuc branch claim`, and `nuc check`
    /// carries each neutralized key, `protocol.allow=never` among them; only the fetches and the
    /// push of `nuc branch` allow a transport, the scheme of the remote's URL alone, `file` for a
    /// local path, and only they get `SSH_AUTH_SOCK` beside the allowlist. No call gets another
    /// variable of the parent. Where the configuration defines a hook, every call but the one that
    /// lists them turns it off. Every step that switches, merges, rebases, fetches, or pushes sets
    /// `submodule.recurse=false`.
    /// Verifies: SEC-git-transport-on-users-route
    #[test]
    fn only_the_fetch_of_nuc_branch_allows_the_remote_scheme() {
        let merged = crate::support::branch::Merged::new("stand-in-branch", README);
        let bin = Fixture::new("stand-in-branch-bin");
        let path = recording_stand_in(bin.root());
        let diverged = handed("stand-in-ready", README);
        diverged
            .checkout
            .git(&["config", "hook.canary.command", "touch canary"]);
        let handed = handed(
            "stand-in-ready-unreleased",
            "# Fixture\n\n- **Template release:** unreleased\n",
        );
        let claimable = claimable("stand-in-claim");
        for (fixture, args) in [
            (&merged.checkout, &["check"][..]),
            (&diverged.checkout, &["branch", "ready"]),
            (&handed.checkout, &["branch", "ready"]),
            (&merged.checkout, &["branch", "drop"]),
            (
                &claimable,
                &["branch", "claim", "docs/plan/s/01-first.md", "origin"],
            ),
        ] {
            let output = fixture.nuc_with(
                &[
                    ("PATH", path.as_str()),
                    ("SSH_AUTH_SOCK", "/nonexistent/agent"),
                    ("CANARY_TOKEN", "do-not-pass"),
                ],
                args,
            );
            assert_eq!(
                output.status.code(),
                Some(0),
                "{args:?}: {}",
                stderr(&output)
            );
        }
        let envs = calls(bin.root(), "env");
        let calls = calls(bin.root(), "args");
        assert_eq!(envs.len(), calls.len());
        diffs_checked("check, branch ready, branch drop, branch claim", &calls);
        // `nuc` names the root git gives, which resolves a link on the way: macOS keeps the
        // temporary directory behind one, `/var` to `/private/var`.
        let ready_roots = [
            diverged.checkout.root().display().to_string(),
            std::fs::canonicalize(diverged.checkout.root())
                .expect("the root resolves")
                .display()
                .to_string(),
        ];
        let ready_calls: Vec<&Vec<String>> = calls
            .iter()
            .filter(|call| {
                call.windows(2)
                    .any(|pair| pair[0] == "-C" && ready_roots.contains(&pair[1]))
            })
            .collect();
        assert!(!ready_calls.is_empty(), "branch ready made no git call");
        for call in ready_calls {
            let lists_hooks = call.iter().any(|arg| arg == r"^hook\..*\.command$");
            assert_eq!(
                call.windows(2)
                    .any(|pair| pair[0] == "-c" && pair[1] == "hook.canary.enabled=false"),
                !lists_hooks,
                "the call does not turn the configured hook off: {call:?}"
            );
        }
        transport_environments_checked(&envs, &calls);
        steps_leave_the_submodules_alone(&calls);
        let allowing: Vec<&Vec<String>> = calls.iter().filter(|call| allows(call)).collect();
        let commands: Vec<Option<&str>> = allowing.iter().map(|call| command_of(call).0).collect();
        assert_eq!(
            commands,
            [
                Some("fetch"),
                Some("fetch"),
                Some("fetch"),
                Some("fetch"),
                Some("push")
            ],
            "the calls that allow a transport: {allowing:?}"
        );
        for fetch in allowing {
            let allowed: Vec<&String> = fetch
                .windows(2)
                .filter(|pair| pair[0] == "-c" && pair[1].starts_with("protocol."))
                .map(|pair| &pair[1])
                .collect();
            assert_eq!(
                allowed,
                ["protocol.allow=never", "protocol.file.allow=always"],
                "{fetch:?}"
            );
        }
    }

    /// On a working tree with a submodule checked out, and one checked out within it, each with a
    /// filter of its own configuration and its paths older than its index, binding-adrs reads the
    /// change, and the diff that asks each submodule's status carries the keys that keep git from
    /// running the filter of either: git hands them to that status, the guard for a file touched
    /// there after the check.
    /// Verifies: SEC-repository-commands-neutralized-in-submodules
    #[test]
    fn binding_adrs_neutralizes_the_filters_of_nested_submodules_on_the_diff_of_their_status() {
        let readme = README;
        let inner = Fixture::project("stand-in-inner", CONFIG, readme);
        inner
            .write(".gitattributes", "*.txt filter=innerbait\n")
            .write("i.txt", "i\n")
            .commit("inner");
        let sub = Fixture::project("stand-in-sub", CONFIG, readme);
        sub.write(".gitattributes", "*.txt filter=subbait\n")
            .write("s.txt", "s\n")
            .commit("sub");
        let add = |to: &Fixture, from: &Fixture, at: &str| {
            let url = from.root().to_str().expect("UTF-8");
            let added = to.git(&[
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "-q",
                "add",
                url,
                at,
            ]);
            assert!(added.status.success(), "{}", stderr(&added));
        };
        add(&sub, &inner, "inner");
        sub.commit("inner added");
        let fixture = Fixture::project("stand-in-super", CONFIG, readme);
        add(&fixture, &sub, "sm");
        let updated = fixture.git(&[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "-q",
            "update",
            "--init",
            "--recursive",
        ]);
        assert!(updated.status.success(), "{}", stderr(&updated));
        fixture.commit("submodule");
        let canary = fixture.root().join(".git").join("canary");
        let script = bait(&fixture.root().join(".git").join("bait.sh"), &canary);
        for (dir, file, name) in [
            ("sm", "s.txt", "subbait"),
            ("sm/inner", "i.txt", "innerbait"),
        ] {
            let dir = fixture.root().join(dir);
            // Older than its index, which takes its stat before the filter is set.
            set_mtime(
                &dir.join(file),
                std::time::SystemTime::now() - std::time::Duration::from_secs(60),
            );
            super::support::git_in(&dir, &["update-index", "-q", "--refresh"]);
            for key in ["clean", "process"] {
                super::support::git_in(&dir, &["config", &format!("filter.{name}.{key}"), &script]);
            }
            super::support::git_in(
                &dir,
                &["config", &format!("filter.{name}.required"), "true"],
            );
        }
        fixture.write("README.md", &format!("{readme}\nMore.\n"));
        let bin = Fixture::new("stand-in-sub-bin");
        let path = recording_stand_in(bin.root());
        let output = fixture.nuc_with(
            &[("PATH", path.as_str())],
            &["sense", "binding-adrs", "HEAD"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(!canary.exists(), "binding-adrs ran a submodule's filter");
        let calls = calls(bin.root(), "args");
        let diffs = diffs_checked("binding-adrs [\"HEAD\"]", &calls);
        let diff = diffs
            .iter()
            .find(|call| call.iter().any(|arg| arg == "--name-only"))
            .unwrap_or_else(|| panic!("no diff with --name-only: {diffs:?}"));
        for name in ["subbait", "innerbait"] {
            for key in ["process=", "required=false"] {
                let key = format!("filter.{name}.{key}");
                assert!(
                    diff.windows(2)
                        .any(|pair| pair[0] == "-c" && pair[1] == key),
                    "the diff lacks -c {key}: {diff:?}"
                );
            }
        }
    }

    /// A git before 2.45.0, which refuses `--no-lazy-fetch` as an unknown option, gets no such
    /// option: it runs on a repository that names no promisor remote, and on one that does, the
    /// run is not decided and names the version `nuc` needs for it.
    /// Verifies: SEC-git-transport-on-users-route
    #[test]
    fn a_git_without_no_lazy_fetch_runs_only_where_no_object_is_fetched_lazily() {
        let fixture = Fixture::project("old-git", CONFIG, README);
        let bin = Fixture::new("old-git-bin");
        let real = String::from_utf8(
            Command::new("sh")
                .args(["-c", "command -v git"])
                .output()
                .expect("sh runs")
                .stdout,
        )
        .expect("UTF-8");
        let git = bin.root().join("git");
        crate::support::write_script(
            &git,
            &format!(
                "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo 'git version 2.43.0'; exit 0; }}\nfor arg in \"$@\"; do [ \"$arg\" = --no-lazy-fetch ] && {{ echo 'unknown option: --no-lazy-fetch' >&2; exit 129; }}; done\nexec '{}' \"$@\"\n",
                real.trim()
            ),
        );
        let path = format!(
            "{}:{}",
            bin.root().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let run = |args: &[&str]| {
            super::support::nuc_with_parent_env()
                .current_dir(fixture.root())
                .args(args)
                .env("HOME", super::support::home())
                .env("PATH", &path)
                .output()
                .expect("nuc runs")
        };
        let output = run(&["check"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        fixture.git(&["config", "remote.origin.promisor", "true"]);
        for args in [&["check"][..], &["sense", "revision-due"]] {
            let output = run(args);
            assert_eq!(output.status.code(), Some(2), "{args:?}");
            assert!(
                stderr(&output).contains("a partial clone")
                    && stderr(&output).contains("nuc needs git 2.45.0 or later"),
                "{args:?}: {}",
                stderr(&output)
            );
        }
    }

    /// A `git` in `dir` that runs the real git, but exits 128 for a call whose arguments contain
    /// `when`, after the real git's output where `after` says so, else at once; and the `PATH`
    /// that finds it first.
    fn failing_stand_in(dir: &Path, when: &str, after: bool) -> String {
        exiting_stand_in(dir, &format!("*' {when} '*"), after, 128)
    }

    /// A `git` in `dir` that runs the real git, but exits `code` for a call whose arguments, each
    /// set off by spaces, match the `case` pattern `pattern`, after the real git's output where
    /// `after` says so, else at once; and the `PATH` that finds it first.
    fn exiting_stand_in(dir: &Path, pattern: &str, after: bool, code: u8) -> String {
        let git = real_git();
        let fail = if after {
            format!("'{git}' \"$@\"; exit {code}")
        } else {
            format!("exit {code}")
        };
        scripted_stand_in(dir, &format!("case \" $* \" in {pattern}) {fail};; esac"))
    }

    /// A `git` in `dir` that runs `script` first and then the real git; and the `PATH` that finds
    /// it first.
    fn scripted_stand_in(dir: &Path, script: &str) -> String {
        let git = real_git();
        crate::support::write_script(
            &dir.join("git"),
            &format!("#!/bin/sh\n{script}\nexec '{git}' \"$@\"\n"),
        );
        format!(
            "{}:{}",
            dir.display(),
            std::env::var("PATH").unwrap_or_default()
        )
    }

    /// The two sensors that read the merges of main do not decide where git fails after it wrote
    /// the merges, which the bash would read as they stand, nor where `git merge-base` fails
    /// otherwise than by finding none, which the bash would read as no merge base, nor where
    /// `git rev-list` or `git log -1` fails, which the bash would read as nothing: each exits 2
    /// with its key `:git`, and writes nothing.
    /// Verifies: API-sensors-revision-due-departs
    #[test]
    fn the_merge_sensors_refuse_a_git_that_fails_where_the_bash_reads_on() {
        let fixture = Fixture::project("stand-in-merges", CONFIG, README);
        fixture.git(&["tag", "v0.1.0"]);
        fixture.git(&["switch", "-q", "-c", "b"]);
        fixture.write("b.txt", "b\n").commit("b");
        fixture.git(&["switch", "-q", "main"]);
        fixture.git(&["merge", "-q", "--no-ff", "-m", "Merge b", "b"]);
        for (when, after) in [
            ("--first-parent", true),
            ("merge-base", false),
            ("rev-list", false),
            ("-1", false),
        ] {
            let bin = Fixture::new("stand-in-merges-bin");
            let path = failing_stand_in(bin.root(), when, after);
            for key in ["[sense/work-measures:git]", "[sense/release-notes:git]"] {
                let sensor = sensor_of(key);
                let output = fixture.nuc_with(&[("PATH", path.as_str())], &["sense", sensor]);
                assert_eq!(output.status.code(), Some(2), "{when} {sensor}");
                assert!(output.stdout.is_empty(), "{when} {sensor}");
                assert!(
                    stderr(&output).trim_end().ends_with(key),
                    "{when} {sensor}: {}",
                    stderr(&output)
                );
            }
        }
    }

    /// The two sensors that read the merges of main read `git merge-base` as finding none only
    /// where it exits 1 without output: where it exits 1 after it wrote a commit, each exits 2 with
    /// its key `:git`, and writes nothing.
    /// Verifies: API-sensors-revision-due-departs
    #[test]
    fn the_merge_sensors_refuse_a_merge_base_that_exits_1_after_its_output() {
        let fixture = Fixture::project("stand-in-merge-base", CONFIG, README);
        fixture.git(&["tag", "v0.1.0"]);
        fixture.git(&["switch", "-q", "-c", "b"]);
        fixture.write("b.txt", "b\n").commit("b");
        fixture.git(&["switch", "-q", "main"]);
        fixture.git(&["merge", "-q", "--no-ff", "-m", "Merge b", "b"]);
        let bin = Fixture::new("stand-in-merge-base-bin");
        let path = exiting_stand_in(bin.root(), "*' merge-base '*", true, 1);
        for sensor in ["work-measures", "release-notes"] {
            let output = fixture.nuc_with(&[("PATH", path.as_str())], &["sense", sensor]);
            assert_eq!(
                output.status.code(),
                Some(2),
                "{sensor}: {}",
                stdout(&output)
            );
            assert!(output.stdout.is_empty(), "{sensor}");
            assert!(
                stderr(&output)
                    .trim_end()
                    .ends_with(&format!("[sense/{sensor}:git]")),
                "{sensor}: {}",
                stderr(&output)
            );
        }
    }

    /// The release notes read a tag beside `main` as the last release by `git rev-list --parents`
    /// and `git merge-base --is-ancestor`, and the list at it by `git ls-tree` and `git cat-file`.
    /// `--is-ancestor` that exits 1 without output finds the parent outside `HEAD`; any other
    /// failure of these calls is not decided: exit 2 with `[sense/release-notes:git]`, and nothing
    /// written.
    /// Verifies: API-release-notes-sum-the-budget
    #[test]
    fn release_notes_refuse_a_git_that_fails_where_they_find_the_release_or_the_list() {
        let fixture = Fixture::project("stand-in-notes-beside", CONFIG, README);
        fixture.write("docs/budget.txt", "1 a\n").commit("budget");
        fixture.git(&["switch", "-q", "-c", "release"]);
        fixture.write("v.txt", "v\n").commit("release");
        fixture.git(&["tag", "v0.2.0"]);
        fixture.git(&["switch", "-q", "main"]);
        let sensor = ["sense", "release-notes"];
        let output = fixture.nuc(&sensor);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(
            stdout(&output),
            "Release notes sensor: no merge since v0.2.0 — nothing to report.\n\
             Release notes sensor: no line of docs/budget.txt rose or entered since v0.2.0.\n"
        );
        let bin = Fixture::new("stand-in-notes-beside-bin");
        let path = exiting_stand_in(bin.root(), "*' --is-ancestor '*", false, 1);
        let output = fixture.nuc_with(&[("PATH", path.as_str())], &sensor);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(
            stdout(&output).starts_with("Release notes sensor: no tag v* is reachable from HEAD"),
            "{}",
            stdout(&output)
        );
        for (pattern, script) in [
            ("--is-ancestor", "exit 128"),
            ("--is-ancestor", "echo x; exit 1"),
            ("--parents", "exit 128"),
            ("ls-tree", "exit 128"),
            ("blob", "exit 128"),
            ("HEAD^{commit}", "exit 128"),
            ("refs/tags/v0.2.0^{commit}", "exit 128"),
        ] {
            let bin = Fixture::new("stand-in-notes-beside-bin");
            let path = scripted_stand_in(
                bin.root(),
                &format!("case \" $* \" in *' {pattern} '*) {script};; esac"),
            );
            let output = fixture.nuc_with(&[("PATH", path.as_str())], &sensor);
            assert_eq!(output.status.code(), Some(2), "{pattern} {script}");
            assert!(output.stdout.is_empty(), "{pattern} {script}");
            assert!(
                stderr(&output)
                    .trim_end()
                    .ends_with("[sense/release-notes:git]"),
                "{pattern} {script}: {}",
                stderr(&output)
            );
        }
    }

    /// review-binding reads the Status of an ADR from the commit of a correction and from the one
    /// before it: the template's correction of an accepted ADR with its line of the budget is not
    /// listed, and the same change to an ADR that was only proposed is.
    /// Verifies: API-sensors-revision-due-departs
    #[test]
    fn review_binding_reads_the_status_of_a_corrected_adr_from_the_commits() {
        for (status, listed) in [("🟢 accepted", false), ("🟡 proposed", true)] {
            let readme = README;
            let fixture = Fixture::project("corrected-adr", CONFIG, readme);
            let adr =
                |status: &str, text: &str| format!("# T\n\n- **Status:** {status}\n\n{text}\n");
            fixture
                .write("TEMPLATE-SETUP.md", "setup\n")
                .write("docs/adr/NUC-a.md", &adr(status, "We will."))
                .write("docs/budget.txt", "2 docs/adr/NUC-a.md\n")
                .commit("accepted");
            fixture.git(&["switch", "-q", "-c", "b"]);
            fixture
                .write(
                    "docs/adr/NUC-a.md",
                    &adr("🟢 accepted", "We will, corrected."),
                )
                .write("docs/budget.txt", "3 docs/adr/NUC-a.md\n")
                .commit("a correction");
            let output = fixture.nuc(&["sense", "review-binding"]);
            assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
            assert_eq!(
                stdout(&output).contains("mixing ADR text"),
                listed,
                "{status}: {}",
                stdout(&output)
            );
        }
    }

    /// review-binding passes the template's removal of an accepted `NUC-` ADR with its line of
    /// `docs/budget.txt`: no mixed commit is listed, the first headline counts no finding for it,
    /// and the sensor exits 0. A removal beside the correction of another ADR that keeps the
    /// removed ADR's line is listed.
    /// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
    #[test]
    fn review_binding_passes_the_template_s_removal_of_an_accepted_adr() {
        let adr = |text: &str| format!("# T\n\n- **Status:** 🟢 accepted\n\n{text}\n");
        for (list, listed) in [
            ("2 docs/adr/NUC-a.md\n", false),
            ("3 docs/adr/NUC-a.md\n5 docs/adr/NUC-r.md\n", true),
        ] {
            let fixture = Fixture::project("removed-adr", CONFIG, README);
            fixture
                .write("TEMPLATE-SETUP.md", "setup\n")
                .write("docs/adr/NUC-a.md", &adr("We will."))
                .write("docs/adr/NUC-r.md", &adr("We will."))
                .write(
                    "docs/budget.txt",
                    "2 docs/adr/NUC-a.md\n5 docs/adr/NUC-r.md\n",
                )
                .commit("accepted");
            fixture.git(&["switch", "-q", "-c", "b"]);
            fixture.git(&["rm", "-q", "docs/adr/NUC-r.md"]);
            if listed {
                fixture.write("docs/adr/NUC-a.md", &adr("We will, corrected."));
            }
            fixture.write("docs/budget.txt", list).commit("a removal");
            let output = fixture.nuc(&["sense", "review-binding"]);
            assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
            let out = stdout(&output);
            assert_eq!(out.contains("mixing ADR text"), listed, "{list}: {out}");
            if !listed {
                assert_eq!(out.lines().count(), 1, "{out}");
                assert!(
                    out.ends_with(
                        "bound only by a hand-off commit with the trailers Reviewed-tree and \
                         Reviewed-base (AGENTS.md, section 5).\n"
                    ),
                    "{out}"
                );
            }
        }
    }

    /// review-binding passes a take-up: on a derived tree, a commit that changes the base's
    /// `docs/adr/NUC-*.md` and `docs/adr/NUC.blobs` with `AGENTS.md` and a skill, and a commit of
    /// an own ADR and a source file whose message holds the line `ADR map:`. No mixed commit is
    /// listed, the first headline counts no finding, and the sensor exits 0. Without the line, the
    /// commit of an own ADR is listed.
    /// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
    #[test]
    fn review_binding_passes_a_take_up() {
        let adr = |text: &str| format!("# T\n\n- **Status:** 🟢 accepted\n\n{text}\n");
        let bound = "bound only by a hand-off commit with the trailers Reviewed-tree and \
                     Reviewed-base (AGENTS.md, section 5).\n";
        for (what, message, listed) in [
            ("the base", "", false),
            (
                "own, mapped",
                "docs: take up v0.20.0\n\nADR map:\nNUC-a API-o\n",
                false,
            ),
            (
                "own, unmapped",
                "docs: take up v0.20.0\n\nNUC-a API-o\n",
                true,
            ),
        ] {
            let fixture = Fixture::project("take-up", CONFIG, README);
            fixture
                .write("docs/adr/NUC-a.md", &adr("We will."))
                .write("docs/adr/NUC.blobs", "1 docs/adr/NUC-a.md\n")
                .write("docs/adr/API-o.md", &adr("We will."))
                .write("AGENTS.md", "# Agent Guide\n")
                .write(".agents/skills/review/SKILL.md", "# Review\n")
                .write("src/lib.rs", "\n")
                .commit("before");
            fixture.git(&["switch", "-q", "-c", "b"]);
            if message.is_empty() {
                fixture
                    .write("docs/adr/NUC-a.md", &adr("We will, taken up."))
                    .write("docs/adr/NUC.blobs", "2 docs/adr/NUC-a.md\n")
                    .write("AGENTS.md", "# Agent Guide\n\nTaken up.\n")
                    .write(".agents/skills/review/SKILL.md", "# Review\n\nTaken up.\n")
                    .commit("docs: take up v0.20.0");
            } else {
                fixture
                    .write("docs/adr/API-o.md", &adr("We will, cited anew."))
                    .write("src/lib.rs", "// cited anew\n")
                    .commit(message);
            }
            let output = fixture.nuc(&["sense", "review-binding"]);
            assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
            let out = stdout(&output);
            assert_eq!(out.contains("mixing ADR text"), listed, "{what}: {out}");
            if !listed {
                assert_eq!(out.lines().count(), 1, "{what}: {out}");
                assert!(out.ends_with(bound), "{what}: {out}");
            }
        }
    }

    /// review-binding reads `git rev-parse <commit>~1^{tree}` as naming nothing where it exits
    /// other than 0, whatever it wrote: a hand-off commit whose parent's tree git writes and then
    /// fails on is read as one that changes files, and binds nothing.
    /// Verifies: API-sensors-revision-due-departs
    #[test]
    fn review_binding_reads_a_parent_tree_git_fails_on_as_none() {
        let fixture = Fixture::project("stand-in-parent-tree", CONFIG, README);
        fixture.git(&["switch", "-q", "-c", "b"]);
        fixture.write("b.txt", "b\n").commit("b");
        let rev = |rev: &str| {
            stdout(&fixture.git(&["rev-parse", rev]))
                .trim_end()
                .to_owned()
        };
        let tree = format!("Reviewed-tree: {}", rev("HEAD^{tree}"));
        let base = format!("Reviewed-base: {}", rev("main"));
        fixture.git(&[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "docs(handoff): b",
            "--trailer",
            &tree,
            "--trailer",
            &base,
        ]);
        let output = fixture.nuc(&["sense", "review-binding"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(
            stdout(&output).contains("binds the review"),
            "{}",
            stdout(&output)
        );
        let bin = Fixture::new("stand-in-parent-tree-bin");
        let path = exiting_stand_in(bin.root(), "*'~1^{tree} '*", true, 1);
        let output = fixture.nuc_with(&[("PATH", path.as_str())], &["sense", "review-binding"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(
            stdout(&output).contains("changes files; a hand-off commit has an empty diff"),
            "{}",
            stdout(&output)
        );
    }

    /// revision-due passes its pathspecs to git after `--`, as its bash does: a git that refuses a
    /// call with the pathspec `:(exclude)docs` and no `--` before it leaves the report as it is.
    /// Verifies: API-sensors-revision-due-departs
    #[test]
    fn revision_due_sets_its_pathspecs_off_by_a_double_dash() {
        let fixture = Fixture::project("stand-in-pathspecs", CONFIG, README);
        fixture.write(
            "docs/ARCHITECTURE.md",
            "# A\n\n**Last design revision:** 2026-01-01, due after 9 changes.\n",
        );
        fixture.commit("overview");
        fixture.write("src/a.rs", "a\n").commit("work");
        let expected = fixture.nuc(&["sense", "revision-due"]);
        assert_eq!(expected.status.code(), Some(0), "{}", stderr(&expected));
        let bin = Fixture::new("stand-in-pathspecs-bin");
        let path = scripted_stand_in(
            bin.root(),
            "case \" $* \" in *' :(exclude)docs '*) case \" $* \" in *' -- '*) ;; *) exit 128;; \
             esac;; esac",
        );
        let output = fixture.nuc_with(&[("PATH", path.as_str())], &["sense", "revision-due"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), stdout(&expected));
    }

    /// Each sensor whose core asks git through the shell's one adapter names itself where git
    /// fails on a question of its core, which the shell asks of git nowhere else: exit 2, with its
    /// own key `:git`, and nothing written. So does each sensor whose shell asks git, where git
    /// fails on the call its report is read by.
    /// Verifies: API-sensors-revision-due-departs
    #[test]
    fn each_sensor_that_asks_git_names_itself_where_its_git_fails() {
        let revision = Fixture::project("stand-in-revision", CONFIG, README);
        revision.write(
            "docs/ARCHITECTURE.md",
            "# A\n\n**Last design revision:** 2026-01-01, due after 9 changes.\n",
        );
        revision.commit("overview");
        revision.write("src/a.rs", "a\n").commit("work");
        let adr = "# FIX-rule-x: X\n\n- **Status:** 🟢 accepted\n\n## Decision\n\nWe decide.\n";
        let plain = Fixture::project("stand-in-plain", CONFIG, README);
        plain.write("docs/adr/FIX-rule-x.md", adr).commit("rule");
        plain
            .write(
                "docs/adr/FIX-rule-x.md",
                &format!("{adr}\nThe human decides.\n"),
            )
            .commit("more");
        let review = Fixture::project("stand-in-review", CONFIG, README);
        review.write("a.txt", "a\n").commit("a");
        let backlog = Fixture::project("stand-in-backlog", CONFIG, README);
        backlog.write("docs/backlog/a.md", "# A\n").commit("entry");
        for (fixture, key, args, when) in [
            (
                &revision,
                "[sense/revision-due:git]",
                &[][..],
                "*' --no-merges '*",
            ),
            (
                &plain,
                "[sense/plain-rules:git]",
                &["HEAD~1", "HEAD"][..],
                "*' rev-list '*",
            ),
            (
                &plain,
                "[sense/adr-text:git]",
                &["HEAD~1", "HEAD"][..],
                "*' rev-list '*",
            ),
            (
                &review,
                "[sense/review-binding:git]",
                &["HEAD~1", "HEAD"][..],
                "*' rev-list '*",
            ),
            // The sensors whose shell asks git: a failure of the call the sensor reads by.
            (&backlog, "[sense/backlog:git]", &[][..], "*' ls-tree '*"),
            (
                &plain,
                "[sense/plan-frontier:git]",
                &[][..],
                "*' for-each-ref '*",
            ),
            (
                &plain,
                "[sense/tests-kept:git]",
                &["HEAD~1", "HEAD"][..],
                "*' --name-status '*",
            ),
            (
                &plain,
                "[sense/binding-adrs:git]",
                &["HEAD~1", "HEAD"][..],
                "*' diff '*' --name-only '*",
            ),
        ] {
            let sensor = sensor_of(key);
            let bin = Fixture::new("stand-in-sensors-bin");
            let path = exiting_stand_in(bin.root(), when, false, 128);
            let output = fixture.nuc_with(
                &[("PATH", path.as_str())],
                &[&["sense", sensor][..], args].concat(),
            );
            assert_eq!(
                output.status.code(),
                Some(2),
                "{sensor}: {}",
                stdout(&output)
            );
            assert!(output.stdout.is_empty(), "{sensor}");
            assert!(
                stderr(&output).trim_end().ends_with(key),
                "{sensor}: {}",
                stderr(&output)
            );
            // The same tree with the real git: the failure above is the stand-in's alone.
            let output = fixture.nuc(&[&["sense", sensor][..], args].concat());
            assert_eq!(
                output.status.code(),
                Some(0),
                "{sensor}: {}",
                stderr(&output)
            );
        }
    }
}
