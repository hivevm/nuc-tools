//! The rule `devcontainer/nuc` of the template's `scripts/check-devcontainer.sh` from release
//! v0.12.0 on: `.devcontainer/devcontainer.json` adds the Feature `ghcr.io/hivevm/features/nuc`,
//! on any tag, which installs the `nuc` the git hooks hand their work to (NUC-hooks-run-nuc §4).
//! `devcontainer/lock` holds its tag and its lock as any Feature's. From v0.13.3 on, the version
//! the lock pins for the Feature, which names the release of `nuc` it installs, is an X.Y.Z no
//! older than the minimum of `nuc.toml` (§3). A tree of an earlier release than v0.12.0 has no such
//! check.

use super::{HOOK_PINS, Input, Inputs, LOCKED_NUC, Outcome, READABLE_JSON, Rule};
use crate::config::Version;
use crate::devcontainer::{self, CONFIG, LOCK};
use crate::finding::Finding;

pub const RULE_ID: &str = "devcontainer/nuc";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["absent", "unversioned", "outdated"],
    explain: "The Dev Container adds the Feature ghcr.io/hivevm/features/nuc, on any tag: the git \
              hooks hand their work to nuc. devcontainer/lock holds its tag and its lock. From \
              template release v0.12.0 on. From v0.13.3 on, the version the lock pins for the \
              Feature, which names the release of nuc it installs, is no older than the minimum \
              of nuc.toml: a container rebuilt from a lock behind it installs a nuc every hook \
              refuses.",
    reads: &[
        Input::Devcontainer,
        Input::DevcontainerLock,
        Input::Toml,
        Input::Release,
    ],
    since: HOOK_PINS,
    check,
};

/// The Feature that installs `nuc`, without its tag.
const FEATURE: &str = "ghcr.io/hivevm/features/nuc";

fn finding(reason: &'static str, file: &str, message: String) -> Outcome {
    vec![Finding {
        rule: RULE_ID,
        reason,
        file: file.to_owned(),
        line: None,
        message,
    }]
    .into()
}

