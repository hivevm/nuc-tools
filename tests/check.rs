//! `nuc check` and `nuc explain` end to end, on fixture repositories, the golden path.
//! Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
//! Verifies: OPS-toolchain-checks-lint-for-windows
//!
//! The golden path of the project: a fixture built through git, `nuc` run as a process on it, its
//! exit code and output asserted. A run that could not decide exits 2 and names its cause on the
//! standard error; a finding is a line `<file>[:<line>]: <rule ID>: <message>` on the standard
//! output, and exits 1.

mod support;

use support::{CONFIG, Fixture, README, SHIMS, cat_id, id, mark, stderr, stdout};

fn code(output: &std::process::Output) -> Option<i32> {
    output.status.code()
}

#[test]
fn a_project_that_keeps_its_rules_passes() {
    let fixture = Fixture::project("passes", CONFIG, README);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("nuc check passed (1 rules)"));
}

/// `nuc check` is not decided where the caller's environment names a command git would run that
/// `nuc`'s git does not see, and decides as without it where the environment names only other keys.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[test]
fn a_driver_of_the_caller_s_environment_is_not_decided() {
    let fixture = Fixture::project("check-environment", CONFIG, README);
    for (key, value) in [
        ("GIT_EXTERNAL_DIFF", "cat"),
        ("GIT_CONFIG_PARAMETERS", "'filter.lfs.clean'='cat'"),
    ] {
        let output = fixture.nuc_with(&[(key, value)], &["check"]);
        assert_eq!(code(&output), Some(2), "{key}: {}", stdout(&output));
        assert!(
            stderr(&output).contains("not decided"),
            "{key}: {}",
            stderr(&output)
        );
    }
    let output = fixture.nuc_with(&[("GIT_CONFIG_PARAMETERS", "'user.name'='x'")], &["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

/// `docs/base-blobs` hashes no file under an active filter, whose driver git would run: a `NUC-`
/// file of the record under one, tracked or not, makes the run not decided, and names it. A filter
/// attribute whose driver no entry makes active runs nothing, and the rule decides as without it.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn base_blobs_hashes_no_file_under_a_filter() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/base-blobs\"]\n";
    let readme = "# Fixture\n\n- **Template release:** v0.19.0\n";
    let fixture = Fixture::project("check-base-filter", config, readme);
    fixture.write(".gitattributes", "docs/adr/NUC-*.md filter=bait\n");
    fixture.write("docs/adr/NUC-a.md", "# NUC-a: a\n");
    let blob = stdout(&fixture.git(&["hash-object", "--", "docs/adr/NUC-a.md"]));
    fixture.write("docs/adr/NUC.blobs", &format!("{} NUC-a.md\n", blob.trim()));
    fixture.commit("the record");
    // No entry makes the driver active, while another is: the rule decides as without the
    // attribute.
    fixture.git(&["config", "filter.other.clean", "cat"]);
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    let canary = fixture.root().join(".git").join("canary");
    let script = fixture.root().join(".git").join("clean.sh");
    support::write_script(
        &script,
        &format!("#!/bin/sh\ntouch '{}'\ncat\n", canary.display()),
    );
    fixture.git(&[
        "config",
        "filter.bait.clean",
        script.to_str().expect("UTF-8"),
    ]);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("docs/adr/NUC-a.md: its attributes name a filter"),
        "{}",
        stderr(&output)
    );
    assert!(!canary.exists(), "nuc check ran the filter's driver");
    // An untracked one as well. The test's own `git rm --cached` hashes it through the filter.
    fixture.git(&["rm", "-q", "--cached", "docs/adr/NUC-a.md"]);
    let _ = std::fs::remove_file(&canary);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("docs/adr/NUC-a.md: its attributes name a filter"),
        "{}",
        stderr(&output)
    );
    assert!(!canary.exists(), "nuc check ran the filter's driver");
}

/// The files `docs/base-blobs` hashes, which the index may lack, are held to the caller's
/// environment too: an attribute it gives an untracked `NUC-` file, for a filter of the
/// repository, has the bash's git hash it otherwise, so `nuc check` is not decided. So is an
/// environment that takes away a filter `nuc`'s git sees, under which the bash's git hashes raw.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[test]
fn a_hashed_file_the_caller_s_environment_reads_otherwise_is_not_decided() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/base-blobs\"]\n";
    let readme = "# Fixture\n\n- **Template release:** v0.19.0\n";
    let fixture = Fixture::project("check-environment-hashed", config, readme);
    fixture.git(&["config", "filter.up.clean", "tr a-z A-Z"]);
    fixture.write("docs/adr/NUC-a.md", "# NUC-a: a\n");
    let blob = stdout(&fixture.git(&["hash-object", "--", "docs/adr/NUC-a.md"]));
    fixture.write("docs/adr/NUC.blobs", &format!("{} NUC-a.md\n", blob.trim()));
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    let outside = Fixture::new("check-environment-hashed-files");
    let attributes = outside.root().join("attributes");
    std::fs::write(&attributes, "docs/adr/NUC-*.md filter=up\n").expect("written");
    let parameters = format!(
        "'core.attributesfile'='{}'",
        attributes.to_str().expect("UTF-8").replace('\\', "/")
    );
    let output = fixture.nuc_with(&[("GIT_CONFIG_PARAMETERS", &parameters)], &["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("docs/adr/NUC-a.md: ") && stderr(&output).contains("not decided"),
        "{}",
        stderr(&output)
    );
    // An attribute of the home's attributes file that a moved `XDG_CONFIG_HOME` takes away, under
    // which the bash's git hashes raw where nuc's would filter: nuc hashes no file under a filter,
    // so the refusal of a filtered hash decides it first.
    let home = Fixture::new("check-environment-attributes-home");
    let git_config = home.root().join(".config").join("git");
    std::fs::create_dir_all(&git_config).expect("directories");
    std::fs::write(
        git_config.join("attributes"),
        "docs/adr/NUC-*.md filter=up\n",
    )
    .expect("written");
    let elsewhere = Fixture::new("check-environment-elsewhere");
    let output = fixture.nuc_with(
        &[
            ("HOME", home.root().to_str().expect("UTF-8")),
            ("XDG_CONFIG_HOME", elsewhere.root().to_str().expect("UTF-8")),
        ],
        &["check"],
    );
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("docs/adr/NUC-a.md: its attributes name a filter"),
        "{}",
        stderr(&output)
    );
    // A filter of the home's configuration that the environment takes away.
    let home = Fixture::new("check-environment-home");
    std::fs::write(
        home.root().join(".gitconfig"),
        "[filter \"lfs\"]\n\tclean = cat\n",
    )
    .expect("written");
    let home_dir = home.root().to_str().expect("UTF-8");
    let output = fixture.nuc_with(
        &[
            ("HOME", home_dir),
            ("GIT_CONFIG_GLOBAL", support::NULL_DEVICE),
        ],
        &["check"],
    );
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("filter.lfs.clean: taken away"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_finding_names_its_file_line_and_rule_and_fails() {
    let fixture = Fixture::project(
        "finding",
        CONFIG,
        "# Fixture\n\n- **Template release:** latest\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1));
    assert!(
        stdout(&output).starts_with("README.md:3: docs/template-release: "),
        "{}",
        stdout(&output)
    );
}

#[test]
fn the_repository_is_found_from_a_subdirectory_and_by_repo() {
    let fixture = Fixture::project("found", CONFIG, "no release line\n");
    fixture.write("docs/notes.md", "notes\n");
    assert_eq!(code(&fixture.nuc_in("docs", &["check"])), Some(1));
    let elsewhere = Fixture::new("elsewhere");
    let repo = fixture.root().to_str().expect("a UTF-8 path");
    assert_eq!(code(&elsewhere.nuc(&["check", "--repo", repo])), Some(1));
}

/// Verifies: Q-1
/// Verifies: API-toml-minimum-rules-workflows
#[test]
fn a_missing_nuc_toml_refuses() {
    let fixture = Fixture::new("missing");
    fixture.write("README.md", README).commit("Initial commit");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert!(
        stderr(&output).contains("nuc.toml: not found"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("install or update nuc"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: Q-1
/// Verifies: API-toml-minimum-rules-workflows
#[test]
fn an_unreadable_nuc_toml_refuses() {
    for (name, config) in [
        ("garbage", "this is not toml\n"),
        (
            "unknown-key",
            "minimum = \"0.0.0\"\nrules = []\nlevel = \"strict\"\n",
        ),
        ("no-rules", "minimum = \"0.0.0\"\n"),
    ] {
        let fixture = Fixture::project(name, config, README);
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{name}");
        assert!(
            stderr(&output).contains("nuc.toml:"),
            "{name}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("unreadable"),
            "{name}: {}",
            stderr(&output)
        );
        assert!(stderr(&output).contains("install or update nuc"), "{name}");
    }
}

/// Verifies: Q-1
#[test]
fn a_nuc_toml_that_is_no_utf8_refuses() {
    let fixture = Fixture::project("binary", CONFIG, README);
    std::fs::write(fixture.root().join("nuc.toml"), [0xff, 0xfe, 0x00]).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert!(stderr(&output).contains("not UTF-8"), "{}", stderr(&output));
}

/// Verifies: API-toml-minimum-rules-workflows
#[test]
fn a_higher_minimum_refuses_and_names_how_to_update() {
    let config = "minimum = \"99.0.0\"\nrules = [\"docs/template-release\"]\n";
    let fixture = Fixture::project("too-old", config, README);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert!(
        stderr(&output).contains("requires nuc 99.0.0 or later"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("install or update nuc"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: Q-1
/// Verifies: API-toml-minimum-rules-workflows
#[test]
fn an_unknown_rule_id_refuses_and_names_how_to_update() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/template-release\", \"docs/unknown\"]\n";
    let fixture = Fixture::project("unknown", config, README);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert!(
        stderr(&output).contains("'docs/unknown'"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("install or update nuc"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: API-toml-minimum-rules-workflows
#[test]
fn a_known_rule_that_is_not_listed_reports_nothing() {
    let config = "minimum = \"0.0.0\"\nrules = []\n";
    let fixture = Fixture::project("off", config, README);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

/// Verifies: Q-1
#[test]
fn outside_a_repository_it_refuses() {
    // A directory of its own beside the fixtures, without a repository.
    let dir = std::env::temp_dir().join(format!("nuc-not-a-repo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the directory is created");
    let output = support::cleared(&mut std::process::Command::new(support::NUC))
        .current_dir(&dir)
        .arg("check")
        .output()
        .expect("nuc runs");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code(&output), Some(2));
    assert!(
        stderr(&output).contains("is not inside a git working tree"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: Q-1
#[test]
fn without_git_on_the_path_it_refuses_and_names_how_to_install_it() {
    let fixture = Fixture::project("no-git", CONFIG, README);
    let empty = fixture.root().join("empty-path");
    std::fs::create_dir_all(&empty).expect("created");
    let output = fixture.nuc_with(
        &[("PATH", empty.to_str().expect("a UTF-8 path"))],
        &["check"],
    );
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    let err = stderr(&output);
    assert!(err.contains("git could not be run"), "{err}");
    assert!(err.contains("install git"), "{err}");
}

/// Verifies: Q-1
#[cfg(debug_assertions)]
#[test]
fn a_panic_is_an_internal_error_that_names_its_cause_and_never_passes() {
    let fixture = Fixture::project("panic", CONFIG, README);
    let output = fixture.nuc_with(&[("NUC_TEST_PANIC", "1")], &["check"]);
    // API-command-line-explains-clauses: a panic exits 101, non-zero as the refusals are.
    assert_eq!(code(&output), Some(101), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let err = stderr(&output);
    assert!(err.starts_with("nuc: internal error at "), "{err}");
    assert!(err.contains("mod.rs:"), "{err}");
    assert!(
        err.contains(": NUC_TEST_PANIC is set — not decided"),
        "{err}"
    );
}

/// Verifies: G-6
#[test]
fn explain_gives_the_reason_of_a_known_rule_and_refuses_an_unknown_one() {
    let fixture = Fixture::new("explain");
    let output = fixture.nuc(&["explain", "docs/template-release"]);
    assert_eq!(code(&output), Some(0));
    assert!(stdout(&output).starts_with("docs/template-release: README.md names the release"));
    assert_eq!(code(&fixture.nuc(&["explain", "docs/unknown"])), Some(2));
}

/// `docs/check-tables` reports the checks in the order of their names without `.sh`, as the bash
/// sorts them in the C locale: `check-a` before `check-a-b`, though `check-a-b.sh` sorts before
/// `check-a.sh`.
#[test]
fn check_tables_reports_in_the_order_of_the_names_without_sh() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/check-tables\"]\n";
    let readme = "# Fixture\n\n- **Template release:** v0.19.0\n";
    let fixture = Fixture::project("check-tables-order", config, readme);
    fixture
        .write("scripts/check-a-b.sh", "echo \"[x/rule:why]\"\n")
        .write("scripts/check-a.sh", "echo \"[x/rule:why]\"\n");
    let output = fixture.nuc(&["check"]);
    let out = stdout(&output);
    let files: Vec<&str> = out
        .lines()
        .map(|line| line.split(": ").next().expect("a file"))
        .collect();
    assert_eq!(files, ["scripts/check-a.sh", "scripts/check-a-b.sh"]);
    assert_eq!(code(&output), Some(1));
}

/// The bytes `docs/check-tables` reads otherwise than Rust: a check with a NUL byte is keyed as
/// `grep -q` finds its key, a self-test with one, which `grep -v` reads as binary, is not decided,
/// and a check that is a link to no file holds no key, as grep reads none.
#[test]
fn check_tables_reads_a_check_s_bytes_as_grep_and_refuses_a_binary_self_test() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/check-tables\"]\n";
    let readme = "# Fixture\n\n- **Template release:** v0.19.0\n";
    let fixture = Fixture::project("check-tables-bytes", config, readme);
    std::fs::create_dir_all(fixture.root().join("scripts/fixtures")).expect("scripts/");
    std::fs::write(
        fixture.root().join("scripts/check-x.sh"),
        b"\0\xff echo \"[x/rule:why]\"\n",
    )
    .expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).starts_with("scripts/check-x.sh: docs/check-tables: no table"),
        "{}",
        stdout(&output)
    );
    fixture.write("scripts/fixtures/check-x.txt", "# cases\n");
    std::fs::write(
        fixture.root().join("scripts/test-check-x.sh"),
        b"T=scripts/fixtures/check-x.txt\n\0\n",
    )
    .expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(stderr(&output).contains("NUL byte"), "{}", stderr(&output));
    #[cfg(unix)]
    {
        std::fs::remove_file(fixture.root().join("scripts/test-check-x.sh")).expect("removed");
        std::fs::remove_file(fixture.root().join("scripts/check-x.sh")).expect("removed");
        std::os::unix::fs::symlink("lib/none.sh", fixture.root().join("scripts/check-x.sh"))
            .expect("a link");
        std::os::unix::fs::symlink("fixtures", fixture.root().join("scripts/check-y.sh"))
            .expect("a link");
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(0), "{}", stdout(&output));
    }
}

/// The budget rules turned on, on a tree whose `docs/budget.txt` is `list`, and that is the
/// template where `template` holds.
fn budget_fixture(name: &str, template: bool, list: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"budget/list\", \"budget/size\"]\n";
    let fixture = Fixture::project(name, config, README);
    fixture.write("docs/budget.txt", list);
    if template {
        fixture.write("TEMPLATE-SETUP.md", "");
    }
    fixture
}

/// An item over its line and one under it, each with the counts the template's bash names on the
/// same tree; on this tree without `docs/adr/NUC.blobs` the rise cites the `OPS-` home.
/// Verifies: API-citations-name-homes-in-force §6
#[test]
fn budget_reports_an_item_over_and_one_under_its_line() {
    let list = "2 AGENTS.md\n9 .agents/skills/x/\n";
    let fixture = budget_fixture("budget-size", true, list);
    fixture
        .write("AGENTS.md", "a b c\n")
        .write(".agents/skills/x/SKILL.md", "one\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(
        lines[0].starts_with(
            "AGENTS.md: budget/size: 3 words over its line of 2 — a rise is the human's to \
             accept: raise the line in docs/budget.txt and name it in the hand-off \
             (OPS-template-rule-text-is-budgeted) [budget/size:over]"
        ),
        "{out}"
    );
    assert_eq!(
        lines[1],
        ".agents/skills/x/: budget/size: 1 words under its line of 9 — record the cut: lower \
         the line in docs/budget.txt to 1 [budget/size:under]"
    );
}

/// A line that names no item: the template reports it, a derived project, without
/// `TEMPLATE-SETUP.md`, does not.
/// Verifies: API-budget-silent-on-derived-trees
#[test]
fn budget_reports_a_line_that_names_no_item_in_the_template_alone() {
    let list = "3 AGENTS.md\n4 .agents/skills/setup-project/\n4 docs/adr/NUC-gone.md\n";
    let derived = budget_fixture("budget-derived", false, list);
    derived.write("AGENTS.md", "a b c\n");
    let output = derived.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
    let template = budget_fixture("budget-template", true, list);
    template.write("AGENTS.md", "a b c\n");
    let output = template.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "docs/budget.txt:2: budget/list: names .agents/skills/setup-project/, which is no item \
         of the rule text — remove the line [budget/list:gone]\n\
         docs/budget.txt:3: budget/list: names docs/adr/NUC-gone.md, which is no item of the \
         rule text — remove the line [budget/list:gone]\n"
    );
}

/// A derived tree, without `TEMPLATE-SETUP.md`, gets no budget finding: without a list, with a
/// malformed line, and with a line whose item rose it exits 0 with nothing on the standard output.
/// Verifies: API-budget-silent-on-derived-trees
#[test]
fn budget_reports_nothing_on_a_derived_tree() {
    let fixture = budget_fixture("budget-silent", false, "3 x y\n");
    fixture.write("AGENTS.md", "a b c d\n");
    for list in [None, Some("3 x y\n"), Some("1 AGENTS.md\n")] {
        let path = fixture.root().join("docs/budget.txt");
        match list {
            None => std::fs::remove_file(&path).expect("removed"),
            Some(list) => std::fs::write(&path, list).expect("written"),
        }
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(0), "{list:?}: {}", stderr(&output));
        assert_eq!(stdout(&output), "", "{list:?}");
    }
}

/// A superseded `NUC-` ADR is no item of the rule text: the template's list needs no line of it,
/// and `docs/adr-refs` finds no citation of it there; a `NUC-` ADR in force without its line still
/// fails.
/// Verifies: API-budget-silent-on-derived-trees
#[test]
fn budget_needs_no_line_of_a_superseded_adr() {
    let (old, new) = (
        cat_id("NUC", "checks-are-bash"),
        cat_id("NUC", "checks-run-by-nuc"),
    );
    let adr = |id: &str, status: &str| {
        format!("# {id}: x\n\n- **Status:** {status}\n\n## Decision\n\nd d\n")
    };
    let config = "minimum = \"0.0.0\"\nrules = [\"budget/list\", \"budget/size\", \
                  \"docs/adr-refs\"]\n";
    for (list, want) in [
        (format!("3 AGENTS.md\n2 docs/adr/{new}.md\n"), String::new()),
        (
            "3 AGENTS.md\n".to_owned(),
            format!(
                "docs/adr/{new}.md: budget/list: no line in docs/budget.txt — add '2 \
                 docs/adr/{new}.md', and name it in the hand-off [budget/list:missing]\n"
            ),
        ),
    ] {
        let fixture = Fixture::project("budget-superseded", config, README);
        fixture
            .write("TEMPLATE-SETUP.md", "")
            .write("AGENTS.md", "a b c\n")
            .write("docs/budget.txt", &list)
            .write(
                &format!("docs/adr/{old}.md"),
                &adr(&old, &format!("⚪ superseded by [{new}]({new}.md)")),
            )
            .write(&format!("docs/adr/{new}.md"), &adr(&new, "🟢 accepted"))
            .write(
                "docs/adr/README.md",
                &format!("# ADRs\n\n- [{old}]({old}.md)\n- [{new}]({new}.md)\n"),
            );
        let output = fixture.nuc(&["check"]);
        assert_eq!(stdout(&output), want, "{list}: {}", stderr(&output));
    }
}

/// The bytes `wc -w` reads otherwise than Rust's `split_whitespace`: an em dash between spaces, a
/// control byte, a byte of no UTF-8, a NUL byte, and U+0085 are words or part of one, and a
/// carriage return, a vertical tab, and a form feed part words, eight words as the template's bash
/// counts them under `LC_ALL=C`; the byte 0xA0, of U+00A0 and of `à`, parts no word, as the bash
/// counts by bytes, two words; a NUL byte in the list or in an ADR, which `read` and awk read
/// otherwise, is not decided. These counts and refusals are the template's; a derived tree counts
/// nothing and reads neither the list nor an item, so each of its trees exits 0.
/// Verifies: API-budget-silent-on-derived-trees
#[test]
fn budget_counts_words_as_wc_and_refuses_a_nul_byte_read_and_awk_read_otherwise() {
    let fixture = budget_fixture("budget-bytes", true, "1 AGENTS.md\n");
    let derived = |fixture: &Fixture| {
        let setup = fixture.root().join("TEMPLATE-SETUP.md");
        std::fs::remove_file(&setup).expect("removed");
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), "");
        std::fs::write(&setup, "").expect("written");
    };
    let agents = fixture.root().join("AGENTS.md");
    std::fs::write(
        &agents,
        b"a \xe2\x80\x94 b\x01c \xff\r\x0bd\x0ce \x00 f\xc2\x85g",
    )
    .expect("w");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).starts_with("AGENTS.md: budget/size: 8 words over its line of 1 "),
        "{}",
        stdout(&output)
    );
    derived(&fixture);
    std::fs::write(&agents, "a\u{a0}b voilàx\n").expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).starts_with("AGENTS.md: budget/size: 2 words over its line of 1 "),
        "{}",
        stdout(&output)
    );
    derived(&fixture);
    std::fs::write(&agents, "a\n").expect("written");
    std::fs::write(fixture.root().join("docs/budget.txt"), b"1 AGENTS.md\n\0\n").expect("w");
    assert_eq!(code(&fixture.nuc(&["check"])), Some(2));
    derived(&fixture);
    std::fs::write(
        fixture.root().join("docs/budget.txt"),
        b"1 docs/adr/NUC-x.md\n",
    )
    .expect("w");
    fixture.write("docs/adr/NUC-x.md", "");
    std::fs::write(
        fixture.root().join("docs/adr/NUC-x.md"),
        b"# x\n\n## Decision\n\nd\0\n",
    )
    .expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(stderr(&output).contains("NUL byte"), "{}", stderr(&output));
    derived(&fixture);
}

/// A skill's Markdown files are read as `find` lists them below the skill's directory: one
/// after the other in the order of their paths, so that a file without a last newline joins its
/// last word to the next file's first, hidden ones too, and no link below the directory, while
/// the directory itself is followed where it is a link, as its trailing `/` makes `find` do. The
/// order is that of the whole paths' bytes, `a.md` before `a/b.md`, so that a file that starts
/// with a space between two that do not parts its words from the one before alone. A directory of
/// `.agents/skills/` whose name starts with `.` is no item. The template's counts are those its
/// bash names on the same trees. A derived project reads no item, so its ADR's NUL byte refuses
/// nothing, and its skills count for nothing.
/// Verifies: API-budget-silent-on-derived-trees
#[cfg(unix)]
#[test]
fn budget_reads_a_skill_as_find_lists_its_markdown_files() {
    let list = "1 .agents/skills/a/\n1 .agents/skills/b/\n";
    let fixture = budget_fixture("budget-skill", false, list);
    fixture
        .write(".agents/skills/b/a.md", "p")
        .write(".agents/skills/b/a/b.md", " q")
        .write(".agents/skills/b/c.md", " t")
        .write(".agents/skills/.x/SKILL.md", "h i\n")
        .write("docs/adr/NUC-own.md", "")
        .write("real/z.md", "w w")
        .write("real/sub/a.md", "x")
        .write("real/.h.md", "q q q")
        .write("real/x.txt", "n o t")
        .write("real/.hidden/b.md", "h");
    std::os::unix::fs::symlink("z.md", fixture.root().join("real/link.md")).expect("a link");
    // Names `find -print0` and `xargs -0` keep whole: a line break in a directory's name and in
    // the name of a file that is no `*.md`, and on Linux, whose file systems take any bytes,
    // Latin-1.
    fixture.write("real/img\nx.png", "n o");
    std::fs::create_dir(fixture.root().join("real/new\ndir")).expect("a directory");
    if cfg!(target_os = "linux") {
        let latin = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"bild\xe4.png");
        std::fs::write(fixture.root().join("real").join(latin), "n o").expect("written");
    }
    std::fs::create_dir_all(fixture.root().join(".agents/skills")).expect("skills");
    std::os::unix::fs::symlink("../../real", fixture.root().join(".agents/skills/a"))
        .expect("a link");
    std::fs::write(
        fixture.root().join("docs/adr/NUC-own.md"),
        b"# x\n## Decision\nd\0\n",
    )
    .expect("written");
    for template in [false, true] {
        if template {
            // A file of `.agents/skills/` is no skill: the bash's `*/` and `-d` take none.
            fixture
                .write("TEMPLATE-SETUP.md", "")
                .write(".agents/skills/README.md", "x\n");
            std::fs::remove_file(fixture.root().join("docs/adr/NUC-own.md")).expect("removed");
        }
        let output = fixture.nuc(&["check"]);
        if !template {
            // A derived project counts no item (API-budget-silent-on-derived-trees).
            assert_eq!(code(&output), Some(0), "{}", stderr(&output));
            assert_eq!(stdout(&output), "");
            continue;
        }
        assert_eq!(code(&output), Some(1), "{}", stderr(&output));
        let out = stdout(&output);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 2, "{out}");
        assert!(
            lines[0].starts_with(".agents/skills/a/: budget/size: 4 words over its line of 1 "),
            "{out}"
        );
        assert!(
            lines[1].starts_with(".agents/skills/b/: budget/size: 3 words over its line of 1 "),
            "{out}"
        );
    }
    // On Linux, a `*.md` file's name and a directory's name that are no UTF-8, which the paths
    // sorted as text cannot hold, are not decided.
    if cfg!(target_os = "linux") {
        let latin = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"\xe4");
        let real = fixture.root().join("real");
        let file =
            real.join(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"\xe4.md"));
        std::fs::write(&file, "m\n").expect("written");
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{}", stdout(&output));
        assert!(stderr(&output).contains("no UTF-8"), "{}", stderr(&output));
        std::fs::remove_file(&file).expect("removed");
        std::fs::create_dir(real.join(latin)).expect("a directory");
        std::fs::write(real.join(latin).join("x.md"), "m\n").expect("written");
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{}", stdout(&output));
        assert!(stderr(&output).contains("no UTF-8"), "{}", stderr(&output));
    }
}

/// Without a list the bash counts no item, so an ADR it would count, with a NUL byte that awk
/// reads otherwise, refuses nothing: the template reports `absent` alone, as its bash does.
#[test]
fn budget_reads_no_item_without_a_list() {
    let fixture = budget_fixture("budget-no-list", true, "");
    std::fs::remove_file(fixture.root().join("docs/budget.txt")).expect("removed");
    fixture.write("docs/adr/NUC-x.md", "");
    std::fs::write(
        fixture.root().join("docs/adr/NUC-x.md"),
        b"# x\n## Decision\nd\0\n",
    )
    .expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(out.ends_with("[budget/list:absent]\n"), "{out}");
}

/// A skill linked outside the repository is tested as `-d` tests it, which reads nothing, and is
/// not decided where its text is read: in the template, which reads every item. A derived project
/// reads no item, so it passes whether its list names the skill or not.
/// Verifies: API-budget-silent-on-derived-trees
#[cfg(unix)]
#[test]
fn budget_refuses_a_skill_outside_the_repository_only_where_it_reads_it() {
    let outside = Fixture::new("budget-outside-skill");
    outside.write("shared/SKILL.md", "a b\n");
    let fixture = budget_fixture("budget-linked-skill", true, "1 AGENTS.md\n");
    let setup = fixture.root().join("TEMPLATE-SETUP.md");
    let derived = |fixture: &Fixture| {
        std::fs::remove_file(&setup).expect("removed");
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), "");
        std::fs::write(&setup, "").expect("written");
    };
    fixture.write("AGENTS.md", "x\n");
    std::fs::create_dir_all(fixture.root().join(".agents/skills")).expect("skills");
    std::os::unix::fs::symlink(
        outside.root().join("shared"),
        fixture.root().join(".agents/skills/shared"),
    )
    .expect("a link");
    derived(&fixture);
    // Without a list, the template tests the skill as `-d` tests it and reads nothing.
    std::fs::remove_file(fixture.root().join("docs/budget.txt")).expect("removed");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output)
            .lines()
            .all(|line| line.ends_with("[budget/list:absent]")),
        "{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output).lines().count(), 1, "{}", stdout(&output));
    fixture.write("docs/budget.txt", "1 AGENTS.md\n1 .agents/skills/shared/\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("outside the repository"),
        "{}",
        stderr(&output)
    );
    derived(&fixture);
    // `AGENTS.md` linked outside is not decided even where its text is not read, without a list,
    // by the decision of review 1 of ticket 14: the shell tests it as the other rules test the
    // files they read.
    std::fs::remove_file(fixture.root().join("docs/budget.txt")).expect("removed");
    std::fs::remove_file(fixture.root().join(".agents/skills/shared")).expect("removed");
    std::fs::remove_file(fixture.root().join("AGENTS.md")).expect("removed");
    outside.write("AGENTS.md", "x\n");
    std::os::unix::fs::symlink(
        outside.root().join("AGENTS.md"),
        fixture.root().join("AGENTS.md"),
    )
    .expect("a link");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("outside the repository"),
        "{}",
        stderr(&output)
    );
    derived(&fixture);
}

