//! `nuc hook` and the reference shims, through git.
//! Verifies: API-command-line-and-check-keys API-hook-checks-without-runner
//! Verifies: API-releases-from-v0-15-0 API-toml-rules-and-hooks
//! Verifies: G-2 G-3 G-5 Q-1 Q-4 Q-7 Q-8 Q-9 Q-10 Q-11
//!
//! Each case builds a fixture repository whose hooks path is the repository's `shims/`, puts a
//! `nuc` on the `PATH` of the git command, the one cargo built or a stand-in that answers as told,
//! and runs a real `git commit` or `git merge`. The shim refuses every answer it does not name, a
//! one too old included, has `nuc gate` run the hook's check only on 3 and the documentation check
//! of `pre-commit` only on 4, by its label, and refuses a red or unrunnable check; `nuc hook`
//! refuses a commit and a merge on `main` and on a `feat/` branch at its ref, answers 4 on a commit
//! that concludes no merge, and runs no script itself, on a tree of a release before v0.14.2 as on
//! v0.14.2. Every shim stops with a `nuc` older than `nuc.toml` requires, on a panic, and where git
//! names no work tree, and decides with no bash on the `PATH`. Without `nuc` it refuses only what
//! would change `main`, and warns of the rest (G-5, Q-4). Without `nuc.toml` every `hook/` rule
//! that ports a bash hook is on, and `hook/push-fixups` is off; with one, its list governs and it
//! is read fail closed. Where it lists `hook/push-fixups`, on a tree of any release, `nuc hook
//! pre-push` refuses each fixup a branch bound for `main` carries, as the template's cases of
//! `check-fixups.txt` hold. A canary token in the environment and the git configuration shows in no
//! output and no file, and on Linux the network blocked changes nothing.

mod support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use support::{CONFIG, Fixture, NUC, README, cleared, snapshot, stderr, stdout};

/// The reference shims of this repository.
fn shims() -> PathBuf {
    support::sources::root().join("shims")
}

/// The `PATH` of the parent without any directory that holds a `nuc`, so that only the one a case
/// puts first is found, or none.
fn path_without_nuc() -> Vec<PathBuf> {
    std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter(|dir| !dir.join("nuc").exists() && !dir.join("nuc.exe").exists())
        .collect()
}

/// A `PATH` with `first` before the parent's directories that hold no `nuc`.
fn path_with(first: Option<&Path>) -> std::ffi::OsString {
    let dirs = first
        .map(Path::to_path_buf)
        .into_iter()
        .chain(path_without_nuc());
    std::env::join_paths(dirs).expect("the PATH joins")
}

/// The directory of the `nuc` cargo built.
fn built() -> PathBuf {
    Path::new(NUC)
        .parent()
        .expect("nuc has a directory")
        .to_path_buf()
}

/// A directory holding a stand-in `nuc` that runs the shell code, beside the fixture.
fn stand_in(fixture: &Fixture, code: &str) -> PathBuf {
    let dir = fixture.beside("bin");
    std::fs::create_dir_all(&dir).expect("the stand-in's directory");
    let path = dir.join("nuc");
    let script = format!("#!/bin/sh\n{code}\n");
    #[cfg(unix)]
    support::write_script(&path, &script);
    #[cfg(not(unix))]
    std::fs::write(&path, script).expect("the stand-in is written");
    dir
}

/// A fixture with one commit on `main` and the shims as its hooks.
fn shimmed(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "init"]);
    fixture.git(&[
        "config",
        "core.hooksPath",
        &shims().display().to_string().replace('\\', "/"),
    ]);
    fixture
}

/// A fixture with one commit on `main` and the shim of `hook` alone as its hooks, so that no other
/// shim answers for the git command that runs it.
fn shimmed_only(name: &str, hook: &str) -> Fixture {
    let fixture = shimmed(name);
    let dir = fixture.beside("hooks");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the hooks directory");
    // Written through a child where the mode is a bit, since git runs the copy at once
    // (support::write_script); fs::copy would hold it open in this process.
    #[cfg(unix)]
    support::write_script(
        &dir.join(hook),
        &std::fs::read_to_string(shims().join(hook)).expect("the shim reads"),
    );
    #[cfg(not(unix))]
    std::fs::copy(shims().join(hook), dir.join(hook)).expect("the shim is copied");
    fixture.git(&[
        "config",
        "core.hooksPath",
        &dir.display().to_string().replace('\\', "/"),
    ]);
    fixture
}

/// Give the fixture a runner, `scripts/check-all.sh`, whose list holds the stand-in checks it has,
/// each a script `nuc gate` runs as bash: `scripts/checks.sh` labelled `Checks`, and
/// `scripts/check-docs.sh` labelled as every template release labels the documentation check.
fn runner(fixture: &Fixture) {
    let mut text = String::from("#!/usr/bin/env bash\n");
    if fixture.root().join("scripts/checks.sh").is_file() {
        text.push_str("run \"Checks\" scripts/checks.sh\n");
    }
    if fixture.root().join("scripts/check-docs.sh").is_file() {
        text.push_str("run \"Documentation consistency\" scripts/check-docs.sh\n");
    }
    fixture.write("scripts/check-all.sh", &text);
}

/// Give the fixture a stand-in check, `scripts/checks.sh` on its runner's list, that prints a line
/// and exits as told.
fn checks(fixture: &Fixture, code: u8) {
    fixture.write(
        "scripts/checks.sh",
        &format!("#!/usr/bin/env bash\necho \"check output for the test\"\nexit {code}\n"),
    );
    runner(fixture);
}

/// A directory holding a stand-in `nuc` whose `nuc hook` runs the shell code, and whose `nuc gate`
/// is the one cargo built, so that the shim runs the checks as it would.
fn answering(fixture: &Fixture, code: &str) -> PathBuf {
    stand_in(
        fixture,
        &format!(
            "if [ \"$1\" = gate ]; then exec '{}' \"$@\"; fi\n{code}",
            NUC.replace('\\', "/")
        ),
    )
}

/// The output with each count of whole seconds of `nuc gate`'s report, `<n> s`, written `N s`,
/// since no test decides how long a check runs.
fn untimed(text: &str) -> String {
    regex::Regex::new(r"[0-9]+ s([;).])")
        .expect("a valid pattern")
        .replace_all(text, "N s$1")
        .into_owned()
}

/// A merge into `topic` stopped on a conflict, resolved and staged, as the template's self-test of
/// v0.11.0 builds it: from that release a `feat/` branch carries no merge commit.
fn conflicted(fixture: &Fixture) {
    conflicted_on(fixture, "topic");
}

/// A merge into the branch stopped on a conflict, resolved and staged.
fn conflicted_on(fixture: &Fixture, branch: &str) {
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write("f", "feature\n");
    fixture.git(&["add", "f"]);
    fixture.git(&["commit", "-q", "-m", "feature"]);
    fixture.git(&["switch", "-q", "-c", branch, "main"]);
    fixture.write("f", "other\n");
    fixture.git(&["add", "f"]);
    fixture.git(&["commit", "-q", "-m", "other"]);
    let merge = cleared(&mut Command::new("git"))
        .arg("-C")
        .arg(fixture.root())
        .arg("-c")
        .arg(format!("core.hooksPath={}", support::NULL_DEVICE))
        .args(["merge", "-q", "-m", "m", "feature"])
        .output()
        .expect("git runs");
    assert!(
        !merge.status.success(),
        "the merge did not stop on a conflict"
    );
    fixture.write("f", "resolved\n");
    fixture.git(&["add", "f"]);
}

/// git with `args` in the fixture, its hooks run, with `nuc` looked up in `first` before the rest
/// of the `PATH`, and the variables given.
fn git_hooked(
    fixture: &Fixture,
    first: Option<&Path>,
    vars: &[(&str, &str)],
    args: &[&str],
) -> Output {
    cleared(&mut Command::new("git"))
        .env("PATH", path_with(first))
        .envs(vars.iter().copied())
        .current_dir(fixture.root())
        .args(args)
        .output()
        .expect("git runs")
}

fn commit(fixture: &Fixture, first: Option<&Path>) -> Output {
    git_hooked(
        fixture,
        first,
        &[],
        &["commit", "-q", "--allow-empty", "-m", "x"],
    )
}

fn both(output: &Output) -> String {
    format!("{}{}", stdout(output), stderr(output))
}

#[test]
fn a_commit_on_main_is_refused_at_its_ref_and_one_on_a_branch_passes() {
    let fixture = shimmed("hooks-main");
    let output = commit(&fixture, Some(&built()));
    assert!(!output.status.success(), "a commit on main passed");
    assert!(
        both(&output).contains("refs/heads/main: hook/commit-on-main: the checkout is on 'main'"),
        "{}",
        both(&output)
    );
    assert!(both(&output).contains("git switch -c <name>"));
    fixture.git(&["switch", "-q", "-c", "feature"]);
    let output = commit(&fixture, Some(&built()));
    assert!(output.status.success(), "{}", both(&output));
}

#[test]
fn a_concluded_merge_runs_the_check_and_refuses_it_red() {
    for (code, passes) in [(0, true), (1, false)] {
        let fixture = shimmed(&format!("hooks-merge-{code}"));
        checks(&fixture, code);
        conflicted(&fixture);
        let output = git_hooked(
            &fixture,
            Some(&built()),
            &[],
            &["commit", "-q", "--no-edit"],
        );
        assert_eq!(output.status.success(), passes, "{}", both(&output));
        assert!(
            both(&output).contains("check output for the test"),
            "{}",
            both(&output)
        );
        if !passes {
            assert!(
                both(&output)
                    .contains("pre-commit: refused — the checks are red on the resolved merge")
                    && both(&output).contains("[hook/merge-checks:red]"),
                "{}",
                both(&output)
            );
        }
    }
}

#[test]
fn a_git_dir_handed_from_elsewhere_is_not_decided_and_a_linked_worktree_is() {
    // A repository on main whose git directory lies apart from its work tree, and the work tree
    // inside another repository on a branch, whose branch a hook must not decide on.
    let outer = Fixture::new("hooks-outer");
    outer.git(&["commit", "-q", "--allow-empty", "-m", "init"]);
    outer.git(&["switch", "-q", "-c", "feature"]);
    let inner = shimmed("hooks-separate");
    let work_tree = outer.root().join("wt");
    std::fs::create_dir_all(&work_tree).expect("the work tree");
    let git_dir = inner.root().join(".git").display().to_string();
    let output = git_hooked(
        &outer,
        Some(&built()),
        &[],
        &[
            "--git-dir",
            &git_dir,
            "--work-tree",
            &work_tree.display().to_string(),
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "x",
        ],
    );
    assert!(
        !output.status.success(),
        "a commit on main passed through another git directory"
    );
    assert!(both(&output).contains("not decided"), "{}", both(&output));

    let fixture = shimmed("hooks-worktree");
    let linked = fixture.beside("linked");
    fixture.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "feature",
        &linked.display().to_string(),
    ]);
    let output = cleared(&mut Command::new("git"))
        .env("PATH", path_with(Some(&built())))
        .current_dir(&linked)
        .args(["commit", "-q", "--allow-empty", "-m", "x"])
        .output()
        .expect("git runs");
    let _ = std::fs::remove_dir_all(&linked);
    assert!(output.status.success(), "{}", both(&output));
}

#[test]
fn every_shim_refuses_every_answer_it_does_not_name() {
    for hook in every_shim() {
        // Only the shim of pre-commit names 4, on which it runs the documentation check.
        let codes: &[u8] = if hook == "pre-commit" {
            &[1, 2, 101, 7]
        } else {
            &[1, 2, 101, 7, 4]
        };
        for &code in codes {
            let fixture = shimmed_only(&format!("hooks-answer-{hook}-{code}"), &hook);
            let args = trigger(&fixture, &hook);
            let bin = stand_in(&fixture, &format!("exit {code}"));
            let output = git_hooked(&fixture, Some(&bin), &[], args);
            assert!(!output.status.success(), "{hook} passed exit {code}");
            let _ = std::fs::remove_dir_all(bin);
        }
        let fixture = shimmed_only(&format!("hooks-answer-{hook}-0"), &hook);
        let args = trigger(&fixture, &hook);
        let bin = stand_in(&fixture, "exit 0");
        let output = git_hooked(&fixture, Some(&bin), &[], args);
        assert!(output.status.success(), "{hook}: {}", both(&output));
        let _ = std::fs::remove_dir_all(bin);
    }
}

#[test]
fn the_shim_runs_the_check_only_on_3_and_refuses_one_that_cannot_run() {
    let fixture = shimmed_only("hooks-run", "pre-commit");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    checks(&fixture, 0);
    let bin = stand_in(&fixture, "exit 0");
    let output = commit(&fixture, Some(&bin));
    assert!(output.status.success(), "{}", both(&output));
    assert!(
        !both(&output).contains("check output"),
        "the check ran on 0"
    );

    let bin = answering(&fixture, "exit 3");
    let output = commit(&fixture, Some(&bin));
    assert!(output.status.success(), "{}", both(&output));
    assert!(both(&output).contains("check output for the test"));

    std::fs::remove_file(fixture.root().join("scripts/check-all.sh")).expect("removed");
    let output = commit(&fixture, Some(&bin));
    assert!(!output.status.success(), "a check that cannot run passed");
    let _ = std::fs::remove_dir_all(bin);
}

#[test]
fn the_pre_commit_shim_runs_the_documentation_check_only_on_4() {
    let fixture = shimmed_only("hooks-run-docs", "pre-commit");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    checks(&fixture, 0);
    docs(&fixture, 0);
    let bin = answering(&fixture, "exit 4");
    let output = commit(&fixture, Some(&bin));
    assert!(output.status.success(), "{}", both(&output));
    assert!(both(&output).contains("docs output for the test"));
    assert!(
        !both(&output).contains("check output"),
        "the full check ran on 4"
    );

    docs(&fixture, 1);
    let output = commit(&fixture, Some(&bin));
    assert!(!output.status.success(), "a red documentation check passed");
    assert!(
        both(&output).contains(
            "pre-commit: refused — the documentation check is red, and the checks pass before a \
             commit (NUC-checks-are-bash §6)"
        ) && both(&output).contains("[hook/commit-docs:red]"),
        "{}",
        both(&output)
    );

    // On 3 the whole list runs, the documentation check among its lines, not that check alone.
    docs(&fixture, 0);
    let bin = answering(&fixture, "exit 3");
    let output = commit(&fixture, Some(&bin));
    assert!(output.status.success(), "{}", both(&output));
    assert!(
        both(&output).contains("ok: Checks (")
            && both(&output).contains("Documentation consistency"),
        "the list did not run on 3: {}",
        both(&output)
    );

    std::fs::remove_file(fixture.root().join("scripts/check-docs.sh")).expect("removed");
    let bin = answering(&fixture, "exit 4");
    let output = commit(&fixture, Some(&bin));
    assert!(
        !output.status.success(),
        "a documentation check that cannot run passed"
    );
    let _ = std::fs::remove_dir_all(bin);
}

