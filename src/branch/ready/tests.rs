//! The core of `nuc branch ready` on a fake repository, a case for each of the readiness script's
//! self-test and for each refusal of `nuc`'s own. Verifies: ARCH-branch-cores-act-through-shell
//! Verifies: SEC-branch-merges-through-either-driver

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
    reviewed: bool,
    empty_head: bool,
    message: String,
    /// The template's ADR on the five sections at the merge base, none where it is absent.
    sections_adr: Option<&'static str>,
    /// The template's ADR of the lanes at the merge base, none where it is absent.
    lanes_adr: Option<&'static str>,
    /// The values of the hand-off's trailers `Lane:`.
    lane: Vec<&'static str>,
    /// The paths of the branch since its merge base.
    paths: Vec<&'static str>,
    /// The lines the README's diff adds or removes.
    readme: Vec<&'static str>,
    /// The table `[lanes]` of the `nuc.toml` at the merge base.
    table: config::Lanes,
    /// Why the `nuc.toml` at the merge base cannot be read, none where it can.
    base_unreadable: Option<&'static str>,
    /// What `origin/main` holds where it is not what the merge base holds, none where it is.
    main: Option<Record>,
    /// Whether the harness's transcripts hold a request of the branch.
    tokens: bool,
    steps: Vec<String>,
}

/// The template's ADRs and the table `[lanes]` at one commit, and why its `nuc.toml` cannot be
/// read, none where it can.
#[derive(Clone, Default)]
struct Record {
    sections_adr: Option<&'static str>,
    lanes_adr: Option<&'static str>,
    table: config::Lanes,
    unreadable: Option<&'static str>,
}

impl Fake {
    /// The record at `commit`: the merge base's, or `origin/main`'s where the fake names one.
    fn record(&self, commit: &str) -> Record {
        let base = Record {
            sections_adr: self.sections_adr,
            lanes_adr: self.lanes_adr,
            table: self.table.clone(),
            unreadable: self.base_unreadable,
        };
        match commit {
            "<base>" => base,
            "<origin/main>" => self.main.clone().unwrap_or(base),
            other => panic!("the core reads the record at {other}"),
        }
    }
}

/// The message of a hand-off whose Measures line is the one given.
fn hand_off(measures: &str) -> String {
    format!("docs(handoff): the work\n\n## Proof\n{measures}\n\nReviewed-tree: abc\n")
}

/// The Measures line of the readiness script's self-test, in form.
const MEASURES: &str =
    "- Measures: checks 12 s | review rounds 2 | repeats 1 | tokens 1200 + 34000 cached";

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
            reviewed: true,
            empty_head: true,
            message: hand_off(MEASURES),
            sections_adr: None,
            lanes_adr: None,
            lane: Vec::new(),
            paths: Vec::new(),
            readme: Vec::new(),
            table: config::Lanes {
                routine: vec!["docs/".to_owned(), "README.md".to_owned()],
                risky: vec![".github/".to_owned()],
            },
            base_unreadable: None,
            main: None,
            tokens: false,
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
    fn unidentified(&mut self) -> Result<Option<String>, Refusal> {
        Ok((!self.identified).then(|| "set user.name and user.email".to_owned()))
    }
    fn signer(&mut self) -> Result<Option<String>, Refusal> {
        Ok(self.signer.map(str::to_owned))
    }
    fn fetch(&mut self) -> Result<bool, Refusal> {
        self.steps.push("fetch".to_owned());
        Ok(self.fetches)
    }
    fn reviewed(&mut self) -> Result<bool, Refusal> {
        Ok(self.reviewed)
    }
    fn empty_head(&mut self) -> Result<bool, Refusal> {
        Ok(self.empty_head)
    }
    fn head_message(&mut self) -> Result<Vec<u8>, Refusal> {
        Ok(self.message.clone().into_bytes())
    }
    fn has_tokens(&mut self) -> Result<bool, Refusal> {
        self.steps.push("tokens".to_owned());
        Ok(self.tokens)
    }
    fn sections_adr(&mut self, base: &str) -> Result<Option<Vec<u8>>, Refusal> {
        Ok(self
            .record(base)
            .sections_adr
            .map(|text| text.as_bytes().to_vec()))
    }
    fn lanes_adr(&mut self, base: &str) -> Result<Option<Vec<u8>>, Refusal> {
        Ok(self
            .record(base)
            .lanes_adr
            .map(|text| text.as_bytes().to_vec()))
    }
    fn base_lanes(&mut self, base: &str) -> Result<Result<config::Lanes, String>, Refusal> {
        let record = self.record(base);
        Ok(record
            .unreadable
            .map_or_else(|| Ok(record.table.clone()), |why| Err(why.to_owned())))
    }
    fn lanes(&mut self) -> Result<Vec<String>, Refusal> {
        Ok(self.lane.iter().map(|s| (*s).to_owned()).collect())
    }
    fn changed(&mut self, base: &str, pathspecs: &[String]) -> Result<Vec<String>, Refusal> {
        assert_eq!(base, "<base>");
        // A pathspec of the fake matches the paths it starts; no key asks git with none, which
        // would list every path.
        assert!(
            pathspecs.is_empty() || !pathspecs.iter().any(String::is_empty),
            "{pathspecs:?}"
        );
        Ok(self
            .paths
            .iter()
            .filter(|path| pathspecs.is_empty() || pathspecs.iter().any(|s| path.starts_with(s)))
            .map(|path| (*path).to_owned())
            .collect())
    }
    fn readme_lines(&mut self, base: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        assert_eq!(base, "<base>");
        Ok(self
            .readme
            .iter()
            .map(|line| line.as_bytes().to_vec())
            .collect())
    }
    fn rebase(&mut self, onto: &str) -> Result<bool, Refusal> {
        self.steps.push(format!("rebase {onto}"));
        Ok(self.rebases)
    }
}

