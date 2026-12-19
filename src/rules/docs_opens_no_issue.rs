//! The check `docs/opens-no-issue` of the template's `scripts/check-docs.sh`: while
//! `TEMPLATE-SETUP.md` exists, no file of the template under `scripts/`, `.githooks/`, `.github/`,
//! or `.agents/`, the fixture tables aside, opens an issue on its own
//! (NUC-template-learns-from-projects §4). From v0.13.1 on, the files under `.github/` are the
//! GitHub adapter's, which the rule does not read, and neither the fixture tables of a host's
//! subdirectory of `scripts/`. The forms, which it shares with `github/opens-no-issue`, stand in
//! `src/issue.rs`.

use super::{EARLIEST, HOST_ADAPTERS, Input, Inputs, Rule};
use crate::finding::Finding;
use crate::issue::{commands, opener};

pub const RULE_ID: &str = "docs/opens-no-issue";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["cli", "api", "graphql", "http", "script"],
    explain: "While TEMPLATE-SETUP.md exists, no script, hook, workflow, or skill of the template \
              opens an issue on its own: by 'gh issue create', a POST to the issues endpoint \
              through 'gh api', curl, or wget, the GraphQL mutation createIssue, or a script or \
              action that creates one. Only a human sends a finding about the template, and no \
              file of the template sends anything. A command continued over lines is read as \
              one, and a comment line is not read. From template release v0.13.1 on, the files \
              of the host adapter under .github/ are its check's, and a host's fixtures are not \
              read.",
    reads: &[Input::TextFiles, Input::SetupFile, Input::Release],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// Whether the bash reads the file: under `scripts/`, `.githooks/`, `.github/`, or `.agents/`, and
