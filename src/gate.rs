//! The decisions of `nuc gate` (API-gate-reads-closed-runner-forms):
//! its list, read from the `run` lines of `scripts/check-all.sh` as the rule `docs/check-lists`
//! reads them, its range arrays as no argument, and its host loop as the scripts the shell finds
//! under `scripts/host/`, each a closed form; its plan, how each check of the list runs; and the
//! report of a run, from what each check returned. The shell reads the runner and `nuc.toml`, finds
//! the host scripts, runs the plan, and prints the report (ARCH-rules-hooks-plans-with-findings).
//!
//! Every line it does not run in-process or leave to CI runs as bash, and with `--changed` a
//! self-test run as bash runs only where the branch changed it or its inputs, as the runner's
//! `needs_run` decides.

use std::collections::BTreeMap;

use crate::bash;
use crate::check_lists;
use crate::config::{self, Declared, Version};
use crate::finding::Finding;
use crate::placement::{self, Checked, Placed};
use crate::rules::checks_declared;
use crate::rules::{self, EARLIEST};
use crate::sense;

/// The runner whose list `nuc gate` runs.
pub const RUNNER: &str = "scripts/check-all.sh";

/// The usage of `nuc gate`, with the variables it reads (API-gate-reads-closed-runner-forms §8).
pub const USAGE: &str = "usage: nuc gate [--changed] [--verbose] [--only <label>] — --only runs \
                         the one check whose label is <label>, byte for byte; NUC_GATE_JOBS=<n> \
                         runs at most n checks at once, 1 one after another, by default as many \
                         as the machine has processors; one run holds a lock in the git \
                         directory, and another waits for it; NUC_GATE_LOCK=<dir> names another \
                         place, the user's own choice; a run of scripts/check-all.sh holds a lock \
                         of its own, and the two do not wait for each other";

/// The variable that names how many checks `nuc gate` runs at once.
pub const JOBS: &str = "NUC_GATE_JOBS";

/// How many checks run at once: the value of `NUC_GATE_JOBS`, a number from 1 up as the runner's
/// `^[1-9][0-9]*$` reads it, or `processors` where it is unset or empty, as the runner's `${:-}`
/// takes it. Any other value is not decided.
pub fn jobs(value: Option<&str>, processors: usize) -> Result<usize, String> {
    match value {
        None | Some("") => Ok(processors.max(1)),
        Some(value) => value
            .strip_prefix(|c: char| ('1'..='9').contains(&c))
            .filter(|rest| rest.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|_| value.parse().ok())
            .ok_or_else(|| {
                format!("{JOBS} is '{value}', not a number of checks from 1 up — not decided")
            }),
    }
}

/// The rule that reports a README without a release line, the one `nuc check` places such a tree
/// for.
const TEMPLATE_RELEASE: &str = "docs/template-release";

/// How `nuc gate` runs a script it ports in-process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Port {
    /// As these rules of `nuc check`, each named for a release from the one it reports from on,
    /// its [`rules::Rule::since`]: a rule a release's script lacks is not named for that release.
    Rules(&'static [&'static str]),
    /// As the sensor `name` of `nuc sense`, with the arguments of its `run` line, on a tree of the
    /// template releases from the one `nuc sense` reports it from on, its [`sense::Sensor::since`],
    /// up to `last` where the template moved the script's file after it. At the path the file
    /// moved to, the blob list carries the script from the release after the move.
    Sensor {
        name: &'static str,
        last: Option<Version>,
    },
    /// As its pass, printing this line, from this template release on: its bash judges nothing
    /// without arguments and passes, so its line passes only where it carries none
    /// (API-gate-reads-closed-runner-forms §4). `nuc.toml` turns nothing on for it.
    Pass(Version, &'static str),
}

/// The table of the scripts `nuc gate` runs in-process
/// (API-gate-reads-closed-runner-forms §4), from
/// template release v0.11.0 on, the earliest `nuc` decides. A rule and a sensor name the release
/// they report from themselves, and the table names neither. The rules a script of an earlier
/// release dropped, such as `docs/inherited-adrs`, are none of them. A pass has its own first
/// release, the one that brought its script. `scripts/check-shell.sh` is not here: ShellCheck,
/// `shell/root`, and `shell/bash-floor` are left to the bash (ARCH-rules-git-gate-runs-bash).
pub const PORTED: &[(&str, Port)] = &[
    (
        "scripts/check-docs.sh",
        Port::Rules(&[
            "docs/adr-index",
            "docs/adr-identifiers",
            "docs/adr-header",
            "docs/adr-supersessions",
            "docs/adr-refs",
            "docs/adr-link-targets",
            "docs/links",
            "docs/section-refs",
            "docs/check-lists",
            "docs/check-tables",
            "docs/project-layout",
            "docs/skill-pointers",
            "docs/base-blobs",
            "docs/template-identity",
            "docs/prose-width",
            "docs/opens-no-issue",
            "docs/template-release",
        ]),
    ),
    (
        "scripts/check-traceability.sh",
        Port::Rules(&[
            "traceability/criteria",
            "traceability/citations",
            "traceability/coverage",
            "traceability/sensor-tests",
        ]),
    ),
    (
        "scripts/check-devcontainer.sh",
        Port::Rules(&[
            "devcontainer/definition",
            "devcontainer/socket",
            "devcontainer/lock",
            "devcontainer/settings",
            "devcontainer/mount-path",
            "devcontainer/git-settings",
            "devcontainer/nuc",
        ]),
    ),
    (
        "scripts/check-hooks.sh",
        Port::Rules(&["hooks/pin", "hooks/toml"]),
    ),
    (
        "scripts/check-budget.sh",
        Port::Rules(&["budget/list", "budget/size"]),
    ),
    ("scripts/check-boundary.sh", Port::Rules(&["boundary/core"])),
    (
        "scripts/host/github/check-github.sh",
        Port::Rules(&[
            "github/check-lists",
            "github/template-identity",
            "github/opens-no-issue",
        ]),
    ),
    ("scripts/sensor-tests-kept.sh", sensor("tests-kept")),
    ("scripts/sensor-binding-adrs.sh", sensor("binding-adrs")),
    ("scripts/sensor-plain-rules.sh", sensor("plain-rules")),
    ("scripts/sensor-revision-due.sh", sensor("revision-due")),
    ("scripts/sensor-plan-frontier.sh", sensor("plan-frontier")),
    ("scripts/sensor-backlog.sh", sensor("backlog")),
    // The action references sensor up to v0.13.0; v0.13.1 moved it into the GitHub adapter.
    (
        "scripts/sensor-action-refs.sh",
        Port::Sensor {
            name: "action-refs",
            last: Some(Version(0, 13, 0)),
        },
    ),
    (
        "scripts/host/github/sensor-action-refs.sh",
        sensor("action-refs"),
    ),
    ("scripts/sensor-review-binding.sh", sensor("review-binding")),
    // The sensors whose bash before their first release asks the host, and the one a release
    // brought: each from the release `nuc sense` reports it from.
    ("scripts/sensor-work-measures.sh", sensor("work-measures")),
    ("scripts/sensor-release-notes.sh", sensor("release-notes")),
    ("scripts/sensor-rule-load.sh", sensor("rule-load")),
    // The fixups check, which judges only the pull request into `main` that CI hands it, from
    // v0.13.0, the release that brought it.
    (
        "scripts/check-fixups.sh",
        Port::Pass(
            Version(0, 13, 0),
            "nuc gate passed it in-process: no pull request into main to judge.\n",
        ),
    ),
];

/// The entry of a sensor at a path it keeps up to the newest release.
const fn sensor(name: &'static str) -> Port {
    Port::Sensor { name, last: None }
}

/// The blob of each script of `PORTED`, and of each library under `scripts/lib/` such a script
/// sources, at each template release from v0.11.0 to the newest `nuc` knows
/// (API-gate-reads-closed-runner-forms §4):
/// `<release> <blob> <file> [<library>...]` a line, each named
/// as in the template's `scripts/`; after the file, the libraries the template's file of that
/// release sources, and the scripts it runs by bash, which count as its libraries
/// (API-gate-reads-closed-runner-forms §4). `scripts/check-parity.sh` holds each to the template's
/// tag.
pub const BLOBS: &str = include_str!("gate.blobs");

/// A line of the blob list: its release, its blob, its file, and the libraries that file sources,
/// each by its path from the root.
type BlobLine = (Version, &'static str, String, Vec<String>);

/// The lines of the blob list, comments and blank lines left out. A line that does not read so is
/// none of them, which the test of the list refuses.
fn blob_lines() -> impl Iterator<Item = BlobLine> {
    lines_of(BLOBS)
}

/// The lines of the blob list `carried`, as [`blob_lines`] reads them.
fn lines_of(carried: &'static str) -> impl Iterator<Item = BlobLine> {
    carried
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split(' ');
            let release = Version::parse(fields.next()?.strip_prefix('v')?)?;
            let blob = fields.next()?;
            let file = fields.next()?;
            let sources = fields.map(|library| format!("scripts/{library}")).collect();
            Some((release, blob, format!("scripts/{file}"), sources))
        })
}

/// The template's blob of `file`, a script or a library, at `release`, none where `nuc` carries
/// none: a release it does not know, or one whose `scripts/` lacks the file.
pub fn template_blob(release: Version, file: &str) -> Option<&'static str> {
    blob_lines()
        .find(|(at, _, named, _)| *at == release && named == file)
        .map(|(_, blob, _, _)| blob)
}

/// The template's files of `script` at `release`, each with its blob: the script, then each
/// library it sources, directly or through another library, once. None where `nuc` carries no
/// blob of one of them at that release.
pub fn template_files(release: Version, script: &str) -> Option<Vec<(String, &'static str)>> {
    files_of(BLOBS, release, script)
}

/// The files of `script` at `release` in the blob list `carried`, as [`template_files`] reads
/// them: `BLOBS`, or one a test gives. A script another runs by bash counts as its library, so
/// the files of the rule-load sensor take in the binding ADRs sensor's
/// (API-sensors-ported-while-git-only).
fn files_of(
    carried: &'static str,
    release: Version,
    script: &str,
) -> Option<Vec<(String, &'static str)>> {
    let mut files = vec![script.to_owned()];
    let mut found = Vec::new();
    while let Some(file) = files.get(found.len()).cloned() {
        let (_, blob, _, sources) =
            lines_of(carried).find(|(at, _, named, _)| *at == release && *named == file)?;
        found.push((file, blob));
        for library in sources {
            if !files.contains(&library) {
                files.push(library);
            }
        }
    }
    Some(found)
}

/// The newest template release `nuc` knows, the newest of the blob list: `placement::newest`, where
/// every command places a tree that names `unreleased`, or no release it can place.
pub fn newest() -> Version {
    blob_lines()
        .map(|(release, _, _, _)| release)
        .max()
        .expect("the blob list names a release")
}

/// The files the shell hashes for the plan of `list`, with the tree as `placed`: each script of
/// the list that `nuc gate` ports, and each library the template's script of the release it
/// compares that script at sources; none where the list names no ported script.
pub fn to_hash(list: &[Line], placed: &Placed) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for line in list {
        let Some(port) = ported(&line.script) else {
            continue;
        };
        let template = compared_at(port, placed)
            .and_then(|release| template_files(release, &line.script))
            .unwrap_or_default();
        let named =
            std::iter::once(line.script.clone()).chain(template.into_iter().map(|(f, _)| f));
        for file in named {
            if !files.contains(&file) {
                files.push(file);
            }
        }
    }
    files
}

/// The blob git would store for each file of [`to_hash`], by its path, as the shell hashed it, or
/// why it has none: no file, or one git cannot hash without running a command.
pub type Blobs = BTreeMap<String, Result<String, String>>;

/// The scripts another command of `nuc` ports, each with that command, whose self-tests `nuc gate`
/// leaves to CI whatever the tree (API-gate-reads-closed-runner-forms §6).
const PORTED_ELSEWHERE: &[(&str, &str)] = &[
    ("scripts/check-all.sh", "nuc gate"),
    ("scripts/ready-for-main.sh", "nuc branch ready"),
    ("scripts/drop-merged-branch.sh", "nuc branch drop"),
];

/// One `run` line of the runner: its number, its label, its script, its arguments, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub number: usize,
    pub label: String,
    pub script: String,
    pub args: Vec<String>,
    pub text: String,
}

/// How a check of the plan runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum How {
    /// In-process, as `nuc check` with these rules.
    InProcess(Vec<&'static str>),
    /// In-process, as `nuc sense` with this sensor and these arguments.
    Sense(&'static str, Vec<String>),
    /// Skipped, as a self-test CI runs, for why it is: the command of `nuc` that ports its script.
    Skipped(String),
    /// As bash, `bash` with the script and the line's arguments, for why it does not run
    /// in-process (API-gate-reads-closed-runner-forms §5).
    Bash {
        script: String,
        args: Vec<String>,
        why: String,
    },
    /// Passed in-process, printing this line, as the script's bash passes without arguments
    /// (API-gate-reads-closed-runner-forms §4).
    Pass(&'static str),
    /// As the program a check of `nuc.toml` declares, with its arguments, after the runner's list
    /// (SEC-gate-runs-declared-commands §2).
    Declared(Declared),
    /// Failed with why, as the checks of a `nuc.toml` that cannot be read: `nuc gate` cannot run
    /// what the file declares, and fails closed (Q-1).
    Failed(String),
    /// Failed, not run, as a declared check no step of `checks.yml` runs: the finding of the rule
    /// `checks/declared` on it, which `nuc gate` writes as a finding
    /// (SEC-gate-runs-declared-commands §8).
    Unmatched(Finding),
}

/// A check of the plan: its label, how it runs, and whether the runner shows it as a sensor, by
/// its first line: a script whose file is `sensor-*.sh` and whose line passes no `--require`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub label: String,
    pub how: How,
    pub sensor: bool,
}

/// What a check returned: passed or failed, with the bytes it printed, or skipped. The report
/// passes the bytes on unchanged, as the runner's `cat` does (Q-10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Passed(Vec<u8>),
    Failed(Vec<u8>),
    Skipped(Vec<u8>),
}

/// A check run: its label, the whole seconds it ran, none where it was skipped, its verdict, and
/// whether the runner shows it as a sensor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub label: String,
    pub seconds: Option<u64>,
    pub verdict: Verdict,
    pub sensor: bool,
}

/// Whether a byte stands in an argument as a word of its own, without a shell reading it.
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"._-/=:,+@%".contains(&b)
}

/// The words of a `run` line that pass a range array, each read as no argument, since the runner
/// fills the arrays only with its `--ci`, which `nuc gate` does not take
/// (API-gate-reads-closed-runner-forms §2).
const RANGE_WORDS: [&str; 3] = [
    r#""${range_base[@]}""#,
    r#""${range_review[@]}""#,
    r#""${range_fixups[@]}""#,
];

/// The template's four lines of the range arrays, one after the other, as its runners of v0.13.1
/// and v0.13.2 hold them (API-gate-reads-closed-runner-forms §2).
const ARRAYS: [&str; 4] = [
    "range_base=() range_review=() range_fixups=()",
    r#"if [[ -n "${ci[0]:-}" ]]; then"#,
    r#"  range_base=("${ci[1]}") range_review=("${ci[1]}" "${ci[2]}") range_fixups=("${ci[@]}")"#,
    "fi",
];

/// The template's line that empties `ci` before the range arrays, so that no `ci` of the
/// environment reaches them.
const CI_EMPTIED: &str = "ci=()";

/// The template's host loop, its four lines one after the other, as its runners of v0.13.1 and
/// v0.13.2 hold it (API-gate-reads-closed-runner-forms §3).
const LOOP: [&str; 4] = [
    "while IFS= read -r script; do",
    r#"  host="${script#scripts/host/}""#,
    r#"  run "${host%%/*}: ${script##*/}" "$script""#,
    r#"done < <(host_scripts "$ROOT")"#,
];

/// The template's line that sources the library of the host loop.
const HOST_SOURCE: &str = r#"source "$(dirname "${BASH_SOURCE[0]}")/lib/host.sh""#;

/// The library whose `host_scripts` the host loop runs.
pub const HOST_LIBRARY: &str = "scripts/lib/host.sh";

/// The names a runner with a range word or the host loop closes: only a line of
/// [`TEMPLATE_LINES`] or a `run` line [`read_runner`] reads may name one.
const RANGE_NAMES: [&str; 4] = ["range_base", "range_review", "range_fixups", "ci"];

