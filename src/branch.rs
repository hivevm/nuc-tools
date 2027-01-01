//! The subcommands of `nuc branch`, each the port of one of the template's git workflow scripts
//! (API-command-line-explains-clauses). Each is a core that asks and acts only through a
//! trait of its own, which the shell alone implements (ARCH-branch-cores-act-through-shell): it
//! calls the questions and the steps in the order its script takes them, and returns the lines of
//! the standard output and the end of the run. It reads no file, spawns no process, and prints
//! nothing.

pub mod claim;
pub mod drop;
pub mod handoff;
pub mod ready;

use std::fmt;

use crate::config::Version;
use crate::placement::{self, Placed};

/// A subcommand `nuc branch` knows: its name, the script it ports, the label that opens each line
/// the script prints, and the reasons of its refusals, each the end of a key
/// `branch/<name>:<reason>`.
pub struct Command {
    pub name: &'static str,
    pub script: &'static str,
    pub label: &'static str,
    pub reasons: &'static [&'static str],
}

/// Every subcommand `nuc branch` knows.
pub const ALL: &[Command] = &[
    claim::COMMAND,
    drop::COMMAND,
    ready::COMMAND,
    handoff::COMMAND,
];

/// The reason a subcommand refuses with where the tree's release is before the earliest whose
/// script it acts as: one without the script, or one whose script does what the subcommand does
/// not.
pub const RELEASE: &str = "release";

/// The reason every subcommand refuses a tree below the floor with (API-floor-at-v0-19-0 §1).
pub const FLOOR: &str = placement::FLOOR;

/// The reason a subcommand refuses with where an active filter covers a path it would write.
pub const FILTER: &str = "filter";

/// The reason a subcommand refuses with where the caller's environment names a filter or a diff
/// driver that the git of `nuc` does not see, but the bash's git would run on the status it decides
/// on (SEC-repository-commands-neutralized-in-submodules).
pub const ENVIRONMENT: &str = "environment";

/// The reason a subcommand refuses with where a submodule is checked out, whose own configuration
/// a git of the subcommand would run in it.
pub const SUBMODULE: &str = "submodule";

/// The reason a subcommand refuses with where the remote's URL names a transport it does not allow
/// (SEC-git-transport-on-users-route).
pub const TRANSPORT: &str = "transport";

/// The reason a subcommand refuses with where git answers a question otherwise than the script
/// reads it.
pub const GIT: &str = "git";

/// The reason a subcommand refuses with where the repository's own configuration names the
/// program that would sign a commit it writes.
pub const SIGN: &str = "sign";

/// The reason a subcommand refuses with where git knows no committer for a commit it writes, under
/// the environment `nuc` passes.
pub const IDENTITY: &str = "identity";

/// A subcommand that cannot decide the repository: the reason its key ends in, and why. It ends the
/// run with exit 2, before the step it guards.
#[derive(Debug, PartialEq, Eq)]
pub struct Refusal {
    pub command: &'static str,
    pub reason: &'static str,
    pub message: String,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} — not decided [branch/{}:{}]",
            self.message, self.command, self.reason
        )
    }
}

/// How a run of a subcommand ends.
#[derive(Debug, PartialEq, Eq)]
pub enum End {
    /// Done: exit 0.
    Done,
    /// Refused, or a step stopped, as the script refuses, with its message: exit 1.
    Refused(String),
    /// Stopped before the run, with the script's own line after its label: exit 1.
    Stopped(String),
    /// Another session was first, as the claim script says, with its message: exit 3, where the
    /// script exits 2.
    Taken(String),
    /// Not decided, a refusal of `nuc`'s own: exit 2.
    NotDecided(Refusal),
}

/// What a run returns: the lines of the standard output, in order, and how it ends.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub lines: Vec<String>,
    pub end: End,
}

/// The subcommand of that name, if `nuc branch` knows it.
pub fn find(name: &str) -> Option<&'static Command> {
    ALL.iter().find(|command| command.name == name)
}

/// The release a subcommand acts as, where `placement::acted_as` places the tree, `runner` where
/// `scripts/check-all.sh` is a file in it; refused below the floor, a tree with the runner
/// included (API-floor-at-v0-19-0 §1).
pub fn release(command: &Command, placed: &Placed, runner: bool) -> Result<Version, Refusal> {
    if let Some(message) = placement::below_floor(placed, runner) {
        return Err(Refusal {
            command: command.name,
            reason: FLOOR,
            message,
        });
    }
    let since = crate::rules::EARLIEST;
    placement::acted_as(placed, since).map_err(|release| Refusal {
        command: command.name,
        reason: RELEASE,
        message: format!(
            "the tree carries template release v{release}, before v{since}, the earliest whose {} \
             nuc acts as",
            command.script
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every subcommand refuses a tree below the floor, one with the runner included, with the
    /// reason `floor` and naming `nuc` 0.16.15; a tree that names no release acts as the newest.
    /// Verifies: API-floor-at-v0-19-0
    #[test]
    fn a_release_before_the_floor_is_refused_and_none_acts_as_the_newest() {
        for command in ALL {
            for (placed, runner) in [
                (Placed::Before(Version(0, 18, 0)), false),
                (Placed::Before(Version(0, 15, 2)), false),
                (Placed::At(crate::rules::EARLIEST), true),
            ] {
                let refusal = release(command, &placed, runner).expect_err("below the floor");
                assert!(
                    refusal
                        .message
                        .contains("nuc 0.16.15 takes the tree up to v0.19.0"),
                    "{refusal}"
                );
                assert_eq!(refusal.reason, placement::FLOOR);
                let key = format!("[branch/{}:floor]", command.name);
                assert!(refusal.to_string().ends_with(&key), "{refusal}");
            }
        }
        let newest = placement::newest();
        assert_eq!(release(&drop::COMMAND, &Placed::NoLine, false), Ok(newest));
        assert_eq!(
            release(&drop::COMMAND, &Placed::Unreleased, false),
            Ok(newest)
        );
    }

    #[test]
    fn every_subcommand_is_found_by_its_name() {
        assert!(find("drop").is_some());
        assert!(find("ready").is_some());
        assert!(find("claim").is_some());
        assert!(find("merge").is_none());
    }
}