/// A skill's directory whose name ends in a line break is named as `$(basename "$d")` names it,
/// the break dropped, and its words are those `find` gives for that name, which no directory has:
/// 0, as the template's bash reports, and 0 too where that name is a regular file.
#[cfg(unix)]
#[test]
fn budget_names_a_skill_as_basename_names_it() {
    let fixture = budget_fixture("budget-skill-name", true, "");
    fixture.write(".agents/skills/foo\n/SKILL.md", "a b\n");
    let want = ".agents/skills/foo/: budget/list: no line in docs/budget.txt — add '0 \
                .agents/skills/foo/', and name it in the hand-off [budget/list:missing]\n";
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), want);
    // Where the cut name is a regular file, `find` reads no directory there either: 0 words.
    fixture.write(".agents/skills/foo", "x\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), want);
}

/// `nuc explain budget/size` gives the first sentence of the rule's explanation.
/// Verifies: G-6
#[test]
fn explain_gives_the_reason_of_the_budget_rules() {
    let fixture = Fixture::new("explain-budget");
    let output = fixture.nuc(&["explain", "budget/size"]);
    assert_eq!(code(&output), Some(0));
    assert!(
        stdout(&output).starts_with(
            "budget/size: Each item of the template's rule text that a line of the list names \
             has the count of words the line records: AGENTS.md"
        ),
        "{}",
        stdout(&output)
    );
    let output = fixture.nuc(&["explain", "budget/list"]);
    assert!(
        stdout(&output).starts_with("budget/list: The list docs/budget.txt"),
        "{}",
        stdout(&output)
    );
}

/// Each budget rule's explanation names both kinds of tree: every finding on the template's,
/// with `TEMPLATE-SETUP.md`, and none on a derived project's.
/// Verifies: API-budget-silent-on-derived-trees
#[test]
fn explain_names_both_kinds_of_tree_for_the_budget_rules() {
    let fixture = Fixture::new("explain-budget-trees");
    for rule in ["budget/list", "budget/size"] {
        let output = fixture.nuc(&["explain", rule]);
        assert_eq!(code(&output), Some(0));
        let out = stdout(&output);
        assert!(
            out.contains("On the template's tree, where TEMPLATE-SETUP.md exists,"),
            "{out}"
        );
        assert!(
            out.contains("on a derived project's tree, without it, the rule reports nothing"),
            "{out}"
        );
    }
}

/// `nuc explain upgrade/file` names the deletion of the budget list from a project without
/// `TEMPLATE-SETUP.md` at a take-up.
/// Verifies: API-upgrade-leaves-clean-merges
#[test]
fn explain_names_the_deletion_of_the_budget_list_by_upgrade() {
    let fixture = Fixture::new("explain-upgrade-budget");
    let output = fixture.nuc(&["explain", "upgrade/file"]);
    assert_eq!(code(&output), Some(0));
    let out = stdout(&output).replace('\n', " ");
    assert!(
        out.contains(
            "in a project without TEMPLATE-SETUP.md it deletes docs/budget.txt at a take-up, \
             writes none"
        ),
        "{out}"
    );
}

/// The boundary rule turned on.
fn boundary_fixture(name: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"boundary/core\"]\n";
    Fixture::project(name, config, README)
}

/// The findings of a run of the boundary rule, each `<file>:<line> <reason>`.
fn boundary_keys(output: &std::process::Output) -> Vec<String> {
    stdout(output)
        .lines()
        .map(|line| {
            let (at, rest) = line.split_once(": boundary/core: ").expect("a finding");
            let reason = rest
                .rsplit_once("[boundary/core:")
                .and_then(|(_, key)| key.strip_suffix(']'))
                .expect("a key");
            format!("{at} {reason}")
        })
        .collect()
}

/// Each form of a call of `gh` the header of the template's `check-boundary.sh` names, the words
/// that hold its letters, a comment line, a trailing comment, and the two known gaps of the
/// quotes, a pattern in a string that matches a call and a ` #` in a string that cuts the line:
/// the lines and reasons are those the template's bash names on the same tree, which reports the
/// directory named in a core script and not in its self-test.
#[test]
fn boundary_reports_each_form_of_a_call_at_the_line_the_bash_names() {
    let script = "gh pr list\n    gh api x\ntrue;gh api x\ntrue && gh api x\necho x |gh api x\n\
                  body=\"$(gh pr view 1)\"\nx=`gh api y`\n( gh api x )\n{ gh api x;}\n! gh api x\n\
                  if gh pr view 1;then :;fi\nwhile read -r l;do gh api \"$l\";done\n\
                  until gh api x;do :;done\nexec gh api x\ncommand gh api x\n\
                  env A=1 B=2 gh api x\ntime gh api x\necho x |xargs gh api\n\
                  GH_PAGER= gh api x\nGH=\"${GH:-gh}\"\n: \"${GH:=gh}\"\nGH=\"${GH-gh}\"\n\
                  GH=gh;\"$GH\" api x\nlocal cli=\"gh\"\nhigh=1;ghost=2\n\
                  NAME=ghost;branch=gh-pages\ngh-pages -d dist;git push origin gh-pages\n\
                  # gh pr list reads .github/x\ngit log # then gh pr list on .github/x\n\
                  grep -E '(^|;)gh ' x\necho 'x;gh api'\necho \"a # b\";gh api x\n\
                  cat .github/CODEOWNERS\n";
    let mut want: Vec<String> = (1..=24)
        .chain([31])
        .map(|n| format!("scripts/check-x.sh:{n} cli"))
        .collect();
    want.push("scripts/check-x.sh:33 adapter".to_owned());
    let fixture = boundary_fixture("boundary-forms");
    fixture
        .write("scripts/check-x.sh", script)
        .write("scripts/test-check-x.sh", "cat .github/x\ngh api\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(boundary_keys(&output), want);
    let first = stdout(&output)
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    assert!(
        first.starts_with(
            "scripts/check-x.sh:1: boundary/core: calls gh, the host's CLI — a core script \
             needs no host; the call belongs in the adapter's directory, .github/scripts/ \
             for GitHub (NUC-"
        ),
        "{first}"
    );
}

/// A Unicode white space character beside `gh` hides no call: `gh<U+2003>api` and `<U+2003>gh
/// api` are calls, a line behind such a space whose first character is `#` is a comment, and a
/// byte of no UTF-8 is read as before; `nuc explain` says what a blank is.
/// Verifies: API-boundary-core-reads-unicode-blanks
#[test]
fn boundary_reads_a_unicode_space_as_a_blank() {
    let fixture = boundary_fixture("boundary-unicode-blanks");
    fixture.write(
        "scripts/check-x.sh",
        "gh\u{2003}api x\n\u{2003}gh api x\n\u{2003}# gh api x\ngit log\u{a0}# gh\nx=1\n",
    );
    let lib = fixture.root().join("scripts/lib");
    std::fs::create_dir_all(&lib).expect("the directory");
    std::fs::write(lib.join("x.sh"), b"\xffx=gh\ngh\xa0api\n").expect("the file");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        boundary_keys(&output),
        [
            "scripts/check-x.sh:1 cli",
            "scripts/check-x.sh:2 cli",
            "scripts/lib/x.sh:1 cli"
        ]
    );
    let output = fixture.nuc(&["explain", "boundary/core"]);
    assert_eq!(code(&output), Some(0));
    assert!(
        stdout(&output).contains("A blank is any Unicode white space character."),
        "{}",
        stdout(&output)
    );
}

/// The core scripts are those the bash's globs and `find` list: each `scripts/*.sh`, a link
/// followed, each file of `scripts/lib/` and `.githooks/`, a hidden one left out, and each regular
/// file `*.sh` below `.agents/skills/`, hidden ones in, no link taken; never a self-test
/// `test-*.sh`, a file of a subdirectory of `scripts/`, nor where `.agents/skills` is itself a
/// link. A last line without a newline is read and a carriage return is a blank, as the
/// template's bash reads them on the same tree.
#[cfg(unix)]
#[test]
fn boundary_reads_the_core_scripts_as_the_bash_lists_them() {
    let fixture = boundary_fixture("boundary-files");
    let call = "git log\ngh api\n";
    for path in [
        "scripts/a.sh",
        "scripts/test-a.sh",
        "scripts/.h.sh",
        "scripts/b.txt",
        "scripts/lib/x",
        "scripts/lib/test-x.sh",
        "scripts/lib/test-x.txt",
        "scripts/lib/.hidden",
        "scripts/lib/sub/y.sh",
        "scripts/lib/a.sh.bak",
        "scripts/host/github/x.sh",
        "scripts/fixtures/check-x.sh",
        "scripts/dir.sh/z.sh",
        ".githooks/pre-push",
        ".githooks/test-h.sh",
        ".agents/skills/s/run.sh",
        ".agents/skills/s/test-run.sh",
        ".agents/skills/s/deep/x/y.sh",
        ".agents/skills/.h/z.sh",
        ".agents/skills/s/.q.sh",
        ".agents/skills/s/SKILL.md",
        ".agents/skills/s/x.SH",
    ] {
        fixture.write(path, call);
    }
    fixture
        .write(".githooks/nuc.blobs", ".github/x\n")
        .write("scripts/c.sh", "x\ngh")
        .write("scripts/d.sh", "gh\r\n");
    let link = |target: &str, path: &str| {
        std::os::unix::fs::symlink(target, fixture.root().join(path)).expect("a link");
    };
    link("run.sh", ".agents/skills/s/link.sh");
    link("s", ".agents/skills/linkdir");
    link("lib/x", "scripts/l.sh");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let want = [
        ".agents/skills/.h/z.sh:2 cli",
        ".agents/skills/s/.q.sh:2 cli",
        ".agents/skills/s/deep/x/y.sh:2 cli",
        ".agents/skills/s/run.sh:2 cli",
        ".githooks/nuc.blobs:1 adapter",
        ".githooks/pre-push:2 cli",
        "scripts/a.sh:2 cli",
        "scripts/c.sh:2 cli",
        "scripts/d.sh:1 cli",
        "scripts/l.sh:2 cli",
        "scripts/lib/a.sh.bak:2 cli",
        "scripts/lib/test-x.txt:2 cli",
        "scripts/lib/x:2 cli",
    ];
    assert_eq!(boundary_keys(&output), want);
    // `.agents/skills` a link: `-d` follows it, and `find` lists the link alone.
    let other = boundary_fixture("boundary-skills-link");
    other.write("real/skills/s/a.sh", "gh\n");
    std::fs::create_dir_all(other.root().join(".agents")).expect(".agents");
    std::os::unix::fs::symlink("../real/skills", other.root().join(".agents/skills"))
        .expect("a link");
    let output = other.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
}

/// What the bash reads otherwise than `nuc` can is not decided: a core script with a NUL byte and
/// `gh`, which grep reads as binary and reports by its version; a core script whose name holds a
/// line break, which the bash's list of paths splits, or, on Linux, is no UTF-8; and a core script
/// linked outside the repository. A NUL byte in a file without `gh` or the directory refuses
/// nothing.
#[cfg(unix)]
#[test]
fn boundary_does_not_decide_what_the_bash_reads_otherwise() {
    /// What a case writes into its fixture.
    type Make<'a> = dyn Fn(&Fixture) + 'a;
    let outside = Fixture::new("boundary-outside");
    outside.write("x.sh", "git log\n");
    let refused = |name: &str, make: &dyn Fn(&Fixture)| {
        let fixture = boundary_fixture(name);
        make(&fixture);
        fixture.nuc(&["check"])
    };
    let nul = |f: &Fixture| {
        std::fs::create_dir_all(f.root().join("scripts")).expect("scripts");
        std::fs::write(f.root().join("scripts/a.sh"), b"gh api\n\0\n").expect("written");
    };
    let quiet = |f: &Fixture| {
        std::fs::create_dir_all(f.root().join("scripts")).expect("scripts");
        std::fs::write(f.root().join("scripts/a.sh"), b"git log\n\0\n").expect("written");
    };
    let broken = |f: &Fixture| {
        f.write("scripts/a\nb.sh", "git log\n");
    };
    let linked = |f: &Fixture| {
        std::fs::create_dir_all(f.root().join("scripts")).expect("scripts");
        std::os::unix::fs::symlink(outside.root().join("x.sh"), f.root().join("scripts/o.sh"))
            .expect("a link");
    };
    let latin = |f: &Fixture| {
        let name = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"\xe4.sh");
        std::fs::create_dir_all(f.root().join("scripts")).expect("scripts");
        std::fs::write(f.root().join("scripts").join(name), "git log\n").expect("written");
    };
    let mut cases: Vec<(&str, &Make<'_>, &str)> = vec![
        ("boundary-nul", &nul, "holds a NUL byte"),
        ("boundary-break", &broken, "holds a line break"),
        ("boundary-linked", &linked, "outside the repository"),
    ];
    if cfg!(target_os = "linux") {
        cases.push(("boundary-latin", &latin, "no UTF-8"));
    }
    for (name, make, why) in cases {
        let output = refused(name, make);
        assert_eq!(code(&output), Some(2), "{name}: {}", stdout(&output));
        assert!(stderr(&output).contains(why), "{name}: {}", stderr(&output));
    }
    let output = refused("boundary-quiet", &quiet);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

/// The checks are read for their tables only where a rule turned on reads them: a check under
/// `scripts/` whose name holds a line break, which `nuc check` does not decide where it reads the
/// checks, refuses nothing on a tree whose `nuc.toml` turns on only `docs/template-release`; on
/// one that turns on `docs/check-tables`, it is not decided.
#[cfg(unix)]
#[test]
fn the_checks_are_read_for_their_tables_only_where_a_rule_reads_them() {
    for (rule, decided) in [
        ("docs/template-release", true),
        ("docs/check-tables", false),
    ] {
        let config = format!("minimum = \"0.0.0\"\nrules = [\"{rule}\"]\n");
        let name = format!("tables-read-{}", rule.replace('/', "-"));
        let fixture = Fixture::project(&name, &config, README);
        fixture.write("scripts/check-a\nb.sh", "true\n");
        let output = fixture.nuc(&["check"]);
        let err = stderr(&output);
        if decided {
            assert_eq!(code(&output), Some(0), "{rule}: {err}");
        } else {
            assert_eq!(code(&output), Some(2), "{rule}: {err}");
            assert!(err.contains("holds a line break"), "{rule}: {err}");
        }
    }
}

/// The blob list of the hooks is read only where a rule turned on reads it: a list
/// `.githooks/nuc.blobs` linked outside the repository refuses nothing on a tree whose `nuc.toml`
/// turns on only `docs/template-release`; on one that turns on `hooks/pin`, it is not decided.
#[cfg(unix)]
#[test]
fn the_hook_list_is_read_only_where_a_rule_reads_it() {
    let outside = Fixture::new("hook-list-outside");
    outside.write("nuc.blobs", "release v0.4.0\n");
    for (rule, decided) in [("docs/template-release", true), ("hooks/pin", false)] {
        let config = format!("minimum = \"0.0.0\"\nrules = [\"{rule}\"]\n");
        let name = format!("hook-list-read-{}", rule.replace('/', "-"));
        let fixture = Fixture::project(&name, &config, README);
        std::fs::create_dir_all(fixture.root().join(".githooks")).expect("the hooks' directory");
        std::os::unix::fs::symlink(
            outside.root().join("nuc.blobs"),
            fixture.root().join(".githooks/nuc.blobs"),
        )
        .expect("a link");
        let output = fixture.nuc(&["check"]);
        let err = stderr(&output);
        if decided {
            assert_eq!(code(&output), Some(0), "{rule}: {err}");
        } else {
            assert_eq!(code(&output), Some(2), "{rule}: {err}");
            assert!(err.contains("outside the repository"), "{rule}: {err}");
        }
    }
}

/// `nuc explain boundary/core` gives the first sentence of the rule's explanation.
/// Verifies: G-6
#[test]
fn explain_gives_the_reason_of_the_boundary_rule() {
    let fixture = Fixture::new("explain-boundary");
    let output = fixture.nuc(&["explain", "boundary/core"]);
    assert_eq!(code(&output), Some(0));
    assert!(
        stdout(&output).starts_with(
            "boundary/core: No code line of a core script calls gh, the host's CLI, or names the \
             adapter's directory .github/"
        ),
        "{}",
        stdout(&output)
    );
}

/// The rules of the GitHub adapter's check turned on, `docs/opens-no-issue` beside them, on a
/// tree of v0.19.0 with the base of the template's table `check-github.txt`: the required checks
/// name the one job, which runs the list `nuc` carries.
fn github_fixture(name: &str) -> Fixture {
    let config = "minimum = \"0.3.0\"\nrules = [\"github/check-lists\", \"github/template-identity\", \
                  \"github/opens-no-issue\", \"docs/opens-no-issue\"]\n";
    let fixture = Fixture::project(name, config, README);
    fixture
        .write(
            "CONTRIBUTING.md",
            "# Contributing\n\n## Repository settings\n\n<!-- required-checks begin -->\n`docs`\n\
             <!-- required-checks end -->\n",
        )
        .write(
            ".github/workflows/checks.yml",
            &format!("jobs:\n  docs:\n    steps:\n{GATE_STEP}"),
        );
    fixture
}

/// The one-line step that runs the list `nuc` carries.
const GATE_STEP: &str = "      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n";

/// The findings of a run, each `<file>[:<line>] <key>`.
fn github_keys(output: &std::process::Output) -> Vec<String> {
    stdout(output)
        .lines()
        .map(|line| {
            let (at, rest) = line.split_once(": ").expect("a finding");
            let key = rest
                .rsplit_once(" [")
                .and_then(|(_, key)| key.strip_suffix(']'))
                .expect("a key");
            format!("{at} {key}")
        })
        .collect()
}

/// A job that runs a script beside the list, a job that does not run it, and a job with a matrix
/// that the required checks name by its bare name: `github/check-lists` reports them as the
/// template's bash of v0.15.0 does on the same tree, worded as it words them.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn github_check_lists_reports_a_direct_script_an_inline_job_and_a_bare_matrix_name() {
    let fixture = github_fixture("github-lists");
    fixture
        .write(
            ".github/workflows/checks.yml",
            &format!(
                "jobs:\n  docs:\n    steps:\n{GATE_STEP}      - run: bash scripts/check-docs.sh\n  \
                 build:\n    steps:\n      - run: make\n  test:\n    strategy:\n      matrix:\n        \
                 os: [a, b]\n    steps:\n{GATE_STEP}"
            ),
        )
        .write(
            "CONTRIBUTING.md",
            "# Contributing\n\n<!-- required-checks begin -->\n`docs`, `build`, `test`\n\
             <!-- required-checks end -->\n",
        );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).lines().collect::<Vec<_>>(),
        [
            ".github/workflows/checks.yml: github/check-lists: job 'docs' runs \
             scripts/check-docs.sh itself — a gate job runs the list of template release v0.19.0 \
             on a one-line 'run: nuc gate --ci' step [github/check-lists:direct]",
            ".github/workflows/checks.yml: github/check-lists: job 'build' does not run the list \
             of template release v0.19.0 on a one-line 'run: nuc gate --ci' step — the local gate \
             cannot run what it does [github/check-lists:inline]",
            "CONTRIBUTING.md: github/check-lists: required check 'test' is a job with a \
             matrix, which reports as 'test (<values>)' — name each check run \
             [github/check-lists:matrix]",
        ]
    );
}

/// A workflow `nuc.toml` names as no gate may run a script a `[[check]]` table runs or an entry
/// of the list `nuc` carries ports, but not another; a gate job that runs a host's check beside
/// the list runs it directly.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn github_check_lists_holds_a_published_script_to_the_tables_and_the_list() {
    let fixture = github_fixture("github-published");
    let script = "#!/usr/bin/env bash\necho\n";
    fixture
        .write(
            "nuc.toml",
            "minimum = \"0.3.0\"\nrules = [\"github/check-lists\", \"github/template-identity\", \
             \"github/opens-no-issue\", \"docs/opens-no-issue\"]\n\
             not_gates = [\".github/workflows/release.yml\"]\n\n[[check]]\nlabel = \"Sign\"\n\
             run = [\"bash\", \"scripts/sign.sh\", \"--key\", \"x\"]\n",
        )
        .write("scripts/host/github/check-github.sh", script)
        .write("scripts/sign.sh", script)
        .write("scripts/release.sh", script)
        .write(
            ".github/workflows/release.yml",
            "on: [push]\njobs:\n  publish:\n    steps:\n      - run: make dist\n      - run: bash \
             scripts/host/github/check-github.sh\n      - run: bash scripts/sign.sh --key x\n      \
             - run: bash scripts/release.sh\n      - run: bash scripts/check-docs.sh\n",
        )
        .write(
            ".github/workflows/checks.yml",
            &format!(
                "jobs:\n  docs:\n    steps:\n{GATE_STEP}      - run: bash \
                 scripts/host/github/check-github.sh\n"
            ),
        );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        github_keys(&output),
        [
            ".github/workflows/checks.yml github/check-lists:direct",
            "nuc.toml github/check-lists:unrun",
        ]
    );
    assert!(
        stdout(&output).contains(
            "nuc.toml: github/check-lists: no [[check]] runs 'scripts/release.sh' and no entry of \
             template release v0.19.0 ports it, though a workflow under 'not_gates' runs it — CI \
             and the local gate disagree [github/check-lists:unrun]"
        ),
        "{}",
        stdout(&output)
    );
}

/// A tree done with its setup whose `.github/CODEOWNERS` still holds the TODO and no active rule:
/// `github/template-identity` reports both, as the template's bash does on the same tree.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn github_template_identity_reports_the_code_owners_todo_after_setup() {
    let fixture = github_fixture("github-identity");
    fixture.write(
        ".github/CODEOWNERS",
        "# TODO: add a code owner and uncomment the rules.\n# /docs/ @owner\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        github_keys(&output),
        [
            ".github/CODEOWNERS github/template-identity:instruction",
            ".github/CODEOWNERS github/template-identity:codeowners",
        ]
    );
}

/// An issue opener in a workflow of the template while the setup runs is
/// `github/opens-no-issue`'s, at the line the template's bash names, and `docs/opens-no-issue`
/// does not report it, while it still reports a script's.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn github_opens_no_issue_takes_the_workflows() {
    let fixture = github_fixture("github-opens");
    fixture
        .write("TEMPLATE-SETUP.md", "# Setup\n")
        .write(
            ".github/workflows/checks.yml",
            &format!(
                "jobs:\n  docs:\n    steps:\n{GATE_STEP}      - run: gh issue create --title x\n"
            ),
        )
        .write("scripts/x.sh", "#!/usr/bin/env bash\ngh issue create\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let mut keys = github_keys(&output);
    keys.sort();
    assert_eq!(
        keys,
        [
            ".github/workflows/checks.yml:5 github/opens-no-issue:cli",
            "scripts/x.sh:2 docs/opens-no-issue:cli",
        ]
    );
}

/// `nuc explain` gives the first sentence of the explanation of each rule of the adapter.
/// Verifies: G-6
#[test]
fn explain_gives_the_reason_of_the_github_rules() {
    let fixture = Fixture::new("explain-github");
    for (rule, start) in [
        (
            "github/check-lists",
            "github/check-lists: Every job of a workflow under .github/workflows/ runs the list \
             nuc carries on a one-line 'run: nuc gate --ci' step",
        ),
        (
            "github/template-identity",
            "github/template-identity: Once TEMPLATE-SETUP.md is gone, .github/CODEOWNERS has an \
             active rule",
        ),
        (
            "github/opens-no-issue",
            "github/opens-no-issue: While TEMPLATE-SETUP.md exists, no text file of the template \
             under .github/",
        ),
    ] {
        let output = fixture.nuc(&["explain", rule]);
        assert_eq!(code(&output), Some(0));
        assert!(stdout(&output).starts_with(start), "{}", stdout(&output));
    }
}

/// `nuc explain docs/check-tables` gives the first sentence of the rule's explanation.
/// Verifies: G-6
#[test]
fn explain_gives_the_reason_of_check_tables() {
    let fixture = Fixture::new("explain-check-tables");
    let output = fixture.nuc(&["explain", "docs/check-tables"]);
    assert_eq!(code(&output), Some(0));
    assert!(
        stdout(&output).starts_with(
            "docs/check-tables: On a tree without the runner, as every template release from \
             v0.15.0 ships it, the template has no check of its own with rule keys, so the rule \
             holds nothing of the template's there, and only the checks a project writes itself. \
             Every check <dir>/check-<name>.sh but check-all.sh whose text holds a rule key, \
             '[<area>/<rule>:<reason>]', has a table <dir>/fixtures/check-<name>.txt or \
             check-<name>-*.txt, and its self-test <dir>/test-check-<name>.sh names one on a line \
             that is no comment."
        ),
        "{}",
        stdout(&output)
    );
}

#[test]
fn an_unknown_command_refuses_with_the_usage() {
    let fixture = Fixture::new("usage");
    for args in [
        &[][..],
        &["chek"],
        &["check", "--repo"],
        &["check", "extra"],
    ] {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(2), "{args:?}");
        assert!(stderr(&output).contains("usage: nuc check"), "{args:?}");
    }
}

