//! The rules whose bash check changed between the template's releases.
//! Verifies: API-floor-at-v0-16-0
//!
//! `tests/releases.tsv` names, for each rule, the releases at which its bash check changed, as the
//! parity harness held them to the template's trees until it went. A rule whose check
//! changed reads the release the tree carries, and `rules::RELEASES` knows each release it changed
//! at, unless its row gives the reason it checks some or every release alike. The releases a reason
//! covers stand in a field of their own before it, "-" for every release of the row. A rule reads
//! the release only for a change from v0.15.0 on, the earliest release `nuc` decides, and no row
//! names an earlier one.
//!
//! A row `sense/<name>` is a sensor's, held the same way to the releases its report changes at.
//! Verifies: API-sensors-ported-pass-take-ups
//!
//! The unit tests of a rule and a sensor set only a release their code reads: one at which the
//! row says the check changed and no reason covers it, the template release just before it, which
//! `release >= X` tells apart, and then v0.15.0, which checks as the last runner before the first
//! change (API-floor-at-v0-16-0 §2). A rule that picks the list `nuc` carries by the release
//! reads the release for no change, and may set v0.15.0.
//! Verifies: API-check-lists-hold-all-gates
//!
//! A module without a row, the hooks' among them, sets none;
//! `src/sense.rs` and `src/placement.rs` set those the sensors' refusal and the placement of a
//! tree read.

mod support;

use nuc::config::Version;
use nuc::rules::{self, Input};
use nuc::sense;

const TABLE: &str = include_str!("releases.tsv");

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
/// does not read the release, a rule that reads it though no such change asks it to, and a rule
/// that reports from a later release than the earliest the rules know whose row does not list that
/// release first, the one its bash check came at, or from an earlier one.
fn disagreements(table: &str, all: &[rules::Rule], known: &[Version]) -> Vec<String> {
    disagreements_reading(table, all, known, &[])
}

/// What [`disagreements`] finds, a rule of `lists` exempt from reading the release for a change:
/// it reads the release to pick the list `nuc` carries for the tree, whatever its bash did there
/// (API-check-lists-hold-all-gates §1, §3).
fn disagreements_reading(
    table: &str,
    all: &[rules::Rule],
    known: &[Version],
    lists: &[&str],
) -> Vec<String> {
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
        if let Some(&earliest) = known.first() {
            let since = format!("v{}", rule.since);
            if rule.since < earliest {
                found.push(format!(
                    "{}: it reports from {since}, before the earliest release the rules know",
                    row.rule
                ));
            } else if rule.since > earliest && row.changed.first() != Some(&since.as_str()) {
                found.push(format!(
                    "{}: it reports from {since}, which the row does not list first",
                    row.rule
                ));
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
        if uncovered.is_empty() && reads && !lists.contains(&row.rule) {
            found.push(format!(
                "{}: it reads the release, and its check changed at no release a reason leaves \
                 uncovered",
                row.rule
            ));
        }
    }
    found
}

/// The rules whose module, its unit tests left out, picks the list `nuc` carries by the release,
/// `list_for(`.
fn list_readers() -> Vec<&'static str> {
    rules::ALL
        .iter()
        .filter(|rule| {
            let path = format!("src/rules/{}.rs", rule.id.replace(['/', '-'], "_"));
            std::fs::read_to_string(support::sources::root().join(path)).is_ok_and(|text| {
                let code = code_of(&text);
                code.split("#[cfg(test)]")
                    .next()
                    .is_some_and(|code| code.contains("list_for("))
            })
        })
        .map(|rule| rule.id)
        .collect()
}

