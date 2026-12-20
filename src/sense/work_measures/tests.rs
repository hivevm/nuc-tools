use std::collections::BTreeMap;

use super::*;
use crate::sense::change::Log;

const V0_13_1: Version = Version(0, 13, 1);

/// A Measures line, the rounds the bash of v0.13.1 reads from it, and those of v0.13.2, as their
/// own lines gave them under `LC_ALL=C`, each line in a message after a heading and before a second
/// Measures line, which the first hides.
const CASES: &[(&str, &str, &str)] = &[
    (
        "- Measures: tokens 1200 | checks 24 s | review rounds 2",
        "2 rounds of review",
        "2 rounds of review",
    ),
    (
        "- Measures: tokens - | checks - | review rounds -",
        "rounds of review unknown",
        "rounds of review unknown",
    ),
    (
        "- Measures: checks 31 s | review rounds 3",
        "3 rounds of review",
        "3 rounds of review",
    ),
    (
        "- Measures: checks 36 s | review rounds 2 (ticket 01), 4 (tickets 02 to 06)",
        "rounds of review unknown",
        "rounds of review unknown",
    ),
    (
        "- Measures: checks 36 s | review rounds 6 | repeats 2",
        "6 rounds of review",
        "6 rounds of review, 2 of them repeats",
    ),
    (
        "- Measures: checks 36 s | review rounds 4 | repeats 0",
        "4 rounds of review",
        "4 rounds of review, 0 of them repeats",
    ),
    (
        "- Measures: checks 36 s | review rounds - | repeats 3",
        "rounds of review unknown",
        "rounds of review unknown",
    ),
    (
        "- Measures: checks 36 s | review rounds 6 | repeats 2 of them",
        "6 rounds of review",
        "6 rounds of review, repeats unknown",
    ),
    (
        "- Measures: checks 36 s | review rounds 6 | repeats 2 (ticket 03)",
        "6 rounds of review",
        "6 rounds of review, repeats unknown",
    ),
    (
        "- Measures: checks 36 s | review rounds 6 | repeats 1 | repeats 2",
        "6 rounds of review",
        "6 rounds of review, repeats unknown",
    ),
    (
        "- Measures: checks 36 s | review rounds 2 | repeats 5",
        "2 rounds of review",
        "2 rounds of review, repeats unknown",
    ),
    (
        "- Measures: checks 36 s | review rounds 2 | repeats 2",
        "2 rounds of review",
        "2 rounds of review, repeats unknown",
    ),
    (
        "- Measures: checks 36 s | review rounds 6 | no repeats 0",
        "6 rounds of review",
        "6 rounds of review",
    ),
    (
        "- Measures: review rounds 1",
        "1 round of review",
        "1 round of review",
    ),
    (
        "- Measures: review rounds 01",
        "01 round of review",
        "01 round of review",
    ),
    (
        "- Measures: review rounds 010",
        "010 rounds of review",
        "010 rounds of review",
    ),
    (
        "- Measures: review rounds 08",
        "rounds of review unknown",
        "rounds of review unknown",
    ),
    (
        "- Measures: review rounds 0",
        "rounds of review unknown",
        "rounds of review unknown",
    ),
    (
        "- Measures: review rounds 1 | review rounds 2",
        "rounds of review unknown",
        "2 rounds of review",
    ),
    (
        "- Measures: review rounds 3\r",
        "3 rounds of review",
        "rounds of review unknown",
    ),
    (
        "- Measures: review rounds 3 \t |x",
        "3 rounds of review",
        "3 rounds of review",
    ),
    (
        "- Measures:   review rounds 3  |  repeats 1  ",
        "3 rounds of review",
        "3 rounds of review, 1 of them repeats",
    ),
    (
        "- Measures: review rounds 99999999999999999999",
        "99999999999999999999 rounds of review",
        "99999999999999999999 rounds of review",
    ),
    (
        "- Measures: review rounds 9223372036854775808",
        "rounds of review unknown",
        "rounds of review unknown",
    ),
    (
        "- Measures: review rounds 3 | repeats 08",
        "3 rounds of review",
        "3 rounds of review, repeats unknown",
    ),
    (
        "- Measures: review rounds 3 | repeats 01",
        "3 rounds of review",
        "3 rounds of review, 01 of them repeats",
    ),
    (
        "- Measures: review rounds 3 | repeats",
        "3 rounds of review",
        "3 rounds of review, repeats unknown",
    ),
    (
        "- Measures: review rounds 3 | repeatsX 1",
        "3 rounds of review",
        "3 rounds of review, repeats unknown",
    ),
    (
        "- Measures: review rounds 3 | repeats  1",
        "3 rounds of review",
        "3 rounds of review, repeats unknown",
    ),
    (
        "- Measures: review  rounds 3",
        "rounds of review unknown",
        "rounds of review unknown",
    ),
    (
        "- Measures: review rounds 3|",
        "3 rounds of review",
        "3 rounds of review",
    ),
    (
        "- Measures: xreview rounds 3",
        "3 rounds of review",
        "rounds of review unknown",
    ),
    (
        "- Measures: review rounds 3 x | review rounds 4",
        "4 rounds of review",
        "4 rounds of review",
    ),
    (
        "- Measures: review rounds 3 | repeats 1\r",
        "3 rounds of review",
        "3 rounds of review, repeats unknown",
    ),
    (
        "- Measures: review rounds 1 | repeats 0",
        "1 round of review",
        "1 round of review, 0 of them repeats",
    ),
    (
        "- Measures: review rounds 2\t",
        "2 rounds of review",
        "2 rounds of review",
    ),
    (
        "- Measures: review rounds 12x | review rounds 5",
        "5 rounds of review",
        "5 rounds of review",
    ),
    (
        "- Measures: review rounds 5 review rounds 6",
        "6 rounds of review",
        "rounds of review unknown",
    ),
    (
        "- Measures:|review rounds 4|",
        "4 rounds of review",
        "4 rounds of review",
    ),
    (
        "- Measures: review rounds 4 | repeats 3 | review rounds 2",
        "rounds of review unknown",
        "2 rounds of review, repeats unknown",
    ),
    (
        "- Measures: review rounds 4\x0b| repeats 1\x0c",
        "4 rounds of review",
        "rounds of review unknown",
    ),
    (
        "-  Measures: review rounds 4",
        "7 rounds of review",
        "7 rounds of review",
    ),
    (
        "- Measures: checks 1 s | review rounds 2 | repeats 1 | review rounds 3",
        "rounds of review unknown",
        "3 rounds of review, 1 of them repeats",
    ),
    (
        "- Measures: review rounds 18446744073709551617 | repeats 0",
        "18446744073709551617 round of review",
        "18446744073709551617 round of review, 0 of them repeats",
    ),
    (
        "- Measures: review rounds 0x5",
        "rounds of review unknown",
        "rounds of review unknown",
    ),
    (
        "- Measures: review rounds 3 | repeats 1 | repeats",
        "3 rounds of review",
        "3 rounds of review, repeats unknown",
    ),
];