#[test]
fn a_readme_that_is_no_utf8_is_read_byte_by_byte() {
    let fixture = Fixture::project("latin-1", CONFIG, README);
    let bytes = b"Caf\xe9\n\n- **Template release:** v0.19.0\n";
    std::fs::write(fixture.root().join("README.md"), bytes).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

#[test]
fn a_readme_with_a_nul_byte_is_not_decided() {
    let fixture = Fixture::project("nul", CONFIG, README);
    let bytes = b"- **Template release:** v0.19.0\n\0\n";
    std::fs::write(fixture.root().join("README.md"), bytes).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert!(stderr(&output).contains("NUL byte"), "{}", stderr(&output));
}

#[test]
fn an_adr_with_a_nul_byte_is_not_decided_and_names_the_file() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-header\"]\n";
    let fixture = Fixture::project("adr-nul", config, README);
    fixture.write(
        "docs/adr/0001-a.md",
        &format!("# {}: A\n\n- **Status:** 🟢 accepted\n", id("0001")),
    );
    std::fs::write(
        fixture.root().join("docs/adr/0002-b.md"),
        format!("# {}\n\0\n", id("0002")),
    )
    .expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert!(
        stderr(&output).contains("0002-b.md: holds a NUL byte"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn the_rules_of_the_record_report_end_to_end() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-index\", \"docs/adr-header\"]\n";
    let fixture = Fixture::project("adr-record", config, README);
    let (a, c) = (cat_id("SEC", "a"), cat_id("SEC", "c"));
    fixture.write(
        "docs/adr/README.md",
        &format!(
            "| ADR | Title | Applies to | Status |\n|---|---|---|---|\n| [{a}]({a}.md) | A | every commit | 🟢 accepted |\n"
        ),
    );
    fixture.write(
        &format!("docs/adr/{a}.md"),
        &format!("# {a}: A\n\n- **Status:** 🟢 proposed\n- **Applies to:** every commit\n"),
    );
    fixture.write(
        &format!("docs/adr/{c}.md"),
        &format!("# {c}: C\n\n- **Status:** 🟢 accepted\n- **Applies to:** x\n"),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    for line in [
        format!(
            "docs/adr/README.md: docs/adr-index: ADR index: file '{c}.md' exists but is not listed in the index"
        ),
        format!(
            "docs/adr/{a}.md: docs/adr-header: status line reads '🟢 proposed', but 🟢 means 'accepted'"
        ),
    ] {
        assert!(
            out.lines().any(|l| l.starts_with(&line)),
            "missing {line}:\n{out}"
        );
    }
}

/// A project whose nuc.toml turns on the rules of the record, with the index and one ADR.
fn record(name: &str, row_target: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-index\", \"docs/adr-header\"]\n";
    let fixture = Fixture::project(name, config, README);
    let a = cat_id("SEC", "a");
    let row = format!("| [{a}]({row_target}) | A | every commit | 🟢 accepted |\n");
    fixture.write(
        "docs/adr/README.md",
        &format!("| ADR | Title | Applies to | Status |\n|---|---|---|---|\n{row}"),
    );
    fixture.write(
        &format!("docs/adr/{a}.md"),
        &format!("# {a}: A\n\n- **Status:** 🟢 accepted\n- **Applies to:** every commit\n"),
    );
    fixture
}

#[test]
fn a_binary_file_beside_the_adrs_is_not_read() {
    let fixture = record("adr-png", &format!("{}.md", cat_id("SEC", "a")));
    std::fs::write(
        fixture.root().join("docs/adr/diagram.png"),
        b"\x89PNG\r\n\x1a\n\0\0",
    )
    .expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[test]
fn a_row_target_resolves_as_the_bash_s_file_test_resolves_it() {
    let a = cat_id("SEC", "a");
    let fixture = record("adr-dot", &format!("./{a}.md"));
    let output = fixture.nuc(&["check"]);
    let out = stdout(&output);
    assert!(!out.contains("no such ADR file exists"), "{out}");
    assert!(
        out.contains(&format!("row for {a} links to './{a}.md'")),
        "{out}"
    );
}

/// Verifies: Q-12
#[test]
fn a_row_target_outside_the_repository_is_not_decided() {
    // A file beside the fixture, outside its repository, which a row reaches from docs/adr/.
    let probe = Fixture::new("adr-outside-probe");
    let outside = probe.root().join("outside.md");
    std::fs::write(&outside, "- **Status:** 🟢 accepted\n").expect("written");
    let up = format!(
        "../../../{}/outside.md",
        probe
            .root()
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a name")
    );
    let fixture = record("adr-outside", &up);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("outside the repository"),
        "{}",
        stderr(&output)
    );
}

/// A project whose nuc.toml turns on the reference rule, which reads every text file.
fn references(name: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-refs\"]\n";
    Fixture::project(name, config, README)
}

/// A reference to an ADR that does not exist.
fn missing_reference() -> String {
    format!("See {}.\n", cat_id("SEC", "y-rule"))
}

#[test]
fn the_text_files_are_those_git_lists_that_grep_reads_as_text() {
    let fixture = references("text-files");
    fixture.write(".gitignore", "ignored.md\n");
    fixture.write("ignored.md", &missing_reference());
    fixture.write("untracked.md", &missing_reference());
    fixture.write("blank.md", "\n\n\n");
    let mut binary = missing_reference().into_bytes();
    binary.extend_from_slice(b"\0");
    std::fs::write(fixture.root().join("early-nul.bin"), binary).expect("written");
    let output = fixture.nuc(&["check"]);
    let out = stdout(&output);
    assert!(out.contains("untracked.md:1: docs/adr-refs: "), "{out}");
    assert!(!out.contains("ignored.md"), "{out}");
    assert!(!out.contains("early-nul.bin"), "{out}");
    assert_eq!(code(&output), Some(1));
}

/// A hook the blob list pins is no text file, on a tree of a release and on one `unreleased`.
#[test]
fn a_hook_the_blob_list_pins_is_no_text_file() {
    // A citation of no ADR, a reference to no section of the rule file, and an issue opened by
    // the hook, each assembled so that the gate does not read them here: each a finding of one of
    // the three rules that read the text files.
    let hook = format!(
        "# See {}.\n# See {}, section 9.\ngh issue create --title x\n",
        format_args!("{}-y-rule", "SEC"),
        "AGENTS.md"
    );
    let list = format!(
        "release v1.0.0\n{} pre-push\n{} own\n",
        "0".repeat(40),
        "0".repeat(40)
    );
    let rules = ["docs/adr-refs", "docs/section-refs", "docs/opens-no-issue"];
    let reports = |out: &str, file: &str, rule: &str| {
        out.lines().any(|line| {
            line.starts_with(&format!("{file}:")) && line.contains(&format!(": {rule}: "))
        })
    };
    for (release, found) in [("v0.19.0", false), ("unreleased", false)] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let config = format!(
            "minimum = \"0.0.0\"\nrules = [{}]\n",
            rules.map(|rule| format!("\"{rule}\"")).join(", ")
        );
        let fixture = Fixture::project(&format!("pinned-{release}"), &config, &readme);
        fixture.write("AGENTS.md", "# Agents\n\n## 1. One\n");
        fixture.write("TEMPLATE-SETUP.md", "# Setup\n");
        fixture.write(".githooks/pre-push", &hook);
        fixture.write(".githooks/own", &hook);
        fixture.write(".githooks/nuc.blobs", &list);
        let output = fixture.nuc(&["check"]);
        let out = stdout(&output);
        for rule in rules {
            assert_eq!(
                reports(&out, ".githooks/pre-push", rule),
                found,
                "{release}, {rule}: {out}"
            );
            // A file the list names that is no hook of the five is read like any file.
            assert!(
                reports(&out, ".githooks/own", rule),
                "{release}, {rule}: {out}"
            );
        }
    }
}

/// `docs/adr-refs` fails a citation of a superseded ADR outside the record whose line does not name
/// the successor outside a code span; a file `.gitattributes` marks `linguist-generated` is
/// exempt.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn adr_refs_fails_a_citation_of_a_superseded_adr_without_its_successor() {
    let (old, new) = (cat_id("SEC", "old-rule"), cat_id("SEC", "new-rule"));
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-refs\"]\n";
    for (release, found) in [("v0.19.0", true), ("unreleased", true)] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("inactive-{release}"), config, &readme);
        fixture
            .write(
                &format!("docs/adr/{old}.md"),
                &format!("# {old}: x\n\n- **Status:** ⚪ superseded by [{new}]({new}.md)\n"),
            )
            .write(
                &format!("docs/adr/{new}.md"),
                &format!("# {new}: x\n\n- **Status:** 🟢 accepted\n"),
            )
            .write(
                "CONTRIBUTING.md",
                &format!(
                    "# C\n\nSee {old}.\nSee {old}, now [{new}]({new}.md).\nSee {old}, now `{new}`.\n"
                ),
            )
            .write("CHANGELOG.md", &format!("See {old}.\n"))
            .write(".gitattributes", "CHANGELOG.md linguist-generated\n");
        let output = fixture.nuc(&["check"]);
        let out = stdout(&output);
        let want = if found {
            format!(
                "CONTRIBUTING.md:3: docs/adr-refs: cites '{old}', which is superseded by {new} — \
                 cite the successor on this line (NUC-adrs-are-named-by-category §6) \
                 [docs/adr-refs:inactive]\n\
                 CONTRIBUTING.md:5: docs/adr-refs: cites '{old}', which is superseded by {new} — \
                 cite the successor on this line (NUC-adrs-are-named-by-category §6) \
                 [docs/adr-refs:inactive]\n"
            )
        } else {
            String::new()
        };
        assert_eq!(out, want, "{release}: {}", stderr(&output));
        assert_eq!(code(&output), Some(if found { 1 } else { 0 }), "{release}");
    }
}

/// `docs/adr-refs` reports nothing on a file a release may outlive: a hook the blob list of the
/// hooks pins, and a file `.gitattributes` marks `linguist-generated`, even where a line names an
/// ADR the tree lacks. The same line in a file that is neither fails as `unmatched`.
/// Verifies: API-floor-at-v0-19-0
#[test]
fn adr_refs_passes_a_pinned_or_generated_file_that_names_an_adr_the_tree_lacks() {
    let gone = cat_id("SEC", "gone-rule");
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-refs\"]\n";
    let fixture = Fixture::project("adr-refs-outlived", config, README);
    let blob = "0".repeat(40);
    let line = format!("# See {gone}.\n");
    fixture
        .write(".githooks/nuc.blobs", &format!("{blob} pre-push\n"))
        .write(".githooks/pre-push", &line)
        .write("tests/tables/copy.txt", &line)
        .write(".gitattributes", "tests/tables/** linguist-generated\n")
        .write("notes.txt", &line);
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output),
        format!(
            "notes.txt:1: docs/adr-refs: reference '{gone}' matches no ADR file in docs/adr/ \
             [docs/adr-refs:unmatched]\n"
        ),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
}

/// The fixture of `docs/adr-clauses`: a `NUC-` ADR whose Decision holds clauses 1 to 8, one
/// without a `## Decision` heading, and one that is no UTF-8; outside `docs/adr/`, a citation of
/// each, in prose, in a Markdown link, and in a code span; the same citation in a file under
/// `docs/adr/` and in one `.gitattributes` marks `linguist-generated`.
fn adr_clauses_fixture(name: &str, config: &str) -> (Fixture, [String; 2]) {
    let (x, y, z, gone) = (
        cat_id("NUC", "x-rule"),
        cat_id("NUC", "y-rule"),
        cat_id("NUC", "z-rule"),
        cat_id("NUC", "gone-rule"),
    );
    let decided: String = (1..=8)
        .map(|n| format!("{n}. **Clause {n}.** text\n"))
        .collect();
    let fixture = Fixture::project(name, config, README);
    fixture
        .write(
            &format!("docs/adr/{x}.md"),
            &format!(
                "# {x}: x\n\n- **Status:** 🟢 accepted\n\n## Context\n\n9. **Not here.** c\n\n\
                 ## Decision\n\n{decided}\n## Enforcement\n\n10. **Nor here.** e\n"
            ),
        )
        .write(
            &format!("docs/adr/{y}.md"),
            &format!("# {y}: y\n\n- **Status:** 🟢 accepted\n\n## Choice\n\n1. **One.** a\n"),
        )
        .write(
            "CONTRIBUTING.md",
            &format!(
                "# C\n\nSee {x} §9.\nSee {x} §2, §9.\nSee {x} §9 and again {x} §9.\n\
                 See [{x} §9]({x}.md).\nSee `{x} §9`.\nSee {x} §8 and {x} §1, §4.\n\
                 See {y} §1.\nSee {z} §42.\nSee {gone} §1.\nSee clause 9 of {x}.\n"
            ),
        )
        .write("docs/adr/notes/x.md", &format!("See {x} §9.\n"))
        .write(
            &format!("docs/adr/{}.md", cat_id("OPS", "own-rule")),
            &format!("# Own\n\nSee {x} §9.\n"),
        )
        .write("CHANGELOG.md", &format!("See {x} §9.\n"))
        .write(".gitattributes", "CHANGELOG.md linguist-generated\n");
    let mut undecodable = format!("# {z}: z\n\n## Decision\n\n1. **One.** a\n").into_bytes();
    undecodable.push(0xff);
    std::fs::write(fixture.root().join(format!("docs/adr/{z}.md")), undecodable)
        .expect("the file is written");
    (fixture, [x, y])
}

/// `docs/adr-clauses`, where `nuc.toml` names it, fails a citation outside `docs/adr/` of a
/// clause the file of its `NUC-` ADR does not hold, once a line for each clause: in prose and in
/// the text of a Markdown link, not in a code span, nor under `docs/adr/`, nor in a file marked
/// `linguist-generated`. An identifier without a file gives no finding; a file without a Decision
/// holds no clause, and one that is no UTF-8 holds every one.
/// Verifies: API-clause-citations-name-held-clauses
#[test]
fn adr_clauses_fails_a_citation_of_a_clause_the_adr_does_not_hold() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-clauses\"]\n";
    let (fixture, [x, y]) = adr_clauses_fixture("adr-clauses", config);
    let output = fixture.nuc(&["check"]);
    let absent = |line: usize, id: &str, clause: u32, holds: &str| {
        format!(
            "CONTRIBUTING.md:{line}: docs/adr-clauses: cites clause {clause} of {id}, which \
             docs/adr/{id}.md does not hold: it holds {holds} \
             (API-clause-citations-name-held-clauses) [docs/adr-clauses:absent]\n"
        )
    };
    let eight = "clauses 1, 2, 3, 4, 5, 6, 7, 8";
    assert_eq!(
        stdout(&output),
        [
            absent(3, &x, 9, eight),
            absent(4, &x, 9, eight),
            absent(5, &x, 9, eight),
            absent(6, &x, 9, eight),
            absent(9, &y, 1, "no clause"),
        ]
        .concat(),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
}

/// `docs/adr-clauses` ships off: on the same tree, a `nuc.toml` that does not name it gives no
/// finding of it, and `nuc explain` prints its text, which says so and names its ADR.
/// Verifies: API-clause-citations-name-held-clauses
#[test]
fn adr_clauses_reports_nothing_where_nuc_toml_does_not_name_it() {
    let (fixture, _) = adr_clauses_fixture("adr-clauses-off", support::CONFIG);
    let output = fixture.nuc(&["check"]);
    assert!(
        !stdout(&output).contains("docs/adr-clauses"),
        "{}",
        stdout(&output)
    );
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let output = fixture.nuc(&["explain", "docs/adr-clauses"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.starts_with("docs/adr-clauses: "), "{text}");
    assert!(
        text.contains("API-clause-citations-name-held-clauses"),
        "{text}"
    );
    assert!(text.contains("ships off"), "{text}");
    let output = fixture.nuc(&["explain", "API-clause-citations-name-held-clauses"]);
    assert_eq!(
        stdout(&output),
        "docs/adr-clauses [docs/adr-clauses:absent]\n",
        "{}",
        stderr(&output)
    );
}

/// The fixture of `docs/adr-applies-paths`: proposed project ADRs whose *Applies to* names a path
/// bare, in backticks, in brackets, in emphasis, beside a path in backticks, and over a
/// continuation line, or names none; an untracked one; and an accepted ADR, a `NUC-` ADR, the
/// template, and a file below `docs/adr/` that name a path bare. `Makefile` is tracked, and
/// `Justfile` is not.
fn adr_applies_paths_fixture(name: &str, config: &str) -> Fixture {
    let adr = |slug: &str, status: &str, applies: &str| {
        let id = cat_id("API", slug);
        (
            format!("docs/adr/{id}.md"),
            format!("# {id}: t\n\n- **Status:** {status}\n- **Applies to:** {applies}\n"),
        )
    };
    let proposed = "🟡 proposed";
    let fixture = Fixture::project(name, config, README);
    fixture.write("Makefile", "all:\n");
    for (path, text) in [
        adr("bare-file", proposed, "deny.toml and the build script"),
        adr("quoted-file", proposed, "`deny.toml` and the build script"),
        adr("slash-dir", proposed, "all crates under crates/"),
        adr("host-path", proposed, "the local socket /run/x/node.sock"),
        adr("tracked-name", proposed, "the targets of Makefile"),
        adr("untracked-name", proposed, "the targets of Justfile"),
        adr(
            "beside",
            proposed,
            "`deny.toml`, the bans of Cargo.lock, and `vendor/`",
        ),
        adr(
            "brackets",
            proposed,
            "the pinned toolchain (rust-toolchain.toml).",
        ),
        adr("emphasis", proposed, "the bans of *deny.toml*"),
        adr("strong", proposed, "the entries of **Cargo.lock**"),
        adr("span-and", proposed, "the `a and b/c` span"),
        adr(
            "rule-keys",
            proposed,
            "the rules `docs/a`, `docs/b`, and `docs/c` of `scripts/check-docs.sh`",
        ),
        adr(
            "prose",
            proposed,
            "every check, e.g. the lint, on bash 4.4 or later",
        ),
        adr("twice", proposed, "deny.toml, then deny.toml"),
        adr(
            "continued",
            proposed,
            "the file `a.txt` and\n  the file b.txt",
        ),
        adr("accepted", "🟢 accepted", "deny.toml"),
    ] {
        fixture.write(&path, &text);
    }
    let nuc = cat_id("NUC", "template-one");
    fixture
        .write(
            &format!("docs/adr/{nuc}.md"),
            &format!("# {nuc}: t\n\n- **Status:** 🟡 proposed\n- **Applies to:** deny.toml\n"),
        )
        .write(
            "docs/adr/template.md",
            "# <CAT>-<slug>: t\n\n- **Status:** 🟡 proposed\n- **Applies to:** deny.toml\n",
        )
        .write(
            &format!("docs/adr/old/{}.md", cat_id("API", "old-one")),
            "# t\n\n- **Status:** 🟡 proposed\n- **Applies to:** deny.toml\n",
        );
    let body = cat_id("API", "body-only");
    fixture.write(
        &format!("docs/adr/{body}.md"),
        &format!(
            "# {body}: t\n\n- **Status:** {proposed}\n\n## Context\n\n- **Applies to:** deny.toml\n"
        ),
    );
    fixture.commit("the ADRs");
    let (path, text) = adr("untracked", proposed, "notes.md");
    fixture.write(&path, &text);
    fixture
}

/// `docs/adr-applies-paths`, where `nuc.toml` names it, fails each path the *Applies to* of a
/// proposed project ADR names outside backticks, at the line of the field that holds it: a file
/// with an extension, a directory, a path of the host, a tracked file without extension, in
/// brackets and in emphasis, once for each time it stands, on a continuation line, and in an ADR
/// git does not track yet. A path in backticks, a code span that holds `and`, an abbreviation, a
/// version, and a word that names no tracked file pass; so do an accepted ADR, a `NUC-` ADR, the
/// template, a file below `docs/adr/`, and a line of the field below the header.
/// Verifies: API-applies-paths-stand-in-backticks
#[test]
fn adr_applies_paths_fails_a_bare_path_of_a_proposed_adr() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-applies-paths\"]\n";
    let fixture = adr_applies_paths_fixture("adr-applies-paths", config);
    let output = fixture.nuc(&["check"]);
    let bare = |slug: &str, line: usize, word: &str, item: &str| {
        format!(
            "docs/adr/{}.md:{line}: docs/adr-applies-paths: the Applies to names the path \
             '{word}' outside backticks, in the item '{item}' — write it as `{word}`, since nuc \
             sense binding-adrs reads only a path in backticks \
             (API-applies-paths-stand-in-backticks) [docs/adr-applies-paths:bare]\n",
            cat_id("API", slug)
        )
    };
    assert_eq!(
        stdout(&output),
        [
            bare("bare-file", 4, "deny.toml", "deny.toml"),
            bare("beside", 4, "Cargo.lock", "the bans of Cargo.lock"),
            bare(
                "brackets",
                4,
                "rust-toolchain.toml",
                "the pinned toolchain (rust-toolchain.toml)."
            ),
            bare("continued", 5, "b.txt", "the file b.txt"),
            bare("emphasis", 4, "deny.toml", "the bans of *deny.toml*"),
            bare(
                "host-path",
                4,
                "/run/x/node.sock",
                "the local socket /run/x/node.sock"
            ),
            bare("slash-dir", 4, "crates/", "all crates under crates/"),
            bare("strong", 4, "Cargo.lock", "the entries of **Cargo.lock**"),
            bare("tracked-name", 4, "Makefile", "the targets of Makefile"),
            bare("twice", 4, "deny.toml", "deny.toml"),
            bare("twice", 4, "deny.toml", "then deny.toml"),
            bare("untracked", 4, "notes.md", "notes.md"),
        ]
        .concat(),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
}

/// `docs/adr-applies-paths` ships off: on the same tree, a `nuc.toml` that does not name it gives
/// no finding of it, and `nuc explain` prints its text, which says so and names its ADR. Its
/// `decides` names the ADR, so `nuc explain` with the ADR lists the rule and its key.
/// Verifies: API-applies-paths-stand-in-backticks
#[test]
fn adr_applies_paths_reports_nothing_where_nuc_toml_does_not_name_it() {
    let fixture = adr_applies_paths_fixture("adr-applies-paths-off", support::CONFIG);
    let output = fixture.nuc(&["check"]);
    assert_eq!(stdout(&output), "", "{}", stderr(&output));
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let output = fixture.nuc(&["explain", "docs/adr-applies-paths"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.starts_with("docs/adr-applies-paths: "), "{text}");
    assert!(
        text.contains("API-applies-paths-stand-in-backticks"),
        "{text}"
    );
    assert!(text.contains("ships off"), "{text}");
    let output = fixture.nuc(&["explain", "API-applies-paths-stand-in-backticks"]);
    assert_eq!(
        stdout(&output),
        "docs/adr-applies-paths [docs/adr-applies-paths:bare]\n",
        "{}",
        stderr(&output)
    );
}

/// The full id of the revision in the fixture.
fn rev(fixture: &Fixture, revision: &str) -> String {
    stdout(&fixture.git(&["rev-parse", revision]))
        .trim()
        .to_owned()
}

/// The fixture of `docs/cited-commits`, as the cases of the project's table build it: the root
/// commit `HEAD` holds; a commit a rebase rewrote, with an annotated tag on it; a commit of a
/// branch `HEAD` does not hold; a blob, a tree, and two blobs whose ids share 7 digits. The
/// documents cite each, and the rewritten commit in the forms read and not read, in a project ADR,
/// a `NUC-` ADR, a file outside `docs/`, one that is no Markdown, and one git does not track.
/// Returns the ids of the root, the rewritten commit, and the branch's commit.
fn cited_commits_fixture(name: &str, config: &str) -> (Fixture, [String; 3]) {
    let fixture = Fixture::project(name, config, README);
    let root = rev(&fixture, "HEAD");
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "old"]);
    let old = rev(&fixture, "HEAD");
    fixture.git(&["tag", "-a", "t", "-m", "t"]);
    let tag = rev(&fixture, "t");
    fixture.git(&["reset", "-q", "--soft", &root]);
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "side"]);
    let side = rev(&fixture, "HEAD");
    fixture.git(&["branch", "keep"]);
    fixture.git(&["reset", "-q", "--soft", &root]);
    let blob = |text: &str| {
        let out = fixture.git_with_input(&["hash-object", "-w", "--stdin"], text.as_bytes());
        stdout(&out).trim().to_owned()
    };
    let b = blob("some text\n");
    let (one, two) = (blob("text 25289\n"), blob("text 38457\n"));
    assert_eq!(one[..7], two[..7], "the two blobs share 7 digits");
    let tree = rev(&fixture, "HEAD^{tree}");
    let upper = old.to_uppercase();
    let lines = [
        format!("Begun in {}.", &root[..7]),
        format!("See {root} and {}.", &root[..9]),
        format!("Fixed in {}.", &old[..7]),
        format!("Fixed in {}.", &side[..7]),
        format!("ran imedge-hub-{} there", &old[..7]),
        format!("At `{}`.", &old[..12]),
        format!("From {} to {}.", &root[..7], &old[..7]),
        "The ids deadbeefcafe and 0123456 name nothing.".to_owned(),
        "The node 550e8400-e29b-41d4-a716-446655440000 is known.".to_owned(),
        format!("The blob {} holds it.", &b[..7]),
        format!("The tree {} holds it.", &tree[..7]),
        format!("The tag {} holds it.", &tag[..7]),
        format!("The prefix {} names both.", &one[..7]),
        format!("Fixed in {upper}."),
        format!("g{} and {}z are no SHAs.", &old[..7], &old[..7]),
        format!("At {}.", &old[..6]),
    ];
    let cut = format!("Cut from {}.\n", &old[..7]);
    fixture
        .write("docs/x.md", &(lines.join("\n") + "\n"))
        .write("docs/a/b.md", &format!("At {old}.\n"))
        .write(&format!("docs/adr/{}.md", cat_id("OPS", "x")), &cut)
        .write(&format!("docs/adr/{}.md", cat_id("NUC", "x")), &cut)
        .write("README.md", &format!("{README}\nFixed in {}.\n", &old[..7]))
        .write("docs/x.txt", &cut);
    fixture.commit("the documents");
    fixture.write("docs/u.md", &cut);
    (fixture, [root, old, side])
}

/// The line of a finding of `docs/cited-commits` with the reason, at the file and line.
fn cited(at: &str, word: &str, reason: &str) -> String {
    let (why, key) = if reason == "shallow" {
        (
            "which HEAD does not reach in this shallow clone, where git cannot tell an ancestor \
             beyond its end from a commit no branch holds — fetch the whole history",
            "docs/cited-commits:shallow",
        )
    } else {
        (
            "which HEAD does not reach, as after a rebase rewrote it or where another branch \
             holds it — cite the commit this branch holds",
            "docs/cited-commits:unreachable",
        )
    };
    format!(
        "{at}: docs/cited-commits: cites the commit '{word}', {why} \
         (API-cited-template-commits-pass) [{key}]\n"
    )
}

/// The line of a finding of `docs/cited-commits` on a word that names no object in a shallow
/// clone, at the file and line.
fn no_object(at: &str, word: &str) -> String {
    format!(
        "{at}: docs/cited-commits: cites '{word}', which names no object in this shallow clone, \
         where it may name an ancestor beyond its end — fetch the whole history \
         (API-cited-template-commits-pass) [docs/cited-commits:shallow]\n"
    )
}

/// `docs/cited-commits`, where `nuc.toml` names it, fails each word of a tracked Markdown file
/// under `docs/` that names a commit `HEAD` does not reach, as `unreachable` at its line: one a
/// rebase rewrote, one another branch holds, after a hyphen, in backticks, whole in a
/// subdirectory, and in a project ADR. An ancestor of `HEAD` by 7 digits and by 40, a word of no
/// object, the parts of a UUID, a blob, a tree, a tag, and a prefix two objects share pass. Upper
/// case, a hash inside a longer word, and six digits are not read; nor are a `NUC-` ADR, a file
/// outside `docs/`, one that is no Markdown, and one git does not track.
/// Verifies: API-cited-template-commits-pass
#[test]
fn cited_commits_fails_a_commit_head_does_not_reach() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/cited-commits\"]\n";
    let (fixture, [_, old, side]) = cited_commits_fixture("cited-commits", config);
    let output = fixture.nuc(&["check"]);
    let unreachable = |at: &str, word: &str| cited(at, word, "unreachable");
    assert_eq!(
        stdout(&output),
        [
            unreachable("docs/a/b.md:1", &old),
            unreachable(&format!("docs/adr/{}.md:1", cat_id("OPS", "x")), &old[..7]),
            unreachable("docs/x.md:3", &old[..7]),
            unreachable("docs/x.md:4", &side[..7]),
            unreachable("docs/x.md:5", &old[..7]),
            unreachable("docs/x.md:6", &old[..12]),
            unreachable("docs/x.md:7", &old[..7]),
        ]
        .concat(),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
}

