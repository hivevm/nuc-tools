//! `nuc setup --open|--close [--repo <path>]`: the shell of the template setup's two acts
//! (API-setup-close-names-side-effects). It finds the repository, refuses a tree that still
//! ships either setup script before it reads anything else, reads what each part decides from, runs
//! the rules of `nuc check` in-process on a view of the tree without the setup file, and prints the
//! core's part, then the GitHub adapter's where the tree holds `.github/`. For `--close` it reads
//! the values the core's plan is made of, adds the adapter's plan, refuses a path of either outside
//! the repository, and then writes both (API-setup-close-names-side-effects §9).

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::format::Format;
use crate::setup::close::{self, Kind, Step};
use crate::setup::{self, Mode, github};

use super::tree::Tree;
use super::{PASSED, git};

/// `nuc setup`: the run, or why it refuses, which the caller prints with exit 2.
pub(super) fn run(args: &[&str]) -> Result<u8, String> {
    let arguments = setup::arguments(args).ok_or_else(|| setup::USAGE.to_owned())?;
    let start = match arguments.repo {
        Some(repo) => PathBuf::from(repo),
        None => {
            env::current_dir().map_err(|e| format!("the current directory is unreadable: {e}"))?
        }
    };
    let root = git::toplevel(&start)?;
    // A test of existence of each script, which reads nothing
    // (API-setup-close-names-side-effects §2): a link counts, whatever it points at.
    let present: Vec<&str> = [setup::SCRIPT, github::SCRIPT]
        .into_iter()
        .filter(|script| fs::symlink_metadata(root.join(script)).is_ok())
        .collect();
    if let Some(refusal) = setup::refused(arguments.mode, &present) {
        return Err(refusal);
    }
    match arguments.mode {
        Mode::Open => open(root),
        Mode::Close => close(root),
    }
}

/// `--open`: the done line once the setup file is gone; else the core's lines, then the adapter's
/// where the tree holds `.github/`. Nothing is written: the rules read a view of the tree, not a
/// copy (Q-8).
fn open(root: PathBuf) -> Result<u8, String> {
    let tree = Tree::new(root.clone())?;
    let mut out = io::stdout().lock();
    if !tree.is_file(&tree.path(setup::SETUP_FILE)) {
        let _ = writeln!(out, "{}", setup::DONE);
        return Ok(PASSED);
    }
    let read = |relative: &str| -> Result<Option<Vec<u8>>, String> {
        let path = tree.path(relative);
        if tree.is_file(&path) {
            tree.read_bytes(&path)
        } else {
            Ok(None)
        }
    };
    let config = read(setup::CONFIG)?;
    let checked = super::checked_in(&Tree::without(root, setup::SETUP_FILE)?, |_| true)?;
    let findings = checked.document(Format::Text);
    let mut lines = setup::open(
        findings.as_bytes(),
        config.as_deref(),
        read(setup::SPECIFICATION)?.as_deref(),
        read(setup::OVERVIEW)?.as_deref(),
    );
    if tree.has_adapter() {
        lines.extend(github::open(
            read(github::README)?.as_deref(),
            read(github::WORKFLOW)?.as_deref(),
        ));
    }
    for line in lines {
        let _ = out.write_all(&[line.as_slice(), b"\n"].concat());
    }
    let _ = out.flush();
    Ok(PASSED)
}

/// The refusal of a path of the close that resolves outside the repository (Q-12).
fn outside(relative: &str) -> String {
    close::refusal(
        close::OUTSIDE_REASON,
        &format!(
            "{relative}: resolves outside the repository, and the close reads, writes, and \
             removes nothing there (Q-12)"
        ),
    )
}