// The shim of release 0.2.2, a copy under `tests/shims/` held to its blob there, runs
// `scripts/check-docs.sh` by its path on 4. With this `nuc`, `nuc hook pre-commit` answers 4 only
// where the runner lists the documentation check by its label, so an old shim loses the check
// where the runner labels it otherwise.
#[test]
fn the_released_pre_commit_shim_runs_the_documentation_check_only_where_the_runner_labels_it() {
    let fixture = shimmed("hooks-old-shim-docs");
    let dir = fixture.beside("hooks");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the hooks directory");
    let old = support::sources::root().join("tests/shims/pre-commit.v0-2-2");
    let text = support::gate::restored(&std::fs::read_to_string(old).expect("the shim reads"));
    fixture.write("released-shim", &text);
    let blob = fixture.git(&["hash-object", "--", "released-shim"]);
    assert_eq!(
        stdout(&blob).trim(),
        "52f4c0c748c7a392f346a46a823a4488079f497e",
        "tests/shims/pre-commit.v0-2-2 is the shim of release 0.2.2 but for its mark of MARKS; \
         copy it again from shims/ of v0.2.2, never edit it otherwise"
    );
    std::fs::remove_file(fixture.root().join("released-shim")).expect("the probe is removed");
    #[cfg(unix)]
    support::write_script(&dir.join("pre-commit"), &text);
    #[cfg(not(unix))]
    std::fs::write(dir.join("pre-commit"), &text).expect("the shim is copied");
    fixture.git(&[
        "config",
        "core.hooksPath",
        &dir.display().to_string().replace('\\', "/"),
    ]);
    fixture.git(&["switch", "-q", "-c", "feature"]);
    docs(&fixture, 1);
    let output = commit(&fixture, Some(&built()));
    assert!(
        !output.status.success() && both(&output).contains("docs output for the test"),
        "the old shim did not run the red documentation check: {}",
        both(&output)
    );

    fixture.write(
        "scripts/check-all.sh",
        "#!/usr/bin/env bash\nrun \"Docs\" scripts/check-docs.sh\n",
    );
    let output = commit(&fixture, Some(&built()));
    assert!(output.status.success(), "{}", both(&output));
    assert!(
        !both(&output).contains("docs output for the test"),
        "the documentation check ran under another label"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// The README of a fixture that carries the release.
fn carrying(release: &str) -> String {
    format!("# X\n\n- **Template release:** {release}\n")
}

// A tree of a release before v0.14.2 is decided as v0.14.2 (API-releases-from-v0-15-0
// §11): `nuc hook pre-commit` answers 4 on it as on v0.14.2, though the bash hooks of v0.8.1 and
// earlier ran no documentation check on a commit.
#[test]
fn pre_commit_answers_4_on_a_commit_that_concludes_no_merge_whatever_release_the_tree_names() {
    for readme in [
        Some("v0.14.2"),
        Some("unreleased"),
        None,
        Some("v0.14.1"),
        Some("v0.10.0"),
        Some("v0.8.1"),
        Some("v0.4.0"),
    ] {
        let fixture = shimmed(&format!("hooks-answer-docs-{}", readme.unwrap_or("none")));
        fixture.git(&["switch", "-q", "-c", "feature"]);
        docs(&fixture, 0);
        if let Some(release) = readme {
            fixture.write("README.md", &carrying(release));
        }
        assert_eq!(decide(&fixture).status.code(), Some(4), "{readme:?}");
    }
    let fixture = shimmed("hooks-answer-docs-absent");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    assert_eq!(
        decide(&fixture).status.code(),
        Some(0),
        "no check-docs.sh to run"
    );

    let fixture = shimmed("hooks-answer-merge-v0-8-1");
    checks(&fixture, 0);
    docs(&fixture, 0);
    fixture.write("README.md", &carrying("v0.8.1"));
    conflicted(&fixture);
    assert_eq!(
        decide(&fixture).status.code(),
        Some(3),
        "a concluded merge on v0.8.1"
    );
}

#[test]
fn a_merge_on_a_feat_branch_and_its_conclusion_are_refused_at_its_ref() {
    let fixture = shimmed("hooks-feat-merge");
    docs(&fixture, 0);
    merging(&fixture);
    fixture.git(&["switch", "-q", "-c", "feat/x", "main"]);
    let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
    assert!(!output.status.success(), "a merge on feat/x passed");
    assert!(
        both(&output).contains(
            "refs/heads/feat/x: hook/merge-on-feat: the checkout is on the feat/ branch 'feat/x', \
             which carries no merge commit (NUC-main-only-via-pr §5)."
        ),
        "{}",
        both(&output)
    );
    assert!(both(&output).contains(" [hook/merge-on-feat:feat]"));
    // A tree of v0.8.1, whose bash hook let the merge pass, is decided as v0.14.2.
    let fixture = shimmed("hooks-feat-merge-v0-8-1");
    docs(&fixture, 0);
    merging(&fixture);
    fixture.git(&["switch", "-q", "-c", "feat/x", "main"]);
    fixture.write("README.md", &carrying("v0.8.1"));
    let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
    assert!(
        !output.status.success(),
        "a merge on feat/x on v0.8.1 passed"
    );
    assert!(
        both(&output).contains(" [hook/merge-on-feat:feat]"),
        "{}",
        both(&output)
    );

    let fixture = shimmed("hooks-feat-conclusion");
    checks(&fixture, 0);
    conflicted_on(&fixture, "feat/x");
    let output = git_hooked(
        &fixture,
        Some(&built()),
        &[],
        &["commit", "-q", "--no-edit"],
    );
    assert!(
        !output.status.success(),
        "the conclusion of a merge on feat/x passed"
    );
    assert!(
        both(&output).contains("refs/heads/feat/x: hook/concluded-merge-on-feat: ")
            && both(&output).contains(" [hook/concluded-merge-on-feat:feat]"),
        "{}",
        both(&output)
    );
    assert!(
        !both(&output).contains("check output"),
        "the checks ran on a refusal"
    );
}

/// `nuc hook pre-commit` in the fixture, called directly.
fn decide(fixture: &Fixture) -> Output {
    fixture.nuc(&["hook", "pre-commit"])
}

#[test]
fn without_nuc_toml_every_hook_rule_that_ports_a_bash_hook_is_on() {
    let fixture = shimmed("hooks-defaults");
    let output = decide(&fixture);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output)
            .lines()
            .next()
            .and_then(|line| line.split(": ").nth(1)),
        Some("hook/commit-on-main")
    );
    assert!(
        stdout(&output).starts_with("refs/heads/main: "),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output)
            .trim_end()
            .ends_with(" [hook/commit-on-main:main]"),
        "a refusal ends in its key: {}",
        stdout(&output)
    );
    fixture.git(&["switch", "-q", "-c", "feature"]);
    let output = decide(&fixture);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn with_nuc_toml_its_list_governs_the_hook_rules() {
    let fixture = shimmed("hooks-listed-none");
    fixture.write(
        "nuc.toml",
        "minimum = \"0.0.0\"\nrules = [\"docs/template-release\"]\n",
    );
    assert_eq!(decide(&fixture).status.code(), Some(0), "on main");
    checks(&fixture, 1);
    conflicted(&fixture);
    let output = decide(&fixture);
    assert_eq!(
        output.status.code(),
        Some(0),
        "a concluded merge: {}",
        stderr(&output)
    );

    let fixture = shimmed("hooks-merge-listed-none");
    fixture.write(
        "nuc.toml",
        "minimum = \"0.0.0\"\nrules = [\"hook/merge-on-main\"]\n",
    );
    docs(&fixture, 1);
    merging(&fixture);
    let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
    assert!(
        output.status.success(),
        "the documentation check ran: {}",
        both(&output)
    );
    assert!(!both(&output).contains("docs output"), "{}", both(&output));

    let fixture = shimmed("hooks-listed");
    fixture.write(
        "nuc.toml",
        "minimum = \"0.0.0\"\nrules = [\"docs/template-release\", \"hook/commit-on-main\"]\n",
    );
    assert_eq!(decide(&fixture).status.code(), Some(1), "on main");
}

#[test]
fn a_nuc_toml_that_cannot_be_held_is_not_decided() {
    for (name, config, needle) in [
        (
            "hooks-unreadable",
            "minimum = \"0.0.0\"\n[rules]\n",
            "unreadable",
        ),
        (
            "hooks-too-old",
            "minimum = \"99.0.0\"\nrules = []\n",
            "requires nuc 99.0.0",
        ),
        (
            "hooks-unknown",
            "minimum = \"0.0.0\"\nrules = [\"hook/no-such-rule\"]\n",
            "does not know",
        ),
    ] {
        let fixture = shimmed(name);
        fixture.git(&["switch", "-q", "-c", "feature"]);
        fixture.write("nuc.toml", config);
        let output = decide(&fixture);
        assert_eq!(output.status.code(), Some(2), "{name}");
        assert!(
            stderr(&output).contains(needle),
            "{name}: {}",
            stderr(&output)
        );
        let output = commit(&fixture, Some(&built()));
        assert!(!output.status.success(), "{name}: the shim passed exit 2");
    }
}

#[test]
fn nuc_check_and_nuc_hook_refuse_an_unknown_id_alike() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/template-release\", \"hook/commit-on-main\", \"docs/no-such-rule\"]\n";
    let fixture = shimmed("hooks-unknown-alike");
    fixture
        .write("nuc.toml", config)
        .write("README.md", support::README)
        .commit("config");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    let check = fixture.nuc(&["check"]);
    let hook = decide(&fixture);
    assert_eq!(check.status.code(), Some(2), "{}", stderr(&check));
    assert_eq!(hook.status.code(), Some(2), "{}", stderr(&hook));
    assert!(
        stderr(&check).contains("docs/no-such-rule"),
        "{}",
        stderr(&check)
    );
    assert_eq!(stderr(&hook), stderr(&check));
}

#[test]
fn nuc_check_knows_the_hook_rules_and_runs_none() {
    let fixture = Fixture::project(
        "hooks-check",
        "minimum = \"0.0.0\"\nrules = [\"docs/template-release\", \"hook/commit-on-main\", \"hook/merge-checks\"]\n",
        support::README,
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stderr(&output).contains("(1 rules)"), "{}", stderr(&output));
    for id in ["hook/commit-on-main", "hook/merge-checks"] {
        let output = fixture.nuc(&["explain", id]);
        assert_eq!(output.status.code(), Some(0), "{id}");
        assert!(
            stdout(&output).starts_with(&format!("{id}: ")),
            "{}",
            stdout(&output)
        );
    }
}

/// The token planted in the environment and the git configuration.
const TOKEN: &str = "nuc-canary-token-5f3a9c";

/// The output of one run and the files it wrote, by path and contents.
type Run = (Output, Vec<(PathBuf, Vec<u8>)>);

