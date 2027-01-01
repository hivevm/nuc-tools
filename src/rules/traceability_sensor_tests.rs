//! Part 4 of the template's `scripts/check-traceability.sh`: every `scripts/sensor-<name>.sh` has
//! its self-test `scripts/test-sensor-<name>.sh`, and that self-test carries a marker citing the
//! ADR that decides the checks, [`CHECKS_ADR`], on every tree `nuc` decides
//! (API-floor-at-v0-19-0). `and` joins the identifiers of a marker, and a sensor of a host's
//! subdirectory, `scripts/host/<host>/sensor-<name>.sh`, has its self-test in the same directory.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::finding::Finding;
use crate::host::self_test;
use crate::traceability;

pub const RULE_ID: &str = "traceability/sensor-tests";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["adr", "absent", "uncited"],
    // The ADR is spelt in two parts: this repository's record lacks it, and `docs/adr-refs` reads
    // a whole identifier as a citation of the record.
    explain: concat!(
        "Every sensor of a project's own has its self-test, and that self-test carries a \
         'Verifies:' marker citing the ADR that decides the checks, NUC-",
        "checks-run-by-nuc, whichever else it cites. A sensor is a script \
         scripts/sensor-<name>.sh, and its self-test is scripts/test-sensor-<name>.sh. A sensor \
         reports what no check fails on, so nothing else notices it reporting wrong; its \
         self-test is what does, and the citation ties it to the decision. A tree with a sensor \
         and without the file of that ADR fails once. A sensor of a host's subdirectory, \
         scripts/host/<host>/sensor-<name>.sh, has its self-test test-sensor-<name>.sh in the \
         same directory."
    ),
    decides: &[],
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

/// The ADR that decides the checks, which the self-test of each sensor cites, spelt in two parts
/// as the record of this repository lacks it.
pub const CHECKS_ADR: &str = concat!("NUC-", "checks-run-by-nuc");

/// What the shell reads of the sensors: each path git lists as tracked or new and not ignored that
/// is a file and that [`is_sensor`] holds as a sensor, in git's order, with whether its
/// [`self_test`] is a file; and whether [`CHECKS_ADR`] is a file of `docs/adr/`, read where there
/// is a sensor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sensors {
    pub sensors: Vec<(String, bool)>,
    pub checks_adr: bool,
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
    let asked = CHECKS_ADR;
    if !inputs.sensors.checks_adr {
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

    /// The inputs of a tree with the sensors, whose record has the file of [`CHECKS_ADR`] where
    /// `checks_adr` says so.
    fn inputs(sensors: &[(&str, bool)], checks_adr: bool, marks: &[(&str, &str)]) -> Inputs {
        Inputs {
            sensors: Sensors {
                sensors: sensors.iter().map(|&(p, t)| (p.to_owned(), t)).collect(),
                checks_adr,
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

    /// The ADR on the checks is asked on every tree: a self-test that cites another ADR, the one
    /// the ADR on the checks superseded among them, is uncited (API-floor-at-v0-19-0).
    /// Verifies: API-sensor-tests-cite-checks-adr
    #[test]
    fn the_adr_on_the_checks_is_asked_on_every_tree() {
        let old = cat_id("NUC", "checks-are-bash");
        let sensor = [("scripts/sensor-x.sh", true)];
        let run = |id: &str| check(&inputs(&sensor, true, &[("scripts/test-sensor-x.sh", id)]));
        assert!(run(CHECKS_ADR).is_empty());
        assert!(run(&format!("G-1 and {CHECKS_ADR}")).is_empty());
        let found = run(&old);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reason, "uncited");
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
        assert!(
            check(&without)[0].message.starts_with(CHECKS_ADR),
            "{}",
            check(&without)[0].message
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
        found.sensors.checks_adr = false;
        assert_eq!(
            reasons(&found),
            [("adr", format!("docs/adr/{CHECKS_ADR}.md"))]
        );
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