/// `--close`: the core's plan, then the adapter's where the tree holds `.github/`, each path of
/// both found inside the repository, and then both written in order and their lines printed, the
/// core's first. Every refusal of either part stands before the first write.
fn close(root: PathBuf) -> Result<u8, String> {
    let tree = Tree::new(root)?;
    let readme = read_inside(&tree, close::README)?;
    let mut plan = close_core(&tree, readme.as_deref())?;
    if tree.has_adapter() {
        let adapter = github::close();
        plan.steps.extend(adapter.steps);
        plan.lines.extend(adapter.lines);
    }
    let mut targets = Vec::new();
    for step in &plan.steps {
        let relative = step_path(step);
        let path = tree.path(relative);
        let real = tree.resolve_inside(&path, &|| outside(relative))?;
        targets.push(match step {
            Step::Write(..) => real.unwrap_or(path),
            _ => path,
        });
    }
    // A path already standing beside a file the close edits refuses the close before its first
    // write; write_file makes the file anew all the same, against a path that comes meanwhile.
    for (step, target) in plan.steps.iter().zip(&targets) {
        let beside = beside(target);
        if matches!(step, Step::Write(..)) && fs::symlink_metadata(&beside).is_ok() {
            return Err(close::refusal(
                close::WRITE_REASON,
                &format!(
                    "{}: stands beside {}, where the close writes it anew; remove it and run the \
                     close again",
                    tree.named(&beside),
                    step_path(step)
                ),
            ));
        }
    }
    write_plan(&plan.steps, &targets)?;
    let mut out = io::stdout().lock();
    for line in plan.lines {
        let _ = out.write_all(&[line.as_slice(), b"\n"].concat());
    }
    let _ = out.flush();
    Ok(PASSED)
}

/// The bytes of the file at `relative` that the close reads, none where no file stands there; a
/// path that resolves outside the repository refuses (Q-12).
fn read_inside(tree: &Tree, relative: &str) -> Result<Option<Vec<u8>>, String> {
    let path = tree.path(relative);
    match tree.resolve_inside(&path, &|| outside(relative))? {
        Some(real) if real.is_file() => tree.read_bytes(&path),
        _ => Ok(None),
    }
}

/// The plan of the core's part of `--close`, from the README, `readme`, and the values the tree
/// gives it, or the core's refusal.
fn close_core(tree: &Tree, readme: Option<&[u8]>) -> Result<close::Plan, String> {
    let contributing = read_inside(tree, close::CONTRIBUTING)?;
    let config = read_inside(tree, setup::CONFIG)?;
    let mut listing = Vec::new();
    for dir in close::WORK {
        list_work(tree, dir.to_owned(), &mut listing)?;
    }
    let added = added_work(tree)?;
    close::plan(&close::Inputs {
        readme,
        contributing: contributing.as_deref(),
        config: config.as_deref(),
        added: added.as_deref(),
        listing: &listing,
    })
}

/// The entry at `relative` under `docs/plan` or `docs/backlog`, and each below it where it is a
/// directory, read without following a link, as `find` walks them. A directory is listed only
/// once it resolves inside the repository.
fn list_work(
    tree: &Tree,
    relative: String,
    listing: &mut Vec<(String, Kind)>,
) -> Result<(), String> {
    let path = tree.path(&relative);
    let Ok(meta) = fs::symlink_metadata(&path) else {
        return Ok(());
    };
    let kind = if meta.is_dir() {
        Kind::Dir
    } else if meta.is_file() {
        Kind::Regular
    } else {
        Kind::Other
    };
    listing.push((relative.clone(), kind));
    if kind == Kind::Dir {
        tree.resolve_inside(&path, &|| outside(&relative))?;
        for name in tree.list(&path)? {
            list_work(tree, format!("{relative}/{name}"), listing)?;
        }
    }
    Ok(())
}

/// Each path under `docs/plan` and `docs/backlog` that the first commit which added the setup
/// file added, as `git diff-tree` lists them, with whether something stands there that `-e` finds
/// and that is no directory; none where no commit holds the setup file, as `git log` finds none,
/// an unborn `HEAD` included. As the script's `git log ... 2>/dev/null | tail -n 1`, it takes the
/// last line `git log` printed, whatever its exit.
fn added_work(tree: &Tree) -> Result<Option<Vec<(String, bool)>>, String> {
    let (_, log) = git::status_and_output(
        &tree.root,
        &[
            "log",
            "--diff-filter=A",
            "--format=%H",
            "--",
            setup::SETUP_FILE,
        ],
    )?;
    let first = String::from_utf8_lossy(&log)
        .lines()
        .last()
        .map(str::to_owned);
    let Some(first) = first else {
        return Ok(None);
    };
    let mut args = vec![
        "diff-tree",
        "--root",
        "-r",
        "-z",
        "--no-commit-id",
        "--name-only",
        "--diff-filter=A",
        &first,
        "--",
    ];
    args.extend(close::WORK);
    let out = git::run_bytes(&tree.root, &args)?;
    let mut added = Vec::new();
    for path in out.split(|&b| b == 0).filter(|path| !path.is_empty()) {
        let Ok(path) = std::str::from_utf8(path) else {
            return Err(format!(
                "{}: a path the commit {first} added that is no UTF-8 — not decided",
                String::from_utf8_lossy(path)
            ));
        };
        let at = tree.path(path);
        let present = at.exists() && !fs::symlink_metadata(&at).is_ok_and(|meta| meta.is_dir());
        added.push((path.to_owned(), present));
    }
    Ok(Some(added))
}

