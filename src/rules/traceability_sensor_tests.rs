//! Part 4 of the template's `scripts/check-traceability.sh`: every `scripts/sensor-<name>.sh` has
//! its self-test `scripts/test-sensor-<name>.sh`, and that self-test carries a marker citing the
//! ADR that decides the checks (NUC-checks-are-bash §4). From template release v0.13.0 on, `and`
//! joins the identifiers of a marker; from v0.13.1 on, a sensor of a host's subdirectory,
//! `scripts/host/<host>/sensor-<name>.sh`, has its self-test in the same directory;
//! from v0.14.2 on, the finding of a missing self-test asks for one, and no longer that the sensor
//! runs after it.

use super::{CHECK_TABLES, EARLIEST, HOST_ADAPTERS, Input, Inputs, NESTED_FENCES, Outcome, Rule};
use crate::finding::Finding;
use crate::host::self_test;
use crate::traceability;

pub const RULE_ID: &str = "traceability/sensor-tests";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["adr", "absent", "uncited"],
    explain: "Every scripts/sensor-<name>.sh has its self-test scripts/test-sensor-<name>.sh, and \
              that self-test carries a 'Verifies:' marker citing NUC-checks-are-bash, the ADR \
              that decides the checks, whichever else it cites. A sensor reports what no check \
              fails on, so nothing else notices it reporting wrong; its self-test is what does, \
              and the citation ties it to the decision. A tree with a sensor and without that ADR \
              fails once. From template release v0.13.1 on, a sensor of a host's subdirectory, \
              scripts/host/<host>/sensor-<name>.sh, has its self-test test-sensor-<name>.sh in \
              the same directory.",
    reads: &[Input::Sensors, Input::Markers, Input::Release],
    since: EARLIEST,
    check: |inputs| match traceability::unspaced(
        &inputs.markers,
        inputs.carries_at_least(CHECK_TABLES),
    ) {
        Some(refusal) => Outcome {
            refusal: Some(refusal),
            ..Outcome::default()
        },
        None => check(inputs).into(),
    },
};

/// The ADR that decides the checks, which the self-test of each sensor cites.
pub const CHECKS_ADR: &str = "NUC-checks-are-bash";

/// What the shell reads of the sensors: each path git lists as tracked or new and not ignored that
/// is a file and that [`is_sensor`] holds as a sensor of the release it reads for, in git's order,
/// with whether its [`self_test`] is a file; and whether the ADR that decides the checks is a file
/// of `docs/adr/`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sensors {
    pub sensors: Vec<(String, bool)>,
    pub checks_adr: bool,
}

