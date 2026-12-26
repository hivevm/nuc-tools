//! Part 4 of the template's `scripts/check-traceability.sh`: every `scripts/sensor-<name>.sh` has
//! its self-test `scripts/test-sensor-<name>.sh`, and that self-test carries a marker citing the
//! ADR that decides the checks (NUC-checks-are-bash §4), or its successor of template release
//! v0.16.0 where the record has that in force (API-sensor-tests-cite-successor). `and` joins the
//! identifiers of a marker, and a sensor of a host's subdirectory,
//! `scripts/host/<host>/sensor-<name>.sh`, has its self-test in the same directory.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::finding::Finding;
use crate::host::self_test;
use crate::traceability;

pub const RULE_ID: &str = "traceability/sensor-tests";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["adr", "absent", "uncited"],
    // The successor is spelt in two parts: this repository's record lacks it, and
    // `docs/adr-refs` reads a whole identifier as a citation of the record.
    explain: concat!(
        "Every sensor of a project's own has its self-test, and that self-test carries a \
         'Verifies:' marker citing the ADR that decides the checks, whichever else it cites: NUC-",
        "checks-run-by-nuc where the tree's docs/adr/NUC-checks-are-bash.md reads superseded \
         by it, or is absent while that successor's file is in docs/adr/, and \
         NUC-checks-are-bash otherwise (API-sensor-tests-cite-successor). A sensor is a script \
         scripts/sensor-<name>.sh, and its self-test is scripts/test-sensor-<name>.sh. A sensor \
         reports what no check fails on, so nothing else notices it reporting wrong; its \
         self-test is what does, and the citation ties it to the decision. A tree with a sensor \
         and without the file of the ADR asked fails once. A sensor of a host's subdirectory, \
         scripts/host/<host>/sensor-<name>.sh, has its self-test test-sensor-<name>.sh in the \
         same directory."
    ),
    reads: &[Input::Sensors, Input::Markers],
    since: EARLIEST,
    check: |inputs| match traceability::unspaced(&inputs.markers) {
        Some(refusal) => Outcome {
            refusal: Some(refusal),
            ..Outcome::default()
        },
        None => check(inputs).into(),
    },
};

/// The ADR that decides the checks, which the self-test of each sensor cites while it is in force.
pub const CHECKS_ADR: &str = "NUC-checks-are-bash";

/// The successor of [`CHECKS_ADR`] from template release v0.16.0 on, which the self-test of each
/// sensor cites where the record has it in force (API-sensor-tests-cite-successor §2).
pub const SUCCESSOR_ADR: &str = concat!("NUC-", "checks-run-by-nuc");

/// What the shell reads of the sensors: each path git lists as tracked or new and not ignored that
/// is a file and that [`is_sensor`] holds as a sensor, in git's order, with whether its
/// [`self_test`] is a file. The record it cites is [`Inputs::checks_adr`], read where there is a
/// sensor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sensors {
    pub sensors: Vec<(String, bool)>,
}

/// The ADR on the checks as a record holds it, which the shell reads for a rule whose findings
/// cite it: the bytes of [`CHECKS_ADR`] where it is a file of `docs/adr/`, and whether
/// [`SUCCESSOR_ADR`] is one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChecksAdr {
    pub checks_adr: Option<Vec<u8>>,
    pub successor_adr: bool,
}

impl ChecksAdr {
    /// The ADR on the checks in force, and whether it is a file of `docs/adr/`:
    /// [`SUCCESSOR_ADR`] where the status of [`CHECKS_ADR`] reads superseded by it, or where
    /// [`CHECKS_ADR`] is absent and [`SUCCESSOR_ADR`] a file; [`CHECKS_ADR`] otherwise
    /// (API-sensor-tests-cite-successor §2).
    pub fn asked(&self) -> (&'static str, bool) {
        let superseded = self.checks_adr.as_deref().is_some_and(|text| {
            crate::adr::named_header(text, None)
                .field("Status")
                .and_then(|status| crate::adr::named_successor(status, &["NUC".to_owned()]))
                .is_some_and(|successor| successor == SUCCESSOR_ADR)
        });
        if superseded || (self.checks_adr.is_none() && self.successor_adr) {
            (SUCCESSOR_ADR, self.successor_adr)
        } else {
            (CHECKS_ADR, self.checks_adr.is_some())
        }
    }

