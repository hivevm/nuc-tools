//! The steps of this repository's declared checks that run cargo.
//! Verifies: OPS-toolchain-checks-declared-for-gate
//!
//! Each check `nuc.toml` declares whose program is `cargo` names no toolchain. Its step in
//! `.github/workflows/checks.yml` stands in the job `checks`, which runs `scripts/check-all.sh` and
//! through it `scripts/check-build.sh`, and runs from the root of the checkout on the pinned
//! toolchain: neither the step, nor its job, nor the workflow names a `working-directory:` or a
//! `RUSTUP_TOOLCHAIN:`. So cargo reads the toolchain `rust-toolchain.toml` pins there. That the
//! step exists at all is the rule `checks/declared`'s.
//!
//! The workflow is read as `checks/declared` reads it, by `nuc::rules::checks_declared::read`: a
//! step's command is its one-line `run:`, and a `working-directory:` or a `RUSTUP_TOOLCHAIN:` moves
//! it where it stands as a key of the step, of its job, or of the workflow, or at any depth below
//! one, but for the lines of the job's steps and of the workflow's jobs.

mod support;

use std::fs;

use nuc::config::{self, Version};
use nuc::rules::checks_declared::{self, Job, Key, Step, Workflow};

const RUNNER: &str = "bash scripts/check-all.sh ";
const BUILD_JOB: &str = "checks";

/// Whether one of the keys, or a line below one, moves a step off the root or off the pinned
/// toolchain.
fn moves(keys: &[Key]) -> bool {
    keys.iter()
        .any(|key| key.any("working-directory") || key.any("RUSTUP_TOOLCHAIN"))
}

/// Whether the step runs elsewhere than the root or on another toolchain: a key of its own, of
/// its job, or of the workflow, or a line below one, moves it.
fn moved(workflow: &Workflow, job: &Job, step: &Step) -> bool {
    moves(&step.keys) || moves(&job.keys) || moves(&workflow.keys)
}

#[test]
fn a_declared_cargo_check_runs_beside_the_build_on_the_pinned_toolchain() {
    let root = support::sources::root();
    let toml = fs::read_to_string(root.join("nuc.toml")).expect("nuc.toml is readable");
    let running = Version::parse(env!("CARGO_PKG_VERSION")).expect("the version of the crate");
    let config = config::read(&toml, running).expect("nuc.toml is read");
    let text = fs::read(root.join(".github/workflows/checks.yml"))
        .expect(".github/workflows/checks.yml is readable");
    let workflow = checks_declared::read(&text);
    let build = workflow
        .jobs
        .iter()
        .find(|job| job.name == BUILD_JOB)
        .unwrap_or_else(|| panic!("checks.yml has no job '{BUILD_JOB}'"));
    assert!(
        build
            .steps
            .iter()
            .any(|step| step.run().is_some_and(|run| run.starts_with(RUNNER))),
        "the job '{BUILD_JOB}' of checks.yml does not run '{RUNNER}'"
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
        for job in &workflow.jobs {
            let name = &job.name;
            let runs = |step: &&Step| {
                step.words()
                    .is_some_and(|run| run.into_iter().eq(check.words()))
            };
            for step in job.steps.iter().filter(runs) {
                homes += 1;
                assert_eq!(
                    name, BUILD_JOB,
                    "the step '{words}' of the declared check '{label}' stands in the job \
                     '{name}', not in '{BUILD_JOB}'"
                );
                assert!(
                    !moved(&workflow, job, step),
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

/// Each case holds the step `run: cargo fmt` of the job `checks`, and whether a key of the step,
/// of the job, or of the workflow, or a line below one, moves it.
#[test]
fn a_working_directory_or_a_toolchain_on_the_step_its_job_or_the_workflow_moves_it() {
    let step = "    steps:\n      - run: cargo fmt\n";
    for (case, moves) in [
        (format!("jobs:\n  checks:\n{step}"), false),
        // On another job, a key moves none of the steps of checks.
        (
            format!(
                "jobs:\n  checks:\n{step}  other:\n    defaults:\n      run:\n        \
                 working-directory: x\n    env:\n      RUSTUP_TOOLCHAIN: nightly\n{step}"
            ),
            false,
        ),
        // On the step.
        (
            format!("jobs:\n  checks:\n{step}        working-directory: crates/x\n"),
            true,
        ),
        (
            format!("jobs:\n  checks:\n{step}        env:\n          RUSTUP_TOOLCHAIN: nightly\n"),
            true,
        ),
        // On the job: `defaults:` before `steps:`, after it, and after a block list such as
        // `needs:`, whose items are no steps; and `env:`.
        (
            format!(
                "jobs:\n  checks:\n    defaults:\n      run:\n        working-directory: x\n{step}"
            ),
            true,
        ),
        (
            format!(
                "jobs:\n  checks:\n{step}    defaults:\n      run:\n        working-directory: x\n"
            ),
            true,
        ),
        (
            format!(
                "jobs:\n  checks:\n    needs:\n      - docs\n    defaults:\n      run:\n        \
                 working-directory: x\n{step}"
            ),
            true,
        ),
        (
            format!("jobs:\n  checks:\n    env:\n      RUSTUP_TOOLCHAIN: nightly\n{step}"),
            true,
        ),
        // On the workflow.
        (
            format!("defaults:\n  run:\n    working-directory: x\njobs:\n  checks:\n{step}"),
            true,
        ),
        (
            format!("env:\n  RUSTUP_TOOLCHAIN: nightly\njobs:\n  checks:\n{step}"),
            true,
        ),
    ] {
        let workflow = checks_declared::read(case.as_bytes());
        let build = workflow
            .jobs
            .iter()
            .find(|job| job.name == BUILD_JOB)
            .expect("the case has a job checks");
        let [fmt] = &build.steps[..] else {
            panic!("the job checks has one step in: {case}");
        };
        assert_eq!(fmt.run(), Some("cargo fmt"), "{case}");
        assert_eq!(moved(&workflow, build, fmt), moves, "{case}");
    }
}
