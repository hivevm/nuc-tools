//! `nuc branch claim <ticket> [<remote>]`: claims a ticket under `docs/plan/` by its branch,
//! `ticket/<spec>/<NN>-<slug>`, as the work-tickets skill's `claim.sh` of the tree's release does
//! (NUC-large-work-is-planned §4). Without a remote, the claim is the local branch, created at
//! `main`. With a remote, it claims there first: it pushes an empty commit on top of the remote's
//! `main`, with a nonce, under a lease that lets the push through only while the branch does not
//! exist there, and creates the local branch at that commit. It prints the branch, and ends with
//! exit 3 where another session was first, where the script exits 2
//! (API-command-line-explains-clauses §8). Its output is the same on every release it decides.
//! The core asks and acts through [`Repo`], which the shell answers with git, in
//! the order the script asks (ARCH-branch-cores-act-through-shell).

use super::{Command, End, IDENTITY, Outcome, Refusal, SIGN};

/// The label that opens each line the script prints on its standard error.
const LABEL: &str = "claim";

/// The subcommand.
pub const COMMAND: Command = Command {
    name: "claim",
    script: ".agents/skills/work-tickets/claim.sh",
    label: LABEL,
    reasons: &[
        IDENTITY,
        SIGN,
        super::TRANSPORT,
        super::GIT,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// What the subcommand asks of the repository and the steps it takes in it, each as the script asks
/// or takes it; the shell answers and acts. A step returns whether git did it.
pub trait Repo {
    /// Whether `git show-ref --verify --quiet refs/heads/<branch>` finds the branch.
    fn has_branch(&mut self, branch: &str) -> Result<bool, Refusal>;
    /// The object `git rev-parse -q --verify <rev>` names, none where it fails.
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal>;
    /// The step `git fetch -q <remote> main`. A transport the repository's own configuration
    /// directs, or one nuc does not allow, is a refusal (SEC-git-transport-on-users-route).
    fn fetch_main(&mut self, remote: &str) -> Result<bool, Refusal>;
    /// Whether `git cat-file -e <commit>:<path>` finds the path in the commit.
    fn holds(&mut self, commit: &str, path: &str) -> Result<bool, Refusal>;
    /// Whether git knows the committer of the commit the claim writes, `git var
    /// GIT_COMMITTER_IDENT`, under the environment `nuc` passes.
    fn identified(&mut self) -> Result<bool, Refusal>;
    /// The first key of the repository's own configuration that names the program that signs,
    /// where `push.gpgSign` asks git to sign the claim's push; none where none does, or where
    /// nothing is signed.
    fn signer(&mut self) -> Result<Option<String>, Refusal>;
    /// A nonce of sixteen hexadecimal digits, which keeps two claims made in the same second
    /// apart.
    fn nonce(&mut self) -> String;
    /// The commit `git commit-tree <base>^{tree} -p <base> -m <subject> -m <trailer>` writes,
    /// none where it fails.
    fn claim_commit(
        &mut self,
        base: &str,
        subject: &str,
        trailer: &str,
    ) -> Result<Option<String>, Refusal>;
    /// The step `git push --quiet --no-verify --force-with-lease=refs/heads/<branch>: <remote>
    /// <commit>:refs/heads/<branch>`, through the transport the fetch takes, with no tag and no
    /// submodule pushed beside the branch; refused where the push would go to a URL the fetch's
    /// check did not resolve.
    fn push_claim(&mut self, remote: &str, commit: &str, branch: &str) -> Result<bool, Refusal>;
    /// Whether the remote has the branch, as the script's `git ls-remote --exit-code --heads`
    /// asks: whether `git fetch -q --refmap= <remote> refs/heads/<branch>` finds it, its output
    /// discarded, since only a fetch and a push reach a remote (SEC-git-transport-on-users-route).
    fn remote_has(&mut self, remote: &str, branch: &str) -> Result<bool, Refusal>;
    /// The step `git branch <branch> <commit>`.
    fn create(&mut self, branch: &str, commit: &str) -> Result<bool, Refusal>;
}

/// The run, as the script takes it, on the ticket's path from the repository's root and the remote
/// where one is named: the lines it prints and how it ends, a refusal of `nuc`'s own before the
/// step it guards among the ends.
pub fn run(repo: &mut impl Repo, ticket: &str, remote: Option<&str>) -> Outcome {
    let mut lines = Vec::new();
    let end = steps(repo, ticket, remote, &mut lines).unwrap_or_else(End::NotDecided);
    Outcome { lines, end }
}

/// How the claim ends in a directory that is in no git working tree: the script asks git for the
/// working tree before it reads its arguments, and stops there with exit 1 and a line of its own.
pub fn outside() -> Outcome {
    Outcome {
        lines: Vec::new(),
        end: End::Stopped("not inside a git repository".to_owned()),
    }
}

/// Whether `path` is a ticket, `docs/plan/<spec>/<NN>-<slug>.md`, its names made of letters,
/// digits, `.`, `_`, and `-`, as the script's pattern reads it.
pub fn is_ticket(path: &str) -> bool {
    let named = |name: &str| {
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    };
    let Some(rest) = path.strip_prefix("docs/plan/") else {
        return false;
    };
    let Some((spec, file)) = rest.split_once('/') else {
        return false;
    };
    let Some(stem) = file.strip_suffix(".md") else {
        return false;
    };
    let bytes = stem.as_bytes();
    named(spec)
        && bytes.len() > 3
        && bytes[0].is_ascii_digit()
        && bytes[1].is_ascii_digit()
        && bytes[2] == b'-'
        && named(&stem[3..])
}

/// The branch that claims a ticket, `ticket/<spec>/<NN>-<slug>`.
pub fn ticket_branch(ticket: &str) -> String {
    let rest = ticket.strip_prefix("docs/plan/").unwrap_or(ticket);
    let rest = rest.strip_suffix(".md").unwrap_or(rest);
    format!("ticket/{rest}")
}

/// The steps of the run, the lines they print pushed onto `lines`.
fn steps(
    repo: &mut impl Repo,
    ticket: &str,
    remote: Option<&str>,
    lines: &mut Vec<String>,
) -> Result<End, Refusal> {
    let refused = |message: String| Ok(End::Refused(message));
    if !is_ticket(ticket) {
        return refused(format!(
            "'{ticket}' is no ticket path, docs/plan/<spec>/<NN>-<slug>.md"
        ));
    }
    let branch = ticket_branch(ticket);

    if repo.has_branch(&branch)? {
        return Ok(End::Taken(format!(
            "{branch} exists here — another session was first"
        )));
    }

    // The base is main as the claim is made from it: the local one, or the remote's as just
    // fetched, by FETCH_HEAD rather than <remote>/main.
    let base = match remote {
        None => match repo.commit("main^{commit}")? {
            Some(base) => base,
            None => return refused("there is no main to claim from".to_owned()),
        },
        Some(remote) => {
            if !repo.fetch_main(remote)? {
                return refused(format!("git fetch {remote} main failed"));
            }
            match repo.commit("FETCH_HEAD^{commit}")? {
                Some(base) => base,
                None => return refused("FETCH_HEAD names no commit".to_owned()),
            }
        }
    };
    if !repo.holds(&base, ticket)? {
        let of = remote
            .map(|remote| format!(" of {remote}"))
            .unwrap_or_default();
        return refused(format!("{ticket} is not on main{of} — land the plan first"));
    }

    let Some(remote) = remote else {
        if !repo.create(&branch, &base)? {
            return refused(format!("git branch {branch} failed"));
        }
        lines.push(branch);
        return Ok(End::Done);
    };

    // The claim's commit takes a committer, and its push a signature where the configuration
    // asks one: both are refused before the commit, as before the write.
    if !repo.identified()? {
        return Err(refusal(
            IDENTITY,
            "git knows no committer for the commit the claim pushes; nuc passes no identity of \
             the environment, so set user.name and user.email in the configuration"
                .to_owned(),
        ));
    }
    if let Some(key) = repo.signer()? {
        return Err(refusal(
            SIGN,
            format!(
                "{key}: the repository's own configuration names the program that signs the \
                 claim's push, which nuc does not run"
            ),
        ));
    }
    let nonce = repo.nonce();
    let Some(commit) = repo.claim_commit(
        &base,
        &format!("chore: claim {ticket}"),
        &format!("Claim-Id: {nonce}"),
    )?
    else {
        return refused("git commit-tree failed".to_owned());
    };

    if !repo.push_claim(remote, &commit, &branch)? {
        if repo.remote_has(remote, &branch)? {
            return Ok(End::Taken(format!(
                "{branch} exists on {remote} — another session was first"
            )));
        }
        return refused(format!("the push of {branch} to {remote} failed"));
    }

    if !repo.create(&branch, &commit)? {
        return refused(format!("git branch {branch} failed"));
    }
    lines.push(branch);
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

#[cfg(test)]
mod tests;