/// The rounds, and from v0.13.2 the repeats, read as the bash of each release reads them: a figure
/// bash's arithmetic does not read, a line of several figures, a field with more than its figure,
/// and a repeats field twice or as many as the rounds.
/// Verifies: API-sensors-ported-while-git-only
#[test]
fn the_rounds_and_repeats_read_as_the_bash_of_each_release_reads_them() {
    for (line, v1, v2) in CASES {
        let message = format!("## Proof\n\n{line}\n- Measures: review rounds 7\n");
        let found = measures_line(message.as_bytes());
        for (release, want) in [(V0_13_1, v1), (REPEATS, v2)] {
            assert_eq!(
                String::from_utf8(reviews(found.as_deref(), release)).unwrap(),
                *want,
                "v{release}: {line:?}"
            );
        }
    }
}

/// The Measures line is the first line that starts with it, each NUL byte dropped; a message
/// without one, or no hand-off commit, leaves the rounds unknown.
/// Verifies: API-sensors-ported-while-git-only
#[test]
fn the_measures_line_is_the_first_one_and_none_leaves_the_rounds_unknown() {
    assert_eq!(
        measures_line(b"x\n - Measures: review rounds 1\n- Measures: review\0 rounds 2\n\n"),
        Some(b"- Measures: review rounds 2".to_vec())
    );
    assert_eq!(measures_line(b"no line\n"), None);
    for release in [V0_13_1, REPEATS] {
        assert_eq!(reviews(None, release), b"rounds of review unknown");
    }
}

/// A repository that answers what a test gives it, and fails the test on any other question.
#[derive(Default)]
struct Fake {
    commits: Vec<&'static str>,
    merges: BTreeMap<&'static str, Vec<&'static str>>,
    logs: BTreeMap<(String, &'static str), String>,
    first: BTreeMap<String, &'static str>,
    bases: BTreeMap<(String, String), &'static str>,
    branches: BTreeMap<String, Vec<&'static str>>,
}

impl Log for Fake {
    fn log(&mut self, commit: &str, format: &str) -> Result<Vec<u8>, Refusal> {
        let key = (commit.to_owned(), leak(format));
        Ok(self
            .logs
            .get(&key)
            .unwrap_or_else(|| panic!("{key:?}"))
            .as_bytes()
            .to_vec())
    }
}

impl Merges for Fake {
    fn merge_base(&mut self, one: &str, other: &str) -> Result<Option<String>, Refusal> {
        let key = (one.to_owned(), other.to_owned());
        Ok(self.bases.get(&key).map(|base| (*base).to_owned()))
    }

