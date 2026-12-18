//! The core of `nuc branch drop` on a fake repository, a case for each of the drop script's
//! self-test and for each refusal of `nuc`'s own. Verifies: ARCH-branch-cores-act-through-shell

use super::*;

/// The repository as the fake answers it, and the steps the core took, in order.
struct Fake {
    branch: Option<&'static str>,
    merging: bool,
    submodule: Option<&'static str>,
    environment: Option<&'static str>,
    filtered_tracked: Option<&'static str>,
    filtered_targets: Option<&'static str>,
    unpinned: Option<&'static str>,
    clean: bool,
    origin: bool,
    fetches: bool,
    origin_main: bool,
    merged: bool,
    main: bool,
    main_behind: bool,
    remote_branch: Option<bool>,
    fails: Option<&'static str>,
    steps: Vec<String>,
}

impl Default for Fake {
    /// A branch whose pull request merged, its remote branch still there and merged too.
    fn default() -> Self {
        Fake {
            branch: Some("feat/work"),
            merging: false,
            submodule: None,
            environment: None,
            filtered_tracked: None,
            filtered_targets: None,
            unpinned: None,
            clean: true,
            origin: true,
            fetches: true,
            origin_main: true,
            merged: true,
            main: true,
            main_behind: true,
            remote_branch: Some(true),
            fails: None,
            steps: Vec::new(),
        }
    }
}

impl Fake {
    fn step(&mut self, step: String) -> Result<bool, Refusal> {
        let failed = self.fails.is_some_and(|name| step.starts_with(name));
        self.steps.push(step);
        Ok(!failed)
    }
}

impl Repo for Fake {
    fn branch(&mut self) -> Result<Option<String>, Refusal> {
        Ok(self.branch.map(str::to_owned))
    }
    fn merging(&mut self) -> Result<bool, Refusal> {
        Ok(self.merging)
    }
    fn submodule(&mut self) -> Result<Option<String>, Refusal> {
        Ok(self.submodule.map(str::to_owned))
    }
    fn environment(&mut self) -> Result<Option<String>, Refusal> {
        Ok(self.environment.map(str::to_owned))
    }
    fn unpinned(&mut self) -> Result<Option<String>, Refusal> {
        Ok(self.unpinned.map(str::to_owned))
    }
    fn filtered(&mut self, targets: &[&str]) -> Result<Option<String>, Refusal> {
        let path = if targets.is_empty() {
            self.filtered_tracked
        } else {
            let expected: &[&str] = if self.main {
                &["main", "origin/main"]
            } else {
                &["origin/main"]
            };
            assert_eq!(targets, expected, "the targets of the switch");
            self.filtered_targets
        };
        Ok(path.map(str::to_owned))
    }
    fn clean(&mut self) -> Result<bool, Refusal> {
        Ok(self.clean)
    }
    fn has_origin(&mut self) -> Result<bool, Refusal> {
        Ok(self.origin)
    }
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        let present = match rev {
            "origin/main^{commit}" => self.origin_main,
            "refs/heads/main" => self.main,
            "refs/remotes/origin/feat/work" => self.remote_branch.is_some(),
            other => panic!("the core asks for {other}"),
        };
        Ok(present.then(|| format!("<{rev}>")))
    }
    fn is_ancestor(&mut self, ancestor: &str, rev: &str) -> Result<bool, Refusal> {
        assert_eq!(rev, "origin/main");
        Ok(match ancestor {
            "HEAD" => self.merged,
            "main" => self.main_behind,
            "<refs/remotes/origin/feat/work>" => self.remote_branch == Some(true),
            other => panic!("the core asks whether {other} is merged"),
        })
    }
    fn fetch(&mut self) -> Result<bool, Refusal> {
        if self.fetches {
            self.step("fetch".to_owned())
        } else {
            self.steps.push("fetch".to_owned());
            Ok(false)
        }
    }
    fn switch(&mut self, branch: &str) -> Result<bool, Refusal> {
        self.step(format!("switch {branch}"))
    }
    fn fast_forward(&mut self, rev: &str) -> Result<bool, Refusal> {
        self.step(format!("merge {rev}"))
    }
    fn delete(&mut self, branch: &str) -> Result<bool, Refusal> {
        self.step(format!("delete {branch}"))
    }
}

