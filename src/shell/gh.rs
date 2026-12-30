//! The one process beside git and the checks of `nuc gate` that `nuc` starts: `gh`, for
//! `nuc sense repo-settings` alone (ARCH-rules-ported-gh-for-settings §12). It is found on the
//! absolute entries of the `PATH` alone, as the program of a declared check is, and no variable
//! names another; it runs from the root, with the environment `nuc` got but the variables
//! `git rev-parse --local-env-vars` names, its standard error discarded, and its standard output
//! read as data of the report (SEC-checks-and-gh-spawned-directly §12).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::gate::resolve;
use super::git;
use crate::sense::repo_settings::Answer;

/// The name of the program, the one `resolve` is asked for here.
const GH: &str = "gh";

/// How `gh` is started for a repository: its root and git's local variables, which it does not
/// get.
pub(super) struct Gh {
    root: PathBuf,
    unset: Vec<String>,
}

impl Gh {
    /// The start of `gh` from the root of the repository, or why git could not name its local
    /// variables; none, before git is asked, where no absolute entry of the `PATH` holds `gh`, so
    /// nothing is spawned then (SEC-checks-and-gh-spawned-directly §12).
    pub(super) fn new(root: &Path) -> Option<Result<Self, String>> {
        resolve(GH)?;
        Some(
            git::run(root, &["rev-parse", "--local-env-vars"]).map(|vars| Self {
                root: root.to_path_buf(),
                unset: vars.lines().map(str::to_owned).collect(),
            }),
        )
    }

    /// What `gh` answered for `args`, none where no absolute entry of the `PATH` holds it. A `gh`
    /// that could not be started answers nothing and fails, as the script's command substitution
    /// reads it.
    pub(super) fn ask(&self, args: &[&str]) -> Option<Answer> {
        let gh = resolve(GH)?;
        let mut command = Command::new(&gh);
        command
            .args(args)
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for name in &self.unset {
            command.env_remove(name);
        }
        Some(match command.output() {
            Ok(output) => Answer {
                out: output.stdout,
                ok: output.status.success(),
            },
            Err(_) => Answer::default(),
        })
    }
}
