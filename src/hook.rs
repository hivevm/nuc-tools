//! The decisions of `nuc hook`: what each git hook of the template decides from the git state, as
//! the bash hook of the release does (API-pre-push-names-uncommitted-paths). The shell reads the
//! state; these functions decide on it, and the reference shim runs the project's check where they
//! say it runs. The rules decide every tree alike and read no release; the shell refuses a tree
//! below the floor before any of them decides (API-floor-at-v0-19-0 §1).

use crate::branch::ready::is_fixup;
use crate::finding::Finding;

/// A hook rule: its ID and the reason `nuc explain` gives. A hook rule decides in `nuc hook`
/// alone; `nuc check` knows its ID, so that one `nuc.toml` lists both, and runs it never.
pub struct HookRule {
    pub id: &'static str,
    /// The reasons of the findings it refuses with, as a rule's
    /// (API-command-line-explains-clauses).
    pub reasons: &'static [&'static str],
    pub explain: &'static str,
    /// The clauses it decides, each `<ADR> §n`, or an ADR as a whole: what `nuc explain <ADR>
    /// [§n]` lists it under (API-command-line-explains-clauses §10).
    pub decides: &'static [&'static str],
    /// Whether it ports a bash hook: such a rule is on where the repository has no `nuc.toml`, and
    /// one added later ships off (API-toml-minimum-rules-workflows §5).
    pub ports_bash: bool,
}

/// The refusal of a commit on `main`.
pub const COMMIT_ON_MAIN: HookRule = HookRule {
    id: "hook/commit-on-main",
    reasons: &["main"],
    explain: "a commit lands on a branch, never on main, and changes reach main through a pull \
              request (NUC-main-only-via-pr §1, §4); the pre-commit hook refuses a commit while \
              the checkout is on main",
    decides: &["NUC-main-only-via-pr §1", "NUC-main-only-via-pr §4"],
    ports_bash: true,
};

/// The full check, with `--changed`, on the commit that concludes a conflicted merge.
pub const MERGE_CHECKS: HookRule = HookRule {
    id: "hook/merge-checks",
    reasons: &[],
    explain: "the resolution of a conflicted merge is the one part of a merge written by hand, so \
              the pre-commit hook has nuc gate --changed run the checks of the list nuc carries \
              and those nuc.toml declares on the commit that concludes it, and refuses it while \
              the checks are red",
    decides: &[],
    ports_bash: true,
};

/// The refusal of a merge on `main`.
pub const MERGE_ON_MAIN: HookRule = HookRule {
    id: "hook/merge-on-main",
    reasons: &["main"],
    explain: "changes reach main through a pull request, and the local main only takes up the \
              remote's by a fast-forward (NUC-main-only-via-pr §1, §4); the pre-merge-commit \
              hook refuses a merge while the checkout is on main",
    decides: &["NUC-main-only-via-pr §1", "NUC-main-only-via-pr §4"],
    ports_bash: true,
};

/// The documentation check on a commit that concludes no merge.
pub const COMMIT_DOCS: HookRule = HookRule {
    id: "hook/commit-docs",
    reasons: &[],
    explain: "the checks pass before a commit, so the pre-commit hook has nuc gate --only \
              \"Documentation consistency\" run the documentation check of the list nuc carries \
              on every commit off main that concludes no merge, and refuses it while the documentation check is \
              red; it reads the working tree.",
    decides: &[],
    ports_bash: true,
};

/// The refusal of the commit that concludes a merge on a `feat/` branch.
pub const CONCLUDED_MERGE_ON_FEAT: HookRule = HookRule {
    id: "hook/concluded-merge-on-feat",
    reasons: &["feat"],
    explain: "a feat/ branch carries no merge commit: a branch reaches it rebased onto it and by a \
              fast-forward (NUC-main-only-via-pr §5), so the pre-commit hook refuses the commit \
              that concludes a merge that stopped on one.",
    decides: &["NUC-main-only-via-pr §5"],
    ports_bash: true,
};

/// The refusal of a merge on a `feat/` branch.
pub const MERGE_ON_FEAT: HookRule = HookRule {
    id: "hook/merge-on-feat",
    reasons: &["feat"],
    explain: "a feat/ branch carries no merge commit: a branch reaches it rebased onto it and by a \
              fast-forward (NUC-main-only-via-pr §5), so the pre-merge-commit hook refuses a \
              merge while the checkout is on one.",
    decides: &["NUC-main-only-via-pr §5"],
    ports_bash: true,
};

/// The documentation check on the tree of a merge into any other branch.
pub const MERGE_DOCS: HookRule = HookRule {
    id: "hook/merge-docs",
    reasons: &[],
    explain: "two branches green on their own collide at a merge mostly in the record, which \
              the documentation check decides in about a second, so the pre-merge-commit hook has \
              nuc gate --only \"Documentation consistency\" run it on the merged tree and \
              refuses the merge while it is red",
    decides: &[],
    ports_bash: true,
};

/// The refusal of a push to the remote's `main`, its deletion included.
pub const PUSH_TO_MAIN: HookRule = HookRule {
    id: "hook/push-to-main",
    reasons: &["main"],
    explain: "changes reach main through a pull request, not a push (NUC-main-only-via-pr §4); \
              the pre-push hook refuses any push to the remote's main, its deletion included",
    decides: &["NUC-main-only-via-pr §1", "NUC-main-only-via-pr §4"],
    ports_bash: true,
};

/// The full check, with `--changed`, before a push.
pub const PUSH_CHECKS: HookRule = HookRule {
    id: "hook/push-checks",
    reasons: &["dirty"],
    // The ADR is spelt in two parts: this repository's record lacks it, and `docs/adr-refs` reads
    // a whole identifier as a citation of the record.
    explain: concat!(
        "the checks pass before anything is pushed (NUC-",
        "checks-run-by-nuc §3, as the shim's refusal cites it), so the pre-push hook has nuc gate \
         --changed run the checks of the list nuc carries and those nuc.toml declares before a \
         push that sends a ref, unless they passed before on the tree it pushes, and \
         refuses the push while they are red; it refuses a push from a working tree with \
         uncommitted paths, which the checks would judge in place of what the push sends, and \
         names them (API-pre-push-names-uncommitted-paths)"
    ),
    decides: &["NUC-checks-run-by-nuc §3"],
    ports_bash: true,
};

/// The refusal of a move of the local `main` to a commit `origin/main` lacks.
pub const MAIN_MOVES: HookRule = HookRule {
    id: "hook/main-moves",
    reasons: &["main"],
    explain: "changes reach main through a pull request, and the local main only takes up the \
              remote's (NUC-main-only-via-pr §4); the reference-transaction hook refuses any \
              update of main to a commit origin/main lacks, as a fast-forward to a local branch, \
              a cherry-pick, a reset, or git branch -f would make it",
    decides: &["NUC-main-only-via-pr §1", "NUC-main-only-via-pr §4"],
    ports_bash: true,
};

