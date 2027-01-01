//! The sensors `nuc sense` ports from the template (API-sensors-revision-due-departs): each
//! a function of the values the shell gathered, or of the answers to a trait only the shell
//! implements where its bash reads by each answer, which returns its report, the bytes the bash
//! sensor of the tree's release writes on the standard output, or a refusal. A sensor reads no file
//! and runs no process; the shell reads, prints, and exits (API-command-line-explains-clauses).

pub mod action_refs;
pub mod adr_text;
pub mod backlog;
pub mod binding_adrs;
pub mod change;
pub mod citations;
pub mod plain_rules;
pub mod plan_frontier;
pub mod release_notes;
pub mod repo_settings;
pub mod review_binding;
pub mod revision_due;
pub mod rule_load;
pub mod tests_kept;
pub mod work_measures;

use std::fmt;

use crate::config::Version;
use crate::placement::{self, Placed};

/// A sensor `nuc sense` knows: its name, the part of the script's name after `sensor-` and before
/// `.sh`; the release it reports from, the earliest release `nuc` decides on (API-floor-at-v0-19-0
/// §1), or a later one where the bash before it needs more than git
/// (API-sensors-revision-due-departs); the releases after the first from which it reports as
/// their bash does and the one before did not, which `tests/releases.tsv` names; and the reasons of
/// its refusals, each the end of a key `sense/<name>:<reason>`. Its `explain` is what
/// `nuc explain <name>` writes: what the sensor reads and what it reports, and what its `--require`
/// fails on where it takes the option (API-command-line-explains-clauses).
pub struct Sensor {
    pub name: &'static str,
    pub explain: &'static str,
    /// The clauses it decides, each `<ADR> §n`, or an ADR as a whole: what `nuc explain <ADR>
    /// [§n]` lists it under (API-command-line-explains-clauses §10).
    pub decides: &'static [&'static str],
    pub since: Version,
    pub changes: &'static [Version],
    pub reasons: &'static [&'static str],
}

/// Every sensor `nuc sense` knows. Of the template's sensors that need a process other than git,
/// or the network, only the repository settings sensor is one of them, which asks `gh`
/// (API-sensors-revision-due-departs).
pub const ALL: &[Sensor] = &[
    action_refs::SENSOR,
    adr_text::SENSOR,
    backlog::SENSOR,
    binding_adrs::SENSOR,
    citations::SENSOR,
    plain_rules::SENSOR,
    plan_frontier::SENSOR,
    release_notes::SENSOR,
    repo_settings::SENSOR,
    review_binding::SENSOR,
    revision_due::SENSOR,
    rule_load::SENSOR,
    tests_kept::SENSOR,
    work_measures::SENSOR,
];

/// The sensors of `nuc`'s own, which no template release ships: they run no bash, have no parity
/// row, report from the floor on, and have no key `[sense/<name>:release]`
/// (API-sensors-revision-due-departs).
pub const OWN: &[&str] = &[adr_text::SENSOR.name, citations::SENSOR.name];

/// The key of a name `nuc sense` does not know.
pub const UNKNOWN: &str = "sense/unknown:name";

/// The reason every sensor refuses a tree whose release has no such sensor with.
pub const RELEASE: &str = "release";

/// A sensor that cannot decide the tree: the reason its key ends in, and why.
#[derive(Debug, PartialEq, Eq)]
pub struct Refusal {
    pub sensor: &'static str,
    pub reason: &'static str,
    pub message: String,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} — not decided [sense/{}:{}]",
            self.message, self.sensor, self.reason
        )
    }
}

/// The sensor of that name, if `nuc sense` knows it.
pub fn find(name: &str) -> Option<&'static Sensor> {
    ALL.iter().find(|sensor| sensor.name == name)
}

/// The reason every sensor refuses a tree below the floor with (API-floor-at-v0-19-0 §1).
pub const FLOOR: &str = placement::FLOOR;