/// The run on the fake, a refusal of `nuc`'s own as the error, and the steps it took.
fn ready(mut fake: Fake) -> (Result<Outcome, Refusal>, Vec<String>) {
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
                 feat/work, then mark the pull request ready for review on the host."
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
                    "ready-for-main: ready. Next, on instruction: {REVIEW}{push}, then mark \
                     the pull request ready for review on the host."
                ),
            ]))
        );
    }
}

/// The last line names the host's step that marks the pull request ready, as
/// `scripts/ready-for-main.sh` prints it.
#[test]
fn the_last_line_names_the_host_s_step() {
    for contains in [false, true] {
        let (outcome, _) = ready(Fake {
            contains,
            upstream: Some(true),
            ..Fake::default()
        });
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
                    "ready-for-main: ready. Next, on instruction: {review}git push, then mark the \
                     pull request ready for review on the host."
                ),
            ]))
        );
    }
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

/// The form of the hand-off's Measures line, as the script of v0.14.4 refuses or passes it.
const FORM_LINE: &str =
    "- Measures: checks <n> s | review rounds <n> | repeats <n> | tokens <n> + <n> cached";

// The self-test of v0.14.4: a hand-off in form succeeds, 'tokens -' and 0 rounds with 0 repeats
// among them, and the branch is rebased onto origin/main; the shell runs that rebase on the merge
// backend, which tests/contract.rs holds.
#[test]
fn from_v0_14_4_a_hand_off_in_form_is_ready_and_the_branch_is_rebased() {
    for measures in [
        MEASURES,
        "- Measures: checks 12 s | review rounds 2 | repeats 0 | tokens -",
        "- Measures: checks 3 s | review rounds 0 | repeats 0 | tokens 10 + 0 cached",
        "- Measures: checks 3 s | review rounds 2 | repeats 1 | tokens -\r",
    ] {
        let mut fake = Fake {
            message: hand_off(measures),
            table: config::Lanes::default(),
            ..Fake::default()
        };
        let outcome = run(&mut fake);
        assert_eq!(outcome.end, End::Done, "{measures:?}");
        assert!(
            fake.steps.iter().any(|step| step == "rebase origin/main"),
            "{measures:?}: {:?}",
            fake.steps
        );
    }
}

