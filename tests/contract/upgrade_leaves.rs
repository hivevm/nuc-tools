//! `nuc upgrade` on what a take-up leaves to the hand: the command that merges a file both sides
//! changed (API-upgrade-names-what-it-leaves).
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