#[test]
fn every_rule_whose_check_changed_reads_the_release() {
    let found = disagreements_reading(TABLE, rules::ALL, rules::RELEASES, &list_readers());
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A rule that no script of `nuc gate`'s table names reports from v0.15.0. A later first release
/// would decide nothing: the gate reads it for none of its scripts, and the check has no guard on
/// it, so it would state what no test holds.
#[test]
fn a_rule_the_gate_names_for_no_script_reports_from_the_earliest_release() {
    let named: Vec<&str> = nuc::gate::PORTED
        .iter()
        .flat_map(|(_, port)| match port {
            nuc::gate::Port::Rules(ids) => ids.to_vec(),
            nuc::gate::Port::Sensor { .. } | nuc::gate::Port::Fixups => Vec::new(),
        })
        .collect();
    let later: Vec<String> = rules::ALL
        .iter()
        .filter(|rule| !named.contains(&rule.id) && rule.since != rules::EARLIEST)
        .map(|rule| format!("{} reports from v{}", rule.id, rule.since))
        .collect();
    assert_eq!(later, Vec::<String>::new());
}

/// The rules know no release before v0.16.0, so a rule that reads the release reads it for a
/// change from v0.16.0 on (API-floor-at-v0-16-0 §1, §2).
#[test]
fn the_rules_know_the_releases_from_v0_16_0_on_alone() {
    assert_eq!(rules::RELEASES.first(), Some(&Version(0, 16, 0)));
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
        // A sensor of nuc's own has no bash, and so no row
        // (API-sensors-ported-pass-take-ups).
        if sense::OWN.contains(&sensor.name) {
            if n != 0 {
                found.push(format!("{id}: {n} rows of a sensor of nuc's own, not none"));
            }
        } else if n != 1 {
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
            // and the sensor knows no behaviour before it (API-floor-at-v0-16-0 §1).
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

// Verifies: API-sensors-ported-pass-take-ups
#[test]
fn a_sensor_of_nucs_own_has_no_row() {
    assert!(sense::OWN.contains(&"citations"));
    for name in sense::OWN {
        assert!(sense::find(name).is_some(), "{name}");
        let id = format!("sense/{name}");
        assert!(rows(TABLE).iter().all(|row| row.rule != id), "{id}");
    }
    let own = [sense::Sensor {
        name: "citations",
        explain: "",
        decides: &[],
        since: rules::EARLIEST,
        changes: &[],
        reasons: &[],
    }];
    let found = sensor_disagreements("sense/citations\ts\t-\t-\n", &own).join("\n");
    assert!(found.contains("rows of a sensor of nuc's own"), "{found}");
}

#[test]
fn a_sensor_row_at_odds_with_the_sensor_is_named() {
    let later = [sense::Sensor {
        name: "later",
        explain: "",
        decides: &[],
        since: rules::EARLIEST,
        changes: &[Version(0, 15, 0)],
        reasons: &[],
    }];
    let table = "sense/later\ts\t-\tv0.16.0\nsense/nothing\ts\t-\t-\n";
    let found = sensor_disagreements(table, &later).join("\n");
    assert!(
        found.contains("v0.16.0, which the sensor does not report by"),
        "{found}"
    );
    assert!(found.contains("reports by v0.15.0"), "{found}");
    assert!(
        found.contains("sense/nothing: a row of no sensor"),
        "{found}"
    );
    // A sensor that reports by a release at or before v0.16.0 knows a behaviour nuc never decides.
    let early = [sense::Sensor {
        name: "early",
        explain: "",
        decides: &[],
        since: rules::EARLIEST,
        changes: &[Version(0, 14, 1), Version(0, 14, 2)],
        reasons: &[],
    }];
    let found = sensor_disagreements("sense/early\ts\t-\t-\n", &early);
    assert_eq!(
        found,
        [
            "sense/early: the sensor reports by v0.14.1, at or before v0.16.0, the earliest \
             release nuc decides",
            "sense/early: the sensor reports by v0.14.2, at or before v0.16.0, the earliest \
             release nuc decides",
        ]
    );
}

/// Two rules for the tables of the tests: `docs/x` reads no release, `docs/y` reads it, both
/// reporting from the one release they know; and that release.
fn two_rules() -> ([rules::Rule; 2], [Version; 1]) {
    let ignores_release = rules::Rule {
        id: "docs/x",
        reasons: &[],
        explain: "",
        decides: &[],
        reads: &[Input::Readme],
        since: Version(0, 6, 0),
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

/// A rule that reports from a later release than the earliest the rules know is held to its row,
/// which lists that release first, the one its bash check came at; one that reports from an
/// earlier release is named.
#[test]
fn a_rule_that_reports_from_a_release_its_row_does_not_list_first_is_named() {
    let ([x, y], known) = two_rules();
    let known = [known[0], Version(0, 6, 1), Version(0, 6, 2)];
    let later = |since| rules::Rule { since, ..y };
    let table = "docs/x\ts.sh\tf\t-\ndocs/y\ts.sh\tg\tv0.6.1,v0.6.2\n";
    let all = [x, later(Version(0, 6, 1))];
    assert_eq!(disagreements(table, &all, &known), Vec::<String>::new());
    let [x, _] = all;
    let all = [x, later(Version(0, 6, 2))];
    assert_eq!(
        disagreements(table, &all, &known),
        ["docs/y: it reports from v0.6.2, which the row does not list first"]
    );
    let [x, _] = all;
    let all = [x, later(Version(0, 5, 9))];
    assert_eq!(
        disagreements(table, &all, &known),
        ["docs/y: it reports from v0.5.9, before the earliest release the rules know"]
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
fn a_rule_that_picks_the_list_by_the_release_reads_it_for_no_change() {
    let (all, known) = two_rules();
    let table = "docs/x\ts.sh\tf\t-\ndocs/y\ts.sh\tg\t-\n";
    let found = disagreements(table, &all, &known);
    assert!(!found.is_empty(), "{found:?}");
    let readers: Vec<&str> = all
        .iter()
        .filter(|rule| rule.reads.contains(&Input::Release))
        .map(|rule| rule.id)
        .collect();
    assert_eq!(
        disagreements_reading(table, &all, &known, &readers),
        Vec::<String>::new()
    );
}

#[test]
fn a_rule_of_nuc_s_own_has_no_row() {
    let known = [rules::EARLIEST];
    let all = [rules::checks_declared::RULE];
    assert_eq!(disagreements("", &all, &known), Vec::<String>::new());
    assert_eq!(
        disagreements("checks/declared\ts.sh\tf\t-\n", &all, &known),
        ["checks/declared: 1 rows, not none"]
    );
}

// The releases the unit tests of a rule, a sensor, and the hooks set: each one their code reads.

/// A pattern over the code, whose `\s`, `\b`, and `\d` are ASCII's: the crate builds `regex`
/// without its Unicode classes.
fn re(pattern: &str) -> regex::Regex {
    let ascii = pattern
        .replace(r"\s", "[ \t\r\n]")
        .replace(r"\b", "(?-u:\\b)")
        .replace(r"\d", "[0-9]");
    regex::Regex::new(&ascii).expect("the pattern compiles")
}

/// The code of a Rust source with each comment and the text of each string and character literal
/// blanked to spaces, its lines kept, so that a scan finds neither and a line keeps its number.
fn code_of(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut code = String::with_capacity(source.len());
    let blank = |code: &mut String, c: char| code.push(if c == '\n' { '\n' } else { ' ' });
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                blank(&mut code, chars[i]);
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            while i < chars.len() {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    code.push_str("  ");
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    code.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    blank(&mut code, chars[i]);
                    i += 1;
                }
            }
        } else if c == 'r'
            && matches!(next, Some('"' | '#'))
            && (i == 0
                || !ident(chars[i - 1])
                || (chars[i - 1] == 'b' && (i < 2 || !ident(chars[i - 2]))))
        {
            let hashes = chars[i + 1..].iter().take_while(|&&c| c == '#').count();
            if chars.get(i + 1 + hashes) != Some(&'"') {
                code.push(c);
                i += 1;
                continue;
            }
            code.push('r');
            code.extend(std::iter::repeat_n('#', hashes));
            code.push('"');
            i += 2 + hashes;
            while i < chars.len() {
                if chars[i] == '"'
                    && chars[i + 1..]
                        .iter()
                        .take(hashes)
                        .filter(|&&c| c == '#')
                        .count()
                        == hashes
                {
                    code.push('"');
                    code.extend(std::iter::repeat_n('#', hashes));
                    i += 1 + hashes;
                    break;
                }
                blank(&mut code, chars[i]);
                i += 1;
            }
        } else if c == '"' || (c == '\'' && (next == Some('\\') || chars.get(i + 2) == Some(&'\'')))
        {
            // A string or a character literal; a quote followed by anything else opens a lifetime.
            i = blank_quoted(&chars, i, &mut code);
        } else {
            code.push(c);
            i += 1;
        }
    }
    code
}

/// Blanks the text of the literal whose quote stands at `open`, escapes included, and returns
/// where the code goes on after its closing quote.
fn blank_quoted(chars: &[char], open: usize, code: &mut String) -> usize {
    let quote = chars[open];
    code.push(quote);
    let mut i = open + 1;
    while i < chars.len() && chars[i] != quote {
        let width = if chars[i] == '\\' { 2 } else { 1 };
        for c in chars.iter().skip(i).take(width) {
            code.push(if *c == '\n' { '\n' } else { ' ' });
        }
        i += width;
    }
    if i < chars.len() {
        code.push(quote);
    }
    i + 1
}

/// Where the expression from `start` ends: at a char of `stops` outside brackets, at a bracket
/// that closes one opened before `start`, or at the end of the code.
fn expression_end(code: &str, start: usize, stops: &[char]) -> usize {
    let mut depth = 0usize;
    for (at, c) in code[start..].char_indices() {
        if depth == 0 && stops.contains(&c) {
            return start + at;
        }
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => return start + at,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
    }
    code.len()
}

/// The spans of the arguments of the list whose `(` stands at `open`, split at its top-level
/// commas, an empty last one left out.
fn arguments(code: &str, open: usize) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut start = open + 1;
    loop {
        let end = expression_end(code, start, &[',']);
        if !code[start..end].trim().is_empty() {
            found.push((start, end));
        }
        if code[end..].starts_with(',') {
            start = end + 1;
        } else {
            return found;
        }
    }
}

/// The spans of the parameters of the list whose `(` stands at `open`: its arguments, where a
/// comma inside `<…>` splits nothing, as in `HashMap<K, V>`; a `>` of `->` closes nothing.
fn parameters(code: &str, open: usize) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut depth = 0usize;
    let mut start = open + 1;
    let bytes = code.as_bytes();
    for (at, c) in code[open + 1..].char_indices() {
        let at = open + 1 + at;
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            '>' if at > 0 && bytes[at - 1] == b'-' => {}
            ')' | ']' | '}' | '>' if depth > 0 => depth -= 1,
            ')' => {
                if !code[start..at].trim().is_empty() {
                    found.push((start, at));
                }
                return found;
            }
            ',' if depth == 0 => {
                found.push((start, at));
                start = at + 1;
            }
            _ => {}
        }
    }
    found
}

/// Whether a parameter, `pattern: type` or a bare pattern, takes a tree's release: it is named
/// `release`, or its type is a `Version` or a `Carried`, bare or in an `Option`, or a `Placed`.
fn takes_a_release(parameter: &str) -> bool {
    let (pattern, kind) = match parameter.find(':') {
        Some(at) => (&parameter[..at], &parameter[at + 1..]),
        None => (parameter, ""),
    };
    let pattern = pattern.trim().trim_start_matches("mut ").trim();
    let paths = re(r"[a-z_][a-z0-9_]*::");
    let kind: String = paths
        .replace_all(kind, "")
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '&')
        .collect();
    pattern == "release"
        || [
            "Version",
            "Option<Version>",
            "Carried",
            "Option<Carried>",
            "Placed",
        ]
        .contains(&kind.as_str())
}

/// Whether a parameter is the receiver of a method: `self`, `&self`, `&'a mut self`, `mut self`,
/// or `self: <type>`.
fn is_receiver(parameter: &str) -> bool {
    let words: Vec<&str> = parameter
        .split(|c: char| c.is_whitespace() || c == '&' || c == ':')
        .filter(|word| !word.is_empty() && !word.starts_with('\'') && *word != "mut")
        .collect();
    words.first() == Some(&"self")
}

/// The functions and closures of a module, and apart from them its methods, by name, with the
/// positions of the parameters that take a tree's release, a method's receiver not counted; those
/// of each name together.
#[derive(Default)]
struct Takers {
    functions: Vec<(String, Vec<usize>)>,
    methods: Vec<(String, Vec<usize>)>,
}

impl Takers {
    fn add(&mut self, name: &str, parameters: &[&str]) {
        let (list, parameters) = match parameters.first() {
            Some(first) if is_receiver(first) => (&mut self.methods, &parameters[1..]),
            _ => (&mut self.functions, parameters),
        };
        let positions: Vec<usize> = (0..parameters.len())
            .filter(|&n| takes_a_release(parameters[n]))
            .collect();
        match list.iter_mut().find(|(known, _)| known == name) {
            Some((_, known)) => known.extend(positions),
            None => list.push((name.to_owned(), positions)),
        }
    }

