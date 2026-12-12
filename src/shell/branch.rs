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

use crate::branch::ready::DRIVER;
use crate::branch::{self, End, FILTER, GIT, Refusal, TRANSPORT, drop, ready};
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
    let mut repo = BranchRepo {
        root: &tree.root,
        name: command.name,
    };
    let outcome = match command.name {
        name if name == drop::COMMAND.name => drop::run(&mut repo),
        name if name == ready::COMMAND.name => ready::run(&mut repo),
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

/// The repository as the cores of `nuc branch` ask it, answered and changed through git.
struct BranchRepo<'a> {
    root: &'a Path,
    name: &'static str,
}

impl BranchRepo<'_> {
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

    /// The lines git writes for `args`.
    fn lines(&self, args: &[&str]) -> Result<Vec<String>, Refusal> {
        let out = git::run(self.root, args).map_err(self.refusal(GIT))?;
        Ok(out.lines().map(str::to_owned).collect())
    }

    /// A step: whether git exits 0, its standard output and error passed on.
    fn step(&self, args: &[&str]) -> Result<bool, Refusal> {
        git::step(self.root, &[], args).map_err(self.refusal(GIT))
    }

    /// The commits of `range`, and the paths each changes, each ended by a NUL: both paths of a
    /// rename, as a deletion and an addition.
    fn touched(&self, range: &str) -> Result<(Vec<String>, Vec<u8>), Refusal> {
        let commits = self.lines(&["rev-list", range])?;
        let names = git::diff(
            self.root,
            &[],
            git::Diff::Log,
            &[
                "--format=",
                "--name-only",
                "-z",
                "--no-renames",
                range,
                "--",
            ],
        )
        .map_err(self.refusal(GIT))?;
        let mut paths = Vec::new();
        for name in names.split(|&b| b == 0) {
            let name = name.strip_prefix(b"\n").unwrap_or(name);
            if !name.is_empty() {
                paths.extend_from_slice(name);
                paths.push(0);
            }
        }
        Ok((commits, paths))
    }

    fn branch(&self) -> Result<Option<String>, Refusal> {
        Ok(self
            .probe(&["symbolic-ref", "--short", "-q", "HEAD"])?
            .map(|out| out.trim_end_matches(['\n', '\r']).to_owned()))
    }

    fn merging(&self) -> Result<bool, Refusal> {
        Ok(self
            .probe(&["rev-parse", "-q", "--verify", "MERGE_HEAD"])?
            .is_some())
    }

    fn submodule(&self) -> Result<Option<String>, Refusal> {
        Ok(git::checked_out_submodule(self.root)
            .map_err(self.refusal(GIT))?
            .map(|path| String::from_utf8_lossy(&path).into_owned()))
    }

    fn filtered(&self, targets: &[&str]) -> Result<Option<String>, Refusal> {
        let spelled = |path: Vec<u8>| String::from_utf8_lossy(&path).into_owned();
        if targets.is_empty() {
            let tracked =
                git::run_bytes(self.root, &["ls-files", "-z"]).map_err(self.refusal(GIT))?;
            return Ok(git::first_filtered(self.root, &tracked, None)
                .map_err(self.refusal(GIT))?
                .map(spelled));
        }
        // Each path of HEAD and of every target, which the steps write or hash, by the attributes
        // of the last target, the one source the steps read them from.
        let mut revs = vec!["HEAD"];
        revs.extend(targets);
        let paths = self.paths_of(&revs, &[])?;
        let source = targets.last().copied();
        Ok(git::first_filtered(self.root, &paths, source)
            .map_err(self.refusal(GIT))?
            .map(spelled))
    }

    /// The paths, each ended by a NUL, each once, of the trees `revs` name and of `more`.
    fn paths_of(&self, revs: &[&str], more: &[u8]) -> Result<Vec<u8>, Refusal> {
        let mut paths = Vec::new();
        for rev in revs {
            paths.extend(git::tree_paths(self.root, rev).map_err(self.refusal(GIT))?);
        }
        paths.extend_from_slice(more);
        Ok(distinct(&paths))
    }

    /// The paths the rebase onto `onto` writes, merges, or hashes, each ended by a NUL, each once:
    /// those of `HEAD` and of `onto`, and those a commit of the branch since `base` changes, both
    /// paths of a rename among them.
    fn rebased(&self, base: &str, onto: &str) -> Result<Vec<u8>, Refusal> {
        let (_, touched) = self.touched(&format!("{base}..HEAD"))?;
        self.paths_of(&["HEAD", onto], &touched)
    }

    /// The option `--attr-source` at the commit `rev` names, or the refusal for the reason.
    fn attr_source(&self, rev: &str, reason: &'static str) -> Result<String, Refusal> {
        git::attr_source(self.root, rev).map_err(self.refusal(reason))
    }

    /// Why git cannot read a step's attributes from one commit, none where it can.
    fn unpinned(&self) -> Result<Option<String>, Refusal> {
        git::attr_source_lacking().map_err(self.refusal(GIT))
    }

    /// A step that writes the working tree: git for `args` under `--attr-source` at `rev`, each
    /// key of `config` and those that keep every filter driver from running set with `-c`.
    fn writing_step(
        &self,
        rev: &str,
        reason: &'static str,
        config: Vec<String>,
        args: &[&str],
    ) -> Result<bool, Refusal> {
        let source = self.attr_source(rev, reason)?;
        let mut config = config;
        config.extend(git::quiet_filters(self.root).map_err(self.refusal(reason))?);
        let config: Vec<&str> = config.iter().map(String::as_str).collect();
        let mut all = vec![source.as_str()];
        all.extend(args);
        git::step(self.root, &config, &all).map_err(self.refusal(GIT))
    }

    fn clean(&self) -> Result<bool, Refusal> {
        let status =
            git::run_bytes(self.root, &["status", "--porcelain"]).map_err(self.refusal(GIT))?;
        Ok(status.is_empty())
    }

    fn has_origin(&self) -> Result<bool, Refusal> {
        self.succeeds(&["remote", "get-url", "origin"])
    }

    /// The object the revision names, none where `rev-parse` fails for any reason, as the script
    /// reads it: `@{upstream}` without one fails with more than exit 1.
    fn commit(&self, rev: &str) -> Result<Option<String>, Refusal> {
        let (code, out) = git::status_and_output(self.root, &["rev-parse", "-q", "--verify", rev])
            .map_err(self.refusal(GIT))?;
        Ok((code == 0).then(|| {
            String::from_utf8_lossy(&out)
                .trim_end_matches(['\n', '\r'])
                .to_owned()
        }))
    }

    fn is_ancestor(&self, ancestor: &str, rev: &str) -> Result<bool, Refusal> {
        self.succeeds(&["merge-base", "--is-ancestor", ancestor, rev])
    }

    /// The fetch of `origin`, with the arguments past `fetch -q`, through the transport the
    /// remote's URL names (SEC-git-cleared-branch-transport).
    fn fetch(&self, args: &[&str]) -> Result<bool, Refusal> {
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
        let mut all = vec!["fetch", "-q"];
        all.extend(args);
        all.extend(["--no-recurse-submodules", "origin"]);
        git::transport_step(self.root, scheme, &all).map_err(self.refusal(GIT))
    }
}