/// Whether the text is an X.Y.Z, as `^([0-9]+)\.([0-9]+)\.([0-9]+)$` matches it.
fn three_numbers(text: &[u8]) -> bool {
    let parts: Vec<&[u8]> = text.split(|&b| b == b'.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.iter().all(u8::is_ascii_digit))
}

/// The version the lock pins for the Feature `id` against the minimum of `nuc.toml`. A tree without
/// `nuc.toml`, and a lock that is absent, unreadable, or without the entry, fail another rule.
fn locked(inputs: &Inputs, id: &[u8]) -> Outcome {
    let (Some(toml), Some(lock)) = (&inputs.toml, devcontainer::lock(inputs)) else {
        return Outcome::default();
    };
    if !devcontainer::feature_ids(lock).iter().any(|l| l == id) {
        return Outcome::default();
    }
    let version = devcontainer::locked_version(lock, id);
    let text = devcontainer::spelled(&version);
    if !three_numbers(&version) {
        return finding(
            "unversioned",
            LOCK,
            format!(
                "its entry for '{}' names no version X.Y.Z — the version names the release of nuc \
                 the Feature installs, which the minimum of nuc.toml bounds; regenerate the lock \
                 (NUC-hooks-run-nuc \u{a7}3, \u{a7}4)",
                devcontainer::spelled(id)
            ),
        );
    }
    // The bash compares each part in base 10 in its signed 64-bit arithmetic, which wraps past
    // 2^63 - 1.
    let wraps = |v: &Version| {
        [v.0, v.1, v.2]
            .iter()
            .any(|&part| i64::try_from(part).is_err())
    };
    let Some(pinned) = Version::parse(&text).filter(|v| !wraps(v)) else {
        return Outcome {
            refusal: Some(format!(
                "{LOCK}: the version {text} of the nuc Feature has a part past 2^63 - 1, which \
                 the bash's arithmetic wraps — not decided"
            )),
            ..Outcome::default()
        };
    };
    if pinned < toml.minimum {
        return finding(
            "outdated",
            LOCK,
            format!(
                "pins the nuc Feature at {text}, older than the minimum {} of nuc.toml — a \
                 container rebuilt from it installs a nuc every hook refuses; move the lock with \
                 the minimum (NUC-hooks-run-nuc \u{a7}3, \u{a7}4)",
                toml.minimum_text
            ),
        );
    }
    Outcome::default()
}

fn check(inputs: &Inputs) -> Outcome {
    let Some(config) = devcontainer::config(inputs) else {
        return Outcome::default();
    };
    if !devcontainer::binds(inputs) || !inputs.carries_at_least(RULE.since) {
        return Outcome::default();
    }
    let tagged = format!("{FEATURE}:");
    // The last one, as the loop of the bash leaves it.
    let added = devcontainer::feature_ids(config)
        .into_iter()
        .rfind(|id| id == FEATURE.as_bytes() || id.starts_with(tagged.as_bytes()));
    if let Some(id) = added {
        return if inputs.carries_at_least(LOCKED_NUC) {
            locked(inputs, &id)
        } else {
            Outcome::default()
        };
    }
    let without = if inputs.carries_at_least(READABLE_JSON) {
        "without it they run no check and only guard main (NUC-hooks-run-nuc \u{a7}4, \u{a7}7)"
    } else {
        "a hook without it refuses (NUC-hooks-run-nuc \u{a7}4)"
    };
    finding(
        "absent",
        CONFIG,
        format!(
            "adds no Feature '{FEATURE}' — the git hooks hand their work to nuc, and {without}"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devcontainer::fixture::{NUC, Tree};

    fn keys(tree: &Tree) -> Vec<String> {
        check(&tree.inputs())
            .findings
            .into_iter()
            .map(|f| format!("{}: {} [{}]", f.file, f.message, f.reason))
            .collect()
    }

    #[test]
    fn a_dev_container_without_the_nuc_feature_is_absent_from_v0_12_0_on() {
        // check-devcontainer.txt: a Dev Container without the nuc Feature the git hooks need
        let mut tree = Tree::base();
        assert!(keys(&tree).is_empty());
        tree.nuc = None;
        tree.config();
        assert_eq!(
            keys(&tree),
            [
                ".devcontainer/devcontainer.json: adds no Feature 'ghcr.io/hivevm/features/nuc' — \
              the git hooks hand their work to nuc, and without it they run no check and only \
              guard main (NUC-hooks-run-nuc \u{a7}4, \u{a7}7) [absent]"
            ]
        );
        tree.release = Some(LOCKED_NUC);
        assert_eq!(
            keys(&tree),
            [
                ".devcontainer/devcontainer.json: adds no Feature 'ghcr.io/hivevm/features/nuc' — \
              the git hooks hand their work to nuc, and a hook without it refuses \
              (NUC-hooks-run-nuc \u{a7}4) [absent]"
            ]
        );
        tree.release = Some(Version(0, 11, 1));
        assert!(keys(&tree).is_empty());
    }

    /// The findings on the base whose lock entry of nuc holds `fields`, beside a `nuc.toml` with
    /// the minimum, at the release.
    fn locked_at(fields: &str, minimum: &str, release: Version) -> Vec<String> {
        let mut tree = Tree::base();
        tree.files.lock =
            Some(format!("{{ \"features\": {{\n\"{NUC}\": {{ {fields} }} }} }}\n").into_bytes());
        let mut inputs = tree.inputs();
        inputs.release = Some(release);
        let toml = format!("minimum = \"{minimum}\"\nrules = []\n");
        inputs.toml = Some(
            crate::config::read(&toml, Version(u64::MAX, 0, 0)).expect("nuc reads the nuc.toml"),
        );
        check(&inputs)
            .findings
            .into_iter()
            .map(|f| format!("{}: {} [{}]", f.file, f.message, f.reason))
            .collect()
    }

    #[test]
    fn the_lock_pins_nuc_no_older_than_the_minimum_from_v0_13_3_on() {
        let at = |version: &str, minimum: &str| {
            locked_at(
                &format!("\"version\": \"{version}\", \"resolved\": \"x\""),
                minimum,
                LOCKED_NUC,
            )
        };
        assert_eq!(
            at("0.2.2", "0.4.0"),
            [
                ".devcontainer/devcontainer-lock.json: pins the nuc Feature at 0.2.2, older than \
              the minimum 0.4.0 of nuc.toml — a container rebuilt from it installs a nuc every \
              hook refuses; move the lock with the minimum (NUC-hooks-run-nuc \u{a7}3, \u{a7}4) \
              [outdated]"
            ]
        );
        // check-devcontainer.txt: versions compare by number, so 0.10.0 is newer than 0.9.0
        // check-devcontainer.txt: 0.9.0 is older than a minimum of 0.10.0
        assert!(at("0.10.0", "0.9.0").is_empty());
        assert_eq!(at("0.9.0", "0.10.0").len(), 1);
        assert!(at("0.4.0", "0.4.0").is_empty());
        let before = locked_at("\"version\": \"0.2.2\"", "0.4.0", Version(0, 13, 2));
        assert!(before.is_empty());
    }

    #[test]
    fn a_lock_entry_without_a_version_of_three_numbers_is_unversioned() {
        for fields in [
            "\"resolved\": \"x\"",
            "\"version\": \"0.4\"",
            "\"version\": \"\"",
            "\"version\": \"0..1\"",
            "\"version\": \"0.4.x\"",
        ] {
            let found = locked_at(fields, "0.4.0", LOCKED_NUC);
            assert_eq!(
                found,
                [format!(
                    ".devcontainer/devcontainer-lock.json: its entry for '{NUC}' names no version \
                     X.Y.Z — the version names the release of nuc the Feature installs, which the \
                     minimum of nuc.toml bounds; regenerate the lock (NUC-hooks-run-nuc \u{a7}3, \
                     \u{a7}4) [unversioned]"
                )],
                "{fields}"
            );
        }
        // The last version of the entry counts, as sed's greedy pattern takes it.
        let twice = "\"version\": \"0.1.0\", \"version\" : \"0.5.0\"";
        assert!(locked_at(twice, "0.4.0", LOCKED_NUC).is_empty());
    }

    #[test]
    fn a_locked_version_the_bash_wraps_is_not_decided() {
        let checked = |version: &str| {
            let mut tree = Tree::base();
            let text =
                format!("{{ \"features\": {{ \"{NUC}\": {{ \"version\": \"{version}\" }} }} }}");
            tree.files.lock = Some(text.into_bytes());
            let mut inputs = tree.inputs();
            inputs.toml = Some(
                crate::config::read("minimum = \"0.4.0\"\nrules = []\n", Version(1, 0, 0))
                    .expect("nuc reads the nuc.toml"),
            );
            check(&inputs)
        };
        // The bash reads 2^63 as below 0, so it finds the first of them outdated.
        for wrapped in ["9223372036854775808.0.0", "0.4.18446744073709551616"] {
            let refusal = checked(wrapped).refusal;
            assert!(
                refusal.is_some_and(|r| r.contains("past 2^63 - 1")),
                "{wrapped}"
            );
        }
        let outcome = checked("9223372036854775807.0.0");
        assert!(outcome.refusal.is_none() && outcome.findings.is_empty());
    }

    #[test]
    fn the_nuc_feature_on_any_tag_or_none_counts_as_added() {
        // check-devcontainer.txt: the nuc Feature on another major tag
        // check-devcontainer.txt: the nuc Feature on a full version still counts as added
        for id in [
            "ghcr.io/hivevm/features/nuc:1",
            "ghcr.io/hivevm/features/nuc:0.2.2",
            "ghcr.io/hivevm/features/nuc",
        ] {
            let mut tree = Tree::base();
            tree.nuc = Some(id.to_owned());
            tree.config();
            assert!(keys(&tree).is_empty(), "{id}");
        }
        let mut tree = Tree::base();
        tree.nuc = Some("ghcr.io/hivevm/features/nucleus:1".to_owned());
        tree.config();
        assert_eq!(keys(&tree).len(), 1);
    }
}
