//! The decisions of `nuc gate` (API-gate-runs-check-all-list): its list, read from the `run` lines
//! of `scripts/check-all.sh` as the rule `docs/check-lists` reads them; its plan, how each check
//! of the list runs; and the report of a run, from what each check returned. The shell reads the
//! runner and `nuc.toml`, runs the plan, and prints the report
//! (ARCH-rules-hooks-and-command-plans).
//!
//! This `nuc gate` runs a check in-process or leaves it to CI; a line it would run as bash ends the
//! run not decided, before any check runs.

use crate::bash;
use crate::config::Version;
use crate::rules::{HOOK_PINS, RELEASES, docs_check_lists};
use crate::sense;

/// The runner whose list `nuc gate` runs.
pub const RUNNER: &str = "scripts/check-all.sh";

/// The usage of `nuc gate`.
pub const USAGE: &str = "usage: nuc gate [--verbose]";

/// The earliest template release `nuc` decides, from which a script of `PORTED` has a rule unless
/// the table names a later one.
const EARLIEST: Version = RELEASES[0];

/// How `nuc gate` runs a script it ports in-process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Port {
    /// As these rules of `nuc check`, each with the earliest template release whose bash script
    /// has it. A rule a release's script lacks is not named for that release.
    Rules(&'static [(&'static str, Version)]),
    /// As this sensor of `nuc sense`, with the arguments of its `run` line.
    Sensor(&'static str),
}

/// The table of the scripts `nuc gate` runs in-process (API-gate-runs-check-all-list §2), from
/// template release v0.11.0 on, the earliest `nuc` decides. The rules a script of an earlier
/// release dropped, such as `docs/inherited-adrs`, are none of them. `scripts/check-shell.sh` is
/// not here: ShellCheck, `shell/root`, and `shell/bash-floor` are left to the bash
/// (ARCH-rules-need-only-git).
pub const PORTED: &[(&str, Port)] = &[
    (
        "scripts/check-docs.sh",
        Port::Rules(&[
            ("docs/adr-index", EARLIEST),
            ("docs/adr-identifiers", EARLIEST),
            ("docs/adr-header", EARLIEST),
            ("docs/adr-supersessions", EARLIEST),
            ("docs/adr-refs", EARLIEST),
            ("docs/adr-link-targets", EARLIEST),
            ("docs/links", EARLIEST),
            ("docs/section-refs", EARLIEST),
            ("docs/check-lists", EARLIEST),
            ("docs/project-layout", EARLIEST),
            ("docs/skill-pointers", EARLIEST),
            ("docs/base-blobs", EARLIEST),
            ("docs/template-identity", EARLIEST),
            ("docs/prose-width", EARLIEST),
            ("docs/opens-no-issue", EARLIEST),
            ("docs/template-release", EARLIEST),
        ]),
    ),
    (
        "scripts/check-traceability.sh",
        Port::Rules(&[
            ("traceability/criteria", EARLIEST),
            ("traceability/citations", EARLIEST),
            ("traceability/coverage", EARLIEST),
            ("traceability/sensor-tests", EARLIEST),
        ]),
    ),
    (
        "scripts/check-devcontainer.sh",
        Port::Rules(&[
            ("devcontainer/definition", EARLIEST),
            ("devcontainer/socket", EARLIEST),
            ("devcontainer/lock", EARLIEST),
            ("devcontainer/settings", EARLIEST),
            ("devcontainer/mount-path", EARLIEST),
            ("devcontainer/git-settings", EARLIEST),
            ("devcontainer/nuc", HOOK_PINS),
        ]),
    ),
    (
        "scripts/check-hooks.sh",
        Port::Rules(&[("hooks/pin", HOOK_PINS), ("hooks/toml", HOOK_PINS)]),
    ),
    ("scripts/sensor-tests-kept.sh", Port::Sensor("tests-kept")),
    (
        "scripts/sensor-binding-adrs.sh",
        Port::Sensor("binding-adrs"),
    ),
    ("scripts/sensor-plain-rules.sh", Port::Sensor("plain-rules")),
    (
        "scripts/sensor-revision-due.sh",
        Port::Sensor("revision-due"),
    ),
    (
        "scripts/sensor-plan-frontier.sh",
        Port::Sensor("plan-frontier"),
    ),
    ("scripts/sensor-backlog.sh", Port::Sensor("backlog")),
    ("scripts/sensor-action-refs.sh", Port::Sensor("action-refs")),
    (
        "scripts/sensor-review-binding.sh",
        Port::Sensor("review-binding"),
    ),
];

