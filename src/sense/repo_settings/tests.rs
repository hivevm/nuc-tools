//! Verifies: API-sensors-ported-settings-read-inside

use super::*;

fn answer(out: &str) -> Answer {
    Answer {
        out: out.as_bytes().to_vec(),
        ok: true,
    }
}

fn names(list: &[&str]) -> Vec<Vec<u8>> {
    list.iter().map(|n| n.as_bytes().to_vec()).collect()
}

/// The lines of the rules of one ruleset that match three required checks.
const RULES: &str = "pull_request\tmerge\ttrue\nstrict\ttrue\ncheck\tdocs\ncheck\tshell\n\
                     check\ttraceability\nnon_fast_forward\ndeletion\n";

fn points(rules: &Answer, push: &str, pvr: &str, expected: &[&str]) -> String {
    let out = report(
        "owner/name",
        &names(expected),
        rules,
        &answer(push),
        &answer(pvr),
    );
    String::from_utf8(out).expect("UTF-8")
}

/// The names stand between the markers, in every range sed prints, a range without its end
/// running to the end; only a name in backticks of the script's pattern counts, a matrix check
/// whole, and each once, sorted by its bytes.
#[test]
fn the_required_checks_are_read_between_the_markers_as_the_script_reads_them() {
    let text = "`before`\n<!-- required-checks begin --> `a`\n`b (x, y)`, `c` and `not ok`,\n\
                `d ()` `e (a)b` `-f` `g`x`\n<!-- required-checks end --> `h`\n`outside`\n\
                required-checks begin\n`Z_last`, `a`\n";
    assert_eq!(
        expected(Some(text.as_bytes())),
        names(&["Z_last", "a", "b (x, y)", "c", "g", "h"])
    );
    assert_eq!(expected(None), Vec::<Vec<u8>>::new());
    assert_eq!(expected(Some(b"no markers `a`\n")), Vec::<Vec<u8>>::new());
}

/// The repository is what `gh repo view` printed, its trailing line breaks and NUL bytes dropped,
/// whatever `gh` exited with; nothing printed resolves none.
#[test]
fn the_repository_is_what_gh_printed_whatever_it_exited_with() {
    let failed = Answer {
        out: b"owner/na\0me\n\n".to_vec(),
        ok: false,
    };
    assert_eq!(resolved(&failed).as_deref(), Some("owner/name"));
    assert_eq!(resolved(&answer("\n")), None);
    assert_eq!(resolved(&Answer::default()), None);
}

/// A pull request rule with no merge method allowed reads as `read -r` splits its tabs: the run
/// of two tabs is one, so the Code Owners field moves into the methods, as in the script.
#[test]
fn an_empty_field_of_a_rule_is_read_as_read_splits_tabs() {
    let rules = answer(&RULES.replace("merge\ttrue", "\ttrue"));
    let out = points(
        &rules,
        "enabled",
        "true",
        &["docs", "shell", "traceability"],
    );
    assert!(
        out.contains("  - main: the merge methods are 'none', not merge commit only\n"),
        "{out}"
    );
    assert!(
        out.contains("the Code Owners review is not required"),
        "{out}"
    );
}

/// Without names in the guide, a required check with an empty name is among them, as the
/// script's `grep -qxF` finds it in the one empty line `printf` writes for none; and the list of
/// none names nothing after the colon.
#[test]
fn an_empty_list_reads_as_one_empty_line() {
    let rules = answer(&format!("{RULES}check\t\n"));
    let out = points(&rules, "enabled", "true", &[]);
    assert!(!out.contains("the required check '' is not among"), "{out}");
    assert!(
        out.contains("the required check 'docs' is not among"),
        "{out}"
    );
    let out = points(
        &rules,
        "enabled",
        "true",
        &["docs", "shell", "traceability"],
    );
    assert!(out.contains("the required check '' is not among"), "{out}");
    let none = answer("non_fast_forward\ndeletion\npull_request\tmerge\ttrue\n");
    let out = points(&none, "enabled", "true", &[]);
    assert!(
        out.contains("  - main: no status checks are required — CONTRIBUTING.md names: \n"),
        "{out}"
    );
}

/// Push protection and private vulnerability reporting read what `gh` printed whatever it exited
/// with: an empty answer could not be read, and any other value stands as `gh` printed it, lines
/// and all.
#[test]
fn push_protection_and_reporting_read_what_gh_printed() {
    let rules = answer(RULES);
    let all = ["docs", "shell", "traceability"];
    let out = points(&rules, "", "", &all);
    assert!(out.contains("push protection could not be read"), "{out}");
    assert!(
        out.contains("private vulnerability reporting could not be read"),
        "{out}"
    );
    let out = points(&rules, "disabled\nand more\n", "maybe", &all);
    assert!(
        out.contains("  - secret scanning: push protection is disabled\nand more\n"),
        "{out}"
    );
    assert!(
        out.contains("private vulnerability reporting could not be read"),
        "{out}"
    );
    let failed = Answer {
        out: b"x".to_vec(),
        ok: false,
    };
    let out = points(&failed, "enabled", "true", &all);
    assert_eq!(
        out,
        format!(
            "{NAME}: owner/name differs from CONTRIBUTING.md → Repository settings in 1 \
             point(s):\n  - main: the rules in effect could not be read\n"
        )
    );
}

/// Each call names the repository and the script's expression for `--jq`.
#[test]
fn the_calls_name_the_repository_and_the_scripts_expressions() {
    let [rules, push, pvr] = calls("o/n");
    assert_eq!(
        rules,
        [
            "api",
            "--paginate",
            "repos/o/n/rules/branches/main",
            "--jq",
            RULES_JQ
        ]
    );
    assert_eq!(push, ["api", "repos/o/n", "--jq", PUSH_JQ]);
    assert_eq!(
        pvr,
        [
            "api",
            "repos/o/n/private-vulnerability-reporting",
            "--jq",
            PVR_JQ
        ]
    );
}
