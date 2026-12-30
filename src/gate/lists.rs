//! The lists of checks `nuc` carries, one for each template release whose checks changed from
//! v0.15.0 on, the first that ships no `scripts/check-all.sh`, and which list a run takes
//! (API-gate-runs-lists-per-release §1, API-floor-at-v0-16-0 §2). An entry runs in-process,
//! without a script, a blob, or bash. The lists are a parameter of each function here; the binary
//! hands over [`LISTS`] alone, and no option or variable names another, since a caller could then
//! choose what the gate runs.

use super::{Check, How, Labelled, NO_PULL_REQUEST, Port, Verdict, judged, port_of};
use crate::config::{self, Version};
use crate::placement::Placed;

/// A range word of an entry, by what it passes for a pull request, as the range arrays of the
/// last runner passed it (API-gate-runs-lists-per-release §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
    /// `range_base`: the base.
    Base,
    /// `range_review`: the base and the head.
    Review,
    /// `range_fixups`: the target, the base, and the head.
    Fixups,
}

/// The range of a pull request, as CI hands it over with `--ci`: the branch it goes into and the
/// commits of its base and its head (API-gate-runs-lists-per-release §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range<'a> {
    pub target: &'a str,
    pub base: &'a str,
    pub head: &'a str,
}

impl Range<'_> {
    /// Whether it is the range of a pull request: one with an empty target, as on a push, is none,
    /// and each check runs without a range (API-gate-runs-lists-per-release §6).
    pub fn is_pull_request(&self) -> bool {
        !self.target.is_empty()
    }

    /// The arguments `word` passes, as the last runner filled its array.
    pub fn of_word(&self, word: Word) -> Vec<String> {
        let args = match word {
            Word::Base => vec![self.base],
            Word::Review => vec![self.base, self.head],
            Word::Fixups => vec![self.target, self.base, self.head],
        };
        args.into_iter().map(str::to_owned).collect()
    }
}

/// One check of a list `nuc` carries: the label the last runner gave it, the port that runs it,
/// the script of the runner it ports, and the arguments of its line, the plain ones first and then
/// the range word. They count for a sensor alone: a check of rules takes none, and the fixups check
/// takes the whole range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub label: &'static str,
    pub port: Port,
    /// The script of [`PORTED`](crate::gate::PORTED) the entry ports, a part of its rules or all;
    /// none for an entry of rules that port no script of that table whole, as the shell lint's.
    pub script: Option<&'static str>,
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

/// The lists this `nuc` carries, one for each release it knows whose list changed, the earliest
/// first: v0.16.0, the floor, and v0.17.0, which drops `docs/check-lists`
/// (API-gate-runs-lists-per-release §8).
pub const LISTS: &[List<'static>] = &[
    List {
        release: Version(0, 16, 0),
        entries: V0_16_0,
    },
    List {
        release: Version(0, 17, 0),
        entries: &V0_17_0,
    },
];

/// The first release of `nuc` that carries the list of each release in [`LISTS`]. A tree of
/// v0.17.0 needs no `minimum` for its list: an older `nuc` runs it by the list of v0.16.0
/// (API-gate-runs-lists-per-release §8).
const CARRIED_SINCE: &[(Version, Version)] = &[
    (Version(0, 16, 0), Version(0, 12, 0)),
    (Version(0, 17, 0), Version(0, 16, 2)),
];

/// The first release of `nuc` that carries the list a tree of `release` is held to, none where
/// `nuc` carries none for it.
pub fn carried_since(release: Version) -> Option<Version> {
    let list = list_for(release)?;
    CARRIED_SINCE
        .iter()
        .find(|(of, _)| *of == list.release)
        .map(|(_, since)| *since)
}

/// The label of the entry that runs `shell/mode`, which the last runner ran in its shell lint, and
/// beside it `shell/sed-in-place` and `shell/grep-q-pipefail` (ARCH-rules-ported-gh-for-settings
/// §11).
pub const MODES: &str = "Script modes";