/// The scripts another command of `nuc` ports, each with that command, whose self-tests `nuc gate`
/// leaves to CI whatever the tree (API-gate-runs-check-all-list §4).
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
}

/// A check of the plan: its label, how it runs, and whether the runner shows it as a sensor, by
/// its first line: a script `scripts/sensor-*.sh` whose line passes no `--require`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub label: String,
    pub how: How,
    pub sensor: bool,
}

/// What a check returned: passed or failed, with what it printed on the standard error, or
/// skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Passed(String),
    Failed(String),
    Skipped(String),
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

/// The words after the script of a `run` line, each separated by spaces or tabs; none where a byte
/// is no plain word byte, which a shell might read otherwise.
fn plain_words(rest: &[u8]) -> Option<Vec<String>> {
    rest.split(|&b| b == b' ' || b == b'\t')
        .filter(|word| !word.is_empty())
        .map(|word| {
            word.iter()
                .all(|&b| is_word_byte(b))
                .then(|| String::from_utf8_lossy(word).into_owned())
        })
        .collect()
}

/// The `run` lines of the runner's text, in their order, as `docs/check-lists` reads them: each
/// line whose first word is `run`, its label in double quotes, its script under `scripts/`, and
/// plain words as its arguments. A line the bash would run otherwise than so read is refused, as
/// is one the rule does not read, such as a last line without its newline, and a runner without
/// any; each refusal is not decided (Q-1).
pub fn read_list(text: &[u8]) -> Result<Vec<Line>, String> {
    let terminated = bash::read_lines(text).len();
    let mut list = Vec::new();
    for (i, line) in bash::awk_lines(text).into_iter().enumerate() {
        // A line the bash runs as `run`, or one the rule reads as a `run` line.
        if bash::first_word(line) != b"run" && docs_check_lists::run_line(line).is_none() {
            continue;
        }
        let number = i + 1;
        let shown = String::from_utf8_lossy(line);
        if i >= terminated {
            return Err(format!(
                "{RUNNER}:{number}: '{shown}' has no newline at its end, so the rule \
                 docs/check-lists does not read it — not decided"
            ));
        }
        let read = docs_check_lists::run_line(line).and_then(|(label, script, rest)| {
            let blank = rest.first().is_none_or(|&b| b == b' ' || b == b'\t');
            let plain = !label
                .iter()
                .any(|b| b"$`\\".contains(b) || b.is_ascii_control());
            let indented = line
                .iter()
                .take_while(|&&b| bash::is_space(b))
                .all(|&b| b == b' ' || b == b'\t');
            (blank && plain && indented).then_some(())?;
            Some(Line {
                number,
                label: String::from_utf8_lossy(label).into_owned(),
                script: String::from_utf8_lossy(script).into_owned(),
                args: plain_words(rest)?,
                text: shown.clone().into_owned(),
            })
        });
        match read {
            Some(line) => list.push(line),
            None => {
                return Err(format!(
                    "{RUNNER}:{number}: cannot read '{shown}' as 'run \"<label>\" <script> \
                     [<argument>...]' with plain words alone, as the bash would run it — not \
                     decided"
                ));
            }
        }
    }
    if list.is_empty() {
        return Err(format!(
            "{RUNNER}: no 'run <label> <script>' line found — nuc gate has no check to run — not \
             decided"
        ));
    }
    Ok(list)
}

