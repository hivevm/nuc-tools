//! The fourth list (SEC-gate-runs-declared-commands §8): each check `nuc.toml` declares stands as
//! the `run` of a step of a job of `.github/workflows/checks.yml`, with the same program and
//! arguments, so that what `nuc gate` runs locally runs in CI as well. A `run` matches where it is
//! one line whose words, split at spaces, equal the check's program and arguments, each word plain
//! as `config::is_plain` reads it. A `run` with a quote, a backslash, a `$`, or another character
//! a shell reads specially matches no check: the rule reads no shell syntax. `nuc` has no bash
//! check of this kind, so the rule decides every template release alike.

use super::{Input, Inputs, Outcome, Rule, read_lines};
use crate::config::{Declared, is_plain};
use crate::finding::Finding;

pub const RULE_ID: &str = "checks/declared";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["unmatched"],
    explain: "Each check nuc.toml declares in a [[check]] table stands as the run of a step of a \
              job of .github/workflows/checks.yml, one line whose words, split at spaces, are the \
              program and the arguments of its run: a check nuc gate runs and no job runs is a \
              gate that holds locally and nowhere in CI. A run with a quote, a backslash, a $, or \
              another character a shell reads specially matches no check.",
    reads: &[Input::Toml, Input::CheckLists],
    check,
};

const CHECKS: &str = ".github/workflows/checks.yml";

fn check(inputs: &Inputs) -> Outcome {
    let Some(config) = &inputs.toml else {
        return Outcome::default();
    };
    let runs = inputs
        .check_lists
        .checks
        .as_deref()
        .map(step_runs)
        .unwrap_or_default();
    config
        .checks
        .iter()
        .filter(|check| {
            !runs
                .iter()
                .any(|run| run.iter().map(String::as_str).eq(check.words()))
        })
        .map(finding)
        .collect::<Vec<_>>()
        .into()
}

fn finding(check: &Declared) -> Finding {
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

/// The words of each `run` of a step under `jobs:` that is one line of plain words separated by
/// spaces, in their order. A `run` of any other form, such as a block (`|`), a quoted string, or
/// a line with a character a shell reads specially, has none.
fn step_runs(text: &[u8]) -> Vec<Vec<String>> {
    let mut in_jobs = false;
    let mut runs = Vec::new();
    for line in read_lines(text) {
        let Ok(line) = std::str::from_utf8(line) else {
            continue;
        };
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        let key = line.trim_start_matches(' ');
        let key = key
            .strip_prefix("- ")
            .unwrap_or(key)
            .trim_start_matches(' ');
        let Some(value) = key.strip_prefix("run:").filter(|_| in_jobs) else {
            continue;
        };
        let words: Vec<String> = value
            .split(' ')
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect();
        if !words.is_empty() && words.iter().all(|word| word.chars().all(is_plain)) {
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
        let text = b"on: push\nrun: cargo outside\njobs:\n  build:\n    steps:\n      \
                     - run: cargo fmt  --all --check\n      - name: x\n        run: cargo test\n      \
                     - run: |\n          cargo fmt\n      - run: \"cargo\" fmt\n      \
                     - run: cargo fmt $FLAGS\n      - run: cargo fmt\\\n      - run: cargo\tfmt\n";
        assert_eq!(
            step_runs(text),
            [
                vec!["cargo", "fmt", "--all", "--check"],
                vec!["cargo", "test"]
            ]
        );
    }
}