/// The label of the entry that runs `comments/width` and the other rules of the width, which no
/// runner ran (API-comment-width-rules-per-kind §8).
pub const COMMENTS: &str = "Comment line width";

/// An entry of `script` under `label`, by the table of the scripts `nuc gate` ports.
const fn entry(label: &'static str, script: &'static str) -> Entry {
    Entry {
        label,
        port: port_of(script),
        script: Some(script),
        args: &[],
        range: None,
    }
}

/// The entry of `script` under `label` whose line ends in the range word `word`.
const fn ranged(label: &'static str, script: &'static str, word: Word) -> Entry {
    Entry {
        range: Some(word),
        ..entry(label, script)
    }
}

/// The list of template release v0.16.0, the earliest `nuc` decides, as `nuc` 0.15.0 carried it for
/// v0.15.0, the first that ships no `scripts/`: the checks of the last runner, the one of the
/// template's `main` at the commit of the copies, ebf7c7a7, each under that runner's label and in
/// its order, `shell/mode` with the two other rules of the shell lint in an entry of its own
/// (API-gate-runs-lists-per-release §1, ARCH-rules-ported-gh-for-settings §11), and
/// `comments/width` with the other rules of the width, which port no check of the runner, in one of
/// its own (API-comment-width-rules-per-kind §8). The two entries of the GitHub adapter are
/// labelled by what they run (API-gate-runs-lists-per-release §7).
const V0_16_0: &[Entry] = &[
    entry(DOCS, "scripts/check-docs.sh"),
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
        port: Port::Rules(&["shell/mode", "shell/sed-in-place", "shell/grep-q-pipefail"]),
        script: None,
        args: &[],
        range: None,
    },
    Entry {
        label: COMMENTS,
        port: Port::Rules(&[
            "comments/width",
            "comments/python",
            "comments/proto",
            "workflows/width",
        ]),
        script: None,
        args: &[],
        range: None,
    },
    entry(
        "github: adapter check",
        "scripts/host/github/check-github.sh",
    ),
    entry(
        "github: action refs sensor",
        "scripts/host/github/sensor-action-refs.sh",
    ),
];

/// The label of the entry of the documentation rules, the one the list of v0.17.0 changes.
const DOCS: &str = "Documentation consistency";

/// The rules of the entry [`DOCS`] in the list of v0.16.0, by the table of the scripts `nuc gate`
/// ports.
const DOCS_V0_16_0: &[&str] = match port_of("scripts/check-docs.sh") {
    Port::Rules(rules) => rules,
    _ => panic!("the documentation check ports rules"),
};

/// The rules of the entry [`DOCS`] in the list of v0.17.0: those of v0.16.0 but `docs/check-lists`,
/// which reports nothing on a tree without the runner (API-gate-runs-lists-per-release §8).
const DOCS_V0_17_0: [&str; DOCS_V0_16_0.len() - 1] =
    without(DOCS_V0_16_0, crate::rules::docs_check_lists::RULE_ID);

/// The list of template release v0.17.0: that of v0.16.0, each entry with its label, its place,
/// and its port, but the entry [`DOCS`] without `docs/check-lists`
/// (API-gate-runs-lists-per-release §8).
const V0_17_0: [Entry; V0_16_0.len()] = replaced(
    V0_16_0,
    Entry {
        port: Port::Rules(&DOCS_V0_17_0),
        ..entry(DOCS, "scripts/check-docs.sh")
    },
);

