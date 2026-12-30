//! The decisions of `nuc gate` (API-gate-runs-lists-per-release): its plan, the list `nuc` carries
//! for the release the tree carries, of [`lists`], each entry in-process, and the checks `nuc.toml`
//! declares; and the report of a run, from what each check returned. The shell reads `nuc.toml`,
//! runs the plan, and prints the report (ARCH-rules-hooks-plans-with-findings). A tree below the
//! floor, one with `scripts/check-all.sh` among them, is refused before any plan
//! (API-floor-at-v0-16-0 §1).

use crate::bash;
use crate::branch::ready::is_fixup;
use crate::config::Declared;
use crate::finding::Finding;
use crate::rules::checks_declared;

pub mod lists;

/// The record of the last run that passed on a clean tree, under the working tree's own git
/// directory (API-branch-handoff-fills-measures §1).
pub const RECORD: &str = "nuc/gate-last";

/// The record of a run: the tree of `HEAD` it ran on and its seconds, one line.
pub fn record(tree: &str, seconds: u64) -> String {
    format!("{tree} {seconds}\n")
}

/// The tree and the seconds a record names, none where it is not one line in the form [`record`]
/// writes.
pub fn recorded(text: &[u8]) -> Option<(String, u64)> {
    let text = std::str::from_utf8(text).ok()?.strip_suffix('\n')?;
    let (tree, seconds) = text.split_once(' ')?;
    let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    if tree.is_empty() || !tree.bytes().all(hex) || !seconds.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((tree.to_owned(), seconds.parse().ok()?))
}

/// The usage of `nuc gate`, with the variables it reads (API-gate-runs-lists-per-release §3,
/// API-gate-runs-lists-per-release §6).
pub const USAGE: &str = "usage: nuc gate [--changed] [--verbose] [--findings] [--only <label>] \
                         | nuc gate [--verbose] [--findings] --ci <target> <base> <head> [--only \
                         <label>]... — --findings shows only the checks that failed or skipped \
                         something and the end of the report, not beside --verbose; --only \
                         runs the one check whose label is <label>, byte for byte, and beside \
                         --ci each check it names, every declared check still held to CI; --ci \
                         runs the list for a pull request \
                         into the branch <target>, from the commit <base> to the commit <head>, \
                         an empty <target> being no pull request; \
                         NUC_GATE_JOBS=<n> runs at most n checks at once, 1 one after another, by \
                         default as many as the machine has processors; one run holds a lock in \
                         the git directory, and another waits for it; NUC_GATE_LOCK=<dir> names \
                         another place, the user's own choice";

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
    /// (API-gate-runs-lists-per-release §1, §14). `nuc.toml` turns nothing on for it.
    Fixups,
}

/// The table of the scripts `nuc gate` runs in-process (API-gate-runs-lists-per-release §1), from
/// template release v0.15.0 on, the earliest `nuc` decides. A rule and a sensor name the release
/// they report from themselves, and the table names neither. `scripts/check-shell.sh` is not here:
/// its ported rules, `shell/mode`, `shell/sed-in-place`, and `shell/grep-q-pipefail`, run from the
/// entry `Script modes` of the list, and ShellCheck, `shell/root`, and `shell/bash-floor` are left
/// to a check `nuc.toml` declares (ARCH-rules-ported-gh-for-settings).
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

/// The ID of the finding on a fixup in a pull request into `main`, which `nuc gate` reports and
/// `nuc.toml` cannot list, since it is no rule of `nuc check` (API-gate-runs-lists-per-release §6).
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

