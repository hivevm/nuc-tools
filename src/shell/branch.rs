//! `nuc branch <name>`: the port of one of the template's git workflow scripts, as the script of
//! the tree's release changes the repository (API-command-line-explains-clauses). The shell
//! reads the subcommand's name, then the README's release line and the floor, and only then
//! `nuc.toml` as `nuc check` does (clause 8). It answers the questions of the subcommand's core
//! and takes its steps through git, and then prints the lines the core returns, the refusal on the
//! standard error, and exits with the code the core decides
//! (ARCH-branch-cores-act-through-shell). Every git call runs with the hooks path at the null
//! device; only the fetch reaches a remote (SEC-git-transport-on-users-route).

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::branch::ready::DRIVER;
use crate::branch::{self, End, FILTER, GIT, Refusal, TRANSPORT, claim, drop, handoff, ready};
use crate::config;

use super::tree::Tree;
use super::{FOUND, LOST, PASSED, UNDECIDED, git};

/// `nuc branch <name> [<argument>...] [--repo <path>]`: the subcommand on the repository that
/// contains `path`, or the directory `nuc` runs in. The name and the tree's release are judged
/// before `nuc.toml` (API-command-line-explains-clauses §8). Only `claim` takes arguments, its
/// script's ticket and remote. The script's `--root` is refused, as is every other argument.
pub(super) fn run(name: &str, options: &[&str]) -> Result<u8, String> {
    let mut repo = None;
    let mut transcripts = None;
    let mut arguments = Vec::new();
    let mut rest = options.iter();
    while let Some(&option) = rest.next() {
        match option {
            "--repo" if repo.is_none() => {
                let path = rest.next().ok_or_else(super::usage)?;
                repo = Some(PathBuf::from(path));
            }
            // The directory of the harness's transcripts `ready` reads, as `nuc measure` takes it
            // (API-branch-handoff-fills-measures §7).
            "--transcripts"
                if transcripts.is_none()
                    && (name == ready::COMMAND.name || name == handoff::COMMAND.name) =>
            {
                transcripts = Some(*rest.next().ok_or_else(super::usage)?);
            }
            _ if option.starts_with("--") => return Err(super::usage()),
            _ => arguments.push(option),
        }
    }
    let start = match repo {
        Some(repo) => repo,
        None => {
            env::current_dir().map_err(|e| format!("the current directory is unreadable: {e}"))?
        }
    };
    let root = match git::toplevel(&start) {
        Ok(root) => root,
        // The claim script asks for the working tree before it reads anything else, and its core
        // decides how it ends outside one; the other scripts read the repository they stand in,
        // never the directory they run in. A git that cannot decide stays undecided.
        Err(why) if name == claim::COMMAND.name && !why.ends_with("not decided") => {
            return finish(&claim::COMMAND, claim::outside());
        }
        Err(why) => return Err(why),
    };
    let tree = Tree::new(root)?;
    let Some(command) = branch::find(name) else {
        return Err(super::usage());
    };
    // The name, the README, and the floor before `nuc.toml`: a tree the floor refuses is refused so
    // whatever its `nuc.toml` holds (API-command-line-explains-clauses §8).
    let placed = super::placed(&tree.root)?;
    // A test of existence, which reads nothing (Q-12): a runner is a release before the floor.
    let runner = tree.root.join(crate::check_lists::CHECK_ALL).is_file();
    branch::release(command, &placed, runner).map_err(|refusal| refusal.to_string())?;
    let text = tree
        .read(&tree.root.join("nuc.toml"))
        .map_err(config::unreadable)?
        .ok_or_else(|| config::Refusal::Missing.to_string())?;
    // Read for its refusals alone: `ready` reads the table `[lanes]` at the merge base
    // (API-ready-judges-base-and-main §1).
    config::read(&text, super::running()).map_err(|refusal| refusal.to_string())?;
    let mut repo = BranchRepo {
        root: &tree.root,
        name: command.name,
        transcripts,
    };
    let outcome = match (command.name, arguments.as_slice()) {
        (name, []) if name == drop::COMMAND.name => drop::run(&mut repo),
        (name, []) if name == ready::COMMAND.name => ready::run(&mut repo),
        // The draft is read inside the working tree alone, by its path from where `nuc` runs
        // (API-branch-handoff-fills-measures §2).
        (name, [draft]) if name == handoff::COMMAND.name => {
            let here = env::current_dir()
                .map_err(|e| format!("the current directory is unreadable: {e}"))?;
            match tree.read_bytes(&here.join(draft)) {
                Ok(Some(text)) => handoff::run(&mut repo, &text),
                Ok(None) => draft_refused(format!("{draft}: no such draft")),
                Err(why) => draft_refused(why),
            }
        }
        // The script reads an empty ticket where none is named, and refuses it; an empty remote
        // as none; and it reads no argument past the remote.
        (name, arguments) if name == claim::COMMAND.name => {
            let ticket = arguments.first().copied().unwrap_or_default();
            let remote = arguments
                .get(1)
                .copied()
                .filter(|remote| !remote.is_empty());
            claim::run(&mut repo, ticket, remote)
        }
        _ => return Err(super::usage()),
    };
    finish(command, outcome)
}

