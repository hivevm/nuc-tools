//! The rules whose bash check changed between the template's releases.
//! Verifies: API-releases-decided-new-hooks-off
//!
//! `tests/parity/releases.tsv` names, for each rule, the releases of the corpus at which its bash
//! check changed, which the parity harness holds to the template's trees. A rule whose check
//! changed reads the release the tree carries, and `rules::RELEASES` knows each release it changed
//! at, unless its row gives the reason it checks some or every release alike. The releases a reason
//! covers stand in a field of their own before it, "-" for every release of the row. A rule reads
//! the release only for a change from v0.11.0 on, the earliest release `nuc` decides, and no row
//! names an earlier one.
//!
//! A row `sense/<name>` is a sensor's, held the same way to the releases its report changes at.
//! Verifies: API-sensors-ported-while-git-only

use nuc::config::Version;
use nuc::rules::{self, Input};
use nuc::sense;

const TABLE: &str = include_str!("parity/releases.tsv");

/// A row of the table: the rule ID, the releases its check changed at, and what its reason
/// covers.
struct Row<'a> {
    rule: &'a str,
    changed: Vec<&'a str>,
    covered: Covered<'a>,
}

/// What a reason covers: the releases its field names, every release of the row for "-", or
/// nothing, with what is wrong with the row.
enum Covered<'a> {
    Releases(Vec<&'a str>),
    All,
    Malformed(String),
}

/// Whether the text reads as a release: a `v`, then a version that parses, nothing around it.
fn is_release(text: &str) -> bool {
    text.strip_prefix('v').and_then(Version::parse).is_some()
}

/// Whether the word reads as a release, well formed or not: a `v` of either case and a digit.
fn looks_like_release(word: &str) -> bool {
    let mut chars = word.chars();
    matches!(chars.next(), Some('v' | 'V')) && chars.next().is_some_and(|c| c.is_ascii_digit())
}

/// Whether a reason opens with releases rather than prose, the form the field of covered releases
/// replaced. A reason whose first word reads as a release is prose only when that word is one
/// release and nothing more, and the word after it is a word, as in `v0.8.0 moved …`; a colon or a
/// comma after it, a second release, letters stuck to it, or nothing after it is a list.
fn opens_with_releases(reason: &str) -> bool {
    let mut words = reason.split_whitespace();
    let Some(first) = words.next() else {
        return false;
    };
    if !looks_like_release(first) {
        return false;
    }
    let prose = is_release(first)
        && words
            .next()
            .is_some_and(|next| next.starts_with(char::is_alphabetic) && !looks_like_release(next));
    !prose
}

/// What the field of covered releases and the reason of a row cover. A release in the field that
/// does not parse, a space included, is refused, and so is an empty reason or one that opens with
/// a list of releases: nothing falls back to covering every release.
fn covered<'a>(field: &'a str, reason: &str) -> Covered<'a> {
    if reason.trim().is_empty() {
        return Covered::Malformed("its reason is empty".into());
    }
    if opens_with_releases(reason) {
        return Covered::Malformed(
            "its reason opens with a list of releases, which belong in the field before it".into(),
        );
    }
    if field == "-" {
        return Covered::All;
    }
    let releases: Vec<&str> = field.split(',').collect();
    match releases.iter().find(|release| !is_release(release)) {
        Some(bad) => Covered::Malformed(format!(
            "its covered releases '{field}' name '{bad}', which is no release"
        )),
        None => Covered::Releases(releases),
    }
}

fn rows(table: &str) -> Vec<Row<'_>> {
    table
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            assert!(
                fields.len() >= 4,
                "'{line}' has {} fields, not four or six",
                fields.len()
            );
            let changed = match fields[3] {
                // A check the template dropped before the earliest pinned release changed at none.
                "-" | "gone" => Vec::new(),
                list => list.split(',').collect(),
            };
            Row {
                rule: fields[0],
                covered: match fields[4..] {
                    [] => Covered::Releases(Vec::new()),
                    [field, reason] => covered(field, reason),
                    _ => Covered::Malformed(format!(
                        "{} fields, where a reason needs the releases it covers in the field \
                         before it",
                        fields.len()
                    )),
                },
                changed,
            }
        })
        .collect()
}

