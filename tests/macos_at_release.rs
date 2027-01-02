//! Where this repository's CI runs the commands of the tables of `nuc.toml` whose program is
//! `cargo` and that name no `--target`: as steps on Linux arm64 and Windows, and on macOS in the
//! build of a release. The lint for Windows, the one table that names a target, runs in the gate
//! alone.
//! Verifies: OPS-toolchain-checks-lint-for-windows
//!
//! No pull request waits for a macOS runner: the matrix of the job `portability` of
//! `.github/workflows/parity-and-platforms.yml` names none. That job runs each command of the
//! tables as the `run` of a step of its own, in the order of the tables. The build job of the
//! release workflow and of `.github/workflows/release-test.yml` runs the same steps, each only on
//! macOS, before the step that builds the binary and without `continue-on-error:`. The job
//! `publish` of the release workflow needs the build, so a red macOS publishes nothing.
//!
//! The workflows are read by lines, as the rule `checks/declared` reads them: a job is a key two
//! columns in under `jobs:`, and a step runs from its `- ` to the next `- ` at its column.

mod support;

use std::fs;

use nuc::config::{self, Version};

const RELEASE_BUILD: &str = "run: bash release/build.sh ";
const ON_MACOS: &str = "if: runner.os == 'macOS'";

/// The text of a file of this repository.
fn read(path: &str) -> String {
    let path = support::sources::root().join(path);
    fs::read_to_string(&path).unwrap_or_else(|err| panic!("{} is readable: {err}", path.display()))
}

/// The text of a workflow of this repository.
fn workflow(name: &str) -> String {
    read(&format!(".github/workflows/{name}"))
}

/// The commands of the tables of `nuc.toml` whose program is `cargo` and that name no
/// `--target`, in their order, each its words joined by spaces.
fn cargo_commands() -> Vec<String> {
    let running = Version::parse(env!("CARGO_PKG_VERSION")).expect("the version of the crate");
    let config = config::read(&read("nuc.toml"), running).expect("nuc.toml is read");
    config
        .checks
        .iter()
        .filter(|check| check.program == "cargo" && !check.args.iter().any(|arg| arg == "--target"))
        .map(|check| check.words().collect::<Vec<_>>().join(" "))
        .collect()
}

/// The lines of the job `name`: from its key, two columns in, to the next key at that column.
fn job<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let head = format!("  {name}:");
    let mut lines = text.lines().skip_while(|line| line.trim_end() != head);
    let first = lines
        .next()
        .unwrap_or_else(|| panic!("the workflow has no job '{name}'"));
    let rest = lines.take_while(|line| {
        line.is_empty() || line.starts_with("   ") || line.trim_start().starts_with('#')
    });
    std::iter::once(first).chain(rest).collect()
}

/// The steps of a job, the items below its `steps:`, each its lines without comments, trimmed.
fn steps<'a>(job: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut steps: Vec<Vec<&str>> = Vec::new();
    let mut column = None;
    let below = job
        .iter()
        .skip_while(|line| line.trim() != "steps:")
        .skip(1);
    for line in below {
        let text = line.trim_start();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let at = line.len() - text.len();
        if text.starts_with("- ") && column.is_none_or(|column| at == column) {
            column = Some(at);
            steps.push(vec![text.trim_start_matches("- ")]);
        } else if column.is_some_and(|column| at > column) {
            if let Some(step) = steps.last_mut() {
                step.push(text);
            }
        } else if column.is_some() {
            break;
        }
    }
    steps
}

/// The command of a step: the value of its one-line `run:`.
fn command<'a>(step: &[&'a str]) -> Option<&'a str> {
    step.iter()
        .find_map(|line| line.strip_prefix("run: "))
        .map(str::trim_end)
}

/// Where each command runs among the steps, each as the `run` of a step of its own that `kept`
/// keeps, in the order of the commands: the index of each such step, or what is amiss with the
/// first command that has none, or whose step stands before the one of the command before it.
fn held(
    steps: &[Vec<&str>],
    commands: &[String],
    kept: impl Fn(&[&str]) -> bool,
) -> Result<Vec<usize>, String> {
    let mut at = Vec::new();
    for wanted in commands {
        let runs = |step: &Vec<&str>| kept(step) && command(step) == Some(wanted.as_str());
        let from = at.last().map_or(0, |last| last + 1);
        match steps.iter().skip(from).position(runs) {
            Some(found) => at.push(from + found),
            None if steps.iter().any(runs) => {
                return Err(format!("'{wanted}' runs out of the order of the tables"));
            }
            None => return Err(format!("no step runs '{wanted}'")),
        }
    }
    Ok(at)
}

/// Whether a step runs on every runner of its job: it has no `if:`.
fn everywhere(step: &[&str]) -> bool {
    !step.iter().any(|line| line.starts_with("if:"))
}

/// Whether a step runs only on macOS, and stops its job when it fails.
fn on_macos(step: &[&str]) -> bool {
    step.iter().any(|line| line.trim_end() == ON_MACOS)
        && !step
            .iter()
            .any(|line| line.starts_with("continue-on-error:"))
}

