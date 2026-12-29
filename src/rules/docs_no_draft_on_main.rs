//! Check 16 of the template's `scripts/check-docs.sh` before v0.9.0: a change that landed on
//! `main` carried no draft ADR.
//! The bash of v0.9.0 dropped the check with the numbered record, so the rule reports nothing on
//! every release `nuc` decides; its ID stays known, since the `nuc.toml` of template release
//! v0.12.0 lists it (API-toml-minimum-rules-workflows).

use super::{EARLIEST, Outcome, Rule};

pub const RULE_ID: &str = "docs/no-draft-on-main";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["draft"],
    explain: "The rule reports nothing on every release nuc decides: template release v0.9.0 \
              dropped the check with the numbered record, and the rule stays known, since the \
              nuc.toml of v0.12.0 lists it. Up to then, a change that landed on main carried no \
              draft ADR: a draft took its number on the branch whose pull request brought it \
              there, by scripts/number-adrs.sh. The branch a change landed on was the one CI \
              named: the base of a pull request, else the branch a push ran on. A draft pull \
              request passed, since it tested a feat/ branch still under rework, and so did a run \
              outside CI, where nothing named the branch.",
    decides: &[],
    reads: &[],
    since: EARLIEST,
    check: |_| Outcome::default(),
};