    /// The citation of clause `clause` of [`CHECKS_ADR`] by the ADR in force: the clause itself
    /// where that is [`CHECKS_ADR`], else the clause of [`SUCCESSOR_ADR`] the map of template
    /// release v0.16.0 moves it to, §1, §2, and §9 to §6, §3, §5, and §6 to §3, §4 to §4, and §7
    /// to §5; none for §8, which has no successor.
    pub fn cite(&self, clause: u8) -> Option<String> {
        match self.asked().0 {
            CHECKS_ADR => Some(format!("{CHECKS_ADR} §{clause}")),
            _ => successor_clause(clause).map(|moved| format!("{SUCCESSOR_ADR} §{moved}")),
        }
    }
}

/// The clause of [`SUCCESSOR_ADR`] that clause `clause` of [`CHECKS_ADR`] moved to, by the map of
/// template release v0.16.0; none for §8 and for a clause the ADR does not have.
pub fn successor_clause(clause: u8) -> Option<u8> {
    match clause {
        1 | 2 | 9 => Some(6),
        3 | 5 | 6 => Some(3),
        4 => Some(4),
        7 => Some(5),
        _ => None,
    }
}

/// Whether the path is a sensor: a script `held_script` holds whose name matches `sensor-*.sh`, an
/// empty `*` too, under `scripts/` or a host's subdirectory.
pub fn is_sensor(path: &str) -> bool {
    crate::host::held_script(path) && crate::host::is_sensor(path)
}