/// What the table says against the rules: a rule without a row or with two, a row of no rule, a
/// release that is none or before the earliest the rules know, a malformed reason, a reason for a
/// release the row does not list, a rule whose check changed at a release no reason covers that
/// does not read the release, and a rule that reads it though no such change asks it to.
fn disagreements(table: &str, all: &[rules::Rule], known: &[Version]) -> Vec<String> {
    let rows: Vec<Row> = rows(table)
        .into_iter()
        .filter(|row| !row.rule.starts_with("sense/"))
        .collect();
    let mut found = Vec::new();
    for rule in all {
        let n = rows.iter().filter(|row| row.rule == rule.id).count();
        // A rule of nuc's own ports no bash check, and has no row.
        let (due, named) = if rules::OWN.contains(&rule.id) {
            (0, "none")
        } else {
            (1, "one")
        };
        if n != due {
            found.push(format!("{}: {n} rows, not {named}", rule.id));
        }
    }
    for row in &rows {
        let Some(rule) = all.iter().find(|rule| rule.id == row.rule) else {
            found.push(format!("{}: a row of no rule of nuc", row.rule));
            continue;
        };
        let covered: &[&str] = match &row.covered {
            Covered::Releases(releases) => releases,
            Covered::All => &row.changed,
            Covered::Malformed(what) => {
                found.push(format!("{}: {what}", row.rule));
                &[]
            }
        };
        for release in covered.iter().filter(|r| !row.changed.contains(r)) {
            found.push(format!(
                "{}: its reason covers {release}, which the row does not list",
                row.rule
            ));
        }
        let uncovered: Vec<&str> = row
            .changed
            .iter()
            .copied()
            .filter(|r| !covered.contains(r))
            .collect();
        for release in &row.changed {
            match release.strip_prefix('v').and_then(Version::parse) {
                None => found.push(format!("{}: '{release}' is no release", row.rule)),
                Some(version) if known.first().is_some_and(|&earliest| version < earliest) => {
                    found.push(format!(
                        "{}: it names {release}, before the earliest release the rules know",
                        row.rule
                    ));
                }
                Some(version) if uncovered.contains(release) && !known.contains(&version) => {
                    found.push(format!(
                        "{}: its check changed at {release}, which rules::RELEASES does not know",
                        row.rule
                    ));
                }
                Some(_) => {}
            }
        }
        let reads = rule.reads.contains(&Input::Release);
        if !uncovered.is_empty() && !reads {
            found.push(format!(
                "{}: its check changed at {}, and it reads no release",
                row.rule,
                uncovered.join(", ")
            ));
        }
        if uncovered.is_empty() && reads {
            found.push(format!(
                "{}: it reads the release, and its check changed at no release a reason leaves \
                 uncovered",
                row.rule
            ));
        }
    }
    found
}

