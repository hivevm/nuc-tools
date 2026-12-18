//! The fixtures of `nuc gate` with the template's own scripts: a tree every `docs/` rule passes,
//! whose runner lists the documentation check and its self-test, and the copies of the template's
//! scripts and libraries whose blobs `nuc` carries, so that `nuc gate` runs them in-process.

use super::{Fixture, stdout};

/// The rules of `nuc check` the table of `nuc gate` maps a script to, on every release.
pub fn table_rules(script: &str) -> Vec<&'static str> {
    match nuc::gate::PORTED
        .iter()
        .find(|(ported, _)| *ported == script)
    {
        Some((_, nuc::gate::Port::Rules(table))) => table.iter().map(|(id, _)| *id).collect(),
        _ => panic!("{script} maps to no rules"),
    }
}

/// The rules of `nuc check` the documentation check maps to.
pub fn docs_rules() -> Vec<&'static str> {
    table_rules("scripts/check-docs.sh")
}

/// A tree of the newest release of the blob list every `docs/` rule passes, whose runner lists the
/// documentation check, the template's script of that release, and its self-test, a stub that would
/// write the canary `canary-<script>` at the root if it ran, and whose `nuc.toml` turns on the
/// `docs/` rules but `off`, committed.
pub fn gate_fixture(name: &str, off: &str) -> Fixture {
    let fixture = Fixture::new(name);
    let rules: Vec<String> = docs_rules()
        .into_iter()
        .filter(|id| *id != off)
        .map(|id| format!("\"{id}\""))
        .collect();

    let table = "| ADR | Title | Applies to | Status |\n|-----|-------|------------|--------|\n";
    let mut rows = String::new();
    for role in ["harness", "toolchain"] {
        let id = format!("OPS-fixture-{role}");
        fixture.write(
            &format!("docs/adr/{id}.md"),
            &format!(
                "# {id}: decision\n\n- **Status:** 🟢 accepted\n- **Role:** {role}\n- **Applies to:** everything\n"
            ),
        );
        rows.push_str(&format!(
            "| [{id}]({id}.md) | Decision | everything | 🟢 accepted |\n"
        ));
    }
    fixture
        .write(
            "nuc.toml",
            &format!("minimum = \"0.0.0\"\nrules = [{}]\n", rules.join(", ")),
        )
        .write(
            "AGENTS.md",
            "# Agent Guide\n\n## 1. Principles\n\nBe simple.\n\n## 2. Rules\n\nFollow them.\n",
        )
        .write(
            "README.md",
            // The newest release of the blob list, not `unreleased`, which the rules read as a
            // release ahead of it until ticket 21, so that every script runs as bash.
            &format!(
                "# Fixture\n\n## Template\n\n- **Template release:** v{}\n",
                nuc::gate::newest()
            ),
        )
        .write(
            "CONTRIBUTING.md",
            "# Contributing\n\n## Project Layout\n\n```\n\
             README.md             # for those who use it\n\
             CONTRIBUTING.md       # this file\n\
             AGENTS.md             # the rule file\n\
             nuc.toml              # the rules\n\
             docs/adr/             # decisions\n\
             scripts/              # the checks\n\
             .github/              # the workflows\n\
             ```\n\n## Repository settings\n\n<!-- required-checks begin -->\n`docs`\n\
             <!-- required-checks end -->\n",
        )
        .write(
            ".github/workflows/checks.yml",
            "jobs:\n  docs:\n    steps:\n      - run: bash scripts/test-check-docs.sh\n      \
             - run: bash scripts/check-docs.sh\n",
        )
        .write(
            "scripts/check-all.sh",
            "#!/usr/bin/env bash\nrun \"Documentation self-test\" scripts/test-check-docs.sh\n\
             run \"Documentation consistency\" scripts/check-docs.sh\n",
        )
        .write(
            "docs/adr/template.md",
            "# <CAT>-<slug>: title\n\n- **Status:** 🟡 proposed\n\n*Complete the header and delete this paragraph.*\n",
        )
        .write(
            "docs/adr/README.md",
            &format!(
                "# ADRs\n\n### Categories\n\n- **NUC** — the template.\n\n### Binding\n\n\
                 {table}{rows}### Superseded and rejected\n\n{table}"
            ),
        )
        ;
    template_script(&fixture, "scripts/check-docs.sh", nuc::gate::newest());
    stub(&fixture, "test-check-docs");
    fixture.commit("Initial commit");
    fixture
}

