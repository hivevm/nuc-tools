//! `nuc setup` on fixture repositories with real git: the cases of the self-tests of the
//! template's two setup scripts of v0.18.0, `.agents/skills/setup-project/test-setup.sh` and
//! `.github/scripts/test-setup.sh`, that a tree without the scripts can show, and the refusal of a
//! tree that still ships either. The listings below are what the two scripts printed, the core's
//! and then the adapter's, each with `--open`, run on a copy of the fixture that held them, the
//! `nuc` of the scripts' `nuc check` being this one, but for the Project Layout's finding on
//! `.agents`, a top-level part only the scripts brought.
//!
//! The core's case 2 on the template's own copy is not shown: it runs `nuc check` on the whole
//! tree of the release, whose findings depend on each of its files, its ADRs, skills, and scripts
//! among them, and CI fetches no tag of the template. A copy of that tree in the tests would be a
//! second template the suite carries.
//! Verifies: API-setup-reads-the-repository-itself, G-13

use std::process::Output;

use super::code;
use super::support::{self, Fixture, stderr, stdout};

/// The core's setup script and the adapter's.
const CORE_SCRIPT: &str = ".agents/skills/setup-project/setup.sh";
const ADAPTER_SCRIPT: &str = ".github/scripts/setup.sh";

/// The rules of the fixture: `docs/` and the adapter's identity, whose areas `--open` reads, and
/// `shell/mode` of an area it does not.
const SETUP_TOML: &str = "minimum = \"0.0.0\"\nrules = [\n  \"docs/template-release\",\n  \
                          \"docs/links\",\n  \"docs/project-layout\",\n  \
                          \"docs/template-identity\",\n  \"github/template-identity\",\n  \
                          \"shell/mode\",\n]\n";

/// A README with a link to the setup file, a broken link, and the scaffold's commands.
const SETUP_README: &str = "# Fixture\n\n- **Template release:** v0.16.0\n\nSet up by [the \
                            setup](TEMPLATE-SETUP.md); see [the missing page](docs/missing.md).\n\n\
                            - **Build:** TODO: the command the toolchain ADR chose.\n\
                            - **Test:** TODO: the command the toolchain ADR chose.\n\
                            - **Lint:** TODO: the command the toolchain ADR chose.\n\
                            - **Run:** TODO: the command the toolchain ADR chose.\n";

/// The scaffold's gate job of the adapter's self-test: the checkout, the install of `nuc`, and
/// the gate step, nothing beside them.
const GATE_JOB: &str = "jobs:\n  checks:\n    runs-on: ubuntu-latest\n    steps:\n      \
                        - uses: actions/checkout@v7\n      - name: Install nuc\n        \
                        uses: hivevm/nuc-tools@v0\n      - name: Run the checks\n        \
                        run: nuc gate --verbose\n";

/// A tree in its setup without either script: the setup file and its row in the Project Layout,
/// findings of `docs/`, of the adapter's identity, and of `shell/`, a specification with two
/// sections still reading `…`, the scaffold's building block, and the scaffold's gate job.
fn in_setup(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    fixture
        .write("nuc.toml", SETUP_TOML)
        .write("README.md", SETUP_README)
        .write(
            "CONTRIBUTING.md",
            "# Contributing\n\n## Project Layout\n\n```text\nREADME.md\nCONTRIBUTING.md\n\
             TEMPLATE-SETUP.md\nnuc.toml\ndocs/\n.github/\n```\n",
        )
        .write("TEMPLATE-SETUP.md", "# Template setup\n")
        .write("scripts/a.sh", "echo a\n")
        .write(".github/ISSUE_TEMPLATE/template-finding.md", "## What\n")
        .write(".github/workflows/checks.yml", GATE_JOB)
        .write(
            "docs/SPECIFICATION.md",
            "# Fixture — Specification\n\n## Goals\n\n- **G-1** — …\n\n## Quality Goals\n\n\
             - **Q-1** — written.\n\n## Constraints\n\n…\n",
        )
        .write(
            "docs/ARCHITECTURE.md",
            "# Fixture — Architecture\n\n## Building blocks\n\n- **<Part>** — what it does.\n\n\
             ## Decisions\n",
        )
        .commit("fixture");
    fixture
}

