//! The fixtures of `nuc upgrade`: a template repository with an annotated tag per release, and a
//! project derived from its first release with the tags fetched into `refs/template/`, as the
//! normalize skill fetches them (API-upgrade-leaves-clean-merges).

use super::{Fixture, stderr};

/// The files of a template release: each path with its bytes, or none where the release removes
/// it.
pub type Release<'a> = (&'a str, &'a [(&'a str, Option<&'a str>)]);

/// A template repository with an annotated tag per release, each release's files committed on
/// top of the last's, as the template cuts its releases.
pub fn template(releases: &[Release]) -> Fixture {
    let template = Fixture::new("upgrade-template");
    for (tag, files) in releases {
        for (path, contents) in *files {
            match contents {
                Some(contents) => {
                    template.write(path, contents);
                }
                None => {
                    template.git(&["rm", "-q", path]);
                }
            }
        }
        template.commit(tag);
        template.git(&["tag", "-a", "-m", &format!("NUC {tag}"), tag]);
    }
    template
}

/// The tag of the template fetched into the project as the normalize skill fetches it, into
/// `refs/template/<tag>`.
pub fn fetch_release(project: &Fixture, template: &Fixture, tag: &str) {
    let refspec = format!("refs/tags/{tag}:refs/template/{tag}");
    let source = template.root().to_str().expect("a UTF-8 path");
    let output = project.git(&["fetch", "-q", "--no-tags", source, &refspec]);
    assert!(output.status.success(), "{}", stderr(&output));
}

pub const UPGRADE_TOML: &str = "minimum = \"0.0.0\"\nrules = []\n";

/// v0.19.0 and v0.20.0 of a template: v0.20.0 changes AGENTS.md and an ADR of the base, removes
/// one and adds one, and changes a script the project left as v0.19.0 had it. Its README stays, so
/// that a project with a README of its own gets no judgment.
pub fn two_releases() -> Fixture {
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    template(&[
        (
            "v0.19.0",
            &[
                ("README.md", Some(readme)),
                ("AGENTS.md", Some("# Agents v0.19.0\n")),
                ("docs/adr/NUC.blobs", Some("blobs v0.19.0\n")),
                ("docs/adr/NUC-kept.md", Some("# NUC-kept\n")),
                ("docs/adr/NUC-changed.md", Some("# NUC-changed v0.19.0\n")),
                ("docs/adr/NUC-gone.md", Some("# NUC-gone\n")),
                ("scripts/check-docs.sh", Some("echo v0.19.0\n")),
            ],
        ),
        (
            "v0.20.0",
            &[
                ("AGENTS.md", Some("# Agents v0.20.0\n")),
                ("docs/adr/NUC.blobs", Some("blobs v0.20.0\n")),
                ("docs/adr/NUC-changed.md", Some("# NUC-changed v0.20.0\n")),
                ("docs/adr/NUC-gone.md", None),
                ("docs/adr/NUC-new.md", Some("# NUC-new\n")),
                ("scripts/check-docs.sh", Some("echo v0.20.0\n")),
            ],
        ),
    ])
}