impl drop::Repo for BranchRepo<'_> {
    fn branch(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::branch(self)
    }
    fn merging(&mut self) -> Result<bool, Refusal> {
        BranchRepo::merging(self)
    }
    fn submodule(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::submodule(self)
    }
    fn filtered(&mut self, targets: &[&str]) -> Result<Option<String>, Refusal> {
        BranchRepo::filtered(self, targets)
    }
    fn clean(&mut self) -> Result<bool, Refusal> {
        BranchRepo::clean(self)
    }
    fn has_origin(&mut self) -> Result<bool, Refusal> {
        BranchRepo::has_origin(self)
    }
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        BranchRepo::commit(self, rev)
    }
    fn is_ancestor(&mut self, ancestor: &str, rev: &str) -> Result<bool, Refusal> {
        BranchRepo::is_ancestor(self, ancestor, rev)
    }
    fn fetch(&mut self) -> Result<bool, Refusal> {
        BranchRepo::fetch(self, &["--prune"])
    }
    fn unpinned(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::unpinned(self)
    }
    fn switch(&mut self, branch: &str) -> Result<bool, Refusal> {
        self.writing_step("origin/main", FILTER, Vec::new(), &["switch", "-q", branch])
    }
    fn fast_forward(&mut self, rev: &str) -> Result<bool, Refusal> {
        self.writing_step(rev, FILTER, Vec::new(), &["merge", "-q", "--ff-only", rev])
    }
    fn delete(&mut self, branch: &str) -> Result<bool, Refusal> {
        self.step(&["branch", "-q", "-d", branch])
    }
}

