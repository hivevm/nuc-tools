//! The fourth list (SEC-gate-jobs-split-declared-checks §8): each check `nuc.toml` declares stands
//! as the `run` of a step of a job of `.github/workflows/checks.yml`, with the same program and
//! arguments, so that what `nuc gate` runs locally runs in CI as well. A `run` matches where it is
//! one line whose words, split at spaces, equal the check's program and arguments, each word plain
//! as `config::is_plain` reads it. A `run` with a quote, a backslash, a `$`, or another character
//! a shell reads specially matches no check: the rule reads no shell syntax. One step runs every
//! declared check: `nuc gate --ci` with three variables in double quotes, where neither the step
//! nor its job has an `if:` or a `continue-on-error:`, and its job no `needs:`
//! (SEC-gate-jobs-split-declared-checks §8).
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
//! Windows, and every step of a workflow with `defaults:`. A `defaults:` whose only setting is
//! `run: shell: bash` is no such key, since the words run the same under it
//! (SEC-bash-defaults-keep-the-step). A `runs-on:` an expression such as
//! `${{ matrix.os }}` decides is not read, and its steps match. A BOM before the first line and a
//! `\r` before a line's end are dropped. `nuc gate` decides the same through [`unmatched`]
//! before it runs the declared checks. `nuc` has no bash check of this kind, so the rule decides
//! every template release alike.
//!
//! [`read`] is that reading, the one of the workflow in the crate: the workflow's own keys, its
//! jobs by name with their own keys, and each job's steps with their keys and their one-line
//! `run`, each key with the lines below it. `tests/declared_steps.rs` asks it which keys move the
//! steps of the job `checks` off the root or the pinned toolchain
//! (OPS-toolchain-checks-held-without-parity); [`unmatched`] decides on it alone.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::bash::sed_lines;
use crate::check_lists::{self, CHECKS};
use crate::config::{Declared, is_plain};
use crate::finding::Finding;

pub const RULE_ID: &str = "checks/declared";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["unmatched"],
    explain: "Each check nuc.toml declares in a [[check]] table stands as the run of a step of a \
              job of .github/workflows/checks.yml, one line whose words, split at spaces, are \
              the program and the arguments of its run: a check nuc gate runs and no job runs \
              holds locally and nowhere in CI. Only a step's own run counts, never one \
              inside a with: or an env:; a run in YAML quotes or a block of one line is that \
              line. A run of more lines, or with a character a shell reads specially, matches \
              nothing; nor does a step with its own shell: or working-directory:, of a job with \
              a runs-on: that names Windows or has its value on deeper lines, or of a job or a \
              workflow with a defaults: other than one that only sets run: shell: bash. One step \
              stands for every check, or with --only for those of its labels: nuc gate --ci with \
              three variables in double quotes, as \"$BASE\", where neither the step nor its job \
              has an if: or a continue-on-error:, nor the job a needs:. nuc gate fails a check \
              without a step. A tree without .github/ reports nothing.",
    decides: &["NUC-checks-run-by-nuc §2", "NUC-host-is-an-adapter §4"],
    reads: &[Input::Toml, Input::CheckLists],
    since: EARLIEST,
    check,
};

fn check(inputs: &Inputs) -> Outcome {
    // A tree without `.github/` has no CI file to hold a check to
    // (API-tree-without-adapter-reports-nothing §3).
    let Some(config) = inputs
        .toml
        .as_ref()
        .filter(|_| !inputs.check_lists.without_adapter)
    else {
        return Outcome::default();
    };
    unmatched(&config.checks, inputs.check_lists.checks.as_deref())
        .into_iter()
        .map(finding)
        .collect::<Vec<_>>()
        .into()
}

/// The declared checks no step of the workflow `checks.yml`, none where it is absent, runs, in
/// their order: a step runs one as one line of its words, or as `nuc gate --ci`, every one without
/// `--only` and those its labels name with it. Several jobs may each run a subset. A check with
/// `files` runs only in a step `nuc gate --ci`, since its files are known only when the gate runs
/// (SEC-gate-jobs-split-declared-checks §8, §10).
pub fn unmatched<'a>(checks: &'a [Declared], workflow: Option<&[u8]>) -> Vec<&'a Declared> {
    let workflow = workflow.map(read).unwrap_or_default();
    let steps = steps_at_root(&workflow);
    let gates = gate_steps(&workflow, &steps);
    if gates.iter().any(Vec::is_empty) {
        return Vec::new();
    }
    let runs = step_runs(&steps);
    checks
        .iter()
        .filter(|check| {
            let by_label = gates.iter().flatten().any(|label| *label == check.label);
            let by_words = check.files.is_empty()
                && runs
                    .iter()
                    .any(|run| run.iter().map(String::as_str).eq(check.words()));
            !by_label && !by_words
        })
        .collect()
}