/// The refusal of a fixup commit on a branch bound for `main`
/// (API-hook-fixups-v0-14-2).
pub const PUSH_FIXUPS: HookRule = HookRule {
    id: "hook/push-fixups",
    reasons: &["fixup"],
    explain: "main keeps what it merges (NUC-main-only-via-pr §4), so the pre-push hook refuses the \
              push of a branch bound for main, any branch but main and those under ticket/ and \
              feat/, that carries a commit whose subject starts with 'fixup! ', 'squash! ', or \
              'amend! ', among the commits origin/main lacks, else main, else all; it ships off, \
              and refuses only where nuc.toml lists it",
    decides: &["NUC-main-only-via-pr §4"],
    ports_bash: false,
};

/// Every hook rule this `nuc` knows; those that port a bash hook are on where the repository has
/// no `nuc.toml` (API-toml-minimum-rules-workflows §5).
pub const ALL: &[HookRule] = &[
    COMMIT_ON_MAIN,
    COMMIT_DOCS,
    CONCLUDED_MERGE_ON_FEAT,
    MERGE_CHECKS,
    MERGE_ON_MAIN,
    MERGE_ON_FEAT,
    MERGE_DOCS,
    PUSH_TO_MAIN,
    PUSH_CHECKS,
    MAIN_MOVES,
    PUSH_FIXUPS,
];

/// How many green trees the record keeps, the last first out.
pub const RECORD_LIMIT: usize = 50;

/// The hook rule with the ID, if this `nuc` knows it.
pub fn find(id: &str) -> Option<&'static HookRule> {
    ALL.iter().find(|rule| rule.id == id)
}

/// What a hook answers the shim: pass, refuse with its findings, pass so far and the check of the
/// hook runs now, or pass so far and the documentation check runs now, exit 0, 1, 3, and 4
/// (API-pre-push-names-uncommitted-paths).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Pass,
    Refuse(Vec<Finding>),
    RunCheck,
    RunDocs,
}

impl Answer {
    /// The refusal with one finding.
    fn refuse(finding: Finding) -> Self {
        Answer::Refuse(vec![finding])
    }
}

/// The git state `pre-commit` and `pre-merge-commit` decide on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Commit {
    /// The branch the checkout is on, none on a detached `HEAD`.
    pub branch: Option<String>,
    /// Whether `MERGE_HEAD` names a commit: the commit concludes a merge that stopped. Read by
    /// `pre-commit` alone, since every merge `pre-merge-commit` sees has one.
    pub merging: bool,
    /// Whether the repository has a work tree with `nuc.toml` in it, whose checks `nuc gate` runs
    /// by the list `nuc` carries: the shim runs them where the hook answers so.
    pub checks: bool,
}

/// The refusal of a merge, or of its conclusion, on the `feat/` branch the checkout is on.
fn on_feat(rule: &HookRule, branch: &str) -> Answer {
    Answer::refuse(Finding {
        rule: rule.id,
        reason: "feat",
        file: format!("refs/heads/{branch}"),
        line: None,
        message: format!(
            "the checkout is on the feat/ branch '{branch}', which carries no merge commit \
             (NUC-main-only-via-pr §5). git merge --abort, then rebase the branch onto it and \
             move it forward: git rebase {branch} <branch>, then git switch {branch} && git merge \
             --ff-only <branch>"
        ),
    })
}

/// `pre-merge-commit`: refuse a merge on `main` and on a `feat/` branch; on any other branch, the
/// merge only after the documentation check, where there is one to run.
pub fn pre_merge_commit(state: &Commit, on: &dyn Fn(&HookRule) -> bool) -> Answer {
    let branch = state.branch.as_deref();
    if branch == Some("main") && on(&MERGE_ON_MAIN) {
        return Answer::refuse(Finding {
            rule: MERGE_ON_MAIN.id,
            reason: "main",
            file: "refs/heads/main".to_owned(),
            line: None,
            message: "the checkout is on 'main', and changes reach main through a pull request \
                      (NUC-main-only-via-pr §1, §4). git merge --abort, then rebase the branch \
                      onto a feat/ branch, or take up the remote's main: git merge --ff-only \
                      origin/main"
                .to_owned(),
        });
    }
    if let Some(feat) = branch.filter(|branch| branch.starts_with("feat/"))
        && on(&MERGE_ON_FEAT)
    {
        return on_feat(&MERGE_ON_FEAT, feat);
    }
    if state.checks && on(&MERGE_DOCS) {
        return Answer::RunCheck;
    }
    Answer::Pass
}

/// `pre-commit`: refuse a commit on `main`, and the commit that concludes a merge on a `feat/`
/// branch; on any other branch, the commit that concludes a conflicted merge only after the full
/// check, and every other commit only after the documentation check, where there is one to run.
/// `on` says which hook rules are turned on.
pub fn pre_commit(state: &Commit, on: &dyn Fn(&HookRule) -> bool) -> Answer {
    let branch = state.branch.as_deref();
    if branch == Some("main") && on(&COMMIT_ON_MAIN) {
        return Answer::refuse(Finding {
            rule: COMMIT_ON_MAIN.id,
            reason: "main",
            file: "refs/heads/main".to_owned(),
            line: None,
            message: "the checkout is on 'main', and changes reach main through a pull request \
                      (NUC-main-only-via-pr §1, §4). Create a branch first: git switch -c <name>"
                .to_owned(),
        });
    }
    if state.merging {
        if let Some(feat) = branch.filter(|branch| branch.starts_with("feat/"))
            && on(&CONCLUDED_MERGE_ON_FEAT)
        {
            return on_feat(&CONCLUDED_MERGE_ON_FEAT, feat);
        }
        if state.checks && on(&MERGE_CHECKS) {
            return Answer::RunCheck;
        }
        return Answer::Pass;
    }
    if state.checks && on(&COMMIT_DOCS) {
        return Answer::RunDocs;
    }
    Answer::Pass
}

/// One line git hands `pre-push` on its standard input: the remote ref, and the local object, none
/// for a deletion, which sends an object of zeros.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushedRef {
    pub local_object: Option<String>,
    pub remote_ref: String,
}

/// The refs of `pre-push`'s standard input, one line each of four fields, local ref, local object,
/// remote ref, remote object, the objects in hex; a line in any other shape is not decided (Q-1).
pub fn pushed_refs(input: &str) -> Result<Vec<PushedRef>, String> {
    let hex = |field: &str| {
        matches!(field.len(), 40 | 64) && field.bytes().all(|b| b.is_ascii_hexdigit())
    };
    input
        .lines()
        .map(|line| match line.split(' ').collect::<Vec<_>>()[..] {
            [local, object, remote, remote_object]
                if !local.is_empty() && hex(object) && !remote.is_empty() && hex(remote_object) =>
            {
                Ok(PushedRef {
                    local_object: (!object.bytes().all(|b| b == b'0')).then(|| object.to_owned()),
                    remote_ref: remote.to_owned(),
                })
            }
            _ => Err(format!(
                "the standard input of pre-push holds a line that is not '<local ref> <local object> \
                 <remote ref> <remote object>': {line:?} — not decided"
            )),
        })
        .collect()
}

/// The git state `pre-push` decides on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Push {
    /// Each ref the push sends.
    pub refs: Vec<PushedRef>,
    /// The tree of `HEAD`, where there is a work tree and `HEAD` names a commit.
    pub tree: Option<String>,
    /// Whether the record of green trees holds that tree.
    pub recorded: bool,
    /// The working tree as git's status tells it without a command of the repository.
    pub worktree: Worktree,
    /// Whether the repository has a work tree with `nuc.toml` in it, whose checks `nuc gate` runs.
    pub checks: bool,
    /// The commits of each ref bound for `main`, read only where the push is judged; none
    /// otherwise.
    pub judged: Vec<Judged>,
}