impl ready::Repo for BranchRepo<'_> {
    fn rebasing(&mut self) -> Result<bool, Refusal> {
        for dir in ["rebase-merge", "rebase-apply"] {
            let path = git::run(self.root, &["rev-parse", "--git-path", dir])
                .map_err(self.refusal(GIT))?;
            if self.root.join(path.trim_end_matches(['\n', '\r'])).is_dir() {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn branch(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::branch(self)
    }
    fn merging(&mut self) -> Result<bool, Refusal> {
        BranchRepo::merging(self)
    }
    fn submodule(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::submodule(self)
    }
    fn filtered(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::filtered(self, &[])
    }
    fn rewritten(&mut self, base: &str, onto: &str) -> Result<Option<String>, Refusal> {
        let paths = self.rebased(base, onto)?;
        Ok(git::first_filtered(self.root, &paths, Some(onto))
            .map_err(self.refusal(GIT))?
            .map(|path| String::from_utf8_lossy(&path).into_owned()))
    }
    fn clean(&mut self) -> Result<bool, Refusal> {
        BranchRepo::clean(self)
    }
    fn has_origin(&mut self) -> Result<bool, Refusal> {
        BranchRepo::has_origin(self)
    }
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        BranchRepo::commit(self, rev)
    }
    fn is_ancestor(&mut self, ancestor: &str, rev: &str) -> Result<bool, Refusal> {
        BranchRepo::is_ancestor(self, ancestor, rev)
    }
    fn merge_base(&mut self, one: &str, other: &str) -> Result<String, Refusal> {
        let out = git::run(self.root, &["merge-base", one, other]).map_err(self.refusal(GIT))?;
        Ok(out.trim_end_matches(['\n', '\r']).to_owned())
    }
    fn subjects(&mut self, range: &str) -> Result<Vec<String>, Refusal> {
        self.lines(&["log", "--format=%h %s", range])
    }
    fn merges(&mut self, range: &str) -> Result<Vec<String>, Refusal> {
        self.lines(&["log", "--merges", "--format=%h %s", range])
    }
    fn driven(&mut self, base: &str, onto: &str) -> Result<Option<String>, Refusal> {
        let paths = self.rebased(base, onto)?;
        git::foreign_driver(self.root, &paths, &[Some(onto)]).map_err(self.refusal(GIT))
    }
    fn identified(&mut self) -> Result<bool, Refusal> {
        self.succeeds(&["var", "GIT_COMMITTER_IDENT"])
    }
    fn signer(&mut self) -> Result<Option<String>, Refusal> {
        git::local_key(self.root, git::SIGNING_KEYS).map_err(self.refusal(GIT))
    }
    fn fetch(&mut self) -> Result<bool, Refusal> {
        BranchRepo::fetch(self, &[])
    }
    fn unpinned(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::unpinned(self)
    }
    fn rebase(&mut self, onto: &str) -> Result<bool, Refusal> {
        let mut config = git::own_merge_driver(self.root).map_err(self.refusal(GIT))?;
        // A file the branch adds in a directory onto renamed stays where the branch put it: the
        // path a directory rename would move it to is one no check asks.
        config.push("merge.directoryRenames=false".to_owned());
        self.writing_step(onto, DRIVER, config, &["rebase", "-q", onto])
    }
}

/// The paths, each ended by a NUL, each once, in the order they first come.
fn distinct(paths: &[u8]) -> Vec<u8> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for path in paths.split(|&b| b == 0).filter(|path| !path.is_empty()) {
        if seen.insert(path) {
            out.extend_from_slice(path);
            out.push(0);
        }
    }
    out
}

/// The message without the `— not decided` the git module ends a refusal of its own with, which
/// the refusal's key follows.
fn unwrapped(message: String) -> String {
    match message.strip_suffix(" — not decided") {
        Some(message) => message.to_owned(),
        None => message,
    }
}
