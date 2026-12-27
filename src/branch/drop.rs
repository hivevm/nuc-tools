//! `nuc branch drop`: takes up a branch whose pull request into `main` has merged, and drops it, as
//! the template's `scripts/drop-merged-branch.sh` of the tree's release does. It fetches `origin`,
//! refuses unless the branch's head is one `origin/main` has, switches to `main`, takes up
//! `origin/main` by a fast-forward, deletes the branch, and names the deletion of the remote's
//! branch. Its standard output is the same on every release it decides. The core asks
//! and acts through [`Repo`], which the shell answers with git, in the order the script asks
//! (ARCH-branch-cores-act-through-shell).

use super::{Command, ENVIRONMENT, End, FILTER, Outcome, Refusal, SUBMODULE};

/// The label that opens each line the script prints.
const LABEL: &str = "drop-merged-branch";

/// The subcommand.
pub const COMMAND: Command = Command {
    name: "drop",
    script: "scripts/drop-merged-branch.sh",
    label: LABEL,
    reasons: &[
        ENVIRONMENT,
        FILTER,
        SUBMODULE,
        super::TRANSPORT,
        super::GIT,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// What the subcommand asks of the repository and the steps it takes in it, each as the script asks
/// or takes it; the shell answers and acts. A step returns whether git did it.
pub trait Repo {
    /// The branch `git symbolic-ref --short -q HEAD` names, none where `HEAD` is detached.
    fn branch(&mut self) -> Result<Option<String>, Refusal>;
    /// Whether `git rev-parse -q --verify MERGE_HEAD` names a commit: a merge in progress.
    fn merging(&mut self) -> Result<bool, Refusal>;
    /// The path of the first submodule checked out, none where none is.
    fn submodule(&mut self) -> Result<Option<String>, Refusal>;
    /// Why the caller's environment names a filter or a diff driver the git of `nuc` does not see,
    /// which the bash's git would run on the status; none where it names none.
    fn environment(&mut self) -> Result<Option<String>, Refusal>;
    /// The first path under a filter git may run on it. Where `targets` is empty, among the
    /// tracked paths by the attributes of the working tree, for the status that hashes them: a
    /// driver counts that the configuration gives a `clean` or `process` command. Else among the
    /// paths of `HEAD` and of every target, which the steps write or hash, by the attributes of the
    /// last target, which the steps read alone: a driver counts that has a `clean`, `smudge`, or
    /// `process` command. None where no path is.
    fn filtered(&mut self, targets: &[&str]) -> Result<Option<String>, Refusal>;
    /// Whether `git status --porcelain` prints nothing.
    fn clean(&mut self) -> Result<bool, Refusal>;
    /// Whether `git remote get-url origin` names a remote.
    fn has_origin(&mut self) -> Result<bool, Refusal>;
    /// The object `git rev-parse -q --verify <rev>` names, none where it fails.
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal>;
    /// Whether `git merge-base --is-ancestor <ancestor> <rev>` exits 0.
    fn is_ancestor(&mut self, ancestor: &str, rev: &str) -> Result<bool, Refusal>;
    /// The step `git fetch -q --prune origin`. A transport the repository's own configuration
    /// directs, or one nuc does not allow, is a refusal (SEC-git-transport-on-users-route).
    fn fetch(&mut self) -> Result<bool, Refusal>;
    /// Why git cannot have the switch and the fast-forward read their attributes from one commit,
    /// a git before 2.43.0; none where it can (SEC-branch-merges-through-either-driver).
    fn unpinned(&mut self) -> Result<Option<String>, Refusal>;
    /// The step `git switch -q <branch>`, its attributes read from `origin/main` and no filter
    /// driver run (SEC-branch-merges-through-either-driver).
    fn switch(&mut self, branch: &str) -> Result<bool, Refusal>;
    /// The step `git merge -q --ff-only <rev>`, its attributes read from `rev` and no filter driver
    /// run.
    fn fast_forward(&mut self, rev: &str) -> Result<bool, Refusal>;
    /// The step `git branch -q -d <branch>`.
    fn delete(&mut self, branch: &str) -> Result<bool, Refusal>;
}

/// The run, as the script takes it: the lines it prints and how it ends, a refusal of `nuc`'s own
/// before the step it guards among the ends.
pub fn run(repo: &mut impl Repo) -> Outcome {
    let mut lines = Vec::new();
    let end = steps(repo, &mut lines).unwrap_or_else(End::NotDecided);
    Outcome { lines, end }
}

/// The steps of the run, the lines they print pushed onto `lines`.
fn steps(repo: &mut impl Repo, lines: &mut Vec<String>) -> Result<End, Refusal> {
    let refused = |message: &str| Ok(End::Refused(message.to_owned()));
    let Some(branch) = repo.branch()? else {
        return refused("HEAD is detached; switch to the branch whose pull request merged");
    };
    if branch == "main" {
        return refused(
            "the checkout is on main; run this on the branch whose pull request merged",
        );
    }
    if repo.merging()? {
        return refused(
            "a merge is in progress; conclude it with git commit, or abort it, then run this again",
        );
    }
    // The status would ask a submodule's own git, and hash a file under a filter through its
    // driver: both are refused before it, as before any write.
    if let Some(path) = repo.submodule()? {
        return Err(refusal(
            SUBMODULE,
            format!("{path}: a submodule checked out, whose configuration git would run in it"),
        ));
    }
    // The bash's git would read the status through a driver the environment names, which nuc's
    // git does not see (SEC-repository-commands-neutralized-in-submodules).
    if let Some(why) = repo.environment()? {
        return Err(refusal(ENVIRONMENT, why));
    }
    if let Some(path) = repo.filtered(&[])? {
        return Err(filtered(&path));
    }
    if !repo.clean()? {
        return refused(
            "the working tree has changes or untracked files; commit or stash them first",
        );
    }
    if !repo.has_origin()? {
        return refused(
            "the repository has no remote origin, whose main the pull request merged into",
        );
    }
    if !repo.fetch()? {
        return refused("git fetch origin failed");
    }
    if repo.commit("origin/main^{commit}")?.is_none() {
        return refused("origin has no main");
    }

    // 1. The branch, merged.
    if !repo.is_ancestor("HEAD", "origin/main")? {
        return Ok(End::Refused(format!(
            "origin/main does not contain {branch}; its pull request has not merged, or the branch \
             gained commits after it"
        )));
    }

    // 2. The remote's main, taken up.
    let has_main = repo.commit("refs/heads/main")?.is_some();
    if has_main && !repo.is_ancestor("main", "origin/main")? {
        return refused(
            "the local main has commits origin/main lacks; it only takes up the remote's \
             (NUC-main-only-via-pr §4)",
        );
    }
    // The switch and the fast-forward write the paths that differ from HEAD to the local main and
    // on to origin/main, and hash any of HEAD, all by the attributes of origin/main: one under an
    // active filter is refused before the first of them.
    let targets: &[&str] = if has_main {
        &["main", "origin/main"]
    } else {
        &["origin/main"]
    };
    if let Some(why) = repo.unpinned()? {
        return Err(refusal(FILTER, why));
    }
    if let Some(path) = repo.filtered(targets)? {
        return Err(filtered(&path));
    }
    if !repo.switch("main")? {
        return refused("git switch main failed");
    }
    if !repo.fast_forward("origin/main")? {
        return refused("git merge --ff-only origin/main failed");
    }
    lines.push(format!("{LABEL}: main took up origin/main."));

    // 3. The branch, dropped.
    if !repo.delete(&branch)? {
        return Ok(End::Refused(format!("git branch -d {branch} failed")));
    }
    lines.push(format!("{LABEL}: deleted the local {branch}."));

    let last = match repo.commit(&format!("refs/remotes/origin/{branch}"))? {
        Some(remote) if repo.is_ancestor(&remote, "origin/main")? => {
            format!("done. Next, on instruction: git push origin --delete {branch}.")
        }
        Some(_) => format!("done. origin/{branch} has commits origin/main lacks; it stays."),
        None => format!("done. origin has no {branch} left."),
    };
    lines.push(format!("{LABEL}: {last}"));
    Ok(End::Done)
}

/// A refusal of the subcommand for the reason.
fn refusal(reason: &'static str, message: String) -> Refusal {
    Refusal {
        command: COMMAND.name,
        reason,
        message,
    }
}

/// The refusal of a path under an active filter, which git would write through its driver.
fn filtered(path: &str) -> Refusal {
    refusal(
        FILTER,
        format!(
            "{path}: its attributes name an active filter, whose driver git would run to write it"
        ),
    )
}

#[cfg(test)]
mod tests;