/// The working tree as `pre-push` reads it, without a command of the repository (Q-7): one of the
/// three outcomes of the reading of API-pre-push-names-uncommitted-paths, or none without a work
/// tree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Worktree {
    /// No work tree.
    #[default]
    None,
    /// Clean: git's status lists no path.
    Clean,
    /// Not clean: the paths git's status lists, each as it writes it.
    Dirty(Vec<String>),
    /// Not decidable without a command of the repository, and why.
    Undecided(String),
}

/// How many uncommitted paths the refusal names; it counts the rest.
pub const DIRTY_NAMED: usize = 20;

/// A ref of the push and the commits it sends that its bound lacks, each as git's `%h %s` gives
/// it: the short hash, a blank, and the subject, the first paragraph of the message with its lines
/// joined by a blank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub pushed: PushedRef,
    /// The ref that bounds the commits, `origin/main`, else `main`; none where neither exists and
    /// every commit the object reaches counts.
    pub bound: Option<&'static str>,
    pub commits: Vec<String>,
}

/// The refs that bound the commits of a judged ref, as the hint names each, in the order they
/// are tried (API-hook-fixups-v0-14-2 §3).
pub const BOUNDS: [(&str, &str); 2] = [
    ("refs/remotes/origin/main", "origin/main"),
    ("refs/heads/main", "main"),
];

/// Whether a ref of the push is bound for `main`: it sends an object to `refs/heads/<name>`, and
/// `<name>` is not `main` and starts with neither `ticket/` nor `feat/`, which carry fixups until
/// their rebuild (API-hook-fixups-v0-14-2 §1, §2).
pub fn bound_for_main(pushed: &PushedRef) -> bool {
    pushed.local_object.is_some()
        && pushed
            .remote_ref
            .strip_prefix("refs/heads/")
            .is_some_and(|name| {
                name != "main" && !name.starts_with("ticket/") && !name.starts_with("feat/")
            })
}

/// Whether `hook/push-to-main` refuses the push: it is on, and a ref goes to the remote's `main`.
fn pushes_to_main(refs: &[PushedRef], on: &dyn Fn(&HookRule) -> bool) -> bool {
    on(&PUSH_TO_MAIN)
        && refs
            .iter()
            .any(|pushed| pushed.remote_ref == "refs/heads/main")
}

/// Whether the shell reads the commits `hook/push-fixups` judges: where it
/// is on, a ref is bound for `main`, and `hook/push-to-main` does not refuse the push first. Where
/// it is not, nothing is read for the rule.
pub fn reads_fixups(refs: &[PushedRef], on: &dyn Fn(&HookRule) -> bool) -> bool {
    on(&PUSH_FIXUPS) && !pushes_to_main(refs, on) && refs.iter().any(bound_for_main)
}

/// What `pre-push` answers, and the notices it writes before, which decide nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushAnswer {
    pub notices: Vec<String>,
    pub answer: Answer,
}

/// `pre-push`: refuse a push to the remote's `main`; refuse each fixup a ref bound for `main`
/// carries; pass one that only deletes; pass a clean tree the checks passed on before; otherwise
/// the full check, where there is one to run.
pub fn pre_push(state: &Push, on: &dyn Fn(&HookRule) -> bool) -> PushAnswer {
    if pushes_to_main(&state.refs, on) {
        let answer = Answer::refuse(Finding {
            rule: PUSH_TO_MAIN.id,
            reason: "main",
            file: "refs/heads/main".to_owned(),
            line: None,
            message: "changes reach main through a pull request, not a push \
                      (NUC-main-only-via-pr §4). Push a branch of its own and open one: gh pr \
                      create --base main"
                .to_owned(),
        });
        return PushAnswer {
            notices: Vec::new(),
            answer,
        };
    }
    let judges = on(&PUSH_FIXUPS);
    let fixups: Vec<Finding> = state
        .judged
        .iter()
        .filter(|judged| judges && bound_for_main(&judged.pushed))
        .flat_map(|judged| {
            let rebase = match judged.bound {
                Some(bound) => format!("git rebase -i --autosquash {bound}"),
                None => "git rebase -i --autosquash --root".to_owned(),
            };
            judged
                .commits
                .iter()
                .filter(|commit| is_fixup(commit))
                .map(move |commit| {
                    let (hash, subject) = commit.split_once(' ').unwrap_or((commit, ""));
                    Finding {
                        rule: PUSH_FIXUPS.id,
                        reason: "fixup",
                        file: judged.pushed.remote_ref.clone(),
                        line: None,
                        message: format!(
                            "{hash} '{subject}': a fixup on a branch bound for main, which keeps \
                             what it merges — fold it into the commit it fixes \
                             (NUC-main-only-via-pr §4): {rebase}"
                        ),
                    }
                })
        })
        .collect();
    if !fixups.is_empty() {
        return PushAnswer {
            notices: Vec::new(),
            answer: Answer::Refuse(fixups),
        };
    }
    let mut notices = Vec::new();
    let only_deletes = state
        .refs
        .iter()
        .all(|pushed| pushed.local_object.is_none());
    // A working tree no reading decides keeps the wider refusal: its checks run, the record not
    // read (SEC-repository-commands-neutralized-in-submodules).
    let undecided = matches!(state.worktree, Worktree::Undecided(_));
    let answer = if !state.refs.is_empty() && only_deletes {
        Answer::Pass
    } else if state.tree.is_some() && state.recorded && !undecided {
        notices.push("pre-push: the checks passed on this tree before; not run again.".to_owned());
        Answer::Pass
    } else if state.checks && on(&PUSH_CHECKS) {
        match &state.worktree {
            // A push that sends no ref has nothing the working tree could stand in for.
            Worktree::Dirty(_) if state.refs.is_empty() => Answer::Pass,
            Worktree::Dirty(paths) => Answer::refuse(dirty(&state.refs, paths)),
            Worktree::Undecided(why) => {
                notices.push(format!(
                    "pre-push: the checks judge the working tree, which may hold what the push \
                     does not send: {why}"
                ));
                Answer::RunCheck
            }
            Worktree::Clean | Worktree::None => Answer::RunCheck,
        }
    } else {
        Answer::Pass
    };
    PushAnswer { notices, answer }
}

/// The refusal of a push from a working tree with uncommitted paths, at the first ref the push
/// sends: the first [`DIRTY_NAMED`] paths and the count of the rest
/// (API-pre-push-names-uncommitted-paths).
fn dirty(refs: &[PushedRef], paths: &[String]) -> Finding {
    let at = refs
        .iter()
        .find(|pushed| pushed.local_object.is_some())
        .or(refs.first())
        .map_or_else(String::new, |pushed| pushed.remote_ref.clone());
    let mut named = paths
        .iter()
        .take(DIRTY_NAMED)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if paths.len() > DIRTY_NAMED {
        named.push_str(&format!(" and {} more", paths.len() - DIRTY_NAMED));
    }
    Finding {
        rule: PUSH_CHECKS.id,
        reason: "dirty",
        file: at,
        line: None,
        message: format!(
            "the working tree has uncommitted paths, and the checks would judge them, not what the \
             push sends: {named} — commit or stash them, or push from a clean worktree"
        ),
    }
}

