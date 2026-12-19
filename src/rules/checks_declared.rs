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
//!
//! [`read`] is that reading, the one of the workflow in the crate: the workflow's own keys, its
//! jobs by name with their own keys, and each job's steps with their keys and their one-line
//! `run`, each key with the lines below it. `tests/declared_steps.rs` asks it which keys move the
//! steps of the job `checks` off the root or the pinned toolchain
//! (OPS-rust-behind-scripts-or-declared); [`unmatched`] decides on it alone.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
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
    since: EARLIEST,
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
            below,
        }
    }

    /// Whether it is the key `name`: its name, a colon after it.
    fn is(&self, name: &str) -> bool {
        self.name == name && self.value.is_some()
    }

    /// Whether it, or a line below it at any depth, is the key `name`.
    pub fn any(&self, name: &str) -> bool {
        self.is(name) || self.below.iter().any(|key| key.any(name))
    }
}

impl Step {
    /// The value of its last `run:`, the spaces around it dropped, where no line below it goes
    /// on.
    pub fn run(&self) -> Option<&str> {
        let run = self.keys.iter().rfind(|key| key.is("run"))?;
        let value = run.value.as_deref()?.trim_matches(' ');
        run.below.is_empty().then_some(value)
    }

    /// The words of [`Self::run`], split at spaces.
    pub fn words(&self) -> Option<Vec<&str>> {
        Some(
            self.run()?
                .split(' ')
                .filter(|word| !word.is_empty())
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
        let text = text.trim_start_matches("- ").trim_start_matches(' ');
        keys.push(Key::new(text, below(&after[..end])));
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
    for line in lines.iter().filter(|line| content(line)) {
        let column = indent(line);
        let trimmed = &line[column..];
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

/// The words of each `run` of a step of a job that is one line of plain words separated by
/// spaces, in their order. A `run` of any other form has none: a block (`|`), a quoted string, a
/// line with a character a shell reads specially, or a value that goes on, on a line indented
/// deeper than the key; nor has a step with its own `shell:` or `working-directory:`, a step of a
/// job with `defaults:` or a `runs-on:` that names Windows, or any step of a workflow with
/// `defaults:`.
fn step_runs(text: &[u8]) -> Vec<Vec<String>> {
    let workflow = read(text);
    // Defaults of the workflow set the shell or the directory of every step.
    if workflow.keys.iter().any(|key| key.is("defaults")) {
        return Vec::new();
    }
    workflow
        .jobs
        .iter()
        .filter(|job| !job.keys.iter().any(runs_elsewhere))
        .flat_map(|job| &job.steps)
        .filter(|step| {
            !step
                .keys
                .iter()
                .any(|key| key.is("shell") || key.is("working-directory"))
        })
        .filter_map(Step::words)
        .filter(|words| !words.is_empty() && words.iter().all(|word| word.chars().all(is_plain)))
        .map(|words| words.into_iter().map(str::to_owned).collect())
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
    windows || key.is("defaults")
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
        let runs: Vec<Option<&str>> = build.steps.iter().map(Step::run).collect();
        assert_eq!(
            runs,
            [
                Some("bash scripts/check-build.sh"),
                Some("cargo fmt --all --check")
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
        // A block run is no one-line run.
        assert_eq!(other.steps[0].run(), None);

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
            below,
        };
        let include = key(
            "include",
            Some(""),
            vec![key(
                "working-directory",
                Some(" y"),
                vec![key("env", Some(" z"), vec![])],
            )],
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
        let needs = key("needs", Some(""), vec![key("docs", None, vec![])]);
        assert_eq!(read(text.as_bytes()).jobs[0].keys, [strategy, needs]);
    }
}