// The self-test of v0.14.4: a commit after the hand-off refuses, a hand-off with a diff refuses,
// and a refused head moves nothing.
#[test]
fn from_v0_14_4_a_head_that_is_no_hand_off_is_refused_before_the_rebase() {
    let refusal = "the head of the branch is no hand-off commit; append it as \
                   review/after-review.md says (NUC-main-only-via-pr §8)";
    for (reviewed, empty_head) in [(false, true), (true, false), (false, false)] {
        let (outcome, steps) = ready(Fake {
            reviewed,
            empty_head,
            ..Fake::default()
        });
        assert_eq!(outcome, Ok(refused(refusal)), "{reviewed} {empty_head}");
        assert_eq!(steps, ["fetch"]);
    }
}

// The self-test of v0.14.4: each hand-off it refuses, with what its refusal says, and the branch
// stays where it was; and a figure read as decimal.
#[test]
fn from_v0_14_4_a_measures_line_out_of_form_is_refused_before_the_rebase() {
    let breaks = |line: &str| {
        format!(
            "the hand-off's '{line}' breaks the form '{FORM_LINE}', or 'tokens -' \
             (review/handoff.md; NUC-main-only-via-pr §8)"
        )
    };
    let lines = |n: usize| {
        format!(
            "the hand-off carries {n} Measures: lines, not one: '{FORM_LINE}' \
             (review/handoff.md; NUC-main-only-via-pr §8)"
        )
    };
    let two = "- Measures: checks 1 s | review rounds 1 | repeats 0 | tokens -\n\
               - Measures: checks 1 s | review rounds 1 | repeats 0 | tokens -";
    let cases: Vec<(&str, String)> = vec![
        (
            "- Measures: checks 12 s | review rounds 2 | repeats 1 | tokens tokens 1200 + 34000 \
             cached",
            breaks(
                "- Measures: checks 12 s | review rounds 2 | repeats 1 | tokens tokens 1200 + \
                 34000 cached",
            ),
        ),
        (
            "- Measures: checks 12 s | review rounds 2 | repeats 2 | tokens -",
            "the hand-off names 2 repeats of 2 rounds of review; the first round is no repeat \
             (review/after-review.md)"
                .to_owned(),
        ),
        (
            "- Measures: checks 12 s | review rounds 2 | tokens -",
            breaks("- Measures: checks 12 s | review rounds 2 | tokens -"),
        ),
        (
            "- Measures: checks 12 s | review rounds - | repeats 0 | tokens -",
            breaks("- Measures: checks 12 s | review rounds - | repeats 0 | tokens -"),
        ),
        (
            "- Measures: review rounds 2 | repeats 1 | tokens -",
            breaks("- Measures: review rounds 2 | repeats 1 | tokens -"),
        ),
        (
            "- Measures: checks 12 s | review rounds 2 | repeats 1 | tokens - | spare",
            breaks("- Measures: checks 12 s | review rounds 2 | repeats 1 | tokens - | spare"),
        ),
        (
            "* Measures: checks 12 s | review rounds 2 | repeats 1 | tokens -",
            breaks("* Measures: checks 12 s | review rounds 2 | repeats 1 | tokens -"),
        ),
        ("- Checks: passed", lines(0)),
        (two, lines(2)),
        (
            "- Measures: checks 12 s | review rounds 9 | repeats 010 | tokens -",
            "the hand-off names 010 repeats of 9 rounds of review; the first round is no repeat \
             (review/after-review.md)"
                .to_owned(),
        ),
    ];
    for (measures, refusal) in cases {
        let (outcome, steps) = ready(Fake {
            message: hand_off(measures),
            ..Fake::default()
        });
        assert_eq!(outcome, Ok(refused(&refusal)), "{measures:?}");
        assert_eq!(steps, ["fetch"], "{measures:?}");
    }
}

/// The template's ADR on the five sections, accepted, proposed, and superseded.
const ACCEPTED: &str = "# A hand-off has five sections\n\n\
                        - **Status:** 🟢 accepted\n- **Date:** 2026-12-27\n\n## Context\n";
const PROPOSED: &str = "# A hand-off has five sections\n\n\
                        - **Status:** 🟡 proposed\n- **Date:** 2026-12-27\n\n## Context\n";
const SUPERSEDED: &str = "# A hand-off has five sections\n\n\
                          - **Status:** ⚪ superseded by [NUC-x](NUC-x.md)\n\
                          - **Date:** 2026-12-27\n\n## Context\n";

