//! The supply chain of a release and of the crates it builds from.
//! Verifies: Q-3
//!
//! A release publishes the binary of each target the build job's matrix names, beside a
//! `SHA256SUMS` that `release/sums.sh` writes and a build-provenance attestation of each binary,
//! which the publish job verifies with `gh attestation verify` before it creates the release. On
//! every pull request, `checks.yml` runs `nuc gate --ci` over every declared check, and one of them
//! runs `scripts/check-deps.sh`, which fails unless `cargo deny check` and `cargo audit` pass. An
//! advisory `deny.toml` ignores names its reason beside its id, and no configuration of
//! `cargo audit` ignores one.
//!
//! The workflows are read by their lines, as written: a step is found by a line of its own.

mod support;

use std::fs;
use std::path::Path;

use nuc::config::{self, Version};
use nuc::rules::checks_declared;

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The lines of the job `name` of a workflow: from its line `  <name>:` to the next job's.
fn job<'a>(workflow: &'a str, name: &str) -> Vec<&'a str> {
    let head = format!("  {name}:");
    let mut lines = workflow.lines().skip_while(|line| line.trim_end() != head);
    assert!(lines.next().is_some(), "the workflow has no job '{name}'");
    lines
        .take_while(|line| {
            line.is_empty() || line.starts_with("    ") || line.trim_start().starts_with('#')
        })
        .collect()
}

/// The index of the first line of `lines` that holds `text`.
fn line_of(lines: &[&str], text: &str, what: &str) -> usize {
    lines
        .iter()
        .position(|line| line.contains(text))
        .unwrap_or_else(|| panic!("the release workflow lacks {what}: no line holds '{text}'"))
}

#[test]
fn a_release_publishes_each_target_with_its_checksum_and_a_verified_attestation() {
    let root = support::sources::root();
    let workflow = read(root, ".github/workflows/release.yml");

    let build = job(&workflow, "build");
    let targets: Vec<&str> = build
        .iter()
        .filter_map(|line| line.trim_start().strip_prefix("- { target: "))
        .filter_map(|rest| rest.split(',').next())
        .collect();
    assert_eq!(
        targets,
        [
            "x86_64-unknown-linux-musl",
            "aarch64-unknown-linux-musl",
            "aarch64-apple-darwin",
            "x86_64-pc-windows-msvc",
        ],
        "the build job's matrix names other targets than Q-4's four platforms"
    );
    line_of(
        &build,
        "name: nuc-${{ matrix.target }}",
        "the artifact of each target",
    );

    let publish = job(&workflow, "publish");
    let download = line_of(&publish, "pattern: nuc-*", "the download of every target");
    let sums = line_of(
        &publish,
        "run: bash release/sums.sh dist",
        "the step of SHA256SUMS",
    );
    let attest = line_of(
        &publish,
        "uses: actions/attest-build-provenance@",
        "the attestation step",
    );
    let subjects = line_of(
        &publish,
        "subject-path: dist/nuc-*",
        "the attestation of every binary",
    );
    let verify = line_of(
        &publish,
        "gh attestation verify \"$binary\"",
        "the verification",
    );
    let each = line_of(
        &publish,
        "for binary in dist/nuc-*; do",
        "the loop over every binary",
    );
    let signer = line_of(
        &publish,
        "--signer-workflow \"$GITHUB_REPOSITORY/.github/workflows/release.yml\"",
        "the signer the verification requires",
    );
    let create = line_of(&publish, "gh release create", "the creation of the release");
    let assets = &publish[create];
    assert!(
        assets.contains("dist/nuc-*") && assets.contains("dist/SHA256SUMS"),
        "the release does not publish every binary and SHA256SUMS: {assets}"
    );
    assert!(
        download < sums && sums < attest && attest < subjects,
        "SHA256SUMS and the attestation do not follow the download of every binary"
    );
    assert!(
        attest < each && each < verify && verify < signer && signer < create,
        "the attestation of every binary is not verified before the release is created"
    );

    let sums_script = read(root, "release/sums.sh");
    assert!(
        sums_script.contains("sha256sum") || sums_script.contains("shasum -a 256"),
        "release/sums.sh writes no SHA-256 checksums"
    );
}

#[test]
fn every_pull_request_runs_cargo_deny_and_cargo_audit() {
    let root = support::sources::root();
    let running = Version::parse(env!("CARGO_PKG_VERSION")).expect("the version of the crate");
    let config = config::read(&read(root, "nuc.toml"), running).expect("nuc.toml is read");
    let deps = config
        .checks
        .iter()
        .find(|check| check.args.iter().any(|arg| arg == "scripts/check-deps.sh"))
        .expect("nuc.toml declares no check that runs scripts/check-deps.sh");
    assert_eq!(
        deps.program, "bash",
        "the dependency audit runs elsewhere than bash"
    );

    let script = read(root, "scripts/check-deps.sh");
    for command in ["if ! cargo deny check; then", "if ! cargo audit; then"] {
        let at = script
            .find(command)
            .unwrap_or_else(|| panic!("scripts/check-deps.sh does not fail on '{command}'"));
        assert!(
            script[at..]
                .lines()
                .take(3)
                .any(|line| line.trim() == "exit 1"),
            "scripts/check-deps.sh does not exit 1 where '{command}' fails"
        );
    }

    let checks = read(root, ".github/workflows/checks.yml");
    let workflow = checks_declared::read(checks.as_bytes());
    assert!(
        workflow.keys.iter().any(|key| key.any("pull_request")),
        "checks.yml does not run on a pull request"
    );
    let all = workflow.jobs.iter().flat_map(|job| &job.steps).any(|step| {
        step.gate().is_some_and(|only| only.is_empty())
            && step.run().is_some_and(|run| run.contains(" --ci "))
    });
    assert!(
        all,
        "no step of checks.yml runs 'nuc gate --ci' over every declared check"
    );
    assert!(
        checks.contains("cargo install --locked cargo-deny@") && checks.contains(" cargo-audit@"),
        "checks.yml installs no pinned cargo-deny and cargo-audit"
    );
}

#[test]
fn every_ignored_advisory_names_its_reason() {
    let root = support::sources::root();
    let deny = read(root, "deny.toml");
    // The list `ignore` of `[advisories]`, read by its lines: each entry an inline table on a line
    // of its own, `{ id = "...", reason = "..." }`, where a bare id would name no reason.
    let section = deny
        .split("\n[")
        .find(|part| part.starts_with("advisories]"))
        .expect("deny.toml has no section [advisories]");
    let list = section
        .split_once("\nignore = [")
        .map(|(_, rest)| rest)
        .expect("deny.toml has no list ignore in [advisories]");
    let list = &list[..list.find(']').expect("the list ignore of deny.toml ends")];
    for entry in list.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let entry = entry.trim_end_matches(',');
        let named = |key: &str| {
            entry
                .split_once(&format!("{key} = \""))
                .is_some_and(|(_, rest)| !rest.starts_with('"'))
        };
        assert!(
            entry.starts_with('{') && named("id") && named("reason"),
            "deny.toml ignores an advisory without its id and a reason: {entry}"
        );
    }
    for path in ["audit.toml", ".cargo/audit.toml"] {
        assert!(
            !root.join(path).exists(),
            "{path} configures cargo audit, whose ignores this test does not read for a reason"
        );
    }
}