/// The names a runner with the host loop closes as well: its functions, its library, and the shell
/// options and variables that change what the glob of `host_scripts` finds, or its order.
const HOST_NAMES: [&str; 6] = [
    "host_scripts",
    "host_on_instruction",
    "host.sh",
    "shopt",
    "GLOBIGNORE",
    "GLOBSORT",
];

/// Each line of code of the template's runners of v0.13.1 and v0.13.2 that names a closed name,
/// byte for byte, its indentation included, but their `run` lines: the lines a runner may hold
/// that name one (API-gate-reads-closed-runner-forms §2, §3).
const TEMPLATE_LINES: &[&str] = &[
    HOST_SOURCE,
    CI_EMPTIED,
    r#"      ci=("$2" "$3" "$4")"#,
    ARRAYS[0],
    ARRAYS[1],
    ARRAYS[2],
    r#"  if [[ -n "$merged" && "$merged" == "$(git -C "$ROOT" rev-parse -q --verify "${ci[2]}^{commit}" 2>/dev/null)" ]]; then"#,
    r#"    base="$(git -C "$ROOT" merge-base "${ci[1]}" HEAD 2>/dev/null)""#,
    r#"    echo "check-all: the base '${ci[1]}' names no commit here, so every self-test runs" >&2"#,
    LOOP[3],
];

/// The variables of the environment through which bash sets the options of `shopt`, or the order
/// of the glob, of a runner it starts: `BASHOPTS` and `GLOBSORT`
/// (API-gate-reads-closed-runner-forms §3). No line of the runner names them.
pub const GLOB_ENVIRONMENT: [&str; 2] = ["BASHOPTS", "GLOBSORT"];

/// Whether the host loop is decided with the variables of [`GLOB_ENVIRONMENT`] that `set` names as
/// set in the environment of `nuc gate`: only where none is, since the runner's `host_scripts`
/// would find other scripts, or order them otherwise, than `nuc gate` does.
pub fn glob_environment(set: &[&str]) -> Result<(), String> {
    match set.first() {
        None => Ok(()),
        Some(name) => Err(format!(
            "{RUNNER}: the host loop runs host_scripts in a bash that takes {name} from the \
             environment, which is set, so the runner may find other scripts than nuc gate \
             finds — unset it — not decided"
        )),
    }
}

/// The blob of `scripts/lib/host.sh` of each template release whose runner has the host loop
/// (API-gate-reads-closed-runner-forms §3): `<release> <blob> lib/host.sh` a line. It is a list of
/// its own beside `gate.blobs`, whose releases are those `nuc gate` runs a script in-process at.
/// `scripts/check-parity.sh` holds each line to the template's tag.
const HOST_BLOBS: &str = include_str!("gate.host.blobs");

/// The blobs of the host loop's library, each with its release.
pub fn host_blobs() -> impl Iterator<Item = (Version, &'static str)> {
    HOST_BLOBS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split(' ');
            let release = Version::parse(fields.next()?.strip_prefix('v')?)?;
            let blob = fields.next()?;
            (fields.next()? == "lib/host.sh" && fields.next().is_none()).then_some((release, blob))
        })
}

/// Whether the tree's `scripts/lib/host.sh`, by its blob as the shell hashed it, or why it has
/// none, is the template's library of a release whose runner has the host loop. Otherwise the
/// loop is not decided, since `host_scripts` may find other scripts than `nuc gate` does.
pub fn host_library(blob: Result<&str, &str>) -> Result<(), String> {
    let refused = |why: String| {
        Err(format!(
            "{RUNNER}: the host loop runs host_scripts of {HOST_LIBRARY}, which {why}, so nuc gate \
             cannot find the scripts it runs — not decided"
        ))
    };
    match blob {
        Ok(blob) if host_blobs().any(|(_, template)| template == blob) => Ok(()),
        Ok(_) => refused(
            "is not the template's library of a release whose runner has the loop, by its blob"
                .to_owned(),
        ),
        Err(why) => refused(format!("has no blob to compare: {why}")),
    }
}

/// The words after the script of a `run` line, each separated by spaces or tabs, and whether one
/// was a word of [`RANGE_WORDS`], which passes no argument; none where another word has a byte
/// that is no plain word byte, which a shell might read otherwise.
fn plain_words(rest: &[u8]) -> Option<(Vec<String>, bool)> {
    let mut words = Vec::new();
    let mut ranged = false;
    for word in rest
        .split(|&b| b == b' ' || b == b'\t')
        .filter(|word| !word.is_empty())
    {
        if RANGE_WORDS.iter().any(|range| range.as_bytes() == word) {
            ranged = true;
        } else if word.iter().all(|&b| is_word_byte(b)) {
            words.push(String::from_utf8_lossy(word).into_owned());
        } else {
            return None;
        }
    }
    Some((words, ranged))
}

/// The runner as `nuc gate` reads it: the `run` lines of its list, in their order, and the place
/// of each host loop among them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runner {
    pub lines: Vec<Line>,
    pub hosts: Vec<Hosts>,
}

/// The place of a host loop: the number of `run` lines of the list before it, and the number and
/// text of the loop's `run` line, which each host script's check names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hosts {
    pub at: usize,
    pub number: usize,
    pub text: String,
}

/// The `run` lines of the runner's text, as [`read_runner`] reads them, without the host scripts:
/// the lines whose labels the hooks read (API-hook-contract-runs-gate).
pub fn read_list(text: &[u8]) -> Result<Vec<Line>, String> {
    read_runner(text).map(|runner| runner.lines)
}

/// The runner's text read as a closed set of forms (API-gate-reads-closed-runner-forms §1 to §3):
/// the `run` lines, in their order, as `docs/check-lists` reads them, each line whose first word
/// is `run`, its label in double quotes, its script under `scripts/`, and plain words or the words
/// of [`RANGE_WORDS`] as its arguments; and each host loop, by its four lines of [`LOOP`]. A line
/// the bash would run otherwise than so read is refused, as is one the rule does not read, such as
/// a last line without its newline, and a runner without any. A runner with a range word or the
/// loop must hold the template's lines that make the arrays empty and the loop the template's,
/// and no other line of code that names a closed name. Each refusal is not decided (Q-1).
pub fn read_runner(text: &[u8]) -> Result<Runner, String> {
    let terminated = bash::read_lines(text).len();
    let all = bash::awk_lines(text);
    let loops = blocks(&all, &LOOP);
    if let Some(why) = differing(&all, &LOOP, 2, &loops, "host loop") {
        return Err(why);
    }
    let mut lines = Vec::new();
    let mut hosts = Vec::new();
    let mut ranged = None;
    let mut read = vec![false; all.len()];
    for (i, line) in all.iter().enumerate() {
        let number = i + 1;
        let shown = String::from_utf8_lossy(line);
        if let Some(start) = loops.iter().find(|&&start| (start..start + 4).contains(&i)) {
            if i == start + 2 {
                hosts.push(Hosts {
                    at: lines.len(),
                    number,
                    text: shown.into_owned(),
                });
            }
            continue;
        }
        // A line the bash runs as `run`, or one the rule reads as a `run` line.
        if bash::first_word(line) != b"run" && check_lists::run_line(line).is_none() {
            continue;
        }
        if i >= terminated {
            return Err(format!(
                "{RUNNER}:{number}: '{shown}' has no newline at its end, so the rule \
                 docs/check-lists does not read it — not decided"
            ));
        }
        let parsed = check_lists::run_line(line).and_then(|(label, script, rest)| {
            let blank = rest.first().is_none_or(|&b| b == b' ' || b == b'\t');
            let plain = !label
                .iter()
                .any(|b| b"$`\\".contains(b) || b.is_ascii_control());
            let indented = line
                .iter()
                .take_while(|&&b| bash::is_space(b))
                .all(|&b| b == b' ' || b == b'\t');
            (blank && plain && indented).then_some(())?;
            let (args, range) = plain_words(rest)?;
            if range && ranged.is_none() {
                ranged = Some(number);
            }
            Some(Line {
                number,
                label: String::from_utf8_lossy(label).into_owned(),
                script: String::from_utf8_lossy(script).into_owned(),
                args,
                text: shown.clone().into_owned(),
            })
        });
        match parsed {
            Some(line) => {
                read[i] = true;
                lines.push(line);
            }
            None => {
                return Err(format!(
                    "{RUNNER}:{number}: cannot read '{shown}' as 'run \"<label>\" <script> \
                     [<argument>...]' with plain words or a range array alone, as the bash would \
                     run it — not decided"
                ));
            }
        }
    }
    if lines.is_empty() && hosts.is_empty() {
        return Err(format!(
            "{RUNNER}: no 'run <label> <script>' line found — nuc gate has no check to run — not \
             decided"
        ));
    }
    if ranged.is_some() || !loops.is_empty() {
        closed_names(&all, &read, !loops.is_empty())?;
    }
    if let Some(number) = ranged {
        emptied(&all, number)?;
    }
    if let Some(start) = loops.first()
        && !all.iter().any(|line| *line == HOST_SOURCE.as_bytes())
    {
        return Err(format!(
            "{RUNNER}:{}: the host loop stands without the template's line '{HOST_SOURCE}', so \
             nuc gate cannot tell which host_scripts it runs — not decided",
            start + 1
        ));
    }
    Ok(Runner { lines, hosts })
}

/// The places of the block of the template's `lines` among `all`, each by the index of its first
/// line, where every line of the block stands byte for byte, one after the other.
fn blocks(all: &[&[u8]], lines: &[&str]) -> Vec<usize> {
    (0..(all.len() + 1).saturating_sub(lines.len()))
        .filter(|&start| {
            lines
                .iter()
                .zip(&all[start..])
                .all(|(template, line)| template.as_bytes() == *line)
        })
        .collect()
}

/// Why the block of the template's `lines` is not the template's, a line of `what`: a line equal
/// to its line at the offset `anchor` stands outside every whole block of `starts`. The block it
/// places starts `anchor` lines above it, and the first line there that differs is named. Where
/// the runner ends inside the block, the anchor is named with the first template line missing;
/// where it starts after the block's start, with the block's first line. None where no such line
/// stands.
fn differing(
    all: &[&[u8]],
    lines: &[&str],
    anchor: usize,
    starts: &[usize],
    what: &str,
) -> Option<String> {
    let i = (0..all.len()).find(|&i| {
        all[i] == lines[anchor].as_bytes()
            && !i
                .checked_sub(anchor)
                .is_some_and(|start| starts.contains(&start))
    })?;
    let differs = |start: usize| {
        let k = (0..lines.len()).find(|&k| all.get(start + k) != Some(&lines[k].as_bytes()))?;
        Some(match all.get(start + k) {
            Some(_) => (start + k, "is not", lines[k]),
            None => (i, "stands without", lines[k]),
        })
    };
    let (at, said, template) =
        i.checked_sub(anchor)
            .and_then(differs)
            .unwrap_or((i, "stands without", lines[0]));
    Some(format!(
        "{RUNNER}:{}: '{}' {said} the template's line '{template}' of the {what}, which nuc gate \
         reads by its lines alone — not decided",
        at + 1,
        String::from_utf8_lossy(all[at])
    ))
}

/// Whether a line is a comment, whose first byte past its blanks is `#`, which no rule reads.
fn is_comment(line: &[u8]) -> bool {
    line.iter().find(|&&b| b != b' ' && b != b'\t') == Some(&b'#')
}

/// Whether `line` names `name`: it stands there with no letter, digit, `_`, or `-` on either side.
fn names(line: &[u8], name: &str) -> bool {
    let name = name.as_bytes();
    let part =
        |b: Option<&u8>| b.is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    (0..line.len().saturating_sub(name.len() - 1)).any(|at| {
        line[at..].starts_with(name)
            && !part(at.checked_sub(1).and_then(|before| line.get(before)))
            && !part(line.get(at + name.len()))
    })
}

/// No line of code of the runner names a closed name but a line of [`TEMPLATE_LINES`] or a `run`
/// line `read` marks as read: the names of the range arrays, and with `hosts` those of the host
/// loop as well. The first other line that names one is not decided, whatever it does with it
/// (API-gate-reads-closed-runner-forms §2, §3).
fn closed_names(all: &[&[u8]], read: &[bool], hosts: bool) -> Result<(), String> {
    let closed: Vec<&str> = RANGE_NAMES
        .iter()
        .chain(HOST_NAMES.iter().filter(|_| hosts))
        .copied()
        .collect();
    for (i, line) in all.iter().enumerate() {
        if read[i] || is_comment(line) || TEMPLATE_LINES.iter().any(|t| t.as_bytes() == *line) {
            continue;
        }
        if let Some(name) = closed.iter().find(|name| names(line, name)) {
            return Err(format!(
                "{RUNNER}:{}: '{}' names '{name}', which only the template's lines and the run \
                 lines nuc gate reads may name in a runner with the range arrays or the host loop \
                 — not decided",
                i + 1,
                String::from_utf8_lossy(line)
            ));
        }
    }
    Ok(())
}

/// The runner, whose line `number` passes a range array, holds the template's lines of the arrays
/// and its `ci=()` before them, so that the arrays are empty without `--ci`.
fn emptied(all: &[&[u8]], number: usize) -> Result<(), String> {
    let starts = blocks(all, &ARRAYS);
    let Some(&start) = starts.first() else {
        if let Some(why) = [0, 2]
            .iter()
            .find_map(|&anchor| differing(all, &ARRAYS, anchor, &starts, "range arrays"))
        {
            return Err(why);
        }
        return Err(format!(
            "{RUNNER}:{number}: the line passes a range array, but the runner lacks the template's \
             lines of the arrays, '{}' and the three after it — not decided",
            ARRAYS[0]
        ));
    };
    if !all[..start]
        .iter()
        .any(|line| *line == CI_EMPTIED.as_bytes())
    {
        return Err(format!(
            "{RUNNER}:{}: the range arrays stand without the template's line '{CI_EMPTIED}' \
             before them, so a ci of the environment would reach them — not decided",
            start + 1
        ));
    }
    Ok(())
}

/// The list of the runner with the scripts `found` under `scripts/host/` at the place of each host
/// loop, as the loop runs them: each labelled `<host>: <name>.sh`, without arguments
/// (API-gate-reads-closed-runner-forms §3). Each takes the number and text of the loop's `run`
/// line.
pub fn with_hosts(runner: Runner, found: &[String]) -> Vec<Line> {
    let mut list = Vec::new();
    let mut lines = runner.lines.into_iter();
    let mut taken = 0;
    for hosts in runner.hosts {
        list.extend(lines.by_ref().take(hosts.at - taken));
        taken = hosts.at;
        for script in found {
            let host = script.strip_prefix("scripts/host/").unwrap_or(script);
            let dir = host.split('/').next().unwrap_or(host);
            let name = script.rsplit('/').next().unwrap_or(script);
            list.push(Line {
                number: hosts.number,
                label: format!("{dir}: {name}"),
                script: script.clone(),
                args: Vec::new(),
                text: hosts.text.clone(),
            });
        }
    }
    list.extend(lines);
    list
}

/// The refusal of a list `nuc gate` cannot read, `why`, in a tree placed as `placed`. Where the
/// README names a release newer than any `nuc` knows, which `nuc` decides as the newest
/// (API-releases-decided-new-hooks-off §7), the refusal names that release and how to get a `nuc`
/// that may read its runner (API-command-line-with-branch). It stays not decided either way.
pub fn unread_list(why: String, placed: &Placed) -> String {
    match placed {
        Placed::At(release) if *release > newest() => format!(
            "{why}; README.md names template release v{release}, newer than v{}, the newest this \
             nuc knows; a newer nuc may read its runner: {}",
            newest(),
            config::INSTALL
        ),
        _ => why,
    }
}

/// How `nuc gate` ports a script, where it does.
fn ported(script: &str) -> Option<Port> {
    PORTED
        .iter()
        .find(|(ported, _)| *ported == script)
        .map(|(_, port)| *port)
}

/// The name of the file of `script`, past its last `/`, as the runner's `${script##*/}` takes it.
fn file_name(script: &str) -> &str {
    script.rsplit('/').next().unwrap_or(script)
}

/// The script a self-test `<dir>/test-<name>.sh` tests, `<dir>/<name>.sh` in the same directory
/// (API-gate-reads-closed-runner-forms §6).
fn tested(script: &str) -> Option<String> {
    is_self_test(script).then_some(())?;
    let dir = &script[..script.len() - file_name(script).len()];
    let name = file_name(script).strip_prefix("test-")?;
    Some(format!("{dir}{name}"))
}