/// The rules of `rules` but `dropped`, which stands among them exactly once, for a constant: the
/// build fails otherwise.
const fn without<const N: usize>(rules: &[&'static str], dropped: &str) -> [&'static str; N] {
    let mut kept = [""; N];
    let (mut from, mut to) = (0, 0);
    while from < rules.len() {
        if !super::same(rules[from], dropped) {
            kept[to] = rules[from];
            to += 1;
        }
        from += 1;
    }
    assert!(to == N && rules.len() == N + 1, "the rule stands once");
    kept
}

/// The entries of `list` with the one of the label of `by` replaced by it, for a constant.
const fn replaced<const N: usize>(list: &[Entry], by: Entry) -> [Entry; N] {
    assert!(list.len() == N, "a list of N entries");
    let mut entries = [by; N];
    let mut at = 0;
    while at < N {
        if !super::same(list[at].label, by.label) {
            entries[at] = list[at];
        }
        at += 1;
    }
    entries
}

/// The release a tree of `release` is read as: the latest of `lists` at or before it, none before
/// the first.
fn read_as(lists: &[List<'_>], release: Version) -> Option<Version> {
    crate::placement::compared(lists.iter().map(|list| list.release), release)
}

/// The list of `lists` a tree as `placed` is held to: for a release the README names, the list of
/// the latest release at or before it; for `unreleased`, the newest; none otherwise. `nuc gate`,
/// the rules, and the sensors each read a tree by it (API-gate-runs-lists-per-release §1,
/// API-check-lists-hold-every-gate §1, API-floor-at-v0-16-0 §2, §3).
pub fn held_in<'a>(lists: &[List<'a>], placed: &Placed) -> Option<List<'a>> {
    let at = match placed {
        Placed::At(release) => read_as(lists, *release)?,
        Placed::Unreleased => lists.iter().map(|list| list.release).max()?,
        _ => return None,
    };
    lists.iter().find(|list| list.release == at).copied()
}

/// [`held_in`] of the lists this `nuc` carries, [`LISTS`].
pub fn held_to(placed: &Placed) -> Option<List<'static>> {
    held_in(LISTS, placed)
}

/// The list `nuc` carries for a tree of `release`, of the release it is read as.
pub fn list_for(release: Version) -> Option<List<'static>> {
    held_to(&Placed::At(release))
}

/// The list a run takes, for the tree as `placed`, which the floor kept
/// (API-floor-at-v0-16-0 §1): the list of the release the README names, read as the latest of
/// `lists` at or before it, or for `unreleased` the newest. A tree whose README names no release,
/// a tag `nuc` cannot place, or none at all is not decided (API-gate-runs-lists-per-release §1).
pub fn source<'a>(lists: &[List<'a>], placed: &Placed) -> Result<List<'a>, String> {
    if let Some(list) = held_in(lists, placed) {
        return Ok(list);
    }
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
    // A newer `nuc` may carry the list of a release past every one this one knows.
    let newer = match placed {
        Placed::At(_) => format!(", and a newer nuc may carry one: {}", config::INSTALL),
        _ => String::new(),
    };
    Err(format!(
        "README.md {named}, so nuc gate has no list of checks to run{newer} — not decided"
    ))
}

impl List<'_> {
    /// The plan of the list, each entry in its order and in-process. An entry of rules runs those
    /// `turned_on` holds and names the others; without any it is skipped. Where `nuc.toml` cannot
    /// be read, `turned_on` is none, and the entry runs whole and fails on the file. The `range`
    /// of a pull request fills the words of the sensors and the fixups check, as the runner's
    /// arrays do; one with an empty target is no pull request
    /// (API-gate-runs-lists-per-release §1, §14).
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

/// The label of the check a run under `--ci` with `--only` adds for `github/check-lists`.
pub const SPLIT_CHECK_LISTS: &str = "github/check-lists of the split";

/// The check of `github/check-lists` a run under `--ci` with `--only` adds to its `plan`, where
/// `nuc.toml` turns the rule on and no check of the plan runs it already, so that each gate job
/// finds an entry of the list that no job runs (SEC-gate-jobs-split-declared-checks §10).
pub fn split_check_lists(plan: &[Check], turned_on: Option<&[String]>) -> Option<Check> {
    let rule = crate::rules::github_check_lists::RULE_ID;
    let runs = |how: &How| match how {
        How::InProcess(rules) | How::Partly { rules, .. } => rules.contains(&rule),
        _ => false,
    };
    if plan.iter().any(|check| runs(&check.how)) {
        return None;
    }
    match ruled(&[rule], turned_on) {
        How::Off(_) => None,
        how => Some(Check {
            label: SPLIT_CHECK_LISTS.to_owned(),
            how,
            sensor: false,
        }),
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
