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

/// A tree every `docs/` rule passes, whose runner lists the documentation check, the template's
/// script of the newest release, and its self-test, a stub that would write the canary
/// `canary-<script>` at the root if it ran, and whose `nuc.toml` turns on the `docs/` rules but
/// `off`, committed.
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
            "# Fixture\n\n## Template\n\n- **Template release:** unreleased\n",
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