/// In a clone by `git clone --depth 2`, `docs/cited-commits` fails as `shallow` an ancestor beyond
/// the clone's end, which the clone lacks, a commit of another branch `HEAD` does not hold, and a
/// word that names no object, since git cannot tell them from an ancestor; an ancestor within the
/// clone passes. The same words pass or fail as `unreachable` in the full repository. A clone of
/// `HEAD` alone, which holds no cited object, fails each word as `shallow`.
/// Verifies: API-cited-template-commits-pass
#[test]
fn cited_commits_fails_what_a_shallow_clone_cannot_tell_as_shallow() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/cited-commits\"]\n";
    let fixture = Fixture::project("cited-commits-shallow", config, README);
    let root = rev(&fixture, "HEAD");
    // Two commits on the other branch, so that its depth ends before the root too.
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "before side"]);
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "side"]);
    let side = rev(&fixture, "HEAD");
    fixture.git(&["branch", "keep"]);
    fixture.git(&["reset", "-q", "--soft", &root]);
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "a"]);
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "b"]);
    let b = rev(&fixture, "HEAD");
    fixture.write(
        "docs/x.md",
        &format!(
            "Begun in {}.\nFixed in {}.\nAt {}.\nThe id deadbeefcafe names nothing.\n",
            &root[..7],
            &side[..7],
            &b[..7]
        ),
    );
    fixture.commit("the documents");
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output),
        cited("docs/x.md:2", &side[..7], "unreachable"),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
    let source = file_url(&fixture);
    fixture.git(&[
        "clone",
        "-q",
        "--depth",
        "2",
        "--no-single-branch",
        &source,
        "clone",
    ]);
    let clone = fixture.root().join("clone");
    let lacks = support::cleared(&mut std::process::Command::new("git"))
        .arg("-C")
        .arg(&clone)
        .args(["cat-file", "-e", &root])
        .output()
        .expect("git runs");
    assert!(!lacks.status.success(), "the clone lacks the root commit");
    let output = fixture.nuc_in("clone", &["check"]);
    assert_eq!(
        stdout(&output),
        [
            no_object("docs/x.md:1", &root[..7]),
            cited("docs/x.md:2", &side[..7], "shallow"),
            no_object("docs/x.md:4", "deadbeefcafe"),
        ]
        .concat(),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
    // A clone of `HEAD` alone holds no cited object: each word fails as `shallow`, though no
    // commit is left unreached.
    fixture.git(&[
        "clone",
        "-q",
        "--depth",
        "1",
        "--single-branch",
        &source,
        "alone",
    ]);
    let output = fixture.nuc_in("alone", &["check"]);
    assert_eq!(
        stdout(&output),
        [
            no_object("docs/x.md:1", &root[..7]),
            no_object("docs/x.md:2", &side[..7]),
            no_object("docs/x.md:3", &b[..7]),
            no_object("docs/x.md:4", "deadbeefcafe"),
        ]
        .concat(),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
}

/// The URL of the fixture's repository, as git takes it on every host: `file:///C:/…` on Windows.
fn file_url(fixture: &Fixture) -> String {
    let root_path = fixture.root().display().to_string().replace('\\', "/");
    if root_path.starts_with('/') {
        format!("file://{root_path}")
    } else {
        format!("file:///{root_path}")
    }
}

/// `docs/cited-commits` passes a commit `HEAD` does not reach where a ref under `refs/template/`
/// reaches it, as one of the template's: by a branch and by an annotated tag there. A commit a
/// rebase rewrote and one of another branch still fail as `unreachable`. A clone without those
/// refs, where the template's commits name no object, passes them too. A shallow clone that
/// fetched the template's branch passes its commit, and fails the rest as `shallow`.
/// Verifies: API-cited-template-commits-pass
#[test]
fn cited_commits_passes_a_commit_of_the_template() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/cited-commits\"]\n";
    let fixture = Fixture::project("cited-commits-template", config, README);
    let root = rev(&fixture, "HEAD");
    let commit = |message: &str| {
        fixture.git(&["commit", "-q", "--allow-empty", "-m", message]);
        let id = rev(&fixture, "HEAD");
        fixture.git(&["reset", "-q", "--soft", &root]);
        id
    };
    let tagged = commit("tagged in the template");
    fixture.git(&["tag", "-a", "v1", "-m", "v1", &tagged]);
    fixture.git(&[
        "update-ref",
        "refs/template/v1",
        &rev(&fixture, "refs/tags/v1"),
    ]);
    fixture.git(&["tag", "-d", "v1"]);
    let pinned = commit("the template's main");
    fixture.git(&["update-ref", "refs/template/main", &pinned]);
    let old = commit("old");
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "side"]);
    let side = rev(&fixture, "HEAD");
    fixture.git(&["branch", "keep"]);
    fixture.git(&["reset", "-q", "--soft", &root]);
    let words = [&tagged, &pinned, &old, &side, &root].map(|id| id[..7].to_owned());
    let text: String = words
        .iter()
        .map(|word| format!("Cites {word}.\n"))
        .collect();
    fixture.write("docs/x.md", &text);
    fixture.commit("the documents");
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output),
        [
            cited("docs/x.md:3", &words[2], "unreachable"),
            cited("docs/x.md:4", &words[3], "unreachable"),
        ]
        .concat(),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
    let source = file_url(&fixture);
    fixture.git(&["clone", "-q", "--no-single-branch", &source, "clone"]);
    let output = fixture.nuc_in("clone", &["check"]);
    assert_eq!(
        stdout(&output),
        cited("docs/x.md:4", &words[3], "unreachable"),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
    fixture.git(&[
        "clone",
        "-q",
        "--depth",
        "1",
        "--no-single-branch",
        &source,
        "shallow",
    ]);
    let template = "refs/template/main:refs/template/main";
    fixture.git(&[
        "-C", "shallow", "fetch", "-q", "--depth", "1", &source, template,
    ]);
    let output = fixture.nuc_in("shallow", &["check"]);
    assert_eq!(
        stdout(&output),
        [
            no_object("docs/x.md:1", &words[0]),
            no_object("docs/x.md:3", &words[2]),
            cited("docs/x.md:4", &words[3], "shallow"),
            no_object("docs/x.md:5", &words[4]),
        ]
        .concat(),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
    let output = fixture.nuc(&["explain", "docs/cited-commits"]);
    let text = stdout(&output);
    assert!(text.contains("refs/template/"), "{text}");
    assert!(text.contains("API-cited-template-commits-pass"), "{text}");
}

/// The arguments of each git call of `nuc check` on the fixture, a line each, as a git before the
/// one on the `PATH` logs them.
#[cfg(unix)]
fn git_calls_of_check(fixture: &Fixture) -> String {
    let dir = fixture.beside("logging-git");
    std::fs::create_dir_all(&dir).expect("the directory of git");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let git = std::env::split_paths(&path)
        .map(|dir| dir.join("git"))
        .find(|git| git.is_file())
        .expect("git is on the PATH");
    let log = dir.join("calls");
    support::write_script(
        &dir.join("git"),
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
            log.display(),
            git.display()
        ),
    );
    let mut paths = vec![dir.clone()];
    paths.extend(std::env::split_paths(&path));
    let joined = std::env::join_paths(paths).expect("a PATH");
    let output = fixture.nuc_with(&[("PATH", joined.to_str().expect("UTF-8"))], &["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let calls = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    calls
}

/// `docs/cited-commits` ships off: on the same tree, a `nuc.toml` that does not name it gives no
/// finding of it and asks git nothing for it, and `nuc explain` prints its text, which says so and
/// names its ADR. Its `decides` names the ADR, so `nuc explain` with the ADR lists the rule and its
/// keys. A repository without documents passes where it is on.
/// Verifies: API-cited-template-commits-pass
#[test]
fn cited_commits_reports_nothing_where_nuc_toml_does_not_name_it() {
    let (fixture, _) = cited_commits_fixture("cited-commits-off", support::CONFIG);
    let output = fixture.nuc(&["check"]);
    assert_eq!(stdout(&output), "", "{}", stderr(&output));
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    #[cfg(unix)]
    {
        let asked = git_calls_of_check(&fixture);
        assert!(!asked.is_empty(), "the git of the run logs its calls");
        for call in [
            "cat-file --batch-check",
            "--is-ancestor",
            "for-each-ref --count=1 --format=%(refname) --contains",
            "--is-shallow-repository",
        ] {
            assert!(!asked.contains(call), "{call}: {asked}");
        }
    }
    let output = fixture.nuc(&["explain", "docs/cited-commits"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.starts_with("docs/cited-commits: "), "{text}");
    assert!(text.contains("API-cited-template-commits-pass"), "{text}");
    assert!(text.contains("ships off"), "{text}");
    assert!(text.contains("shallow"), "{text}");
    let output = fixture.nuc(&["explain", "API-cited-template-commits-pass"]);
    assert_eq!(
        stdout(&output),
        "docs/cited-commits [docs/cited-commits:unreachable] [docs/cited-commits:shallow]\n",
        "{}",
        stderr(&output)
    );
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/cited-commits\"]\n";
    let empty = Fixture::project("cited-commits-empty", config, README);
    let output = empty.nuc(&["check"]);
    assert_eq!(stdout(&output), "", "{}", stderr(&output));
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

/// The configuration that turns `traceability/named-tests` on.
const NAMED_TESTS_ON: &str = "minimum = \"0.0.0\"\nrules = [\"traceability/named-tests\"]\n";

/// The text of a case of the two tables of named tests with each identifier spelt whole: a colon
/// after two to five capital letters, not preceded by a letter, a digit, or `_`, and before a
/// letter or a digit, reads as a hyphen; `%mark` reads as the marker word and its colon.
fn spelt(text: &str) -> String {
    let text = text.replace("%mark", &format!("{}:", "Verifies"));
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    for (i, c) in text.char_indices() {
        let capitals = bytes[..i]
            .iter()
            .rev()
            .take_while(|b| b.is_ascii_uppercase())
            .count();
        let before = i
            .checked_sub(capitals + 1)
            .map(|at| bytes[at])
            .filter(|b| b.is_ascii_alphanumeric() || *b == b'_');
        let after = bytes.get(i + 1).filter(|b| b.is_ascii_alphanumeric());
        if c == ':' && (2..=5).contains(&capitals) && before.is_none() && after.is_some() {
            out.push('-');
        } else {
            out.push(c);
        }
    }
    out
}

/// The status line of a step `adr` of the tables of named tests.
fn named_tests_status(status: &str) -> String {
    match status {
        "accepted" => "🟢 accepted".to_owned(),
        "proposed" => "🟡 proposed".to_owned(),
        "rejected" => "🔴 rejected".to_owned(),
        _ => match status.strip_prefix("superseded:") {
            Some(by) => format!("⚫ superseded by {by}"),
            None => panic!("no status '{status}'"),
        },
    }
}

/// Whether the line of the output holds each subject, in order, none beside an ASCII letter, a
/// digit, a hyphen, or an underscore; a subject `<file>:<line>` may be the place the line opens
/// with, wherever it stands among them.
fn holds_subjects(line: &str, subjects: &[&str]) -> bool {
    let mut rest = line;
    for subject in subjects {
        if line.starts_with(&format!("{subject}: ")) {
            continue;
        }
        let word =
            |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || "-_".contains(c));
        let Some(at) = rest.match_indices(subject).map(|(at, _)| at).find(|&at| {
            !word(rest[..at].chars().next_back())
                && !word(rest[at + subject.len()..].chars().next())
        }) else {
            return false;
        };
        rest = &rest[at + subject.len()..];
    }
    true
}

/// Each case of a table of named tests that `nuc check` does not hold, on a fixture of its tree
/// whose `nuc.toml` names the rule; a case is decided by the lines that end in one of `keys`, and
/// an `adr` step names tests by the words it lists where `listed` says so, else by its lines.
fn named_tests_disagreements(table: &str, keys: &[&str], listed: bool) -> Vec<String> {
    let mut found = Vec::new();
    for case in table
        .lines()
        .filter(|l| l.starts_with("pass") || l.starts_with("fail"))
    {
        let case = spelt(case);
        let fields: Vec<&str> = case.splitn(4, " | ").collect();
        let [outcome, holds, name, tree] = fields[..] else {
            panic!("a case of four fields: {case}");
        };
        let fixture = Fixture::project("named-tests-case", NAMED_TESTS_ON, README);
        for step in tree.split(" ;; ") {
            let (kind, rest) = step.split_once(' ').expect("a step and its text");
            match kind {
                "adr" => {
                    let mut words = rest.splitn(3, ' ');
                    let (id, status) = (
                        words.next().expect("an id"),
                        words.next().expect("a status"),
                    );
                    let text = words.next().unwrap_or("");
                    let enforcement = if listed {
                        text.split_whitespace()
                            .map(|t| format!("- `{t}`\n"))
                            .collect()
                    } else {
                        format!("{}\n", text.replace(" ⏎ ", "\n"))
                    };
                    fixture.write(
                        &format!("docs/adr/{id}.md"),
                        &format!(
                            "# {id}: decision\n\n- **Status:** {}\n\n## Decision\n\nWe will.\n\n\
                             ## Enforcement\n\n{enforcement}",
                            named_tests_status(status)
                        ),
                    );
                }
                "text" => {
                    let (file, lines) = rest.split_once(' ').unwrap_or((rest, ""));
                    fixture.write(file, &format!("{}\n", lines.replace(" ⏎ ", "\n")));
                }
                _ => panic!("no step '{kind}'"),
            }
        }
        fixture.git(&["add", "-A"]);
        let output = fixture.nuc(&["check"]);
        let out = stdout(&output);
        let lines: Vec<&str> = out
            .lines()
            .filter(|l| keys.iter().any(|k| l.ends_with(&format!("[{k}]"))))
            .collect();
        let decided = code(&output) == Some(if out.is_empty() { 0 } else { 1 });
        let holds = match (outcome, holds) {
            ("pass", "-") => lines.is_empty(),
            ("fail", holds) => {
                let mut subjects: Vec<&str> = holds.split(" @ ").collect();
                let key = subjects
                    .remove(0)
                    .replace("named-test-markers:", "named-tests:");
                matches!(lines[..], [line] if line.ends_with(&format!("[{key}]"))
                    && holds_subjects(line, &subjects))
            }
            _ => panic!("no outcome '{outcome}' with '{holds}'"),
        };
        if !decided || !holds {
            found.push(format!("{name}: {out}{}", stderr(&output)));
        }
    }
    found
}

/// `traceability/named-tests` holds every case of the table of mbrigl/opamp-fleet's
/// `check-named-tests.sh`: a named test and a named field that a file defines pass; one only a
/// comment, a Markdown file, or an ignored file defines fails `undefined` at the ADR's line; one
/// the text places in a file, by ` in `, a run joined by `and`, `(`, or a path and a colon, fails
/// `elsewhere` where that file does not define it; a shorter name, and the names of a proposed,
/// superseded, or rejected ADR, are not read.
/// Verifies: API-named-tests-exist-and-cite
#[test]
fn named_tests_holds_each_case_of_the_table_of_named_tests() {
    let found = named_tests_disagreements(
        include_str!("check.named-tests"),
        &[
            "traceability/named-tests:undefined",
            "traceability/named-tests:elsewhere",
        ],
        false,
    );
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// `traceability/named-tests` holds every case of the table of mbrigl/opamp-fleet's
/// `check-named-test-markers.sh`: a Rust test a named name defines carries the ADR's marker in the
/// comments and attributes directly above it, or fails `unmarked` at its line; a function that is
/// no test is not held, and a helper a macro of its file turns into tests is.
/// Verifies: API-named-tests-exist-and-cite
#[test]
fn named_tests_holds_each_case_of_the_table_of_markers() {
    let found = named_tests_disagreements(
        include_str!("check.named-test-markers"),
        &["traceability/named-tests:unmarked"],
        true,
    );
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A tree whose accepted ADR names a test no file defines, one in a file that does not define
/// it, and a Rust test without the ADR's marker; and an accepted `NUC-` ADR that names a test no
/// file defines, whose tests are `nuc`'s.
fn named_tests_fixture(name: &str, config: &str) -> (Fixture, String) {
    let adr = cat_id("SEC", "a-rule");
    let base = cat_id("NUC", "base-rule");
    let fixture = Fixture::project(name, config, README);
    fixture
        .write(
            &format!("docs/adr/{base}.md"),
            &format!(
                "# {base}: decision\n\n- **Status:** 🟢 accepted\n\n## Enforcement\n\n\
                 `a_test_of_the_template_only` decides it.\n"
            ),
        )
        .write(
            &format!("docs/adr/{adr}.md"),
            &format!(
                "# {adr}: decision\n\n- **Status:** 🟢 accepted\n\n## Decision\n\nWe will.\n\n\
                 ## Enforcement\n\n`one_two_three_four` decides it.\n\
                 `five_six_seven_eight` in `tests/c.rs` decides it.\n\
                 `nine_ten_eleven_twelve` decides it.\n"
            ),
        )
        .write(
            "src/lib.rs",
            "fn five_six_seven_eight() {}\n#[test]\nfn nine_ten_eleven_twelve() {}\n",
        )
        .write("tests/c.rs", "fn other() {}\n");
    (fixture, adr)
}

/// `traceability/named-tests`, where `nuc.toml` names it, fails a named test no file defines and
/// one the text places in a file that does not define it at the ADR's line, and a named Rust test
/// without the ADR's marker at the test's line, each message naming what it found; it reads no
/// `NUC-` ADR.
/// Verifies: API-named-tests-exist-and-cite
#[test]
fn named_tests_fails_a_test_undefined_elsewhere_or_unmarked() {
    let (fixture, adr) = named_tests_fixture("named-tests", NAMED_TESTS_ON);
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output),
        format!(
            "docs/adr/{adr}.md:11: traceability/named-tests: its Enforcement names \
             'one_two_three_four', which no file defines — name the test that holds the decision \
             [traceability/named-tests:undefined]\n\
             docs/adr/{adr}.md:12: traceability/named-tests: its Enforcement names \
             'five_six_seven_eight' in 'tests/c.rs', which does not define it; src/lib.rs does — \
             name the file that does [traceability/named-tests:elsewhere]\n\
             src/lib.rs:3: traceability/named-tests: {adr} names 'nine_ten_eleven_twelve' in its \
             Enforcement, and this test carries no marker that cites it — add one to the comments \
             above the test [traceability/named-tests:unmarked]\n"
        ),
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
}

/// `traceability/named-tests` ships off: on the same tree, a `nuc.toml` that does not name it
/// gives no finding of it, and `nuc explain` prints its text, which says so and names its ADR.
/// `nuc explain` with the ADR lists the rule and its keys.
/// Verifies: API-named-tests-exist-and-cite
#[test]
fn named_tests_reports_nothing_where_nuc_toml_does_not_name_it() {
    let (fixture, _) = named_tests_fixture("named-tests-off", CONFIG);
    let output = fixture.nuc(&["check"]);
    assert_eq!(stdout(&output), "");
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let output = fixture.nuc(&["explain", "traceability/named-tests"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.starts_with("traceability/named-tests: "), "{text}");
    assert!(text.contains("API-named-tests-exist-and-cite"), "{text}");
    assert!(text.contains("ships off"), "{text}");
    let output = fixture.nuc(&["explain", "API-named-tests-exist-and-cite"]);
    assert_eq!(
        stdout(&output),
        "traceability/named-tests [traceability/named-tests:undefined] \
         [traceability/named-tests:elsewhere] [traceability/named-tests:unmarked]\n",
        "{}",
        stderr(&output)
    );
}

/// `docs/adr-refs` passes a mention of a `NUC-` ADR moved whole, with or without a clause, in a
/// Markdown file and in a source file, where the tree holds the file of its own `OPS-` home; a twin
/// without that file fails each mention `unmatched` as before, also where the tree holds the home
/// of another ADR moved whole, and a missing ADR outside the list still fails where the home is a
/// file.
/// Verifies: API-adr-refs-reads-qualified-homes
#[test]
fn adr_refs_passes_an_adr_moved_whole_where_the_tree_holds_its_home() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-refs\"]\n";
    let hooks = cat_id("NUC", "hooks-run-nuc");
    let unmatched = |file: &str, line: usize, id: &str| {
        format!(
            "{file}:{line}: docs/adr-refs: reference '{id}' matches no ADR file in docs/adr/ \
             [docs/adr-refs:unmatched]\n"
        )
    };
    for &(adr, home) in nuc::explain::MOVED_WHOLE {
        // The homes the tree holds: the ADR's own, those of the other ADRs moved whole, none.
        let others: Vec<&str> = nuc::explain::MOVED_WHOLE
            .iter()
            .map(|&(_, other)| other)
            .filter(|&other| other != home)
            .collect();
        assert!(!others.is_empty(), "another ADR is moved whole");
        for (held, homes) in [
            ("own", vec![home]),
            ("others", others),
            ("none", Vec::new()),
        ] {
            let fixture = Fixture::project(&format!("moved-whole-{adr}-{held}"), config, README);
            for id in &homes {
                fixture.write(
                    &format!("docs/adr/{id}.md"),
                    &format!("# {id}: x\n\n- **Status:** 🟢 accepted\n"),
                );
            }
            fixture
                .write("notes.md", &format!("# N\n\nSee {adr}.\nSee {adr} §1.\n"))
                .write(
                    "src/lib.rs",
                    &format!("// See {adr} §1, §2.\n// See ({adr}).\n"),
                );
            let output = fixture.nuc(&["check"]);
            if held == "own" {
                assert_eq!(stdout(&output), "", "{home}: {}", stderr(&output));
                assert_eq!(code(&output), Some(0), "{home}");
                // A missing ADR outside the list fails where the home is a file.
                fixture.write("other.md", &format!("See {hooks} §3.\n"));
                let out = stdout(&fixture.nuc(&["check"]));
                assert_eq!(out, unmatched("other.md", 1, &hooks), "{home}");
                continue;
            }
            let want = [
                unmatched("notes.md", 3, adr),
                unmatched("notes.md", 4, adr),
                unmatched("src/lib.rs", 1, adr),
                unmatched("src/lib.rs", 2, adr),
            ]
            .concat();
            assert_eq!(
                stdout(&output),
                want,
                "{home} ({held}): {}",
                stderr(&output)
            );
            assert_eq!(code(&output), Some(1), "{home} ({held})");
        }
    }
    // The rule decides by an accepted ADR, the predecessor until the successor is accepted, and
    // its explain text names the pass.
    let fixture = references("moved-whole-explain");
    let output = fixture.nuc(&["explain", "docs/adr-refs"]);
    let out = stdout(&output);
    let rule = nuc::explain::all()
        .into_iter()
        .find(|d| d.id == "docs/adr-refs");
    assert!(
        rule.is_some_and(|rule| rule.decides.contains(&"API-adr-refs-reads-qualified-homes")),
        "decides"
    );
    assert!(
        out.contains("A NUC- ADR moved whole passes where docs/adr/ holds its OPS- home."),
        "{out}"
    );
}

/// `docs/adr-refs` passes a reference that matches no ADR file where the bytes
/// ` of hivevm/nuc-tools` follow it, its clause or one backtick between, and no letter, digit,
/// `_`, `-`, or `/` after them: on a derived tree without `OPS-` files, in a shell comment and in a
/// Markdown file outside a code span. The same reference unqualified, or qualified by another
/// repository, fails `unmatched` as before, and a qualified reference to a superseded ADR file
/// fails `inactive` as before.
/// Verifies: API-adr-refs-reads-qualified-homes
#[test]
fn adr_refs_passes_a_reference_qualified_of_hivevm_nuc_tools() {
    let home = cat_id("OPS", "template-corrects-in-place");
    let unmatched = |file: &str, line: usize, id: &str| {
        format!(
            "{file}:{line}: docs/adr-refs: reference '{id}' matches no ADR file in docs/adr/ \
             [docs/adr-refs:unmatched]\n"
        )
    };
    let fixture = references("qualified-home");
    fixture
        .write(
            "scripts/take-up.sh",
            &format!(
                "#!/bin/sh\n# {home} §2 of hivevm/nuc-tools\n# {home} of hivevm/nuc-tools\n\
                 # See `{home} §2` of hivevm/nuc-tools.\n# As {home} §2 of hivevm/nuc-tools.\n\
                 # ({home} of hivevm/nuc-tools), and {home} of hivevm/nuc-tools, too\n"
            ),
        )
        .write(
            "notes.md",
            &format!("# N\n\nSee {home} §2 of hivevm/nuc-tools.\n"),
        );
    let output = fixture.nuc(&["check"]);
    assert_eq!(stdout(&output), "", "{}", stderr(&output));
    assert_eq!(code(&output), Some(0));
    // Unqualified, or qualified by another repository, the reference fails as before.
    fixture.write(
        "scripts/take-up.sh",
        &format!(
            "#!/bin/sh\n# {home} §2\n# {home} §2 of hivevm/other\n\
             # {home} §2 of hivevm/nuc-tools-x\n# {home} §2 of hivevm/nuc-tools/x\n\
             # {home} §2 of hivevm/nuc-toolsx\n# {home} §2  of hivevm/nuc-tools\n\
             # {home} §2 of  hivevm/nuc-tools\n# {home} §2 of hivevm/NUC-tools\n\
             # {home}§2 of hivevm/nuc-tools\n# {home} §2 §3 of hivevm/nuc-tools\n\
             # `{home} §2`` of hivevm/nuc-tools\n# {home} § of hivevm/nuc-tools\n"
        ),
    );
    let output = fixture.nuc(&["check"]);
    let want: String = (2..=13)
        .map(|line| unmatched("scripts/take-up.sh", line, &home))
        .collect();
    assert_eq!(stdout(&output), want, "{}", stderr(&output));
    assert_eq!(code(&output), Some(1));
    // A qualified reference that matches an ADR file decides as before.
    let (old, new) = (cat_id("SEC", "old-rule"), cat_id("SEC", "new-rule"));
    let fixture = references("qualified-superseded");
    fixture
        .write(
            &format!("docs/adr/{old}.md"),
            &format!("# {old}: x\n\n- **Status:** ⚪ superseded by [{new}]({new}.md)\n"),
        )
        .write(
            &format!("docs/adr/{new}.md"),
            &format!("# {new}: x\n\n- **Status:** 🟢 accepted\n"),
        )
        .write(
            "notes.md",
            &format!("# N\n\nSee {old} of hivevm/nuc-tools.\n"),
        );
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output),
        format!(
            "notes.md:3: docs/adr-refs: cites '{old}', which is superseded by {new} — cite the \
             successor on this line (NUC-adrs-are-named-by-category §6) [docs/adr-refs:inactive]\n"
        ),
        "{}",
        stderr(&output)
    );
    // The explain text names the qualified pass.
    let output = fixture.nuc(&["explain", "docs/adr-refs"]);
    let out = stdout(&output);
    assert!(
        out.contains("A reference followed by ' of hivevm/nuc-tools' passes"),
        "{out}"
    );
}

/// `docs/check-tables` holds the keyed checks of `scripts/` and those of a host's subdirectory of
/// `scripts/host/`: a check without a table is `absent`, one whose self-test names its table only
/// in a comment `unread`, and one without a self-test `untested`.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn check_tables_holds_the_checks_of_scripts_and_of_a_host() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/check-tables\"]\n";
    let key = "echo \"[x/rule:why]\"\n";
    let found = |out: &str| -> Vec<String> {
        out.lines()
            .map(|line| {
                let (file, rest) = line.split_once(": docs/check-tables: ").expect("a finding");
                let reason = rest
                    .rsplit_once(":")
                    .expect("a key")
                    .1
                    .trim_end_matches(']');
                format!("{file} {reason}")
            })
            .collect()
    };
    for (release, want) in [
        (
            "v0.19.0",
            &[
                "scripts/check-a.sh absent",
                "scripts/test-check-b.sh unread",
                "scripts/check-c.sh untested",
                "scripts/host/github/check-github.sh absent",
            ][..],
        ),
        (
            "unreleased",
            &[
                "scripts/check-a.sh absent",
                "scripts/test-check-b.sh unread",
                "scripts/check-c.sh untested",
                "scripts/host/github/check-github.sh absent",
            ][..],
        ),
    ] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("check-tables-{release}"), config, &readme);
        fixture
            .write("scripts/check-a.sh", key)
            .write(
                "scripts/test-check-a.sh",
                "T=scripts/fixtures/check-a.txt\n",
            )
            .write("scripts/check-b.sh", key)
            .write("scripts/fixtures/check-b.txt", "# cases\n")
            .write(
                "scripts/test-check-b.sh",
                "  # scripts/fixtures/check-b.txt\n",
            )
            .write("scripts/check-c.sh", key)
            .write("scripts/fixtures/check-c.txt", "# cases\n")
            .write("scripts/check-d.sh", "make test\n")
            .write("scripts/host/github/check-github.sh", key);
        let output = fixture.nuc(&["check"]);
        let out = stdout(&output);
        assert_eq!(found(&out), want, "{release}: {}", stderr(&output));
        assert_eq!(
            code(&output),
            Some(if want.is_empty() { 0 } else { 1 }),
            "{release}"
        );
    }
}