/// Whether the path is a sensor: before template release v0.13.1, as `^scripts/sensor-([^/]+)\.sh$`
/// matches it; with `host`, from v0.13.1 on, a script `held_script` holds whose name matches
/// `sensor-*.sh`, an empty `*` too, under `scripts/` or a host's subdirectory.
pub fn is_sensor(path: &str, host: bool) -> bool {
    if host {
        return crate::host::held_script(path) && crate::host::is_sensor(path);
    }
    path.strip_prefix("scripts/sensor-")
        .and_then(|rest| rest.strip_suffix(".sh"))
        .is_some_and(|name| !name.is_empty() && !name.contains('/'))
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
    let host = inputs.carries_at_least(HOST_ADAPTERS);
    if !inputs
        .sensors
        .sensors
        .iter()
        .any(|(path, _)| is_sensor(path, host))
    {
        return Vec::new();
    }
    if !inputs.sensors.checks_adr {
        return vec![finding(
            "adr",
            format!("docs/adr/{CHECKS_ADR}.md"),
            format!("{CHECKS_ADR}, which the self-test of each sensor cites, is not in docs/adr/"),
        )];
    }
    let citations = traceability::citations(&inputs.markers, inputs.carries_at_least(CHECK_TABLES));
    let one = if inputs.carries_at_least(NESTED_FENCES) {
        "has one"
    } else {
        "runs after one"
    };
    let mut found = Vec::new();
    for (path, tested) in &inputs.sensors.sensors {
        if !is_sensor(path, host) {
            continue;
        }
        let test = self_test(path);
        if !tested {
            found.push(finding(
                "absent",
                path.clone(),
                format!("has no self-test {test} — each sensor {one} that cites {CHECKS_ADR}"),
            ));
        } else if !citations
            .iter()
            .any(|c| c.file == test && c.id == CHECKS_ADR)
        {
            found.push(finding(
                "uncited",
                test,
                format!(
                    "does not cite {CHECKS_ADR} — the self-test of a sensor cites the ADR that \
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
        for (path, before, from) in [
            ("scripts/sensor-x.sh", true, true),
            ("scripts/sensor-a.b.sh", true, true),
            ("scripts/sensor-.sh", false, true),
            ("scripts/lib/sensor-x.sh", false, false),
            ("scripts/sensor-a/b.sh", false, false),
            ("scripts/test-sensor-x.sh", false, false),
            ("scripts/sensor-x.txt", false, false),
            ("scripts/host/h/sensor-x.sh", false, true),
            ("scripts/host/h/fixtures/sensor-x.sh", false, false),
            ("scripts/host/sensor-x.sh", false, false),
        ] {
            assert_eq!(is_sensor(path, false), before, "{path}");
            assert_eq!(is_sensor(path, true), from, "{path}");
        }
        assert_eq!(self_test("scripts/sensor-x.sh"), "scripts/test-sensor-x.sh");
        assert_eq!(
            self_test("scripts/host/h/sensor-x.sh"),
            "scripts/host/h/test-sensor-x.sh"
        );
    }

    // From v0.13.1 on a host's sensor needs its self-test beside it; before, it is no sensor, and a
    // tree whose only sensors are a host's needs no ADR on the checks.
    #[test]
    fn from_v0_13_1_a_host_s_sensor_has_its_self_test_beside_it() {
        use crate::config::Version;
        let other = cat_id("SEC", "host-socket-closed");
        let mut found = inputs(
            &[
                ("scripts/host/h/sensor-a.sh", false),
                ("scripts/host/h/sensor-b.sh", true),
            ],
            true,
            &[("scripts/host/h/test-sensor-b.sh", other.as_str())],
        );
        for release in [Some(HOST_ADAPTERS), None] {
            found.release = release;
            assert_eq!(
                reasons(&found),
                [
                    ("absent", "scripts/host/h/sensor-a.sh".to_owned()),
                    ("uncited", "scripts/host/h/test-sensor-b.sh".to_owned()),
                ],
                "{release:?}"
            );
        }
        assert_eq!(
            check(&found)[0].message,
            format!(
                "has no self-test scripts/host/h/test-sensor-a.sh — each sensor has one that \
                 cites {CHECKS_ADR}"
            )
        );
        // Before v0.14.2, the sensor runs after it.
        found.release = Some(Version(0, 14, 1));
        assert_eq!(
            check(&found)[0].message,
            format!(
                "has no self-test scripts/host/h/test-sensor-a.sh — each sensor runs after one \
                 that cites {CHECKS_ADR}"
            )
        );
        found.release = Some(Version(0, 13, 0));
        assert!(reasons(&found).is_empty());
        found.sensors.checks_adr = false;
        assert!(reasons(&found).is_empty());
        found.release = None;
        assert_eq!(
            reasons(&found),
            [("adr", format!("docs/adr/{CHECKS_ADR}.md"))]
        );
    }

    // From v0.13.0 on a self-test cites the ADR on the checks by a marker that joins it by `and`.
    #[test]
    fn from_v0_13_0_a_self_test_cites_by_and() {
        use crate::config::Version;
        let both = format!("G-1 and {CHECKS_ADR}");
        let mut found = inputs(
            &[("scripts/sensor-a.sh", true)],
            true,
            &[("scripts/test-sensor-a.sh", both.as_str())],
        );
        found.release = Some(Version(0, 13, 0));
        assert!(reasons(&found).is_empty());
        found.release = Some(Version(0, 12, 3));
        assert_eq!(
            reasons(&found),
            [("uncited", "scripts/test-sensor-a.sh".to_owned())]
        );
    }

    /// From v0.13.0 the line after a marker split by a comma is read, so a space of a UTF-8 locale
    /// there is not decided; a tree of v0.12.3 reads no such line.
    #[test]
    fn from_v0_13_0_a_space_after_a_split_marker_is_not_decided() {
        use crate::config::Version;
        let text = format!("# {}#\u{3000}Q-1\n", mark("G-1,"));
        let mut found = inputs(&[("scripts/sensor-a.sh", true)], true, &[]);
        found
            .markers
            .insert("scripts/test-sensor-a.sh".to_owned(), text.into_bytes());
        found.release = Some(Version(0, 13, 0));
        assert!((RULE.check)(&found).refusal.is_some());
        found.release = Some(Version(0, 12, 3));
        assert_eq!((RULE.check)(&found).refusal, None);
    }
}