/// A hand-off whose headings are the ones given, in their order, its Measures line under Tests.
fn sectioned(headings: &[&str]) -> String {
    let mut message = "docs(handoff): the work\n\n".to_owned();
    for heading in headings {
        message.push_str(&format!("{heading}\n\nText.\n\n"));
        if heading.trim_end() == "## Tests" {
            message.push_str(&format!("{MEASURES}\n\n"));
        }
    }
    message.push_str("Reviewed-tree: abc\n");
    message
}

const FIVE: [&str; 5] = [
    "## Summary",
    "## Related",
    "## Tests",
    "## Doubts",
    "## Review",
];

/// The five sections in their order pass, and so do other headings after Review or between
/// them, and headings that end in a carriage return or blanks.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn a_hand_off_with_its_five_sections_in_order_passes() {
    let cases: [&[&str]; 4] = [
        &FIVE,
        &[
            "## Summary",
            "## Related",
            "## Tests",
            "## Doubts",
            "## Review",
            "## Proof",
        ],
        &[
            "## Summary",
            "## Notes",
            "## Related",
            "## Tests",
            "## Doubts",
            "## Review",
        ],
        &[
            "## Summary\r",
            "## Related  ",
            "## Tests",
            "## Doubts\t",
            "## Review",
        ],
    ];
    for headings in cases {
        let (outcome, steps) = ready(Fake {
            message: sectioned(headings),
            sections_adr: Some(ACCEPTED),
            ..Fake::default()
        });
        assert!(
            matches!(&outcome, Ok(Outcome { end: End::Done, .. })),
            "{headings:?}: {outcome:?}"
        );
        assert_eq!(steps, ["fetch", "rebase origin/main"], "{headings:?}");
    }
}

/// A hand-off without one of the five, with two swapped, or with one twice is refused before the
/// rebase, for the reason `sections`, naming the heading and the form.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn a_hand_off_without_a_section_or_out_of_order_or_repeated_is_refused() {
    let cases: [(&[&str], &str); 4] = [
        (
            &["## Summary", "## Related", "## Tests", "## Review"],
            "## Doubts",
        ),
        (
            &[
                "## Summary",
                "## Related",
                "## Doubts",
                "## Tests",
                "## Review",
            ],
            "## Tests",
        ),
        (
            &[
                "## Summary",
                "## Related",
                "## Tests",
                "## Doubts",
                "## Review",
                "## Review",
            ],
            "## Review",
        ),
        (
            &["## Related", "## Tests", "## Doubts", "## Review"],
            "## Summary",
        ),
    ];
    for (headings, named) in cases {
        let (outcome, steps) = ready(Fake {
            message: sectioned(headings),
            sections_adr: Some(ACCEPTED),
            ..Fake::default()
        });
        let refusal = outcome.expect_err(&format!("{headings:?} passes"));
        assert_eq!(refusal.reason, SECTIONS, "{headings:?}");
        assert!(
            refusal.message.contains(named),
            "{headings:?}: {}",
            refusal.message
        );
        assert!(
            refusal.message.contains(".agents/skills/review/handoff.md"),
            "{}",
            refusal.message
        );
        assert_eq!(steps, ["fetch"], "{headings:?}: the branch moved");
    }
}

/// Where the merge base holds no ADR on the five sections, or holds it proposed or superseded,
/// a hand-off without them is decided as before.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn a_hand_off_without_sections_passes_where_the_adr_is_not_accepted() {
    for adr in [None, Some(PROPOSED), Some(SUPERSEDED)] {
        let (outcome, steps) = ready(Fake {
            sections_adr: adr,
            ..Fake::default()
        });
        assert!(
            matches!(&outcome, Ok(Outcome { end: End::Done, .. })),
            "{adr:?}: {outcome:?}"
        );
        assert_eq!(steps, ["fetch", "rebase origin/main"], "{adr:?}");
    }
}

/// The check of the sections follows the one of the Measures line: a hand-off without either is
/// refused for its Measures line, as the script refuses it.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn the_measures_line_is_checked_before_the_sections() {
    let (outcome, _) = ready(Fake {
        message: hand_off(""),
        sections_adr: Some(ACCEPTED),
        ..Fake::default()
    });
    assert!(
        matches!(&outcome, Ok(Outcome { end: End::Refused(m), .. }) if m.contains("Measures:")),
        "{outcome:?}"
    );
}