/// The workflow `.github/workflows/checks.yml` of template release v0.18.0, byte for byte, the
/// template's own workflow the adapter's self-test lists step 6 on.
const TEMPLATE_WORKFLOW: &str = r#"name: Checks

# Enforces the repository's rules as CI, in one job that runs the checks by 'nuc gate --ci', as the
# git hooks run them locally by 'nuc gate' (NUC-host-is-an-adapter §4, NUC-checks-run-by-nuc §3).
# nuc gate runs the list nuc carries for the template release, the rules nuc.toml turns on, and the
# checks its [[check]] tables declare. The rule github/check-lists holds that each job of a
# workflow runs the gate and runs no check itself, and that the required checks named in
# CONTRIBUTING.md name this job; the rule checks/declared holds that this job runs each declared
# check. nuc gate runs every declared check, the self-tests among them, on every run
# (NUC-checks-run-by-nuc §2). With --verbose, nuc gate shows all each check and sensor printed,
# for the reviewer. Each rule's 'nuc explain' text, or each script's header, says what it checks.
#
# Pure bash + coreutils — nothing is installed but nuc. ShellCheck, which a check of nuc.toml needs,
# ships preinstalled on the GitHub-hosted runner image. The git hooks hand their work to nuc, and
# nuc gate runs the checks, so the job installs nuc first by the Action of hivevm/nuc-tools, which
# verifies it against the checksums of its release and puts it on the PATH
# (NUC-hooks-and-index-run-nuc §4).
#
# On a pull request nuc gate gets its range with --ci: the branch it goes into, its base, and its
# head. The tests-kept, binding ADRs, plain rules, and review binding sensors read it, and the
# fixups check fails a pull request into main that carries a fixup commit. The review binding
# sensor reads the hand-off commit at the head (AGENTS.md, section 5) and reports for the reviewer.
# A push to main, the weekly run, and a run started by hand name no pull request, and nuc gate
# reads as it does locally. The scripts that run on a human's instruction run here only as their
# self-tests (NUC-checks-run-by-nuc §5).
#
# A project sets its toolchain up as steps of this job, before the gate step, or splits the checks
# across gate jobs, each with an --only <label> on its gate step for each check it runs; nuc.toml
# declares its build, test, and lint commands as [[check]] tables, which the gate step runs. Where
# it needs one, a gate job becomes a matrix, whose entries CONTRIBUTING.md then names as required
# checks, such as 'checks (ubuntu-latest)'. A matrix runs every check of its job once per
# entry, so its entries stay on Linux runners, where bash and ShellCheck are at hand, or the
# project accepts the cost. The catalogue entry Toolchain of the propose-adr skill says how.
#
# The job is bounded by a timeout — a hung step would otherwise occupy a runner until the
# platform's own six-hour limit — and the checkout runs with 'persist-credentials: false': the
# workflow token is needed to fetch the code, not afterwards, and leaving it in .git/config makes
# it readable to every later step and to anything they invoke.

on:
  pull_request:
  push:
    branches: [main]
  # Started by hand on a pushed branch that has no pull request yet, such as a feat/ branch
  # under rework (NUC-main-only-via-pr §5): gh workflow run checks.yml --ref <branch>. GitHub offers
  # it only once this trigger is on the default branch.
  workflow_dispatch:
  # Once a week against main without a change: catches what moves without a commit, the runner
  # image, a retagged action, a toolchain download. GitHub disables a schedule after 60 days
  # without activity in a public repository.
  schedule:
    - cron: "17 5 * * 1"

permissions:
  contents: read

# Cancel a pull request's superseded runs: a new push makes the previous run's verdict irrelevant,
# while a queued run keeps a required check pending. Runs on 'main' are never cancelled — every
# commit there keeps a result of its own, and the event name keeps a scheduled run out of the group
# of the pushes.
concurrency:
  group: >-
    ${{ github.workflow }}-${{ github.event_name }}-${{
    github.event.pull_request.number || github.ref }}
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}

