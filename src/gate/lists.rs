//! The lists of checks `nuc` carries, one for each template release it knows that ships no
//! `scripts/check-all.sh`, and which list a run takes: the runner's of the tree, or one of these
//! (API-gate-runs-runner-lists §1, §13). An entry runs in-process, without a script, a blob, or
//! bash. The lists are a parameter of each function here; the binary hands over [`LISTS`] alone,
//! and no option or variable names another, since a caller could then choose what the gate runs.

use super::{Check, How, Labelled, NO_PULL_REQUEST, Port, Verdict, judged, port_of};
use crate::catalogue::Catalogue;
use crate::config::{self, Version};
use crate::placement::Placed;
use crate::runner::{RUNNER, Range, Word};

/// One check of a list `nuc` carries: the label the last runner gave it, the port that runs it,
/// and the arguments of its line, the plain ones first and then the range word. They count for a
/// sensor alone: a check of rules takes none, and the fixups check takes the whole range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub label: &'static str,
    pub port: Port,
    pub args: &'static [&'static str],
    pub range: Option<Word>,
}

impl Labelled for Entry {
    fn label(&self) -> &str {
        self.label
    }

    fn place(&self) -> String {
        "an entry of the list nuc carries".to_owned()
    }
}

/// The list of a template release that ships no runner, its entries in the order they run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct List<'a> {
    pub release: Version,
    pub entries: &'a [Entry],
}

/// The lists this `nuc` carries, one for each release it knows that ships no runner.
pub const LISTS: &[List<'static>] = &[List {
    release: Version(0, 15, 0),
    entries: V0_15_0,
}];

/// The first release of `nuc` that carries the list of each release in [`LISTS`], which a
/// `nuc.toml` of a tree held to it names in `minimum` at least.
const CARRIED_SINCE: &[(Version, Version)] = &[(Version(0, 15, 0), Version(0, 12, 0))];

/// The first release of `nuc` that carries the list a tree of `release` is held to, none where
/// `nuc` carries none for it.
pub fn carried_since(release: Version) -> Option<Version> {
    let list = list_for(release)?;
    CARRIED_SINCE
        .iter()
        .find(|(of, _)| *of == list.release)
        .map(|(_, since)| *since)
}

/// The label of the entry that runs `shell/mode`, which the last runner ran in its shell lint.
pub const MODES: &str = "Script modes";

/// The label of the entry that runs `comments/width`, which no runner ran
/// (API-rule-comments-width §8).
pub const COMMENTS: &str = "Comment line width";

/// An entry of `script` under `label`, by the table of the scripts `nuc gate` ports.
const fn entry(label: &'static str, script: &str) -> Entry {
    Entry {
        label,
        port: port_of(script),
        args: &[],
        range: None,
    }
}

/// The entry of `script` under `label` whose line ends in the range word `word`.
const fn ranged(label: &'static str, script: &str, word: Word) -> Entry {
    Entry {
        range: Some(word),
        ..entry(label, script)
    }
}

/// The list of template release v0.15.0, the first that ships no `scripts/`: the checks of the
/// last runner, the one of the template's `main` at the commit the parity corpus pins, each under
/// that runner's label and in its order, `shell/mode` in an entry of its own
/// (API-gate-runs-runner-lists §13, TEST-parity-runs-as-declared-check), and `comments/width`,
/// which ports no check of the runner, in one of its own (API-rule-comments-width §8).
const V0_15_0: &[Entry] = &[
    entry("Documentation consistency", "scripts/check-docs.sh"),
    entry("Budget check", "scripts/check-budget.sh"),
    entry("Boundary check", "scripts/check-boundary.sh"),
    entry("Traceability", "scripts/check-traceability.sh"),
    entry("Dev Container", "scripts/check-devcontainer.sh"),
    ranged(
        "Tests-kept sensor",
        "scripts/sensor-tests-kept.sh",
        Word::Base,
    ),
    ranged(
        "Binding ADRs sensor",
        "scripts/sensor-binding-adrs.sh",
        Word::Base,
    ),
    Entry {
        args: &["--require"],
        ..ranged(
            "Plain rules check",
            "scripts/sensor-plain-rules.sh",
            Word::Base,
        )
    },
    ranged("Fixups check", "scripts/check-fixups.sh", Word::Fixups),
    entry("Revision-due sensor", "scripts/sensor-revision-due.sh"),
    entry("Plan frontier sensor", "scripts/sensor-plan-frontier.sh"),
    entry("Backlog sensor", "scripts/sensor-backlog.sh"),
    ranged(
        "Review binding sensor",
        "scripts/sensor-review-binding.sh",
        Word::Review,
    ),
    entry("Work measures sensor", "scripts/sensor-work-measures.sh"),
    entry("Release notes sensor", "scripts/sensor-release-notes.sh"),
    entry("Rule load sensor", "scripts/sensor-rule-load.sh"),
    entry("Hooks pin", "scripts/check-hooks.sh"),
    Entry {
        label: MODES,
        port: Port::Rules(&["shell/mode"]),
        args: &[],
        range: None,
    },
    Entry {
        label: COMMENTS,
        port: Port::Rules(&["comments/width"]),
        args: &[],
        range: None,
    },
    entry(
        "github: check-github.sh",
        "scripts/host/github/check-github.sh",
    ),
    entry(
        "github: sensor-action-refs.sh",
        "scripts/host/github/sensor-action-refs.sh",
    ),
];