/// The rules of `table` named for a script of `release`, each by the release it reports from: those
/// from that release or an earlier one, in the table's order. An ID no rule of `nuc` has stays
/// named, so that `nuc.toml`, which turns no such rule on, sends the script to bash with the ID in
/// the reason, rather than the gate leaving it out unseen.
fn rules_at(table: &[&'static str], release: Version) -> Vec<&'static str> {
    table
        .iter()
        .copied()
        .filter(|id| rules::find(id).is_none_or(|rule| rule.since <= release))
        .collect()
}

/// The first of the rules `nuc.toml` leaves off, none where it turns on every one. Where
/// `nuc.toml` cannot be read, `turned_on` is none and no rule is off: the check runs in-process
/// and fails on it, since no refusal of `nuc.toml` falls back to bash.
fn first_off(rules: &[&'static str], turned_on: Option<&[String]>) -> Option<&'static str> {
    let turned_on = turned_on?;
    rules
        .iter()
        .copied()
        .find(|id| !turned_on.iter().any(|on| on == id))
}

/// The release whose template files `nuc gate` compares a script it ports as `port` at, with the
/// tree as `placed`: where `placement` places it for `nuc check`, which `docs/template-release`
/// is taken to report on, or for `nuc sense`; none where that command places it nowhere. A pass,
/// which neither command runs, is compared only where `nuc check` places the tree without that
/// rule, and a tree placed otherwise runs its script as bash.
fn compared_at(port: Port, placed: &Placed) -> Option<Version> {
    match port {
        Port::Rules(_) => placement::checked_as(placed, true)
            .ok()
            .map(Checked::release),
        Port::Pass(..) => placement::checked_as(placed, false)
            .ok()
            .map(Checked::release),
        Port::Sensor { .. } => placement::acted_as(placed, EARLIEST).ok(),
    }
}

/// How a line runs in-process, or why it would run as bash: `nuc gate` ports no check of its
/// script, `nuc check` or `nuc sense` cannot place the release the tree carries, the script of
/// that release has no rule `nuc` ports, no pass, or no sensor at its path, a check's or a pass's
/// line has arguments, `nuc.toml` leaves one of its rules off, `nuc sense` does not take a
/// sensor's arguments, or the tree's script is not the template's of that release, by its blob in
/// the list `carried`.
fn in_process(
    carried: &'static str,
    line: &Line,
    turned_on: Option<&[String]>,
    placed: &Placed,
    blobs: &Blobs,
) -> Result<How, String> {
    let script = line.script.as_str();
    let port =
        ported(script).ok_or_else(|| format!("nuc gate runs {script} in-process nowhere"))?;
    let unplaced = |command: &str, verb: &str| {
        format!(
            "{command} cannot place the template release the tree carries, which {script} {verb} \
             as"
        )
    };
    let (how, release) = match port {
        Port::Rules(table) => {
            let release =
                compared_at(port, placed).ok_or_else(|| unplaced("nuc check", "checks"))?;
            let rules = rules_at(table, release);
            if rules.is_empty() {
                return Err(format!(
                    "{script} of template release v{release}, which the tree carries, has no rule \
                     nuc ports"
                ));
            }
            if *placed == Placed::NoLine && !rules.contains(&TEMPLATE_RELEASE) {
                return Err(format!(
                    "README.md names no template release, so nuc check places the tree only for \
                     {TEMPLATE_RELEASE}, which {script} lacks"
                ));
            }
            if !line.args.is_empty() {
                return Err("nuc gate runs it in-process only without arguments".to_owned());
            }
            if let Some(rule) = first_off(&rules, turned_on) {
                return Err(format!("nuc.toml leaves the rule '{rule}' of {script} off"));
            }
            (How::InProcess(rules), release)
        }
        Port::Sensor { name, last } => {
            let release =
                compared_at(port, placed).ok_or_else(|| unplaced("nuc sense", "reports"))?;
            let first = sense::find(name)
                .ok_or_else(|| format!("nuc sense knows no sensor {name}"))?
                .since;
            if release < first {
                return Err(format!(
                    "{script} of template release v{release}, which the tree carries, is no sensor \
                     nuc ports: nuc reports it from v{first} on"
                ));
            }
            if let Some(last) = last.filter(|last| release > *last) {
                return Err(format!(
                    "{script} of template release v{release}, which the tree carries, is no sensor \
                     nuc ports: the template moved it after v{last}"
                ));
            }
            let args: Vec<&str> = line.args.iter().map(String::as_str).collect();
            if !sense::takes(name, &args) {
                return Err(format!(
                    "nuc sense {name} does not take the arguments '{}'",
                    line.args.join(" ")
                ));
            }
            (How::Sense(name, line.args.clone()), release)
        }
        Port::Pass(since, says) => {
            let release = compared_at(port, placed).ok_or_else(|| {
                format!(
                    "README.md places the tree at no template release nuc decides, the one \
                     {script} is compared at"
                )
            })?;
            if release < since {
                return Err(format!(
                    "{script} of template release v{release}, which the tree carries, has no pass \
                     nuc ports: the template brought it at v{since}"
                ));
            }
            if !line.args.is_empty() {
                return Err("nuc gate passes it in-process only without arguments".to_owned());
            }
            (How::Pass(says), release)
        }
    };
    the_template_s(carried, release, script, blobs)?;
    Ok(how)
}

/// Whether the tree's `script`, and each library the template's script of `release` sources or
/// runs by bash, is the template's of that release by its blob in the list `carried`, of `blobs`;
/// why it is not.
pub fn the_template_s(
    carried: &'static str,
    release: Version,
    script: &str,
    blobs: &Blobs,
) -> Result<(), String> {
    let Some(files) = files_of(carried, release, script) else {
        return Err(format!(
            "nuc carries no blob of {script} of template release v{release}"
        ));
    };
    for (file, template) in files {
        let hashed = blobs.get(&file).map_or(Err("it was not hashed"), |blob| {
            blob.as_ref().map_err(String::as_str)
        });
        let (named, kind) = if file == script {
            (file, "script")
        } else {
            (
                format!("{file}, which {script} sources or runs,"),
                "library",
            )
        };
        match hashed {
            Ok(blob) if blob == template => {}
            Ok(_) => {
                return Err(format!(
                    "{named} is not the template's {kind} of release v{release}, by its blob"
                ));
            }
            Err(why) => return Err(format!("{named} has no blob to compare: {why}")),
        }
    }
    Ok(())
}

/// The plan of a run: each line of the list, in its order, in-process where `nuc gate` ports its
/// script for the release the tree carries, as `placed`, `nuc.toml` turns on every rule the table
/// names for that release, and the script's blob, of `blobs`, is the template's of that release;
/// passed, for a pass of the table, where its line has no argument and its script is the
/// template's of the release the README names; skipped as the self-test of a script a line of the
/// list runs in-process, or of one another command of `nuc` ports; and as bash otherwise, with
/// why. `turned_on` is none where `nuc.toml` cannot be read.
pub fn plan(
    list: &[Line],
    turned_on: Option<&[String]>,
    placed: &Placed,
    blobs: &Blobs,
) -> Vec<Check> {
    plan_over(BLOBS, list, turned_on, placed, blobs)
}

/// The plan of [`plan`], with the template's blobs of the list `carried`.
fn plan_over(
    carried: &'static str,
    list: &[Line],
    turned_on: Option<&[String]>,
    placed: &Placed,
    blobs: &Blobs,
) -> Vec<Check> {
    let runs = |line: &Line| in_process(carried, line, turned_on, placed, blobs);
    let bash = |line: &Line, why: String| How::Bash {
        script: line.script.clone(),
        args: line.args.clone(),
        why,
    };
    list.iter()
        .map(|line| {
            let script = line.script.as_str();
            let how = runs(line).unwrap_or_else(|why| {
                let Some(tested) = tested(script) else {
                    return bash(line, why);
                };
                if let Some((_, command)) = PORTED_ELSEWHERE.iter().find(|(s, _)| *s == tested) {
                    return How::Skipped(format!("{command} ports {tested}"));
                }
                if ported(&tested).is_none() {
                    return bash(line, why);
                }
                let mut lines = list.iter().filter(|other| other.script == tested);
                if lines.clone().any(|other| runs(other).is_ok()) {
                    return How::Skipped(format!("nuc gate runs {tested} in-process"));
                }
                let why = match lines.next() {
                    Some(other) => runs(other).expect_err("no line runs it in-process"),
                    None => format!("no line of the list runs {tested} in-process"),
                };
                bash(line, why)
            });
            Check {
                label: line.label.clone(),
                how,
                sensor: file_name(script).starts_with("sensor-")
                    && script.ends_with(".sh")
                    && !line.args.iter().any(|arg| arg == "--require"),
            }
        })
        .collect()
}

/// The checks `nuc.toml` declares, as checks of the plan after the runner's list, in the order of
/// the file, none of them a sensor (API-command-line-with-branch). A check no step of the
/// workflow `checks.yml`, none where it is absent, runs as one line of its words fails with the
/// finding of the rule `checks/declared`, and does not run (SEC-gate-runs-declared-commands §8).
/// Where the workflow cannot be read, for why, each declared check fails. Where `nuc.toml` cannot
/// be read, for why, one check under [`UNREAD`] fails in their place.
pub fn declared(
    checks: Result<&[Declared], &str>,
    workflow: Result<Option<&[u8]>, &str>,
) -> Vec<Check> {
    match checks {
        Ok(checks) => {
            let unmatched = workflow.map(|workflow| checks_declared::unmatched(checks, workflow));
            checks
                .iter()
                .map(|check| Check {
                    label: check.label.clone(),
                    how: match &unmatched {
                        Err(why) => How::Failed(format!(
                            "nuc: {why}; the check cannot be held to a step of CI\n"
                        )),
                        Ok(unmatched) if unmatched.contains(&check) => {
                            How::Unmatched(checks_declared::finding(check))
                        }
                        Ok(_) => How::Declared(check.clone()),
                    },
                    sensor: false,
                })
                .collect()
        }
        Err(why) => vec![Check {
            label: UNREAD.to_owned(),
            how: How::Failed(format!("nuc: {why}\n")),
            sensor: false,
        }],
    }
}

/// Whether exactly one check carries `label`, byte for byte, as `--only` selects it: a line of the
/// runner's list or a check `nuc.toml` declares. A label no check carries, or two carry, is not
/// decided, and neither is one while `nuc.toml` cannot be read, for why, since the labels it
/// declares are unknown (API-hook-contract-runs-gate).
pub fn only(list: &[Line], checks: Result<&[Declared], &str>, label: &str) -> Result<(), String> {
    let checks = checks.map_err(|why| {
        format!(
            "--only: the label '{label}' cannot be told from the labels nuc.toml declares, since \
             {why} — not decided"
        )
    })?;
    let carriers: Vec<String> = list
        .iter()
        .filter(|line| line.label == label)
        .map(|line| format!("line {} of {RUNNER}", line.number))
        .chain(
            checks
                .iter()
                .filter(|check| check.label == label)
                .map(|check| format!("the check of nuc.toml:{}", check.line)),
        )
        .collect();
    match carriers.as_slice() {
        [_] => Ok(()),
        [] => Err(format!(
            "--only: no check carries the label '{label}', byte for byte — not decided"
        )),
        _ => Err(format!(
            "--only: the label '{label}' names no one check, as {} carry it — not decided",
            carriers.join(" and ")
        )),
    }
}

/// The workflow each declared check stands in as a step (SEC-gate-runs-declared-commands §8).
pub const WORKFLOW: &str = ".github/workflows/checks.yml";

/// The label of the check that fails in place of the checks of a `nuc.toml` that cannot be read.
pub const UNREAD: &str = "The checks nuc.toml declares";

/// Whether the labels of the declared checks differ from those of the runner's list: a label
/// names one check, so a declared check that carries the label of a `run` line is not decided
/// (API-command-line-with-branch).
pub fn clash(list: &[Line], checks: &[Declared]) -> Result<(), String> {
    for check in checks {
        if let Some(line) = list.iter().find(|line| line.label == check.label) {
            return Err(format!(
                "nuc.toml:{}: the check '{}' carries the label of line {} of {RUNNER}, and a \
                 label names one check — not decided",
                check.line, check.label, line.number
            ));
        }
    }
    Ok(())
}

/// What a self-test skipped in changed mode prints on a tree whose runner's `echo` writes these
/// words, the runners up to v0.13.1; [`unchanged`] words the skip for the tree's release.
pub const UNCHANGED: &str =
    "skipped — neither it nor its inputs changed against main; CI runs it\n";

/// What a self-test skipped in changed mode prints from v0.13.2 on, whose runner `echo`es its
/// `skipped_note` without "; CI runs it", since CI's run of a pull request skips such a self-test
/// too. `nuc gate` takes no `--ci`, so the note is the one of a run without it.
const UNCHANGED_NOTE: &str = "skipped — neither it nor its inputs changed against main\n";

/// The release whose runner words the skip of changed mode as [`UNCHANGED_NOTE`].
const NOTE_SINCE: Version = Version(0, 13, 2);

/// What a self-test skipped in changed mode prints in a tree placed as `placed`, as the runner of
/// that release words it, as `placement::decided_as` places it: a tree placed at no release as one
/// of the newest, and one before v0.11.0 as the earliest runners.
pub fn unchanged(placed: &Placed) -> &'static str {
    if placement::decided_as(placed) >= NOTE_SINCE {
        UNCHANGED_NOTE
    } else {
        UNCHANGED
    }
}

/// Whether `script` is a self-test, as the runner's `${script##*/}` matches `test-*.sh`, wherever
/// the file lies (API-gate-reads-closed-runner-forms §6): the one kind of script changed mode may
/// skip.
pub fn is_self_test(script: &str) -> bool {
    file_name(script).starts_with("test-") && script.ends_with(".sh")
}

/// Whether `script` runs in changed mode, as the runner's `needs_run` decides: it is no self-test
/// `test-*.sh`; its `text`, none where it cannot be read, has no `# Inputs:` line, as the
/// first line `grep -m1 '^# Inputs:'` finds, or one that names no path; a path it names does not
/// exist, as `exists` tests it from the root; or a path of `changed` is the self-test itself, a
/// file it names, or lies under a directory it names with a trailing `/`. A text with a NUL byte
/// runs, and so does an `# Inputs:` line that is no UTF-8: grep takes the one for binary and, in a
/// UTF-8 locale, suppresses the other, and prints no line the runner could read inputs from.
pub fn needs_run(
    script: &str,
    text: Option<&[u8]>,
    exists: impl Fn(&[u8]) -> bool,
    changed: &[Vec<u8>],
) -> bool {
    if !is_self_test(script) {
        return true;
    }
    let Some(text) = text.filter(|text| !text.contains(&0)) else {
        return true;
    };
    let Some(line) = bash::sed_lines(text).find(|line| line.starts_with(b"# Inputs:")) else {
        return true;
    };
    if std::str::from_utf8(line).is_err() {
        return true;
    }
    let inputs = bash::awk_fields(&line[b"# Inputs:".len()..]);
    if inputs.is_empty() || !inputs.iter().all(|path| exists(path)) {
        return true;
    }
    changed.iter().any(|c| {
        c.as_slice() == script.as_bytes()
            || inputs.iter().any(|path| {
                if path.ends_with(b"/") {
                    c.starts_with(path)
                } else {
                    c.as_slice() == *path
                }
            })
    })
}

/// What a skipped self-test prints, for why it is skipped, a line as the runner's `echo` writes.
pub fn skipped(why: &str) -> String {
    format!("skipped — {why}; CI runs it\n")
}

/// The report of a run on the standard error, written as its checks end
/// (API-gate-reads-closed-runner-forms §9):
/// each check's line once it and every check before it in the
/// list have ended, with its findings for the standard output, and the slowest check and the
/// summary once all have. The bytes of each stream are those of a report written at the end; only
/// the moment each line is written moves.
pub struct Report {
    verbose: bool,
    labels: Vec<String>,
    waiting: Vec<Option<(Vec<u8>, Ran)>>,
    shown: Vec<Ran>,
}

/// The findings and the line of each check due, in the order of the list.
pub type Due = Vec<(Vec<u8>, Vec<u8>)>;

/// What a check of the plan that never ended prints, which fails it: a defect of `nuc`, which
/// fails closed rather than leaving the check out of the report.
pub const NEVER_ENDED: &str = "nuc gate: the check never ended, a defect of nuc\n";

impl Report {
    /// The report of a plan whose checks carry `labels`, in its order, each shown whole where the
    /// run is `verbose`.
    pub fn new(labels: Vec<String>, verbose: bool) -> Self {
        Self {
            verbose,
            waiting: labels.iter().map(|_| None).collect(),
            labels,
            shown: Vec::new(),
        }
    }

    /// The check `n` of the plan has ended, with its `findings` and how it ran: the findings and
    /// the line of each check now due, in the order of the list. None is due while a check before
    /// it has not ended; once it has, each that ended after it is due with it.
    pub fn ended(&mut self, n: usize, findings: Vec<u8>, run: Ran) -> Due {
        self.waiting[n] = Some((findings, run));
        let mut due = Vec::new();
        while let Some(slot) = self.waiting.get_mut(self.shown.len())
            && let Some((findings, run)) = slot.take()
        {
            due.push((findings, line(&run, self.verbose)));
            self.shown.push(run);
        }
        due
    }

    /// The end of the report once the run is over, the run having taken `took` seconds: the
    /// findings and the line of each check still due, and the slowest check and the summary, and
    /// whether a check failed. A check of the plan that never ended fails with
    /// [`NEVER_ENDED`], so that the run cannot pass without it.
    pub fn end(mut self, took: u64) -> (Due, Vec<u8>, bool) {
        let mut due = Vec::new();
        for n in 0..self.waiting.len() {
            if n >= self.shown.len() && self.waiting[n].is_none() {
                let never = Ran {
                    label: self.labels[n].clone(),
                    seconds: None,
                    verdict: Verdict::Failed(NEVER_ENDED.into()),
                    sensor: false,
                };
                due.extend(self.ended(n, Vec::new(), never));
            }
        }
        let (end, failed) = summary(&self.shown, took);
        (due, end, failed)
    }
}

/// A check's line in the report, as the runner words it: its last line where it passed, or all it
/// printed where it failed or the run is `verbose`. What a check printed stands in it byte for
/// byte, each line ending at a line feed as `grep` reads it (Q-10). All it printed follows its
/// header unchanged, with no line feed added, as the runner's `cat` passes it on.
fn line(run: &Ran, verbose: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let took_s = run.seconds.map(|s| format!(" ({s} s)")).unwrap_or_default();
    let printed = match &run.verdict {
        Verdict::Passed(printed) | Verdict::Skipped(printed) | Verdict::Failed(printed) => printed,
    };
    if verbose || matches!(run.verdict, Verdict::Failed(_)) {
        out.extend_from_slice(format!("\n==> {}{took_s}\n", run.label).as_bytes());
        out.extend_from_slice(printed);
        return out;
    }
    let lines: Vec<&[u8]> = printed
        .strip_suffix(b"\n")
        .unwrap_or(printed)
        .split(|&b| b == b'\n')
        .collect();
    let shown: Vec<&[u8]> = lines
        .iter()
        .copied()
        .filter(|line| !line.iter().all(|&b| bash::is_space(b)))
        .collect();
    if run.sensor {
        // A sensor shows its first line and how many more it has.
        out.extend_from_slice(format!("sensor: {}{took_s}", run.label).as_bytes());
        if let Some(first) = shown.first() {
            out.extend_from_slice(" — ".as_bytes());
            out.extend_from_slice(first);
        }
        match shown.len().saturating_sub(1) {
            0 => {}
            1 => out.extend_from_slice(b" (+1 line; --verbose shows them)"),
            n => out.extend_from_slice(format!(" (+{n} lines; --verbose shows them)").as_bytes()),
        }
        out.push(b'\n');
        return out;
    }
    // A check shows its last line, and each other line that says it skipped something.
    let last = shown.last().copied().unwrap_or(b"");
    out.extend_from_slice(format!("ok: {}{took_s}", run.label).as_bytes());
    if !last.is_empty() {
        out.extend_from_slice(" — ".as_bytes());
        out.extend_from_slice(last);
    }
    out.push(b'\n');
    for line in &lines {
        if *line != last && bash::contains(&line.to_ascii_lowercase(), b"skip") {
            out.extend_from_slice(b"    ");
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out
}

/// The end of the report: the slowest check and the seconds of the run, and that all checks passed,
/// or which failed. Whether one failed comes with it.
fn summary(runs: &[Ran], took: u64) -> (Vec<u8>, bool) {
    let mut out = vec![b'\n'];
    let mut slowest: Option<(&str, u64)> = None;
    for run in runs {
        if let Some(s) = run.seconds
            && slowest.is_none_or(|(_, most)| s > most)
        {
            slowest = Some((&run.label, s));
        }
    }
    let failed: Vec<&str> = runs
        .iter()
        .filter(|run| matches!(run.verdict, Verdict::Failed(_)))
        .map(|run| run.label.as_str())
        .collect();
    if let Some((label, s)) = slowest {
        out.extend_from_slice(
            format!("Slowest: {label}, {s} s; the run took {took} s.\n").as_bytes(),
        );
    }
    if failed.is_empty() {
        out.extend_from_slice(b"All checks passed.\n");
    } else {
        out.extend_from_slice(b"FAILED:\n");
        for label in &failed {
            out.extend_from_slice(format!("  - {label}\n").as_bytes());
        }
    }
    (out, !failed.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{HOOK_PINS, RELEASES};

    /// The report of `runs` as a run that printed it at the end wrote it on the standard error, and
    /// whether a check failed.
    fn report(runs: &[Ran], took: u64, verbose: bool) -> (Vec<u8>, bool) {
        let labels = runs.iter().map(|run| run.label.clone()).collect();
        let mut report = Report::new(labels, verbose);
        let mut out = Vec::new();
        for (n, run) in runs.iter().enumerate() {
            for (_, line) in report.ended(n, Vec::new(), run.clone()) {
                out.extend(line);
            }
        }
        let (due, end, failed) = report.end(took);
        assert!(due.is_empty(), "each check ended");
        out.extend(end);
        (out, failed)
    }

    /// A check of the plan that never ended fails at the end of the run, shown in its place in
    /// the list with the checks after it that ended, and named under the failed ones, so that a
    /// run whose other checks all passed does not pass.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn a_check_that_never_ended_fails_the_run() {
        let passed = |label: &str| Ran {
            label: label.to_owned(),
            seconds: Some(0),
            verdict: Verdict::Passed(format!("{label}\n").into_bytes()),
            sensor: false,
        };
        let labels = ["A", "B", "C"].map(str::to_owned).to_vec();
        let mut report = Report::new(labels, false);
        assert_eq!(report.ended(0, Vec::new(), passed("A")).len(), 1);
        assert!(
            report
                .ended(2, b"finding\n".to_vec(), passed("C"))
                .is_empty()
        );
        let (due, end, failed) = report.end(0);
        assert!(failed);
        assert_eq!(
            due,
            [
                (Vec::new(), format!("\n==> B\n{NEVER_ENDED}").into_bytes()),
                (
                    b"finding\n".to_vec(),
                    b"ok: C (0 s) \xe2\x80\x94 C\n".to_vec()
                ),
            ]
        );
        assert_eq!(
            String::from_utf8(end).expect("UTF-8"),
            "\nSlowest: A, 0 s; the run took 0 s.\nFAILED:\n  - B\n"
        );
    }

    /// Each check's findings and line are due once it and every check before it in the list have
    /// ended, in the order of the list, whatever order the checks end in; what is due, put
    /// together, and the end are byte for byte the report of a run that printed it at the end.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn the_report_shows_each_check_once_every_check_before_it_has_ended() {
        let check = |label: &str, seconds: u64, verdict: Verdict| Ran {
            label: label.to_owned(),
            seconds: Some(seconds),
            verdict,
            sensor: false,
        };
        let runs = [
            check("A", 0, Verdict::Failed(b"why\n".to_vec())),
            check("B", 9, Verdict::Passed(b"b\n".to_vec())),
            check("C", 9, Verdict::Passed(b"c\n".to_vec())),
            check("D", 1, Verdict::Failed(b"d\n".to_vec())),
        ];
        let findings = |n: usize| format!("finding {n}\n").into_bytes();
        for verbose in [false, true] {
            for order in [[0, 1, 2, 3], [3, 1, 0, 2], [2, 3, 1, 0], [1, 0, 3, 2]] {
                let labels = runs.iter().map(|run| run.label.clone()).collect();
                let mut printing = Report::new(labels, verbose);
                let (mut out, mut err) = (Vec::new(), Vec::new());
                let mut shown = 0;
                for (i, &n) in order.iter().enumerate() {
                    let due = printing.ended(n, findings(n), runs[n].clone());
                    for (found, line_) in due {
                        assert_eq!(found, findings(shown), "{order:?}");
                        assert_eq!(line_, line(&runs[shown], verbose), "{order:?}");
                        out.extend(found);
                        err.extend(line_);
                        shown += 1;
                    }
                    // Shown are all checks up to the first that has not ended.
                    let waiting = (0..runs.len()).find(|k| !order[..=i].contains(k));
                    assert_eq!(shown, waiting.unwrap_or(runs.len()), "{order:?} after {n}");
                }
                let (due, end, failed) = printing.end(7);
                assert!(due.is_empty(), "{order:?}");
                err.extend(end);
                assert!(failed);
                assert_eq!(out, (0..runs.len()).flat_map(findings).collect::<Vec<u8>>());
                assert_eq!(err, report(&runs, 7, verbose).0, "{order:?}");
            }
        }
    }

    #[test]
    fn the_declared_checks_follow_the_list_and_a_label_of_the_list_is_not_decided() {
        let text = "minimum = \"0.3.0\"\nrules = []\n[[check]]\nlabel = \"Format\"\n\
                    run = [\"cargo\", \"fmt\"]\n";
        let checks = crate::config::load(text, Version(0, 3, 0))
            .expect("read")
            .checks;
        let workflow = b"jobs:\n  build:\n    steps:\n      - run: cargo fmt\n";
        let planned = declared(Ok(&checks), Ok(Some(workflow)));
        assert_eq!(planned.len(), 1);
        assert_eq!(planned[0].label, "Format");
        assert_eq!(planned[0].how, How::Declared(checks[0].clone()));
        assert!(!planned[0].sensor);
        assert_eq!(
            declared(Ok(&checks), Ok(None))[0].how,
            How::Unmatched(checks_declared::finding(&checks[0]))
        );
        assert!(matches!(
            &declared(Ok(&checks), Err("unreadable"))[0].how,
            How::Failed(why) if why == "nuc: unreadable; the check cannot be held to a step of CI\n"
        ));
        let failed = declared(Err("why"), Ok(Some(workflow)));
        assert_eq!(failed[0].label, UNREAD);
        assert_eq!(failed[0].how, How::Failed("nuc: why\n".to_owned()));
        let list = read_list(b"run \"Docs\" scripts/check-docs.sh\nrun \"Format\" scripts/f.sh\n")
            .expect("read");
        assert_eq!(
            clash(&list, &checks),
            Err(
                "nuc.toml:3: the check 'Format' carries the label of line 2 of \
                 scripts/check-all.sh, and a label names one check — not decided"
                    .to_owned()
            )
        );
        assert_eq!(clash(&list[..1], &checks), Ok(()));
    }

    #[test]
    fn the_job_count_is_a_number_from_one_up_or_the_processors() {
        assert_eq!(jobs(None, 8), Ok(8));
        assert_eq!(jobs(Some(""), 8), Ok(8));
        assert_eq!(jobs(None, 0), Ok(1));
        assert_eq!(jobs(Some("1"), 8), Ok(1));
        assert_eq!(jobs(Some("40"), 8), Ok(40));
        for refused in [
            "0",
            "01",
            "-1",
            "+2",
            " 2",
            "2 ",
            "four",
            "1.5",
            "99999999999999999999999",
        ] {
            assert_eq!(
                jobs(Some(refused), 8),
                Err(format!(
                    "NUC_GATE_JOBS is '{refused}', not a number of checks from 1 up — not decided"
                )),
                "{refused}"
            );
        }
    }

    const LIST: &[u8] = b"#!/usr/bin/env bash\nrun() {\n  :\n}\n\
        run \"Documentation self-test\" scripts/test-check-docs.sh\n\
        \trun  \"Documentation consistency\"  scripts/check-docs.sh \n";

    /// The rules the table names for a script at every release.
    fn rules_of(script: &str) -> Vec<String> {
        let Some(Port::Rules(table)) = ported(script) else {
            panic!("{script} maps to rules");
        };
        table.iter().map(|id| (*id).to_owned()).collect()
    }

    /// The list of one line that runs `script`, which may lie under `scripts/host/`, where the
    /// runner's host loop runs it.
    fn line_of(script: &str) -> Vec<Line> {
        let mut list = read_list(b"run \"C\" scripts/c.sh\n").expect("readable");
        script.clone_into(&mut list[0].script);
        list
    }

    fn docs_on() -> Vec<String> {
        rules_of("scripts/check-docs.sh")
    }

    const NEWEST: Placed = Placed::At(HOOK_PINS);

    /// The template's blob of every ported script at `release`, and of each library it sources,
    /// as a tree that carries each unchanged; none for a script that release lacks.
    fn kept(release: Version) -> Blobs {
        PORTED
            .iter()
            .filter_map(|(script, _)| template_files(release, script))
            .flatten()
            .map(|(file, blob)| (file, Ok(blob.to_owned())))
            .collect()
    }

    /// The plan of a tree that carries the template's scripts of the release it is placed at.
    fn planned(
        list: &[Line],
        turned_on: Option<&[String]>,
        placed: Placed,
    ) -> Result<Vec<Check>, String> {
        let release = match placed {
            Placed::At(release) => release,
            _ => newest(),
        };
        plan_of(list, turned_on, placed.clone(), &kept(release))
    }

    /// The plan, or the label and why of its first line that runs as bash.
    fn plan_of(
        list: &[Line],
        turned_on: Option<&[String]>,
        placed: Placed,
        blobs: &Blobs,
    ) -> Result<Vec<Check>, String> {
        let plan = super::plan(list, turned_on, &placed, blobs);
        let first = plan.iter().find_map(|check| match &check.how {
            How::Bash { why, .. } => Some(format!("{}: {why}", check.label)),
            _ => None,
        });
        first.map_or(Ok(plan), Err)
    }

    #[test]
    fn the_list_is_read_as_the_rule_reads_it_with_its_line_numbers() {
        let list = read_list(LIST).expect("readable");
        let read: Vec<_> = list
            .iter()
            .map(|line| (line.number, line.label.as_str(), line.script.as_str()))
            .collect();
        assert_eq!(
            read,
            [
                (5, "Documentation self-test", "scripts/test-check-docs.sh"),
                (6, "Documentation consistency", "scripts/check-docs.sh"),
            ]
        );
        let args = read_list(b"run \"Ref\" scripts/sensor-action-refs.sh --require sha\n")
            .expect("readable");
        assert_eq!(args[0].args, ["--require", "sha"]);
    }

    #[test]
    fn a_line_a_shell_would_read_otherwise_is_not_decided() {
        for line in [
            &b"run \"A\" scripts/a.sh 'x'\n"[..],
            b"run \"A\" scripts/a.sh>out\n",
            b"run \"A\" scripts/a.sh-x\n",
            b"run \"A\" scripts/a.sh # note\n",
            b"run \"A`x`\" scripts/a.sh\n",
            b"run \"A\" scripts/a.sh\r\n",
            b"\x0brun \"A\" scripts/a.sh\n",
            b"run \"A\" lib/a.sh\n",
            b"run\n",
        ] {
            let refusal = read_list(line).expect_err("not decided");
            assert!(
                refusal.starts_with("scripts/check-all.sh:1: cannot read"),
                "{refusal}"
            );
        }
    }

    #[test]
    fn a_ported_check_runs_in_process_only_where_every_rule_is_on() {
        let list = read_list(LIST).expect("readable");
        let on = docs_on();
        let plan = planned(&list, Some(&on), NEWEST).expect("planned");
        assert_eq!(
            plan[0].how,
            How::Skipped("nuc gate runs scripts/check-docs.sh in-process".to_owned())
        );
        // Every rule the script of v0.12.0 has: docs/check-tables comes at v0.13.0.
        let of_release: Vec<&str> = on
            .iter()
            .map(String::as_str)
            .filter(|id| *id != "docs/check-tables")
            .collect();
        assert_eq!(on.len(), of_release.len() + 1);
        assert!(matches!(&plan[1].how, How::InProcess(rules) if *rules == of_release));
        // nuc.toml unreadable: in-process, where the check fails on it.
        assert!(planned(&list, None, NEWEST).is_ok());
        let off: Vec<String> = on.iter().skip(1).cloned().collect();
        let refusal = planned(&list, Some(&off), NEWEST).expect_err("as bash");
        assert!(
            refusal.starts_with("Documentation self-test: ") && refusal.contains(&on[0]),
            "{refusal}"
        );
    }

    #[test]
    fn a_line_with_arguments_or_a_script_nuc_does_not_port_runs_as_bash() {
        let on = docs_on();
        for (text, why) in [
            (
                &b"run \"D\" scripts/check-docs.sh --x\n"[..],
                "in-process only without arguments",
            ),
            (b"run \"S\" scripts/check-shell.sh\n", "in-process nowhere"),
            (
                b"run \"T\" scripts/test-check-shell.sh\n",
                "in-process nowhere",
            ),
        ] {
            let list = read_list(text).expect("readable");
            let refusal = planned(&list, Some(&on), NEWEST).expect_err("as bash");
            assert!(refusal.contains(why), "{refusal}");
        }
    }

    #[test]
    fn a_self_test_is_skipped_only_where_a_line_runs_its_script_in_process() {
        let on = docs_on();
        let alone = read_list(b"run \"T\" scripts/test-check-docs.sh\n").expect("readable");
        let refusal = planned(&alone, Some(&on), NEWEST).expect_err("as bash");
        assert!(
            refusal.contains("no line of the list runs scripts/check-docs.sh in-process"),
            "{refusal}"
        );
        let list = read_list(LIST).expect("readable");
        let refusal = planned(&list, Some(&on), Placed::NoReadme).expect_err("as bash");
        assert!(
            refusal.starts_with("Documentation self-test: ")
                && refusal.contains("cannot place the template release"),
            "{refusal}"
        );
    }

    #[test]
    fn the_report_words_each_check_as_the_runner_does() {
        let runs = [
            Ran {
                label: "Self-test".to_owned(),
                seconds: None,
                verdict: Verdict::Skipped(skipped("nuc gate runs scripts/a.sh in-process").into()),
                sensor: false,
            },
            Ran {
                label: "A".to_owned(),
                seconds: Some(2),
                verdict: Verdict::Passed(b"first\nlast\n\n".to_vec()),
                sensor: false,
            },
            Ran {
                label: "B".to_owned(),
                seconds: Some(1),
                verdict: Verdict::Failed(b"why".to_vec()),
                sensor: false,
            },
        ];
        let (text, failed) = report(&runs, 3, false);
        let text = String::from_utf8(text).expect("UTF-8");
        assert!(failed);
        assert_eq!(
            text,
            "ok: Self-test — skipped — nuc gate runs scripts/a.sh in-process; CI runs it\n\
             ok: A (2 s) — last\n\n==> B (1 s)\nwhy\n\
             Slowest: A, 2 s; the run took 3 s.\nFAILED:\n  - B\n"
        );
        let (text, failed) = report(&runs[..2], 2, true);
        let text = String::from_utf8(text).expect("UTF-8");
        assert!(!failed);
        assert!(
            text.starts_with(
                "\n==> Self-test\nskipped — nuc gate runs scripts/a.sh in-process; CI runs it\n\
                 \n==> A (2 s)\nfirst\nlast\n\n\n"
            ),
            "{text}"
        );
        assert!(text.ends_with("All checks passed.\n"), "{text}");
    }

    /// The table holds: each mapped rule is a rule `nuc` knows, which `tests/parity/releases.tsv`
    /// places in the same script, not gone before v0.11.0; each sensor is one `nuc sense` knows,
    /// of its script under `scripts/` or a host's directory, its entries one after another; every
    /// rule that table places in a script of the table, and every sensor, stands in it; and the
    /// shell lint is none of them. The release a rule or a sensor reports from is its own, which
    /// `tests/releases.rs` holds to its row.
    /// Verifies: API-gate-reads-closed-runner-forms, ARCH-rules-git-gate-runs-bash
    #[test]
    fn the_table_names_rules_nuc_knows_and_sensors_nuc_sense_knows() {
        let rows: Vec<Vec<&str>> = include_str!("../tests/parity/releases.tsv")
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.split('\t').collect())
            .collect();
        let mut named = Vec::new();
        for (script, port) in PORTED {
            match port {
                Port::Rules(table) => {
                    for id in *table {
                        assert!(crate::rules::find(id).is_some(), "{id}: no rule nuc knows");
                        let row = rows
                            .iter()
                            .find(|row| row[0] == *id)
                            .unwrap_or_else(|| panic!("{id}: no row of releases.tsv"));
                        assert_eq!(row[1], *script, "{id}");
                        assert_ne!(row[3], "gone", "{id}");
                        named.push(*id);
                    }
                }
                Port::Sensor { name, .. } => {
                    assert!(
                        sense::find(name).is_some(),
                        "{name}: no sensor nuc sense knows"
                    );
                    let in_host = script
                        .strip_prefix("scripts/host/")
                        .and_then(|rest| rest.split_once('/'))
                        .is_some_and(|(host, file)| {
                            !host.is_empty() && file == format!("sensor-{name}.sh")
                        });
                    assert!(
                        *script == format!("scripts/sensor-{name}.sh") || in_host,
                        "{script}: not the script of {name}"
                    );
                }
                Port::Pass(since, _) => {
                    assert!(*since > EARLIEST, "{script}: a pass from v{since}");
                    let table = format!(
                        "{}.txt",
                        file_name(script).strip_suffix(".sh").expect("a script")
                    );
                    let (_, text) = PASS_TABLES
                        .iter()
                        .find(|(name, _)| *name == table)
                        .unwrap_or_else(|| panic!("{script}: no copy tests/passes/{table}"));
                    if let Err(why) = passes_without_a_pull_request(text) {
                        panic!("{script}: {why}");
                    }
                    if let Err(why) = copied_since(PASS_BLOBS, &table, BLOBS, script) {
                        panic!("{why}");
                    }
                }
            }
        }
        assert_eq!(
            unnamed(&rows, PORTED),
            Vec::<&str>::new(),
            "not in the table"
        );
        for sensor in sense::ALL {
            if let Err(why) = sensor_entries(PORTED, sensor.name, sensor.since) {
                panic!("{why}");
            }
        }
        assert_eq!(ported("scripts/check-shell.sh"), None);
    }

    /// The release of the blob list just after `last`, the one a moved sensor's file comes at
    /// its new path; none past the newest.
    fn release_after(last: Version) -> Option<Version> {
        blob_lines()
            .map(|(release, ..)| release)
            .filter(|release| *release > last)
            .min()
    }

    /// Why the entries of the sensor `name` in `table` do not port it from `since` on, the release
    /// `nuc sense` reports it from: one after another, each but the last up to its last release
    /// and the last without one, the first one's script carried by the blob list from `since`, and
    /// each next one's from the first release of the blob list after the last of the one before.
    fn sensor_entries(table: &[(&str, Port)], name: &str, since: Version) -> Result<(), String> {
        let mut entries: Vec<(&str, Option<Version>)> = table
            .iter()
            .filter_map(|(script, port)| match *port {
                Port::Sensor { name: n, last } if n == name => Some((*script, last)),
                _ => None,
            })
            .collect();
        entries.sort_by_key(|(_, last)| (last.is_none(), *last));
        let carried_from = |script: &str| {
            blob_lines()
                .filter(|(_, _, file, _)| file == script)
                .map(|(release, ..)| release)
                .min()
        };
        let Some((first, _)) = entries.first() else {
            return Err(format!("{name}: no entry in the table"));
        };
        if carried_from(first) != Some(since) {
            return Err(format!(
                "{name}: the blob list carries {first} not from v{since}, the release nuc sense \
                 reports it from"
            ));
        }
        for pair in entries.windows(2) {
            let ((_, last), (next, _)) = (pair[0], pair[1]);
            let after = last.and_then(release_after);
            if after.is_none() || carried_from(next) != after {
                return Err(format!(
                    "{name}: the entry of {next} does not follow the one before it"
                ));
            }
        }
        match entries.last() {
            Some((_, Some(last))) => Err(format!("{name}: its last entry ends at v{last}")),
            _ => Ok(()),
        }
    }

    /// The copies under `tests/passes/` of the template's tables of the scripts the table maps
    /// to a pass, each pinned in `tests/passes.blobs`, which `scripts/check-parity.sh` holds to
    /// the template's tag.
    const PASS_TABLES: [(&str, &str); 1] = [(
        "check-fixups.txt",
        include_str!("../tests/passes/check-fixups.txt"),
    )];

    /// The pins of the copies under `tests/passes/`, `<release> <blob> <file>` a line.
    const PASS_BLOBS: &str = include_str!("../tests/passes.blobs");

    /// Why the copy `table`, pinned in `pins`, is older than the newest release of the blob list
    /// `carried` with a line of `script`: a pass whose script the gate accepts at a later release
    /// would be held to the cases of an older table. None where no release has a line of it.
    fn copied_since(
        pins: &str,
        table: &str,
        carried: &'static str,
        script: &str,
    ) -> Result<(), String> {
        let copied = pins
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .find_map(|line| {
                let mut fields = line.split(' ');
                let release = Version::parse(fields.next()?.strip_prefix('v')?)?;
                (fields.nth(1)? == table).then_some(release)
            })
            .ok_or_else(|| format!("tests/passes.blobs: no line of {table}"))?;
        let accepted = lines_of(carried)
            .filter(|(_, _, file, _)| file == script)
            .map(|(release, ..)| release)
            .max();
        match accepted {
            Some(newest) if newest > copied => Err(format!(
                "tests/passes/{table} is the copy of v{copied}, older than v{newest}, the newest \
                 release whose {script} nuc gate passes: copy it anew from that tag"
            )),
            _ => Ok(()),
        }
    }

    /// The copy of a pass's table is no older than the newest release whose script the gate
    /// accepts: the pin of v0.13.2 holds over the lines of v0.13.0 to v0.13.2, and fails over a
    /// line of v0.13.3; a table without a pin fails.
    #[test]
    fn the_copy_of_a_pass_s_table_is_no_older_than_the_script_the_gate_accepts() {
        let pins =
            "# a comment\n\nv0.13.2 b3d588942203995ca8ca2e780c0375239b1cb797 check-fixups.txt\n";
        let table = "check-fixups.txt";
        assert_eq!(
            copied_since(pins, table, FIXUPS_CARRIED, FIXUPS_SCRIPT),
            Ok(())
        );
        assert_eq!(copied_since(pins, table, BLOBS, FIXUPS_SCRIPT), Ok(()));
        let later: &'static str = Box::leak(
            format!(
                "{FIXUPS_CARRIED}v0.13.3 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh\n"
            )
            .into_boxed_str(),
        );
        assert!(
            copied_since(pins, table, later, FIXUPS_SCRIPT)
                .is_err_and(|why| why.contains("older than v0.13.3")),
        );
        assert!(copied_since(pins, "other.txt", FIXUPS_CARRIED, FIXUPS_SCRIPT).is_err());
    }

    /// Why a table of the template's fixtures does not hold its script to a pass without
    /// arguments: a case without a pull request into `main`, which passes no arguments, or names
    /// another branch to go into, that does not pass by the key `history/check:none`, or no case
    /// without arguments at all. A case is a line whose first field is `pass` or `fail`, of the
    /// fields `<want> | <key> | <name> | <arguments> | <history>`, `-` for no arguments.
    fn passes_without_a_pull_request(table: &str) -> Result<usize, String> {
        let mut bare = 0;
        for line in table.lines() {
            let fields: Vec<&str> = line.split(" | ").collect();
            let [want @ ("pass" | "fail"), key, name, args, ..] = fields[..] else {
                continue;
            };
            let into = args.split(' ').next().unwrap_or_default();
            if args != "-" && into == "main" {
                continue;
            }
            if (want, key) != ("pass", "history/check:none") {
                return Err(format!(
                    "the case '{name}', without a pull request into main, is '{want} | {key}'"
                ));
            }
            bare += usize::from(args == "-");
        }
        if bare == 0 {
            return Err("no case without arguments".to_owned());
        }
        Ok(bare)
    }

    /// The table of the fixups check holds it to a pass: its one case without arguments passes by
    /// the key `history/check:none`, as do its cases into another branch. A copy whose case
    /// without arguments fails, or that has none, does not.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn a_pass_is_held_to_the_cases_of_its_table_without_a_pull_request() {
        let (_, text) = PASS_TABLES[0];
        assert_eq!(passes_without_a_pull_request(text), Ok(1));
        let bare =
            "pass | history/check:none | without a pull request, a fixup is not judged | - |";
        assert!(text.contains(bare), "{text}");
        let failing = text.replace(bare, &bare.replacen("pass", "fail", 1));
        assert!(passes_without_a_pull_request(&failing).is_err());
        let judged = text.replace(
            bare,
            &bare.replace("history/check:none", "history/check:passed"),
        );
        assert!(passes_without_a_pull_request(&judged).is_err());
        let none = text.replace(bare, "");
        assert_eq!(
            passes_without_a_pull_request(&none),
            Err("no case without arguments".to_owned())
        );
        for into in [
            "pass | history/check:none | a pull request into a feat/ branch carries a fixup |",
            "pass | history/check:none | a branch whose name starts with main is not main |",
        ] {
            assert!(text.contains(into), "{into}");
            let failing = text.replace(into, &into.replacen("pass", "fail", 1));
            assert!(passes_without_a_pull_request(&failing).is_err(), "{into}");
        }
    }

    /// The rules that `releases.tsv` places in a script whose rules the table maps, not gone, that
    /// `table` does not name.
    fn unnamed<'a>(rows: &[Vec<&'a str>], table: &[(&str, Port)]) -> Vec<&'a str> {
        let named: Vec<&str> = table
            .iter()
            .flat_map(|(_, port)| match port {
                Port::Rules(rules) => rules.to_vec(),
                Port::Sensor { .. } | Port::Pass(..) => Vec::new(),
            })
            .collect();
        rows.iter()
            .filter(|row| {
                table
                    .iter()
                    .any(|(script, port)| *script == row[1] && matches!(port, Port::Rules(_)))
                    && row[3] != "gone"
                    && !named.contains(&row[0])
            })
            .map(|row| row[0])
            .collect()
    }

    /// A rule the table named stays held, whatever release its bash changed at: the table without
    /// `docs/adr-refs`, `docs/prose-width`, or `budget/size` fails.
    #[test]
    fn the_table_without_a_rule_it_named_fails() {
        let rows: Vec<Vec<&str>> = include_str!("../tests/parity/releases.tsv")
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.split('\t').collect())
            .collect();
        for dropped in ["docs/adr-refs", "docs/prose-width", "budget/size"] {
            let table: Vec<(&str, Port)> = PORTED
                .iter()
                .map(|&(script, port)| match port {
                    Port::Rules(rules) => {
                        let kept: Vec<&'static str> =
                            rules.iter().copied().filter(|id| *id != dropped).collect();
                        (script, Port::Rules(Box::leak(kept.into_boxed_slice())))
                    }
                    Port::Sensor { .. } | Port::Pass(..) => (script, port),
                })
                .collect();
            assert_eq!(unnamed(&rows, &table), [dropped]);
        }
    }

    /// The gate names a rule for a script of a release by the release the rule reports from, which
    /// the rule names itself: the GitHub adapter's rules, of v0.13.1, for none of v0.13.0 and for
    /// each of v0.13.1. An ID no rule has stays named at every release, and a plan whose
    /// `nuc.toml` turns on every rule of `nuc` runs the script as bash, naming that ID.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn a_rule_is_named_from_the_release_the_rule_reports_from() {
        let (v0_13_0, v0_13_1) = (Version(0, 13, 0), Version(0, 13, 1));
        let Some(Port::Rules(github)) = ported("scripts/host/github/check-github.sh") else {
            panic!("the adapter's check maps to rules");
        };
        for id in github {
            assert_eq!(crate::rules::find(id).map(|rule| rule.since), Some(v0_13_1));
        }
        assert_eq!(rules_at(github, v0_13_0), Vec::<&str>::new());
        assert_eq!(rules_at(github, v0_13_1), github);
        let stale = ["docs/links", "docs/nothing"];
        assert_eq!(rules_at(&stale, EARLIEST), stale);
        let every: Vec<String> = crate::rules::ALL
            .iter()
            .map(|rule| rule.id.to_owned())
            .collect();
        let named = rules_at(&stale, v0_13_1);
        assert_eq!(first_off(&named, Some(&every)), Some("docs/nothing"));
    }

    #[test]
    fn an_unread_list_names_a_newer_nuc_only_past_the_newest_release() {
        let Version(major, minor, patch) = newest();
        let why = || String::from("cannot read it — not decided");
        let newer = unread_list(why(), &Placed::At(Version(major, minor, patch + 1)));
        assert!(newer.starts_with("cannot read it — not decided; README.md names"));
        assert!(newer.ends_with(config::INSTALL), "{newer}");
        for placed in [
            Placed::At(newest()),
            Placed::At(EARLIEST),
            Placed::NoLine,
            Placed::NoReadme,
            Placed::Unplaceable(String::new()),
            Placed::Before(Version(0, 10, 0)),
        ] {
            assert_eq!(unread_list(why(), &placed), why(), "{placed:?}");
        }
    }

    #[test]
    fn a_rule_the_script_of_the_carried_release_lacks_is_not_named() {
        let list = read_list(
            b"run \"Dev Container\" scripts/check-devcontainer.sh\nrun \"Hooks pin\" scripts/check-hooks.sh\n",
        )
        .expect("readable");
        let mut on = rules_of("scripts/check-devcontainer.sh");
        on.retain(|id| id != "devcontainer/nuc");
        on.extend(rules_of("scripts/check-hooks.sh"));
        let v0_11_1 = Placed::At(Version(0, 11, 1));
        let plan_dc = planned(&list[..1], Some(&on), v0_11_1.clone()).expect("in-process");
        assert!(
            matches!(&plan_dc[0].how, How::InProcess(rules) if rules.len() == 6 && !rules.contains(&"devcontainer/nuc"))
        );
        let refusal = planned(&list[..1], Some(&on), NEWEST).expect_err("as bash");
        assert!(refusal.contains("'devcontainer/nuc'"), "{refusal}");
        let refusal = planned(&list[1..], Some(&on), v0_11_1).expect_err("as bash");
        assert!(
            refusal.contains("scripts/check-hooks.sh of template release v0.11.1, which the tree carries, has no rule nuc ports"),
            "{refusal}"
        );
        assert!(planned(&list[1..], Some(&on), NEWEST).is_ok());
    }

    #[test]
    fn a_sensor_runs_in_process_with_the_arguments_nuc_sense_takes() {
        let list = read_list(
            b"run \"A\" scripts/sensor-action-refs.sh --require sha\n\
              run \"B\" scripts/sensor-backlog.sh\n\
              run \"C\" scripts/test-check-all.sh\n\
              run \"D\" scripts/test-ready-for-main.sh\n\
              run \"E\" scripts/test-drop-merged-branch.sh\n",
        )
        .expect("readable");
        let plan = planned(&list, None, NEWEST).expect("planned");
        assert_eq!(
            plan[0].how,
            How::Sense(
                "action-refs",
                vec!["--require".to_owned(), "sha".to_owned()]
            )
        );
        assert!(!plan[0].sensor, "a --require shows as a check");
        assert_eq!(plan[1].how, How::Sense("backlog", vec![]));
        assert!(plan[1].sensor);
        assert_eq!(
            plan[2..].iter().map(|c| c.how.clone()).collect::<Vec<_>>(),
            [
                How::Skipped("nuc gate ports scripts/check-all.sh".to_owned()),
                How::Skipped("nuc branch ready ports scripts/ready-for-main.sh".to_owned()),
                How::Skipped("nuc branch drop ports scripts/drop-merged-branch.sh".to_owned()),
            ]
        );
        let list =
            read_list(b"run \"R\" scripts/sensor-review-binding.sh --root .\n").expect("readable");
        let refusal = planned(&list, None, NEWEST).expect_err("as bash");
        assert!(
            refusal.contains("nuc sense review-binding does not take the arguments '--root .'"),
            "{refusal}"
        );
        let list = read_list(b"run \"B\" scripts/sensor-backlog.sh\n").expect("readable");
        let refusal = planned(&list, None, Placed::Before(Version(0, 10, 0))).expect_err("as bash");
        assert!(
            refusal.contains("nuc sense cannot place the template release"),
            "{refusal}"
        );
        // Without a README, nuc sense reports as the newest release, where nuc check refuses.
        assert!(planned(&list, None, Placed::NoReadme).is_ok());
    }

    /// A sensor runs in-process only between the release `nuc sense` reports it from and the last
    /// release of its entry: the work-measures sensor from v0.13.1, whose bash before asks the
    /// host, and the action references sensor at `scripts/` up to v0.13.0. Elsewhere it runs as
    /// bash, for that reason, even with a blob of the script given. In the GitHub adapter, the
    /// action references sensor runs in-process from v0.13.1 on, and before as bash, since no
    /// release before has the script, and `nuc` carries no blob of it.
    /// Verifies: API-gate-reads-closed-runner-forms, API-sensors-ported-while-git-only
    #[test]
    fn a_sensor_runs_in_process_only_within_the_releases_of_its_entry() {
        let v0_12_3 = Version(0, 12, 3);
        let v0_13_0 = Version(0, 13, 0);
        let v0_13_1 = Version(0, 13, 1);
        // Each script's file as the template's of v0.13.1, given at the release asked too.
        let given = |release: Version, script: &str| {
            let mut blobs = kept(release);
            for (file, blob) in files_of(BLOBS, v0_13_1, script)
                .or_else(|| files_of(BLOBS, v0_13_0, script))
                .expect("carried")
            {
                blobs.insert(file, Ok(blob.to_owned()));
            }
            blobs
        };
        let how = |script: &str, release: Version| {
            plan(
                &line_of(script),
                None,
                &Placed::At(release),
                &given(release, script),
            )
            .remove(0)
            .how
        };
        let bash = |script: &str, release: Version, why: &str| match how(script, release) {
            How::Bash { why: w, .. } => assert!(
                w == format!(
                    "{script} of template release v{release}, which the tree carries, is no \
                     sensor nuc ports: {why}"
                ),
                "{w}"
            ),
            other => panic!("{script} v{release}: {other:?}"),
        };
        let measures = "scripts/sensor-work-measures.sh";
        bash(measures, v0_12_3, "nuc reports it from v0.13.1 on");
        bash(measures, v0_13_0, "nuc reports it from v0.13.1 on");
        assert_eq!(how(measures, v0_13_1), How::Sense("work-measures", vec![]));
        let moved = "scripts/sensor-action-refs.sh";
        assert_eq!(how(moved, v0_13_0), How::Sense("action-refs", vec![]));
        bash(moved, v0_13_1, "the template moved it after v0.13.0");
        let host = "scripts/host/github/sensor-action-refs.sh";
        match how(host, v0_13_0) {
            How::Bash { why, .. } => assert_eq!(
                why,
                format!("nuc carries no blob of {host} of template release v0.13.0")
            ),
            other => panic!("{host} v0.13.0: {other:?}"),
        }
        assert_eq!(how(host, v0_13_1), How::Sense("action-refs", vec![]));
    }

    #[test]
    fn a_sensor_shows_its_first_line_and_how_many_more_it_has() {
        let sensor = |printed: &str| Ran {
            label: "S".to_owned(),
            seconds: Some(0),
            verdict: Verdict::Passed(printed.as_bytes().to_vec()),
            sensor: true,
        };
        let runs = [
            sensor("head\n  - one\n\n  - two\n"),
            sensor("head\n  - one\n"),
            sensor("head\n"),
            sensor(""),
        ];
        let (text, _) = report(&runs, 0, false);
        let text = String::from_utf8(text).expect("UTF-8");
        assert_eq!(
            text,
            "sensor: S (0 s) — head (+2 lines; --verbose shows them)\n\
             sensor: S (0 s) — head (+1 line; --verbose shows them)\n\
             sensor: S (0 s) — head\nsensor: S (0 s)\n\n\
             Slowest: S, 0 s; the run took 0 s.\nAll checks passed.\n"
        );
        let check = Ran {
            label: "C".to_owned(),
            seconds: Some(0),
            verdict: Verdict::Passed(b"skipped x\nSKIP y\nlast\n".to_vec()),
            sensor: false,
        };
        let (text, _) = report(&[check], 0, false);
        let text = String::from_utf8(text).expect("UTF-8");
        assert!(
            text.starts_with("ok: C (0 s) — last\n    skipped x\n    SKIP y\n\n"),
            "{text}"
        );
    }

    /// The blob list reads whole: each line a release, a blob of 40 hex digits, a script of the
    /// table or a library under `scripts/lib/`, and the libraries it sources, then the scripts it
    /// runs by bash, each with a line of its own at that release. Each entry of the table has a
    /// blob exactly at the releases from its first to its last, as [`entry_blobs`] holds it, and no
    /// other script has one; a library has a line only where a file of that release sources it.
    /// The newest is no older than the last release of `RELEASES`, as [`behind_the_rules`] holds
    /// it, and is the newest release `placement` places a tree at.
    ///
    /// The changes of ticket 21 of `nuc-v0-13`: the newest release is held to the last of
    /// `RELEASES` again, since the list of releases ahead of the blob list is gone with their
    /// lines; and a script of [`RUN_BY_BASH`] stands among the libraries of the file that runs it,
    /// since the rule-load sensor runs the binding ADRs sensor by bash
    /// (API-gate-reads-closed-runner-forms §4).
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn the_blob_list_names_each_ported_script_at_each_release_nuc_decides() {
        let lines: Vec<&str> = BLOBS
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect();
        assert_eq!(blob_lines().count(), lines.len(), "a line does not read");
        let mut releases: Vec<Version> = blob_lines().map(|(release, ..)| release).collect();
        releases.dedup();
        assert_eq!(releases.first(), Some(&EARLIEST));
        assert_eq!(
            behind_the_rules(newest(), RELEASES),
            None,
            "a tree that names no release is placed at the newest release of the blob list, which \
             no rule may know a release past"
        );
        let library = |file: &str| {
            file.strip_prefix("scripts/lib/")
                .and_then(|name| name.strip_suffix(".sh"))
                .is_some_and(|name| {
                    !name.is_empty()
                        && name
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                })
        };
        for (release, blob, file, sources) in blob_lines() {
            assert!(
                blob.len() == 40 && blob.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
                "{blob}"
            );
            assert!(
                ported(&file).is_some() || library(&file),
                "{file}: neither in the table nor a library"
            );
            let same = blob_lines().filter(|(r, _, f, _)| *r == release && *f == file);
            assert_eq!(same.count(), 1, "v{release} {file}: named twice");
            for source in &sources {
                assert!(
                    library(source) || RUN_BY_BASH.contains(&(file.as_str(), source.as_str())),
                    "v{release} {file}: {source} is no library"
                );
                assert!(
                    template_blob(release, source).is_some(),
                    "v{release} {file}: {source} has no line"
                );
            }
            if library(&file) {
                assert!(
                    blob_lines().any(|(r, _, _, s)| r == release && s.contains(&file)),
                    "v{release} {file}: no file sources it"
                );
            }
        }
        for (script, port) in PORTED {
            if let Err(why) = entry_blobs(BLOBS, &releases, script, *port) {
                panic!("{why}");
            }
        }
        for (file, ran) in RUN_BY_BASH {
            for (release, _, _, sources) in blob_lines().filter(|(_, _, f, _)| f == file) {
                assert!(
                    sources.iter().any(|source| source == ran),
                    "v{release} {file}: {ran} not among its libraries"
                );
            }
        }
    }

    /// The scripts a script of the table runs by bash, which each of its blob lines names among its
    /// libraries: the rule-load sensor runs the binding ADRs sensor.
    const RUN_BY_BASH: &[(&str, &str)] = &[(
        "scripts/sensor-rule-load.sh",
        "scripts/sensor-binding-adrs.sh",
    )];

    /// The first template release whose `script` has what the entry `port` ports: the release its
    /// earliest rule reports from; the one its sensor reports from, or, at the path the template
    /// moved the sensor's file to, the release of the blob list after the last of the table's
    /// entry of the sensor at another path; and a pass's own.
    fn first_release(script: &str, port: Port) -> Version {
        match port {
            Port::Rules(table) => table
                .iter()
                .map(|id| crate::rules::find(id).expect("a rule").since)
                .min()
                .expect("a rule"),
            Port::Sensor { name, .. } => {
                let since = sense::find(name).expect("a sensor").since;
                PORTED
                    .iter()
                    .filter_map(|(other, port)| match *port {
                        Port::Sensor { name: n, last } if n == name && *other != script => last,
                        _ => None,
                    })
                    .filter_map(release_after)
                    .fold(since, Version::max)
            }
            Port::Pass(since, _) => since,
        }
    }

    /// The last template release whose script at the entry's path `nuc gate` ports: a sensor's,
    /// where the template moved its file after it; none for every other entry.
    fn last_release(port: Port) -> Option<Version> {
        match port {
            Port::Sensor { last, .. } => last,
            Port::Rules(_) | Port::Pass(..) => None,
        }
    }

    /// Why the blob list `carried` fails the entry of `script`, ported as `port`, over `releases`:
    /// a release from its first to its last without a blob of it, or one before or after with a
    /// blob.
    ///
    /// The change of ticket 13 of `nuc-v0-13`: this check stands for one entry, where the test of
    /// the list asked a blob of every sensor at every release before, and of each check where a
    /// rule had come. A pass has no file before the release that brought it, so its entry asks one
    /// exactly from there on, and so does every other entry from its own first release. Ticket 21
    /// adds the last release, after which the template moved a sensor's file, and the first of a
    /// sensor whose bash before it asks the host: without it, the list could carry a blob of the
    /// work-measures sensor of v0.12.3, and `nuc gate` would run `nuc sense work-measures` on a
    /// tree where it refuses.
    fn entry_blobs(
        carried: &'static str,
        releases: &[Version],
        script: &str,
        port: Port,
    ) -> Result<(), String> {
        let first = first_release(script, port);
        let last = last_release(port);
        for &release in releases {
            let has = lines_of(carried).any(|(at, _, file, _)| at == release && file == script);
            let after = last.filter(|last| release > *last);
            match (has, release >= first, after) {
                (false, true, None) => {
                    return Err(format!(
                        "v{release} {script}: no blob, from v{first} on, where it has one"
                    ));
                }
                (true, false, _) => {
                    return Err(format!(
                        "v{release} {script}: a blob before v{first}, where it has none"
                    ));
                }
                (true, _, Some(last)) => {
                    return Err(format!(
                        "v{release} {script}: a blob after v{last}, where it has none"
                    ));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// A blob list a test gives: the template's lines of `scripts/check-fixups.sh` of v0.13.0 to
    /// v0.13.2, by the blobs of their tags, with the libraries it sources, and a line of the
    /// documentation check of v0.12.3, which has no fixups check.
    const FIXUPS_CARRIED: &str = "\
v0.12.3 f8c7f20e29c9e1331705bc7260a5e9aace66e982 check-docs.sh
v0.13.0 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh lib/bash.sh lib/check.sh lib/root.sh
v0.13.0 c7834017339d0138b8b8620e2fd4a5f9ee1cdb23 lib/bash.sh
v0.13.0 d1203872036d822675e09fa7facc2abda8524d62 lib/check.sh
v0.13.0 857a4e28307a4ddba180c5502f9b50d7792295a1 lib/root.sh
v0.13.1 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh lib/bash.sh lib/check.sh lib/root.sh
v0.13.1 c7834017339d0138b8b8620e2fd4a5f9ee1cdb23 lib/bash.sh
v0.13.1 cc633a89e1b6d4672a969378f757a64a87be298e lib/check.sh
v0.13.1 df65b92626be5b65398fe6b5d96da51898fb9066 lib/root.sh
v0.13.2 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh lib/bash.sh lib/check.sh lib/root.sh
v0.13.2 c7834017339d0138b8b8620e2fd4a5f9ee1cdb23 lib/bash.sh
v0.13.2 cc633a89e1b6d4672a969378f757a64a87be298e lib/check.sh
v0.13.2 df65b92626be5b65398fe6b5d96da51898fb9066 lib/root.sh
";

    const FIXUPS_SCRIPT: &str = "scripts/check-fixups.sh";

    /// The releases a test gives the check of one entry: v0.12.3 to v0.13.2.
    const AROUND_FIXUPS: [Version; 4] = [
        Version(0, 12, 3),
        Version(0, 13, 0),
        Version(0, 13, 1),
        Version(0, 13, 2),
    ];

    /// The tree's blobs of the fixups check and its libraries at `release`, as the template's in
    /// the list [`FIXUPS_CARRIED`] a test gives, with `file` changed where one is named.
    fn fixups_blobs(release: Version, changed: Option<&str>) -> Blobs {
        files_of(FIXUPS_CARRIED, release, FIXUPS_SCRIPT)
            .expect("carried")
            .into_iter()
            .map(|(file, blob)| {
                let blob = if changed == Some(file.as_str()) {
                    "0".repeat(40)
                } else {
                    blob.to_owned()
                };
                (file, Ok(blob))
            })
            .collect()
    }

    /// The fixups check's line without arguments, the template's script and libraries by their
    /// blobs of a list a test gives, passes in-process from v0.13.0 on, whatever `nuc.toml` turns
    /// on, and its self-test is skipped with CI named. A changed script or library, a line with an
    /// argument, a tree of v0.12.3, and a tree the README places at no release run it as bash with
    /// its self-test. The blob list `nuc` carries passes it on a tree of v0.13.x alike.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn the_fixups_line_passes_in_process_only_bare_and_as_the_template_s_script() {
        let list = read_list(
            b"run \"Fixups check self-test\" scripts/test-check-fixups.sh\n\
              run \"Fixups check\" scripts/check-fixups.sh\n",
        )
        .expect("readable");
        let Some(Port::Pass(_, says)) = ported(FIXUPS_SCRIPT) else {
            panic!("a pass");
        };
        let skipped = How::Skipped(format!("nuc gate runs {FIXUPS_SCRIPT} in-process"));
        let none: Vec<String> = Vec::new();
        let docs = docs_on();
        let bash = |plan: &[Check], why: &str| {
            assert_eq!(plan.len(), 2, "{plan:?}");
            for check in plan {
                assert!(
                    matches!(&check.how, How::Bash { why: w, .. } if w.contains(why)),
                    "{why}: {:?}",
                    check.how
                );
            }
        };
        for release in &AROUND_FIXUPS[1..] {
            let at = Placed::At(*release);
            let kept = fixups_blobs(*release, None);
            for turned_on in [Some(&none[..]), Some(&docs[..]), None] {
                let plan = plan_over(FIXUPS_CARRIED, &list, turned_on, &at, &kept);
                let hows: Vec<&How> = plan.iter().map(|check| &check.how).collect();
                assert_eq!(hows, [&skipped, &How::Pass(says)], "v{release}");
                assert!(!plan[1].sensor);
            }
            for changed in [
                "scripts/check-fixups.sh",
                "scripts/lib/bash.sh",
                "scripts/lib/check.sh",
                "scripts/lib/root.sh",
            ] {
                let blobs = fixups_blobs(*release, Some(changed));
                let plan = plan_over(FIXUPS_CARRIED, &list, Some(&none), &at, &blobs);
                bash(&plan, changed);
                bash(&plan, "is not the template's");
            }
            let mut missing = kept.clone();
            missing.insert(
                "scripts/lib/root.sh".to_owned(),
                Err("it is no file".to_owned()),
            );
            let plan = plan_over(FIXUPS_CARRIED, &list, Some(&none), &at, &missing);
            bash(&plan, "has no blob to compare: it is no file");
            for argument in ["main", "feat/x", "--root"] {
                let line = format!(
                    "run \"Fixups check self-test\" scripts/test-check-fixups.sh\n\
                     run \"Fixups check\" scripts/check-fixups.sh {argument}\n"
                );
                let argued = read_list(line.as_bytes()).expect("readable");
                let plan = plan_over(FIXUPS_CARRIED, &argued, Some(&none), &at, &kept);
                bash(&plan, "in-process only without arguments");
            }
            // The list nuc carries holds the same blobs, and passes it alike.
            let plan = super::plan(&list, Some(&none), &at, &kept);
            let hows: Vec<&How> = plan.iter().map(|check| &check.how).collect();
            assert_eq!(hows, [&skipped, &How::Pass(says)], "v{release}");
        }
        let before = Version(0, 12, 3);
        let plan = plan_over(
            FIXUPS_CARRIED,
            &list,
            Some(&none),
            &Placed::At(before),
            &fixups_blobs(Version(0, 13, 0), None),
        );
        bash(
            &plan,
            "of template release v0.12.3, which the tree carries, has no pass",
        );
        for placed in [
            Placed::NoLine,
            Placed::NoReadme,
            Placed::Unplaceable(String::new()),
            Placed::Before(Version(0, 10, 0)),
        ] {
            let plan = plan_over(
                FIXUPS_CARRIED,
                &list,
                Some(&none),
                &placed,
                &fixups_blobs(Version(0, 13, 2), None),
            );
            bash(&plan, "places the tree at no template release nuc decides");
        }
    }

    /// The check of one entry holds the fixups entry to its first release, v0.13.0: a list with a
    /// line at each of v0.13.0 to v0.13.2 and none before passes; one without the line of v0.13.1
    /// fails, and so does one with a line of v0.12.3.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn the_check_of_one_entry_asks_the_fixups_blob_exactly_from_v0_13_0_on() {
        let port = ported(FIXUPS_SCRIPT).expect("in the table");
        assert_eq!(first_release(FIXUPS_SCRIPT, port), Version(0, 13, 0));
        assert_eq!(
            entry_blobs(FIXUPS_CARRIED, &AROUND_FIXUPS, FIXUPS_SCRIPT, port),
            Ok(())
        );
        let lacking: &'static str = Box::leak(
            FIXUPS_CARRIED
                .lines()
                .filter(|line| !line.starts_with("v0.13.1 b95e306"))
                .map(|line| format!("{line}\n"))
                .collect::<String>()
                .into_boxed_str(),
        );
        assert_eq!(
            entry_blobs(lacking, &AROUND_FIXUPS, FIXUPS_SCRIPT, port),
            Err(
                "v0.13.1 scripts/check-fixups.sh: no blob, from v0.13.0 on, where it has one"
                    .into()
            )
        );
        let before: &'static str = Box::leak(
            format!(
                "{FIXUPS_CARRIED}v0.12.3 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh\n"
            )
            .into_boxed_str(),
        );
        assert_eq!(
            entry_blobs(before, &AROUND_FIXUPS, FIXUPS_SCRIPT, port),
            Err("v0.12.3 scripts/check-fixups.sh: a blob before v0.13.0, where it has none".into())
        );
    }

    /// The check of one entry holds a sensor's entry between its first and its last release: the
    /// blob list `nuc` carries passes for the work-measures sensor and both entries of the action
    /// references sensor; a list with a work-measures line of v0.12.3, before its first release,
    /// fails, and so does one with an action-refs line at `scripts/sensor-action-refs.sh` of
    /// v0.13.1, after its last, and one without the line of v0.13.2 of either.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn the_check_of_one_entry_holds_a_sensor_between_its_first_and_last_release() {
        let releases: Vec<Version> = {
            let mut releases: Vec<Version> = blob_lines().map(|(release, ..)| release).collect();
            releases.dedup();
            releases
        };
        let check = |script: &'static str, carried: &'static str| {
            entry_blobs(
                carried,
                &releases,
                script,
                ported(script).expect("in the table"),
            )
        };
        let with =
            |line: &str| -> &'static str { Box::leak(format!("{BLOBS}{line}\n").into_boxed_str()) };
        let without = |prefix: &str| -> &'static str {
            Box::leak(
                BLOBS
                    .lines()
                    .filter(|line| !line.starts_with(prefix))
                    .map(|line| format!("{line}\n"))
                    .collect::<String>()
                    .into_boxed_str(),
            )
        };
        let measures = |carried| check("scripts/sensor-work-measures.sh", carried);
        let moved = |carried| check("scripts/sensor-action-refs.sh", carried);
        let host = |carried| check("scripts/host/github/sensor-action-refs.sh", carried);
        assert_eq!(measures(BLOBS), Ok(()));
        assert_eq!(moved(BLOBS), Ok(()));
        assert_eq!(host(BLOBS), Ok(()));
        assert_eq!(
            measures(with(
                "v0.12.3 f5b3a37ea08e48035aa72f31834b658e72aa5781 sensor-work-measures.sh \
                 lib/bash.sh lib/root.sh"
            )),
            Err(
                "v0.12.3 scripts/sensor-work-measures.sh: a blob before v0.13.1, where it has none"
                    .into()
            )
        );
        assert_eq!(
            moved(with(
                "v0.13.1 1c6cfa029e6f60f94b9e8240b97db128fd6ef6fb sensor-action-refs.sh \
                 lib/bash.sh lib/root.sh"
            )),
            Err(
                "v0.13.1 scripts/sensor-action-refs.sh: a blob after v0.13.0, where it has none"
                    .into()
            )
        );
        assert_eq!(
            measures(without("v0.13.2 4e53b10")),
            Err(
                "v0.13.2 scripts/sensor-work-measures.sh: no blob, from v0.13.1 on, where it has \
                 one"
                .into()
            )
        );
        assert_eq!(
            host(without("v0.13.2 1b51b1e")),
            Err(
                "v0.13.2 scripts/host/github/sensor-action-refs.sh: no blob, from v0.13.1 on, \
                 where it has one"
                    .into()
            )
        );
    }

    /// The entries of a sensor follow each other from the release `nuc sense` reports it from:
    /// the table's do; one without the entry of the GitHub adapter ends at v0.13.0, and one without
    /// the entry at `scripts/` starts where the blob list carries the adapter's script, at v0.13.1;
    /// an entry whose script the blob list carries only after the release the sensor reports from
    /// fails, so does an entry that ends before the release the next one's script comes at, and so
    /// does a sensor without an entry.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn the_entries_of_a_sensor_follow_each_other_from_its_first_release() {
        let since = |name| sense::find(name).expect("a sensor").since;
        assert_eq!(
            sensor_entries(PORTED, "action-refs", since("action-refs")),
            Ok(())
        );
        let moved_only: Vec<(&str, Port)> = PORTED
            .iter()
            .copied()
            .filter(|(script, _)| !script.starts_with("scripts/host/"))
            .collect();
        assert_eq!(
            sensor_entries(&moved_only, "action-refs", since("action-refs")),
            Err("action-refs: its last entry ends at v0.13.0".into())
        );
        let host_only: Vec<(&str, Port)> = PORTED
            .iter()
            .copied()
            .filter(|(script, _)| *script != "scripts/sensor-action-refs.sh")
            .collect();
        assert_eq!(
            sensor_entries(&host_only, "action-refs", since("action-refs")),
            Err(
                "action-refs: the blob list carries scripts/host/github/sensor-action-refs.sh not \
                 from v0.11.0, the release nuc sense reports it from"
                    .into()
            )
        );
        let measures = [("scripts/sensor-work-measures.sh", sensor("work-measures"))];
        assert_eq!(
            sensor_entries(&measures, "work-measures", since("work-measures")),
            Ok(())
        );
        assert!(sensor_entries(&measures, "work-measures", EARLIEST).is_err());
        assert!(sensor_entries(&measures, "backlog", since("backlog")).is_err());
        let gap = [
            (
                "scripts/sensor-action-refs.sh",
                Port::Sensor {
                    name: "action-refs",
                    last: Some(Version(0, 12, 3)),
                },
            ),
            (
                "scripts/host/github/sensor-action-refs.sh",
                sensor("action-refs"),
            ),
        ];
        assert_eq!(
            sensor_entries(&gap, "action-refs", since("action-refs")),
            Err(
                "action-refs: the entry of scripts/host/github/sensor-action-refs.sh does not \
                 follow the one before it"
                    .into()
            )
        );
        let two_open = [
            ("scripts/sensor-action-refs.sh", sensor("action-refs")),
            (
                "scripts/host/github/sensor-action-refs.sh",
                sensor("action-refs"),
            ),
        ];
        assert!(sensor_entries(&two_open, "action-refs", since("action-refs")).is_err());
    }

    /// Why the blob list, whose newest release is `newest`, lags the rules that know `releases`:
    /// it is older than the last of them; none where it is not.
    fn behind_the_rules(newest: Version, releases: &[Version]) -> Option<String> {
        let last = releases.last().expect("a release the rules know");
        (newest < *last).then(|| {
            format!(
                "the newest release of the blob list, v{newest}, is older than v{last}, the last \
                 release the rules know"
            )
        })
    }

    /// The blob list lags the rules where its newest release is older than the last release of
    /// `RELEASES`, and only there: the list without the lines of v0.13.2 lags the rules this `nuc`
    /// knows.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn a_blob_list_older_than_the_rules_fails() {
        let releases = [Version(0, 11, 0), Version(0, 12, 0), Version(0, 13, 0)];
        assert_eq!(behind_the_rules(Version(0, 13, 0), &releases), None);
        assert_eq!(behind_the_rules(Version(0, 13, 1), &releases), None);
        assert_eq!(
            behind_the_rules(Version(0, 12, 3), &releases).as_deref(),
            Some(
                "the newest release of the blob list, v0.12.3, is older than v0.13.0, the last \
                 release the rules know"
            )
        );
        let before = blob_lines()
            .map(|(release, ..)| release)
            .filter(|release| *release < *RELEASES.last().expect("a release"))
            .max()
            .expect("a release before the last");
        assert!(behind_the_rules(before, RELEASES).is_some());
    }

    /// The files of a script are the script and each library it sources, once, a library sourced
    /// through another one included.
    #[test]
    fn a_script_s_files_are_it_and_each_library_it_sources() {
        let files: Vec<String> = template_files(HOOK_PINS, "scripts/check-docs.sh")
            .expect("carried")
            .into_iter()
            .map(|(file, _)| file)
            .collect();
        assert_eq!(
            files,
            [
                "scripts/check-docs.sh",
                "scripts/lib/bash.sh",
                "scripts/lib/adr.sh",
                "scripts/lib/check.sh",
                "scripts/lib/git.sh",
                "scripts/lib/pin.sh",
                "scripts/lib/root.sh",
            ]
        );
        assert_eq!(
            template_files(Version(9, 0, 0), "scripts/check-docs.sh"),
            None
        );
        let list = read_list(LIST).expect("readable");
        let hashed = |placed: &Placed| to_hash(&list, placed);
        // The libraries of the release the tree is placed at alone: check-docs.sh of v0.11.0
        // sources no lib/pin.sh, and no check-docs.sh sources lib/ticket.sh.
        assert_eq!(hashed(&NEWEST), files);
        let older = hashed(&Placed::At(Version(0, 11, 0)));
        assert!(
            older.starts_with(&["scripts/check-docs.sh".to_owned()])
                && older.contains(&"scripts/lib/check.sh".to_owned())
                && !older.contains(&"scripts/lib/pin.sh".to_owned()),
            "{older:?}"
        );
        // Placed nowhere, or at a release nuc carries no blob of: the scripts alone.
        for placed in [
            Placed::Before(Version(0, 10, 0)),
            Placed::At(Version(9, 0, 0)),
        ] {
            assert!(
                hashed(&placed)
                    .iter()
                    .all(|file| !file.starts_with("scripts/lib/")),
                "{placed:?}"
            );
        }
        assert_eq!(to_hash(&list[..0], &Placed::NoLine), Vec::<String>::new());
    }

    #[test]
    fn a_script_that_is_not_the_template_s_runs_as_bash_with_its_self_test() {
        let list = read_list(LIST).expect("readable");
        let on = docs_on();
        let mut blobs = kept(Version(0, 12, 3));
        assert!(plan_of(&list, Some(&on), Placed::At(Version(0, 12, 3)), &blobs).is_ok());
        // The blob of v0.12.0 on a tree of v0.12.3: the script changed in between.
        let refusal = plan_of(
            &list,
            Some(&on),
            Placed::At(Version(0, 12, 3)),
            &kept(HOOK_PINS),
        )
        .expect_err("as bash");
        assert!(
            refusal.starts_with("Documentation self-test: ")
                && refusal.contains(
                    "scripts/check-docs.sh is not the template's script of release v0.12.3, by \
                     its blob"
                ),
            "{refusal}"
        );
        // A library the project changed, and one it lacks: the script is the template's.
        for (library, why) in [
            (
                Ok("0".repeat(40)),
                "is not the template's library of release v0.12.3, by its blob",
            ),
            (
                Err("it is no file".to_owned()),
                "has no blob to compare: it is no file",
            ),
        ] {
            let mut changed = blobs.clone();
            changed.insert("scripts/lib/adr.sh".to_owned(), library);
            let refusal = plan_of(&list, Some(&on), Placed::At(Version(0, 12, 3)), &changed)
                .expect_err("as bash");
            assert!(
                refusal.contains(&format!(
                    "scripts/lib/adr.sh, which scripts/check-docs.sh sources or runs, {why}"
                )),
                "{refusal}"
            );
        }
        let mut unhashed = blobs.clone();
        unhashed.remove("scripts/lib/root.sh");
        let refusal = plan_of(&list, Some(&on), Placed::At(Version(0, 12, 3)), &unhashed)
            .expect_err("as bash");
        assert!(
            refusal.contains("has no blob to compare: it was not hashed"),
            "{refusal}"
        );
        blobs.insert(
            "scripts/check-docs.sh".to_owned(),
            Err("it is no file".to_owned()),
        );
        let refusal =
            plan_of(&list, Some(&on), Placed::At(Version(0, 12, 3)), &blobs).expect_err("bash");
        assert!(
            refusal.contains("has no blob to compare: it is no file"),
            "{refusal}"
        );
        let refusal =
            plan_of(&list, Some(&on), Placed::At(Version(9, 0, 0)), &blobs).expect_err("as bash");
        assert!(
            refusal.contains(
                "nuc carries no blob of scripts/check-docs.sh of template release v9.0.0"
            ),
            "{refusal}"
        );
    }

    /// A line the plan runs as bash carries its script, its arguments, and why.
    #[test]
    fn a_line_run_as_bash_carries_its_script_its_arguments_and_why() {
        let list = read_list(b"run \"S\" scripts/check-shell.sh --x a=b\n").expect("readable");
        let plan = super::plan(&list, None, &NEWEST, &Blobs::new());
        assert_eq!(
            plan[0].how,
            How::Bash {
                script: "scripts/check-shell.sh".to_owned(),
                args: vec!["--x".to_owned(), "a=b".to_owned()],
                why: "nuc gate runs scripts/check-shell.sh in-process nowhere".to_owned(),
            }
        );
    }

    /// `needs_run` decides as the runner's: a check always runs; a self-test without its text,
    /// with a NUL byte, without an `# Inputs:` line, with an empty one, one that is no UTF-8, or
    /// naming a path that does not exist runs; otherwise it runs only where a changed path is the
    /// self-test, a file it names, or lies under a directory it names with a trailing `/`, not
    /// under a name it merely starts. The first `# Inputs:` line counts, its words split at spaces,
    /// tabs, and nothing else.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn a_self_test_runs_in_changed_mode_as_the_runner_s_needs_run_decides() {
        let test = "scripts/test-x.sh";
        let exists = |path: &[u8]| path != b"gone/" && path != b"a\r";
        let changed = |paths: &[&str]| -> Vec<Vec<u8>> {
            paths.iter().map(|path| path.as_bytes().to_vec()).collect()
        };
        let runs = |script: &str, text: Option<&[u8]>, paths: &[&str]| {
            needs_run(script, text, exists, &changed(paths))
        };
        let inputs: &[u8] = b"#!/bin/sh\n# Inputs: src/a.sh\tlib/\n# Inputs: other.sh\n";
        assert!(runs("scripts/check-x.sh", Some(inputs), &[]));
        assert!(runs(test, None, &[]));
        assert!(runs(test, Some(b"#!/bin/sh\n"), &[]));
        assert!(runs(test, Some(b"# Inputs:  \n"), &[]));
        assert!(runs(test, Some(b"# Inputs: src/a.sh gone/\n"), &[]));
        assert!(runs(test, Some(b"# Inputs: a\r\n"), &[]));
        assert!(runs(test, Some(b"\0# Inputs: src/a.sh\n"), &[]));
        assert!(runs(test, Some(b"# Inputs: src/\xff.sh\n"), &[]));
        assert!(!runs(test, Some(inputs), &[]));
        assert!(!runs(
            test,
            Some(inputs),
            &["other.sh", "library.sh", "src/a.sh.bak"]
        ));
        assert!(runs(test, Some(inputs), &["src/a.sh"]));
        assert!(runs(test, Some(inputs), &["lib/deep/b.sh"]));
        assert!(runs(test, Some(inputs), &[test]));
        // The last line without its newline is read, as grep reads it.
        assert!(runs(test, Some(b"# Inputs: src/a.sh"), &["src/a.sh"]));
        assert!(!runs(test, Some(b"# Inputs: src/a.sh"), &[]));
    }

    /// A self-test skipped in changed mode is worded as the runner of the tree's release words it:
    /// the `echo` of the runners up to v0.13.1 adds that CI runs it, the `skipped_note` of v0.13.2
    /// without `--ci` does not; a tree placed at no release as one of v0.13.2, the newest, and one
    /// before v0.11.0 as the earliest runners.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn the_skip_of_changed_mode_is_worded_as_the_runner_of_the_tree_s_release() {
        let up_to = "skipped — neither it nor its inputs changed against main; CI runs it\n";
        let from = "skipped — neither it nor its inputs changed against main\n";
        for release in [
            EARLIEST,
            Version(0, 12, 3),
            Version(0, 13, 0),
            Version(0, 13, 1),
        ] {
            assert_eq!(unchanged(&Placed::At(release)), up_to, "v{release}");
        }
        assert_eq!(unchanged(&Placed::Before(Version(0, 10, 0))), up_to);
        assert_eq!(unchanged(&Placed::At(Version(0, 13, 2))), from);
        for placed in [
            Placed::NoLine,
            Placed::NoReadme,
            Placed::Unplaceable(String::new()),
        ] {
            assert_eq!(unchanged(&placed), unchanged(&Placed::Unreleased));
            assert_eq!(unchanged(&placed), from, "{placed:?}");
        }
    }

    #[test]
    fn a_readme_without_a_release_line_places_only_the_documentation_check() {
        let mut on: Vec<String> = Vec::new();
        for (script, port) in PORTED {
            if matches!(port, Port::Rules(_)) {
                on.extend(rules_of(script));
            }
        }
        // The tree is placed at the newest release the rules know.
        let docs = read_list(LIST).expect("readable");
        assert!(planned(&docs, Some(&on), Placed::NoLine).is_ok());
        for script in [
            "scripts/check-traceability.sh",
            "scripts/check-devcontainer.sh",
            "scripts/check-hooks.sh",
            "scripts/check-budget.sh",
            "scripts/check-boundary.sh",
            "scripts/host/github/check-github.sh",
        ] {
            let refusal =
                planned(&line_of(script), Some(&on), Placed::NoLine).expect_err("as bash");
            assert!(
                refusal.contains(&format!(
                    "README.md names no template release, so nuc check places the tree only for \
                     docs/template-release, which {script} lacks"
                )),
                "{refusal}"
            );
        }
        let sensor = read_list(b"run \"B\" scripts/sensor-backlog.sh\n").expect("readable");
        assert!(planned(&sensor, None, Placed::NoLine).is_ok());
    }

    /// A tree without a release line, or without a README, or with a tag `nuc check` cannot place,
    /// runs its sensors in-process as the newest release the rules know, at which `nuc sense`
    /// reports for it, where its scripts are the template's of that release; one whose script is
    /// of v0.12.3 runs as bash: a sensor of v0.13.x never runs in-process on a script of v0.12.x.
    /// Verifies: API-gate-reads-closed-runner-forms
    #[test]
    fn a_sensor_of_a_tree_without_a_placeable_release_runs_as_the_newest_release() {
        let list = read_list(
            b"run \"B\" scripts/sensor-backlog.sh\nrun \"P\" scripts/sensor-plain-rules.sh --require\n",
        )
        .expect("readable");
        let mut older = kept(newest());
        older.insert(
            "scripts/sensor-plain-rules.sh".to_owned(),
            Ok(
                template_blob(Version(0, 12, 3), "scripts/sensor-plain-rules.sh")
                    .expect("carried")
                    .to_owned(),
            ),
        );
        for placed in [
            Placed::NoLine,
            Placed::NoReadme,
            Placed::Unplaceable(String::new()),
        ] {
            let hows: Vec<How> = plan(&list, None, &placed, &kept(newest()))
                .into_iter()
                .map(|check| check.how)
                .collect();
            assert_eq!(
                hows,
                [
                    How::Sense("backlog", vec![]),
                    How::Sense("plain-rules", vec!["--require".to_owned()])
                ],
                "{placed:?}"
            );
            let plan = plan(&list, None, &placed, &older);
            assert_eq!(plan[0].how, How::Sense("backlog", vec![]), "{placed:?}");
            assert!(
                matches!(&plan[1].how, How::Bash { why, .. } if why == &format!(
                    "scripts/sensor-plain-rules.sh is not the template's script of release v{}, \
                     by its blob",
                    newest()
                )),
                "{placed:?}: {:?}",
                plan[1].how
            );
        }
    }

    /// A README whose tag `nuc check` cannot place runs every check as bash, the documentation
    /// check among them; a sensor reports as the newest release, as `nuc sense` does.
    #[test]
    fn a_tag_nuc_cannot_place_runs_every_check_as_bash() {
        let mut on: Vec<String> = Vec::new();
        for (script, port) in PORTED {
            if matches!(port, Port::Rules(_)) {
                on.extend(rules_of(script));
            }
        }
        for (script, port) in PORTED {
            if !matches!(port, Port::Rules(_)) {
                continue;
            }
            let refusal = planned(
                &line_of(script),
                Some(&on),
                Placed::Unplaceable(String::new()),
            )
            .expect_err("as bash");
            assert!(
                refusal.contains(&format!(
                    "nuc check cannot place the template release the tree carries, which {script} \
                     checks as"
                )),
                "{refusal}"
            );
        }
        let sensor = read_list(b"run \"B\" scripts/sensor-backlog.sh\n").expect("readable");
        assert!(planned(&sensor, None, Placed::Unplaceable(String::new())).is_ok());
    }

    /// A runner with the template's lines of `--ci`, the range arrays, the host library, and the
    /// host loop, and `list` between the arrays and the loop.
    fn closed(list: &str) -> String {
        format!(
            "{HOST_SOURCE}\nci=()\n    --ci)\n{}\n{}\n{list}{}\n",
            TEMPLATE_LINES[2],
            ARRAYS.join("\n"),
            LOOP.join("\n")
        )
    }

    // The range words pass no argument, the loop's place is kept among the lines, and every
    // template line that names a closed name is read.
    #[test]
    fn the_range_words_are_no_argument_and_the_loop_keeps_its_place() {
        let text = closed(
            "run \"Kept\" scripts/sensor-tests-kept.sh \"${range_base[@]}\"\n\
             run \"Plain\" scripts/sensor-plain-rules.sh --require \"${range_base[@]}\"\n",
        );
        let runner = read_runner(text.as_bytes()).expect("read");
        let args: Vec<&[String]> = runner.lines.iter().map(|l| l.args.as_slice()).collect();
        assert_eq!(args, [&[][..], &["--require".to_owned()][..]]);
        assert_eq!(runner.hosts.len(), 1);
        assert_eq!(runner.hosts[0].at, 2);
        let mut all = text.clone();
        for line in TEMPLATE_LINES {
            all.push_str(line);
            all.push('\n');
        }
        assert!(
            read_runner(all.as_bytes()).is_ok(),
            "a template line stands anywhere"
        );
        let list = with_hosts(
            runner,
            &[
                "scripts/host/a/check-x.sh".to_owned(),
                "scripts/host/b/test-y.sh".to_owned(),
            ],
        );
        let labels: Vec<&str> = list.iter().map(|l| l.label.as_str()).collect();
        assert_eq!(labels, ["Kept", "Plain", "a: check-x.sh", "b: test-y.sh"]);
        assert!(list[2].args.is_empty());
        assert_eq!(list[2].number, list[3].number);
    }

    // A range word counts only as a whole word, written exactly so.
    #[test]
    fn a_range_word_counts_only_whole() {
        for word in [
            "\"${range_base[@]}\"x",
            "${range_base[@]}",
            "\"${range_base[*]}\"",
            "\"${range_other[@]}\"",
        ] {
            let text = closed(&format!("run \"K\" scripts/sensor-tests-kept.sh {word}\n"));
            let refusal = read_runner(text.as_bytes()).expect_err(word);
            assert!(refusal.contains("cannot read"), "{word}: {refusal}");
        }
    }

    // A name is named where no letter, digit, `_`, or `-` stands on either side.
    #[test]
    fn a_line_names_a_closed_name_standing_alone() {
        for (line, name, named) in [
            ("ci=()", "ci", true),
            ("x=\"${ci[0]}\"", "ci", true),
            ("    --ci)", "ci", false),
            ("cix=1", "ci", false),
            ("ci_x=1", "ci", false),
            ("2ci", "ci", false),
            ("source lib/host.sh.local", "host.sh", true),
            ("source lib/myhost.sh", "host.sh", false),
            ("source lib/other-host.sh", "host.sh", false),
            ("eval 'range_fixups=(x)'", "range_fixups", true),
            ("c", "ci", false),
        ] {
            assert_eq!(names(line.as_bytes(), name), named, "{line}");
        }
    }

    // The closed names hold only where a range word or the loop stands.
    #[test]
    fn the_names_are_closed_only_with_a_range_word_or_the_loop() {
        let open = "ci=(x)\nhost_scripts() { :; }\nrun \"C\" scripts/c.sh\n";
        assert!(read_runner(open.as_bytes()).is_ok());
        let ranged = format!(
            "ci=()\n{}\nhost_scripts() {{ :; }}\nrun \"K\" scripts/k.sh \"${{range_fixups[@]}}\"\n",
            ARRAYS.join("\n")
        );
        assert!(
            read_runner(ranged.as_bytes()).is_ok(),
            "host names stay open"
        );
        let refusal = read_runner(format!("{ranged}x=$ci\n").as_bytes()).expect_err("closed");
        assert!(refusal.contains(":8: 'x=$ci' names 'ci'"), "{refusal}");
    }

    // The kind of a script is told by the name of its file, wherever it lies.
    #[test]
    fn a_script_s_kind_is_told_by_the_name_of_its_file() {
        assert!(is_self_test("scripts/host/github/test-check-github.sh"));
        assert!(!is_self_test("scripts/host/test/check-x.sh"));
        assert_eq!(
            tested("scripts/host/github/test-check-github.sh").as_deref(),
            Some("scripts/host/github/check-github.sh")
        );
        assert_eq!(
            tested("scripts/test-check-docs.sh").as_deref(),
            Some("scripts/check-docs.sh")
        );
        assert_eq!(tested("scripts/check-docs.sh"), None);
        let mut host = read_list(b"run \"S\" scripts/sensor-x.sh\n").expect("readable");
        host[0].script = "scripts/host/github/sensor-action-refs.sh".to_owned();
        let plan = plan(&host, None, &Placed::At(newest()), &Blobs::new());
        assert!(plan[0].sensor);
    }

    // The library of the loop is the template's by its blob, at a release whose runner has it.
    #[test]
    fn the_host_library_is_the_template_s_by_its_blob() {
        let lines = HOST_BLOBS
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .count();
        assert_eq!(
            host_blobs().count(),
            lines,
            "a line that is not '<release> <blob> lib/host.sh'"
        );
        let releases: Vec<Version> = host_blobs().map(|(release, _)| release).collect();
        assert_eq!(releases, [Version(0, 13, 1), Version(0, 13, 2)]);
        let (_, blob) = host_blobs().next().expect("a blob");
        assert!(host_library(Ok(blob)).is_ok());
        let other = host_library(Ok("0000000000000000000000000000000000000000"));
        assert!(other.expect_err("refused").contains("by its blob"));
        assert!(
            host_library(Err("it is no file"))
                .expect_err("refused")
                .contains("no file")
        );
    }

    // A variable through which bash sets the glob of the runner refuses the loop, by its name.
    #[test]
    fn a_glob_variable_of_the_environment_is_not_decided() {
        assert!(glob_environment(&[]).is_ok());
        for name in GLOB_ENVIRONMENT {
            let refusal = glob_environment(&[name]).expect_err(name);
            assert!(refusal.contains(&format!("takes {name} from")), "{refusal}");
            assert!(refusal.ends_with("not decided"), "{refusal}");
        }
    }
}