/// A project derived from v0.19.0 of the template, its own README and ADR beside the base, on a
/// branch of its own with both tags fetched.
pub fn derived(template: &Fixture) -> Fixture {
    let readme = "# Project\n\nIt took up v0.19.0 once.\n\n- **Template release:** v0.19.0 — the \
                  release of NUC this project carries.\n";
    let project = Fixture::project("upgrade", UPGRADE_TOML, readme);
    project
        .write("AGENTS.md", "# Agents v0.19.0\n")
        .write("docs/adr/NUC.blobs", "blobs v0.19.0\n")
        .write("docs/adr/NUC-kept.md", "# NUC-kept\n")
        .write("docs/adr/NUC-changed.md", "# NUC-changed v0.19.0\n")
        .write("docs/adr/NUC-gone.md", "# NUC-gone\n")
        .write("docs/adr/API-own.md", "# API-own\n")
        .write("scripts/check-docs.sh", "echo v0.19.0\n")
        .commit("Take up v0.19.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, template, "v0.19.0");
    fetch_release(&project, template, "v0.20.0");
    project
}

/// v0.19.0 and v0.20.0 of a template whose files outside the base meet each case of the rule for
/// every other path in the project `three_way_project` derives: one the template leaves, one the
/// project left, one both changed, one the project deleted, one the template adds, one the project
/// has of its own, one the template removes, one it removes that the project changed, a file that
/// becomes a directory, a directory that becomes a file, and the README, which both change.
pub fn three_way_releases() -> Fixture {
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    template(&[
        (
            "v0.19.0",
            &[
                ("README.md", Some(readme)),
                ("AGENTS.md", Some("# Agents\n")),
                ("scripts/same.sh", Some("same\n")),
                ("scripts/taken.sh", Some("taken v0.19.0\n")),
                ("scripts/both.sh", Some("both v0.19.0\n")),
                ("scripts/lost.sh", Some("lost v0.19.0\n")),
                ("scripts/gone.sh", Some("gone\n")),
                ("scripts/kept.sh", Some("kept v0.19.0\n")),
                ("swap-a", Some("a file\n")),
                ("swap-b/inner.md", Some("inner\n")),
            ],
        ),
        (
            "v0.20.0",
            &[
                ("scripts/taken.sh", Some("taken v0.20.0\n")),
                ("scripts/both.sh", Some("both v0.20.0\n")),
                ("scripts/lost.sh", Some("lost v0.20.0\n")),
                ("scripts/new.sh", Some("new\n")),
                ("scripts/own.sh", Some("own of the template\n")),
                ("scripts/gone.sh", None),
                ("scripts/kept.sh", None),
                ("swap-a", None),
                ("swap-a/inner.md", Some("now inner\n")),
                ("swap-b/inner.md", None),
                ("swap-b", Some("now a file\n")),
                (
                    "README.md",
                    Some("# NUC\n\n- **Template release:** v0.20.0 — this release.\n"),
                ),
            ],
        ),
    ])
}

/// The project derived from v0.19.0 of `three_way_releases`, with the changes of its own each case
/// needs, on a branch of its own with both tags fetched.
pub fn three_way_project(template: &Fixture) -> Fixture {
    let readme = "# Project\n\n- **Template release:** v0.19.0\n";
    let project = Fixture::project("upgrade-three-way", UPGRADE_TOML, readme);
    project
        .write("AGENTS.md", "# Agents\n")
        .write("scripts/same.sh", "same, edited\n")
        .write("scripts/taken.sh", "taken v0.19.0\n")
        .write("scripts/both.sh", "both, edited\n")
        .write("scripts/own.sh", "own of the project\n")
        .write("scripts/gone.sh", "gone\n")
        .write("scripts/kept.sh", "kept, edited\n")
        .write("swap-a", "a file\n")
        .write("swap-b/inner.md", "inner\n")
        .commit("Take up v0.19.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, template, "v0.19.0");
    fetch_release(&project, template, "v0.20.0");
    project
}

/// A project derived from v0.19.0 of a template whose v0.20.0 deletes six libraries, four of
/// them sourced by own scripts in each of the three forms, one sourced only by a library an own
/// script keeps, and one sourced only in forms that source nothing: a word of another form, a
/// file without `.sh`, and a script the new release has. A library the release keeps is sourced
/// too.
pub fn sourced_project() -> Fixture {
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let sources_gone = "#!/usr/bin/env bash\nsource .agents/lib/gone.sh\n";
    // The release deletes `selftest.sh` too, and only it sources `table.sh`: the deleted library
    // an own script keeps is read in turn.
    let selftest = "#!/usr/bin/env bash\nsource \"$(dirname \"${BASH_SOURCE[0]}\")/table.sh\"\n";
    let template = template(&[
        (
            "v0.19.0",
            &[
                ("README.md", Some(readme)),
                ("AGENTS.md", Some("# Agents\n")),
                (".agents/lib/bash.sh", Some("bash\n")),
                (".agents/lib/root.sh", Some("root\n")),
                (".agents/lib/selftest.sh", Some(selftest)),
                (".agents/lib/table.sh", Some("table\n")),
                (".agents/lib/gone.sh", Some("gone\n")),
                (".agents/lib/kept.sh", Some("kept\n")),
                ("scripts/lib/check.sh", Some("check\n")),
                ("scripts/template.sh", Some(sources_gone)),
            ],
        ),
        (
            "v0.20.0",
            &[
                (".agents/lib/bash.sh", None),
                (".agents/lib/root.sh", None),
                (".agents/lib/selftest.sh", None),
                (".agents/lib/table.sh", None),
                (".agents/lib/gone.sh", None),
                ("scripts/lib/check.sh", None),
            ],
        ),
    ]);
    let project = Fixture::project(
        "upgrade-sourced",
        UPGRADE_TOML,
        "# Project\n\n- **Template release:** v0.19.0\n",
    );
    project
        .write("AGENTS.md", "# Agents\n")
        .write(".agents/lib/bash.sh", "bash\n")
        .write(".agents/lib/root.sh", "root\n")
        .write(".agents/lib/selftest.sh", selftest)
        .write(".agents/lib/table.sh", "table\n")
        .write(".agents/lib/gone.sh", "gone\n")
        .write(".agents/lib/kept.sh", "kept\n")
        .write("scripts/lib/check.sh", "check\n")
        .write("scripts/template.sh", sources_gone)
        .write(
            "tests/test-own.sh",
            "#!/usr/bin/env bash\nsource \"$(dirname \"${BASH_SOURCE[0]}\")/../.agents/lib/selftest.sh\"\n",
        )
        .write(
            "scripts/own-root.sh",
            "#!/usr/bin/env bash\nsource \"$ROOT/.agents/lib/root.sh\"\n. \"${ROOT}/scripts/lib/check.sh\"\n",
        )
        .write(
            "scripts/own-plain.sh",
            "#!/usr/bin/env bash\nsource .agents/lib/bash.sh\nsource .agents/lib/kept.sh\n",
        )
        .write("scripts/odd.sh", "#!/usr/bin/env bash\nsource \"$LIB/gone.sh\"\n")
        .write("notes.txt", "source .agents/lib/gone.sh\n")
        .commit("Take up v0.19.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.19.0");
    fetch_release(&project, &template, "v0.20.0");
    project
}

/// The top-level file the made-up release that follows v0.19.0 adds, with its text; a row of the
/// Project Layout of `CONTRIBUTING.md` in [`FOLLOWING`] names it.
pub const FOLLOWING_ADDS: (&str, &str) = ("CHANGELOG.md", "# Changelog\n");

/// The edits of the made-up release that follows v0.19.0, each a path and the text it replaces
/// with its new text: the README's release line; a sentence of `AGENTS.md`, of a `NUC-` ADR, of a
/// skill, and of the setup file; a line of an issue template; and in `CONTRIBUTING.md`, away from
/// what the setup edits, a sentence and the row of the file the release adds.
pub const FOLLOWING: &[(&str, &str, &str)] = &[
    (
        "README.md",
        "- **Template release:** v0.19.0 —",
        "- **Template release:** v0.20.0 —",
    ),
    (
        "AGENTS.md",
        "Five principles win over speed and cleverness:",
        "Five principles win over speed and over cleverness:",
    ),
    (
        "docs/adr/NUC-base-is-fixed.md",
        "Several forces bound the answer.",
        "Several forces bound the answer here.",
    ),
    (
        ".agents/skills/work-tickets/SKILL.md",
        "The rules stand in three places:",
        "The rules of this skill stand in three places:",
    ),
    (
        "TEMPLATE-SETUP.md",
        "This repository is a scaffold.",
        "This repository is a scaffold of a project.",
    ),
    (
        "CONTRIBUTING.md",
        "Thanks for your interest in contributing.",
        "Thank you for your interest in contributing.",
    ),
    (
        "CONTRIBUTING.md",
        "# what git leaves out, .scratch/ for session artifacts among it\n",
        concat!(
            "# what git leaves out, .scratch/ for session artifacts among it\n",
            "CHANGELOG.md          # what each release changed\n",
        ),
    ),
    (
        ".github/ISSUE_TEMPLATE/bug_report.md",
        "<!-- What you expected to happen. -->",
        "<!-- What you expected to happen instead. -->",
    ),
];

/// A template repository whose tag v0.19.0 holds the copy of v0.19.0 and whose tag v0.20.0 a
/// made-up release that follows it, named as the next minor, not the real v0.20.0: the file it
/// adds, the edits of [`FOLLOWING`], and the blob list of the base written anew by `nuc blobs`, as
/// the template cuts a release that changes its base.
pub fn following_v0_19_0() -> Fixture {
    let template = super::template::v0_19_0("upgrade-following");
    template.git(&["tag", "-a", "-m", "NUC v0.19.0", "v0.19.0"]);
    template.write(FOLLOWING_ADDS.0, FOLLOWING_ADDS.1);
    for (path, old, new) in FOLLOWING {
        let text = std::fs::read_to_string(template.root().join(path)).expect("the file is read");
        assert!(text.contains(old), "v0.19.0 holds '{old}' in {path}");
        template.write(path, &text.replacen(old, new, 1));
    }
    let output = template.nuc(&["blobs", "docs/adr/NUC.blobs"]);
    assert!(output.status.success(), "{}", stderr(&output));
    template.commit("v0.20.0");
    template.git(&["tag", "-a", "-m", "NUC v0.20.0", "v0.20.0"]);
    template
}
