//! Where this repository's CI runs the test suite on macOS.
//! Verifies: OPS-toolchain-checks-held-without-parity
//!
//! No pull request waits for a macOS runner: the matrix of the job `portability` of
//! `.github/workflows/parity-and-platforms.yml` names none. The build job of the release workflow
//! and of `.github/workflows/release-test.yml` runs `scripts/check-build.sh` in a step that only
//! macOS runs, before the step that builds the binary and without `continue-on-error:`. The job
//! `publish` of the release workflow needs the build, so a red macOS publishes nothing.
//!
//! The workflows are read by lines, as the rule `checks/declared` reads them: a job is a key two
//! columns in under `jobs:`, and a step runs from its `- ` to the next `- ` at its column.

mod support;

use std::fs;

const BUILD: &str = "run: bash scripts/check-build.sh";
const RELEASE_BUILD: &str = "run: bash release/build.sh ";
const ON_MACOS: &str = "if: runner.os == 'macOS'";

/// The text of a workflow of this repository.
fn workflow(name: &str) -> String {
    let path = support::sources::root()
        .join(".github/workflows")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|err| panic!("{} is readable: {err}", path.display()))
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

/// The step that tests on macOS in the build job, and where it and the step that builds the binary
/// stand among the steps.
fn places(name: &str) -> (Option<(usize, Vec<String>)>, Option<usize>) {
    let text = workflow(name);
    let steps = steps(&job(&text, "build"));
    let macos = steps.iter().enumerate().find_map(|(at, step)| {
        let tests = step.iter().any(|line| line.trim_end() == ON_MACOS)
            && step.iter().any(|line| line.trim_end() == BUILD);
        tests.then(|| (at, step.iter().map(|line| (*line).to_owned()).collect()))
    });
    let build = steps
        .iter()
        .position(|step| step.iter().any(|line| line.starts_with(RELEASE_BUILD)));
    (macos, build)
}

#[test]
fn no_pull_request_waits_for_macos_and_each_release_build_tests_on_it_first() {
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
    assert!(
        portability.iter().any(|line| line.trim() == BUILD),
        "the job 'portability' does not run scripts/check-build.sh"
    );
    for name in ["release.yml", "release-test.yml"] {
        let (macos, build) = places(name);
        let (macos, step) = macos.unwrap_or_else(|| {
            panic!("the build job of {name} has no step '{ON_MACOS}' that runs '{BUILD}'")
        });
        let build = build.unwrap_or_else(|| panic!("the build job of {name} builds no binary"));
        assert!(
            macos < build,
            "the build job of {name} tests on macOS only after it builds the binary"
        );
        assert!(
            !step
                .iter()
                .any(|line| line.starts_with("continue-on-error:")),
            "the macOS test of {name} goes on after it fails"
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
        "      - name: Test",
        "        if: runner.os == 'macOS'",
        "        run: bash scripts/check-build.sh",
    ];
    assert_eq!(
        steps(&job),
        [
            vec![
                "uses: actions/checkout",
                "with:",
                "persist-credentials: false"
            ],
            vec!["name: Test", ON_MACOS, BUILD],
        ]
    );
}