#[test]
fn every_rule_whose_check_changed_reads_the_release() {
    let found = disagreements(TABLE, rules::ALL, rules::RELEASES);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The rules know no release before v0.11.0, so a rule that reads the release reads it for a
/// change from v0.11.0 on (API-releases-decided-new-hooks-off §5, §6).
#[test]
fn the_rules_know_the_releases_from_v0_11_0_on_alone() {
    assert_eq!(rules::RELEASES.first(), Some(&Version(0, 11, 0)));
    assert!(rules::RELEASES.windows(2).all(|pair| pair[0] < pair[1]));
}

/// What the table says against the sensors: a sensor without a row or with two, a row of no
/// sensor, a release a reason covers that the row does not list, and a release its report changes
/// at that is not one the sensor reports by, or the other way round, or at or before the earliest
/// release `nuc` decides.
fn sensor_disagreements(table: &str, sensors: &[sense::Sensor]) -> Vec<String> {
    let rows: Vec<Row> = rows(table)
        .into_iter()
        .filter(|row| row.rule.starts_with("sense/"))
        .collect();
    let mut found = Vec::new();
    for sensor in sensors {
        let id = format!("sense/{}", sensor.name);
        let n = rows.iter().filter(|row| row.rule == id).count();
        if n != 1 {
            found.push(format!("{id}: {n} rows, not one"));
        }
    }
    for row in &rows {
        let name = &row.rule["sense/".len()..];
        let Some(sensor) = sensors.iter().find(|sensor| sensor.name == name) else {
            found.push(format!("{}: a row of no sensor of nuc", row.rule));
            continue;
        };
        let covered: &[&str] = match &row.covered {
            Covered::Releases(releases) => releases,
            Covered::All => &row.changed,
            Covered::Malformed(what) => {
                found.push(format!("{}: {what}", row.rule));
                &[]
            }
        };
        for release in covered.iter().filter(|r| !row.changed.contains(r)) {
            found.push(format!(
                "{}: its reason covers {release}, which the row does not list",
                row.rule
            ));
        }
        let reported: Vec<Version> = row
            .changed
            .iter()
            .filter(|r| !covered.contains(r))
            .filter_map(|r| r.strip_prefix('v').and_then(Version::parse))
            .collect();
        for release in &reported {
            if !sensor.changes.contains(release) {
                found.push(format!(
                    "{}: its report changed at v{release}, which the sensor does not report by",
                    row.rule
                ));
            }
        }
        for release in sensor.changes {
            // A change at or before the earliest release `nuc` decides shows on no tree it decides,
            // and the sensor knows no behaviour before it (API-releases-decided-new-hooks-off §5).
            if *release <= rules::RELEASES[0] {
                found.push(format!(
                    "{}: the sensor reports by v{release}, at or before v{}, the earliest release \
                     nuc decides",
                    row.rule,
                    rules::RELEASES[0]
                ));
            } else if !reported.contains(release) {
                found.push(format!(
                    "{}: the sensor reports by v{release}, at which the row says its report did \
                     not change",
                    row.rule
                ));
            }
        }
    }
    found
}

#[test]
fn every_sensor_reports_by_the_releases_its_report_changed_at() {
    let found = sensor_disagreements(TABLE, sense::ALL);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn a_sensor_row_at_odds_with_the_sensor_is_named() {
    let table = "sense/plain-rules\ts\t-\tv0.12.0\nsense/nothing\ts\t-\t-\n";
    let found = sensor_disagreements(table, sense::ALL).join("\n");
    assert!(
        found.contains("v0.12.0, which the sensor does not report by"),
        "{found}"
    );
    assert!(found.contains("reports by v0.11.1"), "{found}");
    assert!(
        found.contains("sense/nothing: a row of no sensor"),
        "{found}"
    );
    // A sensor that reports by a release at or before v0.11.0 knows a behaviour nuc never decides.
    let early = [sense::Sensor {
        name: "early",
        since: sense::EARLIEST,
        changes: &[Version(0, 10, 0), Version(0, 11, 0)],
        reasons: &[],
    }];
    let found = sensor_disagreements("sense/early\ts\t-\t-\n", &early);
    assert_eq!(
        found,
        [
            "sense/early: the sensor reports by v0.10.0, at or before v0.11.0, the earliest \
             release nuc decides",
            "sense/early: the sensor reports by v0.11.0, at or before v0.11.0, the earliest \
             release nuc decides",
        ]
    );
}

/// Two rules for the tables of the tests: `docs/x` reads no release, `docs/y` reads it; and the
/// one release they know.
fn two_rules() -> ([rules::Rule; 2], [Version; 1]) {
    let ignores_release = rules::Rule {
        id: "docs/x",
        reasons: &[],
        explain: "",
        reads: &[Input::Readme],
        check: |_| rules::Outcome::default(),
    };
    let reads_release = rules::Rule {
        id: "docs/y",
        reads: &[Input::Release],
        ..ignores_release
    };
    ([ignores_release, reads_release], [Version(0, 6, 0)])
}

#[test]
fn a_rule_whose_check_changed_and_that_reads_no_release_fails_and_is_named() {
    let (all, known) = two_rules();
    let table = "# x\ndocs/x\ts.sh\tf\tv0.6.0\ndocs/y\ts.sh\tg\tv0.6.0\n";
    assert_eq!(
        disagreements(table, &all, &known),
        ["docs/x: its check changed at v0.6.0, and it reads no release"]
    );
    let exempt = "docs/x\ts.sh\tf\tv0.6.0\t-\tbecause\ndocs/y\ts.sh\tg\tv0.6.1\n";
    assert_eq!(
        disagreements(exempt, &all, &known),
        ["docs/y: its check changed at v0.6.1, which rules::RELEASES does not know"]
    );
    let partly = "docs/x\ts.sh\tf\tv0.6.0,v0.6.1\tv0.6.1\tbecause\n\
                  docs/y\ts.sh\tg\tv0.6.0,v0.6.1\tv0.6.1\tbecause\n";
    assert_eq!(
        disagreements(partly, &all, &known),
        ["docs/x: its check changed at v0.6.0, and it reads no release"]
    );
    assert_eq!(
        disagreements(
            "docs/x\ts.sh\tf\t-\tv0.6.1\tbecause\ndocs/y\ts.sh\tg\tv0.6.0\n",
            &all,
            &known
        ),
        ["docs/x: its reason covers v0.6.1, which the row does not list"]
    );
    let listed =
        "docs/x\ts.sh\tf\tv0.6.0,v0.6.1\tv0.6.1,v0.6.0\tbecause\ndocs/y\ts.sh\tg\tv0.6.0\n";
    assert_eq!(disagreements(listed, &all, &known), Vec::<String>::new());
    let prose = "docs/x\ts.sh\tf\tv0.6.0,v0.6.1\t-\tv0.6.1 moved a pattern: so every release is alike\n\
                 docs/y\ts.sh\tg\tv0.6.0\n";
    assert_eq!(disagreements(prose, &all, &known), Vec::<String>::new());
    assert_eq!(
        disagreements(
            "docs/y\ts.sh\tg\tv0.6.0\ndocs/z\ts.sh\th\t-\n",
            &all,
            &known
        ),
        ["docs/x: 0 rows, not one", "docs/z: a row of no rule of nuc"]
    );
}

#[test]
fn a_rule_that_reads_the_release_for_no_change_and_a_release_before_the_earliest_are_named() {
    let (all, known) = two_rules();
    assert_eq!(
        disagreements("docs/x\ts.sh\tf\t-\ndocs/y\ts.sh\tg\t-\n", &all, &known),
        [
            "docs/y: it reads the release, and its check changed at no release a reason leaves uncovered"
        ]
    );
    assert_eq!(
        disagreements(
            "docs/x\ts.sh\tf\t-\ndocs/y\ts.sh\tg\tv0.6.0\tv0.6.0\tbecause\n",
            &all,
            &known
        ),
        [
            "docs/y: it reads the release, and its check changed at no release a reason leaves uncovered"
        ]
    );
    assert_eq!(
        disagreements(
            "docs/x\ts.sh\tf\tv0.5.9\t-\tbecause\ndocs/y\ts.sh\tg\tv0.5.9,v0.6.0\n",
            &all,
            &known
        ),
        [
            "docs/x: it names v0.5.9, before the earliest release the rules know",
            "docs/y: it names v0.5.9, before the earliest release the rules know",
        ]
    );
}

#[test]
fn a_malformed_row_covers_nothing_and_is_named() {
    let (all, known) = two_rules();
    // Each of these fell back to covering every release in the grammar of a reason's opening.
    let uncovered = [
        "docs/x: its check changed at v0.6.1, which rules::RELEASES does not know".to_owned(),
        "docs/x: its check changed at v0.6.0, v0.6.1, and it reads no release".to_owned(),
    ];
    for (field, bad) in [
        ("v0.6", "v0.6"),
        ("V0.6.1", "V0.6.1"),
        ("v0.6.1x", "v0.6.1x"),
        ("v0.6.1,", ""),
        ("v0.6.1, v0.6.0", " v0.6.0"),
        ("0.6.1", "0.6.1"),
        ("", ""),
    ] {
        let table =
            format!("docs/x\ts.sh\tf\tv0.6.0,v0.6.1\t{field}\tbecause\ndocs/y\ts.sh\tg\tv0.6.0\n");
        let mut expected = vec![format!(
            "docs/x: its covered releases '{field}' name '{bad}', which is no release"
        )];
        expected.extend(uncovered.iter().cloned());
        assert_eq!(disagreements(&table, &all, &known), expected, "{field}");
    }
    for (reason, what) in [
        ("", "its reason is empty"),
        (" ", "its reason is empty"),
        (
            "v0.6.1: because",
            "its reason opens with a list of releases, which belong in the field before it",
        ),
        (
            "v0.6.1 , V0.6.0: because",
            "its reason opens with a list of releases, which belong in the field before it",
        ),
        (
            "v0.6.1 v0.6.0: because",
            "its reason opens with a list of releases, which belong in the field before it",
        ),
        (
            "v0.6.1x: because",
            "its reason opens with a list of releases, which belong in the field before it",
        ),
        (
            "v0.6.1",
            "its reason opens with a list of releases, which belong in the field before it",
        ),
        (
            "v0.6,v0.6.1: because",
            "its reason opens with a list of releases, which belong in the field before it",
        ),
    ] {
        let table =
            format!("docs/x\ts.sh\tf\tv0.6.0,v0.6.1\t-\t{reason}\ndocs/y\ts.sh\tg\tv0.6.0\n");
        let mut expected = vec![format!("docs/x: {what}")];
        expected.extend(uncovered.iter().cloned());
        assert_eq!(disagreements(&table, &all, &known), expected, "{reason}");
    }
    let five = "docs/x\ts.sh\tf\tv0.6.0,v0.6.1\tv0.6.1: because\ndocs/y\ts.sh\tg\tv0.6.0\n";
    let mut expected = vec![
        "docs/x: 5 fields, where a reason needs the releases it covers in the field before it"
            .to_owned(),
    ];
    expected.extend(uncovered.iter().cloned());
    assert_eq!(disagreements(five, &all, &known), expected);
    let seven = "docs/x\ts.sh\tf\tv0.6.0,v0.6.1\t-\tbecause\textra\ndocs/y\ts.sh\tg\tv0.6.0\n";
    let mut expected = vec![
        "docs/x: 7 fields, where a reason needs the releases it covers in the field before it"
            .to_owned(),
    ];
    expected.extend(uncovered.iter().cloned());
    assert_eq!(disagreements(seven, &all, &known), expected);
}

/// A rule of `nuc`'s own, `rules::OWN`, has no row: one with a row is named, as a rule of the
/// template's without a row is.
#[test]
fn a_rule_of_nuc_s_own_has_no_row() {
    let known = [Version(0, 6, 0)];
    let all = [rules::checks_declared::RULE];
    assert_eq!(disagreements("", &all, &known), Vec::<String>::new());
    assert_eq!(
        disagreements("checks/declared\ts.sh\tf\t-\n", &all, &known),
        ["checks/declared: 1 rows, not none"]
    );
}
