//! The core of `nuc branch ready` on a fake repository, a case for each of the readiness script's
//! self-test and for each refusal of `nuc`'s own. Verifies: ARCH-branch-cores-act-through-shell
//! Verifies: SEC-branch-merges-through-own-driver

use super::*;

/// The repository as the fake answers it, and the steps the core took, in order.
struct Fake {
    rebasing: bool,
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
    subjects: Vec<&'static str>,
    merges: Vec<&'static str>,
    contains: bool,
    driven: Option<&'static str>,
    identified: bool,
    signer: Option<&'static str>,
    rebases: bool,
    upstream: Option<bool>,
    steps: Vec<String>,
}

impl Default for Fake {
    /// A branch never pushed, one commit on it, and origin's main moved on meanwhile.
    fn default() -> Self {
        Fake {
            rebasing: false,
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
            subjects: vec!["abc1234 an ADR"],
            merges: Vec::new(),
            contains: false,
            driven: None,
            identified: true,
            signer: None,
            rebases: true,
            upstream: None,
            steps: Vec::new(),
        }
    }
}

impl Repo for Fake {
    fn rebasing(&mut self) -> Result<bool, Refusal> {
        Ok(self.rebasing)
    }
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
    fn filtered(&mut self) -> Result<Option<String>, Refusal> {
        Ok(self.filtered_tracked.map(str::to_owned))
    }
    fn rewritten(&mut self, base: &str, onto: &str) -> Result<Option<String>, Refusal> {
        assert_eq!((base, onto), ("<base>", "origin/main"), "the rebase");
        Ok(self.filtered_targets.map(str::to_owned))
    }
    fn clean(&mut self) -> Result<bool, Refusal> {
        Ok(self.clean)
    }
    fn has_origin(&mut self) -> Result<bool, Refusal> {
        Ok(self.origin)
    }
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        Ok(match rev {
            "origin/main^{commit}" => self.origin_main.then(|| "<origin/main>".to_owned()),
            "@{upstream}" => self.upstream.map(|_| "<upstream>".to_owned()),
            other => panic!("the core asks for {other}"),
        })
    }
    fn is_ancestor(&mut self, ancestor: &str, rev: &str) -> Result<bool, Refusal> {
        assert_eq!(rev, "HEAD");
        Ok(match ancestor {
            "origin/main" => self.contains,
            "<upstream>" => self.upstream == Some(true),
            other => panic!("the core asks whether {other} is contained"),
        })
    }
    fn merge_base(&mut self, one: &str, other: &str) -> Result<String, Refusal> {
        assert_eq!((one, other), ("HEAD", "origin/main"));
        Ok("<base>".to_owned())
    }
    fn subjects(&mut self, range: &str) -> Result<Vec<String>, Refusal> {
        assert_eq!(range, "origin/main..HEAD");
        Ok(self.subjects.iter().map(|s| (*s).to_owned()).collect())
    }
    fn merges(&mut self, range: &str) -> Result<Vec<String>, Refusal> {
        assert_eq!(range, "origin/main..HEAD");
        Ok(self.merges.iter().map(|s| (*s).to_owned()).collect())
    }
    fn driven(&mut self, base: &str, onto: &str) -> Result<Option<String>, Refusal> {
        assert_eq!((base, onto), ("<base>", "origin/main"));
        Ok(self.driven.map(str::to_owned))
    }
    fn identified(&mut self) -> Result<bool, Refusal> {
        Ok(self.identified)
    }
    fn signer(&mut self) -> Result<Option<String>, Refusal> {
        Ok(self.signer.map(str::to_owned))
    }
    fn fetch(&mut self) -> Result<bool, Refusal> {
        self.steps.push("fetch".to_owned());
        Ok(self.fetches)
    }
    fn rebase(&mut self, onto: &str) -> Result<bool, Refusal> {
        self.steps.push(format!("rebase {onto}"));
        Ok(self.rebases)
    }
}

/// The run on the fake as the script of v0.13.0, the last that names `gh pr ready`, a refusal of
/// `nuc`'s own as the error, and the steps it took.
fn ready(fake: Fake) -> (Result<Outcome, Refusal>, Vec<String>) {
    ready_as(fake, Version(0, 13, 0))
}

