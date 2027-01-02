//! The declared checks of this repository that run cargo.
//! Verifies: OPS-toolchain-checks-lint-for-windows
//!
//! Each check `nuc.toml` declares whose program is `cargo` names no toolchain. `nuc gate --ci`
//! runs it in the job `checks` of `.github/workflows/checks.yml`, in the step that runs the gate,
//! from the root of the checkout on the pinned toolchain: neither that step, nor its job, nor the
//! workflow names a `working-directory:` or a `RUSTUP_TOOLCHAIN:`. So cargo reads the toolchain
//! `rust-toolchain.toml` pins there. That the gate's step counts for each declared check is the
//! rule `checks/declared`'s.
//!
//! The tables whose program is `cargo` are five, next to each other and in this order: the
//! format, the lint, the lint for Windows, the build, and the tests. The lint for Windows names
//! its target, and `rust-toolchain.toml` lists that target under `targets`, so rustup adds it to
//! the pinned toolchain wherever the gate runs.
//!
//! The workflow is read as `checks/declared` reads it, by `nuc::rules::checks_declared::read`: a
//! step's command is its one-line `run:`, and a `working-directory:` or a `RUSTUP_TOOLCHAIN:` moves
//! it where it stands as a key of the step, of its job, or of the workflow, or at any depth below
//! one, but for the lines of the job's steps and of the workflow's jobs.

mod support;

use std::fs;

use nuc::config::{self, Version};
use nuc::rules::checks_declared::{self, Job, Key, Step, Workflow};

const GATE: &str = "nuc gate ";
const WINDOWS: &str = "x86_64-pc-windows-gnu";

/// The commands of the tables whose program is `cargo`, each its words joined by spaces, in the
/// order of the tables.
const CARGO: [&str; 5] = [
    "cargo fmt --all --check",
    "cargo clippy --all-targets --locked -- -D warnings",
    "cargo clippy --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings",
    "cargo build --locked",
    "cargo test --locked",
];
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
    let gates = build
        .steps
        .iter()
        .filter(|step| step.run().is_some_and(|run| run.starts_with(GATE)))
        .collect::<Vec<_>>();
    assert!(
        !gates.is_empty(),
        "the job '{BUILD_JOB}' of checks.yml does not run '{GATE}'"
    );
    for step in gates {
        assert!(
            !moved(&workflow, build, step),
            "the step '{GATE}' of the job '{BUILD_JOB}' runs elsewhere than the root or on another \
             toolchain: its step, its job, or the workflow names a working-directory or \
             RUSTUP_TOOLCHAIN"
        );
    }
    let cargo = config
        .checks
        .iter()
        .filter(|check| check.program == "cargo")
        .collect::<Vec<_>>();
    assert!(
        !cargo.is_empty(),
        "nuc.toml declares no check that runs cargo"
    );
    for check in cargo {
        assert!(
            !check.args.iter().any(|arg| arg.starts_with('+')),
            "the declared check '{}' names a toolchain: {:?}",
            check.label,
            check.args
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
        assert_eq!(fmt.run().as_deref(), Some("cargo fmt"), "{case}");
        assert_eq!(moved(&workflow, build, fmt), moves, "{case}");
    }
}

/// The targets of `rust-toolchain.toml`: the strings of its one line `targets = [...]`.
fn targets(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("targets = ["))
        .flat_map(|list| list.trim_end_matches(']').split(','))
        .map(|target| target.trim().trim_matches('"').to_owned())
        .filter(|target| !target.is_empty())
        .collect()
}

#[test]
fn the_cargo_tables_lint_for_windows_after_the_host_on_a_target_the_toolchain_lists() {
    let root = support::sources::root();
    let toml = fs::read_to_string(root.join("nuc.toml")).expect("nuc.toml is readable");
    let running = Version::parse(env!("CARGO_PKG_VERSION")).expect("the version of the crate");
    let config = config::read(&toml, running).expect("nuc.toml is read");
    let at = config
        .checks
        .iter()
        .position(|check| check.program == "cargo")
        .expect("nuc.toml declares a check that runs cargo");
    let commands = config.checks[at..]
        .iter()
        .take_while(|check| check.program == "cargo")
        .map(|check| check.words().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>();
    assert_eq!(
        commands, CARGO,
        "the tables of nuc.toml that run cargo, next to each other and in their order"
    );
    let all = config
        .checks
        .iter()
        .filter(|check| check.program == "cargo")
        .count();
    assert_eq!(
        all,
        CARGO.len(),
        "a table that runs cargo stands apart from the others"
    );
    let toolchain = fs::read_to_string(root.join("rust-toolchain.toml"))
        .expect("rust-toolchain.toml is readable");
    assert_eq!(
        targets(&toolchain),
        [WINDOWS],
        "rust-toolchain.toml lists the target of the lint for Windows"
    );
}

#[test]
fn the_targets_of_the_toolchain_are_read_from_their_one_line() {
    assert_eq!(
        targets("[toolchain]\ntargets = [\"a\", \"b\"]\n"),
        ["a", "b"]
    );
    assert_eq!(targets("[toolchain]\ntargets = []\n"), Vec::<String>::new());
    assert_eq!(
        targets("[toolchain]\nchannel = \"1.0\"\n"),
        Vec::<String>::new()
    );
}