/// Writes the template's `script` of `release` into the fixture, byte for byte, and each library
/// under `scripts/lib/` it sources, where a copy this repository holds is the blob `nuc` carries
/// for it: the file of this repository's own `scripts/`, or a copy under `tests/gate/` named
/// `<name>.<release>`, `lib-<name>` for a library. False, with nothing written, where `nuc` carries
/// no blob of the script at that release. Each file is excluded in `.git/info/exclude`, so that no
/// rule reads it as a file of the tree: it cites the template's ADRs and sections, which the
/// fixture lacks, while `nuc gate` hashes it all the same.
pub fn template_script(fixture: &Fixture, script: &str, release: nuc::config::Version) -> bool {
    let Some(files) = nuc::gate::template_files(release, script) else {
        return false;
    };
    for (file, blob) in files {
        template_copy(fixture, &file, blob, release);
    }
    true
}

/// The name of the copies of the template's `file` under `tests/gate/`: `<name>` for
/// `scripts/<name>.sh`, `lib-<name>` for `scripts/lib/<name>.sh`.
pub fn copy_name(file: &str) -> String {
    file.strip_prefix("scripts/")
        .and_then(|s| s.strip_suffix(".sh"))
        .expect("a file under scripts/")
        .replace('/', "-")
}

/// Writes the copy of the template's `file` whose blob is `blob` into the fixture, excluded.
pub fn template_copy(fixture: &Fixture, file: &str, blob: &str, release: nuc::config::Version) {
    let name = copy_name(file);
    let root = super::sources::root();
    let mut candidates = vec![root.join(file)];
    for entry in std::fs::read_dir(root.join("tests/gate")).expect("tests/gate/ is read") {
        let path = entry.expect("an entry").path();
        let copy = path
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        if copy
            .strip_prefix(&name)
            .is_some_and(|rest| rest.starts_with('.'))
        {
            candidates.push(path);
        }
    }
    for candidate in candidates {
        let text = std::fs::read_to_string(&candidate).expect("a copy is read");
        fixture.write(file, &text);
        let hashed = fixture.git(&["hash-object", "--", file]);
        if stdout(&hashed).trim() == blob {
            let exclude = fixture.root().join(".git/info/exclude");
            let mut text = std::fs::read_to_string(&exclude).unwrap_or_default();
            text.push_str(&format!("/{file}\n"));
            std::fs::create_dir_all(exclude.parent().expect("a parent")).expect("directories");
            std::fs::write(&exclude, text).expect("the exclude is written");
            return;
        }
    }
    panic!(
        "{file}: no copy is the blob {blob} nuc carries for template release v{release}; copy it \
         from the template's tag into tests/gate/{name}.v<release>, never edit it"
    );
}

/// A stub `scripts/<name>.sh` that, run by bash or spawned directly, writes the canary
/// `canary-<name>` at the root, by its own path, whatever directory it runs in, with no program
/// but the shell; executable where the platform has the bit.
pub fn stub(fixture: &Fixture, name: &str) {
    let text = format!("#!/bin/sh\necho ran > \"${{0%/*}}/../canary-{name}\"\n");
    let path = format!("scripts/{name}.sh");
    #[cfg(unix)]
    super::write_script(&fixture.root().join(&path), &text);
    #[cfg(not(unix))]
    fixture.write(&path, &text);
}

/// The template's files of the runner of v0.13.2 that `tests/runners/` holds, each as
/// `(<copy>, <path in the tree>, <blob at its release>)`: the runner, the libraries it sources,
/// and the library of its host loop, which v0.13.1 brought and v0.13.2 kept. Copy each from the
/// template's tag and write [`ADAPTER_MARK`] for each citation of the template's ADR of the host
/// adapter, which this repository's record lacks, so that the rule `docs/adr-refs` passes; never
/// edit it otherwise. [`runner_copy`] restores it.
pub const RUNNER_FILES: [(&str, &str, &str); 4] = [
    (
        "check-all.v0-13-2",
        "scripts/check-all.sh",
        "c835ba013e74c9d7ec91c17ed271dc75f14193e1",
    ),
    (
        "lib-bash.v0-13-2",
        "scripts/lib/bash.sh",
        "c7834017339d0138b8b8620e2fd4a5f9ee1cdb23",
    ),
    (
        "lib-git.v0-13-2",
        "scripts/lib/git.sh",
        "ac5482da6b3ee8a066cca12888e84a48c400da8d",
    ),
    (
        "lib-host.v0-13-1",
        "scripts/lib/host.sh",
        "a581f1ee5e6e3163f3df99eba73d8adcd6558430",
    ),
];

