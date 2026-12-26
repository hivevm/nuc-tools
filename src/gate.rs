//! The decisions of `nuc gate` (API-gate-runs-runner-lists): its plan, how each check of
//! the list `runner` reads from `scripts/check-all.sh` runs, the scripts it runs in-process held
//! to the template's blobs of `catalogue`; and the report of a run, from what each check returned.
//! The shell reads the runner and `nuc.toml`, finds the host scripts, runs the plan, and prints the
//! report (ARCH-rules-hooks-plans-with-findings).
//!
//! Every line it does not run in-process or leave to CI runs as bash. With `--changed`, or with
//! `--ci` and a target, a self-test run as bash runs only where [`Changes`] says so, as the
//! runner's `needs_run` decides.
//!
//! On a template release that ships no runner, the list and its plan are those of [`lists`].

use crate::bash;
use crate::branch::ready::is_fixup;
use crate::catalogue::{self, Blobs, Catalogue};
use crate::config::{self, Declared, Version};
use crate::finding::Finding;
use crate::host::{is_self_test, tested};
use crate::placement::{self, Checked, Placed, newest};
use crate::rules::checks_declared;
use crate::rules::{self, EARLIEST};
use crate::runner::{Line, RUNNER};
use crate::sense;

pub mod lists;

/// The usage of `nuc gate`, with the variables it reads (API-gate-runs-runner-lists §8,
/// API-gate-runs-runner-lists §14).
pub const USAGE: &str = "usage: nuc gate [--changed] [--verbose] [--only <label>] | nuc gate \
                         [--verbose] --ci <target> <base> <head> — --only runs the one check whose \
                         label is <label>, byte for byte; --ci runs the list for a pull request \
                         into the branch <target>, from the commit <base> to the commit <head>, \
                         and the self-tests its changes ask for, an empty <target> being no pull \
                         request, which runs every one; \
                         NUC_GATE_JOBS=<n> runs at most n checks at once, 1 one after another, by \
                         default as many as the machine has processors; one run holds a lock in \
                         the git directory, and another waits for it; NUC_GATE_LOCK=<dir> names \
                         another place, the user's own choice; a run of scripts/check-all.sh holds \
                         a lock of its own, and the two do not wait for each other";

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
    /// template releases from the one `nuc sense` reports it from on, its [`sense::Sensor::since`].
    Sensor { name: &'static str },
    /// As the fixups check of a pull request into `main`, which passes without one
    /// (API-gate-runs-runner-lists §4, §14). `nuc.toml` turns nothing on for it.
    Fixups,
}

/// The table of the scripts `nuc gate` runs in-process (API-gate-runs-runner-lists §4), from
/// template release v0.14.2 on, the earliest `nuc` decides. A rule and a sensor name the release
/// they report from themselves, and the table names neither. `scripts/check-shell.sh` is not here:
/// ShellCheck, `shell/root`, and `shell/bash-floor` are left to the bash
/// (ARCH-rules-git-gate-runs-bash).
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
    (
        "scripts/host/github/sensor-action-refs.sh",
        sensor("action-refs"),
    ),
    ("scripts/sensor-review-binding.sh", sensor("review-binding")),
    ("scripts/sensor-work-measures.sh", sensor("work-measures")),
    ("scripts/sensor-release-notes.sh", sensor("release-notes")),
    ("scripts/sensor-rule-load.sh", sensor("rule-load")),
    ("scripts/check-fixups.sh", Port::Fixups),
];

/// What the fixups check prints without a pull request into `main`.
pub const NO_PULL_REQUEST: &str =
    "nuc gate passed it in-process: no pull request into main to judge.\n";

/// Why a line of the fixups check with an argument of its own runs as bash.
const OWN_ARGUMENTS: &str =
    "nuc gate judges it in-process only without arguments but the range of a pull request";

/// The ID of the finding on a fixup in a pull request into `main`, which `nuc gate` reports and
/// `nuc.toml` cannot list, since it is no rule of `nuc check` (API-gate-runs-runner-lists §14).
pub const FIXUPS: &str = "history/fixups";

/// The one reason of [`FIXUPS`].
pub const FIXUP: &str = "fixup";

/// What `nuc explain` gives for [`FIXUPS`].
pub const FIXUPS_EXPLAIN: &str = "main keeps what it merges (NUC-main-only-via-pr §4), so nuc \
                                  gate --ci refuses a pull request into main that carries a commit \
                                  whose subject starts with 'fixup! ', 'squash! ', or 'amend! ', \
                                  among the commits after its base up to its head; fold each into \
                                  the commit it fixes; nuc.toml turns it neither on nor off";