/// The record of green trees with `tree` added last: the other trees it holds, the last
/// [`RECORD_LIMIT`] - 1 of them, then the tree, one per line.
pub fn record(existing: &str, tree: &str) -> String {
    let kept: Vec<&str> = existing.lines().filter(|line| *line != tree).collect();
    let start = kept.len().saturating_sub(RECORD_LIMIT - 1);
    let mut out: String = kept[start..]
        .iter()
        .map(|line| format!("{line}\n"))
        .collect();
    out.push_str(tree);
    out.push('\n');
    out
}

/// Whether the record of green trees holds `tree` as a line of its own.
pub fn holds(record: &str, tree: &str) -> bool {
    record.lines().any(|line| line == tree)
}

/// One update of a reference transaction, as git hands it on the standard input: the new object,
/// none for a deletion, which is all zeros, and the ref.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefUpdate {
    pub new: Option<String>,
    pub reference: String,
}

/// The updates of `reference-transaction`'s standard input, one line each of three fields, old
/// value, new value, ref, each value an object in hex or, for a symbolic ref, `ref:` and its
/// target, as git from 2.47 hands them; a line in any other shape is not decided (Q-1). A
/// symbolic value of `main` is no commit `origin/main` has, as the bash finds it.
pub fn ref_updates(input: &str) -> Result<Vec<RefUpdate>, String> {
    let hex = |field: &str| {
        (matches!(field.len(), 40 | 64) && field.bytes().all(|b| b.is_ascii_hexdigit()))
            || field
                .strip_prefix("ref:")
                .is_some_and(|target| !target.is_empty())
    };
    input
        .lines()
        .map(|line| match line.split(' ').collect::<Vec<_>>()[..] {
            [old, new, reference] if hex(old) && hex(new) && !reference.is_empty() => {
                Ok(RefUpdate {
                    new: (!new.bytes().all(|b| b == b'0')).then(|| new.to_owned()),
                    reference: reference.to_owned(),
                })
            }
            _ => Err(format!(
                "the standard input of reference-transaction holds a line that is not '<old \
                 object> <new object> <ref>': {line:?} — not decided"
            )),
        })
        .collect()
}

/// The commits of the local `main` a transaction moves it to: each new object of
/// `refs/heads/main` that is no deletion and not where `main` already is, `current`.
pub fn moves_of_main<'a>(updates: &'a [RefUpdate], current: Option<&str>) -> Vec<&'a str> {
    updates
        .iter()
        .filter(|update| update.reference == "refs/heads/main")
        .filter_map(|update| update.new.as_deref())
        .filter(|new| Some(*new) != current)
        .collect()
}

/// `origin/main` as the transaction leaves it: the last new object it gives the ref, else where it
/// is, `before`.
pub fn remote_main(updates: &[RefUpdate], before: Option<String>) -> Option<String> {
    updates
        .iter()
        .rev()
        .filter(|update| update.reference == "refs/remotes/origin/main")
        .find_map(|update| update.new.clone())
        .or(before)
}

/// `reference-transaction` in the `prepared` state: refuse a move of `main` to a commit the
/// remote's main lacks, `has(commit)` saying whether it is one `origin/main` has; with the hint
/// for a `main` already ahead where `has(current)` says it is not.
pub fn reference_transaction(
    moves: &[&str],
    current: Option<&str>,
    has: &dyn Fn(&str) -> bool,
    on: &dyn Fn(&HookRule) -> bool,
) -> Answer {
    if !on(&MAIN_MOVES) || moves.iter().all(|new| has(new)) {
        return Answer::Pass;
    }
    let hint = if current.is_some_and(|current| !has(current)) {
        "main has commits origin/main lacks; keep them on a branch and take main back: git switch \
         -c feat/<topic> main, then git branch -f main origin/main"
    } else {
        "Take up the remote's main: git merge --ff-only origin/main"
    };
    Answer::refuse(Finding {
        rule: MAIN_MOVES.id,
        reason: "main",
        file: "refs/heads/main".to_owned(),
        line: None,
        message: format!(
            "main moves only to what origin/main has, and changes reach it through a pull request \
             (NUC-main-only-via-pr §4). {hint}"
        ),
    })
}

/// The prose of the ADR index: every line but a table row, one that starts with `|`, as
/// `sed '/^|/d'` writes it, the last line without a newline where the text ends without one.
pub fn prose(text: &[u8]) -> Vec<u8> {
    if text.is_empty() {
        return Vec::new();
    }
    // One line per newline, the last without one included: a text of one newline is one empty
    // line, which `sed` writes back.
    let lines: Vec<&[u8]> = text
        .strip_suffix(b"\n")
        .unwrap_or(text)
        .split(|&b| b == b'\n')
        .collect();
    let chomped = !text.ends_with(b"\n");
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with(b"|") {
            continue;
        }
        out.extend_from_slice(line);
        if !(chomped && i + 1 == lines.len()) {
            out.push(b'\n');
        }
    }
    out
}

/// How the merge driver of the ADR index merges: the union of both sides' lines where its prose
/// is the prose merged on its own, `prose_merged`, none where that did not merge cleanly; else the
/// usual conflict. A rule changed next to a row the other side appended falls into one hunk with
/// it, and the union would keep both versions.
pub fn takes_union(prose_merged: Option<&[u8]>, union: Option<&[u8]>) -> bool {
    match (prose_merged, union) {
        (Some(merged), Some(union)) => prose(union) == merged,
        _ => false,
    }
}

/// The key of a row of the index: its first cell, where that cell is a link to an ADR; none for
/// any other line, a header or a separator among them.
fn row_key(line: &[u8]) -> Option<&[u8]> {
    let rest = line.strip_prefix(b"| [")?;
    let end = rest.iter().position(|&b| b == b'|')?;
    Some(rest[..end].trim_ascii_end())
}

/// Whether the status of a row, its last cell, is `🟡 proposed`.
fn proposed(row: &[u8]) -> bool {
    let cells = row.trim_ascii_end();
    let cells = cells.strip_suffix(b"|").unwrap_or(cells);
    let last = cells.rsplit(|&b| b == b'|').next().unwrap_or_default();
    last.trim_ascii() == "🟡 proposed".as_bytes()
}

/// The lines of a text, each without its newline.
fn lines_of(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    text.split_inclusive(|&b| b == b'\n')
        .map(|line| line.strip_suffix(b"\n").unwrap_or(line))
}

/// The one row of the ADR `key` that the three sides imply, or none where they imply no single
/// row (API-index-driver-folds-rows §2).
fn implied_row<'a>(key: &[u8], sides: [&'a [u8]; 3]) -> Option<&'a [u8]> {
    let mut rows = [None; 3];
    for (row, side) in rows.iter_mut().zip(sides) {
        let mut of_key = lines_of(side).filter(|line| row_key(line) == Some(key));
        *row = of_key.next();
        if of_key.next().is_some() {
            return None;
        }
    }
    let [base, ours, theirs] = rows;
    match (ours?, theirs?) {
        (ours, theirs) if ours == theirs => Some(ours),
        (ours, theirs) if base == Some(theirs) => Some(ours),
        (ours, theirs) if base == Some(ours) => Some(theirs),
        (ours, theirs) if base.is_none() && proposed(ours) != proposed(theirs) => {
            Some(if proposed(ours) { theirs } else { ours })
        }
        _ => None,
    }
}

