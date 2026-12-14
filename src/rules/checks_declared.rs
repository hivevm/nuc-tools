//! The fourth list (SEC-gate-runs-declared-commands §8): each check `nuc.toml` declares stands as
//! the `run` of a step of a job of `.github/workflows/checks.yml`, with the same program and
//! arguments, so that what `nuc gate` runs locally runs in CI as well. A `run` matches where it is
//! one line whose words, split at spaces, equal the check's program and arguments, each word plain
//! as `config::is_plain` reads it. A `run` with a quote, a backslash, a `$`, or another character
//! a shell reads specially matches no check: the rule reads no shell syntax. Only the key `run`
//! of a step itself counts, at the column of the step's keys under `steps:` of a job, not one
//! under its `with:` or `env:`; and a `run` whose value goes on, on a line indented deeper,
//! matches nothing. `nuc gate` decides the same through [`unmatched`] before it runs the declared
//! checks. `nuc` has no bash check of this kind, so the rule decides every template release alike.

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
              gate that holds locally and nowhere in CI. Only a step's own run key counts, not one \
              under its with: or env:, and a run that goes on, on a deeper line, matches nothing. \
              A run with a quote, a backslash, a $, or another character a shell reads \
              specially matches no check. nuc gate fails such a check instead of running it.",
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
/// spaces, in their order, every line read, the last one without a newline included. A step is a
/// list item under a key `steps:` of a job under `jobs:`, and its `run` stands at the column of
/// its keys. A `run` of any other form has none: a block (`|`), a quoted string, a line with a
/// character a shell reads specially, or a value that goes on, on a line indented deeper than the
/// key.
fn step_runs(text: &[u8]) -> Vec<Vec<String>> {
    let lines: Vec<String> = sed_lines(text)
        .map(|line| String::from_utf8_lossy(line).into_owned())
        .collect();
    let mut in_jobs = false;
    // The column of the key `steps:` of the job, and that of the keys of its current step.
    let mut steps: Option<usize> = None;
    let mut keys: Option<usize> = None;
    let mut runs = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !content(line) {
            continue;
        }
        let column = indent(line);
        let trimmed = &line[column..];
        if column == 0 {
            in_jobs = trimmed.starts_with("jobs:");
            (steps, keys) = (None, None);
            continue;
        }
        let item = trimmed.strip_prefix("- ");
        if let Some(at) = steps
            && (column < at || (column == at && item.is_none()))
        {
            (steps, keys) = (None, None);
        }
        if steps.is_none() {
            let opens = trimmed
                .strip_prefix("steps:")
                .is_some_and(|rest| rest.trim().is_empty());
            if in_jobs && opens {
                steps = Some(column);
            }
            continue;
        }
        let (column, key) = match item {
            Some(rest) => {
                let key = rest.trim_start_matches(' ');
                let column = column + trimmed.len() - key.len();
                keys = Some(column);
                (column, key)
            }
            None => (column, trimmed),
        };
        let Some(value) = key.strip_prefix("run:").filter(|_| keys == Some(column)) else {
            continue;
        };
        let goes_on = lines[i + 1..]
            .iter()
            .find(|next| content(next))
            .is_some_and(|next| indent(next) > column);
        let words: Vec<String> = value
            .split(' ')
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect();
        if !goes_on && !words.is_empty() && words.iter().all(|word| word.chars().all(is_plain)) {
            runs.push(words);
        }
    }
    runs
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
}
