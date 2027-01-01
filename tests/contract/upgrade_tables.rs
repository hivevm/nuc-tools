//! `nuc upgrade` on the check tables of `nuc.toml` that a release drops, on fixtures after the
//! trial take-up of hivevm/nuc#211: template release v0.18.0 declares two check tables of its own
//! beside a setup table, under a comment; v0.19.0 declares none, rewrites the comment, raises the
//! minimum, adds a rule, and deletes the scripts the tables ran and five files under
//! `docs/backlog/`. The project, derived from v0.18.0 and set up already, has no `docs/backlog/`.
//! Verifies: API-upgrade-drops-unchanged-template-tables, G-4

use super::support::upgrade::{fetch_release, template};
use super::support::{Fixture, cat_id, stderr, stdout};
use super::{code, read};

/// The head of the `nuc.toml` of v0.18.0, `minimum` and its rules, and of the project's at
/// `minimum`, which names an own rule.
fn head(minimum: &str, rules: &[&str]) -> String {
    let rules: String = rules.iter().map(|r| format!("  \"{r}\",\n")).collect();
    format!("minimum = \"{minimum}\"\nrules = [\n{rules}]\n")
}

/// The lanes of each `nuc.toml`, `routine` the list.
fn lanes(routine: &str) -> String {
    format!("\n[lanes]\nroutine = [{routine}]\nrisky = []\n")
}

const OLD_COMMENT: &str = "\n# The checks the list does not carry, which nuc gate runs beside \
                           it.\n";

const NEW_COMMENT: &str = "\n# The checks the list does not carry go in [[check]] tables. The \
                           template declares none.\n";

const SENSOR: &str = "[[check]]\nlabel = \"Repository settings sensor self-test (adapter)\"\n\
                      run = [\"bash\", \".github/scripts/test-sensor-repo-settings.sh\"]\n";

const SHELLCHECK: &str = "[[check]]\nlabel = \"ShellCheck\"\nrun = [\n  \"shellcheck\", \"-x\",\n  \
                          \".agents/lib/bash.sh\", \".github/scripts/test-sensor-repo-settings.sh\",\n]\n";

const SETUP: &str = "[[check]]\nlabel = \"Setup self-test\"\nrun = [\"bash\", \
                     \".github/scripts/test-setup.sh\"]\n";

/// The project's own tables: a build, and a ShellCheck on an own script and on a library the
/// release deletes.
const BUILD: &str = "# Our build.\n[[check]]\nlabel = \"Build\"\nrun = [\"make\"]\n";

const OWN_LINT: &str = "[[check]]\nlabel = \"Own ShellCheck\"\nrun = [\"shellcheck\", \
                        \"scripts/own.sh\", \".agents/lib/bash.sh\"]\n";

/// The `nuc.toml` of v0.18.0.
fn old_toml() -> String {
    format!(
        "{}{}{OLD_COMMENT}\n{SENSOR}\n{SHELLCHECK}\n{SETUP}",
        head("0.16.0", &["docs/links"]),
        lanes("")
    )
}

/// The `nuc.toml` of v0.19.0.
fn new_toml() -> String {
    format!(
        "{}{}{NEW_COMMENT}",
        head("0.16.1", &["docs/links", "docs/adr-refs"]),
        lanes("")
    )
}

/// The project's `nuc.toml` at `minimum`, with `lanes` and `tables` after the old comment.
fn own_toml(minimum: &str, lanes: &str, tables: &str) -> String {
    format!(
        "{}{lanes}{OLD_COMMENT}{tables}",
        head(minimum, &["docs/links", "shell/mode"])
    )
}

/// The trial's template and a project derived from v0.18.0 with the `nuc.toml` given, set up
/// already, on a branch of its own with both tags fetched.
fn trial(name: &str, toml: &str) -> Fixture {
    let readme = "# NUC\n\n- **Template release:** v0.18.0 — this release.\n";
    let (old, new) = (old_toml(), new_toml());
    let backlog: Vec<String> = (1..=5)
        .map(|n| format!("docs/backlog/item-{n}.md"))
        .collect();
    let mut first: Vec<(&str, Option<&str>)> = vec![
        ("README.md", Some(readme)),
        ("nuc.toml", Some(&old)),
        (".agents/lib/bash.sh", Some("# a library\n")),
        (
            ".github/scripts/test-sensor-repo-settings.sh",
            Some("# a test\n"),
        ),
        (".github/scripts/test-setup.sh", Some("# a setup test\n")),
    ];
    first.extend(
        backlog
            .iter()
            .map(|path| (path.as_str(), Some("# An item\n"))),
    );
    let mut second: Vec<(&str, Option<&str>)> = vec![
        ("nuc.toml", Some(&new)),
        (".agents/lib/bash.sh", None),
        (".github/scripts/test-sensor-repo-settings.sh", None),
        (".github/scripts/test-setup.sh", None),
        ("docs/plan/next/spec.md", Some("# Next\n")),
    ];
    second.extend(backlog.iter().map(|path| (path.as_str(), None)));
    let template = template(&[("v0.18.0", &first), ("v0.19.0", &second)]);
    let project = Fixture::project(name, toml, "# Project\n\n- **Template release:** v0.18.0\n");
    project
        .write(".agents/lib/bash.sh", "# a library\n")
        .write(".github/scripts/test-sensor-repo-settings.sh", "# a test\n")
        .write("scripts/own.sh", "echo own\n")
        .write("docs/plan/next/spec.md", "# Next\n")
        .write(
            "docs/notes.md",
            &format!("As {} says.\n", cat_id("NUC", "never-held")),
        )
        .commit("Take up v0.18.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.18.0");
    fetch_release(&project, &template, "v0.19.0");
    project
}