/// The refusal of the floor for `sensor` on a tree as `placed`, `runner` where
/// `scripts/check-all.sh` is a file in it (API-floor-at-v0-19-0 §1).
pub fn floor(sensor: &Sensor, placed: &Placed, runner: bool) -> Result<(), Refusal> {
    placement::below_floor(placed, runner).map_or(Ok(()), |message| {
        Err(Refusal {
            sensor: sensor.name,
            reason: FLOOR,
            message,
        })
    })
}

/// The release a sensor reports as, where `placement::acted_as` places the tree, `runner` where
/// `scripts/check-all.sh` is a file in it; refused below the floor, a tree with the runner
/// included (API-floor-at-v0-19-0 §1), and below the sensor's first release
/// (API-sensors-revision-due-departs).
pub fn release(sensor: &Sensor, placed: &Placed, runner: bool) -> Result<Version, Refusal> {
    floor(sensor, placed, runner)?;
    let since = sensor.since;
    placement::acted_as(placed, since).map_err(|release| Refusal {
        sensor: sensor.name,
        reason: RELEASE,
        message: format!(
            "the tree carries template release v{release}, before v{since}, the earliest whose \
             sensor-{}.sh nuc reports as",
            sensor.name
        ),
    })
}

/// The positional arguments a sensor reads, at most `most` of those left once it read its own
/// options, or none where `nuc sense` refuses them: one rule for every sensor that takes a base and
/// a head refuses an argument that reads as an option, wherever it stands, and an argument past
/// `most`, as the bash refuses them (API-sensors-revision-due-departs).
pub fn positional<'a, 'b>(rest: &'b [&'a str], most: usize) -> Option<&'b [&'a str]> {
    if rest.iter().any(|arg| arg.starts_with('-')) || rest.len() > most {
        return None;
    }
    Some(rest)
}

/// Whether `nuc sense <name>` takes these arguments, which its shell reads alike: an optional
/// `--require` and `major-tag` or `sha` and the options of `nuc`'s own for `action-refs`, an
/// optional `--require` and the positional arguments for `adr-text` and `plain-rules`, the own
/// options of `binding-adrs` and of `review-binding`, whose `--require` stands first, the
/// positional arguments for `tests-kept`, an optional `--since <tag>` for `release-notes`, and
/// none for the rest, `rule-load` among them.
/// `nuc gate` runs a sensor in-process only where it does (API-gate-runs-lists-at-floor §1);
/// `--root`, which the bash takes, is no such argument.
pub fn takes(name: &str, args: &[&str]) -> bool {
    match name {
        "action-refs" => action_refs::parse(args).is_ok(),
        "adr-text" | "plain-rules" => {
            let rest = args.strip_prefix(&["--require"][..]).unwrap_or(args);
            positional(rest, 2).is_some()
        }
        "binding-adrs" => binding_adrs::parse(args).is_some(),
        "review-binding" => review_binding::parse(args).is_some(),
        "tests-kept" => positional(args, 2).is_some(),
        "release-notes" => release_notes::parse(args).is_some(),
        "backlog" | "citations" | "plan-frontier" | "repo-settings" | "revision-due"
        | "rule-load" | "work-measures" => args.is_empty(),
        _ => false,
    }
}

/// The reason every sensor refuses with where the caller's environment names a command git would
/// run on a diff, a filtered file, or a hash of the working tree, which `nuc`'s git does not see
/// (SEC-repository-commands-neutralized-in-submodules).
pub const ENVIRONMENT: &str = "environment";

/// The reason of a sensor that meets a hunk's head whose number, or awk's sum of its numbers, runs
/// past 2^53, which awk's double does not hold exactly: git writes none, and nuc does not decide
/// one.
pub const HUNK: &str = "hunk";

/// The refusal of the sensor for a hunk's head whose number awk reads inexactly.
pub fn hunk_refusal(sensor: &'static str) -> impl Fn(crate::bash::Overflow) -> Refusal {
    move |_| Refusal {
        sensor,
        reason: HUNK,
        message: "a hunk's head whose number, or a sum of its numbers, runs past 2^53, which awk \
                  reads inexactly"
            .to_owned(),
    }
}

