//! `nuc upgrade` on what a take-up leaves to the hand: the command that merges a file both sides
//! changed, a pin of the nuc Action below the minimum, and a line that names a path the release
//! deletes (API-upgrade-names-what-it-leaves).
//! Verifies: API-upgrade-names-what-it-leaves, G-4

use super::support::upgrade::{UPGRADE_TOML, fetch_release, template};
use super::support::{Fixture, stderr, stdout};
use super::{code, read};

/// The README of a template release at `tag`.
fn template_readme(tag: &str) -> String {
    format!("# NUC\n\n- **Template release:** {tag} — this release.\n")
}

/// A project derived from v0.16.0 of `template` with `nuc.toml` and the files given, on a branch
/// of its own with v0.16.0 and v0.17.0 fetched.
fn derive(name: &str, template: &Fixture, toml: &str, files: &[(&str, &str)]) -> Fixture {
    let project = Fixture::project(name, toml, "# Project\n\n- **Template release:** v0.16.0\n");
    for (path, contents) in files {
        project.write(path, contents);
    }
    project.commit("Take up v0.16.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, template, "v0.16.0");
    fetch_release(&project, template, "v0.17.0");
    project
}

/// A file both sides changed names the `git merge-file` command that merges it three ways, the
/// old release's as its base, and the git it needs. Run in the project, the command merges the
/// file. `README.md`, whose release line the plan moves in the project's bytes, names no such
/// command. A tree without `.github/` gives no pin.
#[test]
fn upgrade_names_the_command_that_merges_a_file_both_changed() {
    let (old, new) = (template_readme("v0.16.0"), template_readme("v0.17.0"));
    let template = template(&[
        (
            "v0.16.0",
            &[
                ("README.md", Some(&old)),
                ("docs/guide.md", Some("a\nb\nc\n")),
            ],
        ),
        (
            "v0.17.0",
            &[
                ("README.md", Some(&new)),
                ("docs/guide.md", Some("A\nb\nc\n")),
            ],
        ),
    ]);
    let project = derive(
        "upgrade-merge",
        &template,
        UPGRADE_TOML,
        &[("docs/guide.md", "a\nb\nC\n")],
    );
    let output = project.nuc(&["upgrade", "v0.17.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let both = |path: &str| {
        out.lines()
            .find(|line| line.starts_with(&format!("{path}: upgrade/file: ")))
            .unwrap_or_else(|| panic!("no judgment on {path}: {out}"))
    };
    let guide = both("docs/guide.md");
    let args = [
        "merge-file",
        "-p",
        "--object-id",
        "HEAD:docs/guide.md",
        "refs/template/v0.16.0:docs/guide.md",
        "refs/template/v0.17.0:docs/guide.md",
    ];
    let command = format!("git {} > docs/guide.md", args.join(" "));
    assert!(
        guide.contains(&command)
            && guide.contains("git 2.43.0")
            && guide
                .contains("git diff refs/template/v0.16.0 refs/template/v0.17.0 -- docs/guide.md")
            && guide.ends_with(" [upgrade/file:both]"),
        "{guide}"
    );
    let readme = both("README.md");
    assert!(
        readme.ends_with(" [upgrade/file:both]") && !readme.contains("merge-file"),
        "{readme}"
    );
    assert!(!out.contains("upgrade/pin"), "{out}");
    assert_eq!(read(&project, "docs/guide.md"), "a\nb\nC\n");
    let merged = project.git(&args);
    assert_eq!(merged.status.code(), Some(0), "{}", stderr(&merged));
    assert_eq!(stdout(&merged), "A\nb\nC\n");
}

/// A pin of the nuc Action in a workflow, whose version comment is below the `minimum` of the
/// `nuc.toml` the take-up leaves, is a judgment `upgrade/pin:old` at its line, quoted or not, in a
/// `.yml` or a `.yaml` file. A pin at the minimum, one by a tag without a version comment, one
/// with more after its comment, another Action, and a pin in a file that is no workflow give
/// none.
#[test]
fn upgrade_lists_a_workflow_pin_of_the_nuc_action_below_the_new_minimum() {
    let sha = "0123456789abcdef0123456789abcdef01234567";
    // The README stays, so that the project's gives no judgment.
    let old = template_readme("v0.16.0");
    let (old_toml, new_toml) = (
        "minimum = \"0.16.0\"\nrules = [\n]\n",
        "minimum = \"0.16.13\"\nrules = [\n]\n",
    );
    let template = template(&[
        (
            "v0.16.0",
            &[("README.md", Some(&old)), ("nuc.toml", Some(old_toml))],
        ),
        (
            "v0.17.0",
            &[("README.md", Some(&old)), ("nuc.toml", Some(new_toml))],
        ),
    ]);
    let ci = format!(
        "on: push\njobs:\n  gate:\n    steps:\n      - uses: hivevm/nuc-tools@{sha} # v0.16.10\n      \
         - uses: \"hivevm/nuc-tools/setup@{sha}\" # v0.16.13\n      - uses: hivevm/nuc-tools@v0\n      \
         - uses: hivevm/nuc-tools@{sha} # v0.16.10 pinned\n      - uses: actions/checkout@{sha} # \
         v0.1.0\n"
    );
    let release = format!("steps:\n  - uses: 'hivevm/nuc-tools@{sha}' # v0.15.0  \n");
    let elsewhere = format!("- uses: hivevm/nuc-tools@{sha} # v0.16.10\n");
    let project = derive(
        "upgrade-pin",
        &template,
        old_toml,
        &[
            (".github/workflows/ci.yml", &ci),
            (".github/workflows/release.yaml", &release),
            (".github/workflows/nested/ci.yml", &elsewhere),
            (".github/actions/nuc/action.yml", &elsewhere),
            ("docs/ci.yml", &elsewhere),
        ],
    );
    let output = project.nuc(&["upgrade", "v0.17.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    let [ci, release] = lines.as_slice() else {
        panic!("two pins: {out}")
    };
    for (line, at, version) in [
        (ci, ".github/workflows/ci.yml:5", "v0.16.10"),
        (release, ".github/workflows/release.yaml:2", "v0.15.0"),
    ] {
        assert!(
            line.starts_with(&format!("{at}: upgrade/pin: "))
                && line.contains(version)
                && line.contains("0.16.13")
                && line.ends_with(" [upgrade/pin:old]"),
            "{line}"
        );
    }
    assert_eq!(read(&project, "nuc.toml"), new_toml);
}

/// Each line of a file that neither release holds, which names a path the release deletes or
/// moves, from the root and whole, is a judgment `upgrade/path:named` at its line, naming each
/// such path in the order of the line. A line of an accepted project ADR is listed with a message
/// of its own. A file of the release, a superseded ADR, a file with a NUL byte, a path with more
/// after it, a relative path, and a bare file name give none.
#[test]
fn upgrade_lists_each_line_that_names_a_path_the_release_deletes() {
    let sensor = ".github/scripts/sensor-repo-settings.sh";
    let contributing = format!("Run {sensor} to read the settings.\n");
    let old_readme = template_readme("v0.16.0");
    let template = template(&[
        (
            "v0.16.0",
            &[
                ("README.md", Some(&old_readme)),
                (sensor, Some("# the sensor\n")),
                ("docs/old.md", Some("# Moved\n")),
                ("CONTRIBUTING.md", Some(&contributing)),
            ],
        ),
        (
            "v0.17.0",
            &[
                (sensor, None),
                ("docs/old.md", None),
                ("docs/new.md", Some("# Moved\n")),
            ],
        ),
    ]);
    let adr = |status: &str, line: &str| {
        format!("# ADR\n\n- **Status:** {status}\n\n## Enforcement\n\n{line}\n")
    };
    let (accepted, superseded) = (
        format!(
            "docs/adr/{}.md",
            super::support::cat_id("OPS", "keeps-the-sensor")
        ),
        format!(
            "docs/adr/{}.md",
            super::support::cat_id("OPS", "kept-the-sensor")
        ),
    );
    let notes = format!(
        "{sensor}.bak and {sensor}x and x{sensor} and a/{sensor}\nSee {sensor}.\nMoved: `docs/old.md`\n\
         Relative: scripts/sensor-repo-settings.sh, sensor-repo-settings.sh, and docs/\n"
    );
    let project = derive(
        "upgrade-named",
        &template,
        UPGRADE_TOML,
        &[
            (sensor, "# the sensor\n"),
            ("docs/old.md", "# Moved\n"),
            ("CONTRIBUTING.md", &contributing),
            (
                "scripts/own-check.sh",
                &format!(
                    "#!/usr/bin/env bash\n# A port of ./{sensor}; see docs/old.md and {sensor}.\n"
                ),
            ),
            (
                &accepted,
                &adr("🟢 accepted", &format!("`{sensor}` runs it.")),
            ),
            (
                &superseded,
                &adr("⚪ superseded", &format!("`{sensor}` runs it.")),
            ),
            ("docs/notes.md", &notes),
            ("docs/binary.txt", &format!("\0{sensor}\n")),
        ],
    );
    let output = project.nuc(&["upgrade", "v0.17.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    let [adr_line, notes_sensor, notes_moved, script] = lines.as_slice() else {
        panic!("four lines: {out}")
    };
    assert_eq!(
        *adr_line,
        format!(
            "{accepted}:7: upgrade/path: names {sensor}, which v0.17.0 deletes, in an accepted \
             ADR, which changes only by a successor; the line may stay as history \
             [upgrade/path:named]"
        )
    );
    assert_eq!(
        *notes_sensor,
        format!(
            "docs/notes.md:2: upgrade/path: names {sensor}, which v0.17.0 deletes; rewrite the \
             mention by hand [upgrade/path:named]"
        )
    );
    assert!(
        notes_moved.starts_with("docs/notes.md:3: upgrade/path: names docs/old.md, "),
        "{out}"
    );
    assert!(
        script.starts_with(&format!(
            "scripts/own-check.sh:2: upgrade/path: names {sensor}, docs/old.md, which "
        )),
        "{out}"
    );
    assert!(!project.root().join(sensor).exists());
}

/// A release that deletes no path gives no judgment `upgrade/path`, whatever a line names.
#[test]
fn upgrade_lists_no_named_path_where_the_release_deletes_none() {
    let readme = template_readme("v0.16.0");
    let template = template(&[
        (
            "v0.16.0",
            &[("README.md", Some(&readme)), ("docs/a.md", Some("a\n"))],
        ),
        ("v0.17.0", &[("docs/a.md", Some("b\n"))]),
    ]);
    let project = derive(
        "upgrade-named-none",
        &template,
        UPGRADE_TOML,
        &[("docs/a.md", "a\n"), ("docs/own.md", "See docs/a.md.\n")],
    );
    let output = project.nuc(&["upgrade", "v0.17.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(read(&project, "docs/a.md"), "b\n");
}
