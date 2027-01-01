//! The fixtures of `nuc gate`: a tree of v0.19.0 every `docs/` rule passes, held to the list `nuc`
//! carries, and the stubs and copies the tests of the gate write.

use super::Fixture;

/// The rules of `nuc check` the table of `nuc gate` maps a script to, on every release.
pub fn table_rules(script: &str) -> Vec<&'static str> {
    match nuc::gate::PORTED
        .iter()
        .find(|(ported, _)| *ported == script)
    {
        Some((_, nuc::gate::Port::Rules(table))) => table.to_vec(),
        _ => panic!("{script} maps to no rules"),
    }
}

/// The rules of `nuc check` the documentation check maps to.
pub fn docs_rules() -> Vec<&'static str> {
    table_rules("scripts/check-docs.sh")
}

/// The rules the entry `Documentation consistency` of the list of v0.19.0 runs: those of the
/// documentation check but `docs/check-lists` (API-gate-runs-lists-at-floor §8).
pub fn listed_docs_rules() -> Vec<&'static str> {
    let mut rules = docs_rules();
    rules.retain(|id| *id != "docs/check-lists");
    rules
}

/// A tree of v0.19.0 without the runner, held to the list `nuc` carries, that every `docs/` rule
/// passes, with the overview the revision-due sensor reads, whose `nuc.toml` turns on the `docs/`
/// rules but `off`, committed.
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
            "# Fixture\n\n## Template\n\n- **Template release:** v0.19.0\n",
        )
        .write(
            "CONTRIBUTING.md",
            "# Contributing\n\n## Project Layout\n\n```\n\
             README.md             # for those who use it\n\
             CONTRIBUTING.md       # this file\n\
             AGENTS.md             # the rule file\n\
             nuc.toml              # the rules\n\
             docs/adr/             # decisions\n\
             .github/              # the workflows\n\
             ```\n\n## Repository settings\n\n<!-- required-checks begin -->\n`docs`\n\
             <!-- required-checks end -->\n",
        )
        .write(
            ".github/workflows/checks.yml",
            "jobs:\n  docs:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n",
        )
        .write(
            "docs/ARCHITECTURE.md",
            "# Architecture\n\n**Last design revision:** none yet, due after 50 changes.\n",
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
    fixture.commit("Initial commit");
    fixture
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

/// The last runner of the template, as `(<copy>, <path in the tree>, <blob>)`: the one of its
/// `main` just before v0.15.0, the first release without `scripts/`.
/// The list `nuc gate` carries for that release is cut from it
/// (TEST-copied-tables-record-the-bash).
pub const LAST_RUNNER: (&str, &str, &str) = (
    "check-all.v0-15-0",
    "scripts/check-all.sh",
    "06868dbba875272994fc1ab06bca5d7869d36583",
);

/// What a copy of another record's file under `tests/gate/`, `tests/runners/`, or `tests/shims/`
/// holds in place of each citation of an ADR this repository's record lacks or superseded, so that
/// the rule `docs/adr-refs` passes on it, each with the category and the slug of the ADR it stands
/// for: that of the keyed shims, which the pre-commit shim of release 0.2.2 cites. A test writes
/// the foreign identifier through `tests/support/` (TEST-copies-keep-foreign-identifiers §5), and
/// the pin holds the restored text.
pub const MARKS: [(&str, &str, &str); 1] =
    [("@keyed-shims-adr@", "API", "hook-contract-keyed-shims")];

/// The text of a copy with each mark of [`MARKS`] the identifier it stands for.
pub fn restored(text: &str) -> String {
    MARKS
        .iter()
        .fold(text.to_owned(), |text, (mark, category, slug)| {
            text.replace(mark, &format!("{category}-{slug}"))
        })
}

/// The text of the template's file the copy `copy` under `tests/runners/` holds, each mark
/// [`restored`].
pub fn runner_copy(copy: &str) -> String {
    restored(
        &std::fs::read_to_string(super::sources::root().join("tests/runners").join(copy))
            .expect("a copy under tests/runners/ is read"),
    )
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