/// The template's ADR of the lanes, accepted and proposed.
const LANES_ACCEPTED: &str = "# Changes take three lanes\n\n\
                              - **Status:** 🟢 accepted\n- **Date:** 2026-12-27\n\n## Context\n";
const LANES_PROPOSED: &str = "# Changes take three lanes\n\n\
                              - **Status:** 🟡 proposed\n- **Date:** 2026-12-27\n\n## Context\n";

/// The run on a branch of the paths given, its hand-off naming the lanes given, where the head
/// holds the template's ADR of the lanes accepted.
fn laned(lane: &[&'static str], paths: &[&'static str]) -> (Result<Outcome, Refusal>, Vec<String>) {
    ready(Fake {
        lanes_adr: Some(LANES_ACCEPTED),
        lane: lane.to_vec(),
        paths: paths.to_vec(),
        ..Fake::default()
    })
}

/// Whether the run passed and rebased the branch.
fn passed(outcome: &Result<Outcome, Refusal>, steps: &[String]) -> bool {
    matches!(outcome, Ok(Outcome { end: End::Done, .. }))
        && steps == ["fetch", "rebase origin/main"]
}

/// The refusal of the lane, the branch left as it was.
fn lane_refusal(outcome: Result<Outcome, Refusal>, steps: &[String]) -> String {
    let refusal = outcome.expect_err("passes");
    assert_eq!(refusal.reason, LANE, "{}", refusal.message);
    assert_eq!(steps, ["fetch"], "the branch moved");
    refusal.message
}

/// A risky path passes with the lane risky; with routine or normal it is refused before the
/// rebase, naming the lane named, the lane called for, and the path.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn a_risky_path_asks_for_the_lane_risky() {
    let paths = ["docs/a.md", ".github/workflows/ci.yml", "src/x.rs"];
    let (outcome, steps) = laned(&["risky"], &paths);
    assert!(passed(&outcome, &steps), "{outcome:?}");
    for named in ["routine", "normal"] {
        let (outcome, steps) = laned(&[named], &paths);
        let message = lane_refusal(outcome, &steps);
        for word in [named, "risky", ".github/workflows/ci.yml"] {
            assert!(message.contains(word), "{named}: {message}");
        }
    }
}

/// A hand-off without the trailer `Lane:`, with two, or with a value that names no lane is
/// refused.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn a_hand_off_names_exactly_one_lane_of_the_three() {
    let cases: [&[&str]; 4] = [&[], &["routine", "risky"], &["fast"], &["Routine"]];
    for lane in cases {
        let (outcome, steps) = laned(lane, &["docs/a.md"]);
        let message = lane_refusal(outcome, &steps);
        assert!(message.contains("Lane:"), "{lane:?}: {message}");
    }
}

/// Both paths of a rename count, and so does a deleted path: a risky one with routine is refused.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn a_renamed_or_deleted_risky_path_asks_for_the_lane_risky() {
    for paths in [
        &[".github/old.yml", "docs/new.yml"][..],
        &[".github/gone.yml"][..],
    ] {
        let (outcome, steps) = laned(&["routine"], paths);
        let message = lane_refusal(outcome, &steps);
        assert!(message.contains(".github/"), "{paths:?}: {message}");
    }
}

/// Routine paths alone, and an empty branch, pass with routine; a path outside the routine ones
/// calls for normal, which normal and risky meet and routine does not.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn routine_paths_pass_with_routine_and_any_other_path_asks_for_normal() {
    for paths in [&["docs/a.md", "docs/b/c.md"][..], &[][..]] {
        let (outcome, steps) = laned(&["routine"], paths);
        assert!(passed(&outcome, &steps), "{paths:?}: {outcome:?}");
    }
    let paths = ["docs/a.md", "src/x.rs"];
    for lane in ["normal", "risky"] {
        let (outcome, steps) = laned(&[lane], &paths);
        assert!(passed(&outcome, &steps), "{lane}: {outcome:?}");
    }
    let (outcome, steps) = laned(&["routine"], &paths);
    let message = lane_refusal(outcome, &steps);
    for word in ["routine", "normal", "src/x.rs"] {
        assert!(message.contains(word), "{message}");
    }
}