/// How `nuc gate` ports a script, where it does.
fn ported(script: &str) -> Option<Port> {
    PORTED
        .iter()
        .find(|(ported, _)| *ported == script)
        .map(|(_, port)| *port)
}

/// The script a self-test `scripts/test-<name>.sh` tests, `scripts/<name>.sh`.
fn tested(script: &str) -> Option<String> {
    let name = script.strip_prefix("scripts/test-")?;
    Some(format!("scripts/{name}"))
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

/// Where `nuc check` and `nuc sense` place the tree, by its README.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placed {
    /// At the release the README names, or at the newest `nuc` knows where it names none or
    /// `unreleased`.
    At(Version),
    /// No README: `nuc check` cannot place the tree, and `nuc sense` reports as the newest release.
    NoReadme,
    /// Before the earliest release `nuc` decides: neither places the tree.
    Before,
}

/// How a line runs in-process, or why it would run as bash: `nuc gate` ports no check of its
/// script, `nuc check` or `nuc sense` cannot place the release the tree carries, the script of
/// that release has no rule `nuc` ports, a check's line has arguments, `nuc.toml` leaves one of
/// its rules off, or `nuc sense` does not take a sensor's arguments.
fn in_process(line: &Line, turned_on: Option<&[String]>, placed: Placed) -> Result<How, String> {
    let script = line.script.as_str();
    let port =
        ported(script).ok_or_else(|| format!("nuc gate runs {script} in-process nowhere"))?;
    let unplaced = |command: &str, verb: &str| {
        format!(
            "{command} cannot place the template release the tree carries, which {script} {verb} \
             as"
        )
    };
    match port {
        Port::Rules(table) => {
            let Placed::At(release) = placed else {
                return Err(unplaced("nuc check", "checks"));
            };
            let rules: Vec<&'static str> = table
                .iter()
                .filter(|(_, since)| *since <= release)
                .map(|(id, _)| *id)
                .collect();
            if rules.is_empty() {
                return Err(format!(
                    "{script} of template release v{release}, which the tree carries, has no rule \
                     nuc ports"
                ));
            }
            if !line.args.is_empty() {
                return Err("nuc gate runs it in-process only without arguments".to_owned());
            }
            match first_off(&rules, turned_on) {
                Some(rule) => Err(format!("nuc.toml leaves the rule '{rule}' of {script} off")),
                None => Ok(How::InProcess(rules)),
            }
        }
        Port::Sensor(name) => {
            if placed == Placed::Before {
                return Err(unplaced("nuc sense", "reports"));
            }
            let args: Vec<&str> = line.args.iter().map(String::as_str).collect();
            if !sense::takes(name, &args) {
                return Err(format!(
                    "nuc sense {name} does not take the arguments '{}'",
                    line.args.join(" ")
                ));
            }
            Ok(How::Sense(name, line.args.clone()))
        }
    }
}

