//! Check 16 of the template's `scripts/check-docs.sh` before v0.9.0: a change that landed on
//! `main` carried no draft ADR.
//! The bash of v0.9.0 dropped the check with the numbered record, so the rule reports nothing on
//! every release `nuc` decides; its ID stays known, since the `nuc.toml` of template release
//! v0.12.0 lists it (API-releases-decided-new-hooks-off).

use super::{EARLIEST, Outcome, Rule};

pub const RULE_ID: &str = "docs/no-draft-on-main";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["draft"],
    explain: "A change that lands on main carries no draft ADR: a draft takes its number on the \
              branch whose pull request brings it there, by scripts/number-adrs.sh. The branch a \
              change lands on is the one CI names: the base of a pull request, else the branch a \
              push runs on. A draft pull request passes, since it tests a feat/ branch still \
              under rework, and so does a run outside CI, where nothing names the branch. \
              Template release v0.9.0 dropped the check with the numbered record, so the \
              rule reports nothing on every release nuc decides; it stays known, since the \
              nuc.toml of v0.12.0 lists it.",
    reads: &[],
    since: EARLIEST,
    check: |_| Outcome::default(),
};
