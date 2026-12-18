//! The template's files under `.github/` that the setup changes, as the rules
//! `docs/template-identity`, before v0.13.1, and `github/template-identity`, from then on, read
//! them, shared here, beside them, so that no rule module calls another: the code owners, whose
//! rules the setup activates, and the issue template of findings about the template, which the
//! setup deletes.

use crate::bash::{awk_lines, is_space};
use crate::finding::Finding;

/// The code owners, whose rules the setup activates.
pub const CODEOWNERS: &str = ".github/CODEOWNERS";

/// The template's issue template for findings about itself, which a derived project deletes
/// (NUC-template-learns-from-projects §6); the shell tests it as `-f` does and reads none of it.
pub const FINDING_FORM: &str = ".github/ISSUE_TEMPLATE/template-finding.md";

/// The code owners after the setup, a finding of `rule`, `docs/template-identity` before v0.13.1
/// and `github/template-identity` from then on: the instruction to add one still there, and no
/// active rule, where `.github/CODEOWNERS` is a file.
pub fn code_owners(
    rule: &'static str,
    identity: &std::collections::BTreeMap<String, Vec<u8>>,
) -> Vec<Finding> {
    let mut found = Vec::new();
    let Some(text) = identity.get(CODEOWNERS) else {
        return found;
    };
    let lines = awk_lines(text);
    let mut report = |reason: &'static str, message: &str| {
        found.push(Finding {
            rule,
            reason,
            file: CODEOWNERS.to_owned(),
            line: None,
            message: message.to_owned(),
        });
    };
    if lines
        .iter()
        .any(|l| l.starts_with(b"# TODO: add a code owner"))
    {
        report(
            "instruction",
            "the instruction to add a code owner is still there; remove it once the rules are \
             active",
        );
    }
    if !lines
        .iter()
        .any(|l| l.first().is_some_and(|&b| b != b'#' && !is_space(b)))
    {
        report(
            "codeowners",
            "no active rule; name the code owner and uncomment the two rules",
        );
    }
    found
}

/// The issue template of findings about the template after the setup, a finding of `rule`, as
/// [`code_owners`] has it, where it is a file.
pub fn finding_form(
    rule: &'static str,
    identity: &std::collections::BTreeMap<String, Vec<u8>>,
) -> Option<Finding> {
    identity.contains_key(FINDING_FORM).then(|| Finding {
        rule,
        reason: "finding",
        file: FINDING_FORM.to_owned(),
        line: None,
        message: "the template's form for findings about itself is still here; delete it, since a \
                  finding goes to the template's repository (NUC-template-learns-from-projects §6)"
            .to_owned(),
    })
}
