//! `nuc setup --open|--close [--repo <path>]`: the shell of the template setup's two acts
//! (API-setup-reads-the-repository-itself). It finds the repository, refuses a tree that still
//! ships either setup script before it reads anything else, reads what each part decides from, runs
//! the rules of `nuc check` in-process on a view of the tree without the setup file, and prints the
//! core's part, then the GitHub adapter's where the tree holds `.github/`.

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::format::Format;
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
    // (API-setup-reads-the-repository-itself §2): a link counts, whatever it points at.
    let present: Vec<&str> = [setup::SCRIPT, github::SCRIPT]
        .into_iter()
        .filter(|script| fs::symlink_metadata(root.join(script)).is_ok())
        .collect();
    if let Some(refusal) = setup::refused(arguments.mode, &present) {
        return Err(refusal);
    }
    match arguments.mode {
        Mode::Open => open(root),
        // The close is tickets 08 and 09 of the plan port-template-bash: until it is built, a
        // tree without the scripts gets the usage error, exit 2, and nothing is read or written.
        Mode::Close => Err(format!(
            "{} — this nuc does not close a setup yet",
            setup::USAGE
        )),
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