/// The path from the root a step acts on.
fn step_path(step: &Step) -> &str {
    match step {
        Step::Remove(path) | Step::RemoveDir(path) => path,
        Step::Write(path, _) | Step::RemoveTree(path) => path,
    }
}

/// The plan of the close written, each step at its target, in order: a file or a link removed
/// where one stands, a file written whole at the path it resolves to, keeping its mode, an empty
/// directory removed, and a skill's directory removed with all below it, a link to it as a link.
/// A step that fails refuses the run, `write`, naming what was written before it and what is
/// left; nothing is restored.
fn write_plan(steps: &[Step], targets: &[PathBuf]) -> Result<(), String> {
    let mut done: Vec<&str> = Vec::new();
    for (at, (step, target)) in steps.iter().zip(targets).enumerate() {
        let found = fs::symlink_metadata(target);
        let written = match step {
            Step::Remove(_) => match found {
                Ok(meta) if !meta.is_dir() => fs::remove_file(target).map(|()| true),
                _ => Ok(false),
            },
            Step::Write(_, bytes) => write_file(target, bytes).map(|()| true),
            Step::RemoveDir(_) => fs::remove_dir(target).map(|()| true),
            Step::RemoveTree(_) => match found {
                Ok(meta) if meta.is_dir() => fs::remove_dir_all(target).map(|()| true),
                // A link to a directory, which Windows removes as a directory.
                Ok(_) => fs::remove_file(target)
                    .or_else(|_| fs::remove_dir(target))
                    .map(|()| true),
                Err(_) => Ok(false),
            },
        };
        match written {
            Ok(true) => done.push(step_path(step)),
            Ok(false) => {}
            Err(e) => {
                let names = |paths: Vec<&str>| {
                    if paths.is_empty() {
                        "nothing".to_owned()
                    } else {
                        paths.join(", ")
                    }
                };
                let left = names(steps[at..].iter().map(step_path).collect());
                return Err(close::refusal(
                    close::WRITE_REASON,
                    &format!(
                        "{}: {e}; written before it: {}; left: {left}; 'git restore -- <path>' \
                         brings back each path written",
                        step_path(step),
                        names(done)
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// The file written whole with the bytes, keeping its mode: written into a file beside it with
/// that mode, then renamed over it, so that a hard link to a file outside the tree carries no byte
/// out (Q-8), and a write that fails leaves the file as it was.
fn write_file(target: &Path, bytes: &[u8]) -> io::Result<()> {
    let mode = fs::symlink_metadata(target)?.permissions();
    let beside = beside(target);
    // Made anew, so that a file or a link already standing there is neither written through nor
    // removed (Q-8, Q-12): the write is refused instead.
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&beside)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::set_permissions(&beside, mode))
        .and_then(|()| fs::rename(&beside, target));
    drop(file);
    if written.is_err() {
        // Windows removes no file that is read-only, as the mode just set may make it.
        if let Ok(meta) = fs::symlink_metadata(&beside) {
            let mut writable = meta.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            writable.set_readonly(false);
            let _ = fs::set_permissions(&beside, writable);
        }
        let _ = fs::remove_file(&beside);
    }
    written
}

/// The file beside `target` that the close writes before it renames it over `target`.
fn beside(target: &Path) -> PathBuf {
    let mut beside = target.as_os_str().to_owned();
    beside.push(".nuc-tmp");
    PathBuf::from(beside)
}