/// Where a run takes its list from.
#[derive(Debug, PartialEq, Eq)]
pub enum Source<'a, R> {
    /// The runner of the tree, as the shell read it.
    Runner(R),
    /// A list `nuc` carries.
    Own(List<'a>),
}

/// The releases `nuc` knows: each it carries blobs for, which ships a runner, and each it carries a
/// list for, which ships none (API-gate-runs-runner-lists §13).
fn known(catalogue: &Catalogue<'_>, lists: &[List<'_>]) -> impl Iterator<Item = Version> {
    let carried = catalogue.lines().map(|(release, _, _, _)| release);
    carried.chain(lists.iter().map(|list| list.release))
}

/// The release a tree of `release` is read as: the latest `nuc` knows at or before it, none before
/// the first.
fn read_as(catalogue: &Catalogue<'_>, lists: &[List<'_>], release: Version) -> Option<Version> {
    crate::placement::compared(known(catalogue, lists), release)
}

/// The release a tree as `placed` is read as, `runner` where a runner lies in it: for a release the
/// README names, the latest `nuc` knows at or before it, none before the first; for `unreleased`
/// without a runner, the newest; none otherwise. `nuc gate`, the rules, the sensors, and
/// `nuc upgrade` each read a tree by it (API-gate-runs-runner-lists §13,
/// API-rules-read-list-without-scripts §1).
fn placed_as(
    catalogue: &Catalogue<'_>,
    lists: &[List<'_>],
    placed: &Placed,
    runner: bool,
) -> Option<Version> {
    match (placed, runner) {
        (Placed::At(release) | Placed::Before(release), _) => read_as(catalogue, lists, *release),
        (Placed::Unreleased, false) => known(catalogue, lists).max(),
        _ => None,
    }
}

/// The list `nuc` carries that a tree as `placed` is held to, `runner` where a runner lies in it:
/// the list of the release it is read as, where it has no runner and that release ships none
/// (API-rules-read-list-without-scripts §1). A tree with a runner is read as its bash reads it.
pub fn held_in<'a>(
    catalogue: &Catalogue<'_>,
    lists: &[List<'a>],
    placed: &Placed,
    runner: bool,
) -> Option<List<'a>> {
    if runner {
        return None;
    }
    let at = placed_as(catalogue, lists, placed, runner)?;
    lists.iter().find(|list| list.release == at).copied()
}

/// [`held_in`] of the releases this `nuc` knows: the catalogue of the template and [`LISTS`].
pub fn held_to(placed: &Placed, runner: bool) -> Option<List<'static>> {
    held_in(&crate::catalogue::TEMPLATE, LISTS, placed, runner)
}

/// The list `nuc` carries for a tree of `release` without a runner, of the release it is read as;
/// none where that release ships a runner.
pub fn list_for(release: Version) -> Option<List<'static>> {
    held_to(&Placed::At(release), false)
}

/// Whether the README names a release `nuc` knows to ship a runner: one no newer than the newest
/// it knows, read as a release without a list. A hook without a runner passes its check there, and
/// answers it on any other tree (API-hook-checks-without-runner).
pub fn ships_runner(catalogue: &Catalogue<'_>, lists: &[List<'_>], placed: &Placed) -> bool {
    match placed {
        Placed::At(release) | Placed::Before(release) => {
            known(catalogue, lists).any(|known| known >= *release)
                && held_in(catalogue, lists, placed, false).is_none()
        }
        Placed::Unreleased
        | Placed::NoLine
        | Placed::Unplaceable(_)
        | Placed::NoReadme
        | Placed::Unreadable => false,
    }
}

