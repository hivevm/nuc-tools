//! The steps of this repository's declared checks that run cargo.
//! Verifies: OPS-rust-behind-scripts-or-declared
//!
//! Each check `nuc.toml` declares whose program is `cargo` names no toolchain. Its step in
//! `.github/workflows/checks.yml` stands in the job `build`, which runs
//! `bash scripts/check-build.sh`, and runs from the root of the checkout on the pinned toolchain:
//! neither the step, nor its job, nor the workflow names a `working-directory:` or a
//! `RUSTUP_TOOLCHAIN:`. So cargo reads the toolchain `rust-toolchain.toml` pins there. That the
//! step exists at all is the rule `checks/declared`'s.
//!
//! The workflow is read by its lines and their indentation. A job is a key two columns in under
//! `jobs:`. Its own keys stand at the indentation of its first line. A step starts at an item `- `
//! at the indentation of the first item under its key `steps:`, and every deeper line belongs to
//! that step. Every other line of the job belongs to the job, wherever it stands. A step's command
//! is the value of its one-line `run:`.

mod support;

use std::collections::BTreeMap;
use std::fs;

use nuc::config::{self, Version};

const BUILD: &str = "bash scripts/check-build.sh";
const BUILD_JOB: &str = "build";

/// A step of a job: its one-line `run:`, if it has one, and whether it names a working directory
/// or a toolchain.
#[derive(Debug, Default, PartialEq, Eq)]
struct Step {
    run: Option<String>,
    elsewhere: bool,
}

/// A job: whether a line of its own outside its steps, such as under `defaults:` or `env:`, names a
/// working directory or a toolchain, and its steps in their order.
#[derive(Debug, Default, PartialEq, Eq)]
struct Job {
    elsewhere: bool,
    steps: Vec<Step>,
}

/// The workflow: whether a line outside `jobs:`, such as under `defaults:` or `env:`, names a
/// working directory or a toolchain, and its jobs by name.
#[derive(Debug, Default)]
struct Workflow {
    elsewhere: bool,
    jobs: BTreeMap<String, Job>,
}

impl Workflow {
    fn job(&self, name: &str) -> &Job {
        self.jobs
            .get(name)
            .unwrap_or_else(|| panic!("checks.yml has no job '{name}'"))
    }

    fn runs(&self, name: &str) -> Vec<&str> {
        self.job(name)
            .steps
            .iter()
            .filter_map(|step| step.run.as_deref())
            .collect()
    }
}

/// Whether the key of the line moves a step off the root or off the pinned toolchain.
fn moves_elsewhere(key: &str) -> bool {
    key.starts_with("working-directory:") || key.starts_with("RUSTUP_TOOLCHAIN:")
}

/// Where the reader stands inside a job.
#[derive(Default)]
struct Place {
    /// The indentation of the job's own keys, once its first line is read.
    keys: Option<usize>,
    /// Whether the last key of the job was `steps:`.
    in_steps: bool,
    /// The indentation of the items under `steps:`, once the first is read.
    items: Option<usize>,
}

fn read(text: &str) -> Workflow {
    let mut workflow = Workflow::default();
    let mut job: Option<String> = None;
    let mut place = Place::default();
    let mut in_jobs = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - trimmed.len();
        let key = trimmed.trim_start_matches("- ");
        if indent == 0 {
            in_jobs = trimmed.trim_end() == "jobs:";
            job = None;
            continue;
        }
        if !in_jobs {
            workflow.elsewhere |= moves_elsewhere(key);
            continue;
        }
        if indent == 2 {
            let name = trimmed.trim_end().trim_end_matches(':').to_owned();
            workflow.jobs.entry(name.clone()).or_default();
            job = Some(name);
            place = Place::default();
            continue;
        }
        let Some(current) = job.as_ref().and_then(|name| workflow.jobs.get_mut(name)) else {
            continue;
        };
        let keys = *place.keys.get_or_insert(indent);
        if indent <= keys {
            place.in_steps = trimmed.trim_end() == "steps:";
            place.items = None;
            current.elsewhere |= moves_elsewhere(key);
            continue;
        }
        if place.in_steps
            && trimmed.starts_with("- ")
            && *place.items.get_or_insert(indent) == indent
        {
            current.steps.push(Step::default());
        }
        match current.steps.last_mut().filter(|_| place.in_steps) {
            Some(step) => {
                step.elsewhere |= moves_elsewhere(key);
                if let Some(run) = key.strip_prefix("run: ") {
                    step.run = Some(run.trim().to_owned());
                }
            }
            None => current.elsewhere |= moves_elsewhere(key),
        }
    }
    workflow
}