/// What a copy under `tests/runners/` holds in place of the identifier of the template's ADR of
/// the host adapter.
pub const ADAPTER_MARK: &str = "@host-adapter-adr@";

/// The text of the template's file the copy `copy` under `tests/runners/` holds, each
/// [`ADAPTER_MARK`] the identifier it stands for.
pub fn runner_copy(copy: &str) -> String {
    std::fs::read_to_string(super::sources::root().join("tests/runners").join(copy))
        .expect("a copy under tests/runners/ is read")
        .replace(ADAPTER_MARK, &format!("{}-host-is-an-adapter", "NUC"))
}

/// Writes the template's library of the host loop into the fixture, byte for byte.
pub fn host_library(fixture: &Fixture) {
    fixture.write("scripts/lib/host.sh", &runner_copy("lib-host.v0-13-1"));
}

/// The canary a stub [`arg_stub`] of `script` writes: its path without `scripts/` and `.sh`, each
/// `/` a `-`, so `scripts/host/github/check-github.sh` writes `canary-host-github-check-github`.
pub fn canary_of(script: &str) -> String {
    let script = script.strip_prefix("scripts/").unwrap_or(script);
    script
        .strip_suffix(".sh")
        .expect("a script ends in .sh")
        .replace('/', "-")
}

/// A stub of `script` that, run by bash from the root, as the runner and `nuc gate` run it, writes
/// its canary there, [`canary_of`], holding the number of its arguments and the arguments, and
/// exits `exit`. Its text starts with `header`, the lines of its header after the line
/// `#!/usr/bin/env bash`.
pub fn arg_stub(fixture: &Fixture, script: &str, header: &str, exit: u8) {
    fixture.write(
        script,
        &format!(
            "#!/usr/bin/env bash\n{header}echo \"$# $*\" > \"$PWD/canary-{}\"\nexit {exit}\n",
            canary_of(script)
        ),
    );
}

/// The scripts of the template's GitHub adapter at v0.13.2, each with the lines of its header
/// that decide how the runner runs it: the sensor of the repository settings runs on instruction,
/// and each self-test names its inputs.
pub const GITHUB_HOST: [(&str, &str); 6] = [
    ("scripts/host/github/check-github.sh", "#\n# The check.\n"),
    (
        "scripts/host/github/sensor-action-refs.sh",
        "#\n# Sensor: action references.\n",
    ),
    (
        "scripts/host/github/sensor-repo-settings.sh",
        "#\n# Sensor: repository settings.\n#\n# On instruction: it asks GitHub.\n",
    ),
    (
        "scripts/host/github/test-check-github.sh",
        "#\n# Inputs: scripts/host/github/ scripts/lib/\n",
    ),
    (
        "scripts/host/github/test-sensor-action-refs.sh",
        "#\n# Inputs: scripts/host/github/sensor-action-refs.sh scripts/lib/\n",
    ),
    (
        "scripts/host/github/test-sensor-repo-settings.sh",
        "#\n# Inputs: scripts/host/github/sensor-repo-settings.sh scripts/lib/\n",
    ),
];

/// A tree with the template's runner of v0.13.2 and the libraries it sources, byte for byte, its
/// README at that release, each script a `run` line names and each script of the GitHub adapter a
/// stub [`arg_stub`], `failing` among them exiting 1, and the adapter's table in a subdirectory,
/// committed. `nuc` carries no blob of v0.13.2, so every script runs as bash.
pub fn runner_tree(name: &str, failing: &str) -> Fixture {
    let fixture = Fixture::new(name);
    fixture.write(
        "README.md",
        "# Fixture\n\n## Template\n\n- **Template release:** v0.13.2\n",
    );
    for (copy, path, _) in RUNNER_FILES {
        fixture.write(path, &runner_copy(copy));
    }
    let runner = runner_copy("check-all.v0-13-2");
    let list = nuc::gate::read_list(runner.as_bytes()).expect("the template's runner is read");
    for line in &list {
        arg_stub(&fixture, &line.script, "", u8::from(line.script == failing));
    }
    for (script, header) in GITHUB_HOST {
        arg_stub(&fixture, script, header, u8::from(script == failing));
    }
    fixture.write("scripts/host/github/fixtures/check-github.txt", "a case\n");
    fixture.commit("The template's runner of v0.13.2");
    fixture
}
