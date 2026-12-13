//! The decisions of `nuc gate` (API-gate-runs-check-all-list): its list, read from the `run` lines
//! of `scripts/check-all.sh` as the rule `docs/check-lists` reads them; its plan, how each check
//! of the list runs; and the report of a run, from what each check returned. The shell reads the
//! runner and `nuc.toml`, runs the plan, and prints the report
//! (ARCH-rules-hooks-and-command-plans).
//!
//! This `nuc gate` runs a check in-process or leaves it to CI; a line it would run as bash ends the
//! run not decided, before any check runs.

use crate::bash;
use crate::rules::{self, docs_check_lists};

/// The runner whose list `nuc gate` runs.
pub const RUNNER: &str = "scripts/check-all.sh";

/// The usage of `nuc gate`.
pub const USAGE: &str = "usage: nuc gate [--verbose]";

/// The scripts `nuc gate` runs in-process, each with the area of the rules of `nuc check` it maps
/// to: the rules of `rules::ALL` whose ID opens with it.
const PORTED: &[(&str, &str)] = &[("scripts/check-docs.sh", "docs/")];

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
    /// Skipped, as the self-test of the script that runs in-process; CI runs it.
    Skipped(String),
}

/// A check of the plan: its label and how it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub label: String,
    pub how: How,
}

/// What a check returned: passed or failed, with what it printed on the standard error, or
/// skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Passed(String),
    Failed(String),
    Skipped(String),
}

/// A check run: its label, the whole seconds it ran, none where it was skipped, and its verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub label: String,
    pub seconds: Option<u64>,
    pub verdict: Verdict,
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

/// The rules of `nuc check` a script maps to, where `nuc gate` ports it.
fn ported(script: &str) -> Option<Vec<&'static str>> {
    let (_, area) = PORTED.iter().find(|(ported, _)| *ported == script)?;
    Some(
        rules::ALL
            .iter()
            .map(|rule| rule.id)
            .filter(|id| id.starts_with(area))
            .collect(),
    )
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

/// The rules a line runs in-process as, or why it would run as bash: `nuc gate` ports no check
/// of its script, the line has arguments, `nuc check` cannot place the release the tree carries,
/// or `nuc.toml` leaves one of its rules off.
fn in_process(
    line: &Line,
    turned_on: Option<&[String]>,
    placed: bool,
) -> Result<Vec<&'static str>, String> {
    let script = line.script.as_str();
    let rules =
        ported(script).ok_or_else(|| format!("nuc gate runs {script} in-process nowhere"))?;
    if !line.args.is_empty() {
        return Err("nuc gate runs it in-process only without arguments".to_owned());
    }
    if !placed {
        return Err(format!(
            "nuc check cannot place the template release the tree carries, which {script} \
             checks as"
        ));
    }
    match first_off(&rules, turned_on) {
        Some(rule) => Err(format!("nuc.toml leaves the rule '{rule}' of {script} off")),
        None => Ok(rules),
    }
}

/// The plan of a run: each line of the list, in its order, in-process where `nuc gate` ports its
/// script, `nuc check` can place the release the tree carries (`placed`), and `nuc.toml` turns on
/// every rule it maps to; or skipped as the self-test of a script a line of the list runs
/// in-process. `turned_on` is none where `nuc.toml` cannot be read. Every other line would run as
/// bash, which this `nuc gate` does not do: the first ends the run not decided, and names its
/// line.
pub fn plan(
    list: &[Line],
    turned_on: Option<&[String]>,
    placed: bool,
) -> Result<Vec<Check>, String> {
    let runs = |line: &Line| in_process(line, turned_on, placed);
    let mut checks = Vec::new();
    for line in list {
        let script = line.script.as_str();
        let how = runs(line).map(How::InProcess).or_else(|why| {
            let Some(tested) = tested(script).filter(|tested| ported(tested).is_some()) else {
                return Err(why);
            };
            let mut lines = list.iter().filter(|other| other.script == tested);
            if lines.clone().any(|other| runs(other).is_ok()) {
                return Ok(How::Skipped(tested));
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

/// What a skipped self-test shows.
pub fn skipped(script: &str) -> String {
    format!("skipped — nuc gate runs {script} in-process; CI runs it")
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
        let last = printed
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("");
        let last = if last.is_empty() {
            String::new()
        } else {
            format!(" — {last}")
        };
        out.push_str(&format!("ok: {}{took_s}{last}\n", run.label));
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

    fn docs_on() -> Vec<String> {
        ported("scripts/check-docs.sh")
            .expect("ported")
            .into_iter()
            .map(str::to_owned)
            .collect()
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
        let plan = plan(&list, Some(&on), true).expect("planned");
        assert_eq!(
            plan[0].how,
            How::Skipped("scripts/check-docs.sh".to_owned())
        );
        assert!(matches!(&plan[1].how, How::InProcess(rules) if rules.len() == on.len()));
        // nuc.toml unreadable: in-process, where the check fails on it.
        assert!(super::plan(&list, None, true).is_ok());
        let off: Vec<String> = on.iter().skip(1).cloned().collect();
        let refusal = super::plan(&list, Some(&off), true).expect_err("as bash");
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
            let refusal = plan(&list, Some(&on), true).expect_err("as bash");
            assert!(refusal.contains(why), "{refusal}");
        }
    }

    #[test]
    fn a_self_test_is_skipped_only_where_a_line_runs_its_script_in_process() {
        let on = docs_on();
        let alone = read_list(b"run \"T\" scripts/test-check-docs.sh\n").expect("readable");
        let refusal = plan(&alone, Some(&on), true).expect_err("as bash");
        assert!(
            refusal.contains("no line of the list runs scripts/check-docs.sh in-process"),
            "{refusal}"
        );
        let list = read_list(LIST).expect("readable");
        let refusal = plan(&list, Some(&on), false).expect_err("as bash");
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
                verdict: Verdict::Skipped(skipped("scripts/a.sh")),
            },
            Ran {
                label: "A".to_owned(),
                seconds: Some(2),
                verdict: Verdict::Passed("first\nlast\n\n".to_owned()),
            },
            Ran {
                label: "B".to_owned(),
                seconds: Some(1),
                verdict: Verdict::Failed("why".to_owned()),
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
}