/// Where a run takes its list from, for the tree as `placed` with the `runner` that lies in it.
///
/// The README's release decides, read as the latest release `nuc` knows at or before it: one of
/// `catalogue`, which ships a runner, or one of `lists`, which ships none. A release before the
/// first ships one. For `unreleased`, a runner in the tree is read, and without one the newest
/// release counts. For a README that names no release, a runner in the tree is read as well. A
/// tree whose runner is missing where its release ships one, or lies there where it ships none,
/// is not decided, and neither is one without a runner that names no release
/// (API-gate-runs-runner-lists §13).
pub fn source<'a, R>(
    catalogue: &Catalogue<'_>,
    lists: &[List<'a>],
    placed: &Placed,
    runner: Option<R>,
) -> Result<Source<'a, R>, String> {
    let known = || known(catalogue, lists);
    let named = match placed {
        Placed::At(release) | Placed::Before(release) => {
            format!("names template release v{release}")
        }
        Placed::Unreleased => "names 'unreleased'".to_owned(),
        Placed::NoLine => "names no template release".to_owned(),
        Placed::Unplaceable(tag) => format!("names {tag}, which nuc cannot place"),
        Placed::NoReadme => "is missing".to_owned(),
        Placed::Unreadable => "cannot be read".to_owned(),
    };
    let at = match (placed, &runner) {
        (Placed::At(_) | Placed::Before(_) | Placed::Unreleased, _) => {
            placed_as(catalogue, lists, placed, runner.is_some())
        }
        (_, Some(_)) => None,
        (_, None) => {
            return Err(format!(
                "{RUNNER}: not found, and README.md {named}, so nuc gate has no list of checks to \
                 run — not decided"
            ));
        }
    };
    let list = at.and_then(|at| lists.iter().find(|list| list.release == at));
    let read_as = at
        .filter(|at| !matches!(placed, Placed::At(release) if release == at))
        .map(|at| format!(", which nuc reads as v{at}"))
        .unwrap_or_default();
    match (list, runner) {
        (None, Some(runner)) => Ok(Source::Runner(runner)),
        (Some(list), None) => Ok(Source::Own(*list)),
        (None, None) => {
            // A newer `nuc` may carry the list of a release past every one this one knows.
            let newer = match placed {
                Placed::At(release) if known().all(|known| known < *release) => format!(
                    ", or, where v{release} ships none, update to a nuc that carries its list: {}",
                    config::INSTALL
                ),
                _ => String::new(),
            };
            Err(format!(
                "{RUNNER}: not found, and README.md {named}{read_as}, a release that ships it, so \
                 nuc gate has no list of checks to run; restore it{newer} — not decided"
            ))
        }
        (Some(_), Some(_)) => Err(format!(
            "{RUNNER}: README.md {named}{read_as}, a release that ships none, and nuc gate drops \
             no check of a runner unseen; declare the checks of the project's own in nuc.toml and \
             remove it — not decided"
        )),
    }
}

impl List<'_> {
    /// The plan of the list, each entry in its order and in-process. An entry of rules runs those
    /// `turned_on` holds and names the others; without any it is skipped. Where `nuc.toml` cannot
    /// be read, `turned_on` is none, and the entry runs whole and fails on the file. The `range`
    /// of a pull request fills the words of the sensors and the fixups check, as the runner's
    /// arrays do; one with an empty target is no pull request
    /// (API-gate-runs-runner-lists §13, §14).
    pub fn plan(&self, turned_on: Option<&[String]>, range: Option<&Range<'_>>) -> Vec<Check> {
        let range = range.filter(|range| range.is_pull_request());
        self.entries
            .iter()
            .map(|entry| Check {
                label: entry.label.to_owned(),
                how: match entry.port {
                    Port::Rules(rules) => ruled(rules, turned_on),
                    Port::Sensor { name } => How::Sense(name, entry.args_in(range)),
                    Port::Fixups => range.map_or(How::Pass(NO_PULL_REQUEST), |range| {
                        judged(range.target, range.base, range.head)
                    }),
                },
                sensor: matches!(entry.port, Port::Sensor { .. })
                    && !entry.args.contains(&"--require"),
            })
            .collect()
    }
}

impl Entry {
    /// The arguments of a sensor's entry: its own, then those its range word passes.
    fn args_in(&self, range: Option<&Range<'_>>) -> Vec<String> {
        let ranged = self
            .range
            .zip(range)
            .map(|(word, range)| range.of_word(word));
        let own = self.args.iter().map(|arg| (*arg).to_owned());
        own.chain(ranged.unwrap_or_default()).collect()
    }
}

/// How an entry of `rules` runs under the rules `nuc.toml` turns on, none where it cannot be read.
fn ruled(rules: &[&'static str], turned_on: Option<&[String]>) -> How {
    let is_on = |id: &&'static str| turned_on.is_none_or(|on| on.iter().any(|on| on == id));
    let (on, off): (Vec<_>, Vec<_>) = rules.iter().copied().partition(is_on);
    match (on.is_empty(), off.is_empty()) {
        (_, true) => How::InProcess(on),
        (true, false) => How::Off(off),
        (false, false) => How::Partly { rules: on, off },
    }
}

/// What an entry prints all of whose rules `nuc.toml` leaves off.
pub fn skipped_off(off: &[&str]) -> String {
    format!("skipped — {}\n", left_off(off))
}

/// The verdict with the rules `nuc.toml` leaves off named at the end of its last line, the one the
/// report shows of a check that passed.
pub fn naming_off(verdict: Verdict, off: &[&str]) -> Verdict {
    let named = |mut printed: Vec<u8>| {
        if printed.ends_with(b"\n") {
            printed.pop();
        }
        printed.extend_from_slice(format!(" — {}\n", left_off(off)).as_bytes());
        printed
    };
    match verdict {
        Verdict::Passed(printed) => Verdict::Passed(named(printed)),
        Verdict::Failed(printed) => Verdict::Failed(named(printed)),
        Verdict::Skipped(printed) => Verdict::Skipped(named(printed)),
    }
}

/// What an entry prints of the rules `nuc.toml` leaves off.
fn left_off(off: &[&str]) -> String {
    format!("nuc.toml leaves off {}", off.join(", "))
}

#[cfg(test)]
mod tests;