/// The run on the fake as the script of `release`, a refusal of `nuc`'s own as the error, and the
/// steps it took.
fn ready_as(mut fake: Fake, release: Version) -> (Result<Outcome, Refusal>, Vec<String>) {
    let outcome = run(&mut fake, release);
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

fn done(lines: &[&str]) -> Outcome {
    Outcome {
        lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        end: End::Done,
    }
}

fn refused(message: &str) -> Outcome {
    Outcome {
        lines: Vec::new(),
        end: End::Refused(message.to_owned()),
    }
}

const REBASED: &str = "ready-for-main: feat/work is rebased onto origin/main.";
const REVIEW: &str = "review the rebased branch at its head (CONTRIBUTING.md, Integration branches, \
                      step 5), then ";

#[test]
fn a_branch_never_pushed_is_rebased_and_pushed_with_its_upstream() {
    let (outcome, steps) = ready(Fake::default());
    assert_eq!(
        outcome,
        Ok(done(&[
            REBASED,
            &format!(
                "ready-for-main: ready. Next, on instruction: {REVIEW}git push -u origin \
                 feat/work, then gh pr ready."
            ),
        ]))
    );
    assert_eq!(steps, ["fetch", "rebase origin/main"]);
}

#[test]
fn a_pushed_branch_is_pushed_plainly_or_with_lease() {
    for (contained, push) in [(true, "git push"), (false, "git push --force-with-lease")] {
        let (outcome, _) = ready(Fake {
            upstream: Some(contained),
            ..Fake::default()
        });
        assert_eq!(
            outcome,
            Ok(done(&[
                REBASED,
                &format!(
                    "ready-for-main: ready. Next, on instruction: {REVIEW}{push}, then gh pr \
                     ready."
                ),
            ]))
        );
    }
}

/// The last line names the step that marks the pull request ready as the script of the tree's
/// release words it: `gh pr ready` up to v0.13.0, the host's step from v0.13.1 on, as
/// `scripts/ready-for-main.sh` of each release prints it.
#[test]
fn the_last_line_names_the_step_of_the_trees_release() {
    let host = "mark the pull request ready for review on the host";
    for (release, mark) in [
        (Version(0, 11, 0), "gh pr ready"),
        (Version(0, 13, 0), "gh pr ready"),
        (Version(0, 13, 1), host),
        (Version(0, 13, 2), host),
    ] {
        for contains in [false, true] {
            let (outcome, _) = ready_as(
                Fake {
                    contains,
                    upstream: Some(true),
                    ..Fake::default()
                },
                release,
            );
            let review = if contains { "" } else { REVIEW };
            let first = if contains {
                "ready-for-main: feat/work already contains origin/main."
            } else {
                REBASED
            };
            assert_eq!(
                outcome,
                Ok(done(&[
                    first,
                    &format!(
                        "ready-for-main: ready. Next, on instruction: {review}git push, then {mark}."
                    ),
                ])),
                "v{release}"
            );
        }
    }
}

#[test]
fn a_branch_that_contains_origin_main_is_not_rebased() {
    let (outcome, steps) = ready(Fake {
        contains: true,
        upstream: Some(true),
        ..Fake::default()
    });
    assert_eq!(
        outcome,
        Ok(done(&[
            "ready-for-main: feat/work already contains origin/main.",
            "ready-for-main: ready. Next, on instruction: git push, then gh pr ready.",
        ]))
    );
    assert_eq!(steps, ["fetch"]);
}

#[test]
fn fixups_and_merges_on_the_branch_are_refused_and_listed() {
    let (outcome, steps) = ready(Fake {
        subjects: vec![
            "abc1234 an ADR",
            "def5678 fixup! an ADR",
            "0123abc amend! an ADR",
        ],
        ..Fake::default()
    });
    assert_eq!(
        outcome,
        Ok(refused(
            "the branch carries 2 fixup(s) its rework has not folded in (CONTRIBUTING.md, \
             Integration branches, step 4):\n  def5678 fixup! an ADR\n  0123abc amend! an ADR"
        ))
    );
    assert_eq!(steps, ["fetch"]);
    let (outcome, _) = ready(Fake {
        merges: vec!["1111111 Merge branch 'x'"],
        ..Fake::default()
    });
    let Ok(Outcome {
        end: End::Refused(message),
        ..
    }) = outcome
    else {
        panic!("refused: {outcome:?}");
    };
    assert!(message.starts_with("the branch carries 1 merge commit(s) origin/main lacks"));
    assert!(message.ends_with(":\n  1111111 Merge branch 'x'"));
}

#[test]
fn a_rebase_that_stops_is_refused_after_it() {
    let (outcome, steps) = ready(Fake {
        rebases: false,
        ..Fake::default()
    });
    assert_eq!(
        outcome,
        Ok(refused(
            "the rebase onto origin/main stopped; resolve, git add, and git rebase --continue, or \
             git rebase --abort, then run this again"
        ))
    );
    assert_eq!(steps, ["fetch", "rebase origin/main"]);
}

#[test]
fn each_state_the_script_refuses_before_the_fetch_takes_no_step() {
    for (fake, message) in [
        (
            Fake {
                rebasing: true,
                branch: None,
                ..Fake::default()
            },
            "a rebase is in progress; continue it with git rebase --continue, or abort it, then \
             run this again",
        ),
        (
            Fake {
                branch: None,
                ..Fake::default()
            },
            "HEAD is detached; switch to the branch of the pull request into main",
        ),
        (
            Fake {
                branch: Some("main"),
                ..Fake::default()
            },
            "the checkout is on main; run this on the branch of the pull request into main",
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
            "the repository has no remote origin, whose main the pull request merges into",
        ),
    ] {
        let (outcome, steps) = ready(fake);
        assert_eq!(outcome, Ok(refused(message)));
        assert!(steps.is_empty(), "{message}: {steps:?}");
    }
}

#[test]
fn an_origin_without_main_and_a_failed_fetch_are_refused() {
    let (outcome, _) = ready(Fake {
        origin_main: false,
        ..Fake::default()
    });
    assert_eq!(outcome, Ok(refused("origin has no main")));
    let (outcome, _) = ready(Fake {
        fetches: false,
        ..Fake::default()
    });
    assert_eq!(outcome, Ok(refused("git fetch origin failed")));
}

#[test]
fn a_filter_a_driver_a_signer_or_a_submodule_is_refused_before_the_rebase() {
    for (fake, reason, steps_taken) in [
        (
            Fake {
                filtered_tracked: Some("big.bin"),
                ..Fake::default()
            },
            FILTER,
            0,
        ),
        (
            Fake {
                submodule: Some("vendor/lib"),
                ..Fake::default()
            },
            SUBMODULE,
            0,
        ),
        (
            Fake {
                environment: Some("filter.x.clean: configured by XDG_CONFIG_HOME"),
                filtered_tracked: Some("big.bin"),
                ..Fake::default()
            },
            ENVIRONMENT,
            0,
        ),
        (
            Fake {
                filtered_targets: Some("big.bin"),
                ..Fake::default()
            },
            FILTER,
            1,
        ),
        (
            Fake {
                unpinned: Some("git 2.42.0 reads attributes from the working tree"),
                ..Fake::default()
            },
            DRIVER,
            1,
        ),
        (
            Fake {
                driven: Some("notes.md: the driver 'custom'"),
                ..Fake::default()
            },
            DRIVER,
            1,
        ),
        (
            Fake {
                signer: Some("gpg.program"),
                ..Fake::default()
            },
            SIGN,
            1,
        ),
        (
            Fake {
                identified: false,
                ..Fake::default()
            },
            IDENTITY,
            1,
        ),
    ] {
        let (outcome, steps) = ready(fake);
        let refusal = outcome.expect_err("not decided");
        assert_eq!(refusal.reason, reason);
        assert!(
            refusal
                .to_string()
                .ends_with(&format!("[branch/ready:{reason}]"))
        );
        assert_eq!(steps.len(), steps_taken, "{reason}: {steps:?}");
    }
}

#[test]
fn a_branch_that_needs_no_rebase_asks_no_driver_filter_or_signer() {
    let (outcome, _) = ready(Fake {
        contains: true,
        unpinned: Some("git 2.42.0"),
        filtered_targets: Some("big.bin"),
        driven: Some("x"),
        signer: Some("gpg.program"),
        ..Fake::default()
    });
    assert!(matches!(outcome, Ok(Outcome { end: End::Done, .. })));
}
