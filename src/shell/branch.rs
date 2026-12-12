//! `nuc branch <name>`: the port of one of the template's git workflow scripts, as the script of
//! the tree's release changes the repository (API-branch-commands-change-the-repository). The shell
//! reads `nuc.toml` as `nuc check` does and the README's release line, answers the questions of the
//! subcommand's core and takes its steps through git, and then prints the lines the core returns,
//! the refusal on the standard error, and exits with the code the core decides
//! (ARCH-branch-cores-act-through-shell). Every git call runs with the hooks path at the null
//! device; only the fetch reaches a remote (SEC-git-cleared-branch-transport).

use std::env;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::branch::{self, End, GIT, Refusal, TRANSPORT, drop};
use crate::config;

use super::tree::Tree;
use super::{FOUND, PASSED, UNDECIDED, git};

/// `nuc branch <name> [--repo <path>]`: the subcommand on the repository that contains `path`, or
/// the directory `nuc` runs in. `nuc.toml` is judged before the name, as for `nuc sense` (G-5). The
/// script's `--root` is refused, as is every other argument.
pub(super) fn run(name: &str, options: &[&str]) -> Result<u8, String> {
    let repo = match options {
        [] => None,
        ["--repo", path] => Some(PathBuf::from(path)),
        _ => return Err(super::usage()),
    };
    let start = match repo {
        Some(repo) => repo,
        None => {
            env::current_dir().map_err(|e| format!("the current directory is unreadable: {e}"))?
        }
    };
    let root = git::toplevel(&start)?;
    let tree = Tree::new(root)?;
    let text = tree
        .read(&tree.root.join("nuc.toml"))
        .map_err(config::unreadable)?
        .ok_or_else(|| config::Refusal::Missing.to_string())?;
    config::read(&text, super::running()).map_err(|refusal| refusal.to_string())?;
    let Some(command) = branch::find(name) else {
        return Err(super::usage());
    };
    let carried = super::template_release(&tree.root)?;
    branch::release(command, carried).map_err(|refusal| refusal.to_string())?;
    let outcome = match command.name {
        name if name == drop::COMMAND.name => drop::run(&mut DropRepo {
            root: &tree.root,
            name,
        }),
        _ => return Err(super::usage()),
    };
    let mut out = io::stdout();
    for line in &outcome.lines {
        writeln!(out, "{line}").map_err(|e| format!("the output could not be written: {e}"))?;
    }
    out.flush()
        .map_err(|e| format!("the output could not be written: {e}"))?;
    Ok(match outcome.end {
        End::Done => PASSED,
        End::Refused(message) => {
            eprintln!("{}: refused — {message}", command.label);
            FOUND
        }
        End::NotDecided(refusal) => {
            eprintln!("nuc: {refusal}");
            UNDECIDED
        }
    })
}

/// The repository as the core of `nuc branch drop` asks it, answered and changed through git.
struct DropRepo<'a> {
    root: &'a Path,
    name: &'static str,
}

impl DropRepo<'_> {
    /// A refusal of the subcommand for the reason.
    fn refusal(&self, reason: &'static str) -> impl Fn(String) -> Refusal + '_ {
        move |message| Refusal {
            command: self.name,
            reason,
            message: unwrapped(message),
        }
    }

    /// The standard output of git where it exits 0, none where it exits 1.
    fn probe(&self, args: &[&str]) -> Result<Option<String>, Refusal> {
        git::probe(self.root, args).map_err(self.refusal(GIT))
    }

    /// Whether git exits 0, for a question the script asks by the exit alone.
    fn succeeds(&self, args: &[&str]) -> Result<bool, Refusal> {
        let (code, _) = git::status_and_output(self.root, args).map_err(self.refusal(GIT))?;
        Ok(code == 0)
    }

    /// A step: whether git exits 0, its standard output and error passed on.
    fn step(&self, args: &[&str]) -> Result<bool, Refusal> {
        git::step(self.root, args).map_err(self.refusal(GIT))
    }

    /// The paths, each ended by a NUL, that differ between `HEAD` and the target.
    fn changed(&self, target: &str) -> Result<Vec<u8>, Refusal> {
        git::diff(
            self.root,
            &[],
            git::Diff::Diff,
            &["--name-only", "-z", "--no-renames", "HEAD", target, "--"],
        )
        .map_err(self.refusal(GIT))
    }
}