/// `docs/check-tables` holds the checks of each host's directory `find` reaches,
/// one whose name starts with a `.` too, and not those of a host's directory that is a symbolic
/// link, which `find` does not follow; nor those of any host where `scripts/` is a link.
/// Verifies: API-toml-minimum-rules-workflows
#[cfg(unix)]
#[test]
fn check_tables_finds_the_hosts_directories_as_find_does() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/check-tables\"]\n";
    let key = "echo \"[x/rule:why]\"\n";
    let readme = "# Fixture\n\n- **Template release:** v0.19.0\n";
    let fixture = Fixture::project("check-tables-host-dirs", config, readme);
    fixture
        .write("scripts/host/.h/check-h.sh", key)
        .write("other/check-l.sh", key);
    std::os::unix::fs::symlink(
        fixture.root().join("other"),
        fixture.root().join("scripts/host/l"),
    )
    .expect("a link");
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output)
            .lines()
            .map(|line| line.split_once(':').expect("a finding").0)
            .collect::<Vec<_>>(),
        ["scripts/host/.h/check-h.sh"],
        "{}",
        stderr(&output)
    );
    assert_eq!(code(&output), Some(1));
    // Where `scripts/` is itself a link, find reaches no host's directory below it.
    let linked = Fixture::project("check-tables-scripts-linked", config, readme);
    linked.write("real/host/h/check-h.sh", key);
    std::os::unix::fs::symlink(linked.root().join("real"), linked.root().join("scripts"))
        .expect("a link");
    let output = linked.nuc(&["check"]);
    assert_eq!(stdout(&output), "", "{}", stderr(&output));
    assert_eq!(code(&output), Some(0));
}

/// The keys of the findings of `nuc check`, `<file> <rule>:<reason>` a line.
fn keys(out: &str) -> Vec<String> {
    out.lines()
        .map(|line| {
            let file = line.split_once(": ").expect("a finding").0;
            let key = line
                .rsplit_once(" [")
                .expect("a key")
                .1
                .trim_end_matches(']');
            format!("{file} {key}")
        })
        .collect()
}

/// A tree whose CI is one job that runs the list `nuc` carries, as the template's: the workflows
/// are the GitHub adapter's, and `docs/check-lists` reports nothing for them.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn check_lists_reads_no_workflow() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/check-lists\"]\n";
    for (release, want) in [("v0.19.0", &[][..] as &[&str]), ("unreleased", &[][..])] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("lists-one-job-{release}"), config, &readme);
        fixture
            .write(
                ".github/workflows/checks.yml",
                &format!("jobs:\n  checks:\n    steps:\n{GATE_STEP}"),
            )
            .write("scripts/check-docs.sh", "true\n")
            .write(
                "CONTRIBUTING.md",
                "# C\n\n<!-- required-checks begin -->\n`checks`\n<!-- required-checks end -->\n",
            );
        let output = fixture.nuc(&["check"]);
        assert_eq!(
            keys(&stdout(&output)),
            want,
            "{release}: {}",
            stderr(&output)
        );
        assert_eq!(
            code(&output),
            Some(if want.is_empty() { 0 } else { 1 }),
            "{release}"
        );
    }
}

/// The template-finding issue template after the setup is the GitHub adapter's, and
/// `docs/template-identity` reports nothing for it.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn template_identity_leaves_the_finding_form_to_the_adapter() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/template-identity\"]\n";
    for (release, want) in [("v0.19.0", &[][..] as &[&str])] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("identity-form-{release}"), config, &readme);
        for role in ["harness", "toolchain"] {
            let id = cat_id("OPS", &format!("the-{role}"));
            fixture.write(
                &format!("docs/adr/{id}.md"),
                &format!("# {id}: x\n\n- **Status:** 🟢 accepted\n- **Role:** {role}\n"),
            );
        }
        fixture.write(".github/ISSUE_TEMPLATE/template-finding.md", "---\n");
        let output = fixture.nuc(&["check"]);
        assert_eq!(
            keys(&stdout(&output)),
            want,
            "{release}: {}",
            stderr(&output)
        );
    }
}

/// While the setup runs, `docs/opens-no-issue` reads no file under `.github/` and no fixture of a
/// host's subdirectory.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn opens_no_issue_reads_neither_the_adapter_s_files_nor_a_host_s_fixtures() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/opens-no-issue\"]\n";
    for (release, want) in [
        ("v0.19.0", &[][..] as &[&str]),
        ("unreleased", &[][..] as &[&str]),
    ] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("opens-host-{release}"), config, &readme);
        fixture
            .write("TEMPLATE-SETUP.md", "# Setup\n")
            .write(
                ".github/actions/send/action.yml",
                "runs:\n  steps:\n    - run: gh issue create --title x\n",
            )
            .write(
                "scripts/host/acme/fixtures/cases.txt",
                "gh issue create --repo o/r --title x\n",
            );
        let output = fixture.nuc(&["check"]);
        assert_eq!(
            keys(&stdout(&output)),
            want,
            "{release}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn a_path_git_quotes_names_no_file_as_for_the_bash() {
    let fixture = references("quoted-path");
    fixture.write("caf\u{e9}.md", &missing_reference());
    fixture.commit("A file with a name git quotes");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
}

#[cfg(unix)]
#[test]
fn an_unquoted_path_that_is_no_utf8_is_read_and_refused_only_where_a_finding_names_it() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = references("text-files-bytes");
    fixture.git(&["config", "core.quotePath", "false"]);
    let name = fixture
        .root()
        .join(std::ffi::OsStr::from_bytes(b"n\xffo.txt"));
    // A file system that holds only UTF-8 names, as APFS on macOS, cannot have the path at all.
    if std::fs::write(&name, "nothing here\n").is_err() {
        return;
    }
    // git lists the path unquoted, and the bash reads the file: with nothing to report, it passes.
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    // A finding would have to name the path, which nuc cannot spell as the bash does.
    std::fs::write(&name, missing_reference()).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    let err = stderr(&output);
    assert!(err.contains("n\u{FFFD}o.txt"), "{err}");
    assert!(err.contains("no UTF-8"), "{err}");
    assert!(err.contains("not decided"), "{err}");
    // The bash resolves the links and the attributes of a Markdown file from its path's bytes,
    // which nuc cannot spell: such a file is not decided, finding or not.
    std::fs::write(&name, "nothing here\n").expect("written");
    let dir = fixture.root().join(std::ffi::OsStr::from_bytes(b"d\xff"));
    std::fs::create_dir_all(&dir).expect("created");
    std::fs::write(dir.join("a.md"), "# A\n").expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    let err = stderr(&output);
    assert!(err.contains("d\u{FFFD}/a.md"), "{err}");
    assert!(err.contains("Markdown"), "{err}");
}

#[test]
fn a_nul_byte_past_grep_s_first_buffer_is_not_decided() {
    let fixture = references("late-nul");
    let mut late = missing_reference().into_bytes();
    late.extend(std::iter::repeat_n(b"line of text\n".as_slice(), 4000).flatten());
    late.push(0);
    std::fs::write(fixture.root().join("late.txt"), late).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("late.txt: holds a NUL byte past its first"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_repository_without_a_text_file_is_not_decided() {
    // Nothing tracked, and everything new ignored, nuc.toml and the README included.
    let fixture = Fixture::new("no-text");
    // The rule reads the release, so the README names one, and only the empty list is refused.
    fixture.write(
        "README.md",
        "# No text\n\n- **Template release:** v0.19.0\n",
    );
    fixture.write(
        "nuc.toml",
        "minimum = \"0.0.0\"\nrules = [\"docs/adr-refs\"]\n",
    );
    fixture.write(".gitignore", "*\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("no text files found under"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_rule_that_reads_no_text_files_is_not_held_up_by_one() {
    let fixture = Fixture::project("unread", CONFIG, README);
    let mut late = b"x\n".repeat(20_000);
    late.push(0);
    std::fs::write(fixture.root().join("late.txt"), late).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

#[test]
fn links_into_a_submodule_a_directory_and_with_a_title_resolve_as_for_the_bash() {
    let module = Fixture::new("links-module");
    module
        .write("guide.md", "# Guide\n\n## Setup\n")
        .commit("A module");
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/links\"]\n";
    let fixture = Fixture::project("links", config, README);
    let url = module.root().to_str().expect("a UTF-8 path");
    fixture.git(&[
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "add",
        "-q",
        url,
        "vendor/module",
    ]);
    fixture.write("docs/tools/x.sh", "a\nb\n");
    fixture.write(
        "docs/links.md",
        "[m](../vendor/module/guide.md#setup) [d](tools/) [t](tools/x.sh \"A title\") [l](tools/x.sh#L2)\n\n[x](../vendor/module/guide.md#nope) [y](missing/)\n",
    );
    let output = fixture.nuc(&["check"]);
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines,
        [
            "docs/links.md:3: docs/links: link '../vendor/module/guide.md#nope' has no matching anchor '#nope' in docs/../vendor/module/guide.md [docs/links:anchor]",
            "docs/links.md:3: docs/links: broken relative link -> 'missing/' [docs/links:broken]",
        ],
        "{}",
        stderr(&output)
    );
}

/// A file beside the fixture, outside its repository, and the path from the fixture's root to it.
fn outside(name: &str, file: &str, contents: &str) -> (Fixture, String) {
    let probe = Fixture::new(name);
    std::fs::write(probe.root().join(file), contents).expect("written");
    let dir = probe
        .root()
        .file_name()
        .and_then(|n| n.to_str())
        .expect("a name");
    let up = format!("../{dir}/{file}");
    (probe, up)
}

/// Verifies: Q-12
#[cfg(unix)]
#[test]
fn an_agents_md_that_links_outside_the_repository_is_not_decided() {
    let (_probe, up) = outside("agents-outside-probe", "outside.md", "## 1. Secret\n");
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/section-refs\"]\n";
    let fixture = Fixture::project("agents-outside", config, README);
    std::os::unix::fs::symlink(&up, fixture.root().join("AGENTS.md")).expect("linked");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(!stdout(&output).contains("secret"), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("AGENTS.md: resolves outside the repository"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: Q-12
#[cfg(unix)]
#[test]
fn a_text_file_that_links_outside_the_repository_is_not_decided() {
    let (_probe, up) = outside("text-outside-probe", "outside.md", "Secret\n");
    let fixture = references("text-outside");
    std::os::unix::fs::symlink(&up, fixture.root().join("leak.md")).expect("linked");
    fixture.git(&["add", "leak.md"]);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("leak.md: resolves outside the repository"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn links_the_bash_reads_no_file_for_are_decided_without_one() {
    let (_md, up_md) = outside("links-unread-md", "outside.md", "# Outside\n");
    let (_txt, up_txt) = outside("links-unread-txt", "outside.txt", "a\n");
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/links\"]\n";
    let fixture = Fixture::project("links-unread", config, README);
    // A superseded ADR is not read; an anchor that names no lines is not checked in a file
    // that is no Markdown, so neither file outside is read.
    let a = cat_id("SEC", "a");
    fixture.write(
        &format!("docs/adr/{a}.md"),
        &format!("# {a}\n\n- **Status:** ⚪ superseded\n\n[x](../../{up_md}#L1)\n"),
    );
    fixture.write("docs/x.md", &format!("[t](../{up_txt}#main)\n"));
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[test]
fn a_link_path_that_is_no_utf8_is_not_decided() {
    // Refused before the file system is asked, so no such file is needed, nor could every file
    // system hold one.
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/links\"]\n";
    let fixture = Fixture::project("links-bytes", config, README);
    std::fs::write(fixture.root().join("x.md"), b"[c](caf\xe9.txt)\n").expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("x.md:1: a link names a path that is no UTF-8"),
        "{}",
        stderr(&output)
    );
}

/// A record named by category, its old ADR flipped while its successor is only proposed, which
/// every release `nuc` decides reports. The identifiers are assembled, so that the gate's bash
/// checks read no reference here.
fn named_flipped_early(name: &str, release_line: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-supersessions\"]\n";
    let fixture = Fixture::project(name, config, &format!("# Fixture\n\n{release_line}\n"));
    let (old, new) = (format!("{}-old-rule", "SEC"), format!("{}-new-rule", "SEC"));
    fixture.write(
        &format!("docs/adr/{old}.md"),
        &format!("# {old}: a\n\n- **Status:** ⚪ superseded by {new}\n- **Applies to:** x\n"),
    );
    fixture.write(
        &format!("docs/adr/{new}.md"),
        &format!(
            "# {new}: b\n\n- **Status:** 🟡 proposed\n- **Supersedes:** [{old}]({old}.md)\n\
             - **Applies to:** x\n"
        ),
    );
    fixture
}

/// A project on the template release given, with only the supersession rule turned on, and ADR
/// 0001 flipped for 0002, which is only proposed.
fn flipped_early(name: &str, release_line: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-supersessions\"]\n";
    let fixture = Fixture::project(name, config, &format!("# Fixture\n\n{release_line}\n"));
    let by2 = format!("⚪ superseded by {}", id("0002"));
    fixture.write(
        "docs/adr/0001-a.md",
        &format!("# A\n\n- **Status:** {by2}\n- **Applies to:** x\n"),
    );
    fixture.write(
        "docs/adr/0002-b.md",
        &format!(
            "# B\n\n- **Status:** 🟡 proposed\n- **Supersedes:** {}\n- **Applies to:** x\n",
            id("0001")
        ),
    );
    fixture
}

/// A rule of the record checks every release `nuc` decides alike, by the record named by category
/// alone.
/// Verifies: API-floor-at-v0-19-0
#[test]
fn a_supersession_is_checked_in_the_record_named_by_category_on_every_release() {
    // A tree of v0.19.0, the earliest release nuc decides, a later release, and 'unreleased' are
    // each checked by the record named by category: a numbered ADR is no concern of the rule.
    for (name, line) in [
        ("release-earliest", "- **Template release:** v0.19.0"),
        (
            "release-later",
            "- **Template release:** [v9.0.0](https://example.invalid)",
        ),
        ("release-unreleased", "- **Template release:** unreleased"),
    ] {
        let output = flipped_early(name, line).nuc(&["check"]);
        assert_eq!(code(&output), Some(0), "{line}: {}", stdout(&output));
        let output = named_flipped_early(&format!("{name}-named"), line).nuc(&["check"]);
        assert_eq!(code(&output), Some(1), "{line}: {}", stderr(&output));
        assert!(
            stdout(&output).contains("[docs/adr-supersessions:unaccepted]"),
            "{line}: {}",
            stdout(&output)
        );
    }
}

/// A tree `nuc` cannot place is not decided under a rule that reads no release: one without a
/// release line, one whose line names none, and one before v0.19.0.
/// Verifies: API-floor-at-v0-19-0
#[test]
fn a_tree_nuc_cannot_place_is_refused() {
    let config = "minimum = \"0.0.0\"\nrules = [\"devcontainer/nuc\"]\n";
    for (name, line, why) in [
        (
            "release-none",
            "No release line.",
            "no Template release line",
        ),
        (
            "release-bad",
            "- **Template release:** soon",
            "no Template release line",
        ),
        (
            "release-early",
            "- **Template release:** v0.15.5",
            "v0.15.5 is before v0.19.0; nuc 0.16.15 takes the tree up to v0.19.0",
        ),
        (
            "release-eighteen",
            "- **Template release:** v0.18.0",
            "v0.18.0 is before v0.19.0; nuc 0.16.15 takes the tree up to v0.19.0",
        ),
    ] {
        let fixture = Fixture::project(name, config, &format!("# Fixture\n\n{line}\n"));
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{line}: {}", stdout(&output));
        assert!(stderr(&output).contains(why), "{line}: {}", stderr(&output));
    }
}

/// A README whose line names no release is not decided whichever rules are turned on, a rule of
/// the record that reads no release among them, unless `docs/template-release` is on and fails the
/// run on it.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn a_tree_without_a_placeable_release_is_refused_whichever_rules_are_turned_on() {
    for (name, line) in [
        ("unplaced-none", "No release line."),
        ("unplaced-bad", "- **Template release:** soon"),
    ] {
        let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-header\"]\n";
        let fixture = Fixture::project(name, config, &format!("# Fixture\n\n{line}\n"));
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{line}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{line}");
        assert!(
            stderr(&output).contains("README.md: no Template release line names the release"),
            "{line}: {}",
            stderr(&output)
        );
        fixture.write(
            "nuc.toml",
            "minimum = \"0.0.0\"\nrules = [\"docs/adr-header\", \"docs/template-release\"]\n",
        );
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(1), "{line}: {}", stderr(&output));
        assert!(
            stdout(&output).contains("docs/template-release"),
            "{line}: {}",
            stdout(&output)
        );
    }
}

/// A README whose line names a tag nuc cannot place, as one past the range of a version, is not
/// decided whichever rules are turned on, `docs/template-release` alone among them: the rule reads
/// the tag by its text and does not fail the run on it.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn a_release_tag_nuc_cannot_place_is_refused_whichever_rules_are_turned_on() {
    let tag = "v99999999999999999999.0.0";
    for rules in ["docs/template-release", "docs/adr-header"] {
        let config = format!("minimum = \"0.0.0\"\nrules = [\"{rules}\"]\n");
        let fixture = Fixture::project(
            &format!("unplaceable-{}", rules.replace('/', "-")),
            &config,
            &format!("# Fixture\n\n- **Template release:** {tag}\n"),
        );
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{rules}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{rules}");
        assert!(
            stderr(&output).contains(&format!(
                "README.md: the Template release line names {tag}, which nuc cannot place — not \
                 decided"
            )),
            "{rules}: {}",
            stderr(&output)
        );
    }
}

/// A tree of v0.15.5 or v0.18.0 is not decided whichever rules are turned on, a configuration with
/// no rule that reads the release among them, and the refusal names nuc 0.16.15 and the key of the
/// floor; so is the same tree at v0.19.0 with the runner. At v0.19.0 without it, the tree is
/// decided.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn a_tree_before_v0_19_0_or_with_the_runner_is_refused_whichever_rules_are_turned_on() {
    for rules in ["docs/adr-supersessions", "docs/template-release"] {
        let fixture = named_flipped_early(
            &format!("floor-{}", rules.replace('/', "-")),
            "- **Template release:** v0.15.5",
        );
        fixture.write(
            "nuc.toml",
            &format!("minimum = \"0.0.0\"\nrules = [\"{rules}\"]\n"),
        );
        for release in ["v0.15.5", "v0.18.0"] {
            fixture.write(
                "README.md",
                &format!("# Fixture\n\n- **Template release:** {release}\n"),
            );
            let output = fixture.nuc(&["check"]);
            assert_eq!(code(&output), Some(2), "{rules}: {}", stdout(&output));
            assert_eq!(stdout(&output), "", "{rules}");
            let err = stderr(&output);
            assert!(
                err.contains(&format!(
                    "README.md: template release {release} is before v0.19.0; nuc 0.16.15 takes \
                     the tree up to v0.19.0, the earliest release this nuc decides — not decided \
                     [check/run:floor]"
                )),
                "{rules}: {err}"
            );
        }
        fixture.write(
            "README.md",
            "# Fixture\n\n- **Template release:** v0.19.0\n",
        );
        fixture.write("scripts/check-all.sh", "#!/usr/bin/env bash\n");
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{rules}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{rules}");
        let err = stderr(&output);
        assert!(
            err.contains(
                "scripts/check-all.sh: the tree has the runner, which no release from v0.19.0 on \
                 ships; nuc 0.16.15 takes the tree up to v0.19.0, the earliest release this nuc \
                 decides — not decided [check/run:floor]"
            ),
            "{rules}: {err}"
        );
        std::fs::remove_file(fixture.root().join("scripts/check-all.sh")).expect("removed");
        let output = fixture.nuc(&["check"]);
        assert_ne!(code(&output), Some(2), "{rules}: {}", stderr(&output));
    }
}

/// Verifies: API-floor-at-v0-19-0
#[test]
fn without_a_release_line_the_template_release_rule_fails_the_run_and_a_rule_reports_what_every_release_does()
 {
    let fixture = named_flipped_early("release-reported", "No release line.");
    fixture.write(
        "nuc.toml",
        "minimum = \"0.0.0\"\nrules = [\"docs/template-release\", \"docs/adr-supersessions\"]\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.contains("README.md: docs/template-release: no"),
        "{out}"
    );
    // Every release fails an ADR flipped early, so the finding is kept.
    assert!(out.contains("[docs/adr-supersessions:unaccepted]"), "{out}");
}

#[test]
fn without_a_readme_a_rule_that_checks_by_the_release_is_not_decided() {
    let fixture = flipped_early("release-no-readme", "No release line.");
    fixture.write(
        "nuc.toml",
        "minimum = \"0.0.0\"\nrules = [\"docs/template-release\", \"docs/adr-supersessions\"]\n",
    );
    std::fs::remove_file(fixture.root().join("README.md")).expect("removed");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
}

/// Verifies: API-floor-at-v0-19-0
#[test]
fn without_a_readme_no_rule_set_is_decided() {
    for rules in ["docs/template-release", "docs/prose-width"] {
        let fixture = skills(&format!("no-readme-{}", rules.replace('/', "-")));
        fixture.write(
            "nuc.toml",
            &format!("minimum = \"0.0.0\"\nrules = [\"{rules}\"]\n"),
        );
        std::fs::remove_file(fixture.root().join("README.md")).expect("removed");
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{rules}: {}", stdout(&output));
        let err = String::from_utf8_lossy(&output.stderr);
        assert!(err.contains("README.md: not found"), "{rules}: {err}");
    }
}

/// Verifies: API-floor-at-v0-19-0
#[test]
fn without_a_release_line_a_finding_every_release_reports_stays_though_its_citation_moved() {
    let config =
        "minimum = \"0.0.0\"\nrules = [\"docs/template-release\", \"docs/skill-pointers\"]\n";
    let fixture = Fixture::project("release-stray-cited", config, "# Project\n");
    fixture.write(".claude/skills/lonely/SKILL.md", "# Lonely\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.contains("(NUC-procedures-are-skills §6) [docs/skill-pointers:stray]"),
        "{out}"
    );
}

/// The finding cites OPS-template-cuts-its-releases §4, on this tree without
/// `docs/adr/NUC.blobs` as on every other.
/// Verifies: NUC-releases-are-semver-tags, API-citations-name-homes-in-force §5
#[test]
fn a_branch_that_moves_the_release_line_over_a_proposed_nuc_adr_fails() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/template-release\"]\n";
    let line = |release: &str| format!("# Fixture\n\n- **Template release:** {release}\n");
    let moved = |base: &str, now: &str| {
        format!(
            "docs/adr/NUC-releases-are-semver-tags.md: docs/template-release: proposed, and the \
             change moves the Template release line from {base} to {now} — a release carries \
             only accepted NUC- ADRs (OPS-template-cuts-its-releases §4) \
             [docs/template-release:proposed]\n"
        )
    };
    for (base, now) in [("v0.18.0", "v0.19.0"), ("v0.19.0", "v0.20.0")] {
        let fixture = Fixture::project(&format!("release-moved-{now}"), config, &line(base));
        fixture.write(
            "docs/adr/NUC-releases-are-semver-tags.md",
            "# NUC-releases-are-semver-tags: x\n\n- **Status:** 🟡 proposed\n",
        );
        fixture.commit("base");
        fixture.git(&["switch", "-q", "-c", "work"]);
        fixture.write("README.md", &line(now));
        let output = fixture.nuc(&["check"]);
        assert_eq!(
            stdout(&output),
            moved(base, now),
            "{now}: {}",
            stderr(&output)
        );
    }
}

/// Verifies: NUC-releases-are-semver-tags
#[test]
fn the_merge_base_is_taken_with_origin_main_first_and_a_base_without_readme_counts_as_none() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/template-release\"]\n";
    let line = |release: &str| format!("# Fixture\n\n- **Template release:** {release}\n");
    let moved = |name: &str| {
        let fixture = Fixture::project(name, config, &line("v0.19.0"));
        fixture.write(
            "docs/adr/NUC-releases-are-semver-tags.md",
            "# NUC-releases-are-semver-tags: x\n\n- **Status:** 🟡 proposed\n",
        );
        fixture
    };
    // origin/main, which already carries the moved line, is asked before main, which does not.
    let remote = moved("release-base-origin");
    remote.commit("base");
    remote.git(&["switch", "-q", "-c", "work"]);
    remote.write("README.md", &line("v0.20.0"));
    remote.commit("move");
    remote.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let output = remote.nuc(&["check"]);
    assert_eq!(stdout(&output), "", "{}", stderr(&output));
    // Without origin/main or main there is no merge base, and the line is read alone.
    let alone = moved("release-base-none");
    alone.commit("base");
    alone.git(&["branch", "-q", "-m", "other"]);
    alone.write("README.md", &line("v0.20.0"));
    let output = alone.nuc(&["check"]);
    assert_eq!(stdout(&output), "", "{}", stderr(&output));
    // A merge base without README.md names no release.
    let bare = moved("release-base-bare");
    std::fs::remove_file(bare.root().join("README.md")).expect("removed");
    bare.commit("base");
    bare.git(&["switch", "-q", "-c", "work"]);
    bare.write("README.md", &line("v0.20.0"));
    let output = bare.nuc(&["check"]);
    assert!(
        stdout(&output).contains("moves the Template release line from none to v0.20.0"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_script_tracked_without_the_executable_bit_fails_as_shell_mode() {
    let config = "minimum = \"0.0.0\"\nrules = [\"shell/mode\"]\n";
    let fixture = Fixture::project("shell-mode", config, README);
    fixture.write("scripts/a.sh", "#!/usr/bin/env bash\n");
    fixture.write("scripts/lib/b.sh", "# sourced\n");
    fixture.git(&["add", "-A"]);
    fixture.git(&["update-index", "--chmod=-x", "--", "scripts/a.sh"]);
    // A project's own script is cited by the ADR of nuc-tools that holds it, since no clause of
    // the template's binds it, whether the record has the file of the ADR on the checks or not
    // (API-floor-at-v0-19-0 §11).
    let new = cat_id("NUC", "checks-run-by-nuc");
    let want = "scripts/a.sh: shell/mode: is tracked with mode 100644, not 100755 \
                (API-shell-mode-holds-adapter-scripts §2 of nuc-tools), so a direct call is refused \
                — a script is run, and git keeps its executable bit: git update-index --chmod=+x \
                -- scripts/a.sh [shell/mode:exec]\n";
    let output = fixture.nuc(&["check"]);
    assert_eq!(stdout(&output), want, "{}", stderr(&output));
    fixture.write(&format!("docs/adr/{new}.md"), &format!("# {new}: x\n"));
    assert_eq!(stdout(&fixture.nuc(&["check"])), want);
    fixture.git(&["update-index", "--chmod=+x", "--", "scripts/a.sh"]);
    assert_eq!(code(&fixture.nuc(&["check"])), Some(0));
}

/// A tree without a `.sh` file, as one is that ships no shim of the index's driver and no script
/// of its own, passes `shell/mode`: the files it tracks under the paths the rule holds, without the
/// executable bit, are no scripts.
/// Verifies: API-index-driver-is-nuc
#[test]
fn a_tree_without_a_shell_script_passes_shell_mode() {
    let config = "minimum = \"0.0.0\"\nrules = [\"shell/mode\"]\n";
    let fixture = Fixture::project("shell-mode-none", config, README);
    fixture.write("scripts/README.md", "# scripts\n");
    fixture.write(".agents/skills/s/SKILL.md", "# s\n");
    fixture.write(".github/scripts/README.md", "# adapter\n");
    fixture.write(".githooks/pre-commit", "#!/bin/sh\n");
    fixture.git(&["add", "-A"]);
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    assert!(
        !stdout(&output).contains("shell/mode:"),
        "{}",
        stdout(&output)
    );
}

/// A project with only the skill pointer rule on and the skill `review` under `.agents/skills/`.
fn skills(name: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/skill-pointers\"]\n";
    let fixture = Fixture::project(name, config, README);
    fixture.write(".agents/skills/review/SKILL.md", &skill("review"));
    fixture
}

/// A skill with the front matter an agent reads.
fn skill(name: &str) -> String {
    format!("---\nname: {name}\ndescription: a skill\n---\n\n# Skill\n")
}

#[test]
fn a_skill_pointer_that_is_a_copy_or_missing_fails_as_for_the_bash() {
    let missing = skills("skills-missing");
    let out = stdout(&missing.nuc(&["check"]));
    assert!(
        out.contains(".claude/skills/review: docs/skill-pointers: no pointer — the skill .agents/skills/review is invisible to Claude Code"),
        "{out}"
    );
    let copy = skills("skills-copy");
    copy.write(".claude/skills/review/SKILL.md", "# Review\n");
    copy.write(".claude/skills/stray/SKILL.md", "# Stray\n");
    let out = stdout(&copy.nuc(&["check"]));
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [
            ".claude/skills/review: docs/skill-pointers: is a copy of the skill, not a symlink — a second source drifts; replace it: rm -r .claude/skills/review && ln -s ../../.agents/skills/review .claude/skills/review [docs/skill-pointers:copy]",
            ".claude/skills/stray: docs/skill-pointers: is not a symlink into .agents/skills/ — a skill lives there, where every agent reads it, and is pointed at from here (NUC-procedures-are-skills §6) [docs/skill-pointers:stray]",
        ]
    );
}

#[cfg(unix)]
#[test]
fn a_skill_pointer_that_resolves_passes_and_one_that_dangles_or_strays_fails() {
    use std::os::unix::fs::symlink;
    let fixture = skills("skills-links");
    fixture.write(".agents/skills/other/SKILL.md", &skill("other"));
    let pointers = fixture.root().join(".claude/skills");
    std::fs::create_dir_all(&pointers).expect("created");
    symlink("../../.agents/skills/review", pointers.join("review")).expect("linked");
    symlink("../../.agents/skills/review", pointers.join("other")).expect("linked");
    symlink("../../.agents/skills/gone", pointers.join("gone")).expect("linked");
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output).lines().collect::<Vec<_>>(),
        [
            ".claude/skills/gone: docs/skill-pointers: dangles — its target does not exist; point it at .agents/skills/gone or delete it [docs/skill-pointers:dangles]",
            ".claude/skills/other: docs/skill-pointers: points at '.agents/skills/review', not at the skill .agents/skills/other [docs/skill-pointers:target]",
        ],
        "{}",
        stderr(&output)
    );
}

#[test]
fn the_project_layout_is_checked_against_the_tree_and_what_git_tracks() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/project-layout\"]\n";
    let fixture = Fixture::project("layout", config, README);
    fixture.write(
        "CONTRIBUTING.md",
        "# Contributing\n\n## Project Layout\n\n```text\nREADME.md\nCONTRIBUTING.md\nnuc.toml\nsrc/\nsrc/*.rs   the code\ndocs/*.txt\ngone/\n```\n",
    );
    fixture.write("src/lib.rs", "\n");
    fixture.write("extra.txt", "x\n");
    fixture.git(&["add", "-A"]);
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output).lines().collect::<Vec<_>>(),
        [
            "CONTRIBUTING.md: docs/project-layout: Project Layout lists 'docs/*.txt', which matches nothing in this repository [docs/project-layout:unmatched]",
            "CONTRIBUTING.md: docs/project-layout: Project Layout lists 'gone/', which is not a directory of this repository [docs/project-layout:notdir]",
            "CONTRIBUTING.md: docs/project-layout: Project Layout does not name 'extra.txt', a top-level part of this repository [docs/project-layout:unnamed]",
        ],
        "{}",
        stderr(&output)
    );
}

