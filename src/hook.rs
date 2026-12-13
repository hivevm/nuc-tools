//! The decisions of `nuc hook`: what each git hook of the template decides from the git state, as
//! the bash hook of the release does (API-hook-contract-keyed-shims). The shell reads the state;
//! these functions decide on it, and the reference shim runs the project's check where they say it
//! runs. Each decides as the release the tree carries, none as the newest
//! (API-version-coupling-hook-defaults).

use crate::config::Version;
use crate::finding::Finding;

/// The release from which `pre-commit` has `scripts/check-docs.sh` run on a commit that concludes
/// no merge, `pre-push` gives no notice on draft ADRs, and the refusals cite the `NUC-` ADRs.
pub const DOCS_BEFORE_COMMIT: Version = Version(0, 9, 0);

/// The release from which a `feat/` branch carries no merge commit: `pre-merge-commit` refuses a
/// merge on one, and `pre-commit` the conclusion of one.
pub const FEAT_FAST_FORWARD: Version = Version(0, 11, 0);

/// The release from which the guide `pre-push` names in its notice on drafts is `CONTRIBUTING.md`,
/// the README before.
const CONTRIBUTING_GUIDE: Version = Version(0, 7, 0);

/// Whether a tree that carries `release`, none for the newest, decides as `since` or later.
fn at_least(release: Option<Version>, since: Version) -> bool {
    release.is_none_or(|release| release >= since)
}

/// The citation of the rule that changes reach main through a pull request, as the release words
/// it: the section of `AGENTS.md` before v0.9.0, the clauses of NUC-main-only-via-pr from then.
fn main_only(release: Option<Version>, clauses: &str) -> String {
    if at_least(release, DOCS_BEFORE_COMMIT) {
        format!("NUC-main-only-via-pr {clauses}")
    } else {
        "AGENTS.md, section 6".to_owned()
    }
}

/// A hook rule: its ID and the reason `nuc explain` gives. A hook rule decides in `nuc hook`
/// alone; `nuc check` knows its ID, so that one `nuc.toml` lists both, and runs it never.
pub struct HookRule {
    pub id: &'static str,
    /// The reasons of the findings it refuses with, as a rule's (API-command-line-with-sense).
    pub reasons: &'static [&'static str],
    pub explain: &'static str,
}

/// The refusal of a commit on `main`.
pub const COMMIT_ON_MAIN: HookRule = HookRule {
    id: "hook/commit-on-main",
    reasons: &["main"],
    explain: "a commit lands on a branch, never on main, and changes reach main through a pull \
              request (AGENTS.md, section 6); the pre-commit hook refuses a commit while the \
              checkout is on main",
};

/// The full check, with `--changed`, on the commit that concludes a conflicted merge.
pub const MERGE_CHECKS: HookRule = HookRule {
    id: "hook/merge-checks",
    reasons: &[],
    explain: "the resolution of a conflicted merge is the one part of a merge written by hand, so \
              the pre-commit hook has scripts/check-all.sh --changed run on the commit that \
              concludes it, and refuses it while the checks are red",
};

/// The refusal of a merge on `main`.
pub const MERGE_ON_MAIN: HookRule = HookRule {
    id: "hook/merge-on-main",
    reasons: &["main"],
    explain: "changes reach main through a pull request, and the local main only takes up the \
              remote's by a fast-forward (AGENTS.md, section 6); the pre-merge-commit hook \
              refuses a merge while the checkout is on main",
};

/// The documentation check on a commit that concludes no merge, from template release v0.9.0.
pub const COMMIT_DOCS: HookRule = HookRule {
    id: "hook/commit-docs",
    reasons: &[],
    explain: "the checks pass before a commit, so the pre-commit hook has scripts/check-docs.sh \
              run on every commit off main that concludes no merge, and refuses it while the \
              documentation check is red; it reads the working tree. From template release \
              v0.9.0 on.",
};

