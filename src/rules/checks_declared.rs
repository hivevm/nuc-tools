//! The fourth list (SEC-gate-runs-declared-commands §8): each check `nuc.toml` declares stands as
//! the `run` of a step of a job of `.github/workflows/checks.yml`, with the same program and
//! arguments, so that what `nuc gate` runs locally runs in CI as well. A `run` matches where it is
//! one line whose words, split at spaces, equal the check's program and arguments, each word plain
//! as `config::is_plain` reads it. A `run` with a quote, a backslash, a `$`, or another character
//! a shell reads specially matches no check: the rule reads no shell syntax.
//!
//! It reads the YAML by its lines and their columns, not as YAML. A job is a key under `jobs:`,
//! its keys stand at the column of its first line, and `steps:` counts only at that column. A step
//! is an item `- ` at the column of the first item under `steps:`, and its keys stand at the
//! column after that `- `. Only a step's own key `run` there counts. Every line deeper than the
//! step's keys is skipped: a block scalar, such as `run: |` or `with:` and `body: |`, and the
//! content of `with:` and `env:` never make a step. A `run` whose value goes on, on a line
//! indented deeper, matches nothing. Neither does a step whose words may run otherwise than from
//! the root without a shell between: one that sets its own `shell:` or `working-directory:`, one of
//! a job with `defaults:` or a `runs-on:` that names Windows, whose default shell is `pwsh`, or
//! with a `runs-on:` whose value stands on deeper lines, which is not read and is taken as
//! Windows, and every step of a workflow with `defaults:`. A `runs-on:` an expression such as
//! `${{ matrix.os }}` decides is not read, and its steps match. A BOM before the first line and a
//! `\r` before a line's end are dropped. `nuc gate` decides the same through [`unmatched`]
//! before it runs the declared checks. `nuc` has no bash check of this kind, so the rule decides
//! every template release alike.

use super::{Input, Inputs, Outcome, Rule};
use crate::bash::sed_lines;
use crate::config::{Declared, is_plain};
use crate::finding::Finding;

pub const RULE_ID: &str = "checks/declared";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["unmatched"],
    explain: "Each check nuc.toml declares in a [[check]] table stands as the run of a step of a \
              job of .github/workflows/checks.yml, one line whose words, split at spaces, are the \
              program and the arguments of its run: a check nuc gate runs and no job runs is a \
              gate that holds locally and nowhere in CI. Only a step's own run key counts, at the \
              column of the keys of an item of a job's steps: never a line inside a block scalar, \
              a with:, or an env:, nor steps: under another key of the job. A run that goes on, \
              on a deeper line, a step with its own shell: or working-directory:, a step of a \
              job with defaults:, with a runs-on: that names Windows, or with a runs-on: whose \
              value stands on deeper lines, and every step of a workflow with defaults: match \
              nothing; a runs-on: an expression decides is not read. A run with a quote, a \
              backslash, a $, or another character a shell reads specially matches no check. \
              nuc gate fails such a check instead of running it.",
    reads: &[Input::Toml, Input::CheckLists],
    check,
};

const CHECKS: &str = ".github/workflows/checks.yml";

fn check(inputs: &Inputs) -> Outcome {
    let Some(config) = &inputs.toml else {
        return Outcome::default();
    };
    unmatched(&config.checks, inputs.check_lists.checks.as_deref())
        .into_iter()
        .map(finding)
        .collect::<Vec<_>>()
        .into()
}

/// The declared checks no step of the workflow `checks.yml`, none where it is absent, runs as one
/// line of their words, in their order.
pub fn unmatched<'a>(checks: &'a [Declared], workflow: Option<&[u8]>) -> Vec<&'a Declared> {
    let runs = workflow.map(step_runs).unwrap_or_default();
    checks
        .iter()
        .filter(|check| {
            !runs
                .iter()
                .any(|run| run.iter().map(String::as_str).eq(check.words()))
        })
        .collect()
}

/// The finding on a declared check that no step runs.
pub fn finding(check: &Declared) -> Finding {
    Finding {
        rule: RULE_ID,
        reason: "unmatched",
        file: "nuc.toml".to_owned(),
        line: Some(check.line),
        message: format!(
            "the check '{}' stands as no step of {CHECKS} whose run is '{}' — a check nuc gate \
             runs and no job runs holds locally and nowhere in CI \
             (SEC-gate-runs-declared-commands §8)",
            check.label,
            check.words().collect::<Vec<_>>().join(" ")
        ),
    }
}

/// The columns of the spaces that indent the line.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// Whether the line holds YAML to read: not blank, and no comment.
fn content(line: &str) -> bool {
    let trimmed = line.trim_start_matches(' ');
    !trimmed.is_empty() && !trimmed.starts_with('#')
}