/// The union of the index with the rows of each ADR it holds more than once folded into the one
/// row the three sides imply, at the place of that row in the union; none where the sides imply
/// no single row for such an ADR, and the merge is a conflict (API-index-driver-folds-rows).
pub fn fold_rows(sides: [&[u8]; 3], union: &[u8]) -> Option<Vec<u8>> {
    let mut counts: Vec<(&[u8], usize)> = Vec::new();
    for key in lines_of(union).filter_map(row_key) {
        match counts.iter_mut().find(|(seen, _)| *seen == key) {
            Some((_, count)) => *count += 1,
            None => counts.push((key, 1)),
        }
    }
    let mut kept: Vec<(&[u8], &[u8], bool)> = Vec::new();
    for (key, count) in counts {
        if count > 1 {
            let row = implied_row(key, sides)?;
            if !lines_of(union).any(|line| line == row) {
                return None;
            }
            kept.push((key, row, false));
        }
    }
    let mut out = Vec::with_capacity(union.len());
    for line in union.split_inclusive(|&b| b == b'\n') {
        let bare = line.strip_suffix(b"\n").unwrap_or(line);
        let keep = match row_key(bare).and_then(|key| kept.iter_mut().find(|k| k.0 == key)) {
            Some((_, row, taken)) if !*taken && bare == *row => {
                *taken = true;
                true
            }
            Some(_) => false,
            None => true,
        };
        if keep {
            out.extend_from_slice(line);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The state of a commit, `checks` in a work tree that has `nuc.toml`.
    fn state(branch: Option<&str>, merging: bool, checks: bool) -> Commit {
        Commit {
            branch: branch.map(str::to_owned),
            merging,
            checks,
        }
    }

    fn all(_: &HookRule) -> bool {
        true
    }

    fn none(_: &HookRule) -> bool {
        false
    }

    /// The one finding of a refusal; none for any other answer, or a refusal with more.
    fn one(answer: Answer) -> Option<Finding> {
        match answer {
            Answer::Refuse(mut findings) if findings.len() == 1 => findings.pop(),
            _ => None,
        }
    }

    // The bash case: "a commit on main".
    #[test]
    fn a_commit_on_main_is_refused_at_its_ref() {
        let Some(finding) = one(pre_commit(&state(Some("main"), false, true), &all)) else {
            panic!("a commit on main passed");
        };
        assert_eq!(finding.rule, "hook/commit-on-main");
        assert_eq!(finding.file, "refs/heads/main");
        assert!(finding.message.contains(
            "through a pull request (NUC-main-only-via-pr §1, §4). Create a branch first: git \
             switch -c <name>"
        ));
    }

    // The bash cases: "a commit on a branch", "a commit on a detached HEAD is not on main", and
    // a commit off main that concludes no merge runs the documentation check.
    #[test]
    fn a_commit_that_concludes_no_merge_off_main_runs_the_documentation_check() {
        for branch in [Some("feature"), Some("feat/x"), None] {
            assert_eq!(
                pre_commit(&state(branch, false, true), &all),
                Answer::RunDocs,
                "{branch:?}"
            );
            assert_eq!(
                pre_commit(&state(branch, false, false), &all),
                Answer::Pass,
                "{branch:?}: without nuc.toml no check runs"
            );
        }
        let only_main = |rule: &HookRule| rule.id == COMMIT_ON_MAIN.id;
        assert_eq!(
            pre_commit(&state(Some("feature"), false, true), &only_main),
            Answer::Pass
        );
    }

    // The bash cases: "concluding a conflicted merge …" on a branch and on main.
    #[test]
    fn a_concluded_merge_runs_the_check_on_a_branch_and_is_refused_on_main() {
        assert_eq!(
            pre_commit(&state(Some("topic"), true, true), &all),
            Answer::RunCheck
        );
        assert_eq!(pre_commit(&state(None, true, true), &all), Answer::RunCheck);
        assert!(matches!(
            pre_commit(&state(Some("main"), true, true), &all),
            Answer::Refuse(_)
        ));
    }

    #[test]
    fn without_nuc_toml_a_concluded_merge_passes() {
        assert_eq!(
            pre_commit(&state(Some("topic"), true, false), &all),
            Answer::Pass
        );
    }

    // The bash cases: "a merge on main, though the checks are green", "a merge into a branch while
    // the documentation check is red".
    #[test]
    fn a_merge_on_main_is_refused_and_one_elsewhere_runs_the_documentation_check() {
        let Some(finding) = one(pre_merge_commit(&state(Some("main"), false, true), &all)) else {
            panic!("a merge on main passed");
        };
        assert_eq!(finding.rule, "hook/merge-on-main");
        assert_eq!(finding.file, "refs/heads/main");
        assert!(finding.message.contains(
            "through a pull request (NUC-main-only-via-pr §1, §4). git merge --abort, then rebase \
             the branch onto a feat/ branch, or take up the remote's main: git merge --ff-only \
             origin/main"
        ));
        assert_eq!(
            pre_merge_commit(&state(Some("topic"), false, true), &all),
            Answer::RunCheck
        );
        assert_eq!(
            pre_merge_commit(&state(None, false, true), &all),
            Answer::RunCheck
        );
        assert_eq!(
            pre_merge_commit(&state(Some("topic"), false, false), &all),
            Answer::Pass
        );
        assert_eq!(
            pre_merge_commit(&state(Some("main"), false, true), &none),
            Answer::Pass
        );
    }

    // The bash of v0.11.0: a feat/ branch carries no merge commit.
    #[test]
    fn a_merge_on_a_feat_branch_and_its_conclusion_are_refused() {
        let Some(merge) = one(pre_merge_commit(&state(Some("feat/x"), false, true), &all)) else {
            panic!("a merge on feat/x passed");
        };
        assert_eq!((merge.rule, merge.reason), ("hook/merge-on-feat", "feat"));
        assert_eq!(merge.file, "refs/heads/feat/x");
        assert!(
            merge
                .message
                .contains("git rebase feat/x <branch>, then git switch feat/x")
        );
        let Some(concluded) = one(pre_commit(&state(Some("feat/x"), true, true), &all)) else {
            panic!("the conclusion of a merge on feat/x passed");
        };
        assert_eq!(concluded.rule, "hook/concluded-merge-on-feat");
        assert_eq!(concluded.file, "refs/heads/feat/x");
        assert_eq!(
            pre_merge_commit(&state(Some("feature"), false, true), &all),
            Answer::RunCheck
        );
        let off =
            |rule: &HookRule| rule.id != MERGE_ON_FEAT.id && rule.id != CONCLUDED_MERGE_ON_FEAT.id;
        assert_eq!(
            pre_merge_commit(&state(Some("feat/x"), false, true), &off),
            Answer::RunCheck
        );
        assert_eq!(
            pre_commit(&state(Some("feat/x"), true, true), &off),
            Answer::RunCheck
        );
    }

    #[test]
    fn rules_turned_off_decide_nothing() {
        assert_eq!(
            pre_commit(&state(Some("main"), true, true), &none),
            Answer::Pass
        );
        let only_main = |rule: &HookRule| rule.id == COMMIT_ON_MAIN.id;
        assert_eq!(
            pre_commit(&state(Some("feat/x"), true, true), &only_main),
            Answer::Pass
        );
    }

    const ZERO: &str = "0000000000000000000000000000000000000000";
    const ONE: &str = "1111111111111111111111111111111111111111";

    /// A push of each ref, of an object or, for `false`, of its deletion.
    fn push(refs: &[(&str, bool)]) -> Push {
        Push {
            refs: refs
                .iter()
                .map(|(remote_ref, sends)| PushedRef {
                    local_object: sends.then(|| ONE.to_owned()),
                    remote_ref: (*remote_ref).to_owned(),
                })
                .collect(),
            tree: Some("t".to_owned()),
            recorded: false,
            worktree: Worktree::Clean,
            checks: true,
            judged: Vec::new(),
        }
    }

    /// A dirty tree is refused at the ref the push sends, its first twenty paths named and the rest
    /// counted, unless the record holds the tree of `HEAD` or the rule is off; a tree no reading
    /// decides runs the checks with the notice, the record not read.
    /// Verifies: API-pre-push-names-uncommitted-paths
    #[test]
    fn a_dirty_tree_is_refused_and_an_undecided_one_runs_the_checks() {
        let all = |_: &HookRule| true;
        let mut state = push(&[("refs/heads/gone", false), ("refs/heads/feature", true)]);
        let paths: Vec<String> = (0..23).map(|n| format!("p{n:02}")).collect();
        state.worktree = Worktree::Dirty(paths);
        let Answer::Refuse(findings) = pre_push(&state, &all).answer else {
            panic!("a dirty tree is refused");
        };
        assert_eq!(findings.len(), 1);
        let finding = &findings[0];
        assert_eq!(
            (finding.rule, finding.reason),
            ("hook/push-checks", "dirty")
        );
        assert_eq!(finding.file, "refs/heads/feature");
        assert!(
            finding.message.contains("p19 and 3 more") && !finding.message.contains("p20"),
            "{}",
            finding.message
        );

        state.recorded = true;
        assert_eq!(pre_push(&state, &all).answer, Answer::Pass);
        state.recorded = false;
        let off = |rule: &HookRule| rule.id != PUSH_CHECKS.id;
        assert_eq!(pre_push(&state, &off).answer, Answer::Pass);

        let mut none = state.clone();
        none.refs.clear();
        assert_eq!(pre_push(&none, &all).answer, Answer::Pass);

        state.worktree = Worktree::Undecided("why".to_owned());
        state.recorded = true;
        let out = pre_push(&state, &all);
        assert_eq!(out.answer, Answer::RunCheck);
        assert!(
            out.notices.iter().any(|notice| notice.ends_with(": why")),
            "{:?}",
            out.notices
        );
    }

    #[test]
    fn the_standard_input_reads_four_fields_and_refuses_any_other_shape() {
        let input =
            format!("refs/heads/a {ONE} refs/heads/a {ZERO}\n(delete) {ZERO} refs/heads/b {ONE}\n");
        let refs = pushed_refs(&input).unwrap();
        assert_eq!(refs[0].local_object.as_deref(), Some(ONE));
        assert_eq!(refs[1].local_object, None);
        assert_eq!(refs[1].remote_ref, "refs/heads/b");
        assert_eq!(pushed_refs("").unwrap(), []);
        for bad in [
            "x",
            "a b c d",
            &format!("a {ONE} refs/heads/a"),
            &format!("a {ONE}  {ZERO}"),
        ] {
            assert!(pushed_refs(bad).is_err(), "{bad:?}");
        }
    }

    // The bash cases: "a push to the remote's main", "a deletion of the remote's main while the
    // checks are red".
    #[test]
    fn a_push_to_main_is_refused_a_deletion_included() {
        for sends in [true, false] {
            let out = pre_push(
                &push(&[("refs/heads/a", true), ("refs/heads/main", sends)]),
                &all,
            );
            let Some(finding) = one(out.answer) else {
                panic!("a push to main passed");
            };
            assert_eq!(finding.rule, "hook/push-to-main");
            assert_eq!(finding.file, "refs/heads/main");
            assert!(finding.message.contains(
                "not a push (NUC-main-only-via-pr §4). Push a branch of its own and open one: gh \
                 pr create --base main"
            ));
        }
        let off = |rule: &HookRule| rule.id != PUSH_TO_MAIN.id;
        assert_eq!(
            pre_push(&push(&[("refs/heads/main", true)]), &off).answer,
            Answer::RunCheck
        );
    }

    // The bash cases: "a deletion of a branch while the checks are red", "a deletion together with
    // a push of a branch is checked".
    #[test]
    fn a_push_that_only_deletes_passes_and_one_that_sends_runs_the_checks() {
        assert_eq!(
            pre_push(&push(&[("refs/heads/a", false)]), &all).answer,
            Answer::Pass
        );
        assert_eq!(
            pre_push(
                &push(&[("refs/heads/a", false), ("refs/heads/b", true)]),
                &all
            )
            .answer,
            Answer::RunCheck
        );
        assert_eq!(pre_push(&push(&[]), &all).answer, Answer::RunCheck);
    }

    // The bash cases: "a reworked branch on a tree that passed before …", "the same tree with an
    // untracked file is checked again", "a new tree is checked again".
    #[test]
    fn a_recorded_clean_tree_skips_the_checks() {
        let mut state = push(&[("refs/heads/a", true)]);
        state.recorded = true;
        let out = pre_push(&state, &none);
        assert_eq!(out.answer, Answer::Pass);
        assert_eq!(
            out.notices,
            ["pre-push: the checks passed on this tree before; not run again."]
        );
        state.tree = None;
        assert_eq!(pre_push(&state, &all).answer, Answer::RunCheck);
        state.checks = false;
        assert_eq!(pre_push(&state, &all).answer, Answer::Pass);
    }

    /// A push of each ref with the commits it sends, read with `origin/main` as the bound.
    fn judged(refs: &[(&str, &[&str])]) -> Push {
        let mut state = push(&refs.iter().map(|(r, _)| (*r, true)).collect::<Vec<_>>());
        state.judged = state
            .refs
            .iter()
            .zip(refs)
            .map(|(pushed, (_, commits))| Judged {
                pushed: pushed.clone(),
                bound: Some("origin/main"),
                commits: commits.iter().map(|c| (*c).to_owned()).collect(),
            })
            .collect();
        state
    }

    #[test]
    fn each_fixup_of_a_ref_bound_for_main_is_a_finding_at_its_ref_before_any_check() {
        let mut state = judged(&[
            (
                "refs/heads/fix/x",
                &["aaa1111 fixup! first", "bbb2222 work"],
            ),
            (
                "refs/heads/docs/y",
                &["ccc3333 squash! second", "ddd4444 amend! third"],
            ),
        ]);
        state.recorded = true;
        let Answer::Refuse(findings) = pre_push(&state, &all).answer else {
            panic!("a fixup bound for main passed");
        };
        let found: Vec<_> = findings
            .iter()
            .map(|f| (f.rule, f.reason, f.file.as_str(), f.line))
            .collect();
        assert_eq!(
            found,
            [
                ("hook/push-fixups", "fixup", "refs/heads/fix/x", None),
                ("hook/push-fixups", "fixup", "refs/heads/docs/y", None),
                ("hook/push-fixups", "fixup", "refs/heads/docs/y", None),
            ]
        );
        assert!(
            findings[0]
                .message
                .starts_with("aaa1111 'fixup! first': a fixup on a branch bound for main"),
            "{}",
            findings[0].message
        );
        assert!(findings[2].message.starts_with("ddd4444 'amend! third': "));
        let off = |rule: &HookRule| rule.id != PUSH_FIXUPS.id;
        assert_eq!(pre_push(&state, &off).answer, Answer::Pass);
        state.recorded = false;
        assert_eq!(pre_push(&state, &off).answer, Answer::RunCheck);
        let clean = judged(&[("refs/heads/fix/x", &["aaa1111 work on fixup! subjects"])]);
        assert_eq!(pre_push(&clean, &all).answer, Answer::RunCheck);
        // A push to main is refused as before, by its own rule.
        let main = judged(&[
            ("refs/heads/main", &[]),
            ("refs/heads/fix/x", &["aaa1111 fixup! first"]),
        ]);
        let Some(finding) = one(pre_push(&main, &all).answer) else {
            panic!("a push to main passed or was refused twice");
        };
        assert_eq!(finding.rule, "hook/push-to-main");
    }

    #[test]
    fn the_hook_decides_the_refs_it_judges_and_names_the_bound_in_its_hint() {
        let fixups = |state: &Push| match pre_push(state, &all).answer {
            Answer::Refuse(findings) => findings.into_iter().map(|f| f.message).collect(),
            _ => Vec::new(),
        };
        let mut state = judged(&[
            ("refs/heads/fix/x", &["a1 fixup! x"]),
            ("refs/heads/ticket/s/01-x", &["b2 fixup! y"]),
        ]);
        let found = fixups(&state);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].ends_with("§4): git rebase -i --autosquash origin/main"));
        state.judged[0].bound = Some("main");
        assert!(fixups(&state)[0].ends_with("§4): git rebase -i --autosquash main"));
        state.judged[0].bound = None;
        assert!(fixups(&state)[0].ends_with("§4): git rebase -i --autosquash --root"));
        let off = |rule: &HookRule| rule.id != PUSH_FIXUPS.id;
        assert_eq!(pre_push(&state, &off).answer, Answer::RunCheck);
        let refs = |list: &[(&str, bool)]| push(list).refs;
        assert!(reads_fixups(&refs(&[("refs/heads/fix/x", true)]), &all));
        assert!(!reads_fixups(&refs(&[("refs/heads/ticket/x", true)]), &all));
        let to_main = refs(&[("refs/heads/fix/x", true), ("refs/heads/main", true)]);
        assert!(!reads_fixups(&to_main, &all));
        let only_fixups = |rule: &HookRule| rule.id == PUSH_FIXUPS.id;
        assert!(reads_fixups(&to_main, &only_fixups));
        assert!(!reads_fixups(&refs(&[("refs/heads/fix/x", true)]), &none));
    }

    #[test]
    fn a_ref_is_bound_for_main_unless_it_deletes_or_is_main_ticket_or_feat() {
        let bound = |remote_ref: &str, sends: bool| {
            bound_for_main(&PushedRef {
                local_object: sends.then(|| ONE.to_owned()),
                remote_ref: remote_ref.to_owned(),
            })
        };
        for remote_ref in [
            "refs/heads/fix/x",
            "refs/heads/docs/x",
            "refs/heads/mainline",
            "refs/heads/feat",
            "refs/heads/ticket",
            "refs/heads/x/feat/y",
        ] {
            assert!(bound(remote_ref, true), "{remote_ref}");
            assert!(!bound(remote_ref, false), "{remote_ref} deleted");
        }
        for remote_ref in [
            "refs/heads/main",
            "refs/heads/ticket/s/01-x",
            "refs/heads/feat/topic",
            "refs/tags/fix",
            "refs/notes/x",
        ] {
            assert!(!bound(remote_ref, true), "{remote_ref}");
        }
    }

    /// The hook's code names no release: `hook/push-fixups` judges every tree alike. The source is
    /// read, since a copy of a release behaves alike.
    /// Verifies: API-hook-fixups-v0-14-2
    #[test]
    fn the_hook_names_no_release() {
        let source = include_str!("hook.rs");
        let (code, _) = source
            .split_once("\n#[cfg(test)]\nmod tests")
            .expect("the unit tests");
        let named: Vec<&str> = code
            .lines()
            .filter(|line| line.contains("Version(") || line.contains("release v0."))
            .collect();
        assert!(named.is_empty(), "{named:?}");
    }

    #[test]
    fn the_ten_rules_that_port_a_bash_hook_are_on_by_default_and_push_fixups_is_not() {
        let ported: Vec<_> = ALL
            .iter()
            .filter(|rule| rule.ports_bash)
            .map(|rule| rule.id)
            .collect();
        assert_eq!(
            ported,
            [
                "hook/commit-on-main",
                "hook/commit-docs",
                "hook/concluded-merge-on-feat",
                "hook/merge-checks",
                "hook/merge-on-main",
                "hook/merge-on-feat",
                "hook/merge-docs",
                "hook/push-to-main",
                "hook/push-checks",
                "hook/main-moves",
            ]
        );
        assert!(find("hook/push-fixups").is_some_and(|rule| !rule.ports_bash));
    }

    #[test]
    fn the_record_keeps_the_last_fifty_and_the_tree_once_last() {
        assert_eq!(record("", "t"), "t\n");
        assert_eq!(record("a\nt\nb\n", "t"), "a\nb\nt\n");
        let many: String = (0..60).map(|n| format!("{n}\n")).collect();
        let out = record(&many, "t");
        assert_eq!(out.lines().count(), 50);
        assert_eq!(out.lines().next(), Some("11"));
        assert!(holds(&out, "t") && !holds(&out, "1") && !holds("tt\n", "t"));
    }

    fn update(new: &str, reference: &str) -> RefUpdate {
        RefUpdate {
            new: (new != ZERO).then(|| new.to_owned()),
            reference: reference.to_owned(),
        }
    }

    const TWO: &str = "2222222222222222222222222222222222222222";

    #[test]
    fn the_updates_read_three_fields_and_refuse_any_other_shape() {
        let input = format!("{ZERO} {ONE} refs/heads/main\n{ONE} {ZERO} refs/heads/x\n");
        let updates = ref_updates(&input).unwrap();
        assert_eq!(
            updates,
            [update(ONE, "refs/heads/main"), update(ZERO, "refs/heads/x")]
        );
        for bad in [
            "x",
            &format!("{ZERO} {ONE}"),
            &format!("{ZERO} {ONE} a b"),
            &format!("{ZERO} nothex refs/heads/main"),
        ] {
            assert!(ref_updates(bad).is_err(), "{bad:?}");
        }
    }

    // The bash cases: "pack-refs writes main where it already is", "a deletion of the local main".
    #[test]
    fn a_write_of_main_where_it_is_and_a_deletion_move_nothing() {
        let updates = [
            update(ONE, "refs/heads/main"),
            update(ZERO, "refs/heads/main"),
            update(TWO, "refs/heads/x"),
        ];
        assert!(moves_of_main(&updates, Some(ONE)).is_empty());
        assert_eq!(moves_of_main(&updates, None), [ONE]);
    }

    // The bash case: "a fetch that moves main with origin/main".
    #[test]
    fn origin_main_is_taken_as_the_transaction_leaves_it() {
        let updates = [update(TWO, "refs/remotes/origin/main")];
        assert_eq!(
            remote_main(&updates, Some(ONE.to_owned())).as_deref(),
            Some(TWO)
        );
        assert_eq!(
            remote_main(
                &[update(ZERO, "refs/remotes/origin/main")],
                Some(ONE.to_owned())
            )
            .as_deref(),
            Some(ONE)
        );
        assert_eq!(remote_main(&[], None), None);
    }

    // The bash cases: "a fast-forward of main to a local branch", "the refusal says how to keep
    // the commits of a main ahead", "main takes up the remote's main".
    #[test]
    fn a_move_to_a_commit_origin_main_lacks_is_refused_with_its_hint() {
        let has = |commit: &str| commit == ONE;
        assert_eq!(
            reference_transaction(&[ONE], Some(ONE), &has, &all),
            Answer::Pass
        );
        let Some(finding) = one(reference_transaction(&[TWO], Some(ONE), &has, &all)) else {
            panic!("a move to a local commit passed");
        };
        assert_eq!(finding.rule, "hook/main-moves");
        assert_eq!(finding.file, "refs/heads/main");
        assert!(
            finding
                .message
                .contains("through a pull request (NUC-main-only-via-pr §4). ")
        );
        assert!(
            finding
                .message
                .ends_with("Take up the remote's main: git merge --ff-only origin/main")
        );
        let Some(ahead) = one(reference_transaction(&[TWO], Some(TWO), &has, &all)) else {
            panic!("a main ahead moved");
        };
        assert!(
            ahead
                .message
                .contains("git switch -c feat/<topic> main, then git branch -f main origin/main")
        );
        assert_eq!(
            reference_transaction(&[TWO], None, &has, &none),
            Answer::Pass
        );
    }

    #[test]
    fn the_explain_text_of_a_refusal_of_main_cites_what_the_refusal_cites() {
        let has = |commit: &str| commit == ONE;
        let refusals = [
            pre_commit(&state(Some("main"), false, true), &all),
            pre_merge_commit(&state(Some("main"), false, true), &all),
            pre_push(&push(&[("refs/heads/main", true)]), &all).answer,
            reference_transaction(&[TWO], Some(ONE), &has, &all),
            pre_push(&judged(&[("refs/heads/fix/x", &["a1 fixup! x"])]), &all).answer,
        ];
        for refusal in refusals {
            let Some(finding) = one(refusal.clone()) else {
                panic!("a change of main passed: {refusal:?}");
            };
            let start = finding.message.find("(NUC-").expect("the refusal cites");
            let end = start + finding.message[start..].find(')').expect("closed");
            let citation = &finding.message[start..=end];
            let rule = find(finding.rule).expect("a hook rule");
            assert!(
                rule.explain.contains(citation),
                "{}: {citation} is not in its explain text",
                rule.id
            );
        }
    }

    #[test]
    fn the_prose_drops_the_rows_as_sed_does() {
        assert_eq!(
            prose(b"Rule: one.\n\n| ADR |\n|---|\nAfter.\n"),
            b"Rule: one.\n\nAfter.\n"
        );
        assert_eq!(prose(b"a\n| row"), b"a\n");
        assert_eq!(prose(b"| row\nb"), b"b");
        assert_eq!(prose(b""), b"");
        assert_eq!(prose(b"\n"), b"\n");
    }

    // The bash cases: "the driver keeps the rows both sides appended", "the driver stops on a line
    // changed right below a row the other side appended".
    #[test]
    fn the_union_stands_only_where_its_prose_is_the_prose_merged() {
        let union = b"Rule.\n| a |\n| b |\nAfter.\n".as_slice();
        assert!(takes_union(Some(b"Rule.\nAfter.\n"), Some(union)));
        assert!(!takes_union(Some(b"Rule.\nAfter two.\n"), Some(union)));
        assert!(!takes_union(None, Some(union)));
        assert!(!takes_union(Some(b"Rule.\nAfter.\n"), None));
    }

    /// Verifies: API-index-driver-folds-rows §1, API-index-driver-folds-rows §2
    #[test]
    fn the_rows_of_one_adr_fold_into_the_row_the_sides_imply() {
        let p = "| [N](N.md) | T | 🟡 proposed |\n";
        let a = "| [N](N.md) | T | 🟢 accepted |\n";
        let fold = |base: &str, ours: &str, theirs: &str, union: &str| {
            fold_rows(
                [base.as_bytes(), ours.as_bytes(), theirs.as_bytes()],
                union.as_bytes(),
            )
            .map(|out| String::from_utf8(out).expect("UTF-8"))
        };
        let two = format!("R.\n{a}| [M](M.md) |\n{p}");
        // Both sides added the row, one side accepted it: the accepted row, where the union has
        // it, in either order of the sides.
        let want = Some(format!("R.\n{a}| [M](M.md) |\n"));
        assert_eq!(fold("", a, p, &two), want);
        assert_eq!(fold("", p, a, &two), want);
        // One side changed the row the other kept.
        assert_eq!(fold(p, a, p, &two), want);
        assert_eq!(fold(p, p, a, &two), want);
        // Different rows of different ADRs: both stay, the union as it is.
        let rows = "| [A](A.md) |\n| [B](B.md) |\n";
        assert_eq!(
            fold("", "| [A](A.md) |\n", "| [B](B.md) |\n", rows).as_deref(),
            Some(rows)
        );
        // A header is no row of an ADR, though each table repeats it.
        let tables = "| ADR |\n|---|\nX\n| ADR |\n|---|\n";
        assert_eq!(fold("", "", "", tables).as_deref(), Some(tables));
        // The union holds the implied row twice: it stays once, where the union holds it first.
        assert_eq!(
            fold("", a, a, &format!("{a}X\n{a}")),
            Some(format!("{a}X\n"))
        );
    }

    /// Verifies: API-index-driver-folds-rows §3
    #[test]
    fn rows_the_sides_imply_no_single_one_of_stay_a_conflict() {
        let p = "| [N](N.md) | T | 🟡 proposed |\n";
        let a = "| [N](N.md) | T | 🟢 accepted |\n";
        let r = "| [N](N.md) | T | 🔴 rejected |\n";
        let fold = |base: &str, ours: &str, theirs: &str| {
            let union = format!("{ours}{theirs}");
            fold_rows(
                [base.as_bytes(), ours.as_bytes(), theirs.as_bytes()],
                union.as_bytes(),
            )
        };
        // Both sides changed the row, each otherwise.
        assert_eq!(fold(p, a, r), None);
        // Both sides added it, neither as proposed, or both as proposed.
        assert_eq!(fold("", a, r), None);
        assert_eq!(fold("", p, "| [N](N.md) | U | 🟡 proposed |\n"), None);
        // A side that holds the row twice implies none.
        assert_eq!(fold("", &format!("{a}{a}"), p), None);
        // A row the sides imply that the union does not hold is no row to keep.
        let union = format!("{p}{r}");
        assert_eq!(
            fold_rows([b"", a.as_bytes(), a.as_bytes()], union.as_bytes()),
            None
        );
    }
}
