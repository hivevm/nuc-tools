//! Check 2 of the template's `scripts/check-docs.sh` before v0.9.0: the numbered ADR files ran
//! 0001..N without gaps, and a draft's slug and heading followed its file name.
//! The bash of v0.9.0 dropped the check with the numbered record, so the rule reports nothing on
//! every release `nuc` decides; its ID stays known, since the `nuc.toml` of template release
//! v0.12.0 lists it (API-toml-minimum-rules-workflows).

use super::{EARLIEST, Outcome, Rule};

pub const RULE_ID: &str = "docs/adr-numbering";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["gap", "heading", "form"],
    explain: "The ADR files run 0001..N without gaps, and each file's '# ADR-NNNN' heading \
              matches its file name. A draft stands outside the count: its slug is lower case \
              letters and digits joined by single hyphens, and its heading reads \
              '# ADR-draft-<slug>' for the file 'draft-<slug>.md'. Superseded ADRs stay on disk, \
              so a gap can only mean a deleted ADR or a botched rename. \
              Template release v0.9.0 dropped the check with the numbered record, so the \
              rule reports nothing on every release nuc decides; it stays known, since the \
              nuc.toml of v0.12.0 lists it.",
    decides: &[],
    reads: &[],
    since: EARLIEST,
    check: |_| Outcome::default(),
};