    fn read(&mut self, code: &str) {
        let function = re(r"\bfn\s+([a-z_][a-z0-9_]*)\s*");
        for caps in function.captures_iter(code) {
            let mut at = caps.get(0).expect("a match").end();
            if code[at..].starts_with('<') {
                let mut depth = 0;
                for (n, c) in code[at..].char_indices() {
                    match c {
                        '<' => depth += 1,
                        '>' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        at += n + 1;
                        break;
                    }
                }
            }
            let Some(open) = code[at..].find('(').map(|n| at + n) else {
                continue;
            };
            let found: Vec<&str> = parameters(code, open)
                .into_iter()
                .map(|(start, end)| &code[start..end])
                .collect();
            self.add(&caps[1], &found);
        }
        let closure =
            re(r"\blet\s+(?:mut\s+)?([a-z_][a-z0-9_]*)\s*(?::[^=;]*)?=\s*(?:move\s+)?\|([^|]*)\|");
        for caps in closure.captures_iter(code) {
            let found: Vec<&str> = caps[2]
                .split(',')
                .filter(|p| !p.trim().is_empty())
                .collect();
            self.add(&caps[1], &found);
        }
    }
}

/// The module a source file of the crate is, by its path under `src/`: `rules/docs_adr_refs` for
/// `src/rules/docs_adr_refs.rs`, `rules` for `src/rules/mod.rs`, `sense/binding_adrs` for
/// `src/sense/binding_adrs/tests.rs`, which holds that module's tests.
fn module_of(path: &str) -> String {
    let under = path.strip_prefix("src/").unwrap_or(path);
    let under = under.strip_suffix(".rs").unwrap_or(under);
    let under = under
        .strip_suffix("/mod")
        .or_else(|| under.strip_suffix("/tests"))
        .unwrap_or(under);
    match under {
        "lib" | "main" => String::new(),
        module => module.to_owned(),
    }
}

/// The module `super` names from `module`.
fn parent_of(module: &str) -> &str {
    module.rsplit_once('/').map_or("", |(parent, _)| parent)
}

/// A name a module declares or brings in: a constant of type `Version` with its value, or a `use`
/// with the path it names, `*` for a glob. `tests` marks what the module's unit tests declare,
/// where `super` names the module itself.
struct Item {
    module: String,
    name: String,
    kind: Kind,
    tests: bool,
}

enum Kind {
    Const(String),
    Use(String),
}

/// The paths a `use` tree names, each with the name it brings in: `a::{b, c::d as e}` gives
/// `a::b` as `b` and `a::c::d` as `e`; `a::{self}` gives `a` as `a`; `a::*` gives `a::*` as `*`.
fn use_paths(prefix: &str, tree: &str) -> Vec<(String, String)> {
    let tree = tree.trim();
    if let Some(open) = tree.find('{') {
        let head = tree[..open].trim().trim_end_matches("::");
        let prefix = [prefix, head]
            .iter()
            .filter(|p| !p.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join("::");
        let inner = &tree[open + 1..tree.rfind('}').unwrap_or(tree.len())];
        let mut found = Vec::new();
        let mut depth = 0;
        let mut start = 0;
        for (at, c) in inner.char_indices() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                ',' if depth == 0 => {
                    found.extend(use_paths(&prefix, &inner[start..at]));
                    start = at + 1;
                }
                _ => {}
            }
        }
        found.extend(use_paths(&prefix, &inner[start..]));
        return found;
    }
    if tree.is_empty() {
        return Vec::new();
    }
    let (path, alias) = match tree.split_once(" as ") {
        Some((path, alias)) => (path.trim(), Some(alias.trim())),
        None => (tree, None),
    };
    let full = if path == "self" {
        prefix.to_owned()
    } else if prefix.is_empty() {
        path.to_owned()
    } else {
        format!("{prefix}::{path}")
    };
    let name = alias.unwrap_or_else(|| full.rsplit("::").next().unwrap_or(&full));
    vec![(name.to_owned(), full)]
}

/// The constants of type `Version` and the `use`s the code of a module holds; `tests_from` is where
/// its unit tests start.
fn items_of(module: &str, code: &str, tests_from: usize) -> Vec<Item> {
    let mut found = Vec::new();
    let declared = re(r"\bconst\s+([A-Z][A-Z0-9_]*)\s*:\s*([^=;]+)=\s*([^;]+);");
    for caps in declared.captures_iter(code) {
        let kind: String = caps[2].chars().filter(|c| !c.is_whitespace()).collect();
        if kind.rsplit("::").next() == Some("Version") {
            found.push(Item {
                module: module.to_owned(),
                name: caps[1].to_owned(),
                kind: Kind::Const(caps[3].trim().to_owned()),
                tests: caps.get(0).expect("a match").start() >= tests_from,
            });
        }
    }
    let used = re(r"\buse\s+([^;]+);");
    for caps in used.captures_iter(code) {
        let tests = caps.get(0).expect("a match").start() >= tests_from;
        for (name, path) in use_paths("", &caps[1]) {
            found.push(Item {
                module: module.to_owned(),
                name,
                kind: Kind::Use(path),
                tests,
            });
        }
    }
    found
}

/// The module a path of modules names from `module`, as code there, or its tests, write it:
/// `crate::a::b` is `a/b`, `super` the module's parent, or the module itself for its tests, `self`
/// the module, and a first segment a `use` brings in is the module it names; any other path is
/// read from the crate's root. `None` for a path outside the crate.
fn module_named(path: &str, module: &str, tests: bool, items: &[Item]) -> Option<String> {
    let mut segments = path.split("::").filter(|s| !s.is_empty());
    let mut at = match segments.next()? {
        "crate" => String::new(),
        "super" if tests => module.to_owned(),
        "super" => parent_of(module).to_owned(),
        "self" => module.to_owned(),
        "std" | "core" | "alloc" => return None,
        first => {
            let used = items.iter().find_map(|item| match &item.kind {
                Kind::Use(full)
                    if item.module == module && item.name == first && (tests || !item.tests) =>
                {
                    Some(full.clone())
                }
                _ => None,
            });
            match used {
                Some(full) if !full.ends_with("::*") && full != first => {
                    let rest: Vec<&str> = segments.collect();
                    let whole = [full.as_str()]
                        .into_iter()
                        .chain(rest)
                        .collect::<Vec<_>>()
                        .join("::");
                    return module_named(&whole, module, false, items);
                }
                _ => first.to_owned(),
            }
        }
    };
    for segment in segments {
        match segment {
            "super" => at = parent_of(&at).to_owned(),
            segment if at.is_empty() => at = segment.to_owned(),
            segment => at = format!("{at}/{segment}"),
        }
    }
    Some(at)
}

/// Adds a release a constant names to `values`, once, or fails where it names none the test reads.
fn add(values: &mut Vec<Version>, name: &str, value: Option<Version>) -> Result<(), String> {
    let Some(value) = value else {
        return Err(format!("{name} names a release the test cannot read"));
    };
    if !values.contains(&value) {
        values.push(value);
    }
    Ok(())
}