/// The lines of the run on the fake, how it ends, and the steps it took.
fn drop(mut fake: Fake) -> (Result<Outcome, Refusal>, Vec<String>) {
    let outcome = run(&mut fake);
    let outcome = match outcome.end {
        End::NotDecided(refusal) => {
            assert!(outcome.lines.is_empty(), "{:?}", outcome.lines);
            assert!(
                COMMAND.reasons.contains(&refusal.reason),
                "{} is not among the reasons of the subcommand",
                refusal.reason
            );
            Err(refusal)
        }
        _ => Ok(outcome),
    };
    (outcome, fake.steps)
}

const ALL_STEPS: [&str; 4] = [
    "fetch",
    "switch main",
    "merge origin/main",
    "delete feat/work",
];

fn done(last: &str) -> Outcome {
    Outcome {
        lines: vec![
            "drop-merged-branch: main took up origin/main.".to_owned(),
            "drop-merged-branch: deleted the local feat/work.".to_owned(),
            format!("drop-merged-branch: done. {last}"),
        ],
        end: End::Done,
    }
}

fn refused(message: &str) -> Outcome {
    Outcome {
        lines: Vec::new(),
        end: End::Refused(message.to_owned()),
    }
}

#[test]
fn a_merged_branch_is_dropped_and_its_remote_branch_named_for_deletion() {
    let (outcome, steps) = drop(Fake::default());
    assert_eq!(
        outcome,
        Ok(done(
            "Next, on instruction: git push origin --delete feat/work."
        ))
    );
    assert_eq!(steps, ALL_STEPS);
}

#[test]
fn a_branch_the_remote_dropped_names_no_push() {
    let (outcome, steps) = drop(Fake {
        remote_branch: None,
        ..Fake::default()
    });
    assert_eq!(outcome, Ok(done("origin has no feat/work left.")));
    assert_eq!(steps, ALL_STEPS);
}

#[test]
fn a_remote_branch_grown_after_the_merge_stays() {
    let (outcome, _) = drop(Fake {
        remote_branch: Some(false),
        ..Fake::default()
    });
    assert_eq!(
        outcome,
        Ok(done(
            "origin/feat/work has commits origin/main lacks; it stays."
        ))
    );
}

#[test]
fn without_a_local_main_the_switch_creates_it_from_origin() {
    let (outcome, steps) = drop(Fake {
        main: false,
        ..Fake::default()
    });
    assert!(matches!(outcome, Ok(Outcome { end: End::Done, .. })));
    assert_eq!(steps, ALL_STEPS);
}

#[test]
fn a_branch_origin_main_lacks_is_refused_after_the_fetch() {
    let (outcome, steps) = drop(Fake {
        merged: false,
        ..Fake::default()
    });
    assert_eq!(
        outcome,
        Ok(refused(
            "origin/main does not contain feat/work; its pull request has not merged, or the \
             branch gained commits after it"
        ))
    );
    assert_eq!(steps, ["fetch"]);
}

#[test]
fn a_local_main_ahead_of_origin_is_refused_before_the_switch() {
    let (outcome, steps) = drop(Fake {
        main_behind: false,
        ..Fake::default()
    });
    assert_eq!(
        outcome,
        Ok(refused(
            "the local main has commits origin/main lacks; it only takes up the remote's \
             (NUC-main-only-via-pr §4)"
        ))
    );
    assert_eq!(steps, ["fetch"]);
}