/// A key of `[lanes]` without paths matches no path, and so does the table absent: a branch of
/// paths calls for normal.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn a_lane_without_paths_matches_no_path() {
    let (outcome, steps) = ready(Fake {
        lanes_adr: Some(LANES_ACCEPTED),
        lane: vec!["routine"],
        paths: vec![".github/ci.yml"],
        table: config::Lanes::default(),
        ..Fake::default()
    });
    let message = lane_refusal(outcome, &steps);
    assert!(message.contains("normal"), "{message}");
    let (outcome, steps) = ready(Fake {
        lanes_adr: Some(LANES_ACCEPTED),
        lane: vec!["normal"],
        paths: vec![".github/ci.yml"],
        table: config::Lanes::default(),
        ..Fake::default()
    });
    assert!(passed(&outcome, &steps), "{outcome:?}");
}

/// A branch whose only path is the README passes with routine where its diff adds and removes
/// only lines of the template release, though no routine pathspec names it; another line asks
/// for normal.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn the_readme_s_release_line_alone_is_routine() {
    let release = [
        "- **Template release:** v0.16.0",
        "- **Template release:** v0.17.0",
    ];
    for (readme, routine) in [
        (&release[..], true),
        (
            &["- **Template release:** v0.17.0", "More text."][..],
            false,
        ),
        (&["- Template release: v0.17.0"][..], false),
    ] {
        let (outcome, steps) = ready(Fake {
            lanes_adr: Some(LANES_ACCEPTED),
            lane: vec!["routine"],
            paths: vec!["README.md"],
            readme: readme.to_vec(),
            table: config::Lanes::default(),
            ..Fake::default()
        });
        if routine {
            assert!(passed(&outcome, &steps), "{readme:?}: {outcome:?}");
        } else {
            let message = lane_refusal(outcome, &steps);
            assert!(message.contains("README.md"), "{message}");
        }
    }
}

/// Where the merge base holds no ADR of the lanes, or holds it proposed, a hand-off without its
/// lane and with a risky path is decided as before.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn a_hand_off_without_its_lane_passes_where_the_adr_is_not_accepted() {
    for adr in [None, Some(LANES_PROPOSED)] {
        let (outcome, steps) = ready(Fake {
            lanes_adr: adr,
            paths: vec![".github/ci.yml"],
            ..Fake::default()
        });
        assert!(passed(&outcome, &steps), "{adr:?}: {outcome:?}");
    }
}

/// The check of the lane follows the one of the sections: a hand-off that breaks both is refused
/// for its sections.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn the_sections_are_checked_before_the_lane() {
    let (outcome, _) = ready(Fake {
        sections_adr: Some(ACCEPTED),
        lanes_adr: Some(LANES_ACCEPTED),
        paths: vec![".github/ci.yml"],
        ..Fake::default()
    });
    assert_eq!(outcome.expect_err("passes").reason, SECTIONS);
}

/// The table of the lanes is read at the merge base, and a `nuc.toml` there that cannot be read
/// refuses the lane, naming the merge base and why, before the rebase.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn an_unreadable_table_at_the_merge_base_refuses_the_lane() {
    let (outcome, steps) = ready(Fake {
        lanes_adr: Some(LANES_ACCEPTED),
        lane: vec!["risky"],
        paths: vec![".github/ci.yml"],
        base_unreadable: Some("nuc.toml:4: unreadable — the empty string"),
        ..Fake::default()
    });
    let message = lane_refusal(outcome, &steps);
    assert_eq!(
        message,
        "the nuc.toml at the merge base <base> cannot be read, so its table [lanes] names no lane \
         for the paths of the branch: nuc.toml:4: unreadable — the empty string"
    );
}