/// The release the constant `name` names, written with the module path `path`, bare or not, in
/// `module`, or its tests: a constant the module declares, or one a `use` of the module brings in,
/// by its name or by a glob. `None` where it names no constant of type `Version`.
fn resolve(
    path: &str,
    name: &str,
    module: &str,
    tests: bool,
    items: &[Item],
    depth: usize,
) -> Result<Option<Version>, String> {
    if depth > 8 {
        return Err(format!("{name} names a release the test cannot read"));
    }
    let within = if path.is_empty() {
        module.to_owned()
    } else {
        match module_named(path.trim_end_matches("::"), module, tests, items) {
            Some(within) => within,
            None => return Ok(None),
        }
    };
    let here = |item: &&Item| item.module == within && (tests || !item.tests || !path.is_empty());
    let mut values = Vec::new();
    let literal = re(r"^Version\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)$");
    let indexed = re(r"^(?:[a-z_][a-z0-9_]*::)*(RELEASES|KNOWN)\[(\d+)\]$");
    let named = re(r"^((?:[a-z_][a-z0-9_]*::)*)([A-Z][A-Z0-9_]*)$");
    for item in items.iter().filter(here).filter(|item| item.name == name) {
        match &item.kind {
            Kind::Const(value) => {
                if let Some(caps) = literal.captures(value) {
                    let part = |n: usize| caps[n].parse::<u64>().expect("a number");
                    add(&mut values, name, Some(Version(part(1), part(2), part(3))))?;
                } else if let Some(caps) = indexed.captures(value) {
                    let n = caps[2].parse::<usize>().expect("a number");
                    let list = if &caps[1] == "KNOWN" {
                        nuc::placement::KNOWN
                    } else {
                        rules::RELEASES
                    };
                    add(&mut values, name, list.get(n).copied())?;
                } else if let Some(caps) = named.captures(value) {
                    let (path, name) = (&caps[1], &caps[2]);
                    add(
                        &mut values,
                        name,
                        resolve(path, name, &item.module, item.tests, items, depth + 1)?,
                    )?;
                } else {
                    add(&mut values, name, None)?;
                }
            }
            Kind::Use(full) => {
                let (path, last) = full.rsplit_once("::").unwrap_or(("", full));
                let target = module_named(path, &item.module, item.tests, items);
                if path.is_empty() || (target.as_deref() == Some(within.as_str()) && last == name) {
                    // A `use` of the module's own constant names what the module declares.
                    continue;
                }
                let used = resolve(
                    &format!("{path}::"),
                    last,
                    &item.module,
                    item.tests,
                    items,
                    depth + 1,
                )?;
                if let Some(value) = used {
                    add(&mut values, name, Some(value))?;
                }
            }
        }
    }
    if values.is_empty() && path.is_empty() {
        // A glob brings in the constants of the module it names.
        for item in items.iter().filter(here).filter(|item| item.name == "*") {
            let Kind::Use(full) = &item.kind else {
                continue;
            };
            let glob = full.trim_end_matches("*");
            if glob.trim_end_matches("::") == "super" && item.tests {
                continue;
            }
            if let Some(value) = resolve(glob, name, &item.module, item.tests, items, depth + 1)? {
                add(&mut values, name, Some(value))?;
            }
        }
    }
    match values[..] {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        _ => Err(format!("{name} names no one release the test can read")),
    }
}

/// A source file of a module: its path as the test names it, its text, and whether it holds unit
/// tests alone, as a `tests.rs` beside the module does; otherwise its unit tests are what follows
/// its first `#[cfg(test)]`.
struct Source<'a> {
    path: &'a str,
    text: &'a str,
    tests_alone: bool,
}

/// Where the unit tests of a source start in its code.
fn tests_from(source: &Source, code: &str) -> Option<usize> {
    if source.tests_alone {
        Some(0)
    } else {
        code.find("#[cfg(test)]")
    }
}

/// The items of the crate's sources and of the module's own, read from their code.
fn items_of_sources(sources: &[Source]) -> Vec<Item> {
    let mut items = Vec::new();
    for source in sources {
        let code = code_of(source.text);
        let from = tests_from(source, &code).unwrap_or(code.len());
        items.extend(items_of(&module_of(source.path), &code, from));
    }
    items
}

/// The bare variable an argument is, through `&`, `Some(…)`, and `Carried::Release(…)`, if it is
/// one.
fn variable(argument: &str) -> Option<&str> {
    let mut text = argument.trim();
    loop {
        let before = text;
        text = text.trim_start_matches('&').trim();
        for wrapper in ["Some(", "Carried::Release(", "rules::Carried::Release("] {
            if let Some(inner) = text.strip_prefix(wrapper).and_then(|t| t.strip_suffix(')')) {
                text = inner.trim();
            }
        }
        if text == before {
            break;
        }
    }
    let ident = !text.is_empty()
        && text
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    ident.then_some(text)
}

/// Adds to `spans`, for each that is a bare variable, the value of each `let` of it in the unit
/// tests from `from`, and so on for a variable that value is. Every `let` of the name is read, not
/// only the one in scope, so a variable of one test that holds a version for another purpose is
/// read where another test sets a release through a variable of the same name: a false finding,
/// never a false pass.
fn follow_variables(code: &str, from: usize, spans: &mut Vec<(usize, usize)>) {
    let binding = re(r"\blet\s+(?:mut\s+)?([a-z_][a-z0-9_]*)\s*(?::[^=;]*)?=");
    let mut n = 0;
    while n < spans.len() {
        let (start, end) = spans[n];
        if let Some(name) = variable(&code[start..end]) {
            for caps in binding.captures_iter(&code[from..]) {
                if &caps[1] == name {
                    let at = from + caps.get(0).expect("a match").end();
                    let span = (at, expression_end(code, at, &[';']));
                    if !spans.contains(&span) {
                        spans.push(span);
                    }
                }
            }
        }
        n += 1;
    }
}

/// Each release a module's unit tests set on a tree, with the file and the line, or what keeps the
/// test from reading it. A release is set where it is passed to a parameter of a function, a
/// closure, or a method of the module that takes one, given for a field or a binding named
/// `release`, assigned to one, or iterated as one, alone or in a tuple: a `Version(…)` written
/// there, or a constant of type `Version` named there, or the same in a `let` of a variable that
/// stands there alone. No other version is read, such as the `minimum` of a `nuc.toml`, a version
/// of `nuc`, or a release that reaches a tree through a field of another name, a return value,
/// or a closure's capture.
fn set_releases(
    sources: &[Source],
    items: &[Item],
) -> Vec<(String, usize, Result<Version, String>)> {
    let codes: Vec<String> = sources.iter().map(|s| code_of(s.text)).collect();
    let mut takers = Takers::default();
    for code in &codes {
        takers.read(code);
    }
    let call = re(r"\b([a-z_][a-z0-9_]*)\s*\(");
    let field = re(r"\brelease\s*:");
    let assigned = re(r"\.release\s*=|\blet\s+(?:mut\s+)?release\s*(?::[^=;]*)?=");
    let each = re(r"\bfor\s+(?:release|\([^()]*\brelease\b[^()]*\))\s+in\b");
    let literal = re(r"\bVersion\s*\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)");
    let named = re(r"\b((?:[a-z_][a-z0-9_]*::)*)([A-Z][A-Z0-9_]*)\b");
    let mut found = Vec::new();
    for (source, code) in sources.iter().zip(&codes) {
        let Some(from) = tests_from(source, code) else {
            continue;
        };
        let module = module_of(source.path);
        let mut spans = Vec::new();
        for caps in call.captures_iter(&code[from..]) {
            let whole = caps.get(0).expect("a match");
            let start = from + whole.start();
            let before = code[..start].trim_end();
            if before.ends_with("fn") && !before.ends_with("_fn") {
                continue;
            }
            let list = if before.ends_with('.') {
                &takers.methods
            } else {
                &takers.functions
            };
            let Some((_, positions)) = list.iter().find(|(name, _)| *name == caps[1]) else {
                continue;
            };
            let given = arguments(code, from + whole.end() - 1);
            spans.extend(positions.iter().filter_map(|&n| given.get(n).copied()));
        }
        for at in field.find_iter(&code[from..]) {
            let start = from + at.end();
            if !code[start..].starts_with(':') && !code[..from + at.start()].ends_with("::") {
                spans.push((start, expression_end(code, start, &[',', ';'])));
            }
        }
        for at in assigned.find_iter(&code[from..]) {
            let start = from + at.end();
            if !code[start..].starts_with('=') {
                spans.push((start, expression_end(code, start, &[';'])));
            }
        }
        for at in each.find_iter(&code[from..]) {
            let start = from + at.end();
            spans.push((start, expression_end(code, start, &['{'])));
        }
        follow_variables(code, from, &mut spans);
        let mut seen = Vec::new();
        for (start, end) in spans {
            let line = |at: usize| code[..at].matches('\n').count() + 1;
            for caps in literal.captures_iter(&code[start..end]) {
                let at = start + caps.get(0).expect("a match").start();
                if seen.contains(&at) {
                    continue;
                }
                seen.push(at);
                let part = |n: usize| caps[n].parse::<u64>().expect("a number");
                found.push((
                    source.path.to_owned(),
                    line(at),
                    Ok(Version(part(1), part(2), part(3))),
                ));
            }
            for caps in named.captures_iter(&code[start..end]) {
                let at = start + caps.get(0).expect("a match").start();
                if seen.contains(&at) {
                    continue;
                }
                seen.push(at);
                match resolve(&caps[1], &caps[2], &module, true, items, 0) {
                    Ok(None) => {}
                    Ok(Some(release)) => {
                        found.push((source.path.to_owned(), line(at), Ok(release)))
                    }
                    Err(what) => found.push((source.path.to_owned(), line(at), Err(what))),
                }
            }
        }
    }
    found.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    found
}

