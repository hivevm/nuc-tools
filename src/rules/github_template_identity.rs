//! The rule `github/template-identity` of the template's `scripts/host/github/check-github.sh`:
//! once `TEMPLATE-SETUP.md` is gone, `.github/CODEOWNERS` has an active rule and
//! no longer its TODO, and the issue template of findings about the template, whose findings go to
//! the template's repository, is gone. A file that does not exist has nothing to check.

use super::{EARLIEST, Input, Inputs, Rule};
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
              the template, not the project. A tree without .github/ reports nothing.",
    decides: &["NUC-template-learns-from-projects §6"],
    reads: &[Input::SetupFile, Input::Identity],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

fn check(inputs: &Inputs) -> Vec<Finding> {
    if inputs.setup_file {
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

    /// On a tree without `.github/`, there is no file of the identity to check, and the rule
    /// reports nothing.
    /// Verifies: API-tree-without-adapter-reports-nothing
    #[test]
    fn a_tree_without_the_adapter_has_no_identity_to_check() {
        assert!(keys(&[], false).is_empty());
    }

    /// The file and the key of each finding on a tree with the files.
    fn keys(files: &[(&str, &str)], setup: bool) -> Vec<String> {
        let inputs = Inputs {
            setup_file: setup,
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
    /// template of findings, fails with the keys the template's bash names; a tree in setup and one
    /// done pass.
    #[test]
    fn the_code_owners_and_the_finding_form_fail_after_setup() {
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
        assert_eq!(keys(&files, false), want);
        assert_eq!(keys(&files, true), Vec::<String>::new());
        assert_eq!(
            keys(&[(".github/CODEOWNERS", "# owners\n\n* @someone\n")], false),
            Vec::<String>::new()
        );
        assert_eq!(
            keys(
                &[(
                    ".github/CODEOWNERS",
                    "# TODO: add a code owner\n/docs/ @someone\n"
                )],
                false
            ),
            [".github/CODEOWNERS github/template-identity:instruction"]
        );
    }
}