#[test]
fn each_state_the_script_refuses_before_the_fetch_takes_no_step() {
    for (fake, message) in [
        (
            Fake {
                branch: Some("main"),
                ..Fake::default()
            },
            "the checkout is on main; run this on the branch whose pull request merged",
        ),
        (
            Fake {
                branch: None,
                ..Fake::default()
            },
            "HEAD is detached; switch to the branch whose pull request merged",
        ),
        (
            Fake {
                merging: true,
                ..Fake::default()
            },
            "a merge is in progress; conclude it with git commit, or abort it, then run this again",
        ),
        (
            Fake {
                clean: false,
                ..Fake::default()
            },
            "the working tree has changes or untracked files; commit or stash them first",
        ),
        (
            Fake {
                origin: false,
                ..Fake::default()
            },
            "the repository has no remote origin, whose main the pull request merged into",
        ),
    ] {
        let (outcome, steps) = drop(fake);
        assert_eq!(outcome, Ok(refused(message)));
        assert!(steps.is_empty(), "{message}: {steps:?}");
    }
}

#[test]
fn an_origin_without_main_and_a_failed_fetch_are_refused() {
    let (outcome, steps) = drop(Fake {
        origin_main: false,
        ..Fake::default()
    });
    assert_eq!(outcome, Ok(refused("origin has no main")));
    assert_eq!(steps, ["fetch"]);
    let (outcome, _) = drop(Fake {
        fetches: false,
        ..Fake::default()
    });
    assert_eq!(outcome, Ok(refused("git fetch origin failed")));
}

#[test]
fn a_step_that_fails_stops_the_run_with_the_lines_printed_so_far() {
    for (fails, message, lines) in [
        ("switch", "git switch main failed", 0),
        ("merge", "git merge --ff-only origin/main failed", 0),
        ("delete", "git branch -d feat/work failed", 1),
    ] {
        let (outcome, steps) = drop(Fake {
            fails: Some(fails),
            ..Fake::default()
        });
        let outcome = outcome.expect("refused as the script refuses");
        assert_eq!(outcome.end, End::Refused(message.to_owned()));
        assert_eq!(outcome.lines.len(), lines, "{fails}");
        assert_eq!(
            steps.last().map(String::as_str),
            ALL_STEPS.iter().copied().find(|s| s.starts_with(fails))
        );
    }
}

#[test]
fn a_filter_on_a_tracked_path_or_a_submodule_is_refused_before_any_step() {
    for (fake, reason) in [
        (
            Fake {
                filtered_tracked: Some("big.bin"),
                ..Fake::default()
            },
            FILTER,
        ),
        (
            Fake {
                submodule: Some("vendor/lib"),
                ..Fake::default()
            },
            SUBMODULE,
        ),
        (
            Fake {
                environment: Some("filter.x.clean: configured by XDG_CONFIG_HOME"),
                filtered_tracked: Some("big.bin"),
                ..Fake::default()
            },
            ENVIRONMENT,
        ),
    ] {
        let (outcome, steps) = drop(fake);
        let refusal = outcome.expect_err("not decided");
        assert_eq!(refusal.reason, reason);
        assert!(
            refusal
                .to_string()
                .ends_with(&format!("[branch/drop:{reason}]"))
        );
        assert!(steps.is_empty(), "{steps:?}");
    }
}

#[test]
fn a_filter_on_a_path_the_switch_would_write_is_refused_before_the_switch() {
    for main in [true, false] {
        for (filtered, unpinned, start) in [
            (Some("big.bin"), None, "big.bin: "),
            (None, Some("git 2.42.0 reads"), "git 2.42.0 reads"),
        ] {
            let (outcome, steps) = drop(Fake {
                filtered_targets: filtered,
                unpinned,
                main,
                ..Fake::default()
            });
            let refusal = outcome.expect_err("not decided");
            assert_eq!(refusal.reason, FILTER);
            assert!(refusal.message.starts_with(start), "{}", refusal.message);
            assert_eq!(steps, ["fetch"]);
        }
    }
}

#[test]
fn the_reasons_name_those_of_the_shell_and_the_release() {
    for reason in [
        crate::branch::TRANSPORT,
        crate::branch::GIT,
        crate::branch::RELEASE,
    ] {
        assert!(COMMAND.reasons.contains(&reason), "{reason}");
    }
}