/// How a check of the plan runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum How {
    /// In-process, as `nuc check` with these rules.
    InProcess(Vec<&'static str>),
    /// In-process, as `nuc check` with these rules, an entry of a list `nuc` carries whose rules
    /// `off` `nuc.toml` leaves off, which its line names (API-gate-runs-lists-per-release §1).
    Partly {
        rules: Vec<&'static str>,
        off: Vec<&'static str>,
    },
    /// Skipped, as an entry of a list `nuc` carries all of whose rules `nuc.toml` leaves off
    /// (API-gate-runs-lists-per-release §1).
    Off(Vec<&'static str>),
    /// In-process, as `nuc sense` with this sensor and these arguments.
    Sense(&'static str, Vec<String>),
    /// Passed in-process, printing this line, as the fixups check's bash passes without a pull
    /// request into `main` (API-gate-runs-lists-per-release §1).
    Pass(&'static str),
    /// In-process, as the fixups check of the pull request into `main` whose commits these are,
    /// its base and its head (API-gate-runs-lists-per-release §6).
    Fixups { base: String, head: String },
    /// As the program a check of `nuc.toml` declares, with its arguments, after the runner's list
    /// (SEC-gate-jobs-split-declared-checks §2).
    Declared(Declared),
    /// Failed with why, as the checks of a `nuc.toml` that cannot be read: `nuc gate` cannot run
    /// what the file declares, and fails closed (Q-1).
    Failed(String),
    /// Failed, not run, as a declared check no step of `checks.yml` runs: the finding of the rule
    /// `checks/declared` on it, which `nuc gate` writes as a finding
    /// (SEC-gate-jobs-split-declared-checks §8).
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

/// The checks `nuc.toml` declares, as checks of the plan after the list, in the order of
/// the file, each a sensor where its table says so (API-command-line-explains-clauses §9). A check
/// no step of the workflow `checks.yml`, none where it is absent, runs, as
/// [`checks_declared::unmatched`] decides,
/// fails with the finding of the rule `checks/declared`, and does not run
/// (SEC-gate-jobs-split-declared-checks §8).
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

/// The declared checks of a tree without `.github/`, each run and held to no step of CI
/// (API-tree-without-adapter-reports-nothing §3).
pub fn unheld(checks: Result<&[Declared], &str>) -> Vec<Check> {
    match checks {
        Ok(checks) => checks
            .iter()
            .map(|check| Check {
                label: check.label.clone(),
                how: How::Declared(check.clone()),
                sensor: check.sensor,
            })
            .collect(),
        Err(why) => declared(Err(why), Ok(None)),
    }
}

/// The declared checks a run under `--ci` with `--only` leaves to other jobs, held to the workflow
/// all the same: each that no step of `checks.yml` runs fails with the finding of the rule
/// `checks/declared`, and none of them runs (SEC-gate-jobs-split-declared-checks §10).
pub fn held(checks: &[Declared], workflow: Result<Option<&[u8]>, &str>) -> Vec<Check> {
    if checks.is_empty() {
        return Vec::new();
    }
    declared(Ok(checks), workflow)
        .into_iter()
        .filter(|check| !matches!(check.how, How::Declared(_)))
        .collect()
}

/// The line on the standard error that names the checks a run under `--only` leaves to other
/// jobs, in the order of the plan.
pub fn left_to_other_jobs(left: &[String]) -> String {
    format!(
        "nuc gate: --only leaves {} check(s) to other jobs: {}\n",
        left.len(),
        left.join(", ")
    )
}

/// A check of the list of a run, as a label names it: an entry of a list `nuc` carries.
pub trait Labelled {
    fn label(&self) -> &str;
    /// Where the check stands, as a refusal names it.
    fn place(&self) -> String;
}

/// Whether exactly one check carries `label`, byte for byte, as `--only` selects it: a check of
/// the list or a check `nuc.toml` declares. A label no check carries, or two carry, is not
/// decided, and neither is one while `nuc.toml` cannot be read, for why, since the labels it
/// declares are unknown (API-pre-push-names-uncommitted-paths).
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

/// The label of the check that fails in place of the checks of a `nuc.toml` that cannot be read.
pub const UNREAD: &str = "The checks nuc.toml declares";

/// Whether the labels of the declared checks differ from those of the list: a label names one
/// check, so a declared check that carries the label of a check of the list is not decided
/// (API-command-line-explains-clauses).
pub fn clash(list: &[impl Labelled], checks: &[Declared]) -> Result<(), String> {
    for check in checks {
        if check.label == lists::SPLIT_CHECK_LISTS {
            return Err(format!(
                "nuc.toml:{}: the check '{}' carries the label of the check a run under --ci \
                 with --only adds, and a label names one check — not decided",
                check.line, check.label
            ));
        }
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

/// The report of a run on the standard error, written as its checks end
/// (API-gate-runs-lists-per-release §4):
/// each check's line once it and every check before it in the
/// list have ended, with its findings for the standard output, and the slowest check and the
/// summary once all have. The bytes of each stream are those of a report written at the end; only
/// the moment each line is written moves.
pub struct Report {
    form: Form,
    labels: Vec<String>,
    waiting: Vec<Option<(Vec<u8>, Ran)>>,
    shown: Vec<Ran>,
}

/// How the report shows each check: by default, whole with `--verbose`, or with `--findings` only
/// where it failed or skipped something (API-gate-findings-shows-sensor-findings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Default,
    Verbose,
    Findings,
}

/// The findings and the line of each check due, in the order of the list.
pub type Due = Vec<(Vec<u8>, Vec<u8>)>;

/// What a check of the plan that never ended prints, which fails it: a defect of `nuc`, which
/// fails closed rather than leaving the check out of the report.
pub const NEVER_ENDED: &str = "nuc gate: the check never ended, a defect of nuc\n";

impl Report {
    /// The report of a plan whose checks carry `labels`, in its order, each shown in the `form`
    /// of the run.
    pub fn new(labels: Vec<String>, form: Form) -> Self {
        Self {
            form,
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
            due.push((findings, in_form(&run, self.form)));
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

/// A check's lines in the report in the `form` of the run. With `--findings`, a check that failed
/// shows its default lines, and so does one that skipped something, as an entry all of whose rules
/// `nuc.toml` leaves off or by a line it printed that holds `skip` once ASCII letters are lowered;
/// a sensor that reports findings shows all it printed; any other sensor that did not fail and a
/// check that passed and skipped nothing show nothing
/// (API-gate-findings-shows-sensor-findings §2–§5).
fn in_form(run: &Ran, form: Form) -> Vec<u8> {
    let skipped = |printed: &[u8]| {
        printed
            .split(|&b| b == b'\n')
            .any(|line| bash::contains(&line.to_ascii_lowercase(), b"skip"))
    };
    let (Verdict::Passed(printed) | Verdict::Skipped(printed) | Verdict::Failed(printed)) =
        &run.verdict;
    let findings = match &run.verdict {
        Verdict::Failed(_) => true,
        Verdict::Skipped(_) => !run.sensor,
        Verdict::Passed(printed) => !run.sensor && skipped(printed),
    };
    match form {
        Form::Default => line(run, false),
        Form::Verbose => line(run, true),
        Form::Findings if findings => line(run, false),
        Form::Findings if run.sensor && reports_findings(printed) => line(run, true),
        Form::Findings => Vec::new(),
    }
}

/// Whether a sensor that did not fail reports findings: its first line holds `finding(s) for the
/// reviewer` after a number other than 0, as the template's sensors word them
/// (API-gate-findings-shows-sensor-findings §4).
fn reports_findings(printed: &[u8]) -> bool {
    let first = printed.split(|&b| b == b'\n').next().unwrap_or_default();
    let first = String::from_utf8_lossy(first);
    let Some(at) = first.find(" finding(s) for the reviewer") else {
        return false;
    };
    let count: String = first[..at]
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect();
    !count.is_empty() && count.chars().any(|c| c != '0')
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