/// not under `scripts/fixtures/`; with `adapter`, from v0.13.1 on, not under `.github/` either, nor
/// under a `fixtures/` the case pattern `scripts/host/*/fixtures/*` matches, whose `*` matches a
/// `/` too.
fn is_read(path: &str, adapter: bool) -> bool {
    let dirs: &[&str] = if adapter {
        &["scripts/", ".githooks/", ".agents/"]
    } else {
        &["scripts/", ".githooks/", ".github/", ".agents/"]
    };
    let host_fixture = crate::host::below(path).is_some_and(|rest| rest.contains("/fixtures/"));
    !path.starts_with("scripts/fixtures/")
        && !(adapter && host_fixture)
        && dirs.iter().any(|dir| path.starts_with(dir))
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    if !inputs.setup_file {
        return Vec::new();
    }
    let adapter = inputs.carries_at_least(HOST_ADAPTERS);
    let mut found = Vec::new();
    for (path, text) in &inputs.text_files {
        if !is_read(path, adapter) {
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

    /// An issue opened by a script's library call, read while the setup runs, ends in its key.
    #[test]
    fn a_script_s_call_that_opens_an_issue_ends_in_its_key() {
        let inputs = Inputs {
            setup_file: true,
            text_files: [(
                "scripts/a.js".to_owned(),
                b"await github.rest.issues.create({})\n".to_vec(),
            )]
            .into(),
            ..Inputs::default()
        };
        let keys: Vec<String> = check(&inputs)
            .into_iter()
            .map(|f| format!("{}:{}", f.rule, f.reason))
            .collect();
        assert_eq!(keys, ["docs/opens-no-issue:script"]);
    }

    fn forms_of(text: &str) -> Vec<(usize, &'static str)> {
        commands(text.as_bytes())
    }

    #[test]
    fn each_form_of_opening_an_issue_is_named_as_the_awk_names_it() {
        assert_eq!(forms_of("gh issue create --title x\n"), [(1, "cli")]);
        assert_eq!(forms_of("x=$(gh  issue new)\n"), [(1, "cli")]);
        assert_eq!(
            forms_of("gh api repos/o/r/issues -f title=x\n"),
            [(1, "api")]
        );
        assert_eq!(
            forms_of("gh api --method POST repos/o/r/issues\n"),
            [(1, "api")]
        );
        assert_eq!(
            forms_of("gh api -X GET repos/o/r/issues -f state=open\n"),
            []
        );
        assert_eq!(
            forms_of("mutation { createIssue (input: {}) }\n"),
            [(1, "graphql")]
        );
        assert_eq!(
            forms_of("curl -d '{}' https://api.github.com/repos/o/r/issues\n"),
            [(1, "http")]
        );
        assert_eq!(
            forms_of("wget --post-data=x https://api.github.com/repos/o/r/issues\n"),
            [(1, "http")]
        );
        assert_eq!(
            forms_of("await github.rest.issues.create({})\n"),
            [(1, "script")]
        );
        assert_eq!(
            forms_of("      - uses: some/create-an-issue@v2\n"),
            [(1, "script")]
        );
    }

    #[test]
    fn a_continued_command_is_read_as_one_from_its_first_line() {
        assert_eq!(
            forms_of("echo\ncurl https://api.github.com/repos/o/r/issues \\\n  --data x\n"),
            [(2, "http")]
        );
        assert_eq!(forms_of("  # gh issue create\n"), []);
        assert_eq!(forms_of("gh issue \\\n# create\n"), []);
        assert_eq!(forms_of("x \\\n  # gh issue create\n"), [(1, "cli")]);
        assert_eq!(forms_of("gh issue create \\"), []);
    }

    #[test]
    fn a_word_beside_another_does_not_count() {
        assert_eq!(forms_of("my-gh issue create\n"), []);
        assert_eq!(forms_of("gh issue created\n"), []);
        assert_eq!(forms_of("xcreateIssue(\n"), []);
    }

    #[test]
    fn only_the_files_of_the_template_are_read_while_the_setup_runs() {
        let text = b"gh issue create\n".to_vec();
        let inputs = |setup| Inputs {
            setup_file: setup,
            release: Some(crate::rules::EARLIEST),
            text_files: [
                ("scripts/a.sh".to_owned(), text.clone()),
                ("scripts/fixtures/t.txt".to_owned(), text.clone()),
                (".agents/skills/s/SKILL.md".to_owned(), text.clone()),
                ("docs/x.md".to_owned(), text.clone()),
            ]
            .into(),
            ..Inputs::default()
        };
        let files: Vec<String> = check(&inputs(true)).into_iter().map(|f| f.file).collect();
        assert_eq!(files, [".agents/skills/s/SKILL.md", "scripts/a.sh"]);
        assert!(check(&inputs(false)).is_empty());
    }

    /// From v0.13.1 on, a file under `.github/` and a fixture of a host's subdirectory are not
    /// read; before, the first is and the second is a script's like any other.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn from_v0_13_1_the_adapter_s_files_and_a_host_s_fixtures_are_not_read() {
        let text = b"gh issue create\n".to_vec();
        let files = |release| {
            let inputs = Inputs {
                setup_file: true,
                release,
                text_files: [
                    ".github/workflows/a.yml",
                    "scripts/host/h/check-h.sh",
                    "scripts/host/h/fixtures/t.txt",
                    "scripts/host/h/lib/fixtures/t.txt",
                    "scripts/hostx/fixtures/t.txt",
                ]
                .map(|path| (path.to_owned(), text.clone()))
                .into(),
                ..Inputs::default()
            };
            check(&inputs)
                .into_iter()
                .map(|f| f.file)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            files(Some(crate::rules::CHECK_TABLES)),
            [
                ".github/workflows/a.yml",
                "scripts/host/h/check-h.sh",
                "scripts/host/h/fixtures/t.txt",
                "scripts/host/h/lib/fixtures/t.txt",
                "scripts/hostx/fixtures/t.txt",
            ]
        );
        for release in [Some(HOST_ADAPTERS), None] {
            assert_eq!(
                files(release),
                ["scripts/host/h/check-h.sh", "scripts/hostx/fixtures/t.txt"],
                "{release:?}"
            );
        }
    }
}
