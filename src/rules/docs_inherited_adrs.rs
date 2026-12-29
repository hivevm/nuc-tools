//! Check 12 of the template's `scripts/check-docs.sh` before v0.9.0: once `TEMPLATE-SETUP.md` was
//! gone, every ADR in force that named the NUC maintainer as a decider also named one of the
//! project.
//! The bash of v0.9.0 dropped the check with the numbered record, so the rule reports nothing on
//! every release `nuc` decides; its ID stays known, since the `nuc.toml` of template release
//! v0.12.0 lists it (API-toml-minimum-rules-workflows).

use super::{EARLIEST, Outcome, Rule};

pub const RULE_ID: &str = "docs/inherited-adrs";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["undecided", "proposed"],
    explain: "Once TEMPLATE-SETUP.md is gone, every ADR in force whose '**Deciders:**' field \
              names the NUC maintainer also names a decider of this project and is not \
              proposed. An inherited ADR binds a derived project once its own maintainer has \
              added their name and accepted it, or it is superseded: an inherited ADR nobody \
              here decided is a rule nobody decided. While the setup file exists the decision \
              is pending by design. \
              Template release v0.9.0 dropped the check with the numbered record, so the \
              rule reports nothing on every release nuc decides; it stays known, since the \
              nuc.toml of v0.12.0 lists it.",
    decides: &[],
    reads: &[],
    since: EARLIEST,
    check: |_| Outcome::default(),
};