#[test]
fn a_declared_cargo_check_runs_beside_the_build_on_the_pinned_toolchain() {
    let root = support::sources::root();
    let toml = fs::read_to_string(root.join("nuc.toml")).expect("nuc.toml is readable");
    let running = Version::parse(env!("CARGO_PKG_VERSION")).expect("the version of the crate");
    let config = config::read(&toml, running).expect("nuc.toml is read");
    let text = fs::read_to_string(root.join(".github/workflows/checks.yml"))
        .expect(".github/workflows/checks.yml is readable");
    let workflow = read(&text);
    assert!(
        workflow.runs(BUILD_JOB).contains(&BUILD),
        "the job '{BUILD_JOB}' of checks.yml does not run '{BUILD}'"
    );
    for check in config
        .checks
        .iter()
        .filter(|check| check.program == "cargo")
    {
        let label = &check.label;
        assert!(
            !check.args.iter().any(|arg| arg.starts_with('+')),
            "the declared check '{label}' names a toolchain: {:?}",
            check.args
        );
        let words = check.words().collect::<Vec<_>>().join(" ");
        let mut homes = 0;
        for (name, job) in &workflow.jobs {
            for step in job.steps.iter().filter(|s| s.run.as_ref() == Some(&words)) {
                homes += 1;
                assert_eq!(
                    name, BUILD_JOB,
                    "the step '{words}' of the declared check '{label}' stands in the job \
                     '{name}', not in '{BUILD_JOB}'"
                );
                assert!(
                    !step.elsewhere && !job.elsewhere && !workflow.elsewhere,
                    "the step '{words}' of the declared check '{label}' runs elsewhere than the \
                     root or on another toolchain: its step, its job, or the workflow names a \
                     working-directory or RUSTUP_TOOLCHAIN"
                );
            }
        }
        assert!(
            homes > 0,
            "the declared check '{label}' has no step '{words}'"
        );
    }
}

#[test]
fn the_steps_are_read_with_their_one_line_runs_and_what_moves_them() {
    let text = "on: push\njobs:\n  build:\n    steps:\n      - name: a\n        run: \
                bash scripts/check-build.sh\n      - run: cargo fmt --all --check\n  \
                other:\n    defaults:\n      run:\n        working-directory: x\n    steps:\n      \
                - run: |\n          cargo fmt\n      - run: cargo fmt\n        \
                working-directory: crates/x\n      - run: cargo fmt\n        env:\n          \
                RUSTUP_TOOLCHAIN: nightly\n";
    let workflow = read(text);
    assert!(!workflow.elsewhere);
    assert_eq!(
        workflow.runs("build"),
        vec![BUILD, "cargo fmt --all --check"]
    );
    assert_eq!(
        workflow.job("build"),
        &Job {
            elsewhere: false,
            steps: vec![
                Step {
                    run: Some(BUILD.to_owned()),
                    elsewhere: false
                },
                Step {
                    run: Some("cargo fmt --all --check".to_owned()),
                    elsewhere: false
                },
            ]
        }
    );
    let other = workflow.job("other");
    assert!(other.elsewhere);
    let moved: Vec<bool> = other.steps.iter().map(|step| step.elsewhere).collect();
    assert_eq!(moved, vec![false, true, true]);
    assert_eq!(other.steps[0].run.as_deref(), Some("|"));

    // A job's own keys count wherever they stand: `defaults:` after `steps:`, and after a block
    // list such as `needs:`, whose items are no steps.
    for job in [
        "    steps:\n      - run: cargo fmt\n    defaults:\n      run:\n        \
         working-directory: crates/x\n",
        "    needs:\n      - docs\n    defaults:\n      run:\n        \
         working-directory: crates/x\n    steps:\n      - run: cargo fmt\n",
        "    env:\n      RUSTUP_TOOLCHAIN: nightly\n    steps:\n      - run: cargo fmt\n",
    ] {
        let workflow = read(&format!("jobs:\n  build:\n{job}"));
        let build = workflow.job("build");
        assert!(build.elsewhere, "{job}");
        assert_eq!(build.steps.len(), 1, "{job}");
        assert!(!build.steps[0].elsewhere, "{job}");
    }

    for top in [
        "defaults:\n  run:\n    working-directory: x\n",
        "env:\n  RUSTUP_TOOLCHAIN: nightly\n",
    ] {
        assert!(read(&format!("{top}jobs:\n  build:\n")).elsewhere, "{top}");
    }
}