/// A branch forked before `main` took up the ADR of the lanes, or the one of the sections, is
/// judged by what `origin/main` holds now, in one run and before the rebase, so the branch is left
/// as it was.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn a_branch_forked_before_main_took_up_an_adr_is_judged_by_origin_main() {
    let (outcome, steps) = ready(Fake {
        paths: vec![".github/ci.yml"],
        main: Some(Record {
            lanes_adr: Some(LANES_ACCEPTED),
            ..Record::default()
        }),
        ..Fake::default()
    });
    let message = lane_refusal(outcome, &steps);
    assert!(message.contains("0 Lane: trailers"), "{message}");
    let (outcome, steps) = ready(Fake {
        main: Some(Record {
            sections_adr: Some(ACCEPTED),
            ..Record::default()
        }),
        ..Fake::default()
    });
    assert_eq!(outcome.expect_err("passes").reason, SECTIONS);
    assert_eq!(steps, ["fetch"]);
}

/// The lane called for is the higher of the two tables: a path the merge base names routine and
/// `origin/main` names risky calls for risky, and a path `origin/main` no longer names risky still
/// calls for risky by the merge base's table.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn the_lane_called_for_is_the_higher_of_the_two_tables() {
    let routine = config::Lanes {
        routine: vec!["docs/".to_owned(), ".github/".to_owned()],
        risky: Vec::new(),
    };
    let risky = config::Lanes {
        routine: vec!["docs/".to_owned()],
        risky: vec![".github/".to_owned()],
    };
    for (case, base, main) in [("main", &routine, &risky), ("base", &risky, &routine)] {
        let (outcome, steps) = ready(Fake {
            lanes_adr: Some(LANES_ACCEPTED),
            lane: vec!["normal"],
            paths: vec![".github/ci.yml"],
            table: base.clone(),
            main: Some(Record {
                lanes_adr: Some(LANES_ACCEPTED),
                table: main.clone(),
                ..Record::default()
            }),
            ..Fake::default()
        });
        let message = lane_refusal(outcome, &steps);
        assert!(
            message.contains("the path .github/ci.yml calls for risky"),
            "{case}: {message}"
        );
    }
}

/// A `nuc.toml` at `origin/main` that cannot be read refuses the lane and names `origin/main`.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn an_unreadable_table_at_origin_main_refuses_the_lane() {
    let (outcome, steps) = ready(Fake {
        lanes_adr: Some(LANES_ACCEPTED),
        lane: vec!["risky"],
        paths: vec![".github/ci.yml"],
        main: Some(Record {
            lanes_adr: Some(LANES_ACCEPTED),
            unreadable: Some("nuc.toml:4: unreadable — the empty string"),
            ..Record::default()
        }),
        ..Fake::default()
    });
    let message = lane_refusal(outcome, &steps);
    assert_eq!(
        message,
        "the nuc.toml at origin/main <origin/main> cannot be read, so its table [lanes] names no \
         lane for the paths of the branch: nuc.toml:4: unreadable — the empty string"
    );
}

/// Verifies: API-branch-handoff-fills-measures
/// A hand-off ending in `tokens -` is refused with the reason `tokens` where the transcripts hold
/// requests of the branch, and nothing moves; where they hold none it is ready as before, and a
/// hand-off with its tokens never asks for them (§6).
#[test]
fn tokens_dash_is_refused_where_the_branch_has_transcripts() {
    let dash = "- Measures: checks 12 s | review rounds 2 | repeats 0 | tokens -";
    let mut fake = Fake {
        message: hand_off(dash),
        table: config::Lanes::default(),
        tokens: true,
        ..Fake::default()
    };
    let outcome = run(&mut fake);
    let End::NotDecided(refusal) = outcome.end else {
        panic!("{:?}", outcome.end);
    };
    assert_eq!(refusal.reason, TOKENS);
    assert!(refusal.message.contains("tokens -"), "{}", refusal.message);
    assert!(
        !fake.steps.iter().any(|step| step.starts_with("rebase")),
        "{:?}",
        fake.steps
    );

    let mut fake = Fake {
        message: hand_off(dash),
        table: config::Lanes::default(),
        ..Fake::default()
    };
    assert_eq!(run(&mut fake).end, End::Done);

    let mut fake = Fake {
        table: config::Lanes::default(),
        tokens: true,
        ..Fake::default()
    };
    assert_eq!(run(&mut fake).end, End::Done);
    assert!(
        !fake.steps.iter().any(|step| step == "tokens"),
        "{:?}",
        fake.steps
    );
}