/// A project with only the rule given on.
fn only(name: &str, rule: &str, readme: &str) -> Fixture {
    let config = format!("minimum = \"0.0.0\"\nrules = [\"{rule}\"]\n");
    Fixture::project(name, &config, readme)
}

const LAYOUT_GUIDE: &str = "# Contributing\n\n## Project Layout\n\n```\nREADME.md\nCONTRIBUTING.md\nnuc.toml\ndocs/plan/\n*.toml\n";

/// A project with only the Project Layout rule on, and the guide given.
fn layout(name: &str, guide: &str) -> Fixture {
    let fixture = only(name, "docs/project-layout", README);
    fixture.write("CONTRIBUTING.md", guide);
    fixture
}

#[test]
fn an_absolute_layout_path_names_a_path_under_the_root_as_for_the_bash() {
    let guide = format!("{LAYOUT_GUIDE}/etc/\n/etc/hostname\n```\n");
    let output = layout("layout-absolute", &guide).nuc(&["check"]);
    assert_eq!(
        stdout(&output).lines().collect::<Vec<_>>(),
        [
            "CONTRIBUTING.md: docs/project-layout: Project Layout lists '/etc/', which is not a directory of this repository [docs/project-layout:notdir]",
            "CONTRIBUTING.md: docs/project-layout: Project Layout lists '/etc/hostname', which does not exist [docs/project-layout:missing]",
        ],
        "{}",
        stderr(&output)
    );
}

#[cfg(unix)]
#[test]
fn a_tracked_path_that_is_no_utf8_is_cut_as_check_10_cuts_it() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = layout(
        "layout-bytes",
        "# Contributing\n\n## Project Layout\n\n```\nREADME.md\nCONTRIBUTING.md\nnuc.toml\nsrc/\n```\n",
    );
    fixture.git(&["config", "core.quotePath", "false"]);
    let deep = fixture
        .root()
        .join("src")
        .join(std::ffi::OsStr::from_bytes(b"n\xffo.txt"));
    std::fs::create_dir_all(fixture.root().join("src")).expect("created");
    // A file system that holds only UTF-8 names, as APFS on macOS, cannot have the path at all.
    if std::fs::write(&deep, "x\n").is_err() {
        return;
    }
    fixture.commit("a path of no UTF-8 under src/");
    // Its top-level part is src, which the layout names: the bash passes, and so does nuc.
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    // A top-level part of no UTF-8 the layout cannot name: the finding would have to spell it.
    let top = fixture
        .root()
        .join(std::ffi::OsStr::from_bytes(b"t\xffp.txt"));
    std::fs::write(&top, "x\n").expect("written");
    fixture.commit("a top-level path of no UTF-8");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(stdout(&output).is_empty(), "{}", stdout(&output));
    let err = stderr(&output);
    assert!(
        err.contains("Project Layout does not name 't\u{FFFD}p.txt'"),
        "{err}"
    );
    assert!(err.contains("no UTF-8 — not decided"), "{err}");
}

#[test]
fn a_layout_without_open_work_and_with_a_matching_pattern_passes() {
    let guide = format!("{LAYOUT_GUIDE}```\n");
    let output = layout("layout-pass", &guide).nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn the_lists_stand_in_the_contributing_guide() {
    let fixture = Fixture::project(
        "guide-0.7",
        "minimum = \"0.0.0\"\nrules = [\"github/check-lists\", \"docs/project-layout\"]\n",
        README,
    );
    fixture.write(
        ".github/workflows/checks.yml",
        &format!("jobs:\n  docs:\n    steps:\n{GATE_STEP}"),
    );
    fixture.write("scripts/check-docs.sh", "true\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output).lines().collect::<Vec<_>>(),
        [
            "CONTRIBUTING.md: docs/project-layout: not found — the Project Layout block cannot be checked [docs/project-layout:absent]",
            "CONTRIBUTING.md: github/check-lists: not found — the check lists cannot be compared [github/check-lists:absent]",
        ],
        "{}",
        stderr(&output)
    );
    fixture.write(
        "CONTRIBUTING.md",
        "# Contributing\n\n## Project Layout\n\n```\nREADME.md\nCONTRIBUTING.md\nnuc.toml\n.github/\nscripts/\ngone/\n```\n\n<!-- required-checks begin -->\n`docs`, `lint`\n<!-- required-checks end -->\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output).lines().collect::<Vec<_>>(),
        [
            "CONTRIBUTING.md: docs/project-layout: Project Layout lists 'gone/', which is not a directory of this repository [docs/project-layout:notdir]",
            "CONTRIBUTING.md: github/check-lists: required check 'lint' is not a job of .github/workflows/checks.yml — a ruleset would wait for a check that never reports [github/check-lists:unreported]",
        ],
        "{}",
        stderr(&output)
    );
}

/// Verifies: API-floor-at-v0-19-0
#[test]
fn the_guide_a_release_does_not_read_cannot_keep_a_tree_from_being_decided() {
    let fixture = layout("guide-unread", &format!("{LAYOUT_GUIDE}```\n"));
    fixture.write(
        "README.md",
        &format!("{README}\n## Project Layout\n\n```\n../*\n```\n"),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

/// The workflows and the guide of a tree without the runner whose one job runs `nuc gate --ci`.
fn gate_job(fixture: &Fixture) {
    fixture.write(
        ".github/workflows/checks.yml",
        "jobs:\n  docs:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n",
    );
    fixture.write(
        "CONTRIBUTING.md",
        "# C\n\n<!-- required-checks begin -->\n`docs`\n<!-- required-checks end -->\n",
    );
}

/// A tree of `unreleased` without the runner is held to the newest list `nuc` carries, as
/// `nuc gate` runs it: the check lists report no runner `absent`, and a gate job that runs
/// `nuc gate --ci` passes. With a runner, the tree is refused at the floor.
/// Verifies: API-check-lists-hold-all-gates, API-gate-runs-lists-at-floor
/// Verifies: API-floor-at-v0-19-0
#[test]
fn an_unreleased_tree_without_the_runner_is_checked_by_the_list_the_gate_runs() {
    let fixture = Fixture::project(
        "lists-unreleased-held",
        "minimum = \"0.0.0\"\nrules = [\"docs/check-lists\", \"github/check-lists\"]\n",
        "# Fixture\n\n- **Template release:** unreleased\n",
    );
    gate_job(&fixture);
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    fixture.write("scripts/check-all.sh", "# runs nothing\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).ends_with("not decided [check/run:floor]\n"),
        "{}",
        stderr(&output)
    );
    assert_eq!(stdout(&output), "");
}

/// On a README without a release line and without the runner, `github/check-lists`, which reads
/// the release, reports only what it reports on every release, each read as a tree of that
/// release would be held: v0.19.0 holds it to its list, so no runner is `absent`.
/// Verifies: API-floor-at-v0-19-0, API-check-lists-hold-all-gates
#[test]
fn an_unplaced_tree_without_the_runner_reports_no_runner_absent_on_every_release() {
    let fixture = Fixture::project(
        "lists-unplaced-held",
        "minimum = \"0.0.0\"\nrules = [\"docs/template-release\", \"github/check-lists\"]\n",
        "# Fixture\n",
    );
    gate_job(&fixture);
    let output = fixture.nuc(&["check"]);
    let found = stdout(&output);
    assert!(found.contains("[docs/template-release:line]"), "{found}");
    assert!(!found.contains("github/check-lists"), "{found}");
}

/// Verifies: Q-12
#[test]
fn a_layout_pattern_outside_the_repository_or_with_a_class_is_not_decided() {
    for (name, pattern, why) in [
        ("layout-up", "../*", "looks outside the repository"),
        (
            "layout-class",
            "[[:alpha:]]*",
            "uses a bracket nuc does not read",
        ),
    ] {
        let guide = format!("{LAYOUT_GUIDE}{pattern}\n```\n");
        let output = layout(name, &guide).nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{pattern}: {}", stdout(&output));
        assert!(
            stderr(&output).contains(why),
            "{pattern}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn a_repository_without_skills_passes_and_one_with_pointers_only_fails() {
    let none = only("skills-none", "docs/skill-pointers", README);
    assert_eq!(code(&none.nuc(&["check"])), Some(0));
    let pointers = only("skills-pointers-only", "docs/skill-pointers", README);
    pointers.write(".claude/skills/lonely/SKILL.md", "# Lonely\n");
    assert_eq!(
        stdout(&pointers.nuc(&["check"])).trim_end(),
        ".claude/skills/lonely: docs/skill-pointers: is not a symlink into .agents/skills/ — a skill lives there, where every agent reads it, and is pointed at from here (NUC-procedures-are-skills §6) [docs/skill-pointers:stray]"
    );
}

/// Verifies: Q-12
#[cfg(unix)]
#[test]
fn a_skill_directory_outside_the_repository_is_not_listed() {
    let (probe, _) = outside("skills-outside-probe", "evil-SKILL.md", "# Evil\n");
    std::fs::create_dir_all(probe.root().join("skills/evil")).expect("created");
    std::fs::write(probe.root().join("skills/evil/SKILL.md"), "# Evil\n").expect("written");
    let fixture = only("skills-outside", "docs/skill-pointers", README);
    std::fs::create_dir_all(fixture.root().join(".agents")).expect("created");
    std::os::unix::fs::symlink(
        probe.root().join("skills"),
        fixture.root().join(".agents/skills"),
    )
    .expect("linked");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("resolves outside the repository"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: Q-12
#[cfg(unix)]
#[test]
fn a_record_directory_outside_the_repository_is_not_listed() {
    // A directory beside the fixture holding no file the record reads, so only its listing
    // reaches outside.
    let (probe, _) = outside("adr-dir-outside-probe", "notes.txt", "notes\n");
    let fixture = only("adr-dir-outside", "docs/adr-header", README);
    std::fs::create_dir_all(fixture.root().join("docs")).expect("created");
    std::os::unix::fs::symlink(probe.root(), fixture.root().join("docs/adr")).expect("linked");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("docs/adr: resolves outside the repository"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn the_identity_is_checked_once_the_setup_file_is_gone() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/template-identity\"]\n";
    let readme = format!(
        "# NUC — an Agentic Fixture\n\n{}",
        &README["# Fixture\n\n".len()..]
    );
    let fixture = Fixture::project("identity", config, &readme);
    fixture.write("TEMPLATE-SETUP.md", "# Template setup\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
    std::fs::remove_file(fixture.root().join("TEMPLATE-SETUP.md")).expect("removed");
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output).lines().collect::<Vec<_>>(),
        [
            "README.md: docs/template-identity: the title is still the template's; give the project its name [docs/template-identity:title]",
            "docs/adr/: docs/template-identity: no accepted ADR fills the role harness — one carries '- **Role:** harness' (NUC-base-is-fixed §3) [docs/template-identity:unfilled]",
            "docs/adr/: docs/template-identity: no accepted ADR fills the role toolchain — one carries '- **Role:** toolchain' (NUC-base-is-fixed §3) [docs/template-identity:unfilled]",
        ],
        "{}",
        stderr(&output)
    );
}

#[test]
fn an_adr_holding_the_unit_separator_is_not_decided() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-header\"]\n";
    let fixture = Fixture::project("unit-separator", config, README);
    fixture.write(
        "docs/adr/0001-a.md",
        "# A\n\n- **Status:** 🟢 accepted\n- **Deciders:** NUC maintainer\u{1f}\n- **Applies to:** x\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(stderr(&output).contains("0x1F"), "{}", stderr(&output));
}

/// A badge of a repository whose name begins with the template's is the project's own.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows G-1
#[test]
fn a_derived_badge_named_after_the_template_is_the_project_s_own() {
    let badge = "[![Checks](https://github.com/hivevm/nuc-tools/actions/workflows/checks.yml/badge.svg)](https://github.com/hivevm/nuc-tools/actions/workflows/checks.yml)";
    let readme = format!("# Fixture\n\n{badge}\n\n- **Template release:** v0.19.0\n");
    let fixture = only("identity-badge", "docs/template-identity", &readme);
    let output = fixture.nuc(&["check"]);
    assert!(
        !stdout(&output).contains("[docs/template-identity:badge]"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn while_the_setup_file_exists_the_identity_files_are_not_read() {
    let fixture = only("identity-setup", "docs/template-identity", README);
    fixture.write("TEMPLATE-SETUP.md", "# Template setup\n");
    std::fs::write(fixture.root().join("LICENSE"), b"Copyright\0 Maintainer\n").expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

#[test]
fn a_markdown_file_git_marks_generated_is_not_read_for_its_width() {
    let long = format!("{}\n", "word ".repeat(24));
    for (name, attribute, findings) in [
        ("width-generated", "CHANGELOG.md linguist-generated\n", 0),
        (
            "width-generated-unset",
            "CHANGELOG.md -linguist-generated\n",
            1,
        ),
        (
            "width-generated-true",
            "CHANGELOG.md linguist-generated=true\n",
            0,
        ),
        ("width-generated-pattern", "*.md linguist-generated\n", 0),
        (
            "width-generated-false",
            "CHANGELOG.md linguist-generated=false\n",
            1,
        ),
    ] {
        let fixture = only(name, "docs/prose-width", README);
        fixture.write("CHANGELOG.md", &long);
        fixture.write(".gitattributes", attribute);
        let output = fixture.nuc(&["check"]);
        let out = stdout(&output);
        assert_eq!(
            out.lines().count(),
            findings,
            "{attribute}{out}{}",
            stderr(&output)
        );
        if findings == 1 {
            assert!(
                out.starts_with("CHANGELOG.md:1: docs/prose-width: 120 columns"),
                "{out}"
            );
        }
    }
}

#[test]
fn a_wide_line_holding_the_unit_separator_is_not_decided() {
    let fixture = only("width-separator", "docs/prose-width", README);
    let mut line = b"[a\x1f b](https://example.invalid/".to_vec();
    line.extend(b"a".repeat(100));
    line.extend(b")\n");
    std::fs::write(fixture.root().join("odd.md"), &line).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("odd.md:1: a line over 100 bytes"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_wide_line_the_bash_counts_otherwise_is_not_decided() {
    let fixture = only("width-bytes", "docs/prose-width", README);
    let mut line = b"[a\xff b](https://example.invalid/".to_vec();
    line.extend(b"a".repeat(100));
    line.extend(b")\n");
    std::fs::write(fixture.root().join("odd.md"), &line).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("odd.md:1: a line over 100 bytes"),
        "{}",
        stderr(&output)
    );
}

/// `shell/sed-in-place` and `shell/grep-q-pipefail` hold the scripts git lists where `nuc.toml`
/// names them, each with its key, a comment line left out and a pipe into `grep -q` held only in a
/// file that sets `pipefail`; a tree that names neither is not held by them.
/// Verifies: ARCH-rules-ported-gh-for-settings
#[test]
fn the_shell_rules_hold_sed_in_place_and_a_quiet_grep_under_pipefail() {
    let script = "#!/usr/bin/env bash\nset -euo pipefail\n# sed -i s f\nsed -i.bak s f\nsed -i '' s f\n\
                  x | grep -qE a && echo found\n";
    let spared = "#!/bin/sh\nx | grep -q a\n";
    let config =
        "minimum = \"0.16.0\"\nrules = [\"shell/sed-in-place\", \"shell/grep-q-pipefail\"]\n";
    let fixture = Fixture::project("shell-lint", config, README);
    fixture
        .write(".github/scripts/edit.sh", script)
        .write("spared.sh", spared);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(
        lines[0].starts_with(".github/scripts/edit.sh:5: shell/sed-in-place: GNU sed's in-place")
            && lines[0].ends_with("[shell/sed-in-place:flag]"),
        "{out}"
    );
    assert!(
        lines[1]
            .starts_with(".github/scripts/edit.sh:6: shell/grep-q-pipefail: a pipe into grep -q")
            && lines[1].ends_with("[shell/grep-q-pipefail:pipe]"),
        "{out}"
    );
    let off = only("shell-lint-off", "docs/template-release", README);
    off.write("a.sh", script);
    let output = off.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
}

/// `comments/python`, `comments/proto`, and `workflows/width` hold their lines where `nuc.toml`
/// names them, each with its key: a `#` comment and a docstring of Python, a `//` comment of proto,
/// and a line of a workflow that is no comment, while a pinned action with its version and a URL
/// alone pass. Where `nuc.toml` turns on `comments/width` alone, its verdicts are those of 0.16.0.
/// Verifies: API-comment-width-rules-per-kind
#[test]
fn the_rules_of_the_width_of_python_proto_and_workflows_hold_where_named() {
    let words = "word ".repeat(24);
    let words = words.trim_end();
    let sha = "a".repeat(40);
    let url = format!("https://example.invalid/{}", "a".repeat(100));
    let workflow = format!(
        "name: {words}\non: push\n# {words}\njobs:\n  a:\n    runs-on: x\n    steps:\n      \
         - uses: owner/a-long-action-name-to-pass-the-width@{sha} # v1.2.3\n      - run: {url}\n"
    );
    let files = |fixture: &Fixture| {
        fixture
            .write("a.py", &format!("# {words}\n\"\"\"{words}\n\"\"\"\n"))
            .write("a.proto", &format!("// {words}\n"))
            .write(".github/workflows/a.yml", &workflow);
    };
    let config = "minimum = \"0.16.0\"\nrules = [\"comments/python\", \"comments/proto\", \
                  \"workflows/width\"]\n";
    let fixture = Fixture::project("width-kinds", config, README);
    files(&fixture);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "a.py:1: comments/python: 121 columns — wrap the comment at 100 [comments/python:wide]\n\
         a.py:2: comments/python: 122 columns — wrap the comment at 100 [comments/python:wide]\n\
         a.proto:1: comments/proto: 122 columns — wrap the comment at 100 [comments/proto:wide]\n\
         .github/workflows/a.yml:1: workflows/width: 125 columns — wrap the line at 100 \
         [workflows/width:wide]\n\
         .github/workflows/a.yml:3: workflows/width: 121 columns — wrap the line at 100 \
         [workflows/width:wide]\n"
    );
    let old = only("width-comments-alone", "comments/width", README);
    files(&old);
    let output = old.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        ".github/workflows/a.yml:3: comments/width: 121 columns — wrap the comment at 100 \
         [comments/width:wide]\n"
    );
    // With both on, and no other rule that reads nuc.toml, a comment line of a workflow is the
    // finding of comments/width alone.
    let config = "minimum = \"0.16.0\"\nrules = [\"comments/width\", \"workflows/width\"]\n";
    let both = Fixture::project("width-both", config, README);
    files(&both);
    let output = both.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        ".github/workflows/a.yml:3: comments/width: 121 columns — wrap the comment at 100 \
         [comments/width:wide]\n\
         .github/workflows/a.yml:1: workflows/width: 125 columns — wrap the line at 100 \
         [workflows/width:wide]\n"
    );
}

/// `comments/width` reads the files git lists, but a hook the blob list of the hooks pins and a
/// file marked `linguist-generated`, and the JSON document and the SARIF log carry its findings as
/// the text does (G-7). A tree whose `nuc.toml` does not name the rule is not held by it.
/// Verifies: API-comment-width-rules-per-kind
#[test]
fn comments_width_holds_the_files_git_lists_but_a_pinned_hook_and_a_generated_file() {
    let long = format!("# {}\n", "word ".repeat(24).trim_end());
    assert_eq!(long.trim_end().chars().count(), 121);
    let fixture = only("comments-width", "comments/width", README);
    let blob = "0".repeat(40);
    fixture
        .write(".githooks/nuc.blobs", &format!("{blob} pre-push\n"))
        .write(".githooks/pre-push", &long)
        .write(".githooks/pre-commit", &long)
        .write("gen.sh", &long)
        .write(".gitattributes", "gen.sh linguist-generated\n")
        .write("src/a.rs", &format!("fn a() {{}}\n//{}", &long[1..]));
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        ".githooks/pre-commit:1: comments/width: 121 columns — wrap the comment at 100 \
         [comments/width:wide]\n\
         src/a.rs:2: comments/width: 122 columns — wrap the comment at 100 [comments/width:wide]\n"
    );
    let json = stdout(&fixture.nuc(&["check", "--format", "json"]));
    assert!(
        json.contains(
            "{\"rule\":\"comments/width\",\"reason\":\"wide\",\"file\":\".githooks/pre-commit\",\
             \"line\":1,\"message\":\"121 columns — wrap the comment at 100\"}"
        ),
        "{json}"
    );
    let sarif = stdout(&fixture.nuc(&["check", "--format", "sarif"]));
    assert_eq!(
        sarif.matches("\"ruleId\":\"comments/width\"").count(),
        2,
        "{sarif}"
    );
    let off = Fixture::project(
        "comments-width-off",
        "minimum = \"0.0.0\"\nrules = [\"docs/template-release\"]\n",
        README,
    );
    off.write("a.sh", &long);
    let output = off.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
}

/// `comments/width` leaves out a file `.gitattributes` marks `linguist-vendored`, set or true, and
/// reads one the attribute leaves unset or false; `docs/prose-width` still reads a vendored file.
/// Verifies: API-comment-width-rules-per-kind
#[test]
fn comments_width_leaves_out_a_vendored_file_that_other_rules_still_read() {
    let long = format!("# {}\n", "word ".repeat(24).trim_end());
    for (name, attribute, findings) in [
        ("width-vendored", "vendor/** linguist-vendored\n", 0),
        (
            "width-vendored-true",
            "vendor/** linguist-vendored=true\n",
            0,
        ),
        ("width-vendored-unset", "vendor/** -linguist-vendored\n", 1),
        (
            "width-vendored-false",
            "vendor/** linguist-vendored=false\n",
            1,
        ),
    ] {
        let fixture = only(name, "comments/width", README);
        fixture
            .write("vendor/up/a.sh", &long)
            .write(".gitattributes", attribute);
        let output = fixture.nuc(&["check"]);
        let out = stdout(&output);
        assert_eq!(
            out.lines().count(),
            findings,
            "{attribute}{out}{}",
            stderr(&output)
        );
    }
    let fixture = only("width-vendored-prose", "docs/prose-width", README);
    fixture
        .write("vendor/up/README.md", &format!("{}\n", "word ".repeat(24)))
        .write(".gitattributes", "vendor/** linguist-vendored\n");
    let output = fixture.nuc(&["check"]);
    assert!(
        stdout(&output).starts_with("vendor/up/README.md:1: docs/prose-width:"),
        "{}",
        stdout(&output)
    );
}

/// The shims of this `nuc`, under `.githooks/` with no blob list to pin them, hold every comment
/// line to 100 columns: a project that turns `comments/width` on is green on them whether it pins
/// them or not (#229, point 6).
/// Verifies: API-comment-width-rules-per-kind
#[test]
fn comments_width_reports_nothing_on_the_shims_unpinned() {
    let fixture = only("comments-width-shims", "comments/width", README);
    let shims = support::sources::root().join("shims");
    for entry in std::fs::read_dir(&shims).expect("shims/ is listed") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).expect("a name");
        let text = std::fs::read_to_string(&path).expect("a shim is read");
        fixture.write(&format!(".githooks/{name}"), &text);
    }
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

/// Verifies: ARCH-core-folds-index-rows
#[test]
fn a_rule_s_refusal_ends_the_run_before_the_findings_of_another_are_printed() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/template-release\", \"docs/prose-width\"]\n";
    let fixture = Fixture::project("outcome-refusal", config, "# X\n");
    let mut line = b"[a\xff b](https://example.invalid/".to_vec();
    line.extend(b"a".repeat(100));
    line.extend(b")\n");
    // Without the line the template release rule reports the README; with it the run refuses.
    assert_eq!(code(&fixture.nuc(&["check"])), Some(1));
    std::fs::write(fixture.root().join("odd.md"), &line).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "",
        "a finding was printed beside the refusal"
    );
    assert!(
        stderr(&output).contains("odd.md:1: a line over 100 bytes"),
        "{}",
        stderr(&output)
    );
}

const TRACEABILITY: &str = "minimum = \"0.0.0\"\nrules = [\"traceability/criteria\"]\n";

#[test]
fn the_criteria_of_the_specification_are_checked_where_the_bash_finds_them() {
    let fixture = Fixture::project("criteria", TRACEABILITY, README);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "docs/SPECIFICATION.md: traceability/criteria: not found — the criteria cannot be read \
         [traceability/criteria:absent]\n"
    );
    // A directory in its place is no file, as `-f` finds it.
    std::fs::create_dir_all(fixture.root().join("docs/SPECIFICATION.md")).unwrap();
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    std::fs::remove_dir(fixture.root().join("docs/SPECIFICATION.md")).unwrap();
    fixture.write(
        "docs/SPECIFICATION.md",
        "## Goals / Success Criteria\n\n- **G-1** — it works.\n- **G-1** — again.\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "docs/SPECIFICATION.md:4: traceability/criteria: identifier 'G-1' appears twice — \
         identifiers are never reused [traceability/criteria:twice]\n"
    );
    // An identifier under the other section, and an item without one.
    fixture.write(
        "docs/SPECIFICATION.md",
        "## Goals / Success Criteria\n\n- **Q-1** — fast.\n- it works.\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let keys: Vec<&str> = out
        .lines()
        .filter_map(|line| line.rsplit(' ').next())
        .collect();
    assert_eq!(
        keys,
        [
            "[traceability/criteria:section]",
            "[traceability/criteria:unnamed]"
        ],
        "{out}"
    );
    fixture.write(
        "docs/SPECIFICATION.md",
        "## Goals / Success Criteria\n\n- **G-1** — it works.\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

#[test]
fn a_specification_the_bash_reads_as_binary_is_not_decided() {
    let fixture = Fixture::project("criteria-nul", TRACEABILITY, README);
    fixture.write("docs/SPECIFICATION.md", "## Quality Goals\n- **Q-1** \0\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert!(stderr(&output).contains("NUL byte"), "{}", stderr(&output));
}

#[test]
fn the_criteria_rule_is_explained() {
    let fixture = Fixture::project("criteria-explain", TRACEABILITY, README);
    let output = fixture.nuc(&["explain", "traceability/criteria"]);
    assert_eq!(code(&output), Some(0));
    assert!(
        stdout(&output).contains("**G-n** under Goals"),
        "{}",
        stdout(&output)
    );
}

/// Verifies: NUC-checks-run-by-nuc
#[test]
fn a_sensor_without_its_self_test_fails() {
    let config = "minimum = \"0.0.0\"\nrules = [\"traceability/sensor-tests\"]\n";
    let new = cat_id("NUC", "checks-run-by-nuc");
    for release in ["v0.19.0", "unreleased"] {
        let expected = format!(
            "scripts/sensor-a.sh: traceability/sensor-tests: has no self-test \
             scripts/test-sensor-a.sh — each sensor has one that cites {new} \
             [traceability/sensor-tests:absent]\n"
        );
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("sensor-tests-{release}"), config, &readme);
        fixture.write(&format!("docs/adr/{new}.md"), &format!("# {new}: x\n"));
        fixture.write("scripts/sensor-a.sh", "#!/usr/bin/env bash\n");
        fixture.write("scripts/sensor-b.sh", "#!/usr/bin/env bash\n");
        fixture.write("scripts/test-sensor-b.sh", &mark(&new));
        let output = fixture.nuc(&["check"]);
        assert_eq!(stdout(&output), expected, "{release}: {}", stderr(&output));
    }
}

const CITATIONS: &str = "minimum = \"0.0.0\"\nrules = [\"traceability/citations\"]\n";

#[test]
fn citations_are_read_from_the_files_the_bash_reads_them_from() {
    let fixture = Fixture::project("citations", CITATIONS, README);
    fixture.write(
        "docs/SPECIFICATION.md",
        "## Goals / Success Criteria\n\n- **G-1** — it works.\n",
    );
    fixture.write(".gitignore", "ignored.txt\n");
    fixture.write("notes.md", &mark("G-7"));
    fixture.write("ignored.txt", &mark("G-7"));
    let mut binary = b"\0".to_vec();
    binary.extend_from_slice(mark("G-7").as_bytes());
    std::fs::write(fixture.root().join("binary.bin"), binary).unwrap();
    fixture.write("tests/ok.txt", &mark("G-1"));
    fixture.commit("fixture");
    // A new file git does not ignore is read, and so is a path git would quote.
    fixture.write("new.txt", &format!("x\n{}", mark("G-8")));
    fixture.write("tests/é.txt", &mark("Q-3"));
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "new.txt:2: traceability/citations: cites 'G-8', which is not a criterion of \
         docs/SPECIFICATION.md [traceability/citations:criterion]\n\
         tests/é.txt:1: traceability/citations: cites 'Q-3', which is not a criterion of \
         docs/SPECIFICATION.md [traceability/citations:criterion]\n"
    );
}

/// A marker that ends in a comma, its identifiers continued on the next comment line, fails as
/// split, before what its line cites.
/// Verifies: NUC-decisions-cite-tests, API-floor-at-v0-19-0, API-toml-minimum-rules-workflows
#[test]
fn a_marker_split_over_two_lines_fails() {
    for (release, want) in [
        (
            "v0.19.0",
            &[
                "tests/t.sh:2 traceability/citations:split",
                "tests/t.sh:2 traceability/citations:criterion",
            ][..],
        ),
        (
            "unreleased",
            &[
                "tests/t.sh:2 traceability/citations:split",
                "tests/t.sh:2 traceability/citations:criterion",
            ][..],
        ),
    ] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("split-{release}"), CITATIONS, &readme);
        fixture
            .write(
                "docs/SPECIFICATION.md",
                "## Goals / Success Criteria\n\n- **G-1** — it works.\n",
            )
            .write("tests/t.sh", &format!("x\n# {}# Q-1\n", mark("G-1, G-9,")));
        let output = fixture.nuc(&["check"]);
        assert_eq!(
            keys(&stdout(&output)),
            want,
            "{release}: {}",
            stderr(&output)
        );
    }
}

/// Markers on lines next to each other that name one identifier fail at the second, as
/// repeated; two tests that each cite it once pass, and so does one ADR with two clauses.
/// Verifies: API-citations-refuse-repeats-per-block
#[test]
fn the_markers_of_one_block_name_an_identifier_once() {
    let fixture = Fixture::project("repeated-block", CITATIONS, README);
    fixture.write(
        "docs/SPECIFICATION.md",
        "## Goals / Success Criteria\n\n- **G-1** — it works.\n\n## Quality Goals\n\n\
         - **Q-1** — fast enough.\n",
    );
    let one = cat_id("SEC", "one-rule");
    fixture.write(
        &format!("docs/adr/{one}.md"),
        &format!("# {one}: x\n\n- **Status:** 🟢 accepted\n"),
    );
    let tests = format!(
        "/// {}#[test]\nfn a() {{}}\n\n/// {}#[test]\nfn b() {{}}\n\n/// {}/// {}#[test]\n\
         fn c() {{}}\n",
        mark("G-1"),
        mark("G-1"),
        mark(&format!("{one} \u{a7}2")),
        mark(&format!("{one} \u{a7}4")),
    );
    fixture.write("tests/t.rs", &tests);
    let output = fixture.nuc(&["check"]);
    assert_eq!(stdout(&output), "", "{}", stderr(&output));
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    fixture.write(
        "tests/t.rs",
        &format!(
            "{tests}/// {}/// {}#[test]\nfn d() {{}}\n",
            mark("G-1"),
            mark("G-1, Q-1")
        ),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "tests/t.rs:14: traceability/citations: names 'G-1' twice in one marker or in one block \
         of markers — cite it once (API-citations-refuse-repeats-per-block) \
         [traceability/citations:repeated]\n"
    );
}

/// Each identifier of a marker is read with the clauses after it: a criterion after a clause
/// counts as cited, an unknown one fails, and one ADR named twice in one marker is a repeat only
/// with a clause in common.
/// Verifies: API-markers-read-each-identifier
#[test]
fn a_marker_reads_each_identifier_after_a_clause() {
    let config =
        "minimum = \"0.0.0\"\nrules = [\"traceability/citations\", \"traceability/coverage\"]\n";
    let fixture = Fixture::project("after-a-clause", config, README);
    let one = cat_id("SEC", "one-rule");
    fixture
        .write(
            "docs/SPECIFICATION.md",
            "## Goals / Success Criteria\n\n- **G-1** — it works.\n\n- **G-6** — it reads.\n",
        )
        .write(
            &format!("docs/adr/{one}.md"),
            &format!("# {one}: x\n\n- **Status:** 🟢 accepted\n"),
        );
    let test = |ids: &str| format!("/// {}#[test]\nfn a() {{}}\n", mark(ids));
    fixture.write(
        "tests/t.rs",
        &format!(
            "{}\n{}",
            test("G-1"),
            test(&format!("{one} \u{a7}1, G-6 and {one} \u{a7}4"))
        ),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(stdout(&output), "", "{}", stderr(&output));
    assert_eq!(stderr(&output), "nuc check passed (2 rules).\n");
    assert_eq!(code(&output), Some(0));
    fixture.write(
        "tests/t.rs",
        &format!(
            "{}\n{}\n{}",
            test("G-1, G-6"),
            test(&format!("{one} \u{a7}1, G-99")),
            test(&format!("{one} \u{a7}2, {one} \u{a7}2"))
        ),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        keys(&stdout(&output)),
        [
            "tests/t.rs:5 traceability/citations:criterion",
            "tests/t.rs:9 traceability/citations:repeated",
        ],
        "{}",
        stdout(&output)
    );
    assert!(stdout(&output).contains("'G-99'"), "{}", stdout(&output));
}

/// A character a UTF-8 locale reads as space, U+3000 here, is not decided where the bash's
/// reading of it counts: on the line after a split marker, where the bash under C.UTF-8 reports
/// `split`, and on a marker's line.
/// Verifies: NUC-decisions-cite-tests, API-floor-at-v0-19-0, API-toml-minimum-rules-workflows
#[test]
fn a_space_of_a_utf8_locale_where_a_marker_is_read_is_not_decided() {
    for (release, text, want) in [
        (
            "split",
            format!("{}#\u{3000}Q-1\n", mark("G-1,")),
            Some("tests/t.sh:2: "),
        ),
        ("line", mark("G-1\u{3000}Q-1"), Some("tests/t.sh:1: ")),
    ] {
        let fixture = Fixture::project(&format!("utf8-space-{release}"), CITATIONS, README);
        fixture
            .write(
                "docs/SPECIFICATION.md",
                "## Goals / Success Criteria\n\n- **G-1** — it works.\n",
            )
            .write("tests/t.sh", &text);
        let output = fixture.nuc(&["check"]);
        match want {
            Some(line) => {
                assert_eq!(code(&output), Some(2), "{release}: {}", stdout(&output));
                assert!(
                    stderr(&output).contains(line) && stderr(&output).contains("U+3000"),
                    "{release}: {}",
                    stderr(&output)
                );
            }
            None => assert_eq!(code(&output), Some(0), "{release}: {}", stderr(&output)),
        }
    }
}

/// `and` joins the identifiers of a marker, and each counts as cited: the criteria it names are no
/// pending work, and one that names nothing fails.
/// Verifies: NUC-decisions-cite-tests, API-floor-at-v0-19-0, API-toml-minimum-rules-workflows
#[test]
fn and_joins_the_identifiers_of_a_marker() {
    let config =
        "minimum = \"0.0.0\"\nrules = [\"traceability/citations\", \"traceability/coverage\"]\n";
    for (release, want, note) in [
        (
            "v0.19.0",
            &["tests/t.txt:1 traceability/citations:criterion"][..],
            "nuc check: 1 finding(s).\n",
        ),
        (
            "unreleased",
            &["tests/t.txt:1 traceability/citations:criterion"][..],
            "nuc check: 1 finding(s).\n",
        ),
    ] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("joined-{release}"), config, &readme);
        fixture
            .write(
                "docs/SPECIFICATION.md",
                "## Goals / Success Criteria\n\n- **G-1** — it works.\n\n\
                 ## Quality Goals\n\n- **Q-1** — fast enough.\n",
            )
            .write("tests/t.txt", &mark("G-1 and Q-1 and Q-9"));
        let output = fixture.nuc(&["check"]);
        assert_eq!(
            keys(&stdout(&output)),
            want,
            "{release}: {}",
            stderr(&output)
        );
        assert_eq!(stderr(&output), note, "{release}");
    }
}

/// The self-test of a sensor cites the ADR that decides the checks on every tree of v0.19.0 on,
/// whether the ADR it superseded is still a file or not; a self-test that cites only the
/// superseded one, or neither, fails. A record where the old ADR is still in force beside the
/// successor's file asks the successor too. The rules on citations agree.
/// Verifies: API-sensor-tests-cite-checks-adr
#[test]
fn a_sensor_s_self_test_cites_the_adr_on_the_checks_in_force() {
    let config = "minimum = \"0.0.0\"\nrules = [\"traceability/sensor-tests\", \
                  \"traceability/citations\", \"docs/adr-refs\"]\n";
    let (old, new) = (
        cat_id("NUC", "checks-are-bash"),
        cat_id("NUC", "checks-run-by-nuc"),
    );
    let other = cat_id("SEC", "host-socket-closed");
    let adr = |id: &str, status: &str| format!("# {id}: x\n\n- **Status:** {status}\n");
    let superseded = adr(&old, &format!("⚪ superseded by [{new}]({new}.md)"));
    let accepted_new = adr(&new, "🟢 accepted");
    let accepted_other = adr(&other, "🟢 accepted");
    let accepted_old = adr(&old, "🟢 accepted");
    let uncited = |id: &str| {
        vec![format!(
            "scripts/test-sensor-x.sh: traceability/sensor-tests: does not cite {id} — the \
             self-test of a sensor cites the ADR that decides the checks \
             [traceability/sensor-tests:uncited]"
        )]
    };
    let with_old = vec![
        (old.clone(), &superseded),
        (new.clone(), &accepted_new),
        (other.clone(), &accepted_other),
    ];
    let without_old = vec![
        (new.clone(), &accepted_new),
        (other.clone(), &accepted_other),
    ];
    let old_in_force = vec![(old.clone(), &accepted_old), (new.clone(), &accepted_new)];
    // The release, the record, the ADR the self-test cites, and the lines `nuc check` gives.
    type Case<'a> = (&'a str, Vec<(String, &'a String)>, String, Vec<String>);
    let cases: Vec<Case> = vec![
        ("v0.19.0", with_old.clone(), new.clone(), vec![]),
        ("v0.20.0", without_old.clone(), new.clone(), vec![]),
        ("v0.19.0", with_old.clone(), other.clone(), uncited(&new)),
        ("v0.20.0", without_old.clone(), other.clone(), uncited(&new)),
        ("v0.19.0", old_in_force.clone(), new.clone(), vec![]),
        ("v0.19.0", old_in_force, old.clone(), uncited(&new)),
        ("v0.19.0", with_old, old.clone(), {
            let mut lines = vec![
                format!(
                    "scripts/test-sensor-x.sh:1: docs/adr-refs: cites '{old}', which is \
                     superseded by {new} — cite the successor on this line \
                     (NUC-adrs-are-named-by-category §6) [docs/adr-refs:inactive]"
                ),
                format!(
                    "scripts/test-sensor-x.sh:1: traceability/citations: cites '{old}', which is \
                     superseded or rejected — a test cannot verify a decision no longer in force \
                     [traceability/citations:inactive]"
                ),
            ];
            lines.extend(uncited(&new));
            lines
        }),
    ];
    for (i, (release, record, cited, want)) in cases.into_iter().enumerate() {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("sensor-cites-{i}"), config, &readme);
        let mut index = String::from("# ADRs\n\n");
        for (id, text) in &record {
            fixture.write(&format!("docs/adr/{id}.md"), text);
            index.push_str(&format!("- [{id}]({id}.md)\n"));
        }
        fixture
            .write("docs/adr/README.md", &index)
            .write("scripts/sensor-x.sh", "#!/usr/bin/env bash\n")
            .write("scripts/test-sensor-x.sh", &mark(&cited));
        let output = fixture.nuc(&["check"]);
        let lines: Vec<String> = stdout(&output).lines().map(str::to_owned).collect();
        assert_eq!(lines, want, "{i} {release} {cited}: {}", stderr(&output));
    }
}

/// The record's ADR on the checks is read only where the tree has a sensor, and through the
/// guard: linked outside the repository, it refuses nothing on a tree without a sensor and is not
/// decided on one with a sensor; a directory in its place is no file, as `-f` finds it.
/// Verifies: API-sensor-tests-cite-checks-adr
#[cfg(unix)]
#[test]
fn the_adr_on_the_checks_is_read_only_for_a_sensor_and_through_the_guard() {
    let config = "minimum = \"0.0.0\"\nrules = [\"traceability/sensor-tests\"]\n";
    let outside = Fixture::new("checks-adr-outside");
    outside.write("adr.md", "# x\n\n- **Status:** 🟢 accepted\n");
    let new = cat_id("NUC", "checks-run-by-nuc");
    let absent = format!("docs/adr/{new}.md traceability/sensor-tests:adr");
    // The name, the ADR linked outside or a directory, whether the tree has a sensor, the exit
    // code, and the keys or the refusal `nuc check` gives.
    let cases: [(&str, bool, bool, i32, &str); 4] = [
        ("unsensed", true, false, 0, ""),
        ("sensed", true, true, 2, "outside the repository"),
        ("directory", false, true, 1, &absent),
        ("unsensed-directory", false, false, 0, ""),
    ];
    for (name, linked, sensed, want, said) in cases {
        let fixture = Fixture::project(&format!("checks-adr-{name}"), config, README);
        let path = fixture.root().join(format!("docs/adr/{new}.md"));
        std::fs::create_dir_all(path.parent().expect("docs/adr/")).expect("docs/adr/");
        if linked {
            std::os::unix::fs::symlink(outside.root().join("adr.md"), &path).expect("a link");
        } else {
            fixture.write(&format!("docs/adr/{new}.md/x"), "x\n");
        }
        if sensed {
            fixture
                .write("scripts/sensor-x.sh", "#!/usr/bin/env bash\n")
                .write("scripts/test-sensor-x.sh", &mark(&new));
        }
        let output = fixture.nuc(&["check"]);
        let (out, err) = (stdout(&output), stderr(&output));
        assert_eq!(code(&output), Some(want), "{name}: {out}{err}");
        match want {
            1 => assert_eq!(keys(&out), [said], "{name}: {err}"),
            2 => assert!(err.contains(said), "{name}: {err}"),
            _ => {}
        }
    }
}

/// A sensor of a host's subdirectory needs its self-test beside it, and a script below that
/// subdirectory is no sensor.
/// Verifies: NUC-checks-run-by-nuc, API-floor-at-v0-19-0, API-toml-minimum-rules-workflows
#[test]
fn a_host_s_sensor_needs_its_self_test_beside_it() {
    let config = "minimum = \"0.0.0\"\nrules = [\"traceability/sensor-tests\"]\n";
    for (release, want) in [
        (
            "v0.19.0",
            &["scripts/host/github/sensor-x.sh traceability/sensor-tests:absent"][..],
        ),
        (
            "unreleased",
            &["scripts/host/github/sensor-x.sh traceability/sensor-tests:absent"][..],
        ),
    ] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("host-sensor-{release}"), config, &readme);
        let new = cat_id("NUC", "checks-run-by-nuc");
        fixture
            .write(&format!("docs/adr/{new}.md"), &format!("# {new}: x\n"))
            .write("scripts/host/github/sensor-x.sh", "#!/usr/bin/env bash\n")
            .write(
                "scripts/host/github/fixtures/sensor-y.sh",
                "#!/usr/bin/env bash\n",
            )
            .write("scripts/test-sensor-x.sh", &mark(&new));
        let output = fixture.nuc(&["check"]);
        assert_eq!(
            keys(&stdout(&output)),
            want,
            "{release}: {}",
            stderr(&output)
        );
    }
}

/// A script of a host's subdirectory tracked without the executable bit fails, and a file under
/// its `fixtures/` is not held.
/// Verifies: NUC-checks-run-by-nuc, API-floor-at-v0-19-0, API-toml-minimum-rules-workflows
#[test]
fn shell_mode_holds_a_host_s_scripts_but_not_their_fixtures() {
    let config = "minimum = \"0.0.0\"\nrules = [\"shell/mode\"]\n";
    for (release, want) in [
        (
            "v0.19.0",
            &["scripts/host/github/check-x.sh shell/mode:exec"][..],
        ),
        (
            "unreleased",
            &["scripts/host/github/check-x.sh shell/mode:exec"][..],
        ),
    ] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("host-mode-{release}"), config, &readme);
        fixture
            .write("scripts/host/github/check-x.sh", "#!/usr/bin/env bash\n")
            .write(
                "scripts/host/github/fixtures/case.sh",
                "#!/usr/bin/env bash\n",
            );
        fixture.git(&["add", "--", "scripts"]);
        fixture.git(&[
            "update-index",
            "--chmod=-x",
            "--",
            "scripts/host/github/check-x.sh",
            "scripts/host/github/fixtures/case.sh",
        ]);
        let output = fixture.nuc(&["check"]);
        assert_eq!(
            keys(&stdout(&output)),
            want,
            "{release}: {}",
            stderr(&output)
        );
    }
}