/// The plan of a run: each line of the list, in its order, in-process where `nuc gate` ports its
/// script for the release the tree carries, as `placed`, and `nuc.toml` turns on every rule the
/// table names for that release; or skipped as the self-test of
/// a script a line of the list runs in-process, or of one another command of `nuc` ports.
/// `turned_on` is none where `nuc.toml` cannot be read. Every other line would run as bash, which
/// this `nuc gate` does not do: the first ends the run not decided, and names its line.
pub fn plan(
    list: &[Line],
    turned_on: Option<&[String]>,
    placed: Placed,
) -> Result<Vec<Check>, String> {
    let runs = |line: &Line| in_process(line, turned_on, placed);
    let mut checks = Vec::new();
    for line in list {
        let script = line.script.as_str();
        let how = runs(line).or_else(|why| {
            let Some(tested) = tested(script) else {
                return Err(why);
            };
            if let Some((_, command)) = PORTED_ELSEWHERE.iter().find(|(s, _)| *s == tested) {
                return Ok(How::Skipped(format!("{command} ports {tested}")));
            }
            if ported(&tested).is_none() {
                return Err(why);
            }
            let mut lines = list.iter().filter(|other| other.script == tested);
            if lines.clone().any(|other| runs(other).is_ok()) {
                return Ok(How::Skipped(format!("nuc gate runs {tested} in-process")));
            }
            Err(match lines.next() {
                Some(other) => runs(other).expect_err("no line runs it in-process"),
                None => format!("no line of the list runs {tested} in-process"),
            })
        });
        match how {
            Ok(how) => checks.push(Check {
                label: line.label.clone(),
                how,
                sensor: script.starts_with("scripts/sensor-")
                    && !line.args.iter().any(|arg| arg == "--require"),
            }),
            Err(why) => {
                return Err(format!(
                    "{RUNNER}:{}: '{}' runs as bash, since {why}, and this nuc runs no line as \
                     bash — not decided",
                    line.number,
                    line.text.trim()
                ));
            }
        }
    }
    Ok(checks)
}

/// What a skipped self-test shows, for why it is skipped.
pub fn skipped(why: &str) -> String {
    format!("skipped — {why}; CI runs it")
}