/// The finding on each fixup among the `commits` of a pull request into `main`, each a line
/// `<hash> <subject>`, at its commit.
pub fn fixups(commits: &[String]) -> Vec<Finding> {
    commits
        .iter()
        .filter(|commit| is_fixup(commit))
        .map(|commit| {
            let (hash, subject) = commit.split_once(' ').unwrap_or((commit, ""));
            Finding {
                rule: FIXUPS,
                reason: FIXUP,
                file: hash.to_owned(),
                line: None,
                message: format!(
                    "'{subject}': a fixup in a pull request into main, which keeps what it merges \
                     — fold it into the commit it fixes (NUC-main-only-via-pr §4)"
                ),
            }
        })
        .collect()
}

/// How the fixups check of a pull request into `into` runs: it judges one into `main` alone.
fn judged(into: &str, base: &str, head: &str) -> How {
    if into != "main" {
        return How::Pass(NO_PULL_REQUEST);
    }
    How::Fixups {
        base: base.to_owned(),
        head: head.to_owned(),
    }
}

/// The entry of a sensor.
const fn sensor(name: &'static str) -> Port {
    Port::Sensor { name }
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
            .and_then(|release| catalogue::TEMPLATE.files(release, &line.script))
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

/// The scripts another command of `nuc` ports, each with that command, whose self-tests `nuc gate`
/// leaves to CI without `--ci`, whatever the tree (API-gate-runs-runner-lists §6, §14).
const PORTED_ELSEWHERE: &[(&str, &str)] = &[
    ("scripts/check-all.sh", "nuc gate"),
    ("scripts/ready-for-main.sh", "nuc branch ready"),
    ("scripts/drop-merged-branch.sh", "nuc branch drop"),
];

/// How a check of the plan runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum How {
    /// In-process, as `nuc check` with these rules.
    InProcess(Vec<&'static str>),
    /// In-process, as `nuc check` with these rules, an entry of a list `nuc` carries whose rules
    /// `off` `nuc.toml` leaves off, which its line names (API-gate-runs-runner-lists §13).
    Partly {
        rules: Vec<&'static str>,
        off: Vec<&'static str>,
    },
    /// Skipped, as an entry of a list `nuc` carries all of whose rules `nuc.toml` leaves off
    /// (API-gate-runs-runner-lists §13).
    Off(Vec<&'static str>),
    /// In-process, as `nuc sense` with this sensor and these arguments.
    Sense(&'static str, Vec<String>),
    /// Skipped, as a self-test CI runs, for why it is: the command of `nuc` that ports its script.
    Skipped(String),
    /// As bash, `bash` with the script and the line's arguments, for why it does not run
    /// in-process (API-gate-runs-runner-lists §5).
    Bash {
        script: String,
        args: Vec<String>,
        why: String,
    },
    /// Passed in-process, printing this line, as the fixups check's bash passes without a pull
    /// request into `main` (API-gate-runs-runner-lists §4).
    Pass(&'static str),
    /// In-process, as the fixups check of the pull request into `main` whose commits these are,
    /// its base and its head (API-gate-runs-runner-lists §14).
    Fixups { base: String, head: String },
    /// As the program a check of `nuc.toml` declares, with its arguments, after the runner's list
    /// (SEC-gate-executes-declared-checks §2).
    Declared(Declared),
    /// Failed with why, as the checks of a `nuc.toml` that cannot be read: `nuc gate` cannot run
    /// what the file declares, and fails closed (Q-1).
    Failed(String),
    /// Failed, not run, as a declared check no step of `checks.yml` runs: the finding of the rule
    /// `checks/declared` on it, which `nuc gate` writes as a finding
    /// (SEC-gate-executes-declared-checks §8).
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

/// The refusal of a list `nuc gate` cannot read, `why`, in a tree placed as `placed`. Where the
/// README names a release newer than any `nuc` knows, which `nuc` decides as the newest
/// (API-releases-nuc-knows §3), the refusal names that release and how to get a `nuc`
/// that may read its runner (API-command-line-and-check-keys). It stays not decided either way.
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

/// How `nuc gate` ports `script`, for a constant: a script [`PORTED`] lacks fails the build.
const fn port_of(script: &str) -> Port {
    let mut at = 0;
    while at < PORTED.len() {
        if same(PORTED[at].0, script) {
            return PORTED[at].1;
        }
        at += 1;
    }
    panic!("a script nuc gate does not port");
}

/// Whether two strings are the same, byte for byte, for a constant.
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut at = 0;
    while at < a.len() {
        if a[at] != b[at] {
            return false;
        }
        at += 1;
    }
    true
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
/// is taken to report on, or for `nuc sense`; none where that command places it nowhere. The
/// fixups check, which neither command runs, is compared only where `nuc check` places the tree
/// without that rule, and a tree placed otherwise runs its script as bash.
fn compared_at(port: Port, placed: &Placed) -> Option<Version> {
    match port {
        Port::Rules(_) => placement::checked_as(placed, true)
            .ok()
            .map(Checked::release),
        Port::Fixups => placement::checked_as(placed, false)
            .ok()
            .map(Checked::release),
        Port::Sensor { .. } => placement::acted_as(placed, EARLIEST).ok(),
    }
}

/// How a line runs in-process, or why it would run as bash: `nuc gate` ports no check of its
/// script, `nuc check` or `nuc sense` cannot place the release the tree carries, the script of
/// that release has no rule `nuc` ports, or no sensor at its path, a check's line has
/// arguments, `nuc.toml` leaves one of its rules off, `nuc sense` does not take a sensor's
/// arguments, the fixups check's line has any but the range of a pull request, or the tree's
/// script is not the template's, by its blob in `catalogue`, of the release
/// [`Catalogue::compared`] names.
fn in_process(
    catalogue: &Catalogue<'_>,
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
        Port::Sensor { name } => {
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
            let args: Vec<&str> = line.args.iter().map(String::as_str).collect();
            if !sense::takes(name, &args) {
                return Err(format!(
                    "nuc sense {name} does not take the arguments '{}'",
                    line.args.join(" ")
                ));
            }
            (How::Sense(name, line.args.clone()), release)
        }
        Port::Fixups => {
            let release = compared_at(port, placed).ok_or_else(|| {
                format!(
                    "README.md places the tree at no template release nuc decides, the one \
                     {script} is compared at"
                )
            })?;
            let how = match line.args.as_slice() {
                [] => How::Pass(NO_PULL_REQUEST),
                [into, base, head] if !line.plain => judged(into, base, head),
                _ => return Err(OWN_ARGUMENTS.to_owned()),
            };
            (how, release)
        }
    };
    catalogue.the_template_s(release, script, blobs)?;
    Ok(how)
}

/// The plan of a run: each line of the list, in its order, in-process where `nuc gate` ports its
/// script for the release the tree carries, as `placed`, `nuc.toml` turns on every rule the table
/// names for that release, and the script's blob, of `blobs`, is the template's of the release
/// [`Catalogue::compared`] names for it; the fixups check where its line has no argument but the
/// range of a pull request and its script is the template's of the release compared for the one
/// the README names; skipped as the self-test of a script a line of the list runs in-process, or
/// of one another command of `nuc` ports; and as bash otherwise, with why. With `ci`, every
/// self-test runs as bash or is left out by [`Changes`], whatever tests its script, so that CI
/// still tests each script in the tree (API-gate-runs-runner-lists §14). `turned_on` is none
/// where `nuc.toml` cannot be read. The template's blobs are those of `catalogue`:
/// [`catalogue::TEMPLATE`], or one a test builds.
pub fn plan(
    catalogue: &Catalogue<'_>,
    list: &[Line],
    turned_on: Option<&[String]>,
    placed: &Placed,
    blobs: &Blobs,
    ci: bool,
) -> Vec<Check> {
    let runs = |line: &Line| in_process(catalogue, line, turned_on, placed, blobs);
    let bash = |line: &Line, why: String| How::Bash {
        script: line.script.clone(),
        args: line.args.clone(),
        why,
    };
    list.iter()
        .map(|line| {
            let script = line.script.as_str();
            let how = runs(line).unwrap_or_else(|why| {
                let Some(tested) = tested(script).filter(|_| !ci) else {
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
                sensor: crate::host::is_sensor(script)
                    && !line.args.iter().any(|arg| arg == "--require"),
            }
        })
        .collect()
}

/// The checks `nuc.toml` declares, as checks of the plan after the runner's list, in the order of
/// the file, each a sensor where its table says so (API-command-line-and-check-keys §9). A check
/// no step of the workflow `checks.yml`, none where it is absent, runs, as
/// [`checks_declared::unmatched`] decides,
/// fails with the finding of the rule `checks/declared`, and does not run
/// (SEC-gate-executes-declared-checks §8).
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
                    sensor: check.sensor,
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

/// A check of the list of a run, as a label names it: a line of the runner, or an entry of a list
/// `nuc` carries.
pub trait Labelled {
    fn label(&self) -> &str;
    /// Where the check stands, as a refusal names it.
    fn place(&self) -> String;
}

impl Labelled for Line {
    fn label(&self) -> &str {
        &self.label
    }

    fn place(&self) -> String {
        format!("line {} of {RUNNER}", self.number)
    }
}

/// Whether exactly one check carries `label`, byte for byte, as `--only` selects it: a check of
/// the list or a check `nuc.toml` declares. A label no check carries, or two carry, is not
/// decided, and neither is one while `nuc.toml` cannot be read, for why, since the labels it
/// declares are unknown (API-hook-checks-without-runner).
pub fn only(
    list: &[impl Labelled],
    checks: Result<&[Declared], &str>,
    label: &str,
) -> Result<(), String> {
    let checks = checks.map_err(|why| {
        format!(
            "--only: the label '{label}' cannot be told from the labels nuc.toml declares, since \
             {why} — not decided"
        )
    })?;
    let carriers: Vec<String> = list
        .iter()
        .filter(|listed| listed.label() == label)
        .map(Labelled::place)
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

/// The workflow each declared check stands in as a step (SEC-gate-executes-declared-checks §8).
pub const WORKFLOW: &str = ".github/workflows/checks.yml";

/// The label of the check that fails in place of the checks of a `nuc.toml` that cannot be read.
pub const UNREAD: &str = "The checks nuc.toml declares";

/// Whether the labels of the declared checks differ from those of the list: a label names one
/// check, so a declared check that carries the label of a check of the list is not decided
/// (API-command-line-and-check-keys).
pub fn clash(list: &[impl Labelled], checks: &[Declared]) -> Result<(), String> {
    for check in checks {
        if let Some(listed) = list.iter().find(|listed| listed.label() == check.label) {
            return Err(format!(
                "nuc.toml:{}: the check '{}' carries the label of {}, and a label names one \
                 check — not decided",
                check.line,
                check.label,
                listed.place()
            ));
        }
    }
    Ok(())
}

/// What a self-test skipped in changed mode prints, as the runner `echo`es its `skipped_note`
/// without "; CI runs it", since CI's run of a pull request skips such a self-test too. `nuc gate`
/// refuses `--changed` beside `--ci`, so the note is the one of a run without it.
pub const UNCHANGED: &str = "skipped — neither it nor its inputs changed against main\n";

/// What a self-test a pull request leaves out prints, as the runner words it with `--ci`.
pub const UNCHANGED_IN_PULL_REQUEST: &str = "skipped — neither it nor its inputs changed in the \
                                             pull request; the run on main runs it\n";

/// The directories a pull request that changes a path of runs every self-test for, but one that
/// repeats the others: there an `# Inputs:` line that names too little would let a red self-test
/// reach `main`.
const EVERY_SELF_TEST: [&[u8]; 3] = [b"scripts/", b".agents/skills/", b".githooks/"];

/// What changed, by which the self-tests run as bash are selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes {
    paths: Vec<Vec<u8>>,
    every: bool,
    /// What a self-test left out prints.
    pub note: &'static str,
}

impl Changes {
    /// The paths a branch changed, for `--changed`.
    pub fn of_branch(paths: Vec<Vec<u8>>) -> Self {
        Self {
            paths,
            every: false,
            note: UNCHANGED,
        }
    }

    /// The paths a pull request changed, for `--ci` (API-gate-runs-runner-lists §14).
    pub fn of_pull_request(paths: Vec<Vec<u8>>) -> Self {
        Self {
            every: paths
                .iter()
                .any(|path| EVERY_SELF_TEST.iter().any(|dir| path.starts_with(dir))),
            paths,
            note: UNCHANGED_IN_PULL_REQUEST,
        }
    }

    /// Whether `script` with its `text` runs: as [`needs_run`] decides, or where every self-test
    /// runs and its text has no line `# Repeats the others:`.
    pub fn run(&self, script: &str, text: Option<&[u8]>, exists: impl Fn(&[u8]) -> bool) -> bool {
        let repeats = text.is_some_and(|text| {
            bash::sed_lines(text).any(|line| line.starts_with(b"# Repeats the others:"))
        });
        (self.every && !repeats) || needs_run(script, text, exists, &self.paths)
    }
}

/// Whether `script` runs in changed mode, as the runner's `needs_run` decides: it is no self-test
/// `test-*.sh`; its `text`, none where it cannot be read, has no `# Inputs:` line, as the
/// first line `grep -m1 '^# Inputs:'` finds, or one that names no path; a path it names does not
/// exist, as `exists` tests it from the root; or a path of `changed` is the self-test itself, a
/// file it names, or lies under a directory it names with a trailing `/`. A text with a NUL byte
/// runs, and so does an `# Inputs:` line that is no UTF-8: grep takes the one for binary and, in a
/// UTF-8 locale, suppresses the other, and prints no line the runner could read inputs from.
fn needs_run(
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
/// (API-gate-runs-runner-lists §9):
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
mod tests;