/// The outcome of a draft `nuc branch handoff` cannot read.
fn draft_refused(message: String) -> branch::Outcome {
    branch::Outcome {
        lines: Vec::new(),
        end: End::NotDecided(Refusal {
            command: handoff::COMMAND.name,
            reason: handoff::DRAFT,
            message,
        }),
    }
}

/// The record of the last run of `nuc gate` in the working tree's own git directory, none where it
/// is no file (API-branch-handoff-fills-measures §1).
fn read_gate_record(path: &Path) -> Result<Option<Vec<u8>>, String> {
    // A test of existence, which reads nothing (Q-12).
    if !path.is_file() {
        return Ok(None);
    }
    fs::read(path)
        .map(Some)
        .map_err(|e| format!("{}: unreadable — {e} — not decided", path.display()))
}

/// The outcome of a subcommand's core written out: its lines on the standard output, the line of
/// its end on the standard error, and the exit its end decides.
fn finish(command: &branch::Command, outcome: branch::Outcome) -> Result<u8, String> {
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
        End::Stopped(message) => {
            eprintln!("{}: {message}", command.label);
            FOUND
        }
        End::Taken(message) => {
            eprintln!("{}: {message}", command.label);
            LOST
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
    /// The directory of the harness's transcripts an option names, the harness's own where none.
    transcripts: Option<&'a str>,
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

    /// The blob at `path` of the commit `rev`, read whole through no text conversion; none where
    /// the commit has no such file.
    fn blob(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, Refusal> {
        let (code, out) =
            git::status_and_output(self.root, &["cat-file", "blob", &format!("{rev}:{path}")])
                .map_err(self.refusal(GIT))?;
        Ok((code == 0).then_some(out))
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

    fn environment(&self) -> Result<Option<String>, Refusal> {
        git::environment_driver(self.root).map_err(self.refusal(GIT))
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
            return Ok(git::first_filtered(self.root, &tracked, None, git::READS)
                .map_err(self.refusal(GIT))?
                .map(spelled));
        }
        // Each path of HEAD and of every target, which the steps write or hash, by the attributes
        // of the last target, the one source the steps read them from.
        let mut revs = vec!["HEAD"];
        revs.extend(targets);
        let paths = self.paths_of(&revs, &[])?;
        let source = targets.last().copied();
        Ok(git::first_filtered(self.root, &paths, source, git::WRITES)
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

    /// The scheme of the transport git takes to `remote`, a remote's name or a URL; refused where
    /// [`git::transport_url`] refuses the remote, or where nuc does not allow the scheme
    /// (SEC-git-transport-on-users-route).
    fn remote_scheme(&self, remote: &str) -> Result<&'static str, Refusal> {
        Ok(self.remote_target(remote)?.0)
    }

    /// The scheme and the URL of [`BranchRepo::remote_scheme`].
    fn remote_target(&self, remote: &str) -> Result<(&'static str, String), Refusal> {
        let url = git::transport_url(self.root, remote)
            .map_err(self.refusal(GIT))?
            .map_err(self.refusal(TRANSPORT))?;
        let scheme = git::transport_scheme(&url).ok_or_else(|| {
            self.refusal(TRANSPORT)(format!(
                "{remote}: the URL '{url}' names a transport nuc does not allow; it allows https, \
                 ssh, and file"
            ))
        })?;
        Ok((scheme, url))
    }

    /// The fetch of `origin`, with the arguments past `fetch -q`, through the transport the
    /// remote's URL names (SEC-git-transport-on-users-route).
    fn fetch(&self, args: &[&str]) -> Result<bool, Refusal> {
        let scheme = self.remote_scheme("origin")?;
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
    fn environment(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::environment(self)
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
    fn environment(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::environment(self)
    }
    fn filtered(&mut self) -> Result<Option<String>, Refusal> {
        BranchRepo::filtered(self, &[])
    }
    fn rewritten(&mut self, base: &str, onto: &str) -> Result<Option<String>, Refusal> {
        let paths = self.rebased(base, onto)?;
        Ok(
            git::first_filtered(self.root, &paths, Some(onto), git::WRITES)
                .map_err(self.refusal(GIT))?
                .map(|path| String::from_utf8_lossy(&path).into_owned()),
        )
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
    fn unidentified(&mut self) -> Result<Option<String>, Refusal> {
        git::take_identity(self.root, false).map_err(self.refusal(GIT))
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
    fn reviewed(&mut self) -> Result<bool, Refusal> {
        let (_, out) = git::status_and_output(
            self.root,
            &[
                "log",
                "-1",
                "--format=%(trailers:key=Reviewed-tree,valueonly)",
                "HEAD",
            ],
        )
        .map_err(self.refusal(GIT))?;
        Ok(out.iter().any(|&b| b != b'\n'))
    }
    fn empty_head(&mut self) -> Result<bool, Refusal> {
        // The guards keep a textconv or external diff the repository names from running, and
        // from answering for git (SEC-repository-commands-neutralized-in-submodules).
        let code = git::diff_status(self.root, git::Diff::Diff, &["--quiet", "HEAD~1", "HEAD"])
            .map_err(self.refusal(GIT))?;
        Ok(code == 0)
    }
    fn head_message(&mut self) -> Result<Vec<u8>, Refusal> {
        let (_, out) = git::status_and_output(self.root, &["log", "-1", "--format=%B", "HEAD"])
            .map_err(self.refusal(GIT))?;
        Ok(out)
    }
    fn has_tokens(&mut self) -> Result<bool, Refusal> {
        // Transcripts that cannot be read, or no branch to select by, leave the line as it is.
        let Some(branch) = BranchRepo::branch(self)? else {
            return Ok(false);
        };
        Ok(
            super::measure::branch_tokens(self.root, self.transcripts, &branch)
                .is_ok_and(|tokens| tokens.is_some()),
        )
    }
    fn sections_adr(&mut self, base: &str) -> Result<Option<Vec<u8>>, Refusal> {
        self.blob(base, ready::SECTIONS_ADR)
    }
    fn lanes_adr(&mut self, base: &str) -> Result<Option<Vec<u8>>, Refusal> {
        self.blob(base, ready::LANES_ADR)
    }
    fn base_lanes(&mut self, base: &str) -> Result<Result<config::Lanes, String>, Refusal> {
        let Some(blob) = self.blob(base, "nuc.toml")? else {
            return Ok(Ok(config::Lanes::default()));
        };
        let Ok(text) = String::from_utf8(blob) else {
            return Ok(Err("it is not UTF-8".to_owned()));
        };
        // The minimum and the form alone, not the rule IDs: a branch that drops a rule this `nuc`
        // no longer knows is judged by the table, not refused by the rules (§B4).
        Ok(config::load(&text, super::running())
            .map(|config| config.lanes)
            .map_err(|refusal| refusal.text()))
    }
    fn lanes(&mut self) -> Result<Vec<String>, Refusal> {
        // Each value unfolded, a NUL between two, none printed where the head has none.
        let out = git::run_bytes(
            self.root,
            &[
                "log",
                "-1",
                "--format=%(trailers:key=Lane,valueonly,unfold,separator=%x00)",
                "HEAD",
            ],
        )
        .map_err(self.refusal(GIT))?;
        let out = out.strip_suffix(b"\n").unwrap_or(&out);
        if out.is_empty() {
            return Ok(Vec::new());
        }
        Ok(out
            .split(|&b| b == 0)
            .map(|value| String::from_utf8_lossy(value).into_owned())
            .collect())
    }
    fn changed(&mut self, base: &str, pathspecs: &[String]) -> Result<Vec<String>, Refusal> {
        let mut args = vec!["--name-only", "-z", "--no-renames", base, "HEAD", "--"];
        args.extend(pathspecs.iter().map(String::as_str));
        let names = git::diff(self.root, &[], git::Diff::Diff, &args).map_err(self.refusal(GIT))?;
        Ok(names
            .split(|&b| b == 0)
            .filter(|name| !name.is_empty())
            .map(|name| String::from_utf8_lossy(name).into_owned())
            .collect())
    }
    fn readme_lines(&mut self, base: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        let diff = git::diff(
            self.root,
            &[],
            git::Diff::Diff,
            &[
                "--no-renames",
                "--no-color",
                "-U0",
                base,
                "HEAD",
                "--",
                "README.md",
            ],
        )
        .map_err(self.refusal(GIT))?;
        // The lines after the first hunk's header that add or remove, their mark dropped; the
        // file's header stands before it.
        let mut in_hunks = false;
        let mut lines = Vec::new();
        for line in diff.split(|&b| b == b'\n') {
            if line.starts_with(b"@@") {
                in_hunks = true;
            } else if in_hunks && let Some((b'+' | b'-', rest)) = line.split_first() {
                lines.push(rest.to_vec());
            }
        }
        Ok(lines)
    }
    fn rebase(&mut self, onto: &str) -> Result<bool, Refusal> {
        let mut config = git::own_merge_driver(self.root).map_err(self.refusal(GIT))?;
        // A file the branch adds in a directory onto renamed stays where the branch put it: the
        // path a directory rename would move it to is one no check asks.
        config.push("merge.directoryRenames=false".to_owned());
        // The script rebases on the merge backend, which keeps the empty hand-off
        // commit, whatever the clone sets.
        config.push("rebase.backend=merge".to_owned());
        self.writing_step(onto, DRIVER, config, &["rebase", "-q", onto])
    }
}

impl claim::Repo for BranchRepo<'_> {
    fn has_branch(&mut self, branch: &str) -> Result<bool, Refusal> {
        self.succeeds(&[
            "show-ref",
            "--verify",
            "--quiet",
            &format!("refs/heads/{branch}"),
        ])
    }
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        BranchRepo::commit(self, rev)
    }
    fn fetch_main(&mut self, remote: &str) -> Result<bool, Refusal> {
        let scheme = self.remote_scheme(remote)?;
        git::transport_step(
            self.root,
            scheme,
            &["fetch", "-q", "--no-recurse-submodules", remote, "main"],
        )
        .map_err(self.refusal(GIT))
    }
    fn holds(&mut self, commit: &str, path: &str) -> Result<bool, Refusal> {
        self.succeeds(&["cat-file", "-e", &format!("{commit}:{path}")])
    }
    fn unidentified(&mut self) -> Result<Option<String>, Refusal> {
        git::take_identity(self.root, true).map_err(self.refusal(GIT))
    }
    fn signer(&mut self) -> Result<Option<String>, Refusal> {
        // The push signs a certificate where push.gpgSign asks it, `true` or `if-asked`, and the
        // remote offers one; commit-tree signs nothing by the configuration. A key without a value
        // is true, as git reads it, and `git config --get` prints it empty.
        let Some(value) = git::probe(self.root, &["config", "--get", "push.gpgSign"])
            .map_err(self.refusal(GIT))?
        else {
            return Ok(None);
        };
        let value = value.trim().to_ascii_lowercase();
        if matches!(value.as_str(), "false" | "no" | "off" | "0") {
            return Ok(None);
        }
        git::local_key(self.root, git::SIGNING_KEYS).map_err(self.refusal(GIT))
    }
    fn nonce(&mut self) -> String {
        use std::hash::BuildHasher;
        // The keys of a RandomState derive from a seed the process draws from the system's random
        // source, so its hash of nothing is sixteen hexadecimal digits no other run gives, as the
        // script's eight bytes of /dev/urandom are, without a read of a file outside the
        // repository.
        let random = std::collections::hash_map::RandomState::new().hash_one(());
        format!("{random:016x}")
    }
    fn claim_commit(
        &mut self,
        base: &str,
        subject: &str,
        trailer: &str,
    ) -> Result<Option<String>, Refusal> {
        let tree = format!("{base}^{{tree}}");
        let (code, out) = git::status_and_output(
            self.root,
            &[
                "commit-tree",
                &tree,
                "-p",
                base,
                "-m",
                subject,
                "-m",
                trailer,
            ],
        )
        .map_err(self.refusal(GIT))?;
        Ok((code == 0).then(|| {
            String::from_utf8_lossy(&out)
                .trim_end_matches(['\n', '\r'])
                .to_owned()
        }))
    }
    fn push_claim(&mut self, remote: &str, commit: &str, branch: &str) -> Result<bool, Refusal> {
        let (scheme, url) = self.remote_target(remote)?;
        if let Some(why) = git::push_refusal(self.root, remote, &url).map_err(self.refusal(GIT))? {
            return Err(self.refusal(TRANSPORT)(why));
        }
        let lease = format!("--force-with-lease=refs/heads/{branch}:");
        let refspec = format!("{commit}:refs/heads/{branch}");
        // The branch and nothing else: no tag push.followTags would add, which the script's push
        // would; and, beside the submodule.recurse=false of every step, which already overrides
        // push.recurseSubmodules, no submodule, whose own configuration git would run.
        let mut args = vec![
            "push",
            "--quiet",
            "--no-verify",
            "--no-follow-tags",
            "--no-recurse-submodules",
        ];
        args.extend([lease.as_str(), remote, refspec.as_str()]);
        git::transport_step(self.root, scheme, &args).map_err(self.refusal(GIT))
    }
    fn remote_has(&mut self, remote: &str, branch: &str) -> Result<bool, Refusal> {
        let scheme = self.remote_scheme(remote)?;
        // A fetch of the branch alone, as only a fetch and a push reach a remote. An empty refmap
        // keeps it from updating a remote-tracking ref, and `--no-tags` from fetching a tag a
        // tagOpt asks for, so that it changes no ref, as the script's ls-remote does not; it writes
        // FETCH_HEAD alone.
        let head = format!("refs/heads/{branch}");
        git::transport_quiet(
            self.root,
            scheme,
            &[
                "fetch",
                "-q",
                "--refmap=",
                "--no-tags",
                "--no-recurse-submodules",
                remote,
                &head,
            ],
        )
        .map_err(self.refusal(GIT))
    }
    fn create(&mut self, branch: &str, commit: &str) -> Result<bool, Refusal> {
        self.step(&["branch", branch, commit])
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

impl handoff::Repo for BranchRepo<'_> {
    fn head_tree(&mut self, head: &str) -> Result<String, Refusal> {
        self.probe(&["rev-parse", "--verify", "-q", &format!("{head}^{{tree}}")])?
            .map(|tree| tree.trim_end().to_owned())
            .ok_or_else(|| self.refusal(GIT)("HEAD names no tree".to_owned()))
    }
    fn gate_record(&mut self) -> Result<Option<(String, u64)>, Refusal> {
        let dir =
            git::run(self.root, &["rev-parse", "--absolute-git-dir"]).map_err(self.refusal(GIT))?;
        let path = Path::new(dir.trim_end()).join(crate::gate::RECORD);
        let bytes = read_gate_record(&path).map_err(self.refusal(GIT))?;
        Ok(bytes.and_then(|bytes| crate::gate::recorded(&bytes)))
    }
    fn tokens(&mut self, branch: &str) -> Result<Result<Option<(u64, u64)>, String>, Refusal> {
        Ok(
            super::measure::branch_tokens(self.root, self.transcripts, branch).map(|usage| {
                // Fresh and cached as `nuc measure` splits them (measure::split).
                usage.map(|usage| {
                    let fresh = usage
                        .input
                        .saturating_add(usage.cache_written)
                        .saturating_add(usage.output);
                    (fresh, usage.cache_read)
                })
            }),
        )
    }
    fn unidentified(&mut self) -> Result<Option<String>, Refusal> {
        git::take_identity(self.root, true).map_err(self.refusal(GIT))
    }
    fn hand_off(&mut self, message: &str, head: &str) -> Result<Option<String>, Refusal> {
        // The tree and the parent of the head the trailers name, and the branch moved from that
        // head alone, so that a head moved meanwhile fails the update.
        let tree = format!("{head}^{{tree}}");
        let (code, out) = git::status_and_output(
            self.root,
            &[
                "commit-tree",
                "--no-gpg-sign",
                &tree,
                "-p",
                head,
                "-m",
                message,
            ],
        )
        .map_err(self.refusal(GIT))?;
        if code != 0 {
            return Ok(None);
        }
        let commit = String::from_utf8_lossy(&out).trim_end().to_owned();
        let moved = self.step(&[
            "update-ref",
            "-m",
            "nuc branch handoff",
            "HEAD",
            &commit,
            head,
        ])?;
        Ok(moved.then_some(commit))
    }
}