/// A case: its name, its setup, and the git command.
type Case<'a> = (&'a str, &'a dyn Fn(&Fixture), &'a [&'a str]);

/// The pre-commit cases through the shim and the built `nuc`, each in a fixture of its own with
/// the token in the git configuration, run by `run`: the outputs, and the files each run changed.
fn pre_commit_cases(name: &str, run: &dyn Fn(&Fixture, &[&str]) -> Output) -> Vec<Run> {
    let cases: [Case; 3] = [
        (
            "main",
            &|_| {},
            &["commit", "-q", "--allow-empty", "-m", "x"],
        ),
        (
            "branch",
            &|f| {
                f.git(&["switch", "-q", "-c", "feature"]);
            },
            &["commit", "-q", "--allow-empty", "-m", "x"],
        ),
        (
            "merge",
            &|f| {
                checks(f, 1);
                conflicted(f);
            },
            &["commit", "-q", "--no-edit"],
        ),
    ];
    cases
        .iter()
        .map(|(case, setup, args)| {
            let fixture = shimmed(&format!("{name}-{case}"));
            setup(&fixture);
            fixture.git(&[
                "config",
                "http.extraHeader",
                &format!("Authorization: Bearer {TOKEN}"),
            ]);
            let before = snapshot(fixture.root());
            let output = run(&fixture, args);
            let after = snapshot(fixture.root());
            let written = after
                .into_iter()
                .filter(|entry| !before.contains(entry))
                .collect();
            (output, written)
        })
        .collect()
}

/// The token's variables, as CI and a developer's shell carry them.
const TOKEN_VARS: [(&str, &str); 3] = [
    ("GITHUB_TOKEN", TOKEN),
    ("GH_TOKEN", TOKEN),
    ("NUC_TOKEN", TOKEN),
];

#[test]
fn a_canary_token_shows_in_no_output_and_no_file() {
    let runs = pre_commit_cases("hooks-token", &|fixture, args| {
        git_hooked(fixture, Some(&built()), &TOKEN_VARS, args)
    });
    for (output, written) in runs {
        assert!(!both(&output).contains(TOKEN), "{}", both(&output));
        for (path, contents) in written {
            assert!(
                !String::from_utf8_lossy(&contents).contains(TOKEN),
                "{} holds the token",
                path.display()
            );
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn the_network_blocked_changes_no_pre_commit_case() {
    let offline = |fixture: &Fixture, args: &[&str]| {
        cleared(&mut Command::new("unshare"))
            .args(["--net", "--map-current-user", "--", "git"])
            .args(args)
            .env("PATH", path_with(Some(&built())))
            .envs(TOKEN_VARS)
            .current_dir(fixture.root())
            .output()
            .expect("unshare runs")
    };
    let online = pre_commit_cases("hooks-online", &|fixture, args| {
        git_hooked(fixture, Some(&built()), &TOKEN_VARS, args)
    });
    let blocked = pre_commit_cases("hooks-offline", &offline);
    for ((on, _), (off, _)) in online.iter().zip(&blocked) {
        assert_eq!(off.status.code(), on.status.code(), "{}", both(off));
        assert_eq!(untimed(&both(off)), untimed(&both(on)));
        assert!(!both(off).contains(TOKEN));
    }
}

/// Give the fixture a `scripts/check-docs.sh` on its runner's list that prints a line and exits
/// as told.
fn docs(fixture: &Fixture, code: u8) {
    fixture.write(
        "scripts/check-docs.sh",
        &format!("#!/usr/bin/env bash\necho \"docs output for the test\"\nexit {code}\n"),
    );
    runner(fixture);
}

/// A branch `feature` one commit ahead of `main`, and `topic` at `main` checked out.
fn merging(fixture: &Fixture) {
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write("f", "feature\n");
    fixture.git(&["add", "f"]);
    fixture.git(&["commit", "-q", "-m", "feature"]);
    fixture.git(&["switch", "-q", "-c", "topic", "main"]);
}

const MERGE: &[&str] = &["merge", "-q", "--no-ff", "-m", "m", "feature"];

#[test]
fn a_merge_on_main_is_refused_and_one_elsewhere_passes_the_documentation_check() {
    let fixture = shimmed("hooks-merge-main");
    docs(&fixture, 0);
    merging(&fixture);
    fixture.git(&["switch", "-q", "main"]);
    let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
    assert!(!output.status.success(), "a merge on main passed");
    assert!(
        both(&output).contains("refs/heads/main: hook/merge-on-main: the checkout is on 'main'"),
        "{}",
        both(&output)
    );
    assert!(
        both(&output).contains(" [hook/merge-on-main:main]"),
        "a refusal ends in its key: {}",
        both(&output)
    );

    for (code, passes) in [(0, true), (1, false)] {
        let fixture = shimmed(&format!("hooks-merge-docs-{code}"));
        docs(&fixture, code);
        merging(&fixture);
        let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
        assert_eq!(output.status.success(), passes, "{}", both(&output));
        assert!(
            both(&output).contains("docs output for the test"),
            "{}",
            both(&output)
        );
        if !passes {
            assert!(
                both(&output)
                    .contains("pre-merge-commit: refused — the documentation check is red")
                    && both(&output).contains("[hook/merge-docs:red]"),
                "{}",
                both(&output)
            );
        }
    }

    let fixture = shimmed("hooks-merge-no-docs");
    merging(&fixture);
    let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
    assert!(output.status.success(), "{}", both(&output));
}

/// The fixture set up for the shim of `hook` to run, on a branch, and the git command that runs
/// it. A shim this does not know fails the test, so that each new shim is held to fail closed.
fn trigger(fixture: &Fixture, hook: &str) -> &'static [&'static str] {
    match hook {
        "pre-commit" => {
            fixture.git(&["switch", "-q", "-c", "feature"]);
            &["commit", "-q", "--allow-empty", "-m", "x"]
        }
        "pre-merge-commit" => {
            merging(fixture);
            MERGE
        }
        "reference-transaction" => {
            fixture.git(&["switch", "-q", "-c", "feature"]);
            &["commit", "-q", "--allow-empty", "-m", "x"]
        }
        "pre-push" => {
            remote(fixture);
            fixture.git(&["switch", "-q", "-c", "feature"]);
            PUSH
        }
        "merge-adr-index" => {
            indexed(fixture, "one", "one");
            MERGE
        }
        other => panic!("no git command runs the shim '{other}': add it here"),
    }
}

/// Every reference shim by its name.
fn every_shim() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(shims())
        .expect("shims/ is readable")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The lines of the output a shim wrote, each of which opens with the hook's name.
fn shim_lines(output: &Output, hook: &str) -> Vec<String> {
    both(output)
        .lines()
        .map(|line| line.strip_prefix("remote: ").unwrap_or(line))
        .filter(|line| line.starts_with(&format!("{hook}: ")))
        .map(str::to_owned)
        .collect()
}

/// Asserts that the shim wrote one line, of the kind given, that ends in the key and names where to
/// install `nuc`, and a warning that CI runs the checks.
fn says(output: &Output, hook: &str, kind: &str, key: &str) {
    let lines = shim_lines(output, hook);
    assert_eq!(lines.len(), 1, "{hook}: {}", both(output));
    let line = &lines[0];
    assert!(
        line.starts_with(&format!("{hook}: {kind} — "))
            && line.contains("nuc is not on the PATH")
            && line.contains("Install nuc from https://github.com/hivevm/nuc-tools/releases [")
            && line.ends_with(&format!(" {key}")),
        "{hook}: {line}"
    );
    assert_eq!(
        line.contains("CI runs the checks on the pull request"),
        kind == "warning",
        "{hook}: {line}"
    );
}

/// Without `nuc` each hook passes what leaves `main` alone and runs no check: with one warning in
/// its key, and `reference-transaction` without a word.
/// Verifies: API-hook-checks-without-runner, G-5
#[test]
fn every_hook_without_nuc_passes_off_main_and_runs_no_check() {
    for (hook, key) in [
        ("pre-commit", Some("[shim/pre-commit:absent]")),
        ("pre-merge-commit", Some("[shim/pre-merge-commit:absent]")),
        ("pre-push", Some("[shim/pre-push:absent]")),
        ("reference-transaction", None),
    ] {
        let fixture = shimmed_only(&format!("hooks-absent-{hook}"), hook);
        let canary = fixture.root().join("canary-ran");
        let script = format!(
            "#!/bin/sh\necho ran >> \"{}\"\n",
            canary.display().to_string().replace('\\', "/")
        );
        fixture
            .write("scripts/check-all.sh", &script)
            .write("scripts/check-docs.sh", &script);
        let args = trigger(&fixture, hook);
        let output = git_hooked(&fixture, None, &[], args);
        assert!(output.status.success(), "{hook}: {}", both(&output));
        match key {
            Some(key) => says(&output, hook, "warning", key),
            None => assert_eq!(both(&output), "", "{hook} says nothing"),
        }
        assert!(!canary.exists(), "{hook} ran a check without nuc");
    }
}

/// Verifies: API-hook-checks-without-runner, G-5
#[test]
fn a_commit_and_a_merge_on_main_are_refused_without_nuc_and_a_detached_head_passes() {
    let fixture = shimmed_only("hooks-absent-main-commit", "pre-commit");
    let head = || stdout(&fixture.git(&["rev-parse", "HEAD"]));
    let before = head();
    let output = commit(&fixture, None);
    assert!(!output.status.success(), "a commit on main passed");
    says(
        &output,
        "pre-commit",
        "refused",
        "[shim/pre-commit:absent-main]",
    );
    assert_eq!(head(), before, "main moved");
    fixture.git(&["switch", "-q", "--detach"]);
    let output = commit(&fixture, None);
    assert!(output.status.success(), "{}", both(&output));
    says(&output, "pre-commit", "warning", "[shim/pre-commit:absent]");

    let fixture = shimmed_only("hooks-absent-main-merge", "pre-merge-commit");
    merging(&fixture);
    fixture.git(&["switch", "-q", "main"]);
    let output = git_hooked(&fixture, None, &[], MERGE);
    assert!(!output.status.success(), "a merge on main passed");
    says(
        &output,
        "pre-merge-commit",
        "refused",
        "[shim/pre-merge-commit:absent-main]",
    );
    fixture.git(&["merge", "--abort"]);
    fixture.git(&["switch", "-q", "--detach"]);
    let output = git_hooked(&fixture, None, &[], MERGE);
    assert!(output.status.success(), "{}", both(&output));
    says(
        &output,
        "pre-merge-commit",
        "warning",
        "[shim/pre-merge-commit:absent]",
    );
}

/// Without `nuc` the local `main` moves to a commit `origin/main` lacks, without a word. The same
/// move with `nuc` is refused first, which shows that git runs the shim.
/// Verifies: API-hook-checks-without-runner, G-5
#[test]
fn every_update_of_a_ref_passes_without_nuc() {
    let fixture = shimmed_only("hooks-absent-main-moves", "reference-transaction");
    remote(&fixture);
    fixture.git(&["push", "-q", "origin", "main"]);
    fixture.git(&["fetch", "-q", "origin"]);
    merging(&fixture);
    fixture.git(&["switch", "-q", "main"]);
    let at = |name: &str| stdout(&fixture.git(&["rev-parse", name]));
    let forward = &["merge", "-q", "--ff-only", "feature"];
    let output = git_hooked(&fixture, Some(&built()), &[], forward);
    assert!(!output.status.success(), "the shim did not run");
    assert_ne!(at("main"), at("feature"));
    // git may have written the work tree before the refused update of the ref.
    fixture.git(&["reset", "-q", "--hard"]);
    fixture.git(&["clean", "-fdq"]);
    let output = git_hooked(&fixture, None, &[], forward);
    assert!(output.status.success(), "{}", both(&output));
    assert_eq!(both(&output), "", "the shim says nothing");
    assert_eq!(at("main"), at("feature"), "main did not move");
}

/// A last line without a newline, as another caller than git may hand the shim, counts too.
/// Verifies: API-hook-checks-without-runner, G-5
#[cfg(unix)]
#[test]
fn a_push_line_without_a_newline_is_read_without_nuc() {
    use std::io::Write as _;
    let fixture = shimmed("hooks-absent-push-unterminated");
    let zero = "0".repeat(40);
    for (remote_ref, passes) in [("refs/heads/main", false), ("refs/heads/a", true)] {
        let mut child = cleared(&mut Command::new("sh"))
            .arg(shims().join("pre-push"))
            .args(["origin", "url"])
            .env("PATH", path_with(None))
            .current_dir(fixture.root())
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("sh runs");
        write!(
            child.stdin.take().expect("a standard input"),
            "refs/heads/a {zero} {remote_ref} {zero}"
        )
        .expect("the line is written");
        let output = child.wait_with_output().expect("sh ends");
        assert_eq!(output.status.success(), passes, "{}", both(&output));
        if passes {
            says(&output, "pre-push", "warning", "[shim/pre-push:absent]");
        } else {
            says(
                &output,
                "pre-push",
                "refused",
                "[shim/pre-push:absent-main]",
            );
        }
    }
}

/// Without `nuc` a push is refused by its remote ref alone: where the line of `main` is not the
/// last, where its local ref holds blanks, and where it deletes; a local `main` pushed to another
/// branch, and a branch whose name only starts with `main`, pass.
/// Verifies: API-hook-checks-without-runner, G-5
#[test]
fn a_push_to_the_remotes_main_is_refused_without_nuc() {
    let pushed = |name: &str, refspecs: &[&str]| {
        let fixture = shimmed_only(&format!("hooks-absent-push-{name}"), "pre-push");
        remote(&fixture);
        // A main on the remote to move or delete, though its HEAD names that branch.
        fixture.git(&[
            "--git-dir",
            &fixture.beside("remote").display().to_string(),
            "config",
            "receive.denyDeleteCurrent",
            "ignore",
        ]);
        fixture.git(&["push", "-q", "--no-verify", "origin", "main"]);
        fixture.git(&["switch", "-q", "-c", "feature"]);
        fixture.git(&[
            "commit",
            "-q",
            "--no-verify",
            "--allow-empty",
            "-m",
            "two words",
        ]);
        let mut args = vec!["push", "-q", "origin"];
        args.extend(refspecs);
        git_hooked(&fixture, None, &[], &args)
    };
    for (name, refspecs) in [
        ("update", &["feature:main"][..]),
        ("delete", &[":main"]),
        ("first", &["feature:main", "feature:zz"]),
        ("last", &["feature:aa", "feature:main"]),
        ("blanks", &["HEAD^{/two words}:refs/heads/main"]),
    ] {
        let output = pushed(name, refspecs);
        assert!(!output.status.success(), "{name} passed");
        says(
            &output,
            "pre-push",
            "refused",
            "[shim/pre-push:absent-main]",
        );
    }
    for (name, refspecs) in [
        ("local", &["main:other"][..]),
        ("longer", &["feature:main-2", "feature:x/main"]),
    ] {
        let output = pushed(name, refspecs);
        assert!(output.status.success(), "{name}: {}", both(&output));
        says(&output, "pre-push", "warning", "[shim/pre-push:absent]");
    }
}

/// Without `nuc` the driver merges the index as git merges any text: edits apart merge, and rows
/// both sides add conflict, with the labels git hands the driver.
/// Verifies: API-hook-checks-without-runner, G-5
#[test]
fn the_index_merges_as_text_without_nuc() {
    let index = "docs/adr/README.md";
    let key = "[shim/merge-adr-index:absent]";
    let fixture = shimmed_only("hooks-absent-index", "merge-adr-index");
    indexed(&fixture, "one", "one");
    let output = git_hooked(&fixture, None, &[], MERGE);
    assert!(!output.status.success(), "two rows merged as text");
    says(&output, "merge-adr-index", "warning", key);
    let text = std::fs::read_to_string(fixture.root().join(index)).expect("the index reads");
    assert!(
        text.contains("<<<<<<< HEAD\n| [draft-c](draft-c.md) |\n")
            && text.contains("=======\n| [0002](0002-b.md) |\n>>>>>>> feature\n"),
        "{text}"
    );

    // A row on one side and the prose on the other.
    let fixture = shimmed_only("hooks-absent-index-clean", "merge-adr-index");
    indexed(&fixture, "one", "one");
    fixture.git(&["switch", "-q", "-C", "feat/x", "feature~1"]);
    let text = std::fs::read_to_string(fixture.root().join(index))
        .expect("the index reads")
        .replace("Rule: one.", "Rule: changed.");
    fixture.write(index, &text);
    fixture.commit("rule");
    let output = git_hooked(&fixture, None, &[], MERGE);
    assert!(output.status.success(), "{}", both(&output));
    says(&output, "merge-adr-index", "warning", key);
    let text = std::fs::read_to_string(fixture.root().join(index)).expect("the index reads");
    assert!(
        text.contains("Rule: changed.") && text.contains("| [0002](0002-b.md) |"),
        "{text}"
    );
}

/// Verifies: API-hook-checks-without-runner, API-toml-refusals-keyed, G-5
#[test]
fn every_shim_stops_with_a_nuc_too_old() {
    for hook in every_shim() {
        let fixture = shimmed_only(&format!("hooks-old-{hook}"), &hook);
        let canary = fixture.root().join("canary-ran");
        let script = format!(
            "#!/bin/sh\necho ran >> \"{}\"\n",
            canary.display().to_string().replace('\\', "/")
        );
        fixture
            .write("scripts/check-all.sh", &script)
            .write("scripts/check-docs.sh", &script)
            .write(
                "nuc.toml",
                "minimum = \"99.0.0\"\nrules = [\"hook/merge-checks\", \"hook/merge-docs\"]\n",
            );
        let args = trigger(&fixture, &hook);
        let output = git_hooked(&fixture, Some(&built()), &[], args);
        assert!(!output.status.success(), "{hook} passed with a nuc too old");
        assert!(
            both(&output).contains("requires nuc 99.0.0 or later")
                && both(&output).contains("install or update nuc"),
            "{hook}: {}",
            both(&output)
        );
        assert!(
            both(&output)
                .lines()
                .any(|line| line.ends_with(" [config/toml:old]")),
            "{hook}: the refusal of a nuc too old ends in its key: {}",
            both(&output)
        );
        assert!(!canary.exists(), "{hook} ran a check before it stopped");
    }
}

/// git with `args` in the fixture, its hooks run, with a `PATH` of `first` and git alone.
fn git_without_bash(fixture: &Fixture, first: &Path, args: &[&str]) -> Output {
    let dirs = [first.to_path_buf(), support::git_alone(fixture)];
    for dir in &dirs {
        for bash in ["bash", "bash.exe"] {
            assert!(!dir.join(bash).exists(), "{} holds a bash", dir.display());
        }
    }
    let git = dirs[1].join(if cfg!(windows) { "git.exe" } else { "git" });
    cleared(&mut Command::new(git))
        .env("PATH", std::env::join_paths(&dirs).expect("the PATH joins"))
        .current_dir(fixture.root())
        .args(args)
        .output()
        .expect("git runs")
}

#[test]
fn the_shims_decide_with_no_bash_on_the_path_and_refuse_a_check_that_needs_it() {
    let fixture = shimmed("hooks-no-bash");
    let output = git_without_bash(
        &fixture,
        &built(),
        &["commit", "-q", "--allow-empty", "-m", "x"],
    );
    assert!(!output.status.success(), "a commit on main passed");
    assert!(
        both(&output).contains("hook/commit-on-main"),
        "{}",
        both(&output)
    );
    fixture.git(&["switch", "-q", "-c", "feature"]);
    let output = git_without_bash(
        &fixture,
        &built(),
        &["commit", "-q", "--allow-empty", "-m", "x"],
    );
    assert!(output.status.success(), "{}", both(&output));

    let fixture = shimmed("hooks-no-bash-merge");
    merging(&fixture);
    let output = git_without_bash(&fixture, &built(), MERGE);
    assert!(
        output.status.success(),
        "a merge with no check to run: {}",
        both(&output)
    );

    // On Unix a check that needs bash cannot run and is refused. Git for Windows hands its hooks
    // the bash it bundles whatever the PATH holds, so there the check runs; that a check which
    // cannot run is refused is shown there by a missing script.
    let fixture = shimmed("hooks-no-bash-docs");
    docs(&fixture, 0);
    merging(&fixture);
    let output = git_without_bash(&fixture, &built(), MERGE);
    if cfg!(windows) {
        assert!(output.status.success(), "{}", both(&output));
        assert!(
            both(&output).contains("docs output for the test"),
            "{}",
            both(&output)
        );
    } else {
        assert!(!output.status.success(), "a check that cannot run passed");
        assert!(
            both(&output).contains("pre-merge-commit: refused — the documentation check is red")
                && both(&output).contains("[hook/merge-docs:red]"),
            "{}",
            both(&output)
        );
    }
}

#[test]
fn a_panic_of_nuc_hook_is_refused_and_named() {
    let mut keys = Vec::new();
    for hook in every_shim() {
        let fixture = shimmed_only(&format!("hooks-panic-{hook}"), &hook);
        let args = trigger(&fixture, &hook);
        let output = git_hooked(&fixture, Some(&built()), &[("NUC_TEST_PANIC", "1")], args);
        assert!(!output.status.success(), "{hook} passed a panic");
        assert!(
            both(&output).contains(&format!("{hook}: refused — nuc hook {hook} exited 101"))
                && both(&output).contains(&format!("[shim/{hook}:unknown]"))
                && both(&output).contains("nuc: internal error"),
            "{hook}: {}",
            both(&output)
        );
        keys.push(format!("[shim/{hook}:unknown]"));
    }
    assert_eq!(
        keys,
        [
            "[shim/merge-adr-index:unknown]",
            "[shim/pre-commit:unknown]",
            "[shim/pre-merge-commit:unknown]",
            "[shim/pre-push:unknown]",
            "[shim/reference-transaction:unknown]",
        ]
    );
}

/// On Unix, where `sh` is on the `PATH` to run a shim by hand.
#[cfg(unix)]
#[test]
fn a_shim_refuses_where_git_names_no_work_tree() {
    let fixture = shimmed("hooks-no-work-tree");
    let bin = stand_in(&fixture, "exit 3");
    let outside = fixture.beside("outside");
    std::fs::create_dir_all(&outside).expect("a directory outside any repository");
    let mut keys = Vec::new();
    for hook in every_shim() {
        let output = cleared(&mut Command::new("sh"))
            .arg(shims().join(&hook))
            .env("PATH", path_with(Some(&bin)))
            .env(
                "GIT_CEILING_DIRECTORIES",
                outside.parent().expect("a parent"),
            )
            .current_dir(&outside)
            .output()
            .expect("sh runs");
        assert!(!output.status.success(), "{hook} passed");
        // A hook that runs no check knows no 3.
        let (refusal, key) =
            if ["reference-transaction", "merge-adr-index"].contains(&hook.as_str()) {
                (
                    format!(
                        "{hook}: refused — nuc hook {hook} exited 3, which this shim does not know"
                    ),
                    format!("[shim/{hook}:unknown]"),
                )
            } else {
                (
                    format!("{hook}: refused — git names no work tree"),
                    format!("[shim/{hook}:outside]"),
                )
            };
        assert!(both(&output).contains(&key), "{hook}: {}", both(&output));
        assert!(
            both(&output).contains(&refusal),
            "{hook}: {}",
            both(&output)
        );
        keys.push(key);
    }
    assert_eq!(
        keys,
        [
            "[shim/merge-adr-index:unknown]",
            "[shim/pre-commit:outside]",
            "[shim/pre-merge-commit:outside]",
            "[shim/pre-push:outside]",
            "[shim/reference-transaction:unknown]",
        ]
    );
    let _ = std::fs::remove_dir_all(outside);
    let _ = std::fs::remove_dir_all(bin);
}

const PUSH: &[&str] = &["push", "-q", "origin", "feature"];

/// A bare repository beside the fixture as its remote `origin`.
fn remote(fixture: &Fixture) {
    let bare = fixture.beside("remote");
    let _ = std::fs::remove_dir_all(&bare);
    support::git_in(
        fixture.root(),
        &["init", "-q", "--bare", &bare.display().to_string()],
    );
    fixture.git(&["remote", "add", "origin", &bare.display().to_string()]);
}

/// The record of green trees in the fixture's git directory, empty where there is none.
fn green_trees(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("checks-green-trees")).unwrap_or_default()
}

/// The tree of `HEAD` in the fixture.
fn head_tree(fixture: &Fixture) -> String {
    stdout(&fixture.git(&["rev-parse", "HEAD^{tree}"]))
        .trim()
        .to_owned()
}

/// A fixture on `feature` with a remote and a committed runner whose one check,
/// `scripts/checks.sh`, runs `body`.
fn pushing(name: &str, body: &str) -> Fixture {
    let fixture = shimmed(name);
    remote(&fixture);
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write(
        "scripts/checks.sh",
        &format!("#!/usr/bin/env bash\n{body}\n"),
    );
    runner(&fixture);
    fixture.commit("checks");
    fixture
}

/// Verifies: API-hook-checks-without-runner
#[test]
fn a_red_check_refuses_the_push_and_ends_in_its_key() {
    let fixture = pushing("hooks-push-red", "exit 1");
    let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
    assert!(!output.status.success(), "a red check passed the push");
    assert!(
        both(&output).contains("pre-push: refused — the checks are red")
            && both(&output).contains("(NUC-checks-are-bash §6)")
            && both(&output).contains("[hook/push-checks:red]"),
        "{}",
        both(&output)
    );
}

#[test]
fn the_tree_recorded_is_the_one_decided_before_the_checks_ran() {
    // The checks change a tracked file and pass: the record holds the tree they started from.
    let fixture = pushing(
        "hooks-push-dirtying",
        "echo changed >> scripts/checks.sh\nexit 0",
    );
    let before = head_tree(&fixture);
    let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
    assert!(output.status.success(), "{}", both(&output));
    assert_eq!(
        green_trees(&fixture.root().join(".git")),
        format!("{before}\n")
    );
    assert!(!fixture.root().join(".git/checks-pending-tree").exists());

    // From a linked worktree, whose git variables the shim clears for the checks, the record
    // lands in the common git directory, with the worktree's tree.
    let fixture = pushing("hooks-push-linked", "exit 0");
    let linked = fixture.beside("linked");
    fixture.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "other",
        &linked.display().to_string(),
    ]);
    let tree = head_tree(&fixture);
    let output = cleared(&mut Command::new("git"))
        .env("PATH", path_with(Some(&built())))
        .current_dir(&linked)
        .args(["push", "-q", "origin", "other"])
        .output()
        .expect("git runs");
    let _ = std::fs::remove_dir_all(&linked);
    assert!(output.status.success(), "{}", both(&output));
    assert_eq!(
        green_trees(&fixture.root().join(".git")),
        format!("{tree}\n")
    );
}