jobs:
  checks:
    runs-on: ubuntu-latest
    timeout-minutes: 20
    steps:
      # Submodules are checked out because the link check resolves relative targets against the
      # working tree: a documentation link into a submodule would otherwise break in CI while
      # working locally. Their *contents* are never read — the docs rules enumerate via
      # `git ls-files`, which lists a submodule as one gitlink entry, not as its files. The whole
      # history is fetched: the sensors and the fixups check read the commits of the range, the
      # rule docs/adr-identifiers the identifiers of deleted ADRs, and the rule
      # docs/template-release the release line at the merge base with main.
      - uses: actions/checkout@v7
        with:
          persist-credentials: false
          submodules: recursive
          fetch-depth: 0
      - name: Install nuc, which runs the checks and which the git hooks hand their work to
        uses: hivevm/nuc-tools@v0
        with:
          args: --version
      # A project's toolchain is set up here, as steps before the gate step.
      # The checkout of a pull request is the merge of its head into the target, which the
      # sensors read as their head; the review binding sensor and the fixups check read the
      # pull request's own head.
      - name: Run the checks, the sensors, and the self-tests
        run: nuc gate --verbose --ci "$INTO" "$BASE" "$HEAD_SHA"
        env:
          INTO: ${{ github.base_ref }}
          BASE: ${{ github.event.pull_request.base.sha }}
          HEAD_SHA: ${{ github.event.pull_request.head.sha }}
"#;

/// What the two scripts listed on [`in_setup`], the core's lines and then the adapter's.
const LISTED: &str = "  - README.md:5: docs/links: broken relative link -> 'docs/missing.md' [docs/links:broken]
  - CONTRIBUTING.md: docs/project-layout: Project Layout does not name 'scripts', a top-level part of this repository [docs/project-layout:unnamed]
  - docs/SPECIFICATION.md: docs/template-identity: a criterion is still the scaffold's placeholder; write it, or delete the item [docs/template-identity:criterion]
  - docs/ARCHITECTURE.md: docs/template-identity: the scaffold's building block is still listed; describe the parts, or delete the entry [docs/template-identity:part]
  - README.md: docs/template-identity: a Build, Test, Lint, or Run command is still TODO; name the command the toolchain ADR chose [docs/template-identity:command]
  - docs/adr/: docs/template-identity: no accepted ADR fills the role harness — one carries '- **Role:** harness' (NUC-base-is-fixed §3) [docs/template-identity:unfilled]
  - docs/adr/: docs/template-identity: no accepted ADR fills the role toolchain — one carries '- **Role:** toolchain' (NUC-base-is-fixed §3) [docs/template-identity:unfilled]
  - .github/ISSUE_TEMPLATE/template-finding.md: github/template-identity: the template's form for findings about itself is still here; delete it, since a finding goes to the template's repository (NUC-template-learns-from-projects §6) [github/template-identity:finding]
  - docs/SPECIFICATION.md: the section 'Goals' still reads '…'
  - docs/SPECIFICATION.md: the section 'Constraints' still reads '…'
  - step 7: docs/ARCHITECTURE.md names no golden path under Building blocks
  - step 6: the job of .github/workflows/checks.yml sets no toolchain up before its gate step
";

/// The line of step 7 and of step 6, as the self-tests match them.
const STEP_7: &str = "step 7: docs/ARCHITECTURE.md names no golden path";
const STEP_6: &str = "step 6: the job of .github/workflows/checks.yml sets no toolchain up";

/// The core script's line once the setup file is gone.
const DONE: &str =
    "Template setup: TEMPLATE-SETUP.md is gone, the setup is done — nothing to list.\n";

/// `nuc setup` with `args` at the root, with a `TMPDIR` of its own beside the fixture, which the
/// test holds empty.
fn setup(fixture: &Fixture, args: &[&str]) -> Output {
    let tmp = fixture.beside("tmp");
    std::fs::create_dir_all(&tmp).expect("the temporary directory");
    let tmp_str = tmp.to_str().expect("UTF-8").to_owned();
    let mut command = vec!["setup"];
    command.extend_from_slice(args);
    let output = fixture.nuc_with(&[("TMPDIR", &tmp_str), ("TMP", &tmp_str)], &command);
    let left = std::fs::read_dir(&tmp)
        .expect("the temporary directory")
        .count();
    let _ = std::fs::remove_dir_all(&tmp);
    assert_eq!(
        left, 0,
        "nuc setup {args:?} wrote into the temporary directory"
    );
    output
}