/// A script of the GitHub adapter tracked without the executable bit fails, and passes with it; a
/// file deeper below `.github/scripts/` is not held.
/// Verifies: API-shell-mode-holds-adapter-scripts
#[test]
fn shell_mode_holds_the_adapter_s_scripts() {
    let config = "minimum = \"0.0.0\"\nrules = [\"shell/mode\"]\n";
    let fixture = Fixture::project("adapter-mode", config, README);
    fixture
        .write(".github/scripts/x.sh", "#!/usr/bin/env bash\n")
        .write(".github/scripts/lib/y.sh", "#!/usr/bin/env bash\n");
    fixture.git(&["add", "--", ".github"]);
    let chmod = |bit: &str| {
        fixture.git(&[
            "update-index",
            &format!("--chmod={bit}x"),
            "--",
            ".github/scripts/x.sh",
            ".github/scripts/lib/y.sh",
        ])
    };
    chmod("-");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            ".github/scripts/x.sh: shell/mode: is tracked with mode 100644, not 100755 ({} §6), \
             so a direct call is refused — a script is run, and git keeps its executable bit: git \
             update-index --chmod=+x -- .github/scripts/x.sh [shell/mode:exec]\n",
            cat_id("NUC", "checks-run-by-nuc")
        )
    );
    chmod("+");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
}

#[test]
fn a_marker_beside_a_nul_byte_past_the_first_buffer_is_not_decided() {
    let fixture = Fixture::project("citations-nul", CITATIONS, README);
    let mut bytes = mark("G-1").into_bytes();
    bytes.extend(std::iter::repeat_n(b'x', 40 * 1024));
    bytes.push(0);
    std::fs::write(fixture.root().join("late.bin"), bytes).unwrap();
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(stderr(&output).contains("late.bin"), "{}", stderr(&output));
}