#[test]
fn no_pull_request_waits_for_macos_and_each_release_build_tests_on_it_first() {
    let commands = cargo_commands();
    assert!(
        !commands.is_empty(),
        "nuc.toml declares no table whose program is cargo"
    );
    let platforms = workflow("parity-and-platforms.yml");
    let portability = job(&platforms, "portability");
    let named = portability.iter().find(|line| {
        let text = line.trim_start();
        !text.starts_with('#') && text.to_ascii_lowercase().contains("macos")
    });
    assert!(
        named.is_none(),
        "the job 'portability' names a macOS runner: {}",
        named.map_or("", |line| line.trim())
    );
    if let Err(amiss) = held(&steps(&portability), &commands, everywhere) {
        panic!("the job 'portability': {amiss}");
    }
    for name in ["release.yml", "release-test.yml"] {
        let text = workflow(name);
        let steps = steps(&job(&text, "build"));
        let macos = held(&steps, &commands, on_macos).unwrap_or_else(|amiss| {
            panic!("the build job of {name}, on macOS and without continue-on-error: {amiss}")
        });
        let build = steps
            .iter()
            .position(|step| step.iter().any(|line| line.starts_with(RELEASE_BUILD)))
            .unwrap_or_else(|| panic!("the build job of {name} builds no binary"));
        assert!(
            macos.iter().all(|&at| at < build),
            "the build job of {name} tests on macOS only after it builds the binary"
        );
    }
    let release = workflow("release.yml");
    assert!(
        job(&release, "publish")
            .iter()
            .any(|line| line.trim() == "needs: build"),
        "the job 'publish' of release.yml does not wait for the build"
    );
}

#[test]
fn a_pull_request_that_moves_only_the_gate_pin_runs_no_release_test() {
    let text = workflow("release-test.yml");
    let paths: Vec<&str> = text
        .lines()
        .skip_while(|line| line.trim() != "paths:")
        .skip(1)
        .take_while(|line| line.trim_start().starts_with("- "))
        .map(|line| line.trim_start().trim_start_matches("- "))
        .collect();
    let release = paths.iter().position(|path| *path == "release/**");
    let gate = paths.iter().position(|path| *path == "'!release/gate/**'");
    assert!(
        matches!((release, gate), (Some(r), Some(g)) if r < g),
        "the paths of release-test.yml do not leave out release/gate/ after release/**: {paths:?}"
    );
    for kept in ["Cargo.toml", "Cargo.lock", ".github/workflows/release.yml"] {
        assert!(
            paths.contains(&kept),
            "the paths of release-test.yml lose {kept}"
        );
    }
}

/// The build job of a fixture: a checkout, then the commands `a` and `b` as the steps `runs`
/// list, each only on macOS, then the build of the binary. A step `b-everywhere` runs `b` without
/// its `if:`, and a step `b-goes-on` runs it on macOS with `continue-on-error: true`.
fn fixture(runs: &[&str]) -> Vec<Vec<&'static str>> {
    let mut job = vec![
        "  build:",
        "    runs-on: ${{ matrix.os }}",
        "    steps:",
        "      - uses: actions/checkout",
        "        with:",
        "          persist-credentials: false",
        "      # a comment",
    ];
    for run in runs {
        job.push("      - name: Test");
        if *run != "b-everywhere" {
            job.push("        if: runner.os == 'macOS'");
        }
        if *run == "b-goes-on" {
            job.push("        continue-on-error: true");
        }
        job.push(match *run {
            "a" => "        run: cargo a --locked",
            _ => "        run: cargo b --locked",
        });
    }
    job.push("      - run: bash release/build.sh x dist");
    steps(&job)
}

#[test]
fn each_command_of_the_tables_runs_in_a_step_of_its_own_in_their_order() {
    let commands = ["cargo a --locked".to_owned(), "cargo b --locked".to_owned()];
    assert_eq!(
        held(&fixture(&["a", "b"]), &commands, on_macos),
        Ok(vec![1, 2])
    );
    assert_eq!(
        held(&fixture(&["a"]), &commands, on_macos),
        Err("no step runs 'cargo b --locked'".to_owned()),
        "a step that drops one command"
    );
    assert_eq!(
        held(&fixture(&["b", "a"]), &commands, on_macos),
        Err("'cargo b --locked' runs out of the order of the tables".to_owned()),
        "the steps in another order"
    );
    assert_eq!(
        held(&fixture(&["a", "b"]), &commands, everywhere),
        Err("no step runs 'cargo a --locked'".to_owned()),
        "a step behind an if in the job 'portability'"
    );
    assert_eq!(
        held(&fixture(&["a", "b-everywhere"]), &commands, on_macos),
        Err("no step runs 'cargo b --locked'".to_owned()),
        "a step of the release build that runs on every runner"
    );
    assert_eq!(
        held(&fixture(&["a", "b-goes-on"]), &commands, on_macos),
        Err("no step runs 'cargo b --locked'".to_owned()),
        "a macOS step that goes on after it fails"
    );
}

#[test]
fn a_step_is_an_item_below_steps_and_runs_to_the_next_at_its_column() {
    let job = [
        "  build:",
        "    strategy:",
        "      matrix:",
        "        include:",
        "          - { target: a, os: macos-latest }",
        "    runs-on: ${{ matrix.os }}",
        "    steps:",
        "      - uses: actions/checkout",
        "        with:",
        "          persist-credentials: false",
        "      # a comment",
        "      - name: Lint",
        "        if: runner.os == 'macOS'",
        "        run: cargo clippy --locked",
    ];
    assert_eq!(
        steps(&job),
        [
            vec![
                "uses: actions/checkout",
                "with:",
                "persist-credentials: false"
            ],
            vec!["name: Lint", ON_MACOS, "run: cargo clippy --locked"],
        ]
    );
}