/// The report of a run on the standard error, as the runner words it: each check's line in the
/// order of the list, its last line where it passed, or all it printed where it failed or the run
/// is `verbose`; the slowest check and the seconds of the run; and that all checks passed, or
/// which failed. Whether one failed comes with it.
pub fn report(runs: &[Ran], took: u64, verbose: bool) -> (String, bool) {
    let mut out = String::new();
    let mut failed = Vec::new();
    let mut slowest: Option<(&str, u64)> = None;
    for run in runs {
        let took_s = run.seconds.map(|s| format!(" ({s} s)")).unwrap_or_default();
        if let Some(s) = run.seconds
            && slowest.is_none_or(|(_, most)| s > most)
        {
            slowest = Some((&run.label, s));
        }
        let printed = match &run.verdict {
            Verdict::Passed(printed) | Verdict::Skipped(printed) => printed,
            Verdict::Failed(printed) => {
                failed.push(run.label.as_str());
                printed
            }
        };
        if verbose || matches!(run.verdict, Verdict::Failed(_)) {
            out.push_str(&format!("\n==> {}{took_s}\n{printed}", run.label));
            if !printed.is_empty() && !printed.ends_with('\n') {
                out.push('\n');
            }
            continue;
        }
        let shown: Vec<&str> = printed
            .lines()
            .filter(|line| !line.chars().all(bash::is_space_char))
            .collect();
        if run.sensor {
            // A sensor shows its first line and how many more it has.
            let first = shown.first().map(|f| format!(" — {f}")).unwrap_or_default();
            let more = shown.len().saturating_sub(1);
            let more = match more {
                0 => String::new(),
                1 => " (+1 line; --verbose shows them)".to_owned(),
                n => format!(" (+{n} lines; --verbose shows them)"),
            };
            out.push_str(&format!("sensor: {}{took_s}{first}{more}\n", run.label));
            continue;
        }
        // A check shows its last line, and each other line that says it skipped something.
        let last = shown.last().copied().unwrap_or("");
        let last_s = if last.is_empty() {
            String::new()
        } else {
            format!(" — {last}")
        };
        out.push_str(&format!("ok: {}{took_s}{last_s}\n", run.label));
        for line in printed.lines() {
            if line != last && line.to_ascii_lowercase().contains("skip") {
                out.push_str(&format!("    {line}\n"));
            }
        }
    }
    out.push('\n');
    if let Some((label, s)) = slowest {
        out.push_str(&format!(
            "Slowest: {label}, {s} s; the run took {took} s.\n"
        ));
    }
    if failed.is_empty() {
        out.push_str("All checks passed.\n");
    } else {
        out.push_str("FAILED:\n");
        for label in &failed {
            out.push_str(&format!("  - {label}\n"));
        }
    }
    (out, !failed.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &[u8] = b"#!/usr/bin/env bash\nrun() {\n  :\n}\n\
        run \"Documentation self-test\" scripts/test-check-docs.sh\n\
        \trun  \"Documentation consistency\"  scripts/check-docs.sh \n";

    /// The rules the table names for a script at every release.
    fn rules_of(script: &str) -> Vec<String> {
        let Some(Port::Rules(table)) = ported(script) else {
            panic!("{script} maps to rules");
        };
        table.iter().map(|(id, _)| (*id).to_owned()).collect()
    }

    fn docs_on() -> Vec<String> {
        rules_of("scripts/check-docs.sh")
    }

    const NEWEST: Placed = Placed::At(HOOK_PINS);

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
        let plan = plan(&list, Some(&on), NEWEST).expect("planned");
        assert_eq!(
            plan[0].how,
            How::Skipped("nuc gate runs scripts/check-docs.sh in-process".to_owned())
        );
        assert!(matches!(&plan[1].how, How::InProcess(rules) if rules.len() == on.len()));
        // nuc.toml unreadable: in-process, where the check fails on it.
        assert!(super::plan(&list, None, NEWEST).is_ok());
        let off: Vec<String> = on.iter().skip(1).cloned().collect();
        let refusal = super::plan(&list, Some(&off), NEWEST).expect_err("as bash");
        assert!(
            refusal.starts_with("scripts/check-all.sh:5: ") && refusal.contains(&on[0]),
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
            let refusal = plan(&list, Some(&on), NEWEST).expect_err("as bash");
            assert!(refusal.contains(why), "{refusal}");
        }
    }

    #[test]
    fn a_self_test_is_skipped_only_where_a_line_runs_its_script_in_process() {
        let on = docs_on();
        let alone = read_list(b"run \"T\" scripts/test-check-docs.sh\n").expect("readable");
        let refusal = plan(&alone, Some(&on), NEWEST).expect_err("as bash");
        assert!(
            refusal.contains("no line of the list runs scripts/check-docs.sh in-process"),
            "{refusal}"
        );
        let list = read_list(LIST).expect("readable");
        let refusal = plan(&list, Some(&on), Placed::NoReadme).expect_err("as bash");
        assert!(
            refusal.starts_with("scripts/check-all.sh:5: ")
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
                verdict: Verdict::Skipped(skipped("nuc gate runs scripts/a.sh in-process")),
                sensor: false,
            },
            Ran {
                label: "A".to_owned(),
                seconds: Some(2),
                verdict: Verdict::Passed("first\nlast\n\n".to_owned()),
                sensor: false,
            },
            Ran {
                label: "B".to_owned(),
                seconds: Some(1),
                verdict: Verdict::Failed("why".to_owned()),
                sensor: false,
            },
        ];
        let (text, failed) = report(&runs, 3, false);
        assert!(failed);
        assert_eq!(
            text,
            "ok: Self-test — skipped — nuc gate runs scripts/a.sh in-process; CI runs it\n\
             ok: A (2 s) — last\n\n==> B (1 s)\nwhy\n\n\
             Slowest: A, 2 s; the run took 3 s.\nFAILED:\n  - B\n"
        );
        let (text, failed) = report(&runs[..2], 2, true);
        assert!(!failed);
        assert!(text.starts_with("\n==> Self-test\nskipped"), "{text}");
        assert!(text.ends_with("All checks passed.\n"), "{text}");
    }

    /// The table holds: each mapped rule is a rule `nuc` knows, which `tests/parity/releases.tsv`
    /// places in the same script, not gone before v0.11.0, and first changed at the release the
    /// table names where that is a later one; each sensor is one `nuc sense` knows, of its script;
    /// every rule that table places in a script of the table, and every sensor, stands in it; and
    /// the shell lint is none of them.
    /// Verifies: API-gate-runs-check-all-list, ARCH-rules-need-only-git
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
                    for (id, since) in *table {
                        assert!(crate::rules::find(id).is_some(), "{id}: no rule nuc knows");
                        let row = rows
                            .iter()
                            .find(|row| row[0] == *id)
                            .unwrap_or_else(|| panic!("{id}: no row of releases.tsv"));
                        assert_eq!(row[1], *script, "{id}");
                        assert_ne!(row[3], "gone", "{id}");
                        if *since > EARLIEST {
                            assert_eq!(
                                row[3].split(',').next(),
                                Some(format!("v{since}").as_str()),
                                "{id}"
                            );
                        }
                        named.push(*id);
                    }
                }
                Port::Sensor(name) => {
                    assert!(
                        sense::find(name).is_some(),
                        "{name}: no sensor nuc sense knows"
                    );
                    assert_eq!(*script, format!("scripts/sensor-{name}.sh"));
                }
            }
        }
        for row in &rows {
            let in_table = PORTED
                .iter()
                .any(|(script, port)| *script == row[1] && matches!(port, Port::Rules(_)));
            if in_table && row[3] != "gone" {
                assert!(named.contains(&row[0]), "{}: not in the table", row[0]);
            }
        }
        for sensor in sense::ALL {
            assert_eq!(
                ported(&format!("scripts/sensor-{}.sh", sensor.name)),
                Some(Port::Sensor(sensor.name))
            );
        }
        assert_eq!(ported("scripts/check-shell.sh"), None);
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
        let plan_dc = plan(&list[..1], Some(&on), v0_11_1).expect("in-process");
        assert!(
            matches!(&plan_dc[0].how, How::InProcess(rules) if rules.len() == 6 && !rules.contains(&"devcontainer/nuc"))
        );
        let refusal = plan(&list[..1], Some(&on), NEWEST).expect_err("as bash");
        assert!(refusal.contains("'devcontainer/nuc'"), "{refusal}");
        let refusal = plan(&list[1..], Some(&on), v0_11_1).expect_err("as bash");
        assert!(
            refusal.contains("scripts/check-hooks.sh of template release v0.11.1, which the tree carries, has no rule nuc ports"),
            "{refusal}"
        );
        assert!(plan(&list[1..], Some(&on), NEWEST).is_ok());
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
        let plan = plan(&list, None, NEWEST).expect("planned");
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
        let refusal = super::plan(&list, None, NEWEST).expect_err("as bash");
        assert!(
            refusal.contains("nuc sense review-binding does not take the arguments '--root .'"),
            "{refusal}"
        );
        let list = read_list(b"run \"B\" scripts/sensor-backlog.sh\n").expect("readable");
        let refusal = super::plan(&list, None, Placed::Before).expect_err("as bash");
        assert!(
            refusal.contains("nuc sense cannot place the template release"),
            "{refusal}"
        );
        // Without a README, nuc sense reports as the newest release, where nuc check refuses.
        assert!(super::plan(&list, None, Placed::NoReadme).is_ok());
    }

    #[test]
    fn a_sensor_shows_its_first_line_and_how_many_more_it_has() {
        let sensor = |printed: &str| Ran {
            label: "S".to_owned(),
            seconds: Some(0),
            verdict: Verdict::Passed(printed.to_owned()),
            sensor: true,
        };
        let runs = [
            sensor("head\n  - one\n\n  - two\n"),
            sensor("head\n  - one\n"),
            sensor("head\n"),
            sensor(""),
        ];
        let (text, _) = report(&runs, 0, false);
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
            verdict: Verdict::Passed("skipped x\nSKIP y\nlast\n".to_owned()),
            sensor: false,
        };
        let (text, _) = report(&[check], 0, false);
        assert!(
            text.starts_with("ok: C (0 s) — last\n    skipped x\n    SKIP y\n\n"),
            "{text}"
        );
    }
}