/// The trial of hivevm/nuc#211: the project kept both template tables, with comments of its own
/// above them, and added two of its own. The take-up writes the new release's text with the merged
/// rules and minimum, and the own tables at its end in the project's order, the deleted library
/// dropped from the own ShellCheck. It lists nothing: no `both` on `nuc.toml`, no deletion under
/// `docs/backlog/` the project lacks, no plan it holds as the release does, no setup table the
/// release drops, and no citation of an ADR neither release holds.
#[test]
fn upgrade_drops_the_template_tables_the_project_kept_and_keeps_its_own_at_the_end() {
    let tables = format!(
        "\n{BUILD}\n# The template's sensor test.\n{SENSOR}\n# The template's lint.\n{SHELLCHECK}\n\
         {OWN_LINT}"
    );
    let project = trial(
        "upgrade-tables-trial",
        &own_toml("0.16.0", &lanes(""), &tables),
    );
    let output = project.nuc(&["upgrade", "v0.19.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let own_lint = OWN_LINT.replace(", \".agents/lib/bash.sh\"", "");
    assert_eq!(
        read(&project, "nuc.toml"),
        format!(
            "{}{}{NEW_COMMENT}\n{BUILD}\n{own_lint}",
            head("0.16.1", &["docs/links", "docs/adr-refs", "shell/mode"]),
            lanes("")
        )
    );
    assert!(!project.root().join("docs/backlog").exists());
    assert!(!project.root().join(".agents/lib/bash.sh").exists());
    assert_eq!(read(&project, "docs/plan/next/spec.md"), "# Next\n");
}

/// A dropped table the project changed stays, at the end with its own tables in the project's
/// order, and is listed as `upgrade/file:kept` by its label; a dropped table whose comment above it
/// the project changed goes with that comment, and is listed nowhere.
#[test]
fn upgrade_keeps_a_dropped_table_the_project_changed_and_lists_it_kept() {
    let changed = "[[check]]\nlabel = \"ShellCheck\"\nrun = [\"shellcheck\", \"scripts/own.sh\"]\n";
    let tables = format!("\n# Ours now.\n{SENSOR}\n{changed}\n{BUILD}");
    let project = trial(
        "upgrade-tables-kept",
        &own_toml("0.16.0", &lanes(""), &tables),
    );
    let output = project.nuc(&["upgrade", "v0.19.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 1, "{out}");
    assert!(
        lines[0].starts_with("nuc.toml: upgrade/file: ")
            && lines[0].contains("'ShellCheck'")
            && lines[0].ends_with("[upgrade/file:kept]"),
        "{out}"
    );
    assert_eq!(
        read(&project, "nuc.toml"),
        format!(
            "{}{}{NEW_COMMENT}\n{changed}\n{BUILD}",
            head("0.16.1", &["docs/links", "docs/adr-refs", "shell/mode"]),
            lanes("")
        )
    );
}

/// A rest both sides changed is listed as `upgrade/file:both`, and the dropped tables the project
/// kept still go; the declared checks are then left unedited, and the judgment names them.
#[test]
fn upgrade_drops_the_kept_tables_from_a_rest_both_changed_and_leaves_the_checks() {
    let tables = format!("\n{SENSOR}\n{SHELLCHECK}\n{OWN_LINT}");
    let own_lanes = lanes("\"Cargo.lock\"");
    let project = trial(
        "upgrade-tables-both",
        &own_toml("0.16.0", &own_lanes, &tables),
    );
    let output = project.nuc(&["upgrade", "v0.19.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 1, "{out}");
    assert!(
        lines[0].starts_with("nuc.toml: upgrade/file: ")
            && lines[0].ends_with(": 'Own ShellCheck' [upgrade/file:both]"),
        "{out}"
    );
    assert_eq!(
        read(&project, "nuc.toml"),
        format!(
            "{}{own_lanes}{OLD_COMMENT}\n{OWN_LINT}",
            head("0.16.1", &["docs/links", "docs/adr-refs", "shell/mode"]),
        )
    );
}

/// A `both` on the minimum alone leaves the declared checks edited.
#[test]
fn upgrade_edits_the_checks_beside_a_minimum_both_changed() {
    let tables = format!("\n{SENSOR}\n{SHELLCHECK}\n{OWN_LINT}");
    let project = trial(
        "upgrade-tables-minimum",
        &own_toml("0.16.2", &lanes(""), &tables),
    );
    let output = project.nuc(&["upgrade", "v0.19.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 1, "{out}");
    assert!(
        lines[0].starts_with("nuc.toml:1: upgrade/file: ")
            && lines[0].ends_with("[upgrade/file:both]"),
        "{out}"
    );
    let own_lint = OWN_LINT.replace(", \".agents/lib/bash.sh\"", "");
    assert_eq!(
        read(&project, "nuc.toml"),
        format!(
            "{}{}{NEW_COMMENT}\n{own_lint}",
            head("0.16.2", &["docs/links", "docs/adr-refs", "shell/mode"]),
            lanes("")
        )
    );
}

/// A `nuc.toml` that holds two check tables of one label, or one without a label, takes up the
/// release as before the ADR: `nuc upgrade` judges `nuc.toml` first, as `nuc check` does, and
/// refuses it before the first write. The merge's own case of such a file is the core's.
#[test]
fn upgrade_refuses_a_toml_with_two_tables_of_one_label_or_one_without_as_before() {
    for (case, table) in [
        (
            "twice",
            "[[check]]\nlabel = \"ShellCheck\"\nrun = [\"make\"]\n",
        ),
        ("unlabeled", "[[check]]\nrun = [\"make\"]\n"),
    ] {
        let toml = own_toml("0.16.0", &lanes(""), &format!("\n{SHELLCHECK}\n{table}"));
        let project = trial(&format!("upgrade-tables-{case}"), &toml);
        let output = project.nuc(&["upgrade", "v0.19.0"]);
        assert_eq!(code(&output), Some(2), "{case}: {}", stderr(&output));
        assert!(
            stderr(&output).contains("[config/toml:unreadable]"),
            "{case}: {}",
            stderr(&output)
        );
        assert_eq!(read(&project, "nuc.toml"), toml, "{case}");
        assert_eq!(
            stdout(&project.git(&["status", "--porcelain"])),
            "",
            "{case}"
        );
    }
}

/// A library the release deletes, which an own script sources and only the dropped table
/// 'ShellCheck' named, is kept and listed as `upgrade/file:unlinted` by that label, beside the
/// line that sources it. Where a table the project keeps names it too, it keeps a lint, and only
/// the line is listed.
/// Verifies: API-upgrade-names-what-it-leaves
#[test]
fn upgrade_lists_a_kept_library_whose_only_lint_the_release_drops() {
    for (case, tables, unlinted) in [
        ("unlinted", format!("\n{SHELLCHECK}\n{BUILD}"), true),
        ("linted", format!("\n{SHELLCHECK}\n{OWN_LINT}"), false),
    ] {
        let project = trial(
            &format!("upgrade-tables-{case}"),
            &own_toml("0.16.0", &lanes(""), &tables),
        );
        project
            .write(
                "scripts/own-lib.sh",
                "#!/usr/bin/env bash\nsource .agents/lib/bash.sh\n",
            )
            .commit("An own script that sources the library");
        let output = project.nuc(&["upgrade", "v0.19.0"]);
        assert_eq!(code(&output), Some(1), "{case}: {}", stderr(&output));
        let out = stdout(&output);
        let lines: Vec<&str> = out.lines().collect();
        let sourced = lines.last().expect("a judgment");
        assert!(
            sourced.starts_with("scripts/own-lib.sh:2: upgrade/file: sources .agents/lib/bash.sh")
                && sourced.ends_with(" [upgrade/file:sourced]"),
            "{case}: {out}"
        );
        if unlinted {
            let [lint, _] = lines.as_slice() else {
                panic!("{case}: two judgments: {out}")
            };
            assert!(
                lint.starts_with(".agents/lib/bash.sh: upgrade/file: ")
                    && lint.contains("'ShellCheck'")
                    && lint.ends_with(" [upgrade/file:unlinted]"),
                "{case}: {out}"
            );
        } else {
            assert_eq!(lines.len(), 1, "{case}: {out}");
        }
        assert_eq!(
            read(&project, ".agents/lib/bash.sh"),
            "# a library\n",
            "{case}"
        );
    }
}