    fn no_merges(&mut self, range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        Ok(self
            .branches
            .get(range)
            .unwrap_or_else(|| panic!("{range}"))
            .iter()
            .map(|c| c.as_bytes().to_vec())
            .collect())
    }
}

impl History for Fake {
    fn is_commit(&mut self, rev: &str) -> Result<bool, Refusal> {
        Ok(self.commits.contains(&rev))
    }

    fn merges(&mut self, main: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        Ok(self
            .merges
            .get(main)
            .map(|lines| lines.iter().map(|l| l.as_bytes().to_vec()).collect())
            .unwrap_or_default())
    }

    fn first_authored(&mut self, range: &str) -> Result<Vec<u8>, Refusal> {
        Ok(self
            .first
            .get(range)
            .unwrap_or_else(|| panic!("{range}"))
            .as_bytes()
            .to_vec())
    }
}

/// The formats the sensor asks, as the static strings the fake keys them by.
fn leak(format: &str) -> &'static str {
    [
        "%ct",
        "%B",
        "%(trailers:key=Reviewed-base,valueonly,separator=%x0A)",
        "%(trailers:key=Reviewed-tree,valueonly)",
    ]
    .into_iter()
    .find(|known| *known == format)
    .unwrap_or_else(|| panic!("the format {format}"))
}

impl Fake {
    /// A merge `m<n>` on `main` of the subject, committed at `merged`, whose branch's first commit
    /// by git's order was authored at `first`, none for a branch of no commit of its own; the
    /// branch's one commit `c<n>` is a hand-off commit with the message where one is given.
    fn merge(
        &mut self,
        main: &'static str,
        n: usize,
        subject: &str,
        merged: &str,
        first: &'static str,
        hand_off: Option<&str>,
    ) {
        let merge = format!("m{n}");
        let line: &'static str = Box::leak(format!("{merge} {subject}").into_boxed_str());
        self.merges.entry(main).or_default().push(line);
        self.logs
            .insert((merge.clone(), "%ct"), format!("{merged}\n"));
        let range = format!("{merge}^1..{merge}^2");
        self.first.insert(range.clone(), first);
        let commit: &'static str = Box::leak(format!("c{n}").into_boxed_str());
        self.bases
            .insert((format!("{merge}^2"), format!("{merge}^1")), "b");
        self.branches.insert(range, vec![commit]);
        let (tree, message) = match hand_off {
            Some(message) => ("abc1234\n", format!("docs: hand-off\n\n{message}\n")),
            None => ("", "fix\n".to_owned()),
        };
        self.logs.insert(
            (
                commit.to_owned(),
                "%(trailers:key=Reviewed-base,valueonly,separator=%x0A)",
            ),
            String::new(),
        );
        self.logs.insert(
            (commit.to_owned(), "%(trailers:key=Reviewed-tree,valueonly)"),
            tree.to_owned(),
        );
        self.logs.insert((commit.to_owned(), "%B"), message);
    }
}

