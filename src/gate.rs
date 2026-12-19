//! The decisions of `nuc gate` (API-gate-reads-closed-runner-forms): its plan, how each check of
//! the list `runner` reads from `scripts/check-all.sh` runs, the scripts it runs in-process held
//! to the template's blobs of `catalogue`; and the report of a run, from what each check returned.
//! The shell reads the runner and `nuc.toml`, finds the host scripts, runs the plan, and prints the
//! report (ARCH-rules-hooks-plans-with-findings).
//!
//! Every line it does not run in-process or leave to CI runs as bash, and with `--changed` a
//! self-test run as bash runs only where the branch changed it or its inputs, as the runner's
//! `needs_run` decides.

use crate::bash;
use crate::catalogue::{self, Blobs, Catalogue, newest};
use crate::config::{self, Declared, Version};
use crate::finding::Finding;
use crate::placement::{self, Checked, Placed};
use crate::rules::checks_declared;
use crate::rules::{self, EARLIEST};
use crate::runner::{Line, RUNNER};
use crate::sense;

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
/// leaves to CI whatever the tree (API-gate-reads-closed-runner-forms §6).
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
/// `catalogue`.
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
    catalogue.the_template_s(release, script, blobs)?;
    Ok(how)
}

/// The plan of a run: each line of the list, in its order, in-process where `nuc gate` ports its
/// script for the release the tree carries, as `placed`, `nuc.toml` turns on every rule the table
/// names for that release, and the script's blob, of `blobs`, is the template's of that release;
/// passed, for a pass of the table, where its line has no argument and its script is the
/// template's of the release the README names; skipped as the self-test of a script a line of the
/// list runs in-process, or of one another command of `nuc` ports; and as bash otherwise, with
/// why. `turned_on` is none where `nuc.toml` cannot be read. The template's blobs are those of
/// `catalogue`: [`catalogue::TEMPLATE`], or one a test builds.
pub fn plan(
    catalogue: &Catalogue<'_>,
    list: &[Line],
    turned_on: Option<&[String]>,
    placed: &Placed,
    blobs: &Blobs,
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
mod tests;