#[test]
fn a_tree_written_into_the_record_by_hand_skips_the_checks() {
    let fixture = pushing(
        "hooks-push-by-hand",
        "echo \"check output for the test\"\nexit 1",
    );
    std::fs::write(
        fixture.root().join(".git/checks-green-trees"),
        format!("{}\n", head_tree(&fixture)),
    )
    .expect("the record is written");
    let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
    assert!(output.status.success(), "{}", both(&output));
    assert!(
        both(&output).contains("pre-push: the checks passed on this tree before; not run again.")
    );
    assert!(!both(&output).contains("check output"), "the checks ran");
}

/// A tree recorded green is still taken as not clean where the caller's environment names a command
/// git's status would run that `nuc`'s git does not see, so the checks run.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[test]
fn a_driver_of_the_caller_s_environment_runs_the_checks() {
    let fixture = pushing(
        "hooks-push-environment",
        "echo \"check output for the test\"\nexit 1",
    );
    std::fs::write(
        fixture.root().join(".git/checks-green-trees"),
        format!("{}\n", head_tree(&fixture)),
    )
    .expect("the record is written");
    for var in [
        ("GIT_EXTERNAL_DIFF", "cat"),
        ("GIT_CONFIG_PARAMETERS", "'filter.lfs.clean'='cat'"),
    ] {
        let output = git_hooked(&fixture, Some(&built()), &[var], PUSH);
        assert!(!output.status.success(), "{var:?}: {}", both(&output));
        assert!(
            both(&output).contains("check output"),
            "{var:?}: {}",
            both(&output)
        );
    }
}

/// A pushing fixture whose checks fail with a line of their own, with `data.bin` under the filter
/// `bait`, committed older than the index; the filter's clean command, set after the commit,
/// creates the canary returned wherever it runs. Its tree is recorded green.
#[cfg(unix)]
fn filtered_push(name: &str, file_time: std::time::SystemTime) -> (Fixture, PathBuf) {
    let fixture = pushing(name, "echo \"check output for the test\"\nexit 1");
    fixture.write(".gitattributes", "data.bin filter=bait\n");
    fixture.write("data.bin", "data\n");
    set_mtime(&fixture.root().join("data.bin"), file_time);
    fixture.commit("data");
    let canary = fixture.root().join(".git").join("canary");
    let script = fixture.root().join(".git").join("clean.sh");
    support::write_script(
        &script,
        &format!("#!/bin/sh\ntouch '{}'\ncat\n", canary.display()),
    );
    fixture.git(&[
        "config",
        "filter.bait.clean",
        script.to_str().expect("UTF-8"),
    ]);
    std::fs::write(
        fixture.root().join(".git/checks-green-trees"),
        format!("{}\n", head_tree(&fixture)),
    )
    .expect("the record is written");
    (fixture, canary)
}

/// The file's modification time set to `at`.
#[cfg(unix)]
fn set_mtime(path: &Path, at: std::time::SystemTime) {
    std::fs::File::options()
        .write(true)
        .open(path)
        .and_then(|file| file.set_modified(at))
        .expect("the mtime is set");
}

/// Whether the push ran the checks: it fails with their line.
fn ran_the_checks(output: &Output) -> bool {
    !output.status.success() && both(output).contains("check output")
}

/// `pre-push` tells a clean tree without running a filter of the repository (Q-7): a file under
/// an active filter older than the index and unchanged leaves the record to hold. A stat-dirty
/// one, its bytes as committed, as a file committed before its filter was set and then touched,
/// runs the checks, and so does a racily clean one, whose time falls in the index's second, below
/// it by a fraction; no filter runs in any.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn pre_push_runs_no_filter_to_tell_a_clean_tree() {
    let past = std::time::SystemTime::now() - std::time::Duration::from_secs(120);
    let (fixture, canary) = filtered_push("hooks-push-filter-clean", past);
    let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
    assert!(output.status.success(), "{}", both(&output));
    assert!(both(&output).contains("not run again"), "{}", both(&output));
    assert!(!canary.exists(), "pre-push ran the filter");

    // Its stat changed, still older than the index: stat-dirty, not racily clean.
    let (fixture, canary) = filtered_push("hooks-push-filter-dirty", past);
    set_mtime(
        &fixture.root().join("data.bin"),
        std::time::SystemTime::now() - std::time::Duration::from_secs(60),
    );
    let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
    assert!(ran_the_checks(&output), "{}", both(&output));
    assert!(!canary.exists(), "pre-push ran the filter");

    // A whole second, two hours back, and a tenth of a second into it; the index half a second
    // later.
    let second = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("after the epoch")
        .as_secs()
        - 7200;
    let file = std::time::UNIX_EPOCH + std::time::Duration::from_millis(second * 1000 + 100);
    let (fixture, canary) = filtered_push("hooks-push-filter-racy", file);
    set_mtime(
        &fixture.root().join(".git/index"),
        file + std::time::Duration::from_millis(500),
    );
    let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
    assert!(ran_the_checks(&output), "{}", both(&output));
    assert!(!canary.exists(), "pre-push ran the filter");
}

/// A checked-out submodule takes the tree as not clean before any git looks into it, whose own
/// filter would run for a stat-dirty file; a staged change of the gitlink of a submodule that is
/// not checked out runs the checks too, as the bash's status shows it.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn pre_push_takes_a_submodule_as_git_shows_it_without_looking_into_it() {
    let readme = "# Fixture\n\n- **Template release:** v0.14.2\n";
    let sub = Fixture::project("hooks-push-sub", CONFIG, readme);
    sub.write(".gitattributes", "f.txt filter=bait\n");
    sub.write("f.txt", "a\n");
    sub.commit("sub");
    let fixture = pushing(
        "hooks-push-submodule",
        "echo \"check output for the test\"\nexit 1",
    );
    let url = sub.root().to_str().expect("UTF-8");
    let added = fixture.git(&[
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "-q",
        "add",
        url,
        "sm",
    ]);
    assert!(added.status.success(), "{}", stderr(&added));
    fixture.commit("submodule");
    let canary = fixture.root().join(".git").join("canary");
    let script = fixture.root().join(".git").join("clean.sh");
    support::write_script(
        &script,
        &format!("#!/bin/sh\ntouch '{}'\ncat\n", canary.display()),
    );
    support::git_in(
        &fixture.root().join("sm"),
        &[
            "config",
            "filter.bait.clean",
            script.to_str().expect("UTF-8"),
        ],
    );
    set_mtime(
        &fixture.root().join("sm/f.txt"),
        std::time::SystemTime::now() + std::time::Duration::from_secs(60),
    );
    std::fs::write(
        fixture.root().join(".git/checks-green-trees"),
        format!("{}\n", head_tree(&fixture)),
    )
    .expect("the record is written");
    let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
    assert!(ran_the_checks(&output), "{}", both(&output));
    assert!(!canary.exists(), "pre-push ran the submodule's filter");

    // A submodule not checked out, its gitlink's next commit staged.
    let fixture = pushing(
        "hooks-push-gitlink",
        "echo \"check output for the test\"\nexit 1",
    );
    let first = stdout(&fixture.git(&["rev-parse", "HEAD"]))
        .trim()
        .to_owned();
    fixture.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{first},tools/sub"),
    ]);
    fixture.git(&["commit", "-q", "-m", "a submodule"]);
    let second = stdout(&fixture.git(&["rev-parse", "HEAD"]))
        .trim()
        .to_owned();
    fixture.git(&[
        "update-index",
        "--cacheinfo",
        &format!("160000,{second},tools/sub"),
    ]);
    std::fs::write(
        fixture.root().join(".git/checks-green-trees"),
        format!("{}\n", head_tree(&fixture)),
    )
    .expect("the record is written");
    let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
    assert!(ran_the_checks(&output), "{}", both(&output));
}

#[test]
fn a_record_that_cannot_be_written_lets_the_push_pass() {
    let fixture = pushing("hooks-push-unwritable", "exit 0");
    std::fs::create_dir_all(fixture.root().join(".git/checks-green-trees/blocked"))
        .expect("a directory where the record goes");
    let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
    assert!(output.status.success(), "{}", both(&output));
}

/// Writes the input to the standard input of `nuc`. A `nuc` that refuses before it reads its input
/// has closed the pipe, so a broken pipe is no failure here: the exit of `nuc` decides.
fn feed(child: &mut std::process::Child, input: &str) {
    use std::io::Write;
    let mut stdin = child.stdin.take().expect("a standard input");
    if let Err(e) = stdin.write_all(input.as_bytes()) {
        assert_eq!(
            e.kind(),
            std::io::ErrorKind::BrokenPipe,
            "the input is written: {e}"
        );
    }
}

/// `nuc hook pre-push` in the fixture, called directly with the standard input given.
fn decide_push(fixture: &Fixture, input: &str, vars: &[(&str, std::ffi::OsString)]) -> Output {
    decide_push_to(fixture, "origin", input, vars)
}

/// `nuc hook pre-push` in the fixture for a push to the remote, called directly with the standard
/// input given.
fn decide_push_to(
    fixture: &Fixture,
    remote: &str,
    input: &str,
    vars: &[(&str, std::ffi::OsString)],
) -> Output {
    decide_push_in(fixture.root(), remote, input, vars)
}