/// The refusal of the commit that concludes a merge on a `feat/` branch, from v0.11.0.
pub const CONCLUDED_MERGE_ON_FEAT: HookRule = HookRule {
    id: "hook/concluded-merge-on-feat",
    reasons: &["feat"],
    explain: "a feat/ branch carries no merge commit: a branch reaches it rebased onto it and by a \
              fast-forward (NUC-main-only-via-pr §5), so the pre-commit hook refuses the commit \
              that concludes a merge that stopped on one. From template release v0.11.0 on.",
};

/// The refusal of a merge on a `feat/` branch, from v0.11.0.
pub const MERGE_ON_FEAT: HookRule = HookRule {
    id: "hook/merge-on-feat",
    reasons: &["feat"],
    explain: "a feat/ branch carries no merge commit: a branch reaches it rebased onto it and by a \
              fast-forward (NUC-main-only-via-pr §5), so the pre-merge-commit hook refuses a \
              merge while the checkout is on one. From template release v0.11.0 on.",
};

/// The documentation check on the tree of a merge into any other branch.
pub const MERGE_DOCS: HookRule = HookRule {
    id: "hook/merge-docs",
    reasons: &[],
    explain: "two branches green on their own collide at a merge mostly in the record, which \
              scripts/check-docs.sh decides in about a second, so the pre-merge-commit hook has \
              it run on the merged tree and refuses the merge while it is red",
};

/// The refusal of a push to the remote's `main`, its deletion included.
pub const PUSH_TO_MAIN: HookRule = HookRule {
    id: "hook/push-to-main",
    reasons: &["main"],
    explain: "changes reach main through a pull request, not a push (AGENTS.md, section 6); the \
              pre-push hook refuses any push to the remote's main, its deletion included",
};

/// The full check, with `--changed`, before a push.
pub const PUSH_CHECKS: HookRule = HookRule {
    id: "hook/push-checks",
    reasons: &[],
    explain: "the checks pass before anything is pushed (NUC-checks-are-bash §6), so the pre-push \
              hook has scripts/check-all.sh --changed run before a push that sends a ref, unless \
              they passed before on the clean tree it pushes, and refuses the push while they \
              are red",
};

/// The refusal of a move of the local `main` to a commit `origin/main` lacks.
pub const MAIN_MOVES: HookRule = HookRule {
    id: "hook/main-moves",
    reasons: &["main"],
    explain: "changes reach main through a pull request, and the local main only takes up the \
              remote's (AGENTS.md, section 6); the reference-transaction hook refuses any update \
              of main to a commit origin/main lacks, as a fast-forward to a local branch, a \
              cherry-pick, a reset, or git branch -f would make it",
};

/// Every hook rule this `nuc` knows, all of them on where the repository has no `nuc.toml`
/// (API-version-coupling-hook-defaults).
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
];

/// How many green trees the record keeps, the last first out.
pub const RECORD_LIMIT: usize = 50;

/// The hook rule with the ID, if this `nuc` knows it.
pub fn find(id: &str) -> Option<&'static HookRule> {
    ALL.iter().find(|rule| rule.id == id)
}

/// What a hook answers the shim: pass, refuse with a finding, pass so far and the check of the
/// hook runs now, or pass so far and the documentation check runs now, exit 0, 1, 3, and 4
/// (API-hook-contract-keyed-shims).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Pass,
    Refuse(Finding),
    RunCheck,
    RunDocs,
}

/// The git state `pre-commit` and `pre-merge-commit` decide on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Commit {
    /// The branch the checkout is on, none on a detached `HEAD`.
    pub branch: Option<String>,
    /// Whether `MERGE_HEAD` names a commit: the commit concludes a merge that stopped. Read by
    /// `pre-commit` alone, since every merge `pre-merge-commit` sees has one.
    pub merging: bool,
    /// Whether the repository has a work tree with the hook's check script as a file in it:
    /// `scripts/check-all.sh` for `pre-commit`, `scripts/check-docs.sh` for `pre-merge-commit`.
    pub check_script: bool,
    /// Whether it has `scripts/check-docs.sh` as a file in it, which `pre-commit` has run on a
    /// commit that concludes no merge.
    pub docs_script: bool,
    /// The release the tree carries, none for the newest.
    pub release: Option<Version>,
}

