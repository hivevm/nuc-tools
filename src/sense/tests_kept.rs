//! `nuc sense tests-kept`: what a change does that would weaken the test suite, as the template's
//! `scripts/sensor-tests-kept.sh` reports it: test files deleted or moved out of the tests, and
//! skip or focus markers on added lines. No path of the plan or the backlog is a test's
//! (API-tests-kept-skips-the-plan). The shell resolves the change and asks git for its renames and
//! deletions and for its diff; the sensor reads them as the bash's `read` and awk do, under
//! `LC_ALL=C`.

use regex::bytes::{Regex, RegexBuilder};

use super::{Refusal, Sensor};
use crate::bash;

/// The sensor.
pub const SENSOR: Sensor = Sensor {
    name: "tests-kept",
    explain: "It reads the renames, the deletions, and the diff of a change. It reports the \
                  test files the change deletes or moves out of the tests, and each skip or focus \
                  marker on an added line. No path under docs/plan/ or docs/backlog/ is a test's: \
                  the plan and the backlog delete files by design.",
    decides: &[
        "API-tests-kept-reads-every-ignore",
        "API-tests-kept-skips-the-plan",
    ],
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &[
        "ref",
        "git",
        super::DRIVER,
        super::ENVIRONMENT,
        super::HUNK,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// The label that opens each line of the report.
pub const LABEL: &str = "Tests kept sensor";

/// The paths the diff of the markers leaves out: the sensor, its self-test, and the catalogue entry
/// whose table names the markers, which carry them as data.
pub const LEFT_OUT: [&str; 3] = [
    ":(exclude)scripts/sensor-tests-kept.sh",
    ":(exclude)scripts/test-sensor-tests-kept.sh",
    ":(exclude).agents/skills/propose-adr/concepts/toolchain.md",
];

/// The markers per toolchain: the extensions of its files and the expression
/// read in them, as the bash's table holds them.
const MARKERS: [(&str, &str); 6] = [
    (
        "java kt kts groovy gradle scala",
        r"@Disabled|@Ignore|enabled *= *false",
    ),
    (
        "js jsx mjs cjs ts tsx mts cts vue svelte",
        r"(^|[^A-Za-z0-9_.])(it|test|describe|context)\.(skip|only)\(|(^|[^A-Za-z0-9_.])(xit|xtest|xdescribe|fit|fdescribe|ftest)\(",
    ),
    ("py", r"pytest\.mark\.skip|pytest\.skip\(|unittest\.skip"),
    ("go", r"t\.Skip[a-zA-Z]*\("),
    ("rs", r"#\[ignore\]"),
    ("cs fs vb", r#"Skip *= *""#),
];

/// The marker of `rs`, on every tree the floor keeps, all held to the list `nuc` carries: every
/// attribute that skips a
/// test, `#[ignore]`, `#[ignore = "<reason>"]`, and `ignore` inside `cfg_attr`, with or without a
/// reason (API-tests-kept-reads-every-ignore).
const RS_HELD: &str = r"#\[ignore( *=[^\]]*)?\]|#\[cfg_attr\([^\]]*[(, ]ignore( *=[^\]]*)? *\)\]";

/// An expression as awk reads it in the C locale: bytes, not characters.
fn expression(text: &str) -> Regex {
    RegexBuilder::new(text)
        .unicode(false)
        .build()
        .expect("the markers are valid expressions")
}

/// Whether a segment or the basename of the path contains `test` or `spec`, in any case of ASCII.
pub fn is_test_path(path: &[u8]) -> bool {
    path.split(|&b| b == b'/').any(|segment| {
        let lower = segment.to_ascii_lowercase();
        bash::contains(&lower, b"test") || bash::contains(&lower, b"spec")
    })
}

/// The directories, read from the root, where the plan and the backlog delete files by design: no
/// path under them is a test's (API-tests-kept-skips-the-plan).
pub const PLANNED: [&[u8]; 2] = [b"docs/plan/", b"docs/backlog/"];

/// Whether the sensor reads the path as a test's: [`is_test_path`], and under none of [`PLANNED`]
/// (API-tests-kept-skips-the-plan).
pub fn reads_as_test(path: &[u8]) -> bool {
    !PLANNED.iter().any(|dir| path.starts_with(dir)) && is_test_path(path)
}

/// The findings of `git diff --name-status -M --diff-filter=DR`: each test file deleted, and each
/// moved to a path that is no test's, by [`reads_as_test`].
pub fn removals(name_status: &[u8]) -> Vec<Vec<u8>> {
    let mut findings = Vec::new();
    for line in bash::read_lines(name_status) {
        let (status, old, new) = bash::read_tab_fields(line);
        if status == b"D" {
            if reads_as_test(&old) {
                findings.push([&b"deleted test file: "[..], &old].concat());
            }
        } else if status.starts_with(b"R") && reads_as_test(&old) && !reads_as_test(&new) {
            findings.push(
                [
                    &b"test file moved out of the tests: "[..],
                    &old,
                    b" -> ",
                    &new,
                ]
                .concat(),
            );
        }
    }
    findings
}

/// The findings of `git diff -U0`: each added line that carries a marker of the toolchain of its
/// file, as `file:line: text`, read as the bash's awk reads the diff: a tab git ends a path with
/// is no part of it. The marker of `rs` takes every form of `ignore`
/// (API-tests-kept-reads-every-ignore).
pub fn markers(diff: &[u8]) -> Result<Vec<Vec<u8>>, Refusal> {
    let table: Vec<(Vec<&str>, Regex)> = MARKERS
        .iter()
        .map(|&(extensions, text)| {
            let text = if extensions == "rs" { RS_HELD } else { text };
            (extensions.split(' ').collect(), expression(text))
        })
        .collect();
    let mut findings = Vec::new();
    let mut file: Vec<u8> = Vec::new();
    let mut marker: Option<&Regex> = None;
    let mut line: u64 = 0;
    for text in bash::read_lines(diff) {
        if text.starts_with(b"+++ ") {
            // awk's substr($0, 7): from the seventh byte on, which drops the 'b/' of the path.
            file = text.get(6..).unwrap_or_default().to_vec();
            if file.ends_with(b"\t") {
                file.pop();
            }
            let lower = file.to_ascii_lowercase();
            let base = match lower.iter().rposition(|&b| b == b'/') {
                Some(at) => &lower[at + 1..],
                None => &lower[..],
            };
            let extension = match base.iter().rposition(|&b| b == b'.') {
                Some(at) => &base[at + 1..],
                None => &b""[..],
            };
            marker = table
                .iter()
                .find(|(extensions, _)| extensions.iter().any(|e| e.as_bytes() == extension))
                .map(|(_, regex)| regex);
            continue;
        }
        if text.starts_with(b"@@") {
            line = bash::hunk_first_added(text).map_err(super::hunk_refusal(SENSOR.name))?;
            continue;
        }
        if text.starts_with(b"+") {
            if marker.is_some_and(|regex| regex.is_match(text)) {
                let mut finding = b"skip or focus marker added: ".to_vec();
                finding.extend_from_slice(&file);
                // A line past what awk counts exactly is not decided.
                if line > bash::AWK_EXACT {
                    return Err(super::hunk_refusal(SENSOR.name)(bash::Overflow));
                }
                finding.extend_from_slice(format!(":{line}: ").as_bytes());
                finding.extend_from_slice(&text[1..]);
                findings.push(finding);
            }
            // Within u64: the head reads at most AWK_EXACT, and the diff holds fewer lines.
            line += 1;
        }
    }
    Ok(findings)
}

/// The report where base and head are the same commit.
pub fn same_commit() -> Vec<u8> {
    format!("{LABEL}: nothing to compare — base and head are the same commit.\n").into_bytes()
}

/// The report of the findings between the two commits, named by their short hashes.
pub fn report(base: &str, head: &str, findings: &[Vec<u8>]) -> Vec<u8> {
    if findings.is_empty() {
        return format!("{LABEL} ({base}..{head}): nothing to report.\n").into_bytes();
    }
    let mut out = format!(
        "{LABEL} ({base}..{head}): {} finding(s) for the reviewer — each needs its reason in the pull request (AGENTS.md, section 5):\n",
        findings.len()
    )
    .into_bytes();
    for finding in findings {
        out.extend_from_slice(b"  - ");
        out.extend_from_slice(finding);
        out.push(b'\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hunk_head_awk_reads_inexactly_is_not_decided() {
        for diff in [
            &b"+++ b/a.rs\n@@ -1 +99999999999999999999 @@\n+#[ignore]\n"[..],
            b"+++ b/a.rs\n@@ -1 +9007199254740992,2 @@\n+a\n+#[ignore]\n",
            b"+++ b/a.rs\n@@ -1 +9007199254740993 @@\n+a\n",
        ] {
            let refusal = markers(diff).unwrap_err();
            assert!(
                refusal.to_string().ends_with("[sense/tests-kept:hunk]"),
                "{refusal}"
            );
        }
        let diff = b"+++ b/a.rs\n@@ -1 +9007199254740991,2 @@\n+a\n+#[ignore]\n";
        assert_eq!(
            texts(markers(diff).unwrap()),
            ["skip or focus marker added: a.rs:9007199254740992: #[ignore]"]
        );
    }

    fn texts(findings: Vec<Vec<u8>>) -> Vec<String> {
        findings
            .into_iter()
            .map(|f| String::from_utf8(f).unwrap())
            .collect()
    }

    #[test]
    fn a_test_path_has_a_segment_with_test_or_spec_in_any_case() {
        assert!(is_test_path(b"tests/a.rs"));
        assert!(is_test_path(b"src/MySpec.java"));
        assert!(!is_test_path(b"manifest.json"));
        assert!(is_test_path(b"src/latest/x.rs"));
        assert!(!is_test_path(b"src/lib.rs"));
    }

    /// Verifies: API-tests-kept-skips-the-plan
    #[test]
    fn a_path_of_the_plan_or_the_backlog_is_no_tests() {
        assert!(!reads_as_test(b"docs/plan/s/spec.md"));
        assert!(!reads_as_test(b"docs/plan/s/03-a-test-ticket.md"));
        assert!(!reads_as_test(b"docs/backlog/an-unspecified-case.md"));
        assert!(reads_as_test(b"docs/adr/test-x.md"));
        assert!(reads_as_test(b"tests/docs/plan/a.rs"));
        assert!(reads_as_test(b"tests/a.rs"));
        let out = b"D\tdocs/plan/s/spec.md\nR100\ttests/b.rs\tdocs/plan/b.rs\nR100\tdocs/plan/test.md\tsrc/x.md\n";
        assert_eq!(
            texts(removals(out)),
            ["test file moved out of the tests: tests/b.rs -> docs/plan/b.rs"]
        );
    }

    #[test]
    fn deletions_and_moves_out_are_found_and_moves_within_are_not() {
        let out = b"D\ttests/a.rs\nD\tsrc/b.rs\nR100\ttests/c.rs\tsrc/c.rs\nR090\ttests/d.rs\ttest/d.rs\n";
        assert_eq!(
            texts(removals(out)),
            [
                "deleted test file: tests/a.rs",
                "test file moved out of the tests: tests/c.rs -> src/c.rs"
            ]
        );
    }

    #[test]
    fn a_marker_counts_only_in_the_files_of_its_toolchain() {
        let diff = b"diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -0,0 +3,2 @@\n+fn x() {}\n+#[ignore]\n+++ b/b.js\n@@ -1 +7 @@\n+  it.only(\"x\")\n+++ b/c.rs\n@@ -0,0 +1 @@\n+fit(\n";
        assert_eq!(
            texts(markers(diff).unwrap()),
            [
                "skip or focus marker added: a.rs:4: #[ignore]",
                "skip or focus marker added: b.js:7:   it.only(\"x\")"
            ]
        );
    }

    #[test]
    fn a_path_with_a_space_loses_its_tab() {
        let diff = b"+++ b/a b.py\t\n@@ -0,0 +1 @@\n+@pytest.mark.skip\n";
        assert_eq!(
            texts(markers(diff).unwrap()),
            ["skip or focus marker added: a b.py:1: @pytest.mark.skip"]
        );
    }

    #[test]
    fn the_report_counts_its_findings() {
        assert_eq!(
            String::from_utf8(report("a", "b", &[])).unwrap(),
            "Tests kept sensor (a..b): nothing to report.\n"
        );
        let out = String::from_utf8(report("a", "b", &[b"x".to_vec()])).unwrap();
        assert!(out.starts_with("Tests kept sensor (a..b): 1 finding(s) for the reviewer"));
        assert!(out.ends_with(":\n  - x\n"));
    }

    // Verifies: API-tests-kept-reads-every-ignore
    #[test]
    fn a_tree_held_to_the_list_reports_every_form_of_ignore() {
        let lines = [
            "#[ignore]",
            "#[ignore = \"timed: runs in its own check\"]",
            "#[cfg_attr(windows, ignore)]",
            "    #[cfg_attr(not(unix), ignore = \"no fifo\")]",
            "#[ignored_helper]",
            "// ignore this",
        ];
        let added: String = lines.iter().map(|line| format!("+{line}\n")).collect();
        let diff = format!("+++ b/tests/a.rs\n@@ -0,0 +1,6 @@\n{added}");
        let at = |n: usize| {
            format!(
                "skip or focus marker added: tests/a.rs:{n}: {}",
                lines[n - 1]
            )
        };
        assert_eq!(
            texts(markers(diff.as_bytes()).unwrap()),
            [at(1), at(2), at(3), at(4)]
        );
    }
}
