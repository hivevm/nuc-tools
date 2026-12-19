//! The rule `github/template-identity` of the template's `scripts/host/github/check-github.sh`,
//! from v0.13.1 on: once `TEMPLATE-SETUP.md` is gone, `.github/CODEOWNERS` has an active rule and
//! no longer its TODO, and the issue template of findings about the template, whose findings go to
//! the template's repository, is gone. A file that does not exist has nothing to check. Before
//! v0.13.1 the rule `docs/template-identity` held both, and this rule reports nothing; the reading
//! is that rule's, which the bash moved here unchanged.

use super::{HOST_ADAPTERS, Input, Inputs, Rule};
use crate::finding::Finding;
use crate::identity::{code_owners, finding_form};

pub const RULE_ID: &str = "github/template-identity";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["instruction", "codeowners", "finding"],
    explain: "Once TEMPLATE-SETUP.md is gone, .github/CODEOWNERS has an active rule and no longer \
              the TODO that asks for a code owner, and the template's issue template for findings \
              about itself, .github/ISSUE_TEMPLATE/template-finding.md, is gone, since a finding \
              goes to the template's repository. A placeholder that survives the setup describes \
              the template, not the project. From template release v0.13.1 on; before, \
              docs/template-identity held both.",
    reads: &[Input::SetupFile, Input::Identity, Input::Release],
    since: HOST_ADAPTERS,
    check: |inputs| check(inputs).into(),
};

fn check(inputs: &Inputs) -> Vec<Finding> {
    if inputs.setup_file || !inputs.carries_at_least(RULE.since) {
        return Vec::new();
    }
    let mut found = code_owners(RULE_ID, &inputs.identity);
    found.extend(finding_form(RULE_ID, &inputs.identity));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::FINDING_FORM;

    /// The file and the key of each finding on a tree of `release` with the files.
    fn keys(
        files: &[(&str, &str)],
        setup: bool,
        release: Option<crate::config::Version>,
    ) -> Vec<String> {
        let inputs = Inputs {
            setup_file: setup,
            release,
            identity: files
                .iter()
                .map(|(p, t)| ((*p).to_owned(), t.as_bytes().to_vec()))
                .collect(),
            ..Inputs::default()
        };
        check(&inputs)
            .into_iter()
            .map(|f| format!("{} {}:{}", f.file, f.rule, f.reason))
            .collect()
    }

    /// A set-up tree with the TODO in `.github/CODEOWNERS` and no active rule, and the issue
    /// template of findings, fails with the keys the template's bash of v0.13.1 names; a tree in
    /// setup, one of v0.13.0, and one done pass.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn the_code_owners_and_the_finding_form_fail_after_setup_from_v0_13_1() {
        let files = [
            (
                ".github/CODEOWNERS",
                "# TODO: add a code owner and uncomment the rules.\n# /docs/ @owner\n",
            ),
            (FINDING_FORM, "---\n"),
        ];
        let want = [
            ".github/CODEOWNERS github/template-identity:instruction",
            ".github/CODEOWNERS github/template-identity:codeowners",
            ".github/ISSUE_TEMPLATE/template-finding.md github/template-identity:finding",
        ];
        assert_eq!(keys(&files, false, Some(HOST_ADAPTERS)), want);
        assert_eq!(keys(&files, false, None), want);
        assert_eq!(
            keys(&files, true, Some(HOST_ADAPTERS)),
            Vec::<String>::new()
        );
        assert_eq!(
            keys(&files, false, Some(crate::rules::CHECK_TABLES)),
            Vec::<String>::new()
        );
        assert_eq!(
            keys(
                &[(".github/CODEOWNERS", "# owners\n\n* @someone\n")],
                false,
                None
            ),
            Vec::<String>::new()
        );
        assert_eq!(
            keys(
                &[(
                    ".github/CODEOWNERS",
                    "# TODO: add a code owner\n/docs/ @someone\n"
                )],
                false,
                None
            ),
            [".github/CODEOWNERS github/template-identity:instruction"]
        );
    }
}