#[cfg(unix)]
#[test]
fn a_path_that_is_no_utf8_is_read_and_refused_only_where_it_holds_a_marker() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = Fixture::project("citations-bytes", CITATIONS, README);
    fixture.write(
        "docs/SPECIFICATION.md",
        "## Goals / Success Criteria\n\n- **G-1** — it works.\n",
    );
    let name = fixture
        .root()
        .join(std::ffi::OsStr::from_bytes(b"n\xffo.txt"));
    // A file system that holds only UTF-8 names, as APFS on macOS, cannot have the path at all.
    if std::fs::write(&name, "nothing here\n").is_err() {
        return;
    }
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    std::fs::write(&name, mark("G-1")).unwrap();
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("n\u{FFFD}o.txt"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn the_criteria_without_a_test_are_named_in_the_summary_and_never_fail_the_run() {
    let config = "minimum = \"0.0.0\"\nrules = [\"traceability/coverage\"]\n";
    let fixture = Fixture::project("coverage", config, README);
    fixture.write(
        "docs/SPECIFICATION.md",
        "## Goals / Success Criteria\n\n- **G-1** — a.\n- **G-2** — b.\n\n## Quality Goals\n\n\
         - **Q-1** — c.\n",
    );
    fixture.write("tests/t.txt", &mark("G-2"));
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
    assert_eq!(
        stderr(&output),
        "nuc check passed (1 rules); 2 criteria without a test: G-1 Q-1.\n"
    );
    let decision = cat_id("SEC", "decision");
    fixture.write(
        &format!("docs/adr/{decision}.md"),
        &format!("# {decision}: decision\n\n- **Status:** 🟢 accepted\n"),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let expected = format!("docs/adr/{decision}.md: traceability/coverage: {decision} is accepted");
    assert!(
        stdout(&output).starts_with(&expected),
        "{}",
        stdout(&output)
    );
    assert_eq!(
        stderr(&output),
        "nuc check: 1 finding(s); 2 criteria without a test: G-1 Q-1.\n"
    );
}

/// The rules the record of template release v0.9.0 retired stay known, so that a `nuc.toml` that
/// lists them is read, and report nothing on a tree of a release `nuc` decides.
#[test]
fn the_retired_rules_report_nothing_from_v0_9_0_on() {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-numbering\", \"docs/no-draft-on-main\", \
                  \"docs/inherited-adrs\"]\n";
    let fixture = Fixture::project("retired-rules", config, README);
    fixture
        .write("docs/adr/0002-gap.md", "# ADR-0002: a gap\n")
        .write("docs/adr/draft-next.md", "# Next\n")
        .commit("A numbered ADR with a gap before it, and a draft");
    let ready = [("GITHUB_BASE_REF", "main"), ("PULL_REQUEST_DRAFT", "false")];
    let output = fixture.nuc_with(&ready, &["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

/// A project of template release v0.19.0 with `hooks/pin` and `hooks/toml` on: the shims of
/// `support::SHIMS_RELEASE` as its hooks, a blob list of that release that pins each by the blob
/// git computes and names the `hook/` rules of its row of the table of `hooks/pin`, and a
/// `nuc.toml` of that minimum that names them, committed (API-blob-lists-pinned-at-floor).
fn pinned_hooks(name: &str) -> Fixture {
    let release = support::SHIMS_RELEASE;
    let config = format!("minimum = \"{release}\"\nrules = [{TOML_ALL}]\n");
    let fixture = Fixture::project(
        name,
        &config,
        "# Fixture\n\n- **Template release:** v0.19.0\n",
    );
    let mut list = format!("# The pin\nrelease v{release}\n");
    for (hook, shim) in SHIMS {
        let path = format!(".githooks/{hook}");
        fixture.write(&path, shim);
        let blob = stdout(&fixture.git(&["hash-object", "--", &path]));
        list.push_str(&format!("{} {hook}\n", blob.trim()));
    }
    let row = nuc::pin::shims(release).expect("the table holds the release of the shims");
    for rule in row.rules {
        list.push_str(&format!("rule {rule}\n"));
    }
    fixture
        .write(".githooks/nuc.blobs", &list)
        .commit("The pinned hooks");
    fixture
}

/// The row of the release being built is the files under `shims/` and the `hook/` rules of the
/// code, and the copies of the tests are the shims of the row they copy.
/// Verifies: API-blob-lists-pinned-at-floor
#[test]
fn the_table_of_the_pin_holds_the_shims_of_this_release_and_of_the_copies() {
    let root = support::sources::root();
    let release = env!("CARGO_PKG_VERSION");
    let row = nuc::pin::shims(release).unwrap_or_else(|| panic!("no row of v{release}"));
    for hook in nuc::pin::PINNED_HOOKS {
        let output = support::git_in(root, &["hash-object", "--", &format!("shims/{hook}")]);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        assert_eq!(Some(stdout(&output).trim()), row.blob(hook), "shims/{hook}");
    }
    let mut rules: Vec<&str> = nuc::hook::ALL.iter().map(|rule| rule.id).collect();
    rules.sort_unstable();
    assert_eq!(rules, row.rules);
    let copied = nuc::pin::shims(support::SHIMS_RELEASE).expect("a row of the copies");
    let fixture = Fixture::project("hooks-copies", CONFIG, README);
    for (hook, shim) in SHIMS {
        fixture.write(hook, shim);
        let blob = stdout(&fixture.git(&["hash-object", "--", hook]));
        assert_eq!(
            Some(blob.trim()),
            copied.blob(hook),
            "tests/shims/v0-15-0/{hook}"
        );
    }
}

/// A pin whose `release` line was moved by hand, one with a rule line deleted, and one of a
/// release the table lacks each fail `nuc check` with the key of `hooks/pin`.
/// Verifies: API-blob-lists-pinned-at-floor
#[test]
fn a_pin_not_of_the_release_it_names_fails_nuc_check() {
    let cases: [(&str, &str, &str, &str); 3] = [
        (
            "hooks/pin:blob",
            "release v0.15.0\n",
            "release v0.11.0\n",
            ".githooks/nuc.blobs: hooks/pin: pins the hook 'merge-adr-index' by a blob other than \
             its shim in nuc-tools v0.11.0",
        ),
        (
            "hooks/pin:rule",
            "rule hook/merge-docs\n",
            "",
            ".githooks/nuc.blobs: hooks/pin: lacks the line 'rule hook/merge-docs' of nuc-tools \
             v0.15.0",
        ),
        (
            "hooks/pin:unknown",
            "release v0.15.0\n",
            "release v0.10.0\n",
            ".githooks/nuc.blobs: hooks/pin: names nuc-tools v0.10.0, whose shims this nuc does \
             not know",
        ),
    ];
    for (key, from, to, line) in cases {
        let name = key.replace([':', '/'], "-");
        let fixture = pinned_hooks(&format!("release-{name}"));
        edit(&fixture, ".githooks/nuc.blobs", |t| t.replace(from, to));
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(1), "{key}: {}", stderr(&output));
        let out = stdout(&output);
        assert!(out.starts_with(line), "{key}: {out}");
        assert!(out.contains(&format!("[{key}]\n")), "{key}: {out}");
    }
}

/// Read and change a file of the fixture.
fn edit(fixture: &Fixture, path: &str, change: impl FnOnce(String) -> String) {
    let text = std::fs::read_to_string(fixture.root().join(path)).expect("readable");
    fixture.write(path, &change(text));
}

/// Verifies: NUC-hooks-and-index-run-nuc
#[test]
fn the_hooks_their_blob_list_and_nuc_toml_pass() {
    // test-check-hooks.sh: the repository's hooks, blob list, and nuc.toml
    let fixture = pinned_hooks("hooks-pass");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(stderr(&output).contains("nuc check passed (2 rules)"));
    std::fs::remove_file(fixture.root().join(".githooks/nuc.blobs")).expect("removed");
    fixture.write(
        "nuc.toml",
        "minimum = \"0.0.1\"\nrules = [\"hooks/pin\", \"hooks/toml\"]\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stdout(&output));
}

/// A tree whose `.githooks/` holds the four other hooks and no shim of the index's driver pins
/// the four alone, and its Dev Container names the command of `nuc` as the driver.
/// Verifies: API-index-driver-is-nuc
#[test]
fn a_tree_without_the_shim_pins_four_hooks_and_names_nuc_as_the_driver() {
    let fixture = pinned_hooks("hooks-four");
    std::fs::remove_file(fixture.root().join(".githooks/merge-adr-index")).expect("removed");
    edit(&fixture, ".githooks/nuc.blobs", |t| {
        t.lines()
            .filter(|l| !l.ends_with(" merge-adr-index"))
            .map(|l| format!("{l}\n"))
            .collect()
    });
    fixture.write(
        "nuc.toml",
        "minimum = \"0.15.0\"\nrules = [\"hooks/pin\", \"devcontainer/git-settings\"]\n",
    );
    let post = |driver: &str| {
        format!(
            "{{\n  \"postStartCommand\": \"git config core.hooksPath .githooks && git config \
             merge.ff false && git config pull.ff only && git config merge.adr-index.driver \
             '{driver} %O %A %B %S %X %Y'\"\n}}\n"
        )
    };
    fixture.write(
        ".devcontainer/devcontainer.json",
        &post("nuc hook merge-adr-index"),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("nuc check passed (2 rules)"),
        "{}",
        stderr(&output)
    );
    fixture.write(
        ".devcontainer/devcontainer.json",
        &post(".githooks/merge-adr-index"),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        ".devcontainer/devcontainer.json: devcontainer/git-settings: postStartCommand does not \
         run 'git config merge.adr-index.driver 'nuc hook merge-adr-index %O %A %B %S %X %Y'' \
         — the git hooks and the merge settings they rely on are enabled on every start \
         (NUC-container-hides-host-daemon §6) [devcontainer/git-settings:absent]\n"
    );
}

/// A change a case makes to the fixture.
type Change<'a> = &'a dyn Fn(&Fixture);

/// Verifies: NUC-hooks-and-index-run-nuc
#[test]
fn a_blob_list_that_breaks_the_pin_fails_as_hooks_pin() {
    let cases: [(&str, Change, &str); 8] = [
        // test-check-hooks.sh: a hook edited by hand
        (
            "edited",
            &|f| edit(f, ".githooks/pre-push", |t| t + "# edited by hand\n"),
            "differs",
        ),
        // test-check-hooks.sh: a hook the list does not pin
        (
            "unlisted",
            &|f| {
                edit(f, ".githooks/nuc.blobs", |t| {
                    t.lines()
                        .filter(|l| !l.ends_with(" pre-commit"))
                        .map(|l| format!("{l}\n"))
                        .collect()
                })
            },
            "unlisted",
        ),
        // test-check-hooks.sh: a hook the list pins and the tree lacks
        (
            "missing",
            &|f| {
                std::fs::remove_file(f.root().join(".githooks/reference-transaction"))
                    .expect("removed")
            },
            "missing",
        ),
        // test-check-hooks.sh: a list without a release
        (
            "no-release",
            &|f| {
                edit(f, ".githooks/nuc.blobs", |t| {
                    t.replace("release v0.15.0\n", "")
                })
            },
            "release",
        ),
        // test-check-hooks.sh: a line the list cannot read
        (
            "bad-entry",
            &|f| edit(f, ".githooks/nuc.blobs", |t| t + "pre-push 1234\n"),
            "entry",
        ),
        // test-check-hooks.sh: a list that pins a file of the project's own, though its blob holds
        (
            "foreign",
            &|f| {
                let blob = stdout(&f.git(&["hash-object", "--", ".githooks/pre-push"]));
                f.write(
                    ".githooks/own",
                    &std::fs::read_to_string(f.root().join(".githooks/pre-push"))
                        .expect("readable"),
                );
                edit(f, ".githooks/nuc.blobs", |t| {
                    format!("{t}{} own\n", blob.trim())
                });
            },
            "foreign",
        ),
        // test-check-hooks.sh: a list that pins a path outside the hooks
        (
            "outside",
            &|f| {
                edit(f, ".githooks/nuc.blobs", |t| {
                    format!("{t}{} ../pre-push\n", "0".repeat(40))
                })
            },
            "foreign",
        ),
        // test-check-hooks.sh: no blob list
        (
            "no-list",
            &|f| std::fs::remove_file(f.root().join(".githooks/nuc.blobs")).expect("removed"),
            "absent",
        ),
    ];
    for (name, change, reason) in cases {
        let fixture = pinned_hooks(&format!("hooks-pin-{name}"));
        change(&fixture);
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(1), "{name}: {}", stderr(&output));
        assert!(
            stdout(&output).contains(&format!("[hooks/pin:{reason}]\n")),
            "{name}: {}",
            stdout(&output)
        );
        if name == "edited" {
            assert!(
                stdout(&output).starts_with(
                    ".githooks/pre-push: hooks/pin: differs from the shim \
                                             of nuc-tools v0.15.0 that .githooks/nuc.blobs pins"
                ),
                "the finding names the hook: {}",
                stdout(&output)
            );
        }
    }
}

/// The finding cites NUC-hooks-and-index-run-nuc, on a tree without its file.
/// Verifies: NUC-hooks-and-index-run-nuc, API-citations-name-homes-in-force §1
#[test]
fn a_hook_checked_out_with_crlf_under_core_autocrlf_holds_its_blob_as_git_stores_it() {
    // test-check-hooks.sh: a hook checked out with CRLF under core.autocrlf passes as git stores it
    let fixture = pinned_hooks("hooks-crlf");
    edit(&fixture, ".githooks/pre-commit", |t| {
        t.replace('\n', "\r\n")
    });
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).lines().next(),
        Some(
            ".githooks/pre-commit: hooks/pin: differs from the shim of nuc-tools v0.15.0 that \
                 .githooks/nuc.blobs pins — a hook is the release's file unchanged; take it again \
                 from shims/ of that release (NUC-hooks-and-index-run-nuc §1, §2) \
                 [hooks/pin:differs]"
        )
    );
    fixture.git(&["config", "core.autocrlf", "true"]);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
}

/// The rules of the `nuc.toml` of [`pinned_hooks`] without `hook/push-checks`, and with it: the
/// two rules of the hooks and the `hook/` rules of `support::SHIMS_RELEASE`.
const TOML_RULES: &str = "\"hooks/pin\", \"hooks/toml\", \"hook/commit-docs\", \
                          \"hook/commit-on-main\", \"hook/concluded-merge-on-feat\", \
                          \"hook/main-moves\", \"hook/merge-checks\", \"hook/merge-docs\", \
                          \"hook/merge-on-feat\", \"hook/merge-on-main\", \"hook/push-fixups\", \
                          \"hook/push-to-main\"";
const TOML_ALL: &str = "\"hooks/pin\", \"hooks/toml\", \"hook/commit-docs\", \
                        \"hook/commit-on-main\", \"hook/concluded-merge-on-feat\", \
                        \"hook/main-moves\", \"hook/merge-checks\", \"hook/merge-docs\", \
                        \"hook/merge-on-feat\", \"hook/merge-on-main\", \"hook/push-checks\", \
                        \"hook/push-fixups\", \"hook/push-to-main\"";

/// `nuc check` on the hooks of [`pinned_hooks`] of the release with the `nuc.toml` given, none
/// for no file.
fn check_toml(name: &str, toml: Option<&str>) -> std::process::Output {
    let fixture = pinned_hooks(&format!("hooks-toml-{name}"));
    match toml {
        Some(toml) => {
            fixture.write("nuc.toml", toml);
        }
        None => std::fs::remove_file(fixture.root().join("nuc.toml")).expect("removed"),
    }
    fixture.nuc(&["check"])
}

/// Verifies: NUC-hooks-and-index-run-nuc
#[test]
fn a_nuc_toml_that_breaks_clause_3_fails_as_hooks_toml() {
    let cases = [
        // test-check-hooks.sh: a minimum older than the release of the hooks
        (
            "old",
            format!("minimum = \"0.1.0\"\nrules = [{TOML_ALL}]\n"),
            "minimum",
        ),
        // test-check-hooks.sh: a rules list that lacks a hook/ rule
        (
            "lacks-rule",
            format!("minimum = \"0.15.0\"\nrules = [{TOML_RULES}]\n"),
            "rule",
        ),
        // test-check-hooks.sh: a hook/ rule only in a comment after a rule
        (
            "trailing-comment",
            format!("minimum = \"0.15.0\"\nrules = [\n{TOML_RULES}, # \"hook/push-checks\",\n]\n"),
            "rule",
        ),
        // test-check-hooks.sh: a hook/ rule only in a comment of the rules list
        (
            "commented-rule",
            format!(
                "minimum = \"0.15.0\"\nrules = [\n  # \"hook/push-checks\",\n{TOML_RULES}\n]\n"
            ),
            "rule",
        ),
    ];
    for (name, toml, reason) in cases {
        let output = check_toml(name, Some(&toml));
        assert_eq!(code(&output), Some(1), "{name}: {}", stderr(&output));
        assert!(
            stdout(&output).contains(&format!("[hooks/toml:{reason}]\n")),
            "{name}: {}",
            stdout(&output)
        );
        if name == "lacks-rule" {
            assert!(
                stdout(&output).contains("'hook/push-checks'"),
                "the finding names the rule"
            );
        }
    }
    // test-check-hooks.sh: a minimum newer than the release, on one line of rules
    // test-check-hooks.sh: further rules besides the hook/ rules
    for toml in [
        format!("minimum = \"0.15.1\"\nrules = [{TOML_ALL}]\n"),
        format!("minimum = \"0.16.0\"\nrules = [{TOML_ALL}, \"docs/template-release\"]\n"),
    ] {
        let output = check_toml("newer", Some(&toml));
        assert_eq!(code(&output), Some(0), "{toml}: {}", stdout(&output));
    }
}

/// A `nuc.toml` the bash's check of clause 3 reads and `nuc` refuses before any rule runs, as it
/// refuses it for every command: none, one without a minimum, one that requires a newer `nuc`, and
/// one that names a rule no `nuc` knows.
/// Verifies: NUC-hooks-and-index-run-nuc
#[test]
fn a_nuc_toml_nuc_cannot_take_is_refused_before_hooks_toml_runs() {
    let cases = [
        // test-check-hooks.sh: no nuc.toml
        ("no-toml", None, "config/toml:missing"),
        // test-check-hooks.sh: a nuc.toml without a minimum
        (
            "no-minimum",
            Some(format!("minimum = \"\"\nrules = [{TOML_ALL}]\n")),
            "config/toml:unreadable",
        ),
        // G-5: a minimum newer than the running nuc, which the bash's check does not compare
        (
            "major",
            Some(format!("minimum = \"99.0.0\"\nrules = [{TOML_ALL}]\n")),
            "config/toml:old",
        ),
        // test-check-hooks.sh: a '#' inside a string starts no comment
        (
            "hash-in-string",
            Some(format!(
                "minimum = \"0.15.0\"\nrules = [{TOML_ALL}, \"docs/x#y\"] # a comment\n"
            )),
            "config/toml:unknown",
        ),
    ];
    for (name, toml, key) in cases {
        let output = check_toml(name, toml.as_deref());
        assert_eq!(code(&output), Some(2), "{name}: {}", stdout(&output));
        assert!(
            stderr(&output).contains(&format!("[{key}]")),
            "{name}: {}",
            stderr(&output)
        );
    }
}

/// Verifies: Q-1
#[test]
fn a_release_of_the_hooks_beyond_64_bits_is_not_decided() {
    let fixture = pinned_hooks("hooks-release-wide");
    edit(&fixture, ".githooks/nuc.blobs", |t| {
        t.replace("release v0.15.0", "release v18446744073709551616.0.0")
    });
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("which the bash's arithmetic wraps — not decided"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: Q-7, SEC-repository-commands-neutralized-in-submodules
#[test]
fn a_hook_whose_attributes_name_a_filter_is_not_hashed_and_not_decided() {
    let fixture = pinned_hooks("hooks-filter");
    let canary = fixture.root().join("canary-ran");
    let driver = format!(
        "sh -c 'echo ran > \"{}\"; cat'",
        canary.display().to_string().replace('\\', "/")
    );
    fixture.write(".gitattributes", ".githooks/pre-push filter=bait\n");
    fixture.git(&["config", "filter.bait.clean", &driver]);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains(
            ".githooks/pre-push: its attributes name a filter, whose driver git would run to hash \
             it — not decided"
        ),
        "{}",
        stderr(&output)
    );
    assert!(!canary.exists(), "nuc check ran the filter's driver");
}

/// An attribute `unset` or `unspecified` by its value, `filter=unset`, names the driver of that
/// name, whose `clean` command git runs to hash the hook: it is not hashed and not decided. A
/// driver named `unspecified` has every hook not decided, since `check-attr` prints the same
/// for an attribute no file sets.
/// Verifies: Q-7, SEC-repository-commands-neutralized-in-submodules
#[test]
fn a_hook_under_a_filter_named_unset_or_unspecified_is_not_hashed_and_not_decided() {
    for name in ["unset", "unspecified"] {
        let fixture = pinned_hooks(&format!("hooks-filter-{name}"));
        let canary = fixture.root().join("canary-ran");
        let driver = format!(
            "sh -c 'echo ran > \"{}\"; cat'",
            canary.display().to_string().replace('\\', "/")
        );
        fixture.write(
            ".gitattributes",
            &format!(".githooks/pre-push filter={name}\n"),
        );
        fixture.git(&["config", &format!("filter.{name}.clean"), &driver]);
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{name}: {}", stdout(&output));
        assert!(
            stderr(&output).contains(
                ": its attributes name a filter, whose driver git would run to hash it — not \
                 decided"
            ),
            "{name}: {}",
            stderr(&output)
        );
        assert!(
            !canary.exists(),
            "{name}: nuc check ran the filter's driver"
        );
    }
}

/// A hook the index lacks is held to the attributes the caller's environment has git read: one
/// that puts it under a filter of the repository has the bash's git hash it otherwise.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[test]
fn an_untracked_hook_the_caller_s_environment_filters_is_not_decided() {
    let fixture = pinned_hooks("hooks-environment");
    fixture.git(&["rm", "-q", "--cached", ".githooks/pre-push"]);
    fixture.git(&["commit", "-q", "-m", "untrack a hook"]);
    fixture.git(&["config", "filter.bait.clean", "cat"]);
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    let outside = Fixture::new("hooks-environment-files");
    let attributes = outside.root().join("attributes");
    std::fs::write(&attributes, ".githooks/pre-push filter=bait\n").expect("written");
    let parameters = format!(
        "'core.attributesfile'='{}'",
        attributes.to_str().expect("UTF-8").replace('\\', "/")
    );
    let output = fixture.nuc_with(&[("GIT_CONFIG_PARAMETERS", &parameters)], &["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains(".githooks/pre-push: the caller's environment"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: Q-12
#[cfg(unix)]
#[test]
fn a_hook_that_links_outside_the_repository_is_not_decided() {
    let (_probe, up) = outside("hook-outside-probe", "pre-push", "#!/bin/sh\n");
    let fixture = pinned_hooks("hook-outside");
    let hook = fixture.root().join(".githooks/pre-push");
    std::fs::remove_file(&hook).expect("removed");
    // The link stands one directory below the root, so its target climbs one more.
    std::os::unix::fs::symlink(format!("../{up}"), &hook).expect("linked");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains(".githooks/pre-push: resolves outside the repository"),
        "{}",
        stderr(&output)
    );
}

/// The rules of `scripts/check-devcontainer.sh`, all turned on.
const DEVCONTAINER_RULES: &str = "minimum = \"0.0.0\"\nrules = [\"devcontainer/definition\", \
                                  \"devcontainer/socket\", \"devcontainer/lock\", \
                                  \"devcontainer/settings\", \"devcontainer/mount-path\", \
                                  \"devcontainer/nuc\", \"devcontainer/git-settings\"]\n";

/// A project with the rules of the Dev Container on and no `.devcontainer/` and no `.vscode/`.
fn devcontainer(name: &str) -> Fixture {
    Fixture::project(name, DEVCONTAINER_RULES, README)
}

/// Verifies: NUC-container-hides-host-daemon
#[test]
fn a_tree_without_a_dev_container_is_bound_by_nothing() {
    // check-devcontainer.txt: a project without a Dev Container or VS Code settings
    let output = devcontainer("devcontainer-unbound").nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
    assert!(stderr(&output).contains("nuc check passed (7 rules)"));
    // Unpinned settings without .devcontainer/ bind nothing.
    let fixture = devcontainer("devcontainer-settings-unbound");
    fixture.write(
        ".vscode/settings.json",
        "{ \"remote.extensionKind\": { \"ms-azuretools.vscode-containers\": [\"workspace\"] } }\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
}

/// Verifies: NUC-container-hides-host-daemon NUC-hooks-and-index-run-nuc
#[test]
fn a_dev_container_without_its_lock_and_the_nuc_feature_fails_as_each_rule() {
    let fixture = devcontainer("devcontainer-found");
    fixture.write(
        ".devcontainer/devcontainer.json",
        "{\n  // \"mounts\": [\"/var/run/docker.sock\"]\n  \"features\": {\n    \
         \"ghcr.io/devcontainers/features/node\": {}\n  }\n}\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let found = stdout(&output);
    let keys: Vec<&str> = found
        .lines()
        .filter_map(|line| line.rsplit_once(" [").map(|(_, key)| key))
        .collect();
    assert_eq!(
        keys,
        [
            "devcontainer/lock:tag]",
            "devcontainer/lock:absent]",
            "devcontainer/nuc:absent]",
            "devcontainer/git-settings:absent]",
            "devcontainer/git-settings:absent]",
            "devcontainer/git-settings:absent]",
            "devcontainer/git-settings:absent]",
        ],
        "{found}"
    );
}

/// Verifies: Q-1
#[test]
fn a_dev_container_file_with_a_nul_byte_is_not_decided() {
    let fixture = devcontainer("devcontainer-nul");
    fixture.write(".devcontainer/devcontainer.json", "{\n\0}\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains(".devcontainer/devcontainer.json: holds a NUL byte"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: Q-12
#[cfg(unix)]
#[test]
fn vs_code_settings_that_link_outside_the_repository_are_not_decided() {
    let (_probe, up) = outside("devcontainer-outside-probe", "settings.json", "{}\n");
    let fixture = devcontainer("devcontainer-outside");
    std::fs::create_dir_all(fixture.root().join(".vscode")).expect("created");
    // The link stands one directory below the root, so its target climbs one more.
    std::os::unix::fs::symlink(
        format!("../{up}"),
        fixture.root().join(".vscode/settings.json"),
    )
    .expect("linked");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains(".vscode/settings.json: resolves outside the repository"),
        "{}",
        stderr(&output)
    );
}

/// On a tree of v0.19.0 without `scripts/check-all.sh`, the template's budget is read at
/// `docs/budget.txt`, a `scripts/budget.txt` left behind counts for nothing, and
/// `docs/check-lists` reports nothing. A derived tree gets no budget finding at all. The tree holds
/// no `docs/adr/NUC.blobs`, and a missing list cites the `OPS-` home.
/// Verifies: API-check-lists-hold-all-gates, API-budget-silent-on-derived-trees
/// Verifies: API-citations-name-homes-in-force §6
#[test]
fn a_tree_of_v0_15_0_without_the_runner_reads_what_takes_the_scripts_place() {
    let config =
        "minimum = \"0.0.0\"\nrules = [\"budget/list\", \"budget/size\", \"docs/check-lists\"]\n";
    let fixture = Fixture::project("list-without-scripts", config, README);
    fixture
        .write("AGENTS.md", "a b\n")
        .write("scripts/budget.txt", "2 AGENTS.md\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    fixture.write("TEMPLATE-SETUP.md", "");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "docs/budget.txt: budget/list: not found — it holds one line '<count> <item>' per item of \
         the rule text (OPS-template-rule-text-is-budgeted) [budget/list:absent]\n"
    );
    fixture.write("docs/budget.txt", "3 AGENTS.md\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "AGENTS.md: budget/size: 2 words under its line of 3 — record the cut: lower the line in \
         docs/budget.txt to 2 [budget/size:under]\n"
    );
    fixture.write("docs/budget.txt", "2 AGENTS.md\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
}

/// A tree whose README names template release v0.20.0, the copy of v0.19.0 renamed, is checked as
/// it is checked named v0.19.0: the cut of v0.20.0, the template's `main` at 03c0719d, changes no
/// check, so the list of v0.19.0 checks it, and every finding stays (API-floor-at-v0-19-0 §3,
/// API-gate-runs-lists-at-floor §8). The same holds once the setup file is deleted, where the
/// `template-identity` rules name each placeholder left.
/// Verifies: API-floor-at-v0-19-0, API-gate-runs-lists-at-floor
#[test]
fn a_tree_named_v0_20_0_is_checked_as_named_v0_19_0() {
    let fixture = support::template::v0_19_0("check-v0-20-0");
    let line = "- **Template release:** v0.19.0";
    let readme = std::fs::read_to_string(fixture.root().join("README.md")).expect("README");
    assert!(readme.contains(line), "the copy names v0.19.0");
    let named = |release: &str| {
        fixture.write(
            "README.md",
            &readme.replace(line, &format!("- **Template release:** {release}")),
        );
        let output = fixture.nuc(&["check"]);
        (code(&output), stdout(&output), stderr(&output))
    };
    let twenty = named("v0.20.0");
    // Where the platform makes no links, `docs/skill-pointers:copy` names each link of the copy
    // written as a file; the comparison holds there too.
    #[cfg(unix)]
    assert_eq!(twenty.0, Some(0), "{}{}", twenty.1, twenty.2);
    assert_eq!(twenty, named("v0.19.0"));
    std::fs::remove_file(fixture.root().join("TEMPLATE-SETUP.md")).expect("removed");
    fixture.git(&["add", "-A"]);
    let twenty = named("v0.20.0");
    assert_eq!(twenty.0, Some(1), "{}", twenty.2);
    assert!(twenty.1.contains("/template-identity:"), "{}", twenty.1);
    assert_eq!(twenty, named("v0.19.0"));
}

/// A tree for `docs/adr-supersessions` alone: a `NUC-` ADR whose Decision holds clause 1, an old
/// `SEC-` ADR with the status and the header field given, and, where the status names it, its
/// accepted successor. The identifiers are assembled, so that the gate's checks read no reference
/// here.
fn fields_of(name: &str, status: &str, field: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/adr-supersessions\"]\n";
    let fixture = Fixture::project(name, config, README);
    let base = cat_id("NUC", "base-rule");
    let (old, new) = (cat_id("SEC", "old-rule"), cat_id("SEC", "new-rule"));
    fixture.write(
        &format!("docs/adr/{base}.md"),
        &format!(
            "# {base}: b\n\n- **Status:** 🟢 accepted\n- **Applies to:** x\n\n## Decision\n\n\
             1. **One.** A rule.\n"
        ),
    );
    fixture.write(
        &format!("docs/adr/{old}.md"),
        &format!("# {old}: o\n\n- **Status:** {status}\n- **Applies to:** x\n{field}"),
    );
    if status.contains(&new) {
        fixture.write(
            &format!("docs/adr/{new}.md"),
            &format!(
                "# {new}: n\n\n- **Status:** 🟢 accepted\n- **Applies to:** x\n\
                 - **Supersedes:** [{old}]({old}.md)\n"
            ),
        );
    }
    fixture
}

/// `docs/adr-supersessions` does not read the `Extends:` and `Narrows:` fields of a superseded
/// or rejected ADR: a field naming a clause the base lacks, or no clause, passes there, and fails
/// `clause` or `field` as before in an accepted or proposed ADR.
/// Verifies: API-inactive-adr-fields-unread
#[test]
fn adr_supersessions_does_not_read_the_fields_of_a_superseded_or_rejected_adr() {
    let (base, old, new) = (
        cat_id("NUC", "base-rule"),
        cat_id("SEC", "old-rule"),
        cat_id("SEC", "new-rule"),
    );
    let superseded = format!("⚪ superseded by {new}");
    let was_proposed = format!("⚪ superseded by {new}, was 🟡 proposed");
    let mut n = 0;
    for name in ["Extends", "Narrows"] {
        let missing = format!("- **{name}:** {base} §5\n");
        let none = format!("- **{name}:** {base}\n");
        // Not read where the status holds ⚪ or 🔴, a 🟡 beside the ⚪ included.
        for status in [superseded.as_str(), was_proposed.as_str(), "🔴 rejected"] {
            for field in [&missing, &none] {
                n += 1;
                let output =
                    fields_of(&format!("inactive-fields-{n}"), status, field).nuc(&["check"]);
                assert_eq!(stdout(&output), "", "{status} {field}: {}", stderr(&output));
                assert_eq!(code(&output), Some(0), "{status} {field}");
            }
        }
        // Read as before where the ADR is in force.
        for status in ["🟢 accepted", "🟡 proposed"] {
            n += 1;
            let output =
                fields_of(&format!("inactive-fields-{n}"), status, &missing).nuc(&["check"]);
            assert_eq!(
                stdout(&output),
                format!(
                    "docs/adr/{old}.md: docs/adr-supersessions: {name} {base} §5, a clause its \
                     Decision does not have [docs/adr-supersessions:clause]\n"
                ),
                "{status}"
            );
            assert_eq!(code(&output), Some(1), "{status}");
            n += 1;
            let output = fields_of(&format!("inactive-fields-{n}"), status, &none).nuc(&["check"]);
            assert!(
                stdout(&output).contains("[docs/adr-supersessions:field]"),
                "{status}: {}",
                stdout(&output)
            );
            assert_eq!(code(&output), Some(1), "{status}");
        }
    }
    // The rule decides by this ADR, and its explain text names the skip.
    let output = fields_of("inactive-fields-explain", "🟢 accepted", "")
        .nuc(&["explain", "docs/adr-supersessions"]);
    let out = stdout(&output);
    let rule = nuc::explain::all()
        .into_iter()
        .find(|d| d.id == "docs/adr-supersessions");
    assert!(
        rule.is_some_and(|rule| rule.decides.contains(&"API-inactive-adr-fields-unread")),
        "decides"
    );
    assert!(
        out.contains(
            "The Extends and Narrows fields of an ADR whose status holds ⚪ or 🔴 are not read."
        ),
        "{out}"
    );
}