impl drop::Repo for DropRepo<'_> {
    fn branch(&mut self) -> Result<Option<String>, Refusal> {
        Ok(self
            .probe(&["symbolic-ref", "--short", "-q", "HEAD"])?
            .map(|out| out.trim_end_matches(['\n', '\r']).to_owned()))
    }

    fn merging(&mut self) -> Result<bool, Refusal> {
        Ok(self
            .probe(&["rev-parse", "-q", "--verify", "MERGE_HEAD"])?
            .is_some())
    }

    fn submodule(&mut self) -> Result<Option<String>, Refusal> {
        Ok(git::checked_out_submodule(self.root)
            .map_err(self.refusal(GIT))?
            .map(|path| String::from_utf8_lossy(&path).into_owned()))
    }

    fn filtered(&mut self, targets: &[&str]) -> Result<Option<String>, Refusal> {
        let spelled = |path: Vec<u8>| String::from_utf8_lossy(&path).into_owned();
        if targets.is_empty() {
            let tracked =
                git::run_bytes(self.root, &["ls-files", "-z"]).map_err(self.refusal(GIT))?;
            return Ok(git::first_filtered(self.root, &tracked, None)
                .map_err(self.refusal(GIT))?
                .map(spelled));
        }
        // Each path one of the steps writes, by the attributes of the working tree and of every
        // tree a step checks out: a path the switch leaves may still be written by the
        // fast-forward.
        let mut paths = Vec::new();
        for target in targets {
            paths.extend(self.changed(target)?);
        }
        for source in std::iter::once(None).chain(targets.iter().copied().map(Some)) {
            if let Some(path) =
                git::first_filtered(self.root, &paths, source).map_err(self.refusal(GIT))?
            {
                return Ok(Some(spelled(path)));
            }
        }
        Ok(None)
    }

    fn clean(&mut self) -> Result<bool, Refusal> {
        let status =
            git::run_bytes(self.root, &["status", "--porcelain"]).map_err(self.refusal(GIT))?;
        Ok(status.is_empty())
    }

    fn has_origin(&mut self) -> Result<bool, Refusal> {
        self.succeeds(&["remote", "get-url", "origin"])
    }

    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        Ok(self
            .probe(&["rev-parse", "-q", "--verify", rev])?
            .map(|out| out.trim_end_matches(['\n', '\r']).to_owned()))
    }

    fn is_ancestor(&mut self, ancestor: &str, rev: &str) -> Result<bool, Refusal> {
        self.succeeds(&["merge-base", "--is-ancestor", ancestor, rev])
    }

    fn fetch(&mut self) -> Result<bool, Refusal> {
        if let Some(why) = git::transport_refusal(self.root, "origin").map_err(self.refusal(GIT))? {
            return Err(self.refusal(TRANSPORT)(why));
        }
        let url =
            git::run(self.root, &["remote", "get-url", "origin"]).map_err(self.refusal(GIT))?;
        let url = url.trim_end_matches(['\n', '\r']);
        let scheme = git::transport_scheme(url).ok_or_else(|| {
            self.refusal(TRANSPORT)(format!(
                "origin: the URL '{url}' names a transport nuc does not allow; it allows https, \
                 ssh, and file"
            ))
        })?;
        git::transport_step(
            self.root,
            scheme,
            &[
                "fetch",
                "-q",
                "--prune",
                "--no-recurse-submodules",
                "origin",
            ],
        )
        .map_err(self.refusal(GIT))
    }

    fn switch(&mut self, branch: &str) -> Result<bool, Refusal> {
        self.step(&["switch", "-q", branch])
    }

    fn fast_forward(&mut self, rev: &str) -> Result<bool, Refusal> {
        self.step(&["merge", "-q", "--ff-only", rev])
    }

    fn delete(&mut self, branch: &str) -> Result<bool, Refusal> {
        self.step(&["branch", "-q", "-d", branch])
    }
}

/// The message without the `— not decided` the git module ends a refusal of its own with, which
/// the refusal's key follows.
fn unwrapped(message: String) -> String {
    match message.strip_suffix(" — not decided") {
        Some(message) => message.to_owned(),
        None => message,
    }
}