/// The run, asserting that the tree, the index, and the refs are as before it.
fn unchanged(fixture: &Fixture, args: &[&str]) -> Output {
    let before = support::snapshot(fixture.root());
    let output = setup(fixture, args);
    let after = support::snapshot(fixture.root());
    assert_eq!(
        support::changed(&before, &after),
        Vec::<std::path::PathBuf>::new(),
        "nuc setup {args:?} changed the repository"
    );
    output
}

// The core's case 1 and the adapter's: none, two, or another argument than one mode exits 2 with
// the usage and changes nothing.
#[test]
fn an_argument_other_than_one_mode_exits_two_and_changes_nothing() {
    let fixture = in_setup("setup-arguments");
    for args in [
        &[][..],
        &["--open", "--close"],
        &["--close", "--close"],
        &["--open", "--open"],
        &["--close", "--open"],
        &["--root"],
        &["--unknown"],
        &["--open", "--repo"],
    ] {
        let output = unchanged(&fixture, args);
        assert_eq!(code(&output), Some(2), "{args:?}: {}", stderr(&output));
        assert!(
            stderr(&output).contains("usage: nuc setup --open|--close"),
            "{args:?}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), "", "{args:?}");
    }
    // Until ticket 08 of port-template-bash builds the close, a close past the refusal of the
    // scripts is the usage error too.
    let output = unchanged(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("usage: nuc setup"),
        "{}",
        stderr(&output)
    );
}

// A tree that still ships either script, or both, is refused in both modes before anything is
// read, with the key of the mode, each script named, and nothing changed.
#[test]
fn a_tree_that_ships_a_setup_script_is_refused_naming_it() {
    for scripts in [
        &[CORE_SCRIPT][..],
        &[ADAPTER_SCRIPT],
        &[CORE_SCRIPT, ADAPTER_SCRIPT],
    ] {
        let fixture = in_setup("setup-script");
        for script in scripts {
            fixture.write(script, "#!/usr/bin/env bash\n");
        }
        // Without nuc.toml the rules could not run: the refusal stands before any read.
        std::fs::remove_file(fixture.root().join("nuc.toml")).expect("nuc.toml removed");
        for mode in ["open", "close"] {
            let output = unchanged(&fixture, &[&format!("--{mode}")]);
            let err = stderr(&output);
            assert_eq!(code(&output), Some(2), "{scripts:?} {mode}: {err}");
            assert_eq!(stdout(&output), "", "{scripts:?} {mode}");
            assert!(
                err.trim_end().ends_with(&format!("[setup/{mode}:script]")),
                "{scripts:?} {mode}: {err}"
            );
            for script in [CORE_SCRIPT, ADAPTER_SCRIPT] {
                assert_eq!(
                    err.contains(script),
                    scripts.contains(&script),
                    "{scripts:?} {mode}: {err}"
                );
            }
        }
    }
}

// The core's case 2 and the adapter's on a tree in its setup: the findings of docs/ and of the
// adapter's identity without the setup file, those about the setup file aside, each section
// still reading '…', step 7, then step 6, as the scripts listed them; nothing written, inside
// the repository or outside it. `--repo` names the repository from elsewhere.
#[test]
fn open_lists_what_the_two_scripts_listed_and_writes_nothing() {
    let fixture = in_setup("setup-open");
    let output = unchanged(&fixture, &["--open"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), LISTED);
    assert_eq!(stderr(&output), "");
    let root = fixture.root().to_str().expect("UTF-8");
    let output = fixture.nuc_in("docs", &["setup", "--repo", root, "--open"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), LISTED);
}

// The core's case 2, as its self-test decides it: every finding `nuc check` names on the tree
// without the setup file, of `docs/` and of each area of a template-identity rule of nuc.toml,
// is listed, but those about the setup file, which are a link to it or its layout row.
#[test]
fn open_lists_each_finding_nuc_check_names_without_the_setup_file() {
    let fixture = in_setup("setup-open-check");
    let output = setup(&fixture, &["--open"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let open = stdout(&output);
    std::fs::remove_file(fixture.root().join("TEMPLATE-SETUP.md")).expect("the setup file");
    fixture.git(&["add", "-A"]);
    let toml = std::fs::read_to_string(fixture.root().join("nuc.toml")).expect("nuc.toml");
    let mut areas = vec!["docs".to_owned()];
    let named = regex::Regex::new(r#""([a-z]+)/template-identity""#).expect("a pattern");
    areas.extend(
        named
            .captures_iter(&toml)
            .map(|found| found[1].to_owned())
            .filter(|area| area != "docs"),
    );
    let key = regex::Regex::new(&format!(r"\[({})/[a-z-]+:[a-z]+\]$", areas.join("|")))
        .expect("a pattern");
    let checked = fixture.nuc(&["check"]);
    let all = format!("{}{}", stdout(&checked), stderr(&checked));
    let mut listed = 0;
    let mut about_the_file = 0;
    for line in all.lines().filter(|line| key.is_match(line)) {
        listed += 1;
        if !line.contains("TEMPLATE-SETUP.md") {
            assert!(
                open.contains(&format!("  - {line}\n")),
                "--open does not list what nuc check names: {line}\n{open}"
            );
            continue;
        }
        about_the_file += 1;
        assert!(
            line.ends_with("[docs/links:broken]")
                || line.ends_with("[docs/project-layout:missing]"),
            "a finding about the setup file that is neither a link nor its layout row: {line}"
        );
        assert!(!open.contains(line), "--open lists {line}");
    }
    assert_eq!(about_the_file, 2, "{all}");
    assert_eq!(
        open.lines().filter(|line| key.is_match(line)).count(),
        listed - about_the_file,
        "{open}"
    );
    // A finding of an area --open does not read, which nuc check names.
    assert!(all.contains("[shell/mode:exec]"), "{all}");
    assert!(!open.contains("[shell/mode:exec]"), "{open}");
    assert_eq!(open.matches("still reads '…'").count(), 2, "{open}");
}

// The core's case 2 and the adapter's: once the setup file is gone, the core's line says the
// setup is done and the adapter lists nothing, with exit 0.
#[test]
fn open_without_the_setup_file_says_the_setup_is_done() {
    let fixture = in_setup("setup-done");
    std::fs::remove_file(fixture.root().join("TEMPLATE-SETUP.md")).expect("the setup file");
    let output = unchanged(&fixture, &["--open"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), DONE);
}

// Step 7 closes by a golden path named under Building blocks, also before a section longer than a
// pipe holds, and step 6 by commands that are all "none" (the core's case 2, the adapter's case
// 2).
#[test]
fn steps_7_and_6_close_as_the_self_tests_close_them() {
    let fixture = in_setup("setup-steps");
    let pad = "z".repeat(200_000);
    fixture
        .write(
            "docs/ARCHITECTURE.md",
            &format!(
                "## Building blocks\n\n- **Greeter** — the golden path.\n- **Padding** — {pad}\n"
            ),
        )
        .write(
            "README.md",
            &SETUP_README.replace("TODO: the command the toolchain ADR chose.", "none"),
        );
    let output = unchanged(&fixture, &["--open"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let open = stdout(&output);
    assert!(open.contains("still reads '…'"), "{open}");
    assert!(!open.contains(STEP_7), "{open}");
    assert!(!open.contains(STEP_6), "{open}");
}

// A tree without .github/ runs no adapter's part: the core's part lists as before, step 7 last.
#[test]
fn a_tree_without_the_adapter_runs_the_core_s_part_alone() {
    let fixture = in_setup("setup-no-adapter");
    fixture.git(&["rm", "-r", "-q", ".github"]);
    let output = unchanged(&fixture, &["--open"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let open = stdout(&output);
    assert!(
        open.ends_with(&format!("  - {STEP_7} under Building blocks\n")),
        "{open}"
    );
    assert!(!open.contains("step 6"), "{open}");
}

// Where the rules cannot decide on the view, `--open` lists nothing and exits 2, where the
// script listed the rest (Q-1).
#[test]
fn open_where_the_rules_cannot_decide_lists_nothing_and_exits_two() {
    let fixture = in_setup("setup-undecided");
    std::fs::remove_file(fixture.root().join("nuc.toml")).expect("nuc.toml removed");
    let output = unchanged(&fixture, &["--open"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("nuc.toml"), "{}", stderr(&output));
}

/// `nuc setup --open` on [`in_setup`] with the README and the workflow given: whether it lists
/// step 6.
fn step_6_open(name: &str, readme: &str, workflow: &str) -> bool {
    let fixture = in_setup(name);
    fixture
        .write("README.md", readme)
        .write(".github/workflows/checks.yml", workflow);
    let output = unchanged(&fixture, &["--open"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let open = stdout(&output);
    assert!(
        open.contains(STEP_7),
        "the run reached the end of the core's part: {open}"
    );
    open.contains(STEP_6)
}

// The adapter's case 2: step 6 is open on the scaffold's gate job beside a job of the project's
// own, which runs no gate step and sets nothing up for it, and closes by a toolchain step in the
// gate job.
#[test]
fn step_6_stays_open_beside_a_job_of_the_project_s_own_and_closes_by_a_toolchain_step() {
    let own = format!(
        "{GATE_JOB}  build:\n    runs-on: ubuntu-latest\n    steps:\n      \
         - uses: actions/setup-something@v1\n      - run: make\n"
    );
    assert!(step_6_open("setup-step-6-own", SETUP_README, &own));
    let set_up = own.replace(
        "      - name: Run the checks\n",
        "      - uses: actions/setup-something@v1\n      - name: Run the checks\n",
    );
    assert!(!step_6_open("setup-step-6-set-up", SETUP_README, &set_up));
}

// The adapter's case 2: the step that closes step 6 comes before a step longer than a pipe holds,
// and the gate step after it.
#[test]
fn step_6_closes_by_a_step_before_a_long_one() {
    let pad = "z".repeat(200_000);
    let workflow = format!(
        "jobs:\n  checks:\n    steps:\n      - run: make deps\n      - name: z{pad}\n        \
         run: nuc gate --verbose\n"
    );
    let readme = "# Fixture\n\n- **Template release:** v0.16.0\n\n- **Build:** make\n";
    assert!(!step_6_open("setup-step-6-long", readme, &workflow));
}

// The adapter's case 2: step 6 is open on the template's own workflow, and closes where the
// README names none for all four commands.
#[test]
fn step_6_is_open_on_the_template_s_workflow_until_the_readme_runs_nothing() {
    assert!(step_6_open(
        "setup-step-6-template",
        SETUP_README,
        TEMPLATE_WORKFLOW
    ));
    let none = SETUP_README.replace("TODO: the command the toolchain ADR chose.", "none");
    assert!(!step_6_open("setup-step-6-none", &none, TEMPLATE_WORKFLOW));
}

/// What the two scripts listed on [`in_setup`] with the setup file reached in the ways a view must
/// answer as missing: a link through `docs/`, a link to a heading of it, a link to `docs/setup.md`,
/// a symbolic link to it, and to a heading through that link, and Project Layout patterns that
/// match it at the root and the link under `docs/`. On the copy without the file the link dangles:
/// a Markdown link to it is broken, and a pattern still matches it.
#[cfg(unix)]
const VIEWED: &str = "  - README.md:5: docs/links: broken relative link -> 'docs/missing.md' [docs/links:broken]
  - README.md:8: docs/links: broken relative link -> 'docs/setup.md' [docs/links:broken]
  - README.md:8: docs/links: broken relative link -> 'docs/setup.md#template-setup' [docs/links:broken]
  - CONTRIBUTING.md: docs/project-layout: Project Layout lists 'TEMPLATE-*.md', which matches nothing in this repository [docs/project-layout:unmatched]
  - CONTRIBUTING.md: docs/project-layout: Project Layout lists '*/missing.md', which matches nothing in this repository [docs/project-layout:unmatched]
  - CONTRIBUTING.md: docs/project-layout: Project Layout does not name 'scripts', a top-level part of this repository [docs/project-layout:unnamed]
  - docs/SPECIFICATION.md: docs/template-identity: a criterion is still the scaffold's placeholder; write it, or delete the item [docs/template-identity:criterion]
  - docs/ARCHITECTURE.md: docs/template-identity: the scaffold's building block is still listed; describe the parts, or delete the entry [docs/template-identity:part]
  - README.md: docs/template-identity: a Build, Test, Lint, or Run command is still TODO; name the command the toolchain ADR chose [docs/template-identity:command]
  - docs/adr/: docs/template-identity: no accepted ADR fills the role harness — one carries '- **Role:** harness' (NUC-base-is-fixed §3) [docs/template-identity:unfilled]
  - docs/adr/: docs/template-identity: no accepted ADR fills the role toolchain — one carries '- **Role:** toolchain' (NUC-base-is-fixed §3) [docs/template-identity:unfilled]
  - .github/ISSUE_TEMPLATE/template-finding.md: github/template-identity: the template's form for findings about itself is still here; delete it, since a finding goes to the template's repository (NUC-template-learns-from-projects §6) [github/template-identity:finding]
  - docs/SPECIFICATION.md: the section 'Goals' still reads '…'
  - docs/SPECIFICATION.md: the section 'Constraints' still reads '…'
  - step 7: docs/ARCHITECTURE.md names no golden path under Building blocks
  - step 6: the job of .github/workflows/checks.yml sets no toolchain up before its gate step
";

// The view answers the setup file as missing wherever the rules reach it, as the copy without it
// does: through `docs/..`, at a heading, through a symbolic link, which dangles there, and by a
// pattern of the Project Layout, which matches the dangling link and not the file.
#[cfg(unix)]
#[test]
fn the_view_answers_the_setup_file_as_missing_wherever_the_rules_reach_it() {
    let fixture = in_setup("setup-view");
    let readme = SETUP_README.replace(
        "(docs/missing.md).\n",
        "(docs/missing.md).\n\nThe setup [at its heading](TEMPLATE-SETUP.md#template-setup), [from \
         docs](docs/../TEMPLATE-SETUP.md),\n[through a link](docs/setup.md), and [its heading \
         through the link](docs/setup.md#template-setup).\n",
    );
    fixture.write("README.md", &readme).write(
        "CONTRIBUTING.md",
        "# Contributing\n\n## Project Layout\n\n```text\nREADME.md\nCONTRIBUTING.md\n\
             TEMPLATE-SETUP.md\nTEMPLATE-*.md\ndocs/set*.md\n*/setup.md\n*/missing.md\nnuc.toml\ndocs/\n\
             .github/\n```\n",
    );
    std::os::unix::fs::symlink("../TEMPLATE-SETUP.md", fixture.root().join("docs/setup.md"))
        .expect("the link");
    fixture.commit("the setup file reached otherwise");
    let output = unchanged(&fixture, &["--open"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), VIEWED);
}

// A file `--open` reads for itself that leads outside the repository is not decided (Q-12): here
// the workflow, which git ignores, so that no rule reads it first.
#[cfg(unix)]
#[test]
fn open_refuses_a_file_of_its_own_that_leads_outside_the_repository() {
    let fixture = in_setup("setup-outside");
    let outside = fixture.beside("outside.yml");
    std::fs::write(&outside, GATE_JOB).expect("the file outside");
    fixture.write(".gitignore", ".github/workflows/\n");
    fixture.git(&["rm", "-q", "--cached", ".github/workflows/checks.yml"]);
    std::fs::remove_file(fixture.root().join(".github/workflows/checks.yml")).expect("removed");
    std::os::unix::fs::symlink(
        &outside,
        fixture.root().join(".github/workflows/checks.yml"),
    )
    .expect("the link");
    fixture.commit("the workflow leads outside");
    let output = unchanged(&fixture, &["--open"]);
    let _ = std::fs::remove_file(&outside);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains(".github/workflows/checks.yml"),
        "{}",
        stderr(&output)
    );
}