/// The template's releases from the earliest `nuc` decides on: `placement::KNOWN`, the crate's
/// one list of the releases it tells apart. `rules::RELEASES` names only those a rule changed at;
/// `the_template_releases_hold_every_release_the_crate_names` holds the list to both, to the
/// table, and to the sensors.
fn template() -> Vec<Version> {
    nuc::placement::KNOWN.to_vec()
}

/// The template release just before `release`, if one of [`template`] is.
fn before(release: Version) -> Option<Version> {
    before_in(&template(), release)
}

/// The release of `releases` just before `release`, if one is.
fn before_in(releases: &[Version], release: Version) -> Option<Version> {
    releases.iter().copied().filter(|&r| r < release).max()
}

/// What a module's unit tests may set: the releases its row allows, none for a module without a
/// row, those of the sensors' common module, or those of the placement.
enum Held {
    Row(String, Vec<Version>),
    NoRow,
    Sensors,
    Placement,
}

/// What the module at `path` is held to, among the template releases `releases`.
/// - A rule's unit tests may set a release at which its row says the check changed and no reason
///   covers it, the template release just before each such release, where `release >= X` tells
///   the two apart, and then v0.15.0, the earliest release `nuc` decides, which checks as the
///   last runner before the first change; a row `sense/<name>` holds the sensor `<name>` alike.
/// - `src/sense.rs`, the sensors' common module, may set each sensor's first release, the one
///   just before it, and a release before v0.15.0, which every sensor refuses.
/// - `src/placement.rs` may set v0.15.0, the earliest release `nuc` decides, a release before it,
///   the newest release of the blob list, and one past it, the bounds its placements read.
/// - A rule of `nuc`'s own, the hooks, which read no release (API-hook-fixups-v0-14-2), and any
///   other module have no row and are held to no release.
fn held(path: &str, table: &str, releases: &[Version]) -> Held {
    match path {
        "src/sense.rs" => return Held::Sensors,
        "src/placement.rs" => return Held::Placement,
        _ => {}
    }
    let stem = |id: &str| id.replace(['/', '-'], "_");
    let module = module_of(path);
    let id = if let Some(name) = module.strip_prefix("rules/") {
        rules::ALL
            .iter()
            .find(|rule| stem(rule.id) == name)
            .map(|rule| rule.id.to_owned())
    } else if let Some(name) = module.strip_prefix("sense/") {
        sense::ALL
            .iter()
            .find(|sensor| stem(sensor.name) == name)
            .map(|sensor| format!("sense/{}", sensor.name))
    } else {
        None
    };
    let rows = rows(table);
    let Some(row) = id.and_then(|id| rows.into_iter().find(|row| row.rule == id)) else {
        return Held::NoRow;
    };
    let covered: &[&str] = match &row.covered {
        Covered::Releases(releases) => releases,
        Covered::All => &row.changed,
        Covered::Malformed(_) => &[],
    };
    let changes: Vec<Version> = row
        .changed
        .iter()
        .filter(|release| !covered.contains(release))
        .filter_map(|release| release.strip_prefix('v').and_then(Version::parse))
        .collect();
    let mut allowed = changes.clone();
    allowed.extend(
        changes
            .iter()
            .filter_map(|&change| before_in(releases, change)),
    );
    if !changes.is_empty() {
        allowed.push(rules::EARLIEST);
    }
    allowed.sort();
    allowed.dedup();
    Held::Row(row.rule.to_owned(), allowed)
}

