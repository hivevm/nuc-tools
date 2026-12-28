//! The rule `github/opens-no-issue` of the template's `scripts/host/github/check-github.sh`: while
//! `TEMPLATE-SETUP.md` exists, no text file under `.github/` opens an issue on its own
//! (NUC-template-learns-from-projects §4), in the forms of the template's `scripts/lib/issue.sh`,
//! which `docs/opens-no-issue` reads in the scripts, hooks, and skills. After the setup the files
//! are the project's, and the rule reads none.

use super::{EARLIEST, Input, Inputs, Rule};
use crate::finding::Finding;
use crate::issue::{commands, opener};

pub const RULE_ID: &str = "github/opens-no-issue";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["cli", "api", "graphql", "http", "script"],
    explain: "While TEMPLATE-SETUP.md exists, no text file of the template under .github/, such as \
              a workflow or an action, opens an issue on its own: by 'gh issue create', a POST to \
              the issues endpoint through 'gh api', curl, or wget, the GraphQL mutation \
              createIssue, or a script or action that creates one. Only a human sends a finding \
              about the template, and no file of the template sends anything. A command continued \
              over lines is read as one, and a comment line is not read. A tree without .github/ \
              reports nothing.",
    decides: &["NUC-template-learns-from-projects §4"],
    reads: &[Input::TextFiles, Input::SetupFile],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// Whether the bash lists the path, as `git ls-files -- .github` lists it: `.github` itself or a
/// path below it.
fn is_read(path: &str) -> bool {
    path == ".github" || path.starts_with(".github/")
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    if !inputs.setup_file {
        return Vec::new();
    }
    let mut found = Vec::new();
    for (path, text) in &inputs.text_files {
        if !is_read(path) {
            continue;
        }
        for (line, reason) in commands(text) {
            found.push(opener(RULE_ID, path, line, reason));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a tree without `.github/`, the rule has no file to read and reports nothing, though a
    /// file elsewhere holds a mutation.
    /// Verifies: API-tree-without-adapter-reports-nothing
    #[test]
    fn a_tree_without_the_adapter_opens_no_issue() {
        let inputs = Inputs {
            setup_file: true,
            text_files: [(
                "ci/other-host.yml",
                "mutation { createIssue (input: {}) }\n",
            )]
            .map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
            .into(),
            ..Inputs::default()
        };
        assert!(check(&inputs).is_empty());
    }

    /// The GraphQL mutation and a POST by curl under `.github/` end in their keys.
    #[test]
    fn a_mutation_and_a_post_by_curl_end_in_their_keys() {
        let inputs = Inputs {
            setup_file: true,
            text_files: [
                (".github/a.yml", "mutation { createIssue (input: {}) }\n"),
                (
                    ".github/b.yml",
                    "curl -d '{}' https://api.github.com/repos/o/r/issues\n",
                ),
            ]
            .map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
            .into(),
            ..Inputs::default()
        };
        let keys: Vec<String> = check(&inputs)
            .into_iter()
            .map(|f| format!("{}:{}", f.rule, f.reason))
            .collect();
        assert_eq!(
            keys,
            [
                "github/opens-no-issue:graphql",
                "github/opens-no-issue:http"
            ]
        );
    }

    /// The file, line, and key of each finding on a tree with the files.
    fn found(setup: bool) -> Vec<String> {
        let inputs = Inputs {
            setup_file: setup,
            text_files: [
                (".github/actions/send/action.yml", "runs:\n  steps:\n    - run: gh api repos/o/r/issues -f title=x\n"),
                (".github/workflows/a.yml", "jobs:\n  a:\n    steps:\n      - uses: peter-evans/create-issue-from-file@v5\n"),
                (".githubx/a.yml", "gh issue create\n"),
                ("scripts/a.sh", "gh issue create\n"),
            ]
            .map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
            .into(),
            ..Inputs::default()
        };
        check(&inputs)
            .into_iter()
            .map(|f| format!("{}:{} {}:{}", f.file, f.line.unwrap_or(0), f.rule, f.reason))
            .collect()
    }

    /// An issue opener in a workflow and an action of the template, read while the setup runs, at
    /// the lines and with the keys the template's bash names; a file outside `.github/` is
    /// `docs/opens-no-issue`'s, and a tree done with its setup reports nothing.
    #[test]
    fn an_opener_under_github_fails_while_the_setup_runs() {
        let want = [
            ".github/actions/send/action.yml:3 github/opens-no-issue:api",
            ".github/workflows/a.yml:4 github/opens-no-issue:script",
        ];
        assert_eq!(found(true), want);
        assert_eq!(found(false), Vec::<String>::new());
    }

    /// `.github` itself, where it is a file, is a path `git ls-files -- .github` lists, and the
    /// bash reads it; `.githubx` is none.
    #[test]
    fn a_file_named_github_is_read_and_a_longer_name_is_not() {
        let inputs = Inputs {
            setup_file: true,
            text_files: [
                (".github", "gh issue create\n"),
                (".githubx", "gh issue create\n"),
            ]
            .map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
            .into(),
            ..Inputs::default()
        };
        let found: Vec<String> = check(&inputs)
            .into_iter()
            .map(|f| format!("{}:{} {}", f.file, f.line.unwrap_or(0), f.reason))
            .collect();
        assert_eq!(found, [".github:1 cli"]);
    }
}