fn finding(reason: &'static str, file: String, message: String) -> Finding {
    Finding {
        rule: RULE_ID,
        reason,
        file,
        line: None,
        message,
    }
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    if !inputs
        .sensors
        .sensors
        .iter()
        .any(|(path, _)| is_sensor(path))
    {
        return Vec::new();
    }
    let (asked, present) = inputs.checks_adr.asked();
    if !present {
        return vec![finding(
            "adr",
            format!("docs/adr/{asked}.md"),
            format!("{asked}, which the self-test of each sensor cites, is not in docs/adr/"),
        )];
    }
    let citations = traceability::citations(&inputs.markers);
    let mut found = Vec::new();
    for (path, tested) in &inputs.sensors.sensors {
        if !is_sensor(path) {
            continue;
        }
        let test = self_test(path);
        if !tested {
            found.push(finding(
                "absent",
                path.clone(),
                format!("has no self-test {test} — each sensor has one that cites {asked}"),
            ));
        } else if !citations.iter().any(|c| c.file == test && c.id == asked) {
            found.push(finding(
                "uncited",
                test,
                format!(
                    "does not cite {asked} — the self-test of a sensor cites the ADR that \
                     decides the checks"
                ),
            ));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{cat_id, mark};

    /// The status line of NUC-checks-are-bash in force.
    const IN_FORCE: &str = "- **Status:** 🟢 accepted\n";

    fn inputs(sensors: &[(&str, bool)], checks_adr: bool, marks: &[(&str, &str)]) -> Inputs {
        record(sensors, checks_adr.then_some(IN_FORCE), false, marks)
    }

    /// The inputs of a record whose NUC-checks-are-bash has the text `checks`, or is no file, and
    /// whose [`SUCCESSOR_ADR`] is a file where `successor` says so.
    fn record(
        sensors: &[(&str, bool)],
        checks: Option<&str>,
        successor: bool,
        marks: &[(&str, &str)],
    ) -> Inputs {
        Inputs {
            sensors: Sensors {
                sensors: sensors.iter().map(|&(p, t)| (p.to_owned(), t)).collect(),
            },
            checks_adr: ChecksAdr {
                checks_adr: checks.map(|text| format!("# {CHECKS_ADR}: T\n\n{text}").into_bytes()),
                successor_adr: successor,
            },
            markers: marks
                .iter()
                .map(|&(f, ids)| (f.to_owned(), mark(ids).into_bytes()))
                .collect(),
            ..Inputs::default()
        }
    }

    fn reasons(inputs: &Inputs) -> Vec<(&'static str, String)> {
        check(inputs)
            .into_iter()
            .map(|f| (f.reason, f.file))
            .collect()
    }

    #[test]
    fn each_sensor_needs_a_self_test_that_cites_the_adr_on_the_checks() {
        let other = cat_id("SEC", "host-socket-closed");
        let both = format!("{other} {CHECKS_ADR}");
        let found = inputs(
            &[
                ("scripts/sensor-a.sh", false),
                ("scripts/sensor-b.sh", true),
                ("scripts/sensor-c.sh", true),
            ],
            true,
            &[
                ("scripts/test-sensor-b.sh", other.as_str()),
                ("scripts/test-sensor-c.sh", both.as_str()),
            ],
        );
        assert_eq!(
            reasons(&found),
            [
                ("absent", "scripts/sensor-a.sh".to_owned()),
                ("uncited", "scripts/test-sensor-b.sh".to_owned()),
            ]
        );
        let messages: Vec<String> = check(&found).into_iter().map(|f| f.message).collect();
        assert_eq!(
            messages,
            [
                format!(
                    "has no self-test scripts/test-sensor-a.sh — each sensor has one that cites \
                     {CHECKS_ADR}"
                ),
                format!(
                    "does not cite {CHECKS_ADR} — the self-test of a sensor cites the ADR that \
                     decides the checks"
                ),
            ]
        );
    }

    #[test]
    fn sensors_without_the_adr_on_the_checks_fail_once_and_no_sensor_passes() {
        let without = inputs(
            &[
                ("scripts/sensor-a.sh", false),
                ("scripts/sensor-b.sh", false),
            ],
            false,
            &[],
        );
        assert_eq!(
            reasons(&without),
            [("adr", format!("docs/adr/{CHECKS_ADR}.md"))]
        );
        assert!(reasons(&inputs(&[], false, &[])).is_empty());
    }

    #[test]
    fn a_sensor_is_named_as_the_bash_captures_it() {
        for (path, sensor) in [
            ("scripts/sensor-x.sh", true),
            ("scripts/sensor-a.b.sh", true),
            ("scripts/sensor-.sh", true),
            ("scripts/lib/sensor-x.sh", false),
            ("scripts/sensor-a/b.sh", false),
            ("scripts/test-sensor-x.sh", false),
            ("scripts/sensor-x.txt", false),
            ("scripts/host/h/sensor-x.sh", true),
            ("scripts/host/h/fixtures/sensor-x.sh", false),
            ("scripts/host/sensor-x.sh", false),
        ] {
            assert_eq!(is_sensor(path), sensor, "{path}");
        }
        assert_eq!(self_test("scripts/sensor-x.sh"), "scripts/test-sensor-x.sh");
        assert_eq!(
            self_test("scripts/host/h/sensor-x.sh"),
            "scripts/host/h/test-sensor-x.sh"
        );
    }

    /// The status line of NUC-checks-are-bash superseded by its successor.
    fn superseded() -> String {
        format!("- **Status:** ⚪ superseded by [{SUCCESSOR_ADR}]({SUCCESSOR_ADR}.md)\n")
    }

    /// Verifies: API-sensor-tests-cite-successor
    #[test]
    fn a_record_whose_checks_adr_is_superseded_asks_the_successor() {
        let status = superseded();
        let sensor = [("scripts/sensor-x.sh", true)];
        let run = |checks: Option<&str>, successor: bool, id: &str| {
            check(&record(
                &sensor,
                checks,
                successor,
                &[("scripts/test-sensor-x.sh", id)],
            ))
        };
        // The successor cited, whichever else is cited, passes.
        assert!(run(Some(&status), true, SUCCESSOR_ADR).is_empty());
        assert!(run(Some(&status), true, &format!("G-1 and {SUCCESSOR_ADR}")).is_empty());
        // The old ADR alone is uncited, the message naming the successor.
        let found = run(Some(&status), true, CHECKS_ADR);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reason, "uncited");
        assert_eq!(found[0].file, "scripts/test-sensor-x.sh");
        assert_eq!(
            found[0].message,
            format!(
                "does not cite {SUCCESSOR_ADR} — the self-test of a sensor cites the ADR that \
                 decides the checks"
            )
        );
        // The old ADR absent and the successor a file, as v0.17.0 lays the record out.
        assert!(run(None, true, SUCCESSOR_ADR).is_empty());
        assert_eq!(run(None, true, CHECKS_ADR)[0].reason, "uncited");
        // The successor asked but no file: the tree fails once with `adr`, naming it.
        let found = run(Some(&status), false, SUCCESSOR_ADR);
        assert_eq!(
            found
                .iter()
                .map(|f| (f.reason, f.file.as_str()))
                .collect::<Vec<_>>(),
            [("adr", format!("docs/adr/{SUCCESSOR_ADR}.md").as_str())]
        );
        assert!(
            found[0].message.starts_with(SUCCESSOR_ADR),
            "{}",
            found[0].message
        );
    }

    /// Verifies: API-sensor-tests-cite-successor
    #[test]
    fn a_record_whose_checks_adr_is_in_force_asks_it_as_before() {
        let sensor = [("scripts/sensor-x.sh", true)];
        for status in [
            IN_FORCE,
            "- **Status:** 🟡 proposed\n",
            "- **Status:** ⚪ superseded\n",
        ] {
            for successor in [false, true] {
                let old = [("scripts/test-sensor-x.sh", CHECKS_ADR)];
                assert!(check(&record(&sensor, Some(status), successor, &old)).is_empty());
                let new = [("scripts/test-sensor-x.sh", SUCCESSOR_ADR)];
                let found = check(&record(&sensor, Some(status), successor, &new));
                assert_eq!(found.len(), 1, "{status} {successor}");
                assert_eq!(found[0].reason, "uncited");
                assert!(
                    found[0].message.contains(CHECKS_ADR),
                    "{}",
                    found[0].message
                );
            }
        }
        // Neither file: once with `adr`, naming NUC-checks-are-bash.
        assert_eq!(
            reasons(&record(&sensor, None, false, &[])),
            [("adr", format!("docs/adr/{CHECKS_ADR}.md"))]
        );
    }

    // A host's sensor needs its self-test beside it.
    #[test]
    fn a_host_s_sensor_has_its_self_test_beside_it() {
        let other = cat_id("SEC", "host-socket-closed");
        let mut found = inputs(
            &[
                ("scripts/host/h/sensor-a.sh", false),
                ("scripts/host/h/sensor-b.sh", true),
            ],
            true,
            &[("scripts/host/h/test-sensor-b.sh", other.as_str())],
        );
        assert_eq!(
            reasons(&found),
            [
                ("absent", "scripts/host/h/sensor-a.sh".to_owned()),
                ("uncited", "scripts/host/h/test-sensor-b.sh".to_owned()),
            ]
        );
        assert_eq!(
            check(&found)[0].message,
            format!(
                "has no self-test scripts/host/h/test-sensor-a.sh — each sensor has one that \
                 cites {CHECKS_ADR}"
            )
        );
        found.checks_adr.checks_adr = None;
        assert_eq!(
            reasons(&found),
            [("adr", format!("docs/adr/{CHECKS_ADR}.md"))]
        );
    }

    /// Each clause of the ADR on the checks is cited as it stands while that ADR is in force,
    /// and by the clause of its successor the map of v0.16.0 moves it to where the successor
    /// stands in its place; §8 has none there.
    #[test]
    fn a_clause_of_the_adr_on_the_checks_is_cited_by_the_map() {
        let old = ChecksAdr::default();
        let new = ChecksAdr {
            checks_adr: None,
            successor_adr: true,
        };
        for (clause, moved) in [
            (1, Some(6)),
            (2, Some(6)),
            (3, Some(3)),
            (4, Some(4)),
            (5, Some(3)),
            (6, Some(3)),
            (7, Some(5)),
            (8, None),
            (9, Some(6)),
        ] {
            assert_eq!(old.cite(clause), Some(format!("{CHECKS_ADR} §{clause}")));
            assert_eq!(
                new.cite(clause),
                moved.map(|m| format!("{SUCCESSOR_ADR} §{m}"))
            );
        }
    }

    // A self-test cites the ADR on the checks by a marker that joins it by `and`.
    #[test]
    fn a_self_test_cites_by_and() {
        let both = format!("G-1 and {CHECKS_ADR}");
        let found = inputs(
            &[("scripts/sensor-a.sh", true)],
            true,
            &[("scripts/test-sensor-a.sh", both.as_str())],
        );
        assert!(reasons(&found).is_empty());
    }

    /// The line after a marker split by a comma is read, so a space of a UTF-8 locale there is not
    /// decided.
    #[test]
    fn a_space_after_a_split_marker_is_not_decided() {
        let text = format!("# {}#\u{3000}Q-1\n", mark("G-1,"));
        let mut found = inputs(&[("scripts/sensor-a.sh", true)], true, &[]);
        found
            .markers
            .insert("scripts/test-sensor-a.sh".to_owned(), text.into_bytes());
        assert!((RULE.check)(&found).refusal.is_some());
    }
}