/// The report reads main's merges, the newest first, ten at most, origin/main where it is a commit,
/// names each as `merge_name` does, and counts the hours as bash's arithmetic does: a branch of no
/// commit of its own took none, and a first commit authored after the merge gives hours below
/// zero, cut toward zero.
/// Verifies: API-sensors-ported-while-git-only
#[test]
fn the_report_reads_the_ten_newest_merges_of_main_and_their_hours() {
    let mut fake = Fake {
        commits: vec!["origin/main"],
        ..Fake::default()
    };
    fake.merge(
        "main",
        99,
        "Merge pull request #99 from o/main-only",
        "0",
        "0",
        None,
    );
    for n in (1..=11).rev() {
        let merged = 1_000_000 + 3600 * n;
        fake.merge(
            "origin/main",
            n,
            &format!("Merge pull request #{n} from owner/fix/m{n}"),
            Box::leak(merged.to_string().into_boxed_str()),
            Box::leak((merged - 7199).to_string().into_boxed_str()),
            (n % 2 == 0).then_some("- Measures: checks 1 s | review rounds 2 | repeats 1"),
        );
    }
    let got = String::from_utf8(report(&mut fake, REPEATS).unwrap()).unwrap();
    let mut want = "Work measures sensor: 11 merges on main, the newest 10 read.\n".to_owned();
    for n in (2..=11).rev() {
        let reviews = if n % 2 == 0 {
            "2 rounds of review, 1 of them repeats"
        } else {
            "rounds of review unknown"
        };
        want.push_str(&format!(
            "  - #{n} fix/m{n}: 1 h from its first commit to its merge, {reviews}\n"
        ));
    }
    assert_eq!(got, want);

    let mut fake = Fake::default();
    fake.merge("main", 1, "Merge branch 'x'", "7200", "", None);
    fake.merge("main", 2, "-n", "3600", "18001", None);
    let got = String::from_utf8(report(&mut fake, V0_13_1).unwrap()).unwrap();
    assert_eq!(
        got,
        "Work measures sensor: 2 merges on main, the newest 2 read.\n  - Merge branch 'x': 0 h \
         from its first commit to its merge, rounds of review unknown\n  - : -4 h from its first \
         commit to its merge, rounds of review unknown\n"
    );

    let mut fake = Fake::default();
    fake.merge("main", 1, "one", "7200", "1", None);
    let got = String::from_utf8(report(&mut fake, V0_13_1).unwrap()).unwrap();
    assert!(
        got.starts_with("Work measures sensor: 1 merge on main, the newest 1 read.\n  - one: 1 h"),
        "{got}"
    );

    let mut fake = Fake {
        commits: vec!["origin/main"],
        ..Fake::default()
    };
    fake.merge("main", 1, "one", "7200", "1", None);
    assert_eq!(
        report(&mut fake, V0_13_1).unwrap(),
        b"Work measures sensor: no merge on main \xe2\x80\x94 nothing to report.\n"
    );
}

/// A time git writes otherwise than digits, or none for the merge, is not decided.
/// Verifies: API-sensors-ported-while-git-only
#[test]
fn a_time_of_no_digits_is_not_decided() {
    for (merged, first) in [("7200", "1x"), ("7200", "-1"), ("", "1")] {
        let mut fake = Fake::default();
        fake.merge("main", 1, "one", merged, first, None);
        let refusal = report(&mut fake, V0_13_1).unwrap_err();
        assert_eq!(
            (refusal.sensor, refusal.reason),
            (SENSOR.name, "git"),
            "{merged:?} {first:?}"
        );
    }
}

/// The tokens field of v0.13.3 stands once, as `tokens <fresh> + <cache reads> cached` between its
/// bars, and nothing else leaves a figure.
/// Verifies: API-sensors-ported-while-git-only
#[test]
fn the_tokens_are_the_one_field_of_the_form() {
    for (line, want) in [
        (
            "- Measures: checks 1 s | tokens 12 + 034 cached | review rounds 1",
            Some("tokens 12 + 034 cached"),
        ),
        (
            "- Measures:\ttokens 1 + 2 cached\t",
            Some("tokens 1 + 2 cached"),
        ),
        ("- Measures: tokens -", None),
        ("- Measures: tokens 12", None),
        ("- Measures: tokens 1 + 2", None),
        ("- Measures: tokens 1 + 2 cached (a)", None),
        ("- Measures: tokens + 2 cached", None),
        ("- Measures: tokens 1 + 2 + 3 cached", None),
        ("- Measures: tokens  1 + 2 cached", None),
        (
            "- Measures: tokens 1 + 2 cached | tokens 1 + 2 cached",
            None,
        ),
        ("- Measures: tokens - | tokens 1 + 2 cached", None),
        ("- Measures: checks 1 s", None),
        ("", None),
    ] {
        let found = tokens(line.as_bytes()).map(|t| String::from_utf8(t).unwrap());
        assert_eq!(found.as_deref(), want, "{line}");
    }
}

/// From v0.13.3 on, the headline counts the merges read whose tokens are unknown, and leaves the
/// count out where each has them.
/// Verifies: API-sensors-ported-while-git-only
#[test]
fn the_headline_counts_the_merges_without_tokens() {
    let of = |lines: &[&'static str]| {
        let mut fake = Fake::default();
        for (n, line) in lines.iter().enumerate() {
            fake.merge("main", n + 1, "one", "7200", "1", Some(line));
        }
        let got = String::from_utf8(report(&mut fake, TOKENS).unwrap()).unwrap();
        got.lines().next().unwrap().to_owned()
    };
    let (with, without) = ("- Measures: tokens 1 + 2 cached", "- Measures: tokens -");
    assert_eq!(
        of(&[with]),
        "Work measures sensor: 1 merge on main, the newest 1 read."
    );
    assert_eq!(
        of(&[with, without]),
        "Work measures sensor: 2 merges on main, the newest 2 read; 1 of them carries no tokens."
    );
    assert_eq!(
        of(&[without, without]),
        "Work measures sensor: 2 merges on main, the newest 2 read; 2 of them carry no tokens."
    );
}