/// The release a list of releases names them by, `v` before each, joined by commas.
fn listed(releases: &[Version]) -> String {
    releases
        .iter()
        .map(|r| format!("v{r}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Each release the unit tests of the module set that its code does not read, with the file, the
/// line, the release, and the row, or that the module has none, among the template releases
/// `releases`.
fn unread_releases(
    sources: &[Source],
    items: &[Item],
    table: &str,
    releases: &[Version],
) -> Vec<String> {
    let mut held = held(sources[0].path, table, releases);
    // A rule that picks the list `nuc` carries by the release reads the release, whatever its bash
    // did there: its tests may set the earliest release (API-check-lists-hold-all-gates §1).
    let reads_list = sources.iter().any(|source| {
        let code = code_of(source.text);
        !source.tests_alone
            && code
                .split("#[cfg(test)]")
                .next()
                .is_some_and(|code| code.contains("list_for("))
    });
    if let (true, Held::Row(_, allowed)) = (reads_list, &mut held) {
        allowed.push(rules::EARLIEST);
        allowed.sort();
        allowed.dedup();
    }
    // The placement places a tree that names no release at the newest of the blob list.
    let placed_newest = *releases.last().expect("the blob list names a release");
    let mut firsts: Vec<Version> = sense::ALL.iter().map(|sensor| sensor.since).collect();
    firsts.extend(
        sense::ALL
            .iter()
            .filter_map(|sensor| before_in(releases, sensor.since)),
    );
    firsts.sort();
    firsts.dedup();
    let mut found = Vec::new();
    for (file, line, release) in set_releases(sources, items) {
        let release = match release {
            Ok(release) => release,
            Err(what) => {
                found.push(format!("{file}:{line}: {what}"));
                continue;
            }
        };
        match &held {
            Held::Row(row, allowed) if !allowed.contains(&release) => {
                let allows = if allowed.is_empty() {
                    "no release".to_owned()
                } else {
                    listed(allowed)
                };
                found.push(format!(
                    "{file}:{line}: sets v{release}, which the row {row} does not allow; it allows \
                     {allows}"
                ));
            }
            Held::Row(..) => {}
            Held::NoRow => found.push(format!(
                "{file}:{line}: sets v{release}, and the module has no row, so its unit tests set \
                 no release"
            )),
            Held::Placement if release <= rules::EARLIEST || release >= placed_newest => {}
            Held::Placement => found.push(format!(
                "{file}:{line}: sets v{release}, and the module has no row; the placement may set \
                 v{}, a release before it, v{placed_newest}, or one after it",
                rules::EARLIEST
            )),
            Held::Sensors if firsts.contains(&release) || release < rules::EARLIEST => {}
            Held::Sensors => found.push(format!(
                "{file}:{line}: sets v{release}, and the module has no row; the sensors' module \
                 may set {}, the first release of a sensor or the one just before it, or a \
                 release before v{}",
                listed(&firsts),
                rules::EARLIEST
            )),
        }
    }
    found
}

/// A source file as read from the tree: its path, its text, and whether it holds unit tests alone.
type Read = (String, String, bool);

/// The path of a file under the root, its components joined by `/`.
fn relative(path: &std::path::Path) -> String {
    path.strip_prefix(support::sources::root())
        .expect("under the root")
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// The modules whose unit tests the check holds: each of `src/rules/` and `src/sense/`, with the
/// files of its directory, `src/hook.rs`, `src/sense.rs`, and `src/placement.rs`; and every file of
/// the crate.
fn held_modules() -> (Vec<Vec<Read>>, Vec<Read>) {
    let root = support::sources::root();
    let mut crate_files = Vec::new();
    for path in support::sources::rust_files(&root.join("src"), None) {
        let text = std::fs::read_to_string(&path).expect("a source is readable");
        let tests_alone = path.file_stem().is_some_and(|stem| stem == "tests");
        crate_files.push((relative(&path), text, tests_alone));
    }
    let read = |path: &str| {
        crate_files
            .iter()
            .find(|(known, _, _)| known == path)
            .cloned()
            .expect("the crate has the file")
    };
    let mut modules = vec![
        vec![read("src/hook.rs")],
        vec![read("src/sense.rs")],
        vec![read("src/placement.rs")],
    ];
    for dir in ["src/rules", "src/sense"] {
        let mut names: Vec<String> = std::fs::read_dir(root.join(dir))
            .expect("the directory is readable")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .filter(|name| name.ends_with(".rs"))
            .collect();
        names.sort();
        for name in names {
            let module = name.trim_end_matches(".rs");
            let mut sources = vec![read(&format!("{dir}/{name}"))];
            let beside = root.join(dir).join(module);
            if beside.is_dir() {
                for path in support::sources::rust_files(&beside, None) {
                    sources.push(read(&relative(&path)));
                }
            }
            modules.push(sources);
        }
    }
    (modules, crate_files)
}

/// The sources a list of files read from the tree stands for.
fn sources_of(files: &[Read]) -> Vec<Source<'_>> {
    files
        .iter()
        .map(|(path, text, tests_alone)| Source {
            path,
            text,
            tests_alone: *tests_alone,
        })
        .collect()
}

#[test]
fn a_unit_test_sets_only_a_release_its_code_reads() {
    let (modules, crate_files) = held_modules();
    let items = items_of_sources(&sources_of(&crate_files));
    let mut found = Vec::new();
    for files in &modules {
        found.extend(unread_releases(
            &sources_of(files),
            &items,
            TABLE,
            &template(),
        ));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// Every release from the earliest on that the corpus pins a template tree of, the rules change
/// at, the table names, and a sensor reports by is one of [`template`], no release of the template
/// known when the check was written drops from it, and each sensor has a release before its first
/// or reports from the earliest.
#[test]
fn the_template_releases_hold_every_release_the_crate_names() {
    let template = template();
    // Each release of the template known when this check was written, or taken up since: none
    // drops from the list.
    for known in [
        Version(0, 16, 0),
        Version(0, 17, 0),
        Version(0, 18, 0),
        Version(0, 19, 0),
        Version(0, 20, 0),
    ] {
        assert!(
            template.contains(&known),
            "placement::KNOWN names no v{known}"
        );
    }
    let mut named: Vec<Version> = rules::RELEASES.to_vec();
    for sensor in sense::ALL {
        named.push(sensor.since);
        named.extend(sensor.changes);
        assert!(before(sensor.since).is_some() || sensor.since == rules::EARLIEST);
    }
    for row in rows(TABLE) {
        named.extend(
            row.changed
                .iter()
                .filter_map(|r| r.strip_prefix('v').and_then(Version::parse)),
        );
    }
    for release in named {
        assert!(
            template.contains(&release),
            "v{release} is a template release src/gate.blobs does not name"
        );
    }
    assert_eq!(template.first(), Some(&rules::EARLIEST));
    assert_eq!(before(Version(0, 17, 0)), Some(rules::EARLIEST));
    assert_eq!(before(Version(0, 17, 1)), Some(Version(0, 17, 0)));
    assert_eq!(before(rules::EARLIEST), None);
}

/// The template releases the tests of the check of unit tests give it: v0.16.0, the earliest
/// release `nuc` decides, and later ones no rule knows yet.
const SAMPLE_RELEASES: [Version; 9] = [
    Version(0, 16, 0),
    Version(0, 16, 1),
    Version(0, 16, 2),
    Version(0, 16, 3),
    Version(0, 16, 4),
    Version(0, 17, 0),
    Version(0, 17, 1),
    Version(0, 17, 2),
    Version(0, 17, 3),
];

/// A table the tests of the check of unit tests give it, with changes at [`SAMPLE_RELEASES`]: a
/// row of no change, rows of changes no reason covers, and rows a reason covers in part or whole.
const SAMPLE_TABLE: &str = "\
docs/adr-index\ts\tf\t-
docs/check-lists\ts\tf\tv0.16.3,v0.17.1
traceability/criteria\ts\t-\tv0.17.0,v0.17.1,v0.17.3\t-\tthe sample reason
shell/mode\ts\t-\tv0.16.1,v0.17.1,v0.17.2\tv0.16.1,v0.17.2\tthe sample reason
sense/backlog\ts\t-\tv0.16.2,v0.17.1\t-\tthe sample reason
sense/plain-rules\ts\t-\tv0.16.0,v0.16.2,v0.17.0,v0.17.1\tv0.16.2,v0.17.1\tthe sample reason
sense/binding-adrs\ts\t-\tv0.16.2,v0.17.0,v0.17.1\tv0.16.2\tthe sample reason
";

/// What the check says of a module at `path` whose unit tests are `body`, each line of it a line
/// of the module from line 4 on, with the other files of the crate `others` at their paths.
fn unread_among(others: &[(&str, &str)], path: &str, body: &str) -> Vec<String> {
    let text = format!("fn check() {{}}\n#[cfg(test)]\nmod tests {{\n{body}}}\n");
    let source = Source {
        path,
        text: &text,
        tests_alone: false,
    };
    let mut all: Vec<Source> = others
        .iter()
        .map(|&(path, text)| Source {
            path,
            text,
            tests_alone: false,
        })
        .collect();
    all.push(Source {
        path,
        text: &text,
        tests_alone: false,
    });
    unread_releases(
        &[source],
        &items_of_sources(&all),
        SAMPLE_TABLE,
        &SAMPLE_RELEASES,
    )
}

/// What the check says of a module at `path` whose unit tests are `body`.
fn unread(path: &str, body: &str) -> Vec<String> {
    unread_among(&[], path, body)
}

/// Unit tests that set each of the releases, one to a line from line 5 on, through a helper
/// whose parameter is named `release`.
fn setting(releases: &[&str]) -> String {
    let mut body = String::from("    fn inputs(release: Option<Version>) -> Inputs { todo!() }\n");
    for release in releases {
        body.push_str(&format!("    check(&inputs(Some({release})));\n"));
    }
    body
}

#[test]
fn a_rule_whose_row_names_no_release_sets_none_and_the_finding_names_where() {
    assert_eq!(
        unread(
            "src/rules/docs_adr_index.rs",
            &setting(&["Version(0, 16, 1)"])
        ),
        [
            "src/rules/docs_adr_index.rs:5: sets v0.16.1, which the row docs/adr-index does not \
             allow; it allows no release"
        ]
    );
}

/// A rule sets a release its row says the check changed at, the release just before it, which
/// `release >= X` tells apart, and v0.16.0, the earliest; each place a test sets a release is read.
#[test]
fn a_rule_sets_a_release_its_row_changed_at_the_one_before_and_the_earliest() {
    let rules = "pub const HOST_ADAPTERS: Version = Version(0, 17, 1);\n";
    let body = "    const ONE_LINE: Version = Version(0, 16, 3);\n\
                \x20   fn found(setup: bool, at: Version) {}\n\
                \x20   let run = |release| check(release);\n\
                \x20   found(true, Version(0, 17, 1));\n\
                \x20   run(Some(ONE_LINE));\n\
                \x20   tree.release = Some(Version(0, 16, 0));\n\
                \x20   let inputs = Inputs { release: Some(crate::rules::HOST_ADAPTERS), ..x };\n\
                \x20   for release in [Some(Version(0, 16, 2)), None] {}\n\
                \x20   for (n, release) in [(1, Some(Version(0, 17, 0)))] {}\n\
                \x20   fn at(&self, map: HashMap<K, V>, release: Version) {}\n\
                \x20   tree.at(map, Version(0, 16, 3));\n\
                \x20   let before = Some(Version(0, 16, 2));\n\
                \x20   run(before);\n";
    let path = "src/rules/docs_check_lists.rs";
    let text = format!("fn check() {{}}\n#[cfg(test)]\nmod tests {{\n{body}}}\n");
    let all = [
        Source {
            path: "src/rules/mod.rs",
            text: rules,
            tests_alone: false,
        },
        Source {
            path,
            text: &text,
            tests_alone: false,
        },
    ];
    let set: Vec<usize> = set_releases(&all[1..], &items_of_sources(&all))
        .into_iter()
        .map(|(_, line, _)| line)
        .collect();
    assert_eq!(set, [7, 8, 9, 10, 11, 12, 14, 15], "{set:?}");
    assert_eq!(
        unread_among(&[("src/rules/mod.rs", rules)], path, body),
        Vec::<String>::new()
    );
}

#[test]
fn a_release_before_the_one_before_a_change_or_one_a_reason_covers_is_not_set() {
    assert_eq!(
        unread(
            "src/rules/docs_check_lists.rs",
            &setting(&["Version(0, 16, 1)"])
        ),
        [
            "src/rules/docs_check_lists.rs:5: sets v0.16.1, which the row docs/check-lists does \
             not allow; it allows v0.16.0, v0.16.2, v0.16.3, v0.17.0, v0.17.1"
        ]
    );
    assert_eq!(
        unread(
            "src/rules/shell_mode.rs",
            &setting(&["Version(0, 17, 1)", "Version(0, 16, 1)"])
        ),
        [
            "src/rules/shell_mode.rs:6: sets v0.16.1, which the row shell/mode does not allow; it \
             allows v0.16.0, v0.17.0, v0.17.1"
        ]
    );
    // Every change of the row a reason covers: no release is read, v0.16.0, the earliest, neither.
    assert_eq!(
        unread(
            "src/rules/traceability_criteria.rs",
            &setting(&["Version(0, 16, 0)", "Version(0, 17, 0)"])
        ),
        [
            "src/rules/traceability_criteria.rs:5: sets v0.16.0, which the row traceability/criteria does \
             not allow; it allows no release",
            "src/rules/traceability_criteria.rs:6: sets v0.17.0, which the row traceability/criteria does \
             not allow; it allows no release",
        ]
    );
}

#[test]
fn a_sensor_is_held_to_its_row_sense_name() {
    // The floor and the first change of the row are one release, v0.16.0.
    let allowed = [
        "Version(0, 16, 0)",
        "Version(0, 16, 4)",
        "Version(0, 17, 0)",
    ];
    assert_eq!(
        unread("src/sense/plain_rules.rs", &setting(&allowed)),
        Vec::<String>::new()
    );
    assert_eq!(
        unread(
            "src/sense/plain_rules.rs",
            &setting(&["Version(0, 16, 2)", "Version(0, 16, 3)"])
        ),
        [
            "src/sense/plain_rules.rs:5: sets v0.16.2, which the row sense/plain-rules does not \
             allow; it allows v0.16.0, v0.16.4, v0.17.0",
            "src/sense/plain_rules.rs:6: sets v0.16.3, which the row sense/plain-rules does not \
             allow; it allows v0.16.0, v0.16.4, v0.17.0",
        ]
    );
    assert_eq!(
        unread("src/sense/backlog.rs", &setting(&["Version(0, 16, 0)"])),
        [
            "src/sense/backlog.rs:5: sets v0.16.0, which the row sense/backlog does not allow; it \
             allows no release"
        ]
    );
    // The tests beside a sensor's module are held to its row, each line of theirs.
    let main = "pub const DROPS: Version = Version(0, 16, 1);\n#[cfg(test)]\nmod tests;\n";
    let beside = "const EARLIER: Version = Version(0, 16, 3);\nfn at(release: Version) {}\n\
                  #[test]\nfn t() {\n    at(EARLIER);\n    at(super::DROPS);\n}\n";
    let sources = [
        Source {
            path: "src/sense/binding_adrs.rs",
            text: main,
            tests_alone: false,
        },
        Source {
            path: "src/sense/binding_adrs/tests.rs",
            text: beside,
            tests_alone: true,
        },
    ];
    assert_eq!(
        unread_releases(
            &sources,
            &items_of_sources(&sources),
            SAMPLE_TABLE,
            &SAMPLE_RELEASES,
        ),
        [
            "src/sense/binding_adrs/tests.rs:5: sets v0.16.3, which the row sense/binding-adrs \
             does not allow; it allows v0.16.0, v0.16.4, v0.17.0, v0.17.1",
            "src/sense/binding_adrs/tests.rs:6: sets v0.16.1, which the row sense/binding-adrs \
             does not allow; it allows v0.16.0, v0.16.4, v0.17.0, v0.17.1",
        ]
    );
}

/// The sensors' common module may set each sensor's first release, the one just before it, and
/// a release before v0.15.0, as its test of their refusal does, through a variable among others.
#[test]
fn the_sensors_module_sets_the_first_releases_and_the_ones_before() {
    let body = "    fn release(sensor: &Sensor, carried: Option<Carried>) {}\n\
                \x20   release(s, Some(Carried::Release(Version(0, 14, 1))));\n\
                \x20   let before = Some(Carried::Release(Version(0, 16, 0)));\n\
                \x20   release(s, before);\n\
                \x20   release(s, Some(Carried::Release(Version(0, 16, 1))));\n";
    let firsts = {
        let mut firsts: Vec<Version> = sense::ALL.iter().map(|s| s.since).collect();
        firsts.extend(
            sense::ALL
                .iter()
                .filter_map(|s| before_in(&SAMPLE_RELEASES, s.since)),
        );
        firsts.sort();
        firsts.dedup();
        listed(&firsts)
    };
    assert_eq!(
        unread("src/sense.rs", body),
        [format!(
            "src/sense.rs:8: sets v0.16.1, and the module has no row; the sensors' module may \
             set {firsts}, the first release of a sensor or the one just before it, or a release \
             before v0.16.0"
        )]
    );
}

/// The placement may set v0.16.0, a release before it, the newest, and one past it, the bounds
/// its placements read, through a `Placed` among others; any other names the module.
#[test]
fn the_placement_sets_only_the_bounds_it_reads() {
    let newest = SAMPLE_RELEASES[SAMPLE_RELEASES.len() - 1];
    let past = format!("Version({}, 0, 0)", newest.0 + 1);
    let newest_set = format!("Version({}, {}, {})", newest.0, newest.1, newest.2);
    let body = format!(
        "    fn decided_as(placed: &Placed) {{}}\n\
         \x20   decided_as(&Placed::At(Version(0, 16, 0)));\n\
         \x20   decided_as(&Placed::Before(Version(0, 14, 1)));\n\
         \x20   decided_as(&Placed::At({newest_set}));\n\
         \x20   decided_as(&Placed::At({past}));\n\
         \x20   decided_as(&Placed::At(Version(0, 16, 1)));\n"
    );
    assert_eq!(
        unread("src/placement.rs", &body),
        [format!(
            "src/placement.rs:9: sets v0.16.1, and the module has no row; the placement may set \
             v0.16.0, a release before it, v{newest}, or one after it"
        )]
    );
}

#[test]
fn a_rule_of_nuc_s_own_and_a_module_of_no_rule_set_no_release() {
    // The hooks read no release (API-hook-fixups-v0-14-2), so their module is one of no row.
    for path in [
        "src/rules/checks_declared.rs",
        "src/rules/mod.rs",
        "src/sense/change.rs",
        "src/hook.rs",
    ] {
        assert_eq!(
            unread(path, &setting(&["Version(0, 17, 1)"])),
            [format!(
                "{path}:5: sets v0.17.1, and the module has no row, so its unit tests set no \
                 release"
            )]
        );
    }
}

/// Only what is passed to a helper that sets a tree's release is read: a version of `nuc`, the
/// `minimum` of a `nuc.toml`, an expected value, a comment, and a string are not, nor an argument
/// of a function whose parameter only names `self` in a longer word.
#[test]
fn a_version_that_is_no_release_set_is_not_read() {
    let body = "    // tree.release = Some(Version(0, 16, 1));\n\
                \x20   let config = config::read(&toml(\"0.2.2\"), Version(9, 0, 0));\n\
                \x20   assert_eq!(found(x), Version(0, 16, 1));\n\
                \x20   let text = \"release: Some(Version(0, 16, 1))\";\n\
                \x20   tree.minimum = Version(0, 16, 1);\n";
    assert_eq!(
        unread("src/rules/docs_adr_index.rs", body),
        Vec::<String>::new()
    );
    // A parameter named `itself` is no receiver: the function's calls are read.
    let body = "    fn at(itself: u8, release: Version) {}\n    at(1, Version(0, 16, 1));\n";
    assert_eq!(
        unread("src/rules/docs_adr_index.rs", body),
        [
            "src/rules/docs_adr_index.rs:5: sets v0.16.1, which the row docs/adr-index does not \
             allow; it allows no release"
        ]
    );
}

/// A constant is read where the module declares it or a `use` brings it in, keyed by its path
/// under `src/`: `src/hook.rs` and `src/shell/hook.rs` are two modules. A bare name no `use`
/// brings in is no constant; one that names two releases is named.
#[test]
fn a_constant_is_read_by_the_module_that_declares_or_uses_it() {
    let others = [
        (
            "src/upgrade.rs",
            "pub const EARLIEST: Version = Version(0, 14, 0);\n",
        ),
        (
            "src/rules/mod.rs",
            "pub const EARLIEST: Version = RELEASES[0];\n",
        ),
        (
            "src/hook.rs",
            "pub const SINCE: Version = Version(0, 17, 0);\n",
        ),
        (
            "src/shell/hook.rs",
            "pub const SINCE: Version = Version(0, 16, 1);\n",
        ),
    ];
    let path = "src/rules/docs_check_lists.rs";
    assert_eq!(
        unread_among(&others, path, &setting(&["EARLIEST"])),
        Vec::<String>::new()
    );
    let used = format!(
        "    use crate::upgrade::EARLIEST;\n{}",
        setting(&["EARLIEST"])
    );
    assert_eq!(
        unread_among(&others, path, &used),
        [
            "src/rules/docs_check_lists.rs:6: sets v0.14.0, which the row docs/check-lists does \
             not allow; it allows v0.16.0, v0.16.2, v0.16.3, v0.17.0, v0.17.1"
        ]
    );
    let used = format!(
        "    use crate::rules::EARLIEST;\n{}",
        setting(&["EARLIEST"])
    );
    assert_eq!(unread_among(&others, path, &used), Vec::<String>::new());
    assert_eq!(
        unread_among(&others, path, &setting(&["crate::shell::hook::SINCE"])),
        [
            "src/rules/docs_check_lists.rs:5: sets v0.16.1, which the row docs/check-lists does \
             not allow; it allows v0.16.0, v0.16.2, v0.16.3, v0.17.0, v0.17.1"
        ]
    );
    assert_eq!(
        unread_among(&others, path, &setting(&["crate::hook::SINCE"])),
        Vec::<String>::new()
    );
    let two = [
        (
            "src/rules/mod.rs",
            "pub const X: Version = Version(0, 17, 0);\n",
        ),
        (
            "src/rules/a.rs",
            "pub const X: Version = Version(0, 16, 3);\n",
        ),
    ];
    let glob = format!(
        "    use crate::rules::*;\n    use crate::rules::a::*;\n{}",
        setting(&["X"])
    );
    assert_eq!(
        unread_among(&two, path, &glob),
        ["src/rules/docs_check_lists.rs:7: X names no one release the test can read"]
    );
}

/// The releases of a blob list, `<release> <blob> <file>` a line, its comments and blank lines left
/// out.
fn blob_releases(list: &str) -> std::collections::BTreeSet<Version> {
    list.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let release = line.split(' ').next().unwrap_or_default();
            release
                .strip_prefix('v')
                .and_then(Version::parse)
                .unwrap_or_else(|| panic!("a blob line that names no release: {line}"))
        })
        .collect()
}

/// `placement::KNOWN` is the one list of the template releases `nuc` knows, and every other list
/// is held to it: the lists `nuc` carries name only those releases, the earliest among them, since
/// a list may leave out a release that changes no ported script
/// (API-gate-runs-lists-per-release §1);
/// `nuc` carries no blob of a template script (API-floor-at-v0-16-0 §7); the copies of the
/// fixture tables are of the last runner of v0.15.0, before the earliest; and `rules::RELEASES`,
/// the releases a check changed at, is among them from the first on.
/// Verifies: API-floor-at-v0-16-0, API-toml-minimum-rules-workflows
/// Verifies: API-gate-runs-lists-per-release
#[test]
fn every_list_of_the_releases_nuc_knows_is_held_to_one() {
    use nuc::gate::lists::LISTS;
    use nuc::placement::KNOWN;
    use std::collections::BTreeSet;

    assert!(KNOWN.windows(2).all(|pair| pair[0] < pair[1]), "{KNOWN:?}");
    assert_eq!(KNOWN.first(), Some(&rules::EARLIEST));
    let known: BTreeSet<Version> = KNOWN.iter().copied().collect();
    let listed: BTreeSet<Version> = LISTS.iter().map(|list| list.release).collect();
    assert!(listed.is_subset(&known), "the lists against KNOWN");
    assert!(
        listed.contains(&rules::EARLIEST),
        "the lists name the earliest release"
    );
    // The copies are those of the last runner of v0.15.0, the release before the earliest, and
    // the rules hold them as a tree of the earliest (§9).
    let copied = Version(0, 15, 0);
    assert!(copied < rules::EARLIEST);
    let earliest_only = BTreeSet::from([copied]);
    for (name, list) in [
        ("tests/tables.blobs", include_str!("tables.blobs")),
        ("tests/passes.blobs", include_str!("passes.blobs")),
    ] {
        assert_eq!(
            blob_releases(list),
            earliest_only,
            "{name} against the release of the copies"
        );
    }
    assert_eq!(rules::RELEASES.first(), KNOWN.first());
    assert!(
        rules::RELEASES
            .iter()
            .all(|release| known.contains(release)),
        "rules::RELEASES {:?} against KNOWN",
        rules::RELEASES
    );
}

/// The lists `nuc` carries for v0.16.0 and v0.17.0 hold the same labels in the same order, and the
/// rules of their entries differ by `docs/check-lists` alone, which the list of v0.17.0 leaves
/// out; the rule stays a known rule ID.
/// Verifies: API-gate-runs-lists-per-release
#[test]
fn the_lists_of_v0_16_0_and_v0_17_0_differ_by_docs_check_lists_alone() {
    use nuc::gate::{Port, lists::LISTS};
    use std::collections::BTreeSet;

    let of = |release: Version| {
        let list = LISTS.iter().find(|list| list.release == release);
        let entries = list.expect("a list nuc carries").entries;
        let labels: Vec<&str> = entries.iter().map(|entry| entry.label).collect();
        let rules: BTreeSet<&str> = entries
            .iter()
            .flat_map(|entry| match entry.port {
                Port::Rules(rules) => rules.to_vec(),
                _ => Vec::new(),
            })
            .collect();
        (labels, rules)
    };
    let (old_labels, old_rules) = of(Version(0, 16, 0));
    let (new_labels, new_rules) = of(Version(0, 17, 0));
    assert_eq!(old_labels, new_labels);
    let dropped: Vec<&str> = old_rules.difference(&new_rules).copied().collect();
    assert_eq!(dropped, [rules::docs_check_lists::RULE_ID]);
    assert!(new_rules.is_subset(&old_rules));
    assert!(rules::ALL.iter().any(|rule| rule.id == dropped[0]));
}

/// A tree of a release newer than any `nuc` knows is compared at the newest by the one function
/// every command asks, at the latest known at or before it otherwise, and nowhere before the
/// first.
/// Verifies: API-floor-at-v0-16-0, API-gate-runs-lists-per-release
#[test]
fn the_compared_release_is_the_latest_known_at_or_before_the_tree_s() {
    use nuc::placement::{KNOWN, compared, newest};

    let past = Version(newest().0 + 1, 0, 0);
    assert_eq!(compared(KNOWN.iter().copied(), past), Some(newest()));
    for &release in KNOWN {
        assert_eq!(compared(KNOWN.iter().copied(), release), Some(release));
    }
    let before = Version(0, 14, 1);
    assert_eq!(compared(KNOWN.iter().copied(), before), None);
    let between = [Version(0, 14, 2), Version(0, 16, 0)];
    assert_eq!(
        compared(between, Version(0, 15, 9)),
        Some(Version(0, 14, 2))
    );
}

/// The set of `NUC-` ADRs `nuc` carries for each release whose list it carries is the set the
/// `Verifies:` markers of this repository's files under `src/` and `tests/` cite, Markdown left
/// out, as the traceability check reads them: no identifier stands in the set that no marker
/// cites, and none a marker cites stands outside it.
/// Verifies: API-check-lists-hold-all-gates
#[test]
fn the_nuc_adrs_nuc_carries_as_cited_are_those_its_tests_cite() {
    let root = support::sources::root();
    let listed = std::process::Command::new("git")
        .args(["ls-files", "-z", "--", "src", "tests"])
        .current_dir(root)
        .output()
        .expect("git lists the files");
    let markers: std::collections::BTreeMap<String, Vec<u8>> = listed
        .stdout
        .split(|&b| b == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .filter(|path| !path.ends_with(".md"))
        .filter_map(|path| {
            let bytes = std::fs::read(root.join(&path)).ok()?;
            nuc::bash::contains(&bytes, b"Verifies:").then_some((path, bytes))
        })
        .collect();
    let cited: std::collections::BTreeSet<String> = nuc::traceability::citations(&markers)
        .into_iter()
        .map(|citation| citation.id)
        .filter(|id| id.starts_with("NUC-"))
        .collect();
    let carried: std::collections::BTreeSet<String> = rules::traceability_coverage::CITED_BY_NUC
        .iter()
        .map(|id| (*id).to_owned())
        .collect();
    assert_eq!(carried, cited);
}

/// The major and the minor of the crate's version are those of the earliest template release
/// `nuc` decides, the first entry of `KNOWN`: a release that keeps the floor is a patch, and one
/// that raises it takes the floor's minor.
/// Verifies: OPS-nuc-minor-names-its-floor, G-5
#[test]
fn the_minor_of_the_crate_is_the_minor_of_its_floor() {
    let crate_version = Version::parse(env!("CARGO_PKG_VERSION")).expect("a version x.y.z");
    let floor = nuc::placement::KNOWN[0];
    assert_eq!(
        (crate_version.0, crate_version.1),
        (floor.0, floor.1),
        "nuc {} decides template releases from v{}.{}.{} on: its major and minor must be the floor's",
        env!("CARGO_PKG_VERSION"),
        floor.0,
        floor.1,
        floor.2,
    );
}