/// The finding on a declared check that no step runs.
pub fn finding(check: &Declared) -> Finding {
    if !check.files.is_empty() {
        return Finding {
            rule: RULE_ID,
            reason: "unmatched",
            file: "nuc.toml".to_owned(),
            line: Some(check.line),
            message: format!(
                "the check '{}' holds 'files', which only a step of {CHECKS} that runs nuc gate \
                 --ci runs, and no step there runs it — a check nuc gate runs and no job runs \
                 holds locally and nowhere in CI (SEC-gate-jobs-split-declared-checks §8)",
                check.label
            ),
        };
    }
    Finding {
        rule: RULE_ID,
        reason: "unmatched",
        file: "nuc.toml".to_owned(),
        line: Some(check.line),
        message: format!(
            "the check '{}' stands as no step of {CHECKS} whose run is '{}', and no step \
             there runs nuc gate --ci for every check or by its label — a check nuc gate runs \
             and no job runs holds locally and nowhere in CI (SEC-gate-jobs-split-declared-checks \
             §8)",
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

/// The workflow as [`read`] reads it: its own keys, the lines at column 0, and its jobs in their
/// order.
#[derive(Debug, Default)]
pub struct Workflow {
    /// The keys at column 0, `jobs:` among them; the lines of `jobs:` stand in [`Self::jobs`]
    /// alone.
    pub keys: Vec<Key>,
    pub jobs: Vec<Job>,
}

/// A job: its ID, its own keys at the column of its first line, and the steps of its `steps:`.
#[derive(Debug, Default)]
pub struct Job {
    /// The ID: the text of its line before the first colon.
    pub name: String,
    /// Its own keys, `steps:` among them; the lines of the `steps:` that opens the steps stand
    /// in [`Self::steps`] alone.
    pub keys: Vec<Key>,
    pub steps: Vec<Step>,
}

/// A step: its own keys, the first after its item's `- `, the others at that key's column.
#[derive(Debug)]
pub struct Step {
    pub keys: Vec<Key>,
}

/// A key of the workflow, a job, or a step, or a line below one, and the lines below it.
#[derive(Debug, PartialEq, Eq)]
pub struct Key {
    /// The text of the line before its first colon, or all of it, a list item's `- ` dropped
    /// from a line below a key.
    name: String,
    /// The text after the first colon, as written; none for a line without one.
    value: Option<String>,
    /// Whether its line is a list item, its `- ` dropped from the name.
    item: bool,
    /// The lines indented deeper than the key that follow it, each with the deeper lines that
    /// follow it, up to the first line not so deep.
    below: Vec<Key>,
}

impl Key {
    fn new(text: &str, below: Vec<Key>) -> Self {
        let (name, value) = match text.split_once(':') {
            Some((name, value)) => (name, Some(value.to_owned())),
            None => (text, None),
        };
        Key {
            name: name.to_owned(),
            value,
            item: false,
            below,
        }
    }

    /// Whether it is the key `name`: its name, a colon after it.
    fn is(&self, name: &str) -> bool {
        self.name == name && self.value.is_some()
    }

    /// Whether it is a key whose name is lower-case letters and `-` alone, its colon right after.
    fn is_plain(&self) -> bool {
        let plain = |c: char| c.is_ascii_lowercase() || c == '-';
        self.value.is_some() && !self.name.is_empty() && self.name.chars().all(plain)
    }

    /// Whether it, or a line below it at any depth, is the key `name`.
    pub fn any(&self, name: &str) -> bool {
        self.is(name) || self.below.iter().any(|key| key.any(name))
    }
}

impl Key {
    /// The text of its line, as written after its indentation.
    fn text(&self) -> String {
        let item = if self.item { "- " } else { "" };
        match &self.value {
            Some(value) => format!("{item}{}:{value}", self.name),
            None => format!("{item}{}", self.name),
        }
    }
}

impl Step {
    /// The value of its last `run:` where it is one line, as [`check_lists::run_value`] reads it:
    /// a plain scalar with no line below it that goes on, a quoted string, or a block scalar of
    /// one line (SEC-gate-jobs-split-declared-checks §8).
    pub fn run(&self) -> Option<String> {
        let (value, below) = self.last_run()?;
        let below: Vec<&[u8]> = below.iter().map(String::as_bytes).collect();
        let value = check_lists::run_value(value.as_bytes(), &below)?;
        String::from_utf8(value).ok()
    }

    /// The labels of `--only` of its last `run:`, none where it runs every declared check, and
    /// `None` where it is no gate step, as [`check_lists::gate_run`] decides.
    pub fn gate(&self) -> Option<Vec<String>> {
        let (value, below) = self.last_run()?;
        let below: Vec<&[u8]> = below.iter().map(String::as_bytes).collect();
        check_lists::gate_run(value.as_bytes(), &below)
    }

    /// The value after the colon of its last `run:` and the lines below it, where none of them has
    /// a line below it in turn.
    fn last_run(&self) -> Option<(&str, Vec<String>)> {
        let run = self.keys.iter().rfind(|key| key.is("run"))?;
        let below: Vec<String> = run
            .below
            .iter()
            .filter(|key| key.below.is_empty())
            .map(Key::text)
            .collect();
        if below.len() != run.below.len() {
            return None;
        }
        Some((run.value.as_deref()?, below))
    }

    /// The words of [`Self::run`], split at spaces.
    pub fn words(&self) -> Option<Vec<String>> {
        Some(
            self.run()?
                .split(' ')
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }
}

/// The lines below a key, read as keys, a list item's `- ` dropped.
fn below(lines: &[(usize, &str)]) -> Vec<Key> {
    let mut keys = Vec::new();
    let mut rest = lines;
    while let Some(((column, text), after)) = rest.split_first() {
        let end = after
            .iter()
            .position(|(next, _)| next <= column)
            .unwrap_or(after.len());
        let item = text.starts_with("- ");
        let text = text.trim_start_matches("- ").trim_start_matches(' ');
        keys.push(Key {
            item,
            ..Key::new(text, below(&after[..end]))
        });
        rest = &after[end..];
    }
    keys
}

/// What a line of the workflow is to [`read`].
enum Role<'a> {
    /// A key of the workflow, at column 0.
    Top,
    /// The ID of a job.
    Job,
    /// A key of the current job.
    JobKey,
    /// The first key of a new step of the current job, the text after the item's `- `.
    Item(&'a str),
    /// A key of the current step.
    StepKey,
    /// A line below the last key read.
    Below,
    /// A line of no key: inside `steps:` but of no step, or between the column of the job IDs
    /// and that of the job's keys.
    Neither,
}

/// The reading of the workflow `checks.yml` by its lines and their columns: every line read, the
/// last one without a newline included, a BOM before the first and a `\r` before a line's end
/// dropped, blank lines and comments skipped. A key of the workflow stands at column 0. A job is a
/// line under `jobs:` at the column of its first, or less deep. Its keys stand at the column of
/// its first line, and `steps:` at that column, a comment after it allowed, opens its steps. A
/// step is an item `- ` at the column of the first item under it, or at the column of `steps:`,
/// and its keys stand at the column after that `- `. Every line deeper than a key and right after
/// it, or after such a line, is below it; any other line of a job is read as none.
pub fn read(text: &[u8]) -> Workflow {
    let text = text.strip_prefix("\u{feff}".as_bytes()).unwrap_or(text);
    let lines: Vec<String> = sed_lines(text)
        .map(|line| {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            String::from_utf8_lossy(line).into_owned()
        })
        .collect();
    let mut workflow = Workflow::default();
    let mut place = Place::default();
    // The key that the lines below go to, and those lines.
    let mut last: Option<Role> = None;
    let mut pending: Vec<(usize, &str)> = Vec::new();
    for line in lines
        .iter()
        .filter(|line| !line.trim_start_matches(' ').is_empty())
    {
        let column = indent(line);
        let trimmed = &line[column..];
        // A comment deeper than the keys of a step may stand in a block scalar, where YAML reads
        // it as content: it is kept below its key, so such a `run:` is no line of one command.
        // Any other comment is no YAML to read.
        if !content(line) && !place.step.is_some_and(|keys| column > keys) {
            continue;
        }
        let role = place.role(column, trimmed);
        if !matches!(role, Role::Below) {
            attach(&mut workflow, last.as_ref(), below(&pending));
            pending.clear();
        }
        // Each key's line is read under the line its role names before it, so each push finds
        // its job and its step; where one were missing, the line would be read as none.
        last = match role {
            Role::Below => {
                pending.push((column, trimmed));
                continue;
            }
            Role::Top => {
                workflow.keys.push(Key::new(trimmed, Vec::new()));
                Some(Role::Top)
            }
            Role::Job => {
                let name = trimmed.split_once(':').map_or(trimmed, |(name, _)| name);
                workflow.jobs.push(Job {
                    name: name.to_owned(),
                    ..Job::default()
                });
                None
            }
            Role::JobKey => workflow.jobs.last_mut().map(|job| {
                job.keys.push(Key::new(trimmed, Vec::new()));
                Role::JobKey
            }),
            Role::Item(key) => workflow.jobs.last_mut().map(|job| {
                job.steps.push(Step {
                    keys: vec![Key::new(key, Vec::new())],
                });
                Role::StepKey
            }),
            Role::StepKey => workflow
                .jobs
                .last_mut()
                .and_then(|job| job.steps.last_mut())
                .map(|step| {
                    step.keys.push(Key::new(trimmed, Vec::new()));
                    Role::StepKey
                }),
            Role::Neither => None,
        };
    }
    attach(&mut workflow, last.as_ref(), below(&pending));
    workflow
}

/// Where [`read`] stands: the columns it has read the workflow's lines by so far.
#[derive(Default)]
struct Place {
    /// Whether the last line at column 0 was `jobs:`.
    in_jobs: bool,
    /// The column of the job IDs.
    job_ids: Option<usize>,
    /// The column of the keys of the current job.
    job_keys: Option<usize>,
    /// The column of the `steps:` of the current job that opens its steps.
    steps: Option<usize>,
    /// The column of the items under that `steps:`.
    items: Option<usize>,
    /// The column of the keys of the current step.
    step: Option<usize>,
}

impl Place {
    /// The role of a line, the place moved past it.
    fn role<'a>(&mut self, column: usize, trimmed: &'a str) -> Role<'a> {
        if self.step.is_some_and(|keys| column > keys) {
            return Role::Below;
        }
        let item = trimmed.strip_prefix("- ");
        let next_step = item.is_some() && self.items.is_none_or(|at| at == column);
        let in_steps = self
            .steps
            .is_some_and(|at| column > at || (column == at && next_step));
        if !in_steps || next_step {
            self.step = None;
        }
        if !in_steps {
            (self.steps, self.items) = (None, None);
        }
        if column == 0 {
            self.in_jobs = trimmed.starts_with("jobs:");
            (self.job_ids, self.job_keys) = (None, None);
            return Role::Top;
        }
        if !self.in_jobs {
            return Role::Below;
        }
        if in_steps {
            return match item.filter(|_| next_step) {
                Some(rest) => {
                    let key = rest.trim_start_matches(' ');
                    self.items = Some(column);
                    self.step = Some(column + trimmed.len() - key.len());
                    Role::Item(key)
                }
                None if self.step == Some(column) => Role::StepKey,
                None => Role::Neither,
            };
        }
        match self.job_ids {
            Some(at) if column > at => {
                let keys = *self.job_keys.get_or_insert(column);
                if column > keys {
                    return Role::Below;
                }
                if column < keys {
                    return Role::Neither;
                }
                let opens = trimmed.strip_prefix("steps:").is_some_and(|rest| {
                    let rest = rest.trim();
                    rest.is_empty() || rest.starts_with('#')
                });
                if opens {
                    self.steps = Some(column);
                }
                Role::JobKey
            }
            _ => {
                (self.job_ids, self.job_keys) = (Some(column), None);
                Role::Job
            }
        }
    }
}

/// The lines below the last key read, given to that key.
fn attach(workflow: &mut Workflow, last: Option<&Role>, below: Vec<Key>) {
    let key = match last {
        Some(Role::Top) => workflow.keys.last_mut(),
        Some(Role::JobKey) => workflow.jobs.last_mut().and_then(|job| job.keys.last_mut()),
        Some(Role::StepKey) => workflow
            .jobs
            .last_mut()
            .and_then(|job| job.steps.last_mut())
            .and_then(|step| step.keys.last_mut()),
        _ => None,
    };
    if let Some(key) = key {
        key.below = below;
    }
}

/// The steps whose words run from the root without a shell between, each with its job: no step
/// with its own `shell:` or `working-directory:`, none of a job with `defaults:` or a `runs-on:`
/// that names Windows, and none of a workflow with `defaults:`, but a `defaults:` that only sets
/// the shell to bash.
fn steps_at_root(workflow: &Workflow) -> Vec<(&Job, &Step)> {
    // Defaults of the workflow set the shell or the directory of every step, but where they only
    // set the shell to bash (SEC-bash-defaults-keep-the-step §1).
    if workflow.keys.iter().any(moves_off_root) {
        return Vec::new();
    }
    workflow
        .jobs
        .iter()
        .filter(|job| !job.keys.iter().any(runs_elsewhere))
        .flat_map(|job| job.steps.iter().map(move |step| (job, step)))
        .filter(|(_, step)| !has(&step.keys, &["shell", "working-directory"]))
        .collect()
}

/// Whether one of the keys is one of the `names`.
fn has(keys: &[Key], names: &[&str]) -> bool {
    keys.iter().any(|key| names.iter().any(|name| key.is(name)))
}

/// The words of each `run` of the steps whose value is one line of plain words separated by
/// spaces, in their order, as [`Step::run`] reads the value: plain, quoted, or a block of one line.
/// A `run` of any other form has none: a line with a character a shell reads specially, or a
/// value that goes on, on more lines.
fn step_runs(steps: &[(&Job, &Step)]) -> Vec<Vec<String>> {
    steps
        .iter()
        .filter_map(|(_, step)| step.words())
        .filter(|words| !words.is_empty() && words.iter().all(|word| word.chars().all(is_plain)))
        .collect()
}

/// The labels of `--only` of each step of the workflow that runs `nuc gate --ci`, none for a step
/// that runs every declared check: neither the step nor its job has an `if:`, which may skip it,
/// or a `continue-on-error:`, which hides its failure, and its job has no `needs:`, since it is
/// skipped with a job it needs (SEC-gate-jobs-split-declared-checks §8). Since a step may stand for
/// every check, each key of the step, its job, and the workflow has a plain name: YAML reads
/// `"if":` and `if :` as `if:`, and this reading does not.
fn gate_steps(workflow: &Workflow, steps: &[(&Job, &Step)]) -> Vec<Vec<String>> {
    // The keys of the step or its job, each plain, none that keeps the step from deciding.
    let holds = |keys: &[Key], undeciding: &[&str]| {
        keys.iter().all(Key::is_plain) && !has(keys, undeciding)
    };
    let top = |key: &Key| {
        // YAML 1.1 reads a bare `on` as a boolean, so it is often quoted; `---` opens the document.
        key.is_plain() || key.is("\"on\"") || key.is("'on'") || key.name == "---"
    };
    if !workflow.keys.iter().all(top) {
        return Vec::new();
    }
    steps
        .iter()
        .filter(|(job, step)| {
            holds(&job.keys, &check_lists::UNDECIDING_JOB_KEYS)
                && holds(&step.keys, &check_lists::UNDECIDING_STEP_KEYS)
        })
        .filter_map(|(_, step)| step.gate())
        .collect()
}

/// Whether a key of a job may run its steps' words otherwise than from the root without a shell:
/// `defaults:`, a `runs-on:` whose line names Windows anywhere, whose default shell is `pwsh`, or
/// a `runs-on:` whose value stands on deeper lines, such as a mapping with `labels:` or a block
/// list, which is not read and so is taken as Windows.
fn runs_elsewhere(key: &Key) -> bool {
    let windows = key.is("runs-on")
        && key.value.as_deref().is_some_and(|on| {
            let on = on.trim();
            on.is_empty() || on.starts_with('#') || on.to_ascii_lowercase().contains("windows")
        });
    windows || moves_off_root(key)
}

/// Whether the key is a `defaults:` that may run a step's words otherwise than as a step without
/// it: every `defaults:` but one whose only key is `run:`, whose only key is `shell:` with the
/// value `bash`, plain or in single or double quotes, and nothing but spaces after it; nothing
/// may follow `defaults:` or `run:` on their lines (SEC-bash-defaults-keep-the-step §1).
fn moves_off_root(key: &Key) -> bool {
    fn only<'k>(key: &'k Key, name: &str) -> Option<&'k Key> {
        let [below] = key.below.as_slice() else {
            return None;
        };
        // A list item is no key of a mapping.
        (key.value.as_deref()?.trim_matches(' ').is_empty() && !below.item && below.is(name))
            .then_some(below)
    }
    let bash = only(key, "run")
        .and_then(|run| only(run, "shell"))
        .is_some_and(|shell| {
            shell.below.is_empty()
                && matches!(
                    shell.value.as_deref().map(|value| value.trim_matches(' ')),
                    Some("bash" | "'bash'" | "\"bash\"")
                )
        });
    key.is("defaults") && !bash
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words of the plain runs of the steps the rule reads in the workflow.
    fn step_runs(text: &[u8]) -> Vec<Vec<String>> {
        super::step_runs(&steps_at_root(&read(text)))
    }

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
                vec!["cargo", "fmt"],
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
            // A block whose `#` line is content: `>-` folds it into a comment before the words.
            "jobs:\n  a:\n    steps:\n      - run: >-\n          # c\n          cargo fmt\n",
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
            "\u{feff}defaults:\n  run:\n    working-directory: sub\njobs:\n  a:\n    steps:\n      \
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

    /// A `defaults:` of the workflow or of the job whose only setting is `run: shell: bash` keeps
    /// a step of a declared check's words and a step `nuc gate --ci` standing; every other
    /// `defaults:`, a job on Windows, and a step's own `shell: bash` still keep them from counting.
    /// Verifies: SEC-bash-defaults-keep-the-step
    #[test]
    fn a_defaults_that_only_sets_the_shell_to_bash_keeps_the_step_standing() {
        let gate = "nuc gate --ci \"$A\" \"$B\" \"$C\"";
        let at = |defaults: &str, top: bool| {
            let job_defaults = if top {
                String::new()
            } else {
                defaults
                    .lines()
                    .map(|line| format!("    {line}\n"))
                    .collect()
            };
            let top = if top { defaults } else { "" };
            format!(
                "{top}jobs:\n  a:\n{job_defaults}    steps:\n      - run: cargo fmt\n      \
                 - run: {gate}\n"
            )
        };
        let stands = |text: &str| {
            let workflow = read(text.as_bytes());
            let steps = steps_at_root(&workflow);
            // The gate's words hold quotes and `$`, so they match no declared check's words.
            step_runs(text.as_bytes()) == [vec!["cargo", "fmt"]]
                && gate_steps(&workflow, &steps).iter().any(Vec::is_empty)
        };
        // Whether either step counts: the declared check's words, or `nuc gate --ci`.
        let counts = |text: &str| {
            let workflow = read(text.as_bytes());
            let steps = steps_at_root(&workflow);
            !step_runs(text.as_bytes()).is_empty()
                || gate_steps(&workflow, &steps).iter().any(Vec::is_empty)
        };
        for value in ["bash", "'bash'", "\"bash\"", "bash  "] {
            let defaults = format!("defaults:\n  run:\n    shell: {value}\n");
            for top in [true, false] {
                let text = at(&defaults, top);
                assert!(stands(&text), "no match in: {text}");
            }
        }
        // A comment line inside the block is no key.
        let text = at("defaults:\n  # the shell\n  run:\n    shell: bash\n", true);
        assert!(stands(&text), "no match in: {text}");
        for defaults in [
            "defaults:\n  run:\n    working-directory: sub\n",
            "defaults:\n  run:\n    shell: sh\n",
            "defaults:\n  run:\n    shell: pwsh\n",
            "defaults:\n  run:\n    shell: bash -e {0}\n",
            "defaults:\n  run:\n    shell: bash # the shell\n",
            "defaults:\n  run:\n    shell: bash\n    working-directory: sub\n",
            "defaults:\n  run:\n    shell: bash\n  other: x\n",
            "defaults:\n  run:\n    shell:\n      bash\n",
            "defaults:\n  run: { shell: bash }\n",
            "defaults: # x\n  run:\n    shell: bash\n",
            "defaults:\n  run: # x\n    shell: bash\n",
            "defaults:\n  - run:\n      shell: bash\n",
            "defaults:\n  run:\n    - shell: bash\n",
            "defaults:\n",
        ] {
            for top in [true, false] {
                let text = at(defaults, top);
                assert!(!counts(&text), "counted in: {text}");
            }
        }
        // Windows, and a step's own shell, still keep the step from counting.
        let text = format!(
            "jobs:\n  a:\n    runs-on: windows-latest\n    defaults:\n      run:\n        \
             shell: bash\n    steps:\n      - run: cargo fmt\n      - run: {gate}\n"
        );
        assert!(!counts(&text), "counted in: {text}");
        for step in ["cargo fmt", gate] {
            let text = format!(
                "defaults:\n  run:\n    shell: bash\njobs:\n  a:\n    steps:\n      \
                 - run: {step}\n        shell: bash\n"
            );
            assert!(!counts(&text), "counted in: {text}");
        }
    }

    fn job<'a>(workflow: &'a Workflow, name: &str) -> &'a Job {
        let job = workflow.jobs.iter().find(|job| job.name == name);
        job.unwrap_or_else(|| panic!("no job '{name}'"))
    }

    /// The names of the keys.
    fn names(keys: &[Key]) -> Vec<&str> {
        keys.iter().map(|key| key.name.as_str()).collect()
    }

    /// The cases of the shapes that move a step are those of `tests/declared_steps.rs`, which
    /// decides what moves it; these hold where the reading puts each key.
    #[test]
    fn the_reading_holds_the_jobs_their_steps_their_one_line_runs_and_the_keys_below() {
        let text = "on: push\njobs:\n  build:\n    steps:\n      - name: a\n        run: \
                    bash scripts/check-build.sh\n      - run: cargo fmt --all --check\n  \
                    other:\n    defaults:\n      run:\n        working-directory: x\n    steps:\n      \
                    - run: |\n          cargo fmt\n      - run: cargo fmt\n        \
                    working-directory: crates/x\n      - run: cargo fmt\n        env:\n          \
                    RUSTUP_TOOLCHAIN: nightly\n";
        let workflow = read(text.as_bytes());
        assert_eq!(names(&workflow.keys), ["on", "jobs"]);
        assert!(workflow.keys.iter().all(|key| key.below.is_empty()));
        let jobs: Vec<&str> = workflow.jobs.iter().map(|job| job.name.as_str()).collect();
        assert_eq!(jobs, ["build", "other"]);
        let build = job(&workflow, "build");
        assert_eq!(names(&build.keys), ["steps"]);
        let runs: Vec<Option<String>> = build.steps.iter().map(Step::run).collect();
        assert_eq!(
            runs,
            [
                Some("bash scripts/check-build.sh".to_owned()),
                Some("cargo fmt --all --check".to_owned())
            ]
        );
        let other = job(&workflow, "other");
        assert_eq!(names(&other.keys), ["defaults", "steps"]);
        assert!(other.keys[0].any("working-directory"));
        assert!(other.keys[1].below.is_empty());
        let keys: Vec<Vec<&str>> = other.steps.iter().map(|step| names(&step.keys)).collect();
        assert_eq!(
            keys,
            [
                vec!["run"],
                vec!["run", "working-directory"],
                vec!["run", "env"]
            ]
        );
        assert_eq!(names(&other.steps[2].keys[1].below), ["RUSTUP_TOOLCHAIN"]);
        // A block run of one line is read as its line.
        assert_eq!(other.steps[0].run().as_deref(), Some("cargo fmt"));

        // A job's own keys stand wherever they stand: `defaults:` after `steps:`, and after a block
        // list such as `needs:`, whose items are no steps.
        for (job, keys) in [
            (
                "    steps:\n      - run: cargo fmt\n    defaults:\n      run:\n        \
                 working-directory: crates/x\n",
                vec!["steps", "defaults"],
            ),
            (
                "    needs:\n      - docs\n    defaults:\n      run:\n        \
                 working-directory: crates/x\n    steps:\n      - run: cargo fmt\n",
                vec!["needs", "defaults", "steps"],
            ),
        ] {
            let workflow = read(format!("jobs:\n  build:\n{job}").as_bytes());
            let build = self::job(&workflow, "build");
            assert_eq!(names(&build.keys), keys, "{job}");
            assert_eq!(build.steps.len(), 1, "{job}");
            assert_eq!(names(&build.steps[0].keys), ["run"], "{job}");
        }
    }

    /// A line in `steps:` at a column between an item and its keys, or one between the column of
    /// the job IDs and that of the job's keys, is read as none; of two `run:` keys of a step, the
    /// last counts.
    #[test]
    fn a_line_between_the_columns_is_no_key_and_the_last_run_counts() {
        let text = "jobs:\n  a:\n    steps:\n      - run: cargo fmt\n       shell: bash\n         \
                    x: y\n  b:\n    runs-on: x\n   defaults:\n    steps:\n      \
                    - run: cargo test\n  \
                    c:\n    steps:\n      - run: cargo first\n        run: cargo last\n";
        assert_eq!(
            step_runs(text.as_bytes()),
            [
                vec!["cargo", "fmt"],
                vec!["cargo", "test"],
                vec!["cargo", "last"]
            ]
        );
    }

    /// The lines below a key nest by their columns, an item's `- ` dropped; a line of no colon
    /// has no value.
    #[test]
    fn the_lines_below_a_key_are_read_as_keys_by_their_columns() {
        let text = "jobs:\n  a:\n    strategy:\n      matrix:\n        os: [x]\n        include:\n          \
                    - working-directory: y\n            env: z\n      fail-fast: false\n    \
                    needs:\n      - docs\n";
        let key = |name: &str, value: Option<&str>, below: Vec<Key>| Key {
            name: name.to_owned(),
            value: value.map(str::to_owned),
            item: false,
            below,
        };
        let item = |key: Key| Key { item: true, ..key };
        let include = key(
            "include",
            Some(""),
            vec![item(key(
                "working-directory",
                Some(" y"),
                vec![key("env", Some(" z"), vec![])],
            ))],
        );
        let matrix = key(
            "matrix",
            Some(""),
            vec![key("os", Some(" [x]"), vec![]), include],
        );
        let strategy = key(
            "strategy",
            Some(""),
            vec![matrix, key("fail-fast", Some(" false"), vec![])],
        );
        let needs = key("needs", Some(""), vec![item(key("docs", None, vec![]))]);
        assert_eq!(read(text.as_bytes()).jobs[0].keys, [strategy, needs]);
    }

    /// On a tree without `.github/`, no declared check is held to a step; with `.github/` and
    /// without `checks.yml`, each one is unmatched, as before.
    /// Verifies: API-tree-without-adapter-reports-nothing
    #[test]
    fn a_tree_without_the_adapter_holds_no_declared_check_to_a_step() {
        let toml = "minimum = \"0.3.0\"\nrules = []\n\n[[check]]\nlabel = \"a\"\nrun = [\"cargo\", \
                    \"a\"]\n\n[[check]]\nlabel = \"b\"\nrun = [\"cargo\", \"b\"]\n";
        let config = crate::config::read(toml, crate::config::Version(0, 9, 0)).expect("read");
        let keys = |without_adapter: bool| -> Vec<String> {
            let inputs = Inputs {
                toml: Some(config.clone()),
                check_lists: crate::check_lists::CheckLists {
                    without_adapter,
                    ..crate::check_lists::CheckLists::default()
                },
                ..Inputs::default()
            };
            check(&inputs)
                .findings
                .into_iter()
                .map(|f| format!("{}:{}", f.rule, f.reason))
                .collect()
        };
        assert_eq!(keys(true), Vec::<String>::new());
        assert_eq!(keys(false), ["checks/declared:unmatched"; 2]);
    }

    /// The labels of the two declared checks `a` and `b` that no step of the workflow runs.
    fn left(workflow: &str) -> Vec<String> {
        let toml = "minimum = \"0.3.0\"\nrules = []\n\n[[check]]\nlabel = \"a\"\nrun = [\"cargo\", \
                    \"a\"]\n\n[[check]]\nlabel = \"b\"\nrun = [\"cargo\", \"b\"]\n";
        let config = crate::config::read(toml, crate::config::Version(0, 9, 0)).expect("read");
        unmatched(&config.checks, Some(workflow.as_bytes()))
            .into_iter()
            .map(|check| check.label.clone())
            .collect()
    }

    const CI: &str = "nuc gate --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\"";

    /// One step of the words `nuc gate --ci` and three variables in double quotes runs every
    /// declared check, `--verbose` before `--ci`, at the end, or both, a variable's name of capital
    /// letters, digits, and `_`, and the value plain, in YAML quotes, or a block of one line, as
    /// `github/check-lists` reads it; every other `run` that names `nuc gate`, and a step through
    /// the Action, runs none.
    /// Verifies: SEC-gate-jobs-split-declared-checks
    #[test]
    fn a_step_nuc_gate_ci_of_three_quoted_variables_runs_every_declared_check() {
        let step = |keys: &str| left(&format!("jobs:\n  a:\n    steps:\n      - {keys}\n"));
        for run in [
            CI,
            "nuc gate --verbose --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\"",
            "nuc gate --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\" --verbose",
            "nuc  gate --ci \"$_A\"  \"$B2\" \"$C\"  ",
            "nuc gate --verbose --ci \"$A\" \"$B\" \"$C\" --verbose",
            "nuc gate --ci \"$1\" \"$B\" \"$C\"",
            "nuc gate\t--ci \"$A\" \"$B\" \"$C\"",
            "'nuc gate --ci \"$A\" \"$B\" \"$C\"'",
            "\"nuc gate --ci \\\"$A\\\" \\\"$B\\\" \\\"$C\\\"\" # the gate",
            "|\n          nuc gate --ci \"$A\" \"$B\" \"$C\"",
            ">-\n          nuc gate --ci \"$A\" \"$B\" \"$C\"",
        ] {
            assert!(step(&format!("run: {run}")).is_empty(), "{run}");
        }
        for run in [
            "nuc gate",
            "nuc gate --verbose",
            "nuc gate --changed --ci \"$A\" \"$B\" \"$C\"",
            "nuc gate --only a --ci \"$A\" \"$B\" \"$C\"",
            "nuc gate --ci --verbose \"$A\" \"$B\" \"$C\"",
            "nuc gate --ci \"$A\" \"$B\"",
            "nuc gate --ci \"$A\" \"$B\" \"$C\" \"$D\"",
            "nuc gate --ci $A \"$B\" \"$C\"",
            "nuc gate --ci main \"$B\" \"$C\"",
            "nuc gate --ci '$A' \"$B\" \"$C\"",
            "nuc gate --ci \"${A}\" \"$B\" \"$C\"",
            "nuc gate --ci \"$a\" \"$B\" \"$C\"",
            "nuc gate --ci \"$\" \"$B\" \"$C\"",
            "nuc gate --ci \"$A$B\" \"$B\" \"$C\"",
            "nuc gate --ci \"$A\" \"$B\" \"$C\" || true",
            "nuc gate --ci \"$A\" \"$B\" \"$C\" # a comment",
            "nuc gate --ci \"$A\" \"$B\" \"$C\"; true",
            "./nuc gate --ci \"$A\" \"$B\" \"$C\"",
            "true nuc gate --ci \"$A\" \"$B\" \"$C\"",
            "nuc gate --ci \"$A\" \"$B\" \"$C\"\n          --only a",
            "|\n          nuc gate --ci \"$A\" \"$B\" \"$C\"\n          --only a",
            ">-\n          # c\n          nuc gate --ci \"$A\" \"$B\" \"$C\"",
            "|\n          nuc gate --ci \"$A\" \"$B\" \"$C\"\n            --only a",
            "|\n          # c\n          nuc gate --ci \"$A\" \"$B\" \"$C\"",
            "'nuc gate --ci \"$A\" \"$B\" \"$C\"' trailing",
            "\"nuc gate --ci \\$A \\\"$B\\\" \\\"$C\\\"\"",
        ] {
            assert_eq!(step(&format!("run: {run}")), ["a", "b"], "{run}");
        }
        let action = "uses: hivevm/nuc-tools@v0.10.0\n        with:\n          args: gate --ci \
                      \"$A\" \"$B\" \"$C\"";
        assert_eq!(step(action), ["a", "b"]);
    }

    /// Gate jobs may split the declared checks by label: a step `nuc gate --ci` with options
    /// `--only` runs the checks its labels name, in one of the three forms of a label, and no
    /// other. Two jobs that each run a subset run every check, a check no job names is left, and a
    /// step that may be skipped counts for none. A label in a form a shell reads otherwise, or an
    /// option `--only` before `--ci`, makes the step none.
    /// Verifies: SEC-gate-jobs-split-declared-checks
    #[test]
    fn gate_steps_with_only_run_the_declared_checks_of_their_labels() {
        let jobs = |steps: &[&str]| {
            let mut yml = String::from("jobs:\n");
            for (n, step) in steps.iter().enumerate() {
                yml.push_str(&format!("  j{n}:\n    steps:\n      - {step}\n"));
            }
            left(&yml)
        };
        let only = |labels: &str| format!("run: {CI} {labels}");
        assert!(jobs(&[&only("--only a"), &only("--only b")]).is_empty());
        assert!(jobs(&[&only("--only a --only b")]).is_empty());
        assert!(jobs(&[&only("--only \"a\" --only 'b' --verbose")]).is_empty());
        assert_eq!(jobs(&[&only("--only a")]), ["b"]);
        assert_eq!(jobs(&[&only("--only c")]), ["a", "b"]);
        assert_eq!(
            jobs(&[
                &only("--only a"),
                &format!("if: always()\n        {}", only("--only b"))
            ]),
            ["b"]
        );
        for labels in [
            "--only \"a$b\"",
            "--only a;b",
            "--only \"a",
            "--only a\"b\"",
            "--only",
            "--onlya",
            "--only a --verbose --only b",
        ] {
            assert_eq!(jobs(&[&only(labels)]), ["a", "b"], "{labels}");
        }
        let toml = "minimum = \"0.3.0\"\nrules = []\n\n[[check]]\nlabel = \"two words\"\nrun = \
                    [\"cargo\", \"a\"]\n";
        let config = crate::config::read(toml, crate::config::Version(0, 9, 0)).expect("read");
        let yml = format!(
            "jobs:\n  a:\n    steps:\n      - {}\n",
            only("--only 'two words'")
        );
        assert!(unmatched(&config.checks, Some(yml.as_bytes())).is_empty());
    }

    /// A declared check whose own words name `nuc gate` is run by a step of the same words, as
    /// any declared check is; such a step runs no other. The rule reads no `on:`: a step of a
    /// workflow that only `workflow_dispatch` triggers counts as well.
    /// Verifies: SEC-gate-jobs-split-declared-checks
    #[test]
    fn a_declared_nuc_gate_matches_its_own_words_and_no_trigger_is_read() {
        let toml = "minimum = \"0.3.0\"\nrules = []\n\n[[check]]\nlabel = \"g\"\nrun = [\"nuc\", \
                    \"gate\", \"--changed\"]\n\n[[check]]\nlabel = \"b\"\nrun = [\"cargo\", \
                    \"b\"]\n";
        let config = crate::config::read(toml, crate::config::Version(0, 9, 0)).expect("read");
        let unrun = |workflow: &str| -> Vec<String> {
            unmatched(&config.checks, Some(workflow.as_bytes()))
                .into_iter()
                .map(|check| check.label.clone())
                .collect()
        };
        let steps = "jobs:\n  a:\n    steps:\n      - run: nuc gate --changed\n";
        assert_eq!(unrun(steps), ["b"]);
        assert_eq!(unrun(&format!("on: workflow_dispatch\n{steps}")), ["b"]);
        let gate = format!("on: workflow_dispatch\njobs:\n  a:\n    steps:\n      - run: {CI}\n");
        assert!(unrun(&gate).is_empty());
    }

    /// A declared check with `files` runs only in a step `nuc gate --ci`: a step of its own words
    /// does not run it, since its files are known only when the gate runs.
    /// Verifies: SEC-gate-jobs-split-declared-checks
    #[test]
    fn a_declared_check_with_files_is_run_by_a_step_nuc_gate_ci_alone() {
        let toml = "minimum = \"0.14.0\"\nrules = []\n\n[[check]]\nlabel = \"f\"\nrun = [\"lint\"]\n\
                    files = [\"*.sh\"]\n";
        let config = crate::config::read(toml, crate::config::Version(0, 14, 0)).expect("read");
        let unrun = |workflow: &str| -> Vec<String> {
            unmatched(&config.checks, Some(workflow.as_bytes()))
                .into_iter()
                .map(|check| check.label.clone())
                .collect()
        };
        assert_eq!(unrun("jobs:\n  a:\n    steps:\n      - run: lint\n"), ["f"]);
        assert!(unrun(&format!("jobs:\n  a:\n    steps:\n      - run: {CI}\n")).is_empty());
        let shown = finding(&config.checks[0]);
        assert_eq!(shown.line, Some(4));
        assert!(
            shown
                .message
                .starts_with("the check 'f' holds 'files', which only a step"),
            "{}",
            shown.message
        );
    }

    /// What may keep the step from running, from failing the job, or from running as `nuc` alone
    /// from the root keeps it from counting; a check beside it with a step of its own is judged by
    /// that step, an `if:` on it as before.
    /// Verifies: SEC-gate-jobs-split-declared-checks
    #[test]
    fn a_step_nuc_gate_ci_that_may_not_run_or_not_fail_runs_no_declared_check() {
        for (workflow, job, step) in [
            ("", "", "if: always()"),
            ("", "", "continue-on-error: true"),
            ("", "", "shell: bash"),
            ("", "", "working-directory: sub"),
            ("", "if: github.event_name == 'push'", ""),
            ("", "continue-on-error: true", ""),
            ("", "needs: b", ""),
            ("", "needs:\n      - b", ""),
            ("", "defaults: {run: {shell: bash}}", ""),
            ("", "runs-on: windows-latest", ""),
            ("defaults: {run: {shell: bash}}", "", ""),
        ] {
            let text = |own: &str| {
                format!(
                    "{workflow}\njobs:\n  a:\n    {job}\n    steps:\n      - run: {CI}\n        \
                     {step}\n{own}"
                )
            };
            let case = text("");
            assert_eq!(left(&case), ["a", "b"], "{case}");
            // The step of another job counts for its own check alone, whatever its `if:`.
            let case = text("  b:\n    if: x\n    steps:\n      - run: cargo b\n        if: y\n");
            let own: &[&str] = if workflow.is_empty() {
                &["a"]
            } else {
                &["a", "b"]
            };
            assert_eq!(left(&case), own, "{case}");
        }
        // A key YAML reads as one of these, in a spelling this reading takes for another.
        for key in [
            "\"if\": false",
            "'if': false",
            "if : false",
            "? if",
            "<<: *never",
            "'continue-on-error': true",
            "\"shell\": pwsh",
            "\"runs-on\": windows-latest",
            "\"defaults\": {run: {shell: pwsh}}",
        ] {
            for case in [
                format!("jobs:\n  a:\n    steps:\n      - run: {CI}\n        {key}\n"),
                format!("jobs:\n  a:\n    steps:\n      - {key}\n        run: {CI}\n"),
                format!("jobs:\n  a:\n    {key}\n    steps:\n      - run: {CI}\n"),
                format!("{key}\njobs:\n  a:\n    steps:\n      - run: {CI}\n"),
            ] {
                assert_eq!(left(&case), ["a", "b"], "{case}");
            }
        }
        // `on` is often quoted, since YAML 1.1 reads it as a boolean, and `---` opens a document.
        for top in ["\"on\": push", "'on': push", "---\nname: x\non: push"] {
            let case = format!("{top}\njobs:\n  a:\n    steps:\n      - run: {CI}\n");
            assert!(left(&case).is_empty(), "{case}");
        }
        // Keys that keep the step as it is.
        let text = format!(
            "jobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - name: Gate\n        env:\n          \
             INTO: x\n          if: y\n        run: {CI}\n"
        );
        assert!(left(&text).is_empty());
    }
}
