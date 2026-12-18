//! The expected reports come from the template's `scripts/sensor-rule-load.sh` of v0.13.2 under
//! `LC_ALL=C`, run on trees whose binding ADRs sensor is a stub that prints the given bytes.

use super::*;

fn skill(name: &[u8], text: &[u8]) -> Skill {
    Skill {
        name: name.to_vec(),
        text: text.to_vec(),
    }
}

#[test]
fn the_start_counts_agents_md_and_the_binding_report_without_its_nul_bytes() {
    assert_eq!(
        report(None, b"", &[]).unwrap(),
        b"Rule load sensor: a session starts from 0 words: AGENTS.md 0, the binding ADRs sensor \
          0.\n"
    );
    // The bash's command substitution drops each NUL byte, which `wc -w` would count as a word.
    assert_eq!(
        report(Some(b"one two\n"), b"x \0 y z\0w\n", &[]).unwrap(),
        b"Rule load sensor: a session starts from 5 words: AGENTS.md 2, the binding ADRs sensor \
          3.\n"
    );
}

#[test]
fn the_skills_are_listed_largest_first_a_tie_by_the_name_from_the_last_byte_value() {
    let skills = [
        skill(b"B", b"p q\n"),
        skill(b"a", b"one two\n"),
        skill(b"ab", b"r s\n"),
        skill(b"b", b"x y\n"),
        skill(b"empty", b""),
        skill(
            b"zz",
            b"one two three four five six seven eight nine ten eleven\n",
        ),
    ];
    assert_eq!(
        String::from_utf8(report(Some(b"w\n"), b"a b c\n", &skills).unwrap()).unwrap(),
        "Rule load sensor: a session starts from 4 words: AGENTS.md 1, the binding ADRs sensor 3.\n  \
         - a skill adds: zz 11, b 2, ab 2, a 2, B 2, empty 0\n"
    );
    // A vertical tab is no byte awk splits a field at.
    let skills = [skill(b"c", b"one two\n"), skill(b"v\x0bt", b"one\n")];
    assert_eq!(
        report(None, b"b\n", &skills).unwrap(),
        b"Rule load sensor: a session starts from 1 words: AGENTS.md 0, the binding ADRs sensor \
          1.\n  - a skill adds: c 2, v\x0bt 1\n"
    );
}

/// The bash's awk prints the first field of a name that holds a blank, `a` of `a b`.
#[test]
fn a_skill_whose_name_awk_splits_is_not_decided() {
    for name in [&b"a b"[..], b"a\tb", b"a\nb", b" a"] {
        let refusal = report(None, b"b\n", &[skill(name, b"one\n")]).unwrap_err();
        assert_eq!((refusal.sensor, refusal.reason), ("rule-load", "name"));
    }
}

/// Whatever reason the port of the binding ADRs sensor refuses with, the sensor exits 2 with its
/// own key, the port's in its message.
#[test]
fn every_refusal_of_the_binding_port_is_the_key_binding() {
    for reason in super::super::binding_adrs::SENSOR.reasons {
        let port = Refusal {
            sensor: "binding-adrs",
            reason,
            message: "why".to_owned(),
        };
        let refusal = binding_refused(&port);
        assert_eq!((refusal.sensor, refusal.reason), ("rule-load", BINDING));
        let shown = refusal.to_string();
        assert!(
            shown.contains(&format!("[sense/binding-adrs:{reason}]")),
            "{shown}"
        );
        assert!(shown.ends_with("[sense/rule-load:binding]"), "{shown}");
    }
}