/// The refusal of a merge, or of its conclusion, on the `feat/` branch the checkout is on.
fn on_feat(rule: &HookRule, branch: &str) -> Answer {
    Answer::Refuse(Finding {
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

/// `pre-merge-commit`: refuse a merge on `main`, and from v0.11.0 on a `feat/` branch; on any
/// other branch, the merge only after the documentation check, where there is one to run.
pub fn pre_merge_commit(state: &Commit, on: &dyn Fn(&HookRule) -> bool) -> Answer {
    let branch = state.branch.as_deref();
    if branch == Some("main") && on(&MERGE_ON_MAIN) {
        let into = if at_least(state.release, FEAT_FAST_FORWARD) {
            "rebase the branch onto a feat/ branch"
        } else {
            "merge into a feat/ branch"
        };
        return Answer::Refuse(Finding {
            rule: MERGE_ON_MAIN.id,
            reason: "main",
            file: "refs/heads/main".to_owned(),
            line: None,
            message: format!(
                "the checkout is on 'main', and changes reach main through a pull request ({}). \
                 git merge --abort, then {into}, or take up the remote's main: git merge \
                 --ff-only origin/main",
                main_only(state.release, "§1, §4")
            ),
        });
    }
    if let Some(feat) = branch.filter(|branch| branch.starts_with("feat/"))
        && at_least(state.release, FEAT_FAST_FORWARD)
        && on(&MERGE_ON_FEAT)
    {
        return on_feat(&MERGE_ON_FEAT, feat);
    }
    if state.check_script && on(&MERGE_DOCS) {
        return Answer::RunCheck;
    }
    Answer::Pass
}

/// `pre-commit`: refuse a commit on `main`; from v0.11.0, refuse the commit that concludes a merge
/// on a `feat/` branch; on any other branch, the commit that concludes a conflicted merge only
/// after the full check, and from v0.9.0 every other commit only after the documentation check,
/// where there is one to run. `on` says which hook rules are turned on.
pub fn pre_commit(state: &Commit, on: &dyn Fn(&HookRule) -> bool) -> Answer {
    let branch = state.branch.as_deref();
    if branch == Some("main") && on(&COMMIT_ON_MAIN) {
        return Answer::Refuse(Finding {
            rule: COMMIT_ON_MAIN.id,
            reason: "main",
            file: "refs/heads/main".to_owned(),
            line: None,
            message: format!(
                "the checkout is on 'main', and changes reach main through a pull request ({}). \
                 Create a branch first: git switch -c <name>",
                main_only(state.release, "§1, §4")
            ),
        });
    }
    if state.merging {
        if let Some(feat) = branch.filter(|branch| branch.starts_with("feat/"))
            && at_least(state.release, FEAT_FAST_FORWARD)
            && on(&CONCLUDED_MERGE_ON_FEAT)
        {
            return on_feat(&CONCLUDED_MERGE_ON_FEAT, feat);
        }
        if state.check_script && on(&MERGE_CHECKS) {
            return Answer::RunCheck;
        }
        return Answer::Pass;
    }
    if at_least(state.release, DOCS_BEFORE_COMMIT) && state.docs_script && on(&COMMIT_DOCS) {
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
    /// Each ref the push sends, with the count of the draft ADRs its object carries, none for a
    /// deletion.
    pub refs: Vec<(String, Option<usize>)>,
    /// The release the tree carries, none for the newest: the draft notice is given before
    /// v0.9.0 alone, and names `CONTRIBUTING.md` from v0.7.0 on, the README before. The shell
    /// reads it only where a ref goes to main or carries draft ADRs, and leaves it none
    /// elsewhere, so a decision on any other push reads no release from it.
    pub release: Option<Version>,
    /// The tree of `HEAD` where the working tree is clean, none otherwise or without a work tree.
    pub tree: Option<String>,
    /// Whether the record of green trees holds that tree.
    pub recorded: bool,
    /// Whether the repository has a work tree with `scripts/check-all.sh` as a file in it.
    pub check_script: bool,
}

/// What `pre-push` answers, and the notices it writes before, which decide nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushAnswer {
    pub notices: Vec<String>,
    pub answer: Answer,
}

/// `pre-push`: refuse a push to the remote's `main`; pass one that only deletes; before v0.9.0,
/// tell each ref that carries draft ADRs where they take their numbers; pass a clean tree the
/// checks passed on before; otherwise the full check, where there is one to run.
pub fn pre_push(state: &Push, on: &dyn Fn(&HookRule) -> bool) -> PushAnswer {
    let mut notices = Vec::new();
    let guide = if at_least(state.release, CONTRIBUTING_GUIDE) {
        "CONTRIBUTING.md"
    } else {
        "README"
    };
    let drafts_noticed = !at_least(state.release, DOCS_BEFORE_COMMIT);
    for (remote_ref, drafts) in &state.refs {
        if remote_ref == "refs/heads/main" && on(&PUSH_TO_MAIN) {
            let answer = Answer::Refuse(Finding {
                rule: PUSH_TO_MAIN.id,
                reason: "main",
                file: "refs/heads/main".to_owned(),
                line: None,
                message: format!(
                    "changes reach main through a pull request, not a push ({}). Push a branch \
                     of its own and open one: gh pr create --base main",
                    main_only(state.release, "§4")
                ),
            });
            return PushAnswer { notices, answer };
        }
        if let Some(drafts @ 1..) = drafts
            && drafts_noticed
        {
            let branch = remote_ref.strip_prefix("refs/heads/").unwrap_or(remote_ref);
            notices.push(format!(
                "pre-push: {branch} carries {drafts} draft ADR(s); they take their numbers on the \
                 branch of the pull request into main, by scripts/ready-for-main.sh ({guide}, \
                 Integration branches, step 7)."
            ));
        }
    }
    let answer = if !state.refs.is_empty() && state.refs.iter().all(|(_, d)| d.is_none()) {
        Answer::Pass
    } else if state.tree.is_some() && state.recorded {
        notices.push("pre-push: the checks passed on this tree before; not run again.".to_owned());
        Answer::Pass
    } else if state.check_script && on(&PUSH_CHECKS) {
        Answer::RunCheck
    } else {
        Answer::Pass
    };
    PushAnswer { notices, answer }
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
/// for a `main` already ahead where `has(current)` says it is not, and the citation of the release
/// `release()` reads, asked only for a refusal.
pub fn reference_transaction(
    moves: &[&str],
    current: Option<&str>,
    has: &dyn Fn(&str) -> bool,
    on: &dyn Fn(&HookRule) -> bool,
    release: &dyn Fn() -> Option<Version>,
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
    Answer::Refuse(Finding {
        rule: MAIN_MOVES.id,
        reason: "main",
        file: "refs/heads/main".to_owned(),
        line: None,
        message: format!(
            "main moves only to what origin/main has, and changes reach it through a pull request \
             ({}). {hint}",
            main_only(release(), "§4")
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The state of a commit on a tree of v0.8.1, whose hooks run no documentation check on a
    /// commit and refuse no merge on a feat/ branch.
    fn state(branch: Option<&str>, merging: bool, check_script: bool) -> Commit {
        Commit {
            branch: branch.map(str::to_owned),
            merging,
            check_script,
            docs_script: true,
            release: Some(Version(0, 8, 1)),
        }
    }

    fn on(release: Option<Version>, branch: Option<&str>, merging: bool) -> Commit {
        Commit {
            release,
            ..state(branch, merging, true)
        }
    }

    const V9: Option<Version> = Some(Version(0, 9, 0));
    const V10: Option<Version> = Some(Version(0, 10, 0));
    const V11: Option<Version> = Some(Version(0, 11, 0));

    fn all(_: &HookRule) -> bool {
        true
    }

    fn none(_: &HookRule) -> bool {
        false
    }

    // The bash case: "a commit on main".
    #[test]
    fn a_commit_on_main_is_refused_at_its_ref() {
        let Answer::Refuse(finding) = pre_commit(&state(Some("main"), false, true), &all) else {
            panic!("a commit on main passed");
        };
        assert_eq!(finding.rule, "hook/commit-on-main");
        assert_eq!(finding.file, "refs/heads/main");
        assert!(finding.message.contains("git switch -c <name>"));
    }

    // The bash cases: "a commit on a branch", "a commit on a detached HEAD is not on main".
    #[test]
    fn a_commit_on_a_branch_or_a_detached_head_passes() {
        assert_eq!(
            pre_commit(&state(Some("feature"), false, true), &all),
            Answer::Pass
        );
        assert_eq!(pre_commit(&state(None, false, true), &all), Answer::Pass);
    }

    // The bash cases: "concluding a conflicted merge …" on a branch and on main.
    #[test]
    fn a_concluded_merge_runs_the_check_on_a_branch_and_is_refused_on_main() {
        assert_eq!(
            pre_commit(&state(Some("feat/x"), true, true), &all),
            Answer::RunCheck
        );
        assert_eq!(pre_commit(&state(None, true, true), &all), Answer::RunCheck);
        assert!(matches!(
            pre_commit(&state(Some("main"), true, true), &all),
            Answer::Refuse(_)
        ));
    }

    #[test]
    fn without_a_check_script_a_concluded_merge_passes() {
        assert_eq!(
            pre_commit(&state(Some("feat/x"), true, false), &all),
            Answer::Pass
        );
    }

    // The bash cases: "a merge on main, though the checks are green", "a merge into a branch while
    // the documentation check is red".
    #[test]
    fn a_merge_on_main_is_refused_and_one_elsewhere_runs_the_documentation_check() {
        let Answer::Refuse(finding) = pre_merge_commit(&state(Some("main"), false, true), &all)
        else {
            panic!("a merge on main passed");
        };
        assert_eq!(finding.rule, "hook/merge-on-main");
        assert_eq!(finding.file, "refs/heads/main");
        assert_eq!(
            pre_merge_commit(&state(Some("feat/x"), false, true), &all),
            Answer::RunCheck
        );
        assert_eq!(
            pre_merge_commit(&state(None, false, true), &all),
            Answer::RunCheck
        );
        assert_eq!(
            pre_merge_commit(&state(Some("feat/x"), false, false), &all),
            Answer::Pass
        );
        assert_eq!(
            pre_merge_commit(&state(Some("main"), false, true), &none),
            Answer::Pass
        );
    }

    // The bash of v0.9.0: a commit off main that concludes no merge runs the documentation check.
    #[test]
    fn from_v0_9_0_a_commit_that_concludes_no_merge_runs_the_documentation_check() {
        for release in [V9, V10, V11, None] {
            assert_eq!(
                pre_commit(&on(release, Some("x"), false), &all),
                Answer::RunDocs
            );
            assert_eq!(pre_commit(&on(release, None, false), &all), Answer::RunDocs);
            assert_eq!(
                pre_commit(&on(release, Some("x"), true), &all),
                Answer::RunCheck
            );
        }
        assert_eq!(
            pre_commit(&state(Some("x"), false, true), &all),
            Answer::Pass
        );
        let without = Commit {
            docs_script: false,
            ..on(V9, Some("x"), false)
        };
        assert_eq!(pre_commit(&without, &all), Answer::Pass);
        let only_main = |rule: &HookRule| rule.id == COMMIT_ON_MAIN.id;
        assert_eq!(
            pre_commit(&on(V9, Some("x"), false), &only_main),
            Answer::Pass
        );
    }

    // The bash of v0.11.0: a feat/ branch carries no merge commit.
    #[test]
    fn from_v0_11_0_a_merge_on_a_feat_branch_and_its_conclusion_are_refused() {
        for release in [V11, None] {
            let Answer::Refuse(merge) = pre_merge_commit(&on(release, Some("feat/x"), false), &all)
            else {
                panic!("a merge on feat/x passed");
            };
            assert_eq!((merge.rule, merge.reason), ("hook/merge-on-feat", "feat"));
            assert_eq!(merge.file, "refs/heads/feat/x");
            assert!(
                merge
                    .message
                    .contains("git rebase feat/x <branch>, then git switch feat/x")
            );
            let Answer::Refuse(concluded) = pre_commit(&on(release, Some("feat/x"), true), &all)
            else {
                panic!("the conclusion of a merge on feat/x passed");
            };
            assert_eq!(concluded.rule, "hook/concluded-merge-on-feat");
            assert_eq!(concluded.file, "refs/heads/feat/x");
        }
        assert_eq!(
            pre_merge_commit(&on(V10, Some("feat/x"), false), &all),
            Answer::RunCheck
        );
        assert_eq!(
            pre_commit(&on(V10, Some("feat/x"), true), &all),
            Answer::RunCheck
        );
        assert_eq!(
            pre_merge_commit(&on(V11, Some("feature"), false), &all),
            Answer::RunCheck
        );
        let off =
            |rule: &HookRule| rule.id != MERGE_ON_FEAT.id && rule.id != CONCLUDED_MERGE_ON_FEAT.id;
        assert_eq!(
            pre_merge_commit(&on(V11, Some("feat/x"), false), &off),
            Answer::RunCheck
        );
        assert_eq!(
            pre_commit(&on(V11, Some("feat/x"), true), &off),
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

    fn push(refs: &[(&str, Option<usize>)]) -> Push {
        Push {
            refs: refs.iter().map(|(r, d)| ((*r).to_owned(), *d)).collect(),
            release: Some(Version(0, 8, 1)),
            tree: Some("t".to_owned()),
            recorded: false,
            check_script: true,
        }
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
        for drafts in [Some(0), None] {
            let out = pre_push(&push(&[("refs/heads/main", drafts)]), &all);
            let Answer::Refuse(finding) = out.answer else {
                panic!("a push to main passed");
            };
            assert_eq!(finding.rule, "hook/push-to-main");
            assert_eq!(finding.file, "refs/heads/main");
        }
    }

    // The bash cases: "a deletion of a branch while the checks are red", "a deletion together with
    // a push of a branch is checked".
    #[test]
    fn a_push_that_only_deletes_passes_and_one_that_sends_runs_the_checks() {
        assert_eq!(
            pre_push(&push(&[("refs/heads/a", None)]), &all).answer,
            Answer::Pass
        );
        assert_eq!(
            pre_push(
                &push(&[("refs/heads/a", None), ("refs/heads/b", Some(0))]),
                &all
            )
            .answer,
            Answer::RunCheck
        );
        assert_eq!(pre_push(&push(&[]), &all).answer, Answer::RunCheck);
    }

    #[test]
    fn the_draft_notice_counts_per_ref_in_the_wording_of_the_release() {
        let mut state = push(&[
            ("refs/heads/feature", Some(2)),
            ("refs/heads/main", Some(1)),
        ]);
        let out = pre_push(&state, &all);
        assert_eq!(
            out.notices.len(),
            1,
            "a notice after the refusal: {:?}",
            out.notices
        );
        assert!(out.notices[0].starts_with("pre-push: feature carries 2 draft ADR(s);"));
        assert!(out.notices[0].ends_with("(CONTRIBUTING.md, Integration branches, step 7)."));
        state.release = Some(Version(0, 6, 1));
        state.refs.pop();
        let out = pre_push(&state, &all);
        assert!(out.notices[0].ends_with("(README, Integration branches, step 7)."));
    }

    // The bash of v0.9.0 dropped the notice on drafts.
    #[test]
    fn from_v0_9_0_a_push_gives_no_notice_on_drafts() {
        for release in [V9, V11, None] {
            let mut state = push(&[("refs/heads/feature", Some(2))]);
            state.release = release;
            let out = pre_push(&state, &all);
            assert!(out.notices.is_empty(), "{release:?}: {:?}", out.notices);
            assert_eq!(out.answer, Answer::RunCheck);
        }
    }

    #[test]
    fn a_refusal_cites_the_rule_as_the_release_words_it() {
        let cite = |answer: Answer| match answer {
            Answer::Refuse(finding) => finding.message,
            other => panic!("not refused: {other:?}"),
        };
        assert!(
            cite(pre_commit(&state(Some("main"), false, true), &all))
                .contains("(AGENTS.md, section 6)")
        );
        assert!(
            cite(pre_commit(&on(V9, Some("main"), false), &all))
                .contains("(NUC-main-only-via-pr §1, §4)")
        );
        let mut to_main = push(&[("refs/heads/main", Some(0))]);
        assert!(cite(pre_push(&to_main, &all).answer).contains("(AGENTS.md, section 6)"));
        to_main.release = None;
        assert!(cite(pre_push(&to_main, &all).answer).contains("(NUC-main-only-via-pr §4)"));
        let merge = |release| cite(pre_merge_commit(&on(release, Some("main"), false), &all));
        assert!(merge(V10).contains(
            "(NUC-main-only-via-pr §1, §4). git merge --abort, then merge into a feat/ branch,"
        ));
        assert!(
            merge(V11).contains("git merge --abort, then rebase the branch onto a feat/ branch,")
        );
        let has = |commit: &str| commit == ONE;
        let moved = |release| {
            cite(reference_transaction(
                &[TWO],
                Some(ONE),
                &has,
                &all,
                &|| release,
            ))
        };
        assert!(moved(Some(Version(0, 8, 1))).contains("(AGENTS.md, section 6)"));
        assert!(moved(V9).contains("(NUC-main-only-via-pr §4)"));
    }

    // The bash cases: "a reworked branch on a tree that passed before …", "the same tree with an
    // untracked file is checked again", "a new tree is checked again".
    #[test]
    fn a_recorded_clean_tree_skips_the_checks() {
        let mut state = push(&[("refs/heads/a", Some(0))]);
        state.recorded = true;
        let out = pre_push(&state, &none);
        assert_eq!(out.answer, Answer::Pass);
        assert_eq!(
            out.notices,
            ["pre-push: the checks passed on this tree before; not run again."]
        );
        state.tree = None;
        assert_eq!(pre_push(&state, &all).answer, Answer::RunCheck);
        state.check_script = false;
        assert_eq!(pre_push(&state, &all).answer, Answer::Pass);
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
        let newest = || None;
        assert_eq!(
            reference_transaction(&[ONE], Some(ONE), &has, &all, &newest),
            Answer::Pass
        );
        let Answer::Refuse(finding) = reference_transaction(&[TWO], Some(ONE), &has, &all, &newest)
        else {
            panic!("a move to a local commit passed");
        };
        assert_eq!(finding.rule, "hook/main-moves");
        assert_eq!(finding.file, "refs/heads/main");
        assert!(
            finding
                .message
                .ends_with("Take up the remote's main: git merge --ff-only origin/main")
        );
        let Answer::Refuse(ahead) = reference_transaction(&[TWO], Some(TWO), &has, &all, &newest)
        else {
            panic!("a main ahead moved");
        };
        assert!(
            ahead
                .message
                .contains("git switch -c feat/<topic> main, then git branch -f main origin/main")
        );
        assert_eq!(
            reference_transaction(&[TWO], None, &has, &none, &newest),
            Answer::Pass
        );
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
}