/// The reason of a sensor that refuses a path whose diff the bash's git reads through a driver of
/// the repository (SEC-repository-commands-neutralized-in-submodules).
pub const DRIVER: &str = "driver";

/// The first submodule whose commit a patch of `git diff` moves, adds, or deletes, by the mode
/// `160000` of its header, named by its path on the new side, or the old where it is deleted.
pub fn moved_submodule(diff: &[u8]) -> Option<Vec<u8>> {
    let mut gitlink = false;
    let mut old: &[u8] = b"";
    for line in diff.split(|&b| b == b'\n') {
        if line.starts_with(b"diff --git ") {
            gitlink = false;
        } else if (line.starts_with(b"index ")
            || line.starts_with(b"new file mode ")
            || line.starts_with(b"deleted file mode ")
            || line.starts_with(b"old mode ")
            || line.starts_with(b"new mode "))
            && line.ends_with(b" 160000")
        {
            gitlink = true;
        } else if let Some(path) = line.strip_prefix(b"--- ") {
            old = path.strip_prefix(b"a/").unwrap_or(path);
        } else if let Some(path) = line.strip_prefix(b"+++ ")
            && gitlink
        {
            let new = path.strip_prefix(b"b/").unwrap_or(path);
            return Some(if new == b"/dev/null" { old } else { new }.to_vec());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moved_submodule_is_named_by_its_path() {
        let moved = b"diff --git a/sm b/sm\nindex 1111111..2222222 160000\n--- a/sm\n+++ b/sm\n@@ -1 +1 @@\n-Subproject commit 1\n+Subproject commit 2\n";
        assert_eq!(moved_submodule(moved), Some(b"sm".to_vec()));
        let deleted = b"diff --git a/f b/f\nindex 1..2 100644\n--- a/f\n+++ b/f\ndiff --git a/sm b/sm\ndeleted file mode 160000\nindex 1..0\n--- a/sm\n+++ /dev/null\n";
        assert_eq!(moved_submodule(deleted), Some(b"sm".to_vec()));
        assert_eq!(
            moved_submodule(
                b"diff --git a/f b/f\nindex 1..2 100644\n--- a/f\n+++ b/f\n+x 160000\n"
            ),
            None
        );
    }

    /// Every sensor refuses a tree below the floor, one with the runner included, with the reason
    /// `floor` and naming `nuc` 0.16.15; a tree that names no release reads as the newest.
    /// Verifies: API-floor-at-v0-19-0
    #[test]
    fn a_release_before_the_floor_is_refused_and_none_reads_as_the_newest() {
        let sensor = &revision_due::SENSOR;
        let newest = placement::newest();
        let earliest = crate::rules::EARLIEST;
        assert_eq!(release(sensor, &Placed::NoLine, false), Ok(newest));
        assert_eq!(release(sensor, &Placed::Unreleased, false), Ok(newest));
        assert_eq!(release(sensor, &Placed::At(earliest), false), Ok(earliest));
        for sensor in ALL {
            for (placed, runner) in [
                (Placed::Before(Version(0, 18, 0)), false),
                (Placed::Before(Version(0, 15, 2)), false),
                (Placed::At(earliest), true),
                (Placed::Unreleased, true),
            ] {
                let refusal = release(sensor, &placed, runner).unwrap_err();
                assert_eq!(refusal.reason, FLOOR);
                let refusal = refusal.to_string();
                assert!(
                    refusal.contains("nuc 0.16.15 takes the tree up to v0.19.0"),
                    "{refusal}"
                );
                assert!(
                    refusal.ends_with(&format!("[sense/{}:floor]", sensor.name)),
                    "{refusal}"
                );
            }
            assert_eq!(
                release(sensor, &Placed::At(sensor.since), false),
                Ok(sensor.since)
            );
        }
    }

    /// A sensor reports from the earliest release `nuc` decides, or from a later one at which its
    /// report changed.
    #[test]
    fn a_later_first_release_is_one_the_report_changed_at() {
        for sensor in ALL {
            assert!(
                sensor.since == crate::rules::EARLIEST || sensor.changes.contains(&sensor.since),
                "{}",
                sensor.name
            );
        }
    }

    #[test]
    fn every_reason_is_one_word_and_names_are_unique() {
        for sensor in ALL {
            assert_eq!(ALL.iter().filter(|s| s.name == sensor.name).count(), 1);
            let own = OWN.contains(&sensor.name);
            assert_eq!(sensor.reasons.contains(&RELEASE), !own, "{}", sensor.name);
            assert!(
                !own || sensor.since == crate::rules::EARLIEST,
                "{}",
                sensor.name
            );
            // The repository settings sensor reads no diff of git, so the environment refuses
            // nothing of it (API-sensors-revision-due-departs).
            let diffs = sensor.name != repo_settings::SENSOR.name;
            assert_eq!(
                sensor.reasons.contains(&ENVIRONMENT),
                diffs,
                "{}",
                sensor.name
            );
            for reason in sensor.reasons {
                assert!(reason.bytes().all(|b| b.is_ascii_lowercase()), "{reason}");
            }
        }
    }

    #[test]
    fn an_option_and_an_extra_argument_are_refused() {
        assert_eq!(positional(&["a", "b"], 2), Some(&["a", "b"][..]));
        assert_eq!(positional(&["a"], 2), Some(&["a"][..]));
        assert_eq!(positional(&["a", "b", "c"], 2), None);
        assert_eq!(positional(&["a"], 0), None);
        assert_eq!(positional(&[], 0), Some(&[][..]));
        assert_eq!(positional(&["a", "b", "--x"], 2), None);
        assert_eq!(positional(&["-x"], 2), None);
    }

    #[test]
    fn a_sensor_takes_the_arguments_its_shell_reads_and_every_sensor_is_named() {
        for (name, args, takes) in [
            ("action-refs", &[][..], true),
            ("action-refs", &["--require", "sha"], true),
            ("action-refs", &["--require", "-x"], false),
            ("action-refs", &["--require", "tag"], false),
            ("action-refs", &["--require"], false),
            ("adr-text", &["--require", "main", "HEAD"], true),
            ("adr-text", &["main", "--require"], false),
            ("adr-text", &["a", "b", "c"], false),
            ("adr-text", &["--root", "."], false),
            ("action-refs", &["--files", "a", "--require", "sha"], true),
            ("action-refs", &["--require", "sha", "--dependabot"], true),
            ("action-refs", &["--dependabot"], false),
            ("plain-rules", &["--require"], true),
            ("plain-rules", &["--require", "main", "HEAD"], true),
            ("plain-rules", &["main", "--require"], false),
            ("binding-adrs", &["--sections"], true),
            ("review-binding", &[], true),
            ("review-binding", &["--root", "."], false),
            ("review-binding", &["--hand-off"], false),
            ("review-binding", &["--require", "main", "HEAD"], true),
            ("review-binding", &["main", "--require"], false),
            ("tests-kept", &["main", "HEAD"], true),
            ("tests-kept", &["a", "b", "c"], false),
            ("backlog", &[], true),
            ("backlog", &["x"], false),
            ("citations", &[], true),
            ("citations", &["--require"], false),
            ("work-measures", &[], true),
            ("work-measures", &["x"], false),
            ("rule-load", &[], true),
            ("rule-load", &["--sections"], false),
            ("release-notes", &["--since", "v1"], true),
            ("release-notes", &["--since"], false),
            ("repo-settings", &[], true),
            ("repo-settings", &["--require"], false),
        ] {
            assert_eq!(super::takes(name, args), takes, "{name} {args:?}");
        }
        for sensor in ALL {
            assert!(super::takes(sensor.name, &[]), "{}", sensor.name);
        }
    }
}