/// `nuc hook pre-push` in the directory for a push to the remote, called directly with the
/// standard input given.
fn decide_push_in(
    dir: &Path,
    remote: &str,
    input: &str,
    vars: &[(&str, std::ffi::OsString)],
) -> Output {
    let mut command = Command::new(NUC);
    cleared(&mut command)
        .current_dir(dir)
        .args(["hook", "pre-push", remote, "url"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    for (key, value) in vars {
        command.env(key, value);
    }
    let mut child = command.spawn().expect("nuc runs");
    feed(&mut child, input);
    child.wait_with_output().expect("nuc ends")
}

/// The line git hands `pre-push` for `feature` at `HEAD`.
fn push_line(fixture: &Fixture) -> String {
    let head = stdout(&fixture.git(&["rev-parse", "HEAD"]))
        .trim()
        .to_owned();
    format!(
        "refs/heads/feature {head} refs/heads/feature {}\n",
        "0".repeat(40)
    )
}

#[test]
fn malformed_standard_input_is_not_decided() {
    let fixture = pushing("hooks-push-malformed", "exit 0");
    let line = push_line(&fixture);
    assert_eq!(decide_push(&fixture, &line, &[]).status.code(), Some(3));
    for input in [
        "garbage\n",
        "a b c\n",
        &line.replace(' ', "\t"),
        &format!("{line}x y z w\n"),
    ] {
        let output = decide_push(&fixture, input, &[]);
        assert_eq!(output.status.code(), Some(2), "{input:?}");
        assert!(
            stderr(&output).contains("not decided"),
            "{}",
            stderr(&output)
        );
    }
}

#[test]
fn a_push_to_main_is_refused_at_its_ref_and_ends_in_its_key() {
    let fixture = pushing("hooks-push-main", "exit 0");
    let line = push_line(&fixture).replacen(" refs/heads/feature ", " refs/heads/main ", 1);
    let output = decide_push(&fixture, &line, &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.starts_with("refs/heads/main: hook/push-to-main: "),
        "{out}"
    );
    assert!(
        out.trim_end().ends_with(" [hook/push-to-main:main]"),
        "a refusal ends in its key: {out}"
    );
}

/// Verifies: Q-8 Q-9
#[test]
fn nuc_hook_pre_push_decides_and_writes_in_its_own_repository_only() {
    let fixture = pushing("hooks-push-target", "exit 0");
    let decoy = pushing("hooks-push-decoy", "exit 0");
    let git_dir = decoy.root().join(".git");
    let before = snapshot(decoy.root());
    let output = decide_push(
        &fixture,
        &push_line(&fixture),
        &[
            ("GIT_INDEX_FILE", git_dir.join("index").into_os_string()),
            (
                "GIT_CONFIG_PARAMETERS",
                "'core.hooksPath'='/nonexistent'".into(),
            ),
        ],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(fixture.root().join(".git/checks-pending-tree").exists());
    let output = decide_push(
        &fixture,
        &push_line(&fixture),
        &[
            ("GIT_DIR", git_dir.clone().into_os_string()),
            ("GIT_WORK_TREE", decoy.root().as_os_str().to_owned()),
        ],
    );
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(snapshot(decoy.root()), before, "the decoy changed");
}

/// Verifies: Q-1
#[test]
fn a_refusal_before_the_input_is_read_is_decided_by_its_exit() {
    let fixture = pushing("hooks-push-unread", "exit 0");
    let decoy = pushing("hooks-push-unread-decoy", "exit 0");
    // More than a pipe holds, so the write outlasts a nuc that refuses without reading it.
    let input = push_line(&fixture).repeat(1 << 12);
    let output = decide_push(
        &fixture,
        &input,
        &[("GIT_DIR", decoy.root().join(".git").into_os_string())],
    );
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn a_canary_token_shows_in_no_push_output_and_not_in_the_record() {
    let fixture = pushing(
        "hooks-push-token",
        "echo \"check output for the test\"\nexit 0",
    );
    fixture.write("docs/adr/draft-x.md", "");
    fixture.commit("draft");
    fixture.git(&[
        "config",
        "http.extraHeader",
        &format!("Authorization: Bearer {TOKEN}"),
    ]);
    let before = snapshot(fixture.root());
    let output = git_hooked(&fixture, Some(&built()), &TOKEN_VARS, PUSH);
    assert!(output.status.success(), "{}", both(&output));
    assert!(!both(&output).contains(TOKEN), "{}", both(&output));
    let written: Vec<_> = snapshot(fixture.root())
        .into_iter()
        .filter(|entry| !before.contains(entry))
        .collect();
    assert!(
        written
            .iter()
            .any(|(path, _)| path.ends_with("checks-green-trees"))
    );
    for (path, contents) in written {
        assert!(
            !String::from_utf8_lossy(&contents).contains(TOKEN),
            "{} holds the token",
            path.display()
        );
    }
}

/// `nuc hook pre-push --record` in the fixture, as the shim of the run named calls it.
fn record_as(fixture: &Fixture, run: &str) -> Output {
    let mut command = Command::new(NUC);
    cleared(&mut command)
        .current_dir(fixture.root())
        .args(["hook", "pre-push", "--record"])
        .env("NUC_HOOK_RUN", run)
        .output()
        .expect("nuc runs")
}

#[test]
fn a_push_records_its_own_tree_while_another_push_runs_from_the_same_worktree() {
    let fixture = pushing("hooks-push-race", "exit 0");
    let run = |name: &str| [("NUC_HOOK_RUN", std::ffi::OsString::from(name))];
    // Push A decides on the first tree; push B on a second, whose checks then go red.
    assert_eq!(
        decide_push(&fixture, &push_line(&fixture), &run("a"))
            .status
            .code(),
        Some(3)
    );
    fixture.write("second", "x\n");
    fixture.commit("second");
    let second = head_tree(&fixture);
    assert_eq!(
        decide_push(&fixture, &push_line(&fixture), &run("b"))
            .status
            .code(),
        Some(3)
    );
    // A's checks pass: it records no tree it did not decide.
    let output = record_as(&fixture, "a");
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(!green_trees(&fixture.root().join(".git")).contains(&second));
    // B's own record holds its tree.
    assert_eq!(record_as(&fixture, "b").status.code(), Some(0));
    assert_eq!(
        green_trees(&fixture.root().join(".git")),
        format!("{second}\n")
    );
}

/// A release before v0.14.2 is decided as v0.14.2 (API-toml-rules-and-hooks §5): not
/// refused, and a push of draft ADRs runs the checks with no notice, as on v0.14.2, though the bash
/// hooks of v0.8.1 and earlier told where the drafts take their numbers.
#[test]
fn a_release_before_v0_14_2_is_decided_as_v0_14_2() {
    for release in ["v0.4.0", "v0.8.1", "v0.10.0", "v0.14.1"] {
        let fixture = pushing(
            &format!("hooks-push-early-{release}"),
            "echo \"check output for the test\"\nexit 1",
        );
        fixture.write("README.md", &carrying(release));
        fixture.write("docs/adr/draft-x.md", "");
        fixture.commit("draft");
        let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
        assert!(ran_the_checks(&output), "{release}: {}", both(&output));
        assert!(
            !both(&output).contains("draft ADR"),
            "{release} gives the notice on drafts: {}",
            both(&output)
        );
    }
}

/// A push of a branch that carries a draft ADR, an ADR, and a draft that is no Markdown, on a tree
/// of v0.14.2, the floor, and of none, passes with green checks and says nothing of drafts, as the
/// bash hooks of v0.11.0 and later do (API-releases-from-v0-15-0 §11). The harness compared it
/// as the hook scenario push-drafts on the trees of v0.11.x.
#[test]
fn a_push_of_drafts_gives_no_notice_on_any_release() {
    for release in ["v0.14.2", "unreleased"] {
        let fixture = pushing(&format!("hooks-push-drafts-{release}"), "exit 0");
        fixture.write("README.md", &carrying(release));
        fixture.write("docs/adr/draft-x.md", "");
        fixture.write(&format!("docs/adr/{}.md", support::cat_id("SEC", "y")), "");
        fixture.write("docs/adr/draft-notes.txt", "");
        fixture.commit("draft");
        let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{release}: {}",
            both(&output)
        );
        assert!(
            !both(&output).to_lowercase().contains("draft"),
            "{release} gives a notice on drafts: {}",
            both(&output)
        );
    }
}

/// A `nuc.toml` that turns on `hook/push-fixups` alone.
const FIXUPS_ON: &str = "minimum = \"0.0.0\"\nrules = [\"hook/push-fixups\"]\n";

/// A fixture whose README and `nuc.toml` are those given, each where given and left untracked,
/// with one commit `start` on `main`, `origin/main` at it, and the branch `fix/x` checked out.
fn fixup_tree(name: &str, readme: Option<&str>, toml: Option<&str>) -> Fixture {
    let fixture = Fixture::new(name);
    if let Some(readme) = readme {
        fixture.write("README.md", readme);
    }
    if let Some(toml) = toml {
        fixture.write("nuc.toml", toml);
    }
    empty(&fixture, "start");
    fixture.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    fixture.git(&["switch", "-q", "-c", "fix/x"]);
    fixture
}

/// An empty commit in the fixture with the message given, each `-m` a paragraph.
fn empty(fixture: &Fixture, message: &str) {
    fixture.git(&["commit", "-q", "--allow-empty", "-m", message]);
}

/// The full and the short hash of the revision in the fixture.
fn hashes(fixture: &Fixture, rev: &str) -> (String, String) {
    let hash = |args: &[&str]| stdout(&fixture.git(args)).trim().to_owned();
    (
        hash(&["rev-parse", rev]),
        hash(&["rev-parse", "--short", rev]),
    )
}

/// The line git hands `pre-push` for a push of the revision to the remote ref.
fn sending(fixture: &Fixture, rev: &str, remote_ref: &str) -> String {
    let (object, _) = hashes(fixture, rev);
    format!("{remote_ref} {object} {remote_ref} {}\n", "0".repeat(40))
}

/// The output of a push of `HEAD` to the remote ref on the fixture.
fn push_head(fixture: &Fixture, remote_ref: &str) -> Output {
    decide_push(fixture, &sending(fixture, "HEAD", remote_ref), &[])
}

/// Asserts that the output refuses exactly the fixups given, each at the remote ref and named by
/// its short hash and subject, in the order given, each line ending in the rule's key.
fn refuses_fixups(output: &Output, remote_ref: &str, fixups: &[(&str, &str)]) {
    assert_eq!(output.status.code(), Some(1), "{}", both(output));
    let out = stdout(output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), fixups.len(), "{out}");
    for (line, (short, subject)) in lines.iter().zip(fixups) {
        assert!(
            line.starts_with(&format!(
                "{remote_ref}: hook/push-fixups: {short} '{subject}': "
            )),
            "{line}"
        );
        assert!(line.ends_with(" [hook/push-fixups:fixup]"), "{line}");
    }
}

/// Asserts that the output passes the push and prints nothing.
fn passes(output: &Output, case: &str) {
    assert_eq!(output.status.code(), Some(0), "{case}: {}", both(output));
    assert_eq!(stdout(output), "", "{case}");
}

/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn a_branch_bound_for_main_that_carries_fixups_is_refused_once_for_each() {
    let fixture = fixup_tree("hooks-fixups", Some(&carrying("v0.14.2")), Some(FIXUPS_ON));
    empty(&fixture, "work");
    empty(&fixture, "fixup! work");
    let (_, one) = hashes(&fixture, "HEAD");
    refuses_fixups(
        &push_head(&fixture, "refs/heads/fix/x"),
        "refs/heads/fix/x",
        &[(&one, "fixup! work")],
    );
    empty(&fixture, "squash! work");
    let (_, two) = hashes(&fixture, "HEAD");
    empty(&fixture, "amend! work");
    let (_, three) = hashes(&fixture, "HEAD");
    refuses_fixups(
        &push_head(&fixture, "refs/heads/fix/x"),
        "refs/heads/fix/x",
        &[
            (&three, "amend! work"),
            (&two, "squash! work"),
            (&one, "fixup! work"),
        ],
    );
    // Two refs bound for main, each with its own fixups, the deletion of a third beside them.
    let input = format!(
        "{}{}(delete) {} refs/heads/old {}\n",
        sending(&fixture, "HEAD~2", "refs/heads/docs/y"),
        sending(&fixture, "HEAD", "refs/heads/fix/x"),
        "0".repeat(40),
        hashes(&fixture, "HEAD").0
    );
    let output = decide_push(&fixture, &input, &[]);
    assert_eq!(output.status.code(), Some(1), "{}", both(&output));
    let out = stdout(&output);
    assert_eq!(
        out.matches("refs/heads/docs/y: hook/push-fixups: ").count(),
        1
    );
    assert_eq!(
        out.matches("refs/heads/fix/x: hook/push-fixups: ").count(),
        3
    );
}

/// The record of green trees does not spare a fixup: the rule refuses before any check.
///
/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn a_fixup_is_refused_on_a_clean_tree_the_record_holds() {
    let fixture = fixup_tree(
        "hooks-fixups-record",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    fixture.commit("fixup! work");
    let (_, short) = hashes(&fixture, "HEAD");
    std::fs::write(
        fixture.root().join(".git/checks-green-trees"),
        format!("{}\n", head_tree(&fixture)),
    )
    .expect("the record is written");
    refuses_fixups(
        &push_head(&fixture, "refs/heads/fix/x"),
        "refs/heads/fix/x",
        &[(&short, "fixup! work")],
    );
    // The same tree without the fixup passes on the record.
    fixture.git(&["commit", "-q", "--amend", "-m", "work"]);
    let output = push_head(&fixture, "refs/heads/fix/x");
    passes(&output, "the record");
    assert!(
        stderr(&output).contains("the checks passed on this tree before"),
        "{}",
        stderr(&output)
    );
}

/// Through the shim: a real `git push` of the branch is refused, with the key at the end.
///
/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn the_shim_refuses_the_push_of_a_fixup_bound_for_main() {
    let fixture = fixup_tree(
        "hooks-fixups-shim",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    fixture.git(&[
        "config",
        "core.hooksPath",
        &shims().display().to_string().replace('\\', "/"),
    ]);
    remote(&fixture);
    empty(&fixture, "fixup! work");
    let output = git_hooked(
        &fixture,
        Some(&built()),
        &[],
        &["push", "-q", "origin", "fix/x"],
    );
    assert!(!output.status.success(), "{}", both(&output));
    assert!(
        both(&output).contains("'fixup! work': a fixup on a branch bound for main"),
        "{}",
        both(&output)
    );
    assert!(
        both(&output).contains(" [hook/push-fixups:fixup]"),
        "{}",
        both(&output)
    );
    fixture.git(&["switch", "-q", "-c", "ticket/s/01-x"]);
    let output = git_hooked(
        &fixture,
        Some(&built()),
        &[],
        &["push", "-q", "origin", "ticket/s/01-x"],
    );
    assert!(output.status.success(), "{}", both(&output));
}

/// A push to a remote other than `origin` is bounded by `origin/main` all the same.
///
/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn origin_main_bounds_the_commits_of_a_push_to_any_remote() {
    let fixture = fixup_tree(
        "hooks-fixups-fork",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    empty(&fixture, "fixup! work");
    let (_, short) = hashes(&fixture, "HEAD");
    fixture.git(&["update-ref", "refs/remotes/fork/main", "HEAD"]);
    let input = sending(&fixture, "HEAD", "refs/heads/fix/x");
    refuses_fixups(
        &decide_push_to(&fixture, "fork", &input, &[]),
        "refs/heads/fix/x",
        &[(&short, "fixup! work")],
    );
}

/// A push from a bare repository judges no fixup: without a work tree there is no `nuc.toml`
/// to turn `hook/push-fixups` on, and no README to place, so the fixup passes as the rule's
/// default leaves it.
/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn a_push_from_a_bare_repository_judges_no_fixup() {
    let fixture = fixup_tree(
        "hooks-fixups-bare",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    fixture.commit("with the README and nuc.toml");
    empty(&fixture, "fixup! work");
    let input = sending(&fixture, "HEAD", "refs/heads/fix/x");
    refuses_fixups(
        &push_head(&fixture, "refs/heads/fix/x"),
        "refs/heads/fix/x",
        &[(&hashes(&fixture, "HEAD").1, "fixup! work")],
    );
    let bare = fixture.beside("bare");
    let _ = std::fs::remove_dir_all(&bare);
    support::git_in(
        fixture.root(),
        &["clone", "-q", "--bare", ".", &bare.display().to_string()],
    );
    let output = decide_push_in(&bare, "origin", &input, &[]);
    let _ = std::fs::remove_dir_all(&bare);
    passes(&output, "a bare repository");
}

/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn a_ticket_or_feat_branch_a_deletion_and_what_is_no_fixup_pass() {
    let fixture = fixup_tree(
        "hooks-fixups-pass",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    empty(&fixture, "work");
    empty(&fixture, "fixup! work");
    // main is the push hook/push-to-main refuses, turned off here.
    for remote_ref in [
        "refs/heads/ticket/s/01-x",
        "refs/heads/feat/topic",
        "refs/heads/main",
    ] {
        passes(&push_head(&fixture, remote_ref), remote_ref);
    }
    let (object, _) = hashes(&fixture, "HEAD");
    let deletion = format!("(delete) {} refs/heads/fix/x {object}\n", "0".repeat(40));
    passes(&decide_push(&fixture, &deletion, &[]), "a deletion");
    // A fixup origin/main already holds.
    fixture.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    empty(&fixture, "more work");
    passes(
        &push_head(&fixture, "refs/heads/fix/x"),
        "a fixup on origin/main",
    );
    for (case, message) in [
        (
            "a body that names fixup!",
            &["work", "folds fixup! in the body"][..],
        ),
        ("a subject without the blank", &["fixup!work"]),
        (
            "a subject that names it after its start",
            &["work on fixup! subjects"],
        ),
    ] {
        fixture.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        let mut args = vec!["commit", "-q", "--allow-empty"];
        for paragraph in message {
            args.extend(["-m", paragraph]);
        }
        fixture.git(&args);
        passes(&push_head(&fixture, "refs/heads/fix/x"), case);
    }
}

/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn without_origin_main_the_local_main_bounds_the_commits_and_without_either_all_count() {
    let fixture = fixup_tree(
        "hooks-fixups-bounds",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    fixture.git(&["switch", "-q", "main"]);
    empty(&fixture, "fixup! old");
    let (_, old) = hashes(&fixture, "HEAD");
    fixture.git(&["switch", "-q", "fix/x"]);
    fixture.git(&["reset", "-q", "--hard", "main"]);
    empty(&fixture, "work");
    // Each refusal's hint names the bound it rebases onto.
    let hints = |output: &Output, hint: &str| {
        for line in stdout(output).lines() {
            assert!(
                line.ends_with(&format!(": {hint} [hook/push-fixups:fixup]")),
                "{line}"
            );
        }
    };
    // origin/main at start: the fixup main took since is judged.
    let output = push_head(&fixture, "refs/heads/fix/x");
    refuses_fixups(&output, "refs/heads/fix/x", &[(&old, "fixup! old")]);
    hints(&output, "git rebase -i --autosquash origin/main");
    fixture.git(&["update-ref", "-d", "refs/remotes/origin/main"]);
    passes(&push_head(&fixture, "refs/heads/fix/x"), "main bounds");
    empty(&fixture, "fixup! new");
    let (_, new) = hashes(&fixture, "HEAD");
    let output = push_head(&fixture, "refs/heads/fix/x");
    refuses_fixups(&output, "refs/heads/fix/x", &[(&new, "fixup! new")]);
    hints(&output, "git rebase -i --autosquash main");
    fixture.git(&["update-ref", "-d", "refs/heads/main"]);
    let output = push_head(&fixture, "refs/heads/fix/x");
    refuses_fixups(
        &output,
        "refs/heads/fix/x",
        &[(&new, "fixup! new"), (&old, "fixup! old")],
    );
    hints(&output, "git rebase -i --autosquash --root");
}

/// No release decides whether the rule refuses: a tree of v0.12.3 and one of v0.14.2 refuse
/// alike, and so do a tree whose README names no release, one without a README, and one whose
/// README the hook cannot read, since no `hook/` rule reads it.
///
/// Verifies: API-hook-fixups-v0-14-2, API-releases-from-v0-15-0, API-toml-rules-and-hooks
#[test]
fn the_rule_refuses_on_every_release_and_without_a_release_line() {
    let readmes = [
        ("v0.12.3", Some(carrying("v0.12.3"))),
        ("v0.14.2", Some(carrying("v0.14.2"))),
        ("unreleased", Some(carrying("unreleased"))),
        ("no line", Some("# X\n".to_owned())),
        (
            "no release",
            Some("# X\n\n- **Template release:** -\n".to_owned()),
        ),
        (
            "a NUL byte",
            Some("# X\n\0\n- **Template release:** v0.14.2\n".to_owned()),
        ),
        ("no README", None),
    ];
    for (case, readme) in readmes {
        let fixture = fixup_tree(
            &format!("hooks-fixups-release-{}", case.replace(' ', "-")),
            readme.as_deref(),
            Some(FIXUPS_ON),
        );
        refuses_the_fixup(&fixture);
    }
}

/// Asserts that the push of `fix/x` with a fixup is refused, as on any tree, and that a push with
/// no ref bound for `main` passes.
fn refuses_the_fixup(fixture: &Fixture) {
    empty(fixture, "fixup! work");
    let output = push_head(fixture, "refs/heads/fix/x");
    let (_, short) = hashes(fixture, "HEAD");
    refuses_fixups(&output, "refs/heads/fix/x", &[(&short, "fixup! work")]);
    passes(&push_head(fixture, "refs/heads/ticket/s/01-x"), "ticket");
}

/// A README whose link leads outside the repository, and one the hook may not read, change
/// nothing: the rule reads no README.
///
/// Verifies: API-hook-fixups-v0-14-2, API-releases-from-v0-15-0, Q-12
#[cfg(unix)]
#[test]
fn a_readme_whose_link_leads_outside_or_that_cannot_be_read_changes_nothing() {
    let fixture = fixup_tree("hooks-fixups-readme-outside", None, Some(FIXUPS_ON));
    let outside = fixture.beside("outside");
    std::fs::write(&outside, carrying("v0.14.2")).expect("the outside file");
    std::os::unix::fs::symlink(&outside, fixture.root().join("README.md")).expect("a link");
    refuses_the_fixup(&fixture);
    let _ = std::fs::remove_file(&outside);

    use std::os::unix::fs::PermissionsExt;
    let fixture = fixup_tree(
        "hooks-fixups-readme-unreadable",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    let readme = fixture.root().join("README.md");
    std::fs::set_permissions(&readme, std::fs::Permissions::from_mode(0o000))
        .expect("the mode is set");
    refuses_the_fixup(&fixture);
    std::fs::set_permissions(&readme, std::fs::Permissions::from_mode(0o644))
        .expect("the mode is set back");
}

/// The rule ships off: a `nuc.toml` that does not list it, and a tree without one, refuse nothing
/// for a fixup, while without `nuc.toml` the rules that port a bash hook stay on. Off, it reads
/// nothing for itself: a README it could not read passes as before.
///
/// Verifies: API-hook-fixups-v0-14-2, API-releases-from-v0-15-0, API-toml-rules-and-hooks
#[test]
fn the_rule_refuses_only_where_nuc_toml_lists_it() {
    for (case, toml) in [
        (
            "unlisted",
            Some("minimum = \"0.0.0\"\nrules = [\"hook/push-to-main\"]\n"),
        ),
        ("without", None),
    ] {
        let fixture = fixup_tree(
            &format!("hooks-fixups-{case}"),
            Some(&carrying("v0.14.2")),
            toml,
        );
        empty(&fixture, "fixup! work");
        passes(&push_head(&fixture, "refs/heads/fix/x"), case);
        fixture.write("README.md", "# X\n\0\n- **Template release:** v0.14.2\n");
        passes(&push_head(&fixture, "refs/heads/fix/x"), case);
        let output = push_head(&fixture, "refs/heads/main");
        assert_eq!(output.status.code(), Some(1), "{case}: {}", both(&output));
        assert!(
            stdout(&output).starts_with("refs/heads/main: hook/push-to-main: "),
            "{case}: {}",
            stdout(&output)
        );
    }
}

/// git's subject joins the lines of the first paragraph by a blank.
///
/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn a_first_paragraph_of_fixup_and_rework_on_two_lines_is_a_fixup() {
    let fixture = fixup_tree(
        "hooks-fixups-paragraph",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    empty(&fixture, "fixup!\nrework");
    let (_, short) = hashes(&fixture, "HEAD");
    refuses_fixups(
        &push_head(&fixture, "refs/heads/fix/x"),
        "refs/heads/fix/x",
        &[(&short, "fixup! rework")],
    );
}

/// Asserts that the push is not decided, its message on the standard error.
fn not_decided(output: &Output, case: &str, message: &str) {
    assert_eq!(output.status.code(), Some(2), "{case}: {}", both(output));
    assert!(
        stderr(output).contains(message) && stderr(output).contains("— not decided"),
        "{case}: {}",
        stderr(output)
    );
    assert_eq!(stdout(output), "", "{case}");
}

/// A judged ref whose sent object names no commit the repository has, a missing object or a
/// blob, whose commits git cannot list, or whose bound names no commit, is not decided, as
/// `check-fixups.sh` refuses a ref that names no commit. Where the rule judges nothing, nothing is
/// read and the push passes as before; a push of `main` beside it is refused by its own rule.
///
/// Verifies: API-hook-fixups-v0-14-2, Q-1
#[test]
fn a_judged_ref_whose_commits_git_cannot_list_is_not_decided() {
    let line = |object: &str, branch: &str| {
        format!(
            "refs/heads/{branch} {object} refs/heads/{branch} {}\n",
            "0".repeat(40)
        )
    };
    let missing = "1".repeat(40);
    let fixture = fixup_tree(
        "hooks-fixups-missing",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    not_decided(
        &decide_push(&fixture, &line(&missing, "fix/x"), &[]),
        "a missing object",
        &format!("refs/heads/fix/x: {missing} names no commit the repository has"),
    );
    let blob = stdout(&fixture.git_with_input(&["hash-object", "-w", "--stdin"], b"x\n"))
        .trim()
        .to_owned();
    not_decided(
        &decide_push(&fixture, &line(&blob, "fix/x"), &[]),
        "a blob",
        &format!("refs/heads/fix/x: {blob} names no commit the repository has"),
    );
    // A commit whose parent the repository lacks, which git cannot walk past.
    let (tree, _) = hashes(&fixture, "HEAD^{tree}");
    let orphan = format!(
        "tree {tree}\nparent {missing}\nauthor a <a@b> 0 +0000\ncommitter a <a@b> 0 +0000\n\nwork\n"
    );
    let commit = stdout(&fixture.git_with_input(
        &["hash-object", "-t", "commit", "-w", "--stdin"],
        orphan.as_bytes(),
    ))
    .trim()
    .to_owned();
    not_decided(
        &decide_push(&fixture, &line(&commit, "fix/x"), &[]),
        "a missing parent",
        "refs/heads/fix/x: git cannot list the commits it sends",
    );
    // An origin/main whose object the repository lacks.
    let (head, _) = hashes(&fixture, "HEAD");
    std::fs::write(
        fixture.root().join(".git/refs/remotes/origin/main"),
        format!("{missing}\n"),
    )
    .expect("the ref is written");
    not_decided(
        &decide_push(&fixture, &line(&head, "fix/x"), &[]),
        "a missing bound",
        "refs/remotes/origin/main names no commit the repository has",
    );
    let fixture = fixup_tree(
        "hooks-fixups-missing-ticket",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    passes(
        &decide_push(&fixture, &line(&missing, "ticket/s/01-x"), &[]),
        "ticket",
    );
    let fixture = fixup_tree(
        "hooks-fixups-missing-main",
        Some(&carrying("v0.14.2")),
        Some("minimum = \"0.0.0\"\nrules = [\"hook/push-to-main\", \"hook/push-fixups\"]\n"),
    );
    let (head, _) = hashes(&fixture, "HEAD");
    let output = decide_push(
        &fixture,
        &format!("{}{}", line(&head, "main"), line(&missing, "fix/x")),
        &[],
    );
    assert_eq!(output.status.code(), Some(1), "{}", both(&output));
    assert!(
        stdout(&output).starts_with("refs/heads/main: hook/push-to-main: "),
        "{}",
        stdout(&output)
    );
}

/// A subject whose bytes are no UTF-8 is refused like any other, and makes the push not decided
/// nowhere: git hands it over as UTF-8 as its encoding leads it to, and a byte that would still be
/// no UTF-8 stands replaced.
///
/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn a_fixup_whose_subject_is_no_utf8_is_refused_all_the_same() {
    let fixture = fixup_tree(
        "hooks-fixups-bytes",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    let tree = stdout(&fixture.git(&["rev-parse", "HEAD^{tree}"]))
        .trim()
        .to_owned();
    let commit = fixture.git_with_input(&["commit-tree", &tree, "-p", "HEAD"], b"fixup! caf\xe9\n");
    let commit = stdout(&commit).trim().to_owned();
    fixture.git(&["reset", "-q", "--hard", &commit]);
    let (_, short) = hashes(&fixture, "HEAD");
    let output = push_head(&fixture, "refs/heads/fix/x");
    assert_eq!(output.status.code(), Some(1), "{}", both(&output));
    let out = stdout(&output);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(
        out.starts_with(&format!(
            "refs/heads/fix/x: hook/push-fixups: {short} 'fixup! caf"
        )),
        "{out}"
    );
}

/// The repository's own configuration cannot have git hand the subjects over in another
/// encoding, as UTF-16, which would hide every prefix. Linux only, where git's iconv is known to
/// write UTF-16.
///
/// Verifies: API-hook-fixups-v0-14-2, Q-1
#[cfg(target_os = "linux")]
#[test]
fn the_subjects_are_read_as_utf8_whatever_encoding_the_repository_asks_for() {
    let fixture = fixup_tree(
        "hooks-fixups-encoding",
        Some(&carrying("v0.14.2")),
        Some(FIXUPS_ON),
    );
    fixture.git(&["config", "i18n.logOutputEncoding", "UTF-16"]);
    empty(&fixture, "fixup! work");
    let (_, short) = hashes(&fixture, "HEAD");
    refuses_fixups(
        &push_head(&fixture, "refs/heads/fix/x"),
        "refs/heads/fix/x",
        &[(&short, "fixup! work")],
    );
}

/// The cases of the template's `check-fixups.txt` of v0.13.0, copied under `tests/passes/` at the
/// same blob, that judge a pull request into `main`, run as pushes: each history replayed,
/// `origin/main` at the pull request's base, and its head pushed to the branch checked out.
///
/// Verifies: API-hook-fixups-v0-14-2
#[test]
fn the_template_s_cases_of_a_pull_request_into_main_agree_as_pushes() {
    // A case the hook decides otherwise, with the reason the ADR gives (§1): a feat/ branch may
    // carry fixups until its rebuild, so the hook passes its push, and CI fails its pull request.
    let stands = ["a feat/ branch's pull request into main before its rebuild"];
    let table = include_str!("passes/check-fixups.txt");
    let mut run = 0;
    for line in table.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(" | ").collect();
        let [outcome, expected, name, args, history] = fields[..] else {
            panic!("a case of five fields: {line}");
        };
        let args: Vec<&str> = args.split(' ').collect();
        if args[0] != "main" {
            continue;
        }
        run += 1;
        let fixture = Fixture::new(&format!("hooks-fixups-case-{run}"));
        fixture
            .write("README.md", &carrying("v0.14.2"))
            .write("nuc.toml", FIXUPS_ON);
        empty(&fixture, "start");
        support::replay_history(&fixture, name, history);
        // A tag of the history by its full name: git looks a bare name up in `.git/` first, where
        // a file system that ignores case finds `HEAD` for `head`.
        let revision = |name: &str| match name {
            "base" | "head" => format!("refs/tags/{name}"),
            _ => name.to_owned(),
        };
        fixture.git(&["update-ref", "refs/remotes/origin/main", &revision(args[1])]);
        let branch = stdout(&fixture.git(&["symbolic-ref", "--short", "HEAD"]))
            .trim()
            .to_owned();
        let remote_ref = format!("refs/heads/{branch}");
        let sent = sending(&fixture, &revision(args[2]), &remote_ref);
        let output = decide_push(&fixture, &sent, &[]);
        if stands.contains(&name) {
            assert_eq!(
                outcome, "fail",
                "{name} agrees now: drop it from the cases that stand"
            );
            passes(&output, name);
            continue;
        }
        if outcome == "pass" {
            passes(&output, name);
            continue;
        }
        assert_eq!(output.status.code(), Some(1), "{name}: {}", both(&output));
        let out = stdout(&output);
        for subject in expected.split(" @ ").skip(1) {
            assert!(
                out.lines()
                    .any(|line| line.starts_with(&format!("{remote_ref}: "))
                        && line.contains(&format!("! {subject}': "))
                        && line.ends_with(" [hook/push-fixups:fixup]")),
                "{name}: {subject} is not named: {out}"
            );
        }
    }
    assert_eq!(run, 14, "the cases of a pull request into main");
}

/// `nuc hook reference-transaction prepared` in the fixture, with the updates given.
fn decide_updates(fixture: &Fixture, input: &str) -> Output {
    let mut command = Command::new(NUC);
    cleared(&mut command)
        .current_dir(fixture.root())
        .args(["hook", "reference-transaction", "prepared"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().expect("nuc runs");
    feed(&mut child, input);
    child.wait_with_output().expect("nuc ends")
}

#[test]
fn malformed_updates_are_not_decided_and_named() {
    let fixture = shimmed("hooks-updates-malformed");
    let head = stdout(&fixture.git(&["rev-parse", "HEAD"]))
        .trim()
        .to_owned();
    let zero = "0".repeat(40);
    let good = format!("{zero} {head} refs/heads/x\n");
    assert_eq!(decide_updates(&fixture, &good).status.code(), Some(0));
    for input in [
        "garbage\n",
        &format!("{zero} {head}\n"),
        &format!("{zero} {head} refs/heads/x extra\n"),
    ] {
        let output = decide_updates(&fixture, input);
        assert_eq!(output.status.code(), Some(2), "{input:?}");
        assert!(
            stderr(&output).contains("the standard input of reference-transaction holds a line"),
            "{}",
            stderr(&output)
        );
    }
}

#[test]
fn main_moves_only_to_what_origin_main_has_through_the_shim() {
    let fixture = shimmed_only("hooks-main-moves", "reference-transaction");
    let head = stdout(&fixture.git(&["rev-parse", "HEAD"]))
        .trim()
        .to_owned();
    fixture.git(&["update-ref", "refs/remotes/origin/main", &head]);
    fixture.git(&["switch", "-q", "-c", "ahead"]);
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "ahead"]);
    let output = git_hooked(
        &fixture,
        Some(&built()),
        &[],
        &["branch", "-f", "main", "ahead"],
    );
    assert!(!output.status.success(), "main moved past origin/main");
    assert!(
        both(&output)
            .contains("refs/heads/main: hook/main-moves: main moves only to what origin/main has"),
        "{}",
        both(&output)
    );
    assert!(
        both(&output).contains(" [hook/main-moves:main]"),
        "a refusal ends in its key: {}",
        both(&output)
    );
    let output = git_hooked(
        &fixture,
        Some(&built()),
        &[],
        &["commit", "-q", "--allow-empty", "-m", "x"],
    );
    assert!(output.status.success(), "{}", both(&output));
}

/// Linux alone, whose file systems take a ref name of bytes that are no UTF-8; that of macOS
/// refuses the name before git runs the hook.
#[cfg(target_os = "linux")]
#[test]
fn a_ref_name_that_is_no_utf8_is_no_malformed_update() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = shimmed_only("hooks-ref-bytes", "reference-transaction");
    let name = std::ffi::OsStr::from_bytes(b"caf\xe9");
    let output = cleared(&mut Command::new("git"))
        .env("PATH", path_with(Some(&built())))
        .current_dir(fixture.root())
        .arg("branch")
        .arg(name)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "{}", both(&output));
}

/// An ADR index merged by the driver `.gitattributes` names, its command the repository's shim;
/// `feature` and `feat/x` each append a row and set the rule as told, with `feat/x` checked out.
fn indexed(fixture: &Fixture, rule_feature: &str, rule_feat_x: &str) {
    let index = "docs/adr/README.md";
    let shim = shims()
        .join("merge-adr-index")
        .display()
        .to_string()
        .replace('\\', "/");
    fixture.git(&[
        "config",
        "merge.adr-index.driver",
        &format!("{shim} %O %A %B %S %X %Y"),
    ]);
    fixture
        .write(".gitattributes", "docs/adr/README.md merge=adr-index\n")
        .write(
            index,
            "Rule: one.\n\n| ADR |\n|-----|\n| [0001](0001-a.md) |\nAfter: one.\n",
        );
    fixture.commit("index");
    let edit = |rule: &str, row: &str| {
        fixture.write(
            index,
            &format!(
                "Rule: {rule}.\n\n| ADR |\n|-----|\n| [0001](0001-a.md) |\n{row}\nAfter: one.\n"
            ),
        );
        fixture.commit("row");
    };
    fixture.git(&["switch", "-q", "-c", "feature"]);
    edit(rule_feature, "| [0002](0002-b.md) |");
    fixture.git(&["switch", "-q", "-c", "feat/x", "main"]);
    edit(rule_feat_x, "| [draft-c](draft-c.md) |");
}

#[test]
fn the_driver_keeps_both_rows_and_stops_on_a_rule_both_sides_changed() {
    let fixture = shimmed_only("hooks-driver-rows", "merge-adr-index");
    indexed(&fixture, "one", "one");
    let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
    assert!(output.status.success(), "{}", both(&output));
    assert_eq!(
        std::fs::read_to_string(fixture.root().join("docs/adr/README.md")).expect("the index"),
        "Rule: one.\n\n| ADR |\n|-----|\n| [0001](0001-a.md) |\n| [draft-c](draft-c.md) |\n| [0002](0002-b.md) |\nAfter: one.\n"
    );

    let fixture = shimmed_only("hooks-driver-prose", "merge-adr-index");
    indexed(&fixture, "two", "three");
    let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
    assert!(!output.status.success(), "a rule both sides changed merged");
    let index =
        std::fs::read_to_string(fixture.root().join("docs/adr/README.md")).expect("the index");
    assert!(index.starts_with("<<<<<<< HEAD\nRule: three.\n"), "{index}");
    assert!(index.contains("\n>>>>>>> feature\n"), "{index}");
}

/// Verifies: SEC-git-transport-on-users-route, Q-9
#[test]
fn the_driver_takes_the_conflict_style_from_the_repository_never_from_the_environment() {
    let base_section = "\n||||||| ";

    // `git -c` hands the setting on in GIT_CONFIG_PARAMETERS, which the cleared environment of
    // SEC-git-transport-on-users-route does not pass to the git `nuc` runs: the markers stay
    // plain.
    let fixture = shimmed_only("hooks-driver-style-env", "merge-adr-index");
    indexed(&fixture, "two", "three");
    // Plain in the repository as well; `-c` outranks it.
    fixture.git(&["config", "merge.conflictStyle", "merge"]);
    let merge: Vec<&str> = ["-c", "merge.conflictStyle=diff3"]
        .into_iter()
        .chain(MERGE.iter().copied())
        .collect();
    let output = git_hooked(&fixture, Some(&built()), &[], &merge);
    assert!(!output.status.success(), "a rule both sides changed merged");
    let index =
        std::fs::read_to_string(fixture.root().join("docs/adr/README.md")).expect("the index");
    assert!(index.starts_with("<<<<<<< HEAD\n"), "{index}");
    assert!(!index.contains(base_section), "{index}");

    // The repository's own configuration reaches it: the markers carry the base.
    let fixture = shimmed_only("hooks-driver-style-repo", "merge-adr-index");
    indexed(&fixture, "two", "three");
    fixture.git(&["config", "merge.conflictStyle", "diff3"]);
    let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
    assert!(!output.status.success(), "a rule both sides changed merged");
    let index =
        std::fs::read_to_string(fixture.root().join("docs/adr/README.md")).expect("the index");
    assert!(index.contains(base_section), "{index}");
}

/// Verifies: TEST-fixtures-keep-own-home
#[test]
fn a_global_conflict_style_of_the_parent_reaches_neither_git_nor_nuc() {
    if std::env::var_os(support::HOME_CHILD).is_none() {
        support::rerun_under_a_home(
            "a_global_conflict_style_of_the_parent_reaches_neither_git_nor_nuc",
            "[merge]\n\tconflictStyle = diff3\n",
            &[],
        );
        return;
    }
    // The fixture sets no conflict style of its own, so a base section would come from the
    // parent's global configuration, through git or through `nuc`.
    let fixture = shimmed_only("hooks-driver-style-home", "merge-adr-index");
    indexed(&fixture, "two", "three");
    let output = git_hooked(&fixture, Some(&built()), &[], MERGE);
    assert!(!output.status.success(), "a rule both sides changed merged");
    let index =
        std::fs::read_to_string(fixture.root().join("docs/adr/README.md")).expect("the index");
    assert!(index.starts_with("<<<<<<< HEAD\n"), "{index}");
    assert!(!index.contains("\n||||||| "), "{index}");
}

/// Verifies: Q-8
#[test]
fn the_driver_writes_nothing_outside_the_repository_and_ignores_a_fourth_label() {
    let fixture = shimmed_only("hooks-driver-scratch", "merge-adr-index");
    indexed(&fixture, "one", "one");
    let shim = shims()
        .join("merge-adr-index")
        .display()
        .to_string()
        .replace('\\', "/");
    fixture.git(&[
        "config",
        "merge.adr-index.driver",
        &format!("{shim} %O %A %B %S %X %Y %P"),
    ]);
    let tmp = fixture.beside("tmp");
    std::fs::create_dir_all(&tmp).expect("a temporary directory of its own");
    let tmp_text = tmp.display().to_string();
    let output = git_hooked(
        &fixture,
        Some(&built()),
        &[
            ("TMPDIR", &tmp_text),
            ("TMP", &tmp_text),
            ("TEMP", &tmp_text),
        ],
        MERGE,
    );
    assert!(output.status.success(), "{}", both(&output));
    assert!(
        std::fs::read_dir(&tmp).expect("readable").next().is_none(),
        "the driver wrote into the temporary directory"
    );
    let left: Vec<_> = std::fs::read_dir(fixture.root().join(".git"))
        .expect("the git directory")
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("nuc-merge"))
        .collect();
    assert!(left.is_empty(), "the driver left its scratch directory");
    let _ = std::fs::remove_dir_all(tmp);
}

/// `nuc hook <hook>` called directly in the fixture, with the variables given, after setting up
/// the state git would hand it and with the arguments and standard input git would. A shim this
/// does not know fails the test, as `trigger` does.
fn direct(fixture: &Fixture, hook: &str, vars: &[(&str, std::ffi::OsString)]) -> Output {
    let (args, input): (Vec<String>, String) = match hook {
        "pre-commit" => {
            conflicted(fixture);
            (vec![], String::new())
        }
        "pre-merge-commit" => {
            merging(fixture);
            fixture.git(&["merge", "-q", "--no-commit", "--no-ff", "feature"]);
            (vec![], String::new())
        }
        "pre-push" => {
            remote(fixture);
            fixture.git(&["switch", "-q", "-c", "feature"]);
            (
                vec!["origin".to_owned(), "url".to_owned()],
                push_line(fixture),
            )
        }
        "reference-transaction" => {
            let head = stdout(&fixture.git(&["rev-parse", "HEAD"]))
                .trim()
                .to_owned();
            // An update of `main`, which the hook reads past its early exit.
            (
                vec!["prepared".to_owned()],
                format!("{head} {head} refs/heads/main\n"),
            )
        }
        "merge-adr-index" => {
            fixture
                .write("base.md", "Rule: one.\n| [0001](0001-a.md) |\n")
                .write(
                    "ours.md",
                    "Rule: one.\n| [0001](0001-a.md) |\n| [0002](0002-b.md) |\n",
                )
                .write(
                    "theirs.md",
                    "Rule: one.\n| [0001](0001-a.md) |\n| [0003](0003-c.md) |\n",
                );
            (
                ["base.md", "ours.md", "theirs.md"]
                    .map(str::to_owned)
                    .to_vec(),
                String::new(),
            )
        }
        other => panic!("no direct call of the shim '{other}': add it here"),
    };
    call(fixture, hook, &args, &input, vars)
}

/// `nuc hook <hook>` called in the fixture with these arguments, standard input, and variables.
fn call(
    fixture: &Fixture,
    hook: &str,
    args: &[String],
    input: &str,
    vars: &[(&str, std::ffi::OsString)],
) -> Output {
    let mut command = Command::new(NUC);
    cleared(&mut command)
        .current_dir(fixture.root())
        .args(["hook", hook])
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    for (key, value) in vars {
        command.env(key, value);
    }
    let mut child = command.spawn().expect("nuc runs");
    feed(&mut child, input);
    child.wait_with_output().expect("nuc ends")
}

/// A check script that records that it ran into `canary-ran` at the fixture's root.
fn canary(fixture: &Fixture) -> PathBuf {
    let canary = fixture.root().join("canary-ran");
    let script = format!(
        "#!/bin/sh\necho ran >> \"{}\"\n",
        canary.display().to_string().replace('\\', "/")
    );
    fixture
        .write("scripts/check-all.sh", &script)
        .write("scripts/check-docs.sh", &script);
    canary
}

/// Verifies: Q-7
#[test]
fn nuc_hook_runs_no_script_of_the_repository_for_any_shim() {
    for hook in every_shim() {
        let fixture = shimmed_only(&format!("hooks-canary-{hook}"), &hook);
        let canary = canary(&fixture);
        let output = direct(&fixture, &hook, &[]);
        // The hooks that have a check answer that it be run, and still run nothing themselves.
        let answer = match hook.as_str() {
            "pre-commit" | "pre-merge-commit" | "pre-push" => 3,
            _ => 0,
        };
        assert_eq!(
            output.status.code(),
            Some(answer),
            "{hook}: {}",
            both(&output)
        );
        assert!(!canary.exists(), "nuc hook {hook} ran a script itself");
    }
}

/// Verifies: Q-9
#[test]
fn nuc_hook_leaves_a_decoy_in_the_environment_untouched_for_any_shim() {
    for hook in every_shim() {
        let decoy = Fixture::project(&format!("hooks-decoy-{hook}"), CONFIG, README);
        let git_dir = decoy.root().join(".git");
        let before = snapshot(decoy.root());
        let vars = [
            ("GIT_DIR", git_dir.clone().into_os_string()),
            ("GIT_WORK_TREE", decoy.root().as_os_str().to_owned()),
            ("GIT_INDEX_FILE", git_dir.join("index").into_os_string()),
            (
                "GIT_CONFIG_PARAMETERS",
                "'core.hooksPath'='/nonexistent-decoy-hooks'".into(),
            ),
        ];
        let fixture = shimmed_only(&format!("hooks-decoy-target-{hook}"), &hook);
        if hook == "reference-transaction" {
            // A transaction that touches no `main` passes before the hook reads any git state.
            let head = stdout(&fixture.git(&["rev-parse", "HEAD"]))
                .trim()
                .to_owned();
            let input = format!("{head} {head} refs/heads/feature\n");
            let output = call(&fixture, &hook, &["prepared".to_owned()], &input, &vars);
            assert_eq!(output.status.code(), Some(0), "{hook}: {}", both(&output));
        }
        let output = direct(&fixture, &hook, &vars);
        if hook == "merge-adr-index" {
            // The driver merges the files git names it, in the repository git runs it in, and
            // holds the union of their rows.
            assert_eq!(output.status.code(), Some(0), "{hook}: {}", both(&output));
            let ours = std::fs::read_to_string(fixture.root().join("ours.md")).expect("ours");
            assert!(
                ours.contains("0002-b.md") && ours.contains("0003-c.md"),
                "{ours}"
            );
        } else {
            // Handed another git directory than the one it finds, a hook that would decide on the
            // git state does not decide; for `reference-transaction` that is an update of `main`.
            assert_eq!(output.status.code(), Some(2), "{hook}: {}", both(&output));
        }
        let after = snapshot(decoy.root());
        assert!(
            after == before,
            "{hook} changed the decoy: {:?}",
            support::changed(&before, &after)
        );
    }
}

/// The fixture of `hook`, its checks green and the token in its configuration, run by `run`
/// through git: the output and the files the run wrote.
fn through_git(name: &str, hook: &str, run: &dyn Fn(&Fixture, &[&str]) -> Output) -> Run {
    let fixture = shimmed_only(name, hook);
    checks(&fixture, 0);
    docs(&fixture, 0);
    // A commit on `main` moves it, which `reference-transaction` decides past its early exit;
    // with this shim alone no other refuses the commit.
    let args: &[&str] = if hook == "reference-transaction" {
        &["commit", "-q", "--allow-empty", "-m", "x"]
    } else {
        trigger(&fixture, hook)
    };
    fixture.git(&[
        "config",
        "http.extraHeader",
        &format!("Authorization: Bearer {TOKEN}"),
    ]);
    let before = snapshot(fixture.root());
    let output = run(&fixture, args);
    // Each run passes, so that `nuc` was reached and decided: a shim without it refuses.
    assert!(output.status.success(), "{hook}: {}", both(&output));
    let written = snapshot(fixture.root())
        .into_iter()
        .filter(|entry| !before.contains(entry))
        .collect();
    (output, written)
}

/// Verifies: Q-10
#[test]
fn a_canary_token_shows_in_no_output_and_no_file_for_any_shim() {
    for hook in every_shim() {
        let (output, written) = through_git(&format!("hooks-token-{hook}"), &hook, &|f, args| {
            git_hooked(f, Some(&built()), &TOKEN_VARS, args)
        });
        assert!(!both(&output).contains(TOKEN), "{hook}: {}", both(&output));
        for (path, contents) in written {
            assert!(
                !String::from_utf8_lossy(&contents).contains(TOKEN),
                "{hook}: {} holds the token",
                path.display()
            );
        }
    }
}

/// Verifies: Q-11
#[cfg(target_os = "linux")]
#[test]
fn the_network_blocked_changes_no_shim() {
    let offline = |fixture: &Fixture, args: &[&str]| {
        cleared(&mut Command::new("unshare"))
            .args(["--net", "--map-current-user", "--", "git"])
            .args(args)
            .env("PATH", path_with(Some(&built())))
            .envs(TOKEN_VARS)
            .current_dir(fixture.root())
            .output()
            .expect("unshare runs")
    };
    for hook in every_shim() {
        let (on, _) = through_git(&format!("hooks-online-{hook}"), &hook, &|f, args| {
            git_hooked(f, Some(&built()), &TOKEN_VARS, args)
        });
        let (off, _) = through_git(&format!("hooks-offline-{hook}"), &hook, &offline);
        assert_eq!(
            off.status.code(),
            on.status.code(),
            "{hook}: {}",
            both(&off)
        );
        assert_eq!(untimed(&both(&off)), untimed(&both(&on)), "{hook}");
    }
}

/// A stand-in `nuc` that writes each call's arguments, one line a call, each argument ended by
/// `|`, into `calls` beside the fixture, answers `nuc hook` with the shell code, and `nuc gate`
/// with exit 0.
fn logging(fixture: &Fixture, code: &str) -> (PathBuf, PathBuf) {
    let calls = fixture.beside("calls");
    let _ = std::fs::remove_file(&calls);
    let log = calls.display().to_string().replace('\\', "/");
    let bin = stand_in(
        fixture,
        &format!(
            "printf '%s|' \"$@\" >> '{log}'\necho >> '{log}'\n[ \"$1\" = gate ] && exit 0\n{code}"
        ),
    );
    (bin, calls)
}

/// Each shim runs `nuc gate --changed` or `nuc gate --only "Documentation consistency"` only where
/// the contract says: `pre-commit` the one on 3 and the other on 4, `pre-merge-commit` the
/// documentation check on 3, `pre-push` the checks on 3 and then `--record`; on 0 none, and the
/// shims that run no check never.
/// Verifies: API-hook-checks-without-runner
#[test]
fn a_shim_runs_nuc_gate_only_where_the_contract_says() {
    let docs = "gate|--only|Documentation consistency|--verbose|";
    for (hook, answer, gate) in [
        ("pre-commit", 3, Some("gate|--changed|")),
        ("pre-commit", 4, Some(docs)),
        ("pre-commit", 0, None),
        ("pre-merge-commit", 3, Some(docs)),
        ("pre-merge-commit", 0, None),
        ("pre-push", 3, Some("gate|--changed|")),
        ("pre-push", 0, None),
        ("reference-transaction", 0, None),
        ("merge-adr-index", 0, None),
    ] {
        let fixture = shimmed_only(&format!("hooks-gate-{hook}-{answer}"), hook);
        let args = trigger(&fixture, hook);
        let (bin, calls) = logging(&fixture, &format!("exit {answer}"));
        let output = git_hooked(&fixture, Some(&bin), &[], args);
        assert!(
            output.status.success(),
            "{hook} {answer}: {}",
            both(&output)
        );
        let calls = std::fs::read_to_string(&calls).expect("nuc was called");
        let lines: Vec<&str> = calls.lines().collect();
        assert!(
            lines[0].starts_with(&format!("hook|{hook}|")),
            "{hook}: {calls}"
        );
        let gates: Vec<&&str> = lines.iter().filter(|l| l.starts_with("gate|")).collect();
        assert_eq!(
            gates,
            gate.iter().collect::<Vec<_>>(),
            "{hook} {answer}: {calls}"
        );
        if hook == "pre-push" && answer == 3 {
            assert_eq!(lines.last(), Some(&"hook|pre-push|--record|"), "{calls}");
        }
        let _ = std::fs::remove_dir_all(bin);
    }
}

/// A `nuc` older than the one that brings `nuc gate` answers 3 or 4 and refuses `gate` as a command
/// it does not know: each shim that runs a check refuses red with the key of its hook rule, as a
/// check that cannot run. A `nuc.toml` whose `minimum` names the `nuc` of the shims stops such a
/// `nuc` before, as `every_shim_stops_with_a_nuc_too_old` shows.
/// Verifies: API-hook-checks-without-runner, G-5, Q-1
#[test]
fn a_nuc_without_gate_is_refused_by_every_shim_that_runs_a_check() {
    for (hook, answer, key) in [
        ("pre-commit", 3, "[hook/merge-checks:red]"),
        ("pre-commit", 4, "[hook/commit-docs:red]"),
        ("pre-merge-commit", 3, "[hook/merge-docs:red]"),
        ("pre-push", 3, "[hook/push-checks:red]"),
    ] {
        let fixture = shimmed_only(&format!("hooks-old-gate-{hook}-{answer}"), hook);
        let args = trigger(&fixture, hook);
        let bin = stand_in(
            &fixture,
            &format!(
                "if [ \"$1\" = gate ]; then echo \"nuc: unknown command 'gate'\" >&2; exit 2; fi\n\
                 exit {answer}"
            ),
        );
        let output = git_hooked(&fixture, Some(&bin), &[], args);
        assert!(!output.status.success(), "{hook} {answer} passed");
        assert!(
            both(&output).contains("unknown command 'gate'")
                && both(&output).contains(&format!("{hook}: refused — "))
                && both(&output).contains(key),
            "{hook} {answer}: {}",
            both(&output)
        );
        let _ = std::fs::remove_dir_all(bin);
    }
}

/// `nuc hook` in the fixture called directly for `pre-commit` on a branch, and for
/// `pre-merge-commit` in a merge stopped before its commit: the two exit codes.
fn docs_answers(fixture: &Fixture) -> (Option<i32>, Option<i32>) {
    let commit = decide(fixture);
    fixture.git(&["switch", "-q", "-c", "topic", "main"]);
    fixture.git(&["merge", "-q", "--no-commit", "--no-ff", "feature"]);
    let merge = fixture.nuc(&["hook", "pre-merge-commit"]);
    (commit.status.code(), merge.status.code())
}

/// A fixture with a documentation check and a runner of the text given, `None` for none, on
/// `feature`, one commit ahead of `main`.
fn labelled(name: &str, runner_text: Option<&str>) -> Fixture {
    let fixture = shimmed(name);
    fixture.write(
        "scripts/check-docs.sh",
        "#!/usr/bin/env bash\necho \"docs output for the test\"\n",
    );
    if let Some(text) = runner_text {
        fixture.write("scripts/check-all.sh", text);
    }
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write("f", "feature\n");
    fixture.git(&["add", "f"]);
    fixture.git(&["commit", "-q", "-m", "feature"]);
    fixture
}

/// `nuc hook` reads the template's runner of v0.13.2, with its range arrays and its host loop,
/// through the reader of `nuc gate`: where it carries `Documentation consistency`, `pre-commit`
/// answers 4 off `main` and `nuc gate --only` runs that check; where it does not, the hook answers
/// 0, as for any list it reads.
/// Verifies: API-hook-checks-without-runner, API-gate-runs-runner-lists
#[test]
fn the_hook_reads_the_runner_of_v0_13_2_for_the_documentation_check() {
    let runner = support::gate::runner_copy("check-all.v0-13-2");
    let fixture = labelled("hooks-label-v0-13-2", Some(&runner));
    support::gate::host_library(&fixture);
    // An unreadable runner answered 4 as well; the run of --only and the runner without the
    // label below are what tell that the hook reads it.
    assert_eq!(decide(&fixture).status.code(), Some(4));
    let output = fixture.nuc(&["gate", "--only", "Documentation consistency"]);
    let out = stderr(&output);
    assert_eq!(output.status.code(), Some(0), "{out}");
    assert!(
        out.starts_with("ok: Documentation consistency (")
            && out.contains(" — docs output for the test\n"),
        "{out}"
    );

    let without: String = runner
        .lines()
        .filter(|line| !line.contains("\"Documentation consistency\""))
        .map(|line| format!("{line}\n"))
        .collect();
    let fixture = labelled("hooks-label-v0-13-2-without", Some(&without));
    assert_eq!(docs_answers(&fixture), (Some(0), Some(0)));
}

/// The shims run the documentation check by its label, so `nuc hook pre-commit` answers 0 in place
/// of 4, and `nuc hook pre-merge-commit` 0 in place of 3, where the runner's list lacks the label
/// `Documentation consistency`, byte for byte, or the runner is missing or no file. A runner it
/// cannot read, or whose list `nuc gate` cannot read, answers the check, and the shim then refuses
/// red, as `nuc gate` refuses the same runner; so does one that leads outside the repository,
/// which `nuc hook` does not read (Q-12).
/// Verifies: API-hook-checks-without-runner, G-2, Q-1, Q-12
#[test]
fn the_documentation_check_is_answered_by_the_label_and_an_unreadable_runner_carries_it() {
    let listed = "run \"Documentation consistency\" scripts/check-docs.sh\n";
    for (case, text, answers) in [
        ("listed", Some(listed), (Some(4), Some(3))),
        ("missing", None, (Some(0), Some(0))),
        (
            "other",
            Some("run \"Docs\" scripts/check-docs.sh\n"),
            (Some(0), Some(0)),
        ),
        (
            "spaced",
            Some("run \"Documentation consistency \" scripts/check-docs.sh\n"),
            (Some(0), Some(0)),
        ),
        (
            "commented",
            Some(
                "run \"Docs\" scripts/check-docs.sh\n# run \"Documentation consistency\" scripts/check-docs.sh\n",
            ),
            (Some(0), Some(0)),
        ),
        (
            "unreadable",
            Some("run \"Documentation $x\" scripts/check-docs.sh\n"),
            (Some(4), Some(3)),
        ),
    ] {
        let fixture = labelled(&format!("hooks-label-{case}"), text);
        assert_eq!(docs_answers(&fixture), answers, "{case}");
    }
    let fixture = labelled("hooks-label-directory", None);
    std::fs::create_dir_all(fixture.root().join("scripts/check-all.sh")).expect("a directory");
    assert_eq!(docs_answers(&fixture), (Some(0), Some(0)), "a directory");

    let fixture = labelled(
        "hooks-label-unreadable-shim",
        Some("run \"Documentation $x\" scripts/check-docs.sh\n"),
    );
    let output = commit(&fixture, Some(&built()));
    assert!(!output.status.success(), "{}", both(&output));
    assert!(
        both(&output).contains("cannot read") && both(&output).contains("[hook/commit-docs:red]"),
        "{}",
        both(&output)
    );

    #[cfg(unix)]
    {
        let fixture = labelled("hooks-label-outside", None);
        let outside = fixture.beside("runner");
        std::fs::write(&outside, listed).expect("a runner outside");
        std::os::unix::fs::symlink(&outside, fixture.root().join("scripts/check-all.sh"))
            .expect("a link");
        let output = commit(&fixture, Some(&built()));
        let _ = std::fs::remove_file(&outside);
        assert!(!output.status.success(), "{}", both(&output));
        assert!(
            both(&output).contains("[hook/commit-docs:red]")
                && !both(&output).contains("docs output for the test"),
            "{}",
            both(&output)
        );
        let fixture = labelled("hooks-label-outside-direct", None);
        let outside = fixture.beside("runner");
        std::fs::write(&outside, "run \"Docs\" scripts/check-docs.sh\n").expect("outside");
        std::os::unix::fs::symlink(&outside, fixture.root().join("scripts/check-all.sh"))
            .expect("a link");
        let answers = docs_answers(&fixture);
        let _ = std::fs::remove_file(&outside);
        assert_eq!(answers, (Some(4), Some(3)), "a runner outside is not read");
    }
}

/// A `nuc.toml` that turns on the rules of the checks a commit, a merge, and a push run.
const CHECKS_ON: &str = "minimum = \"0.0.0\"\nrules = [\"hook/commit-docs\", \
                         \"hook/merge-checks\", \"hook/merge-docs\", \"hook/push-checks\"]\n";

/// A fixture without a runner on `feature`, one commit ahead of `main`, with a remote, and with the
/// README and the `nuc.toml` given committed on `main`.
fn runnerless(name: &str, readme: Option<&str>, toml: Option<&str>) -> Fixture {
    let fixture = shimmed(name);
    remote(&fixture);
    if let Some(text) = readme {
        fixture.write("README.md", text);
    }
    if let Some(text) = toml {
        fixture.write("nuc.toml", text);
    }
    fixture.write("base", "base\n");
    fixture.commit("base");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write("f", "feature\n");
    fixture.commit("feature");
    fixture
}

/// A commit on `feature`, a merge of it into another branch, and a push of it, each through its
/// shim with the built `nuc`, in the order the keys of their checks are given.
fn through_the_shims(fixture: &Fixture) -> [Output; 3] {
    let nuc = built();
    let commit = commit(fixture, Some(&nuc));
    let push = git_hooked(fixture, Some(&nuc), &[], PUSH);
    fixture.git(&["switch", "-q", "-c", "topic", "main"]);
    let merge = git_hooked(fixture, Some(&nuc), &[], MERGE);
    [commit, merge, push]
}

/// Without a runner, on a tree with a `nuc.toml` that turns the rules on, a commit, a merge, and a
/// push run their checks where the README names no release `nuc` knows to ship a runner. Where it
/// names v0.15.0, a release after it, or `unreleased`, `nuc gate` runs the list `nuc` carries for
/// v0.15.0. Where it names no release, `nuc gate` has no list, so the shims refuse red. Where it
/// names the newest release `nuc` knows to ship a runner or an earlier one, where `nuc.toml` is
/// missing, and where it turns the rules off, each passes.
/// Verifies: API-hook-checks-without-runner, G-2, Q-1
#[test]
fn without_a_runner_a_hook_checks_where_no_known_release_ships_one() {
    let newest = format!("v{}", nuc::placement::newest());
    let carried = nuc::catalogue::TEMPLATE
        .lines()
        .map(|(release, ..)| release);
    let runner = format!("v{}", carried.max().expect("nuc carries blobs"));
    let named = |release: &str| Some(carrying(release));
    for (case, readme) in [
        ("listed", named(&newest)),
        ("newer", named("v99.0.0")),
        ("unreleased", named("unreleased")),
    ] {
        let name = format!("hooks-runnerless-{case}");
        let fixture = runnerless(&name, readme.as_deref(), Some(CHECKS_ON));
        assert_eq!(docs_answers(&fixture), (Some(4), Some(3)), "{case}");
        let fixture = runnerless(&format!("{name}-shims"), readme.as_deref(), Some(CHECKS_ON));
        for output in through_the_shims(&fixture) {
            let said = both(&output);
            assert!(said.contains("Documentation consistency"), "{case}: {said}");
            assert!(!said.contains("scripts/check-all.sh"), "{case}: {said}");
        }
    }
    for (case, readme) in [
        ("no-line", Some("# X\n".to_owned())),
        ("no-tag", named("none")),
        ("no-readme", None),
    ] {
        let name = format!("hooks-runnerless-{case}");
        let fixture = runnerless(&name, readme.as_deref(), Some(CHECKS_ON));
        assert_eq!(docs_answers(&fixture), (Some(4), Some(3)), "{case}");
        let fixture = runnerless(&format!("{name}-shims"), readme.as_deref(), Some(CHECKS_ON));
        for (output, key) in through_the_shims(&fixture).iter().zip([
            "[hook/commit-docs:red]",
            "[hook/merge-docs:red]",
            "[hook/push-checks:red]",
        ]) {
            let said = both(output);
            assert!(!output.status.success(), "{case}: {key}: {said}");
            assert!(said.contains(key), "{case}: {key}: {said}");
            assert!(
                said.contains("scripts/check-all.sh: not found"),
                "{case}: {key}: {said}"
            );
        }
    }
    let rules_off = "minimum = \"0.0.0\"\nrules = [\"hook/commit-on-main\"]\n";
    for (case, readme, toml) in [
        ("newest", named(&runner), Some(CHECKS_ON)),
        ("before", named("v0.13.2"), Some(CHECKS_ON)),
        ("no-toml", named("v99.0.0"), None),
        ("rules-off", named("v99.0.0"), Some(rules_off)),
    ] {
        let name = format!("hooks-runnerless-{case}");
        let fixture = runnerless(&name, readme.as_deref(), toml);
        assert_eq!(docs_answers(&fixture), (Some(0), Some(0)), "{case}");
        let output = decide_push(&fixture, &push_line(&fixture), &[]);
        assert_eq!(output.status.code(), Some(0), "{case}: {}", both(&output));
        let fixture = runnerless(&format!("{name}-shims"), readme.as_deref(), toml);
        for output in through_the_shims(&fixture) {
            assert!(output.status.success(), "{case}: {}", both(&output));
        }
    }
}

/// A runner that leads outside the repository to a directory is no file, and yet no missing
/// runner: the hooks answer their checks as before, whatever the README names, and the shim
/// refuses red.
/// Verifies: API-hook-checks-without-runner, Q-1, Q-12
#[cfg(unix)]
#[test]
fn a_runner_that_leads_outside_to_a_directory_still_has_the_check_answered() {
    let readme = carrying("v0.14.2");
    let fixture = runnerless("hooks-runnerless-outside", Some(&readme), Some(CHECKS_ON));
    fixture.write(
        "scripts/check-docs.sh",
        "#!/usr/bin/env bash\necho \"docs output for the test\"\n",
    );
    let outside = fixture.beside("runner-dir");
    std::fs::create_dir_all(&outside).expect("a directory outside");
    std::os::unix::fs::symlink(&outside, fixture.root().join("scripts/check-all.sh"))
        .expect("a link");
    let output = commit(&fixture, Some(&built()));
    assert!(!output.status.success(), "{}", both(&output));
    assert!(
        both(&output).contains("[hook/commit-docs:red]"),
        "{}",
        both(&output)
    );
    assert_eq!(docs_answers(&fixture), (Some(4), Some(3)));
    let _ = std::fs::remove_dir_all(&outside);
}

/// The commit that concludes a conflicted merge answers 3 without a runner, and a commit on `main`
/// is refused at its ref before any check.
/// Verifies: API-hook-checks-without-runner
#[test]
fn without_a_runner_a_concluded_merge_answers_its_check_and_main_is_refused_first() {
    let fixture = shimmed("hooks-runnerless-concluded");
    fixture.write("nuc.toml", CHECKS_ON);
    conflicted(&fixture);
    assert_eq!(decide(&fixture).status.code(), Some(3));

    let fixture = shimmed("hooks-runnerless-main");
    fixture.write("README.md", "a\0b\n").write(
        "nuc.toml",
        "minimum = \"0.0.0\"\nrules = [\"hook/commit-on-main\", \"hook/commit-docs\"]\n",
    );
    let output = decide(&fixture);
    assert_eq!(output.status.code(), Some(1), "{}", both(&output));
}

/// The README is read only without a runner and where the check would run: one with a NUL byte is
/// not decided there, and changes nothing with the rule off or with a runner.
/// Verifies: API-hook-checks-without-runner, Q-1
#[test]
fn a_readme_no_hook_can_read_refuses_only_where_its_check_needs_it() {
    let unreadable = "a\0b\n";
    let off = "minimum = \"0.0.0\"\nrules = [\"hook/commit-on-main\"]\n";
    let on = runnerless("hooks-runnerless-nul", Some(unreadable), Some(CHECKS_ON));
    let output = decide(&on);
    assert_eq!(output.status.code(), Some(2), "{}", both(&output));
    assert!(both(&output).contains("README.md"), "{}", both(&output));
    assert!(!commit(&on, Some(&built())).status.success());
    let output = decide_push(&on, &push_line(&on), &[]);
    assert_eq!(output.status.code(), Some(2), "{}", both(&output));

    let off = runnerless("hooks-runnerless-nul-off", Some(unreadable), Some(off));
    assert_eq!(decide(&off).status.code(), Some(0));
    docs(&on, 0);
    assert_eq!(decide(&on).status.code(), Some(4), "a runner lies there");
}

/// A tree the record holds passes a push without a runner, whatever the README is.
/// Verifies: API-hook-checks-without-runner
#[test]
fn a_recorded_tree_is_pushed_without_a_runner() {
    for readme in [carrying("v99.0.0"), "a\0b\n".to_owned()] {
        let fixture = runnerless("hooks-runnerless-recorded", Some(&readme), Some(CHECKS_ON));
        std::fs::write(
            fixture.root().join(".git/checks-green-trees"),
            format!("{}\n", head_tree(&fixture)),
        )
        .expect("the record is written");
        let output = git_hooked(&fixture, Some(&built()), &[], PUSH);
        assert!(output.status.success(), "{}", both(&output));
        assert!(both(&output).contains("passed on this tree before"));
    }
}

/// With no bash on the `PATH` and a runner whose list holds the documentation check and its
/// self-test, both ported, the shims pass a commit and a push on a green tree and refuse each on a
/// red one, with the check's findings and the key of the hook rule: the commit runs the check
/// in-process through `--only`, the push runs the list with its self-test left to CI. Git for
/// Windows hands its hooks the bash it bundles whatever the `PATH` holds, so there nothing shows
/// that no bash ran; on Unix a line run as bash would fail.
/// Verifies: API-hook-checks-without-runner, API-gate-runs-runner-lists, G-11, Q-4
#[test]
fn the_shims_run_ported_checks_with_no_bash_and_refuse_them_red() {
    let fixture = support::gate::gate_fixture("hooks-ported", "");
    let mut rules: Vec<String> = support::gate::docs_rules()
        .into_iter()
        .chain([
            "hook/commit-on-main",
            "hook/commit-docs",
            "hook/push-checks",
        ])
        .map(|id| format!("\"{id}\""))
        .collect();
    rules.sort();
    fixture.write(
        "nuc.toml",
        &format!("minimum = \"0.0.0\"\nrules = [{}]\n", rules.join(", ")),
    );
    fixture.commit("The hook rules");
    fixture.git(&[
        "config",
        "core.hooksPath",
        &shims().display().to_string().replace('\\', "/"),
    ]);
    remote(&fixture);
    fixture.git(&["switch", "-q", "-c", "feature"]);
    let commit_args = ["commit", "-q", "--allow-empty", "-m", "x"];
    let output = git_without_bash(&fixture, &built(), &commit_args);
    let out = untimed(&both(&output));
    assert!(output.status.success(), "{out}");
    assert!(
        out.contains("==> Documentation consistency (N s)\nnuc check passed")
            && !out.contains("Documentation self-test"),
        "{out}"
    );
    let output = git_without_bash(&fixture, &built(), PUSH);
    let out = untimed(&both(&output));
    assert!(output.status.success(), "{out}");
    assert!(
        out.contains(
            "ok: Documentation self-test — skipped — nuc gate runs scripts/check-docs.sh \
             in-process; CI runs it"
        ) && out.contains("ok: Documentation consistency (N s) — nuc check passed"),
        "{out}"
    );

    fixture.write(
        "AGENTS.md",
        "# Agent Guide\n\n## 1. Principles\n\nBe simple, [gone](gone.md).\n\n## 2. Rules\n\nFollow them.\n",
    );
    let output = git_without_bash(&fixture, &built(), &["commit", "-q", "-am", "red"]);
    let out = both(&output);
    assert!(!output.status.success(), "a red commit passed: {out}");
    assert!(
        out.contains(
            "AGENTS.md:5: docs/links: broken relative link -> 'gone.md' [docs/links:broken]"
        ) && out.lines().any(|line| line.starts_with(
            "pre-commit: refused — the documentation \
                check is red"
        ) && line.ends_with("[hook/commit-docs:red]")),
        "{out}"
    );
    fixture.git(&["commit", "-q", "--no-verify", "-am", "red"]);
    let output = git_without_bash(&fixture, &built(), PUSH);
    let out = both(&output);
    assert!(!output.status.success(), "a red push passed: {out}");
    assert!(
        out.contains("[docs/links:broken]")
            && out.lines().any(
                |line| line.starts_with("pre-push: refused — the checks are red")
                    && line.ends_with("[hook/push-checks:red]")
            ),
        "{out}"
    );
}

/// `git commit <path>` hands `pre-commit` a temporary index in `GIT_INDEX_FILE`, and `git commit
/// -a` the index being written; the shim unsets git's variables, so the check, run by `nuc gate`,
/// sees neither, and reads the index as it stood before the commit, as the bash hook's check does.
/// Verifies: API-hook-checks-without-runner, SEC-gate-runs-checks-on-files
#[cfg(unix)]
#[test]
fn a_partial_commit_hands_the_check_no_temporary_index() {
    let fixture = shimmed("hooks-partial");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write(
        "scripts/check-docs.sh",
        "#!/usr/bin/env bash\necho \"index: ${GIT_INDEX_FILE-unset} $(git ls-files --stage f)\"\n",
    );
    runner(&fixture);
    fixture.write("f", "before\n");
    fixture.git(&["add", "f"]);
    fixture.git(&["commit", "-q", "-m", "f"]);
    let before = stdout(&fixture.git(&["ls-files", "--stage", "f"]));
    fixture.write("f", "after\n");
    let output = git_hooked(
        &fixture,
        Some(&built()),
        &[],
        &["commit", "-q", "-m", "x", "f"],
    );
    assert!(output.status.success(), "{}", both(&output));
    assert!(
        both(&output).contains(&format!("\nindex: unset {}\n", before.trim_end())),
        "{}",
        both(&output)
    );
    let before = stdout(&fixture.git(&["ls-files", "--stage", "f"]));
    support::write_script(&fixture.root().join("f"), "after\n");
    let output = git_hooked(
        &fixture,
        Some(&built()),
        &[],
        &["commit", "-q", "-a", "-m", "y"],
    );
    assert!(output.status.success(), "{}", both(&output));
    assert!(
        before.starts_with("100644 ")
            && both(&output).contains(&format!("\nindex: unset {}\n", before.trim_end())),
        "{}",
        both(&output)
    );
}