/// The words of each `run` of a step of a job that is one line of plain words separated by
/// spaces, in their order, every line read, the last one without a newline included, a `\r`
/// before its end dropped. The structure is the module's: a job's `steps:` at the job's key
/// column, a step an item at the column of the first item under it, and its `run` at the column
/// of its keys; every line deeper is skipped. A `run` of any other form has none: a block (`|`),
/// a quoted string, a line with a character a shell reads specially, or a value that goes on, on a
/// line indented deeper than the key; nor has a step with its own `shell:` or
/// `working-directory:`, a step of a job with `defaults:` or a `runs-on:` that names Windows, or
/// any step of a workflow with `defaults:`.
fn step_runs(text: &[u8]) -> Vec<Vec<String>> {
    let text = text.strip_prefix("\u{feff}".as_bytes()).unwrap_or(text);
    let lines: Vec<String> = sed_lines(text)
        .map(|line| {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            String::from_utf8_lossy(line).into_owned()
        })
        .collect();
    // Defaults of the workflow set the shell or the directory of every step.
    if lines.iter().any(|line| line.starts_with("defaults:")) {
        return Vec::new();
    }
    let mut runs = Vec::new();
    // The runs of the current job's steps, and whether the job runs them otherwise than so read.
    let mut job_runs: Vec<Vec<String>> = Vec::new();
    let mut job_elsewhere = false;
    let mut in_jobs = false;
    // The column of the job IDs, and that of the keys of the current job.
    let (mut job_ids, mut job_keys): (Option<usize>, Option<usize>) = (None, None);
    // The column of `steps:` of the current job, and that of its items.
    let (mut steps, mut items): (Option<usize>, Option<usize>) = (None, None);
    // The current step: the column of its keys, its run, and whether it sets its own shell.
    let mut step: Option<Step> = None;
    for (i, line) in lines.iter().enumerate() {
        if !content(line) {
            continue;
        }
        let column = indent(line);
        let trimmed = &line[column..];
        if let Some(open) = &step
            && column > open.keys
        {
            continue;
        }
        let item = trimmed.strip_prefix("- ");
        let next_step = item.is_some() && items.is_none_or(|at| at == column);
        let in_steps = steps.is_some_and(|at| column > at || (column == at && next_step));
        if !in_steps || next_step {
            job_runs.extend(step.take().and_then(Step::words));
        }
        if !in_steps {
            (steps, items) = (None, None);
        }
        let job_ends = column == 0 || (!in_steps && job_ids.is_some_and(|at| column <= at));
        if job_ends {
            if !job_elsewhere {
                runs.append(&mut job_runs);
            }
            job_runs.clear();
            job_elsewhere = false;
        }
        if column == 0 {
            in_jobs = trimmed.starts_with("jobs:");
            (job_ids, job_keys) = (None, None);
            continue;
        }
        if !in_jobs {
            continue;
        }
        if in_steps {
            if let Some(rest) = item.filter(|_| next_step) {
                let key = rest.trim_start_matches(' ');
                items = Some(column);
                let keys = column + trimmed.len() - key.len();
                let mut new = Step {
                    keys,
                    ..Step::default()
                };
                read_key(&mut new, key, &lines[i + 1..]);
                step = Some(new);
            } else if let Some(open) = step.as_mut()
                && column == open.keys
            {
                read_key(open, trimmed, &lines[i + 1..]);
            }
            continue;
        }
        match job_ids {
            None => job_ids = Some(column),
            Some(at) if column <= at => {
                job_ids = Some(column);
                job_keys = None;
            }
            Some(_) => {
                let keys = *job_keys.get_or_insert(column);
                if column != keys {
                    continue;
                }
                let (elsewhere, opens) = job_key(trimmed);
                job_elsewhere |= elsewhere;
                if opens {
                    steps = Some(column);
                }
            }
        }
    }
    job_runs.extend(step.and_then(Step::words));
    if !job_elsewhere {
        runs.append(&mut job_runs);
    }
    runs
}

/// What a key of a job says: whether the job may run its steps' words otherwise than from the
/// root without a shell, by `defaults:`, by a `runs-on:` whose line names Windows anywhere, whose
/// default shell is `pwsh`, or by a `runs-on:` whose value stands on deeper lines, such as a
/// mapping with `labels:` or a block list, which is not read and so is taken as Windows; and
/// whether it opens the job's `steps:`, a comment after it allowed.
fn job_key(key: &str) -> (bool, bool) {
    let windows = key.strip_prefix("runs-on:").is_some_and(|on| {
        let on = on.trim();
        on.is_empty() || on.starts_with('#') || on.to_ascii_lowercase().contains("windows")
    });
    let opens = key.strip_prefix("steps:").is_some_and(|rest| {
        let rest = rest.trim();
        rest.is_empty() || rest.starts_with('#')
    });
    (windows || key.starts_with("defaults:"), opens)
}

/// A step as read: the column of its keys, the value of its `run` and whether it goes on, on a
/// deeper line, and whether it runs elsewhere by a `shell:` or a `working-directory:` of its own.
#[derive(Default)]
struct Step {
    keys: usize,
    run: Option<(String, bool)>,
    runs_elsewhere: bool,
}

impl Step {
    /// The words of its `run`, where it is one line of plain words and the step sets no shell or
    /// directory of its own.
    fn words(self) -> Option<Vec<String>> {
        let (value, goes_on) = self.run?;
        let words: Vec<String> = value
            .split(' ')
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect();
        let plain = words.iter().all(|word| word.chars().all(is_plain));
        (!self.runs_elsewhere && !goes_on && !words.is_empty() && plain).then_some(words)
    }
}

