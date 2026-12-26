//! Check 9 of the template's `scripts/check-docs.sh`, which held `scripts/check-all.sh` to the
//! scripts under `scripts/`. Every tree the floor keeps has no runner: the list `nuc` carries runs
//! its checks, and nothing is left to compare (API-rules-read-list-without-scripts §2,
//! API-releases-from-v0-15-0 §1). The rule stays known by its ID, so that each `nuc.toml` that
//! names it still reads, and reports nothing.

use super::{EARLIEST, Inputs, Rule};
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/check-lists";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    // The rule reports none of its reasons on a tree the floor keeps: they stay known, since a
    // key stays once listed.
    reasons: &[
        "absent",
        "runless",
        "orphan",
        "extra",
        "gate",
        "inline",
        "jobless",
        "matrix",
        "nomatrix",
        "nonworkflow",
        "ungated",
        "unnamed",
        "unreported",
        "unrun",
    ],
    explain: "On a tree without the runner, as every template release from v0.15.0 ships it, \
              the list nuc carries runs the checks, and the rule holds nothing there: it reports \
              nothing. Up to the runner, scripts/check-all.sh ran every script under scripts/, \
              and the rule held the runner to them. It stays known by its ID, so that each \
              nuc.toml that names it still reads.",
    reads: &[],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// Nothing: the list `nuc` carries runs the checks of every tree the floor keeps
/// (API-rules-read-list-without-scripts §2).
fn check(_: &Inputs) -> Vec<Finding> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rule reports nothing, whatever the tree holds.
    /// Verifies: API-rules-read-list-without-scripts API-releases-from-v0-15-0
    #[test]
    fn a_tree_the_floor_keeps_reports_nothing() {
        assert_eq!(check(&Inputs::default()), Vec::<Finding>::new());
    }
}