/// A key of the step at the column of its keys, with the lines after it: its `run`, and whether
/// it is `shell:` or `working-directory:`.
fn read_key(step: &mut Step, key: &str, after: &[String]) {
    if key.starts_with("shell:") || key.starts_with("working-directory:") {
        step.runs_elsewhere = true;
    }
    if let Some(value) = key.strip_prefix("run:") {
        let goes_on = after
            .iter()
            .find(|next| content(next))
            .is_some_and(|next| indent(next) > step.keys);
        step.run = Some((value.to_owned(), goes_on));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_of_plain_words_is_read_and_any_other_run_is_not() {
        let text = "on: push\nrun: cargo outside\njobs:\n  build:\n    steps:\n      \
                    - run: cargo fmt  --all --check\n      - name: x\n        run: cargo test\n      \
                    - run: |\n          cargo fmt\n      - run: \"cargo\" fmt\n      \
                    - run: cargo fmt $FLAGS\n      - run: cargo fmt\\\n      - run: cargo\tfmt\n      \
                    - uses: some/action@v1\n        with:\n          run: cargo with\n        \
                    env:\n          run: cargo env\n      - run: cargo test\n          --no-run\n      \
                    - run: cargo doc # a comment\n      - run: cargo build\n        \
                    # a comment below\n  other:\n    steps:\n    - run: cargo last";
        assert_eq!(
            step_runs(text.as_bytes()),
            [
                vec!["cargo", "fmt", "--all", "--check"],
                vec!["cargo", "test"],
                vec!["cargo", "build"],
                vec!["cargo", "last"],
            ]
        );
    }

    /// Each case holds `run: cargo fmt` where CI does not run it as a step of its own, or runs it
    /// otherwise; none matches.
    #[test]
    fn a_run_inside_a_block_a_matrix_or_a_step_of_its_own_shell_is_no_step() {
        for case in [
            // In the body of a block scalar of a with:.
            "jobs:\n  a:\n    steps:\n      - uses: x/y@v1\n        with:\n          body: |\n            \
             - run: cargo fmt\n",
            // In the here-document of a block run.
            "jobs:\n  a:\n    steps:\n      - run: |\n          true <<EOF\n          \
             - run: cargo fmt\n          EOF\n",
            // steps: under strategy: matrix:, no key of the job.
            "jobs:\n  a:\n    strategy:\n      matrix:\n        steps:\n          - run: cargo fmt\n",
            // An item deeper than the first item of the steps.
            "jobs:\n  a:\n    steps:\n      - name: x\n          - run: cargo fmt\n",
            // A step with a shell or a directory of its own.
            "jobs:\n  a:\n    steps:\n      - run: cargo fmt\n        shell: pwsh\n",
            "jobs:\n  a:\n    steps:\n      - working-directory: sub\n        run: cargo fmt\n",
        ] {
            assert!(step_runs(case.as_bytes()).is_empty(), "matched in: {case}");
        }
        // Defaults of the workflow or of the job, and a job on Windows, whose shell is pwsh.
        for case in [
            "defaults:\n  run:\n    working-directory: sub\njobs:\n  a:\n    steps:\n      \
             - run: cargo fmt\n",
            "jobs:\n  a:\n    defaults:\n      run:\n        shell: pwsh\n    steps:\n      \
             - run: cargo fmt\n",
            "jobs:\n  a:\n    steps:\n      - run: cargo fmt\n    runs-on: windows-latest\n",
            // A runs-on: whose value stands on deeper lines: a mapping, and a block list.
            "jobs:\n  a:\n    runs-on:\n      group: g\n      labels: windows-latest\n    steps:\n      \
             - run: cargo fmt\n",
            "jobs:\n  a:\n    runs-on: # the runner\n      - self-hosted\n      - linux\n    \
             steps:\n      - run: cargo fmt\n",
            // A BOM before a workflow's defaults:.
            "\u{feff}defaults:\n  run:\n    shell: bash\njobs:\n  a:\n    steps:\n      \
             - run: cargo fmt\n",
        ] {
            assert!(step_runs(case.as_bytes()).is_empty(), "matched in: {case}");
        }
        // A job's defaults hold its steps alone; a matrix runs-on is not read.
        let text = "jobs:\n  a:\n    defaults:\n      run:\n        shell: pwsh\n    steps:\n      \
                    - run: cargo a\n  b:\n    runs-on: ${{ matrix.os }}\n    steps: # the steps\n      \
                    - run: cargo b\n";
        assert_eq!(step_runs(text.as_bytes()), [vec!["cargo", "b"]]);
        // A step at the column of steps:, a CRLF file, and a second job.
        let text = "jobs:\r\n  a:\r\n    runs-on: x\r\n    steps:\r\n    - run: cargo fmt\r\n  \
                    b:\n    steps:\n      - run: cargo test\n    env:\n      run: cargo env\n";
        assert_eq!(
            step_runs(text.as_bytes()),
            [vec!["cargo", "fmt"], vec!["cargo", "test"]]
        );
    }
}
