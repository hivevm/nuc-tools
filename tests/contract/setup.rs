//! `nuc setup` on fixture repositories with real git: the cases of the self-tests of the
//! template's two setup scripts of v0.18.0, `.agents/skills/setup-project/test-setup.sh` and
//! `.github/scripts/test-setup.sh`, that a tree without the scripts can show, and the refusal of a
//! tree that still ships either. The listings below are what the two scripts printed, the core's
//! and then the adapter's, each with `--open`, run on a copy of the fixture that held them, the
//! `nuc` of the scripts' `nuc check` being this one, but for the Project Layout's finding on
//! `.agents`, a top-level part only the scripts brought.
//!
//! The close's cases expect the tree and the output the core's script and then the adapter's left
//! and printed with `--close` on a copy of the same fixture that held them, but for the core's last
//! line, which names no adapter's script to run, and the two scripts, which removed the adapter's
//! (API-setup-close-removes-budget-list §7, §10, §12).
//!
//! The template-level cases of the two self-tests, which read the template's own tree, run on the
//! copy of the tag v0.19.0 under `tests/support/v0-19-0/`, since CI fetches no tag of the template:
//! the end of the core's case 3, its cases 4 and 5, and the adapter's cases 4 and 5. Each names
//! its case where it fails. The core's case 2 on that copy is not shown: its listing is what
//! `nuc setup --open` prints, which the cases above on fixtures of their own hold. The copy of core
//! case 5, set up, is taken up to a release that follows v0.19.0 last (G-15).
//! Verifies: API-setup-close-removes-budget-list, G-13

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
const SETUP_README: &str = "# Fixture\n\n- **Template release:** v0.19.0\n\nSet up by [the \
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
    let readme = "# Fixture\n\n- **Template release:** v0.19.0\n\n- **Build:** make\n";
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

/// The README of a project after step 1: its own title, the setup's note, the paragraph for the
/// first setup, both as the template words them, and a note of the project's own.
const CLOSE_README: &str = "# Fixture

- **Template release:** v0.19.0

> [!NOTE]
> **This project still carries its template setup.** The one-time steps that turn the scaffold
> into your own project are in [`TEMPLATE-SETUP.md`](TEMPLATE-SETUP.md); ask your agent to run the
> `setup-project` skill to be walked through them, one question at a time.

## Getting Started

> Setting the project up for the first time? Create the repository from the template.
> The one-time steps are in [`TEMPLATE-SETUP.md`](TEMPLATE-SETUP.md); the close of the setup
> removes this paragraph with that file.

Run it.

> [!NOTE]
> **Fixture keeps this note.**
";

/// [`CLOSE_README`] as the close leaves it.
const CLOSED_README: &str = "# Fixture

- **Template release:** v0.19.0

## Getting Started

Run it.

> [!NOTE]
> **Fixture keeps this note.**
";

/// The Project Layout with the setup file's row.
const CLOSE_CONTRIBUTING: &str = "# Contributing

## Project Layout

```
TEMPLATE-SETUP.md     # one-time template setup; delete it when the project is yours
README.md             # overview & setup for those who use the project
docs/                 # the documents
```
";

/// The `nuc.toml` of the core's case 3: the setup's two tables among tables of the project's own,
/// one between them, a `run` array that spans lines, and a label that only starts like theirs.
const CLOSE_TOML: &str = "minimum = \"0.11.0\"
rules = [
  \"docs/links\",
]

[[check]]
label = \"Own lint\"
run = [\"bash\", \"lint.sh\"]

# The self-test of the setup skill.
[[check]]
label = \"Setup self-test\"
run = [\"bash\", \".agents/skills/setup-project/test-setup.sh\"]

# The project's own test, between the setup's.
[[check]]
label = \"Own test\"
run = [
  \"bash\",
  \"test.sh\",
]

[[check]]
label = \"Setup ShellCheck\"
run = [\"shellcheck\", \"-x\", \".agents/skills/setup-project/setup.sh\",
       \".agents/skills/setup-project/test-setup.sh\"]

[[check]]
label = \"Setup-like but own\"
run = [\"true\"]
";

/// [`CLOSE_TOML`] as the close leaves it, the setup's tables gone and every other line kept.
const CLOSED_TOML: &str = "minimum = \"0.11.0\"
rules = [
  \"docs/links\",
]

[[check]]
label = \"Own lint\"
run = [\"bash\", \"lint.sh\"]

# The project's own test, between the setup's.
[[check]]
label = \"Own test\"
run = [
  \"bash\",
  \"test.sh\",
]

[[check]]
label = \"Setup-like but own\"
run = [\"true\"]
";

/// A ticket and a backlog entry of the template's, and a ticket of the project's.
const TEMPLATE_TICKET: &str = "docs/plan/template-work/01-the-templates.md";
const TEMPLATE_ENTRY: &str = "docs/backlog/the-templates-entry.md";
const OWN_TICKET: &str = "docs/plan/own/01-the-projects.md";

/// What the close prints where it removes the template's ticket and entry and keeps the project's
/// ticket: the core's part, then the adapter's line.
const CLOSED: &str = "The template's plan and backlog, under docs/plan/ and docs/backlog/:
  removed: docs/backlog/the-templates-entry.md
  removed: docs/plan/template-work/01-the-templates.md
  kept: docs/plan/own/01-the-projects.md
Template setup closed. Run the checks: the rule docs/template-identity names what the setup left open.
The GitHub adapter's part of the setup closed.
";

/// The issue template for findings about the template, which the adapter's part removes.
const FINDING_FORM: &str = ".github/ISSUE_TEMPLATE/template-finding.md";

/// A tree of a project after step 1 without either script, uncommitted: the setup file, the
/// README's notes, the Project Layout's row, the setup's checks, the skill with its pointer where
/// the platform makes links, the adapter's files, and a ticket and an entry of the template's.
fn closable(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    fixture
        .write("README.md", CLOSE_README)
        .write("CONTRIBUTING.md", CLOSE_CONTRIBUTING)
        .write("nuc.toml", CLOSE_TOML)
        .write("TEMPLATE-SETUP.md", "# Template setup\n")
        .write(".agents/skills/setup-project/SKILL.md", "# Setup\n")
        .write(".agents/skills/setup-project/test-setup.sh", "echo test\n")
        .write(".agents/skills/other/SKILL.md", "# Other\n")
        .write(FINDING_FORM, "## What\n")
        .write(".github/ISSUE_TEMPLATE/bug.md", "## Bug\n")
        .write(".github/workflows/checks.yml", GATE_JOB)
        .write(TEMPLATE_TICKET, "# Ticket: the template's\n")
        .write(TEMPLATE_ENTRY, "# The template's entry\n");
    #[cfg(unix)]
    {
        std::fs::create_dir_all(fixture.root().join(".claude/skills")).expect("the directory");
        std::os::unix::fs::symlink(
            "../../.agents/skills/setup-project",
            fixture.root().join(".claude/skills/setup-project"),
        )
        .expect("the pointer");
    }
    fixture
}

/// Every file of the working tree, `.git/` aside, no link followed, from the root, with its bytes
/// or, for a link, its target; and every directory, with no bytes.
fn worktree(fixture: &Fixture) -> Vec<(String, Option<Vec<u8>>)> {
    fn walk(dir: &std::path::Path, from: &str, found: &mut Vec<(String, Option<Vec<u8>>)>) {
        for entry in std::fs::read_dir(dir).expect("a directory") {
            let entry = entry.expect("an entry");
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = format!("{from}{name}");
            let kind = entry.file_type().expect("a type");
            if path == ".git" {
                continue;
            } else if kind.is_dir() {
                found.push((format!("{path}/"), None));
                walk(&entry.path(), &format!("{path}/"), found);
            } else if kind.is_symlink() {
                let target = std::fs::read_link(entry.path()).expect("a link");
                found.push((path, Some(target.to_string_lossy().as_bytes().to_vec())));
            } else {
                found.push((path, Some(std::fs::read(entry.path()).expect("a file"))));
            }
        }
    }
    let mut found = Vec::new();
    walk(fixture.root(), "", &mut found);
    found.sort();
    found
}

/// The tree as the close leaves [`closable`] and `own`, the files written after it: without what
/// the setup brought, the issue template for findings among it, the README, the layout, and
/// `nuc.toml` edited. The directory of the issue template stays, as the script's `rm -f` left it.
fn closed_tree(own: &[&str]) -> Vec<(String, Option<Vec<u8>>)> {
    let file = |path: &str, text: &str| (path.to_owned(), Some(text.as_bytes().to_vec()));
    let dir = |path: &str| (path.to_owned(), None);
    let mut tree = vec![
        file("README.md", CLOSED_README),
        file(
            "CONTRIBUTING.md",
            &CLOSE_CONTRIBUTING.replace(
                "TEMPLATE-SETUP.md     # one-time template setup; delete it when the project is \
                 yours\n",
                "",
            ),
        ),
        file("nuc.toml", CLOSED_TOML),
        dir(".agents/"),
        dir(".agents/skills/"),
        dir(".agents/skills/other/"),
        file(".agents/skills/other/SKILL.md", "# Other\n"),
        dir(".github/"),
        dir(".github/ISSUE_TEMPLATE/"),
        file(".github/ISSUE_TEMPLATE/bug.md", "## Bug\n"),
        dir(".github/workflows/"),
        file(".github/workflows/checks.yml", GATE_JOB),
        dir("docs/"),
    ];
    if cfg!(unix) {
        tree.extend([dir(".claude/"), dir(".claude/skills/")]);
    }
    for path in own {
        let mut at = String::new();
        for part in path.split('/') {
            at.push_str(part);
            if at.len() < path.len() {
                at.push('/');
                tree.push(dir(&at));
            }
        }
        tree.push(file(path, "# Ticket: the project's\n"));
    }
    tree.sort();
    tree.dedup();
    tree
}

// The core's case 3 after step 1, a 'Use this template' commit, and a ticket the project wrote
// after it: the close removes the setup file, the setup's note and paragraph of the README, its
// row in the Project Layout, its checks of nuc.toml and nothing else there, the skill with its
// pointer, and the template's ticket and entry with the directories they leave empty; then the
// adapter's part removes the issue template for findings. It keeps a NOTE block of the project's
// own, the rest of .github/, and the project's ticket, and names each file it removed there and
// kept. Tree and output are those the two scripts left and printed, the adapter's case 3 'alone'.
#[test]
fn close_removes_what_the_core_s_script_removed_and_keeps_the_project_s_own() {
    let fixture = closable("setup-close");
    fixture.commit("template");
    fixture.write(OWN_TICKET, "# Ticket: the project's\n");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), CLOSED);
    assert_eq!(stderr(&output), "");
    assert_eq!(worktree(&fixture), closed_tree(&[OWN_TICKET]));
    for file in [
        "README.md",
        "CONTRIBUTING.md",
        ".github/workflows/checks.yml",
    ] {
        let text = std::fs::read_to_string(fixture.root().join(file)).expect("a file");
        assert!(
            !text.contains("TEMPLATE-SETUP.md") && !text.contains(CORE_SCRIPT),
            "{file}: {text}"
        );
    }
}

// The core's case 3 on a setup file deleted by hand after the commit: the close removes the rest.
// It is the adapter's case 3 'after-core' too, whose core's close removed the setup file first:
// the adapter's part does not refuse without it, and ends the output.
#[test]
fn close_after_the_setup_file_was_deleted_by_hand_removes_the_rest() {
    let fixture = closable("setup-close-by-hand");
    fixture.commit("template");
    std::fs::remove_file(fixture.root().join("TEMPLATE-SETUP.md")).expect("the setup file");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(worktree(&fixture), closed_tree(&[]));
    let last = CLOSED.lines().last().expect("the last line");
    assert!(
        stdout(&output).ends_with(&format!("{last}\n")),
        "{}",
        stdout(&output)
    );
}

// A path of the template's plan the user deleted by hand after the commit is not there for the
// script's '-e': the close names no removal of it.
#[test]
fn close_names_no_removal_of_a_template_s_file_deleted_by_hand() {
    let fixture = closable("setup-close-ticket-by-hand");
    fixture.commit("template");
    fixture.write(OWN_TICKET, "# Ticket: the project's\n");
    std::fs::remove_file(fixture.root().join(TEMPLATE_TICKET)).expect("the ticket");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let removed = format!("  removed: {TEMPLATE_TICKET}\n");
    assert_eq!(stdout(&output), CLOSED.replace(&removed, ""));
    assert_eq!(worktree(&fixture), closed_tree(&[OWN_TICKET]));
}

// A setup file that is a directory, which the script's 'rm -f' could not remove, stays, and the
// close goes on.
#[test]
fn close_leaves_a_setup_file_that_is_a_directory() {
    let fixture = closable("setup-close-setup-dir");
    fixture.commit("template");
    std::fs::remove_file(fixture.root().join("TEMPLATE-SETUP.md")).expect("the setup file");
    fixture.write("TEMPLATE-SETUP.md/in.md", "# In\n");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(fixture.root().join("TEMPLATE-SETUP.md/in.md").is_file());
    assert!(!fixture.root().join(TEMPLATE_TICKET).exists());
}

// A README that is a directory is no file for the script's '-f': the close reads none, edits
// none, and closes the rest.
#[test]
fn close_reads_no_readme_that_is_a_directory() {
    let fixture = closable("setup-close-readme-dir");
    std::fs::remove_file(fixture.root().join("README.md")).expect("the README");
    fixture.write("README.md/in.md", "# In\n");
    fixture.commit("template");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(fixture.root().join("README.md/in.md").is_file());
    assert!(!fixture.root().join("TEMPLATE-SETUP.md").exists());
}

// A README that is a link inside the repository is edited at its target, as the script's 'cat >'
// wrote through the link; the link stays.
#[cfg(unix)]
#[test]
fn close_edits_a_linked_readme_at_its_target() {
    let fixture = closable("setup-close-linked-readme");
    fixture.write("docs/readme.md", CLOSE_README);
    std::fs::remove_file(fixture.root().join("README.md")).expect("the README");
    std::os::unix::fs::symlink("docs/readme.md", fixture.root().join("README.md")).expect("link");
    fixture.commit("template");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let link = std::fs::read_link(fixture.root().join("README.md")).expect("the link stays");
    assert_eq!(link, std::path::PathBuf::from("docs/readme.md"));
    let text = std::fs::read_to_string(fixture.root().join("docs/readme.md")).expect("the target");
    assert_eq!(text, CLOSED_README);
}

// A tree without .github/ runs no adapter's part of the close: the core's part closes alone, and
// the output ends with its line, the adapter's line not printed.
#[test]
fn close_without_the_adapter_runs_the_core_s_part_alone() {
    let fixture = closable("setup-close-no-adapter");
    std::fs::remove_dir_all(fixture.root().join(".github")).expect("the adapter removed");
    fixture.commit("template");
    fixture.write(OWN_TICKET, "# Ticket: the project's\n");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let core = CLOSED
        .strip_suffix("The GitHub adapter's part of the setup closed.\n")
        .expect("the adapter's line ends the output");
    assert_eq!(stdout(&output), core);
    let mut tree = closed_tree(&[OWN_TICKET]);
    tree.retain(|(path, _)| !path.starts_with(".github/"));
    assert_eq!(worktree(&fixture), tree);
}

// The core's case 3 in an adoption: the project's ticket and a backlog entry of its own are in
// an earlier commit and stay, named as kept; the template's ticket arrives with the setup file
// and goes. A file the project commits after the template's commit stays too.
#[test]
fn close_in_an_adoption_keeps_what_the_project_wrote_before_and_after() {
    let fixture = closable("setup-close-adoption");
    let own_entry = "docs/backlog/own-entry.md";
    let later = "docs/plan/later/01-later.md";
    let template = [
        "README.md",
        "CONTRIBUTING.md",
        "nuc.toml",
        "TEMPLATE-SETUP.md",
        TEMPLATE_TICKET,
        TEMPLATE_ENTRY,
    ];
    let saved: Vec<(&str, Vec<u8>)> = template
        .iter()
        .map(|path| {
            (
                *path,
                std::fs::read(fixture.root().join(path)).expect("a file"),
            )
        })
        .collect();
    for path in template {
        std::fs::remove_file(fixture.root().join(path)).expect("removed for the first commit");
    }
    fixture
        .write(OWN_TICKET, "# Ticket: the project's\n")
        .write(own_entry, "# Ticket: the project's\n")
        .commit("project");
    for (path, bytes) in saved {
        std::fs::write(fixture.root().join(path), bytes).expect("written back");
    }
    fixture.commit("adoption");
    fixture
        .write(later, "# Ticket: the project's\n")
        .commit("later");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "The template's plan and backlog, under docs/plan/ and docs/backlog/:
  removed: docs/backlog/the-templates-entry.md
  removed: docs/plan/template-work/01-the-templates.md
  kept: docs/backlog/own-entry.md
  kept: docs/plan/later/01-later.md
  kept: docs/plan/own/01-the-projects.md
Template setup closed. Run the checks: the rule docs/template-identity names what the setup left open.
The GitHub adapter's part of the setup closed.
"
    );
    assert_eq!(
        worktree(&fixture),
        closed_tree(&[OWN_TICKET, own_entry, later])
    );
}

// The core's case 3 and the adapter's: on a README that carries the template's title, and on a
// copy no commit holds, or whose commits hold no setup file, the close exits 2 with the script's
// words and its key, and changes nothing. The core's part refuses each before the adapter's part
// writes: the issue template for findings stays, though the adapter's script refused no commit.
#[test]
fn close_refuses_the_template_s_title_and_a_copy_no_commit_holds() {
    let title = closable("setup-close-title");
    title.write(
        "README.md",
        &CLOSE_README.replace(
            "# Fixture\n",
            "# NUC — an Agentic, Specification-Oriented Starter Template\n",
        ),
    );
    title.commit("template");
    let uncommitted = closable("setup-close-uncommitted");
    let unheld = closable("setup-close-unheld");
    std::fs::remove_file(unheld.root().join("TEMPLATE-SETUP.md")).expect("the setup file");
    unheld.commit("without the setup file");
    unheld.write("TEMPLATE-SETUP.md", "# Template setup\n");
    let commit = "nuc: no commit holds the copy of the template — commit it first, so the close \
                  can tell the template's plan and backlog from the project's. \
                  [setup/close:commit]\n";
    for (fixture, want) in [
        (
            &title,
            "nuc: the README still carries the template's title — close the setup after step 1. \
             [setup/close:title]\n",
        ),
        (&uncommitted, commit),
        (&unheld, commit),
    ] {
        let before = worktree(fixture);
        let output = unchanged(fixture, &["--close"]);
        assert_eq!(code(&output), Some(2), "{}", stderr(&output));
        assert_eq!(stderr(&output), want);
        assert_eq!(stdout(&output), "");
        assert_eq!(worktree(fixture), before, "the directories stay");
    }
}

// A path the close would read or remove that resolves outside the repository refuses the close,
// naming it, and nothing is changed, inside the repository or outside it (Q-12): a ticket of the
// template's that links outside, the skill below a directory that does, the README, the
// adapter's issue template for findings below a directory that does, the budget list, and the
// directory of the budget ADR, whose presence the close reads (API-setup-close-removes-budget-list
// §8).
/// Verifies: Q-12, API-setup-close-removes-budget-list
#[cfg(unix)]
#[test]
fn close_refuses_a_path_that_resolves_outside_the_repository_naming_it() {
    for (case, named) in [
        ("ticket", TEMPLATE_TICKET),
        ("skill", ".agents/skills/setup-project"),
        ("readme", "README.md"),
        ("adapter", FINDING_FORM),
        ("setup", "TEMPLATE-SETUP.md"),
        ("pointer", ".claude/skills/setup-project"),
        ("budget", "docs/budget.txt"),
        ("adr", "docs/adr"),
    ] {
        let fixture = closable(&format!("setup-close-outside-{case}"));
        fixture.commit("template");
        let outside = fixture.beside("outside");
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(outside.join("skills/setup-project")).expect("outside");
        std::fs::write(outside.join("file.md"), CLOSE_README).expect("outside");
        std::fs::write(outside.join("skills/setup-project/SKILL.md"), "# Setup\n")
            .expect("outside");
        std::fs::write(outside.join("template-finding.md"), "## What\n").expect("outside");
        let link = |path: &str, target: std::path::PathBuf| {
            let at = fixture.root().join(path);
            match std::fs::symlink_metadata(&at) {
                Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(&at).expect("removed"),
                Ok(_) => std::fs::remove_file(&at).expect("removed"),
                Err(_) => {}
            }
            std::os::unix::fs::symlink(target, at).expect("the link");
        };
        match case {
            "ticket" => link(TEMPLATE_TICKET, outside.join("file.md")),
            "skill" => link(".agents", outside.clone()),
            "adapter" => link(".github/ISSUE_TEMPLATE", outside.clone()),
            "setup" => link("TEMPLATE-SETUP.md", outside.join("file.md")),
            "pointer" => link(
                ".claude/skills/setup-project",
                outside.join("skills/setup-project"),
            ),
            "budget" => link("docs/budget.txt", outside.join("file.md")),
            "adr" => link("docs/adr", outside.clone()),
            _ => link("README.md", outside.join("file.md")),
        }
        let before_outside = support::snapshot(&outside);
        let before = worktree(&fixture);
        let output = unchanged(&fixture, &["--close"]);
        let after_outside = support::snapshot(&outside);
        let _ = std::fs::remove_dir_all(&outside);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{case}: {err}");
        assert_eq!(stdout(&output), "", "{case}");
        assert!(
            err.starts_with(&format!("nuc: {named}: resolves outside the repository"))
                && err.trim_end().ends_with("[setup/close:outside]"),
            "{case}: {err}"
        );
        assert_eq!(worktree(&fixture), before, "{case}");
        assert_eq!(after_outside, before_outside, "{case}");
    }
}

// A write of the plan that fails once the close has written refuses it, `write`, and names what
// it wrote before and what is left, and restores nothing: here a directory of the template's plan
// the user may not write to. The budget list, removed after the skill where no budget ADR stands,
// is among what is left (API-setup-close-removes-budget-list).
#[cfg(unix)]
#[test]
fn a_write_that_fails_refuses_the_close_and_names_what_was_written() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = closable("setup-close-write");
    fixture.commit("template");
    let dir = fixture.root().join("docs/plan/template-work");
    let mode = std::fs::metadata(&dir).expect("a directory").permissions();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).expect("chmod");
    // Where the user writes the directory all the same, as root does, the case decides nothing.
    let probe = dir.join("probe");
    if std::fs::write(&probe, "").is_ok() {
        std::fs::remove_file(&probe).expect("the probe is removed");
        std::fs::set_permissions(&dir, mode).expect("chmod");
        return;
    }
    let output = setup(&fixture, &["--close"]);
    std::fs::set_permissions(&dir, mode).expect("chmod");
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert_eq!(stdout(&output), "");
    assert!(
        err.starts_with(&format!("nuc: {TEMPLATE_TICKET}: "))
            && err.contains(&format!(
                "; written before it: TEMPLATE-SETUP.md, README.md, CONTRIBUTING.md, nuc.toml, \
                 {TEMPLATE_ENTRY}; left: {TEMPLATE_TICKET}, docs/plan/template-work, docs/plan, \
                 docs/backlog, .agents/skills/setup-project, .claude/skills/setup-project, \
                 docs/budget.txt, {FINDING_FORM};"
            ))
            && err.trim_end().ends_with("[setup/close:write]"),
        "{err}"
    );
    assert!(!fixture.root().join("TEMPLATE-SETUP.md").exists());
    assert!(fixture.root().join(TEMPLATE_TICKET).exists());
}

// A link at a path of the template's plan whose target outside the repository is missing is not
// there for the script's '-e': the close leaves the link, refuses nothing, and makes nothing
// outside.
#[cfg(unix)]
#[test]
fn close_leaves_a_dangling_link_as_the_script_s_test_did_and_touches_nothing_outside() {
    let fixture = closable("setup-close-dangling");
    fixture.commit("template");
    let outside = fixture.beside("outside-dangling");
    let _ = std::fs::remove_dir_all(&outside);
    std::fs::create_dir_all(&outside).expect("outside");
    let ticket = fixture.root().join(TEMPLATE_TICKET);
    std::fs::remove_file(&ticket).expect("removed");
    std::os::unix::fs::symlink(outside.join("gone.md"), &ticket).expect("the link");
    let output = setup(&fixture, &["--close"]);
    let made = std::fs::read_dir(&outside).expect("outside").count();
    let _ = std::fs::remove_dir_all(&outside);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(made, 0);
    assert!(std::fs::symlink_metadata(&ticket).is_ok_and(|meta| meta.is_symlink()));
    assert!(!fixture.root().join("TEMPLATE-SETUP.md").exists());
}

// The files the close keeps are named in the order of their bytes, an upper case letter before a
// lower case one, whatever the locale (API-setup-close-removes-budget-list §12).
#[test]
fn close_names_the_kept_files_in_the_order_of_their_bytes() {
    let fixture = closable("setup-close-kept-order");
    fixture.commit("template");
    fixture
        .write("docs/plan/own/a.md", "# a\n")
        .write("docs/plan/own/B.md", "# B\n");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    let upper = out.find("  kept: docs/plan/own/B.md\n").expect("B kept");
    let lower = out.find("  kept: docs/plan/own/a.md\n").expect("a kept");
    assert!(upper < lower, "{out}");
}

// A file where the skill or its pointer stood, which the script's 'rm -rf' removed, is removed.
#[test]
fn close_removes_a_file_that_stands_where_the_skill_stood() {
    let fixture = closable("setup-close-skill-file");
    let pointer = fixture.root().join(".claude/skills/setup-project");
    match std::fs::symlink_metadata(&pointer) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(&pointer).expect("removed"),
        Ok(_) => std::fs::remove_file(&pointer).expect("removed"),
        Err(_) => {}
    }
    fixture.write(".claude/skills/setup-project", "a file\n");
    fixture.commit("template");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(std::fs::symlink_metadata(&pointer).is_err());
}

// A directory that stands at a path of the template's plan the commit added stays, and the close
// names no removal of it (API-setup-close-removes-budget-list §9).
#[test]
fn close_leaves_a_directory_at_a_path_of_the_template_s_plan_unnamed() {
    let fixture = closable("setup-close-plan-dir");
    fixture.commit("template");
    std::fs::remove_file(fixture.root().join(TEMPLATE_TICKET)).expect("the ticket");
    fixture.write(&format!("{TEMPLATE_TICKET}/in.md"), "# In\n");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        !out.lines().any(|line| line.ends_with(TEMPLATE_TICKET)),
        "{out}"
    );
    assert!(
        fixture
            .root()
            .join(format!("{TEMPLATE_TICKET}/in.md"))
            .is_file()
    );
}

// A path already standing where the close writes the file beside an edited one is no file of the
// close's: the close neither writes through it nor removes it, and refuses before its first write,
// naming it. Here a link
// there leads outside the repository, whose target keeps its bytes and its mode (Q-8, Q-12).
#[cfg(unix)]
#[test]
fn close_writes_through_no_path_that_stands_beside_an_edited_file() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = closable("setup-close-beside");
    let outside = fixture.beside("outside-beside");
    let _ = std::fs::remove_dir_all(&outside);
    std::fs::create_dir_all(&outside).expect("outside");
    let victim = outside.join("victim");
    std::fs::write(&victim, "outside\n").expect("the outside file");
    std::fs::set_permissions(&victim, std::fs::Permissions::from_mode(0o600)).expect("chmod");
    std::os::unix::fs::symlink(&victim, fixture.root().join("README.md.nuc-tmp")).expect("link");
    fixture.commit("template");
    let output = setup(&fixture, &["--close"]);
    let bytes = std::fs::read_to_string(&victim).expect("the outside file");
    let mode = std::fs::metadata(&victim)
        .expect("the outside file")
        .permissions()
        .mode();
    let _ = std::fs::remove_dir_all(&outside);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.starts_with("nuc: README.md.nuc-tmp: stands beside README.md"),
        "{err}"
    );
    assert!(err.trim_end().ends_with("[setup/close:write]"), "{err}");
    assert!(fixture.root().join("TEMPLATE-SETUP.md").is_file());
    assert_eq!(bytes, "outside\n");
    assert_eq!(mode & 0o777, 0o600);
    let link = fixture.root().join("README.md.nuc-tmp");
    assert!(std::fs::symlink_metadata(&link).is_ok_and(|meta| meta.is_symlink()));
    let readme = std::fs::symlink_metadata(fixture.root().join("README.md")).expect("the README");
    assert!(readme.is_file());
}

// A file the close edits is written beside it and renamed over it, keeping its mode: a hard link
// to it from outside the repository keeps its bytes (Q-8), and a write that fails leaves the file
// as it was and names it as left. Here a directory stands where the file beside the README goes.
#[cfg(unix)]
#[test]
fn an_edited_file_is_replaced_keeping_its_mode_and_left_whole_where_its_write_fails() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = closable("setup-close-replace");
    let readme = fixture.root().join("README.md");
    std::fs::set_permissions(&readme, std::fs::Permissions::from_mode(0o640)).expect("chmod");
    fixture.commit("template");
    let outside = fixture.beside("outside-link");
    let _ = std::fs::remove_file(&outside);
    std::fs::hard_link(&readme, &outside).expect("the hard link");
    let output = setup(&fixture, &["--close"]);
    let kept = std::fs::read_to_string(&outside).expect("the outside file");
    let _ = std::fs::remove_file(&outside);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(kept, CLOSE_README);
    assert_eq!(
        std::fs::read_to_string(&readme).expect("the README"),
        CLOSED_README
    );
    let mode = std::fs::metadata(&readme)
        .expect("the README")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o640);

    let fixture = closable("setup-close-unwritten");
    fixture.commit("template");
    std::fs::create_dir_all(fixture.root().join("README.md.nuc-tmp/in")).expect("the directory");
    let output = setup(&fixture, &["--close"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.starts_with("nuc: README.md.nuc-tmp: stands beside README.md")
            && err.trim_end().ends_with("[setup/close:write]"),
        "{err}"
    );
    assert!(fixture.root().join("TEMPLATE-SETUP.md").is_file());
    let readme = std::fs::read_to_string(fixture.root().join("README.md")).expect("the README");
    assert_eq!(readme, CLOSE_README);
}

// A name under docs/plan/ that is no UTF-8, which the script's find printed as bytes, is not
// decided: the close exits 2 and changes nothing. A file system that refuses such a name, as
// APFS does, decides nothing here.
#[cfg(unix)]
#[test]
fn close_refuses_a_name_of_no_utf_8_under_the_plan() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = closable("setup-close-bytes");
    fixture.commit("template");
    let name = std::ffi::OsStr::from_bytes(b"own-\xff.md");
    if std::fs::write(fixture.root().join("docs/plan").join(name), "x\n").is_err() {
        return;
    }
    let output = unchanged(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("no UTF-8"), "{}", stderr(&output));
}

/// The template's budget list, and its budget ADR, whose file in the tree keeps the list.
const BUDGET_LIST: &str = "docs/budget.txt";
fn budget_adr() -> String {
    format!(
        "docs/adr/{}.md",
        support::cat_id("NUC", "rule-text-is-budgeted")
    )
}

// On a tree without the budget ADR, the close removes the budget list as the last step of the
// core's part, and its output and the rest of the tree stay as on a tree without the list.
/// Verifies: API-setup-close-removes-budget-list
#[test]
fn close_removes_the_budget_list_where_no_budget_adr_stands() {
    let fixture = closable("setup-close-budget");
    fixture.write(BUDGET_LIST, "AGENTS.md 100\n");
    fixture.commit("template");
    fixture.write(OWN_TICKET, "# Ticket: the project's\n");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), CLOSED);
    assert_eq!(stderr(&output), "");
    assert_eq!(worktree(&fixture), closed_tree(&[OWN_TICKET]));
}

// A tree whose NUC- files still hold the budget ADR is before the cut, and keeps the list; so
// does one with a link there, read without following it, a dangling one included.
/// Verifies: API-setup-close-removes-budget-list
#[test]
fn close_keeps_the_budget_list_where_the_budget_adr_stands() {
    for linked in [false, true] {
        if linked && !cfg!(unix) {
            continue;
        }
        let fixture = closable(&format!("setup-close-budget-kept-{linked}"));
        fixture.write(BUDGET_LIST, "AGENTS.md 100\n");
        if linked {
            std::fs::create_dir_all(fixture.root().join("docs/adr")).expect("the directory");
            #[cfg(unix)]
            std::os::unix::fs::symlink("gone.md", fixture.root().join(budget_adr()))
                .expect("the link");
        } else {
            fixture.write(&budget_adr(), "# The budget\n");
        }
        fixture.commit("template");
        let output = setup(&fixture, &["--close"]);
        assert_eq!(code(&output), Some(0), "{linked}: {}", stderr(&output));
        assert_eq!(
            stdout(&output),
            CLOSED.replace(&format!("  kept: {OWN_TICKET}\n"), "")
        );
        assert_eq!(read(&fixture, BUDGET_LIST), "AGENTS.md 100\n", "{linked}");
        assert!(!fixture.root().join("TEMPLATE-SETUP.md").exists());
    }
}

// A link at the budget list is removed, as the setup file is, and its target stays.
/// Verifies: API-setup-close-removes-budget-list
#[cfg(unix)]
#[test]
fn close_removes_a_link_at_the_budget_list_and_keeps_its_target() {
    let fixture = closable("setup-close-budget-link");
    fixture.write("docs/counts.txt", "AGENTS.md 100\n");
    std::os::unix::fs::symlink("counts.txt", fixture.root().join(BUDGET_LIST)).expect("the link");
    fixture.commit("template");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(std::fs::symlink_metadata(fixture.root().join(BUDGET_LIST)).is_err());
    assert_eq!(read(&fixture, "docs/counts.txt"), "AGENTS.md 100\n");
}

// A directory at the budget list stays, and no line names it.
/// Verifies: API-setup-close-removes-budget-list
#[test]
fn close_leaves_a_directory_at_the_budget_list_unnamed() {
    let fixture = closable("setup-close-budget-dir");
    fixture.write(&format!("{BUDGET_LIST}/in.txt"), "in\n");
    fixture.commit("template");
    let output = setup(&fixture, &["--close"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        CLOSED.replace(&format!("  kept: {OWN_TICKET}\n"), "")
    );
    assert!(
        fixture
            .root()
            .join(format!("{BUDGET_LIST}/in.txt"))
            .is_file()
    );
}

// --open lists nothing on the budget list: it prints the same lines on a tree with the list as on
// one without it.
/// Verifies: API-setup-close-removes-budget-list
#[test]
fn open_prints_the_same_lines_with_the_budget_list() {
    let fixture = in_setup("setup-open-budget");
    let without = unchanged(&fixture, &["--open"]);
    fixture
        .write(BUDGET_LIST, "AGENTS.md 100\n")
        .commit("the list");
    let with = unchanged(&fixture, &["--open"]);
    assert_eq!(code(&with), code(&without), "{}", stderr(&with));
    assert_eq!(stdout(&with), stdout(&without));
}

/// The text of the file at `path` in the fixture.
fn read(fixture: &Fixture, path: &str) -> String {
    std::fs::read_to_string(fixture.root().join(path)).expect("a file")
}

// The five template-level cases of the deleted self-tests of the template's two setup scripts,
// which no check holds since v0.19.0 deleted them with the scripts. Each runs on the copy of the
// tag v0.19.0 (`support::template`), as the self-tests ran on the template's own tree, and names
// its case in each failure; each test also breaks the copy once and sees the case fail. They cite
// no `NUC-` ADR: the `NUC-` ADRs this repository's markers cite are those `nuc` counts as tested
// on a derived tree (`CITED_BY_NUC`), and a new one would change what `traceability/coverage`
// reports there.

/// The cases, as the self-tests of v0.18.0 numbered them.
const CORE_3: &str = "core case 3";
const CORE_4: &str = "core case 4";
#[cfg(unix)]
const CORE_5: &str = "core case 5";
const ADAPTER_4: &str = "adapter case 4";
const ADAPTER_5: &str = "adapter case 5";

/// The setup file of the template.
const SETUP_FILE: &str = "TEMPLATE-SETUP.md";

/// A pattern of the self-tests, `^` and `$` at each line.
fn re(pattern: &str) -> regex::Regex {
    regex::Regex::new(&format!("(?m){pattern}")).expect("a pattern")
}

/// Fails with every failure, each naming its case, where there is one.
fn holds(failures: &[String]) {
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Fails unless the case fails on the broken copy, and each failure names it.
fn breaks(case: &str, failures: &[String]) {
    assert!(!failures.is_empty(), "{case} holds on the broken copy");
    for failure in failures {
        assert!(failure.starts_with(case), "{failure}");
    }
}

/// The paths git lists in the fixture, tracked and new ones it does not ignore, as the self-tests
/// listed the tree.
fn listed(fixture: &Fixture, under: &[&str]) -> Vec<String> {
    let mut args = vec![
        "ls-files",
        "--cached",
        "--others",
        "--exclude-standard",
        "--",
    ];
    args.extend_from_slice(under);
    stdout(&fixture.git(&args))
        .lines()
        .map(str::to_owned)
        .collect()
}

// Core case 3, its end: the setup file says, in its opening paragraph, that the close removes the
// template's files under docs/plan/ and docs/backlog/.
fn core_case_3(fixture: &Fixture) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(fixture.root().join(SETUP_FILE)) else {
        return vec![format!("{CORE_3}: the copy has no {SETUP_FILE}")];
    };
    // The lines after the title and its blank line, up to the next blank one.
    let opening: Vec<&str> = text
        .lines()
        .skip(2)
        .take_while(|line| !line.is_empty())
        .collect();
    let opening = opening.join("\n");
    if opening.contains("docs/plan/") && opening.contains("docs/backlog/") {
        Vec::new()
    } else {
        vec![format!(
            "{CORE_3}: the opening paragraph of {SETUP_FILE} does not name the plan and backlog"
        )]
    }
}

/// The 'Use this template' copy of v0.19.0.
#[test]
fn core_case_3_the_setup_file_names_the_plan_and_the_backlog_it_closes() {
    holds(&core_case_3(&support::template::v0_19_0("case-core-3")));
    let broken = support::template::v0_19_0("case-core-3-broken");
    let text = read(&broken, SETUP_FILE);
    let (opening, rest) = text
        .split_once("\n\n## ")
        .expect("a section after the opening");
    broken.write(
        SETUP_FILE,
        &format!(
            "{}\n\n## {rest}",
            opening.replace("docs/backlog/", "the backlog")
        ),
    );
    breaks(CORE_3, &core_case_3(&broken));
}

/// What marks a placeholder of the scaffold, and the files that may carry one: both the
/// template's own, as core case 4 of the self-test named them.
const TOKENS: &str = concat!(
    r"<Project Name>|TODO: add a |^- \*\*<[A-Z][a-z]+>\*\*|@owner$|\*\*NUC\*\*|NUC DevContainer",
    r"|^## Why NUC$|^Describe what this project|^TODO — show",
);
const SCAFFOLD: &str = concat!(
    r"^(README|CONTRIBUTING|SECURITY|CODE_OF_CONDUCT|AGENTS)\.md$|^LICENSE$|^docs/[A-Z]+\.md$",
    r"|^\.github/CODEOWNERS$|^\.devcontainer/devcontainer\.json$",
);

/// Every file of the scaffold that still carries a placeholder.
fn scaffold_tokens(fixture: &Fixture) -> Vec<String> {
    let (tokens, scaffold) = (re(TOKENS), re(SCAFFOLD));
    listed(fixture, &[])
        .into_iter()
        .filter(|path| scaffold.is_match(path))
        .filter(|path| {
            std::fs::read_to_string(fixture.root().join(path))
                .is_ok_and(|text| tokens.is_match(&text))
        })
        .collect()
}

/// Whether `text` holds `datum` with no ASCII letter, digit, `-`, or `_` on either side, as the
/// self-tests' `table_datum` read a field.
fn holds_datum(text: &str, datum: &str) -> bool {
    let word =
        |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    text.match_indices(datum).any(|(at, _)| {
        !word(text[..at].chars().next_back()) && !word(text[at + datum.len()..].chars().next())
    })
}

// Core case 4: the setup file deleted and nothing else done, each file of the scaffold that carries
// a placeholder is named by a finding of a `<area>/template-identity` rule, as a datum before its
// key, so a placeholder added to a file no rule reads fails.
fn core_case_4(fixture: &Fixture) -> Vec<String> {
    let carrying = scaffold_tokens(fixture);
    let _ = std::fs::remove_file(fixture.root().join(SETUP_FILE));
    fixture.git(&["add", "-A"]);
    let output = fixture.nuc(&["check"]);
    let finding = re(r"^(.*)\[[a-z]+/template-identity:[a-z]+\]$");
    let found = stdout(&output);
    carrying
        .into_iter()
        .filter(|path| {
            !finding
                .captures_iter(&found)
                .any(|line| holds_datum(&line[1], path))
        })
        .map(|path| {
            format!(
                "{CORE_4}: {path} carries a placeholder of the scaffold, and no template-identity \
                 rule names it"
            )
        })
        .collect()
}

#[test]
fn core_case_4_each_placeholder_is_read_by_a_template_identity_rule() {
    let fixture = support::template::v0_19_0("case-core-4");
    assert!(
        scaffold_tokens(&fixture).len() > 1,
        "the copy carries the scaffold's placeholders"
    );
    holds(&core_case_4(&fixture));
    let broken = support::template::v0_19_0("case-core-4-broken");
    let agents = read(&broken, "AGENTS.md");
    broken.write("AGENTS.md", &format!("{agents}\nAsk @owner\n"));
    breaks(CORE_4, &core_case_4(&broken));
}

/// The file at `path` edited by `change`, where it exists; it keeps its mode.
#[cfg(unix)]
fn edit(fixture: &Fixture, path: &str, change: impl FnOnce(&str) -> String) {
    if let Ok(text) = std::fs::read_to_string(fixture.root().join(path)) {
        std::fs::write(fixture.root().join(path), change(&text)).expect("the edit is written");
    }
}

/// `text` with each match of `pattern` replaced by `with`, as the self-tests' `sed s/…/…/`.
#[cfg(unix)]
fn sub(text: &str, pattern: &str, with: &str) -> String {
    re(pattern).replace_all(text, with).into_owned()
}

/// `text` without the lines from one that matches `start` to the next that matches `end`, that
/// one kept where `keep_end`, as `sed '/start/,/end/d'` and `sed '/start/,/end/{/end/!d;}'`; an
/// `end` that never matches deletes to the end.
#[cfg(unix)]
fn delete_range(text: &str, start: &str, end: &str, keep_end: bool) -> String {
    let (start, end) = (re(start), re(end));
    let mut out = String::new();
    let mut inside = false;
    for line in text.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if inside {
            if end.is_match(bare) {
                inside = false;
                if keep_end {
                    out.push_str(line);
                }
            }
        } else if start.is_match(bare) {
            inside = true;
        } else {
            out.push_str(line);
        }
    }
    out
}

/// Whether an accepted ADR of the fixture fills `role`: the header fields above its first section,
/// as `docs/template-identity` reads them.
#[cfg(unix)]
fn role_filled(fixture: &Fixture, role: &str) -> bool {
    listed(fixture, &["docs/adr"]).iter().any(|path| {
        let Some(text) = path.ends_with(".md").then(|| read(fixture, path)) else {
            return false;
        };
        let header: Vec<&str> = text.lines().take_while(|l| !l.starts_with("## ")).collect();
        let roled = header.iter().any(|line| {
            line.strip_prefix("- **Role:**")
                .is_some_and(|value| value.trim() == role)
        });
        let accepted = header
            .iter()
            .any(|line| re(r"^- \*\*Status:\*\*[ \t]*🟢").is_match(line));
        roled && accepted
    })
}

/// An accepted ADR of the fixture that fills `role`, with its row in the Binding table of the
/// index, as step 4 asks for the harness and the toolchain.
#[cfg(unix)]
fn role_adr(fixture: &Fixture, id: &str, role: &str) {
    fixture.write(
        &format!("docs/adr/{id}.md"),
        &format!(
            "# {id}: The {role}\n\n- **Status:** 🟢 accepted\n- **Role:** {role}\n\
             - **Applies to:** the {role}\n\n## Enforcement\n\n\
             **Not mechanically decidable:** the fixture.\n"
        ),
    );
    let row = format!("| [{id}]({id}.md) | The {role} | the {role} | 🟢 accepted |\n");
    edit(fixture, "docs/adr/README.md", |text| {
        let mut out = String::new();
        let (mut binding, mut done) = (false, false);
        for line in text.split_inclusive('\n') {
            let bare = line.trim_end_matches('\n');
            binding |= bare.starts_with("### Binding");
            if binding && !done && bare == "None yet." {
                out.push_str("| ADR | Title | Applies to | Status |\n");
                out.push_str("|-----|-------|------------|--------|\n");
                out.push_str(&row);
                done = true;
                continue;
            }
            out.push_str(line);
            if binding && !done && bare.starts_with("|-----") {
                out.push_str(&row);
                done = true;
            }
        }
        out
    });
}

/// Step 1 after the close: the rest of the project's identity, the README's, the Dev Container's,
/// the licence's, the code owners', and the contacts'.
#[cfg(unix)]
fn step_1_identity(fixture: &Fixture) {
    edit(fixture, "README.md", |t| {
        let t = sub(
            t,
            r"^\*\*NUC\*\* is named after.*",
            "**Fixture** answers questions.",
        );
        let t = delete_range(&t, r"^## Why NUC$", r"^## Overview$", true);
        sub(&t, r"^\[!\[.*hivevm/nuc.*\n", "")
    });
    edit(fixture, ".devcontainer/devcontainer.json", |t| {
        t.replace(r#""name": "NUC DevContainer""#, r#""name": "Fixture""#)
    });
    edit(fixture, "LICENSE", |t| {
        sub(t, r"^(Copyright .*) Maintainer$", "$1 Fixture Owner")
    });
    edit(fixture, ".github/CODEOWNERS", |t| {
        let t = sub(t, r"^# (/docs/[^ ]*) @owner$", "$1 @fixture");
        delete_range(
            &t,
            r"^# TODO: add a code owner",
            r"^# would enforce nothing",
            false,
        )
    });
    edit(fixture, "SECURITY.md", |t| {
        t.replace(
            "<!-- TODO: add a security contact address -->",
            "security@example.invalid",
        )
    });
    edit(fixture, "CODE_OF_CONDUCT.md", |t| {
        sub(
            t,
            r"<!-- TODO: add a contact address[^>]*-->",
            "conduct@example.invalid",
        )
    });
}

/// Step 3: the project idea, and the documents of docs/ named and without scaffold entries.
#[cfg(unix)]
fn step_3_documents(fixture: &Fixture) {
    for doc in ["SPECIFICATION", "ARCHITECTURE", "GLOSSARY", "CONVENTIONS"] {
        edit(fixture, &format!("docs/{doc}.md"), |t| {
            let (first, rest) = t.split_once('\n').unwrap_or((t, ""));
            format!("{}\n{rest}", first.replacen("<Project Name>", "Fixture", 1))
        });
    }
    edit(fixture, "docs/SPECIFICATION.md", |t| {
        let t = sub(
            t,
            r"\*\*(G-[0-9]*)\*\* — …$",
            "**$1** — When asked, the system shall answer.",
        );
        sub(&t, r"<Quality, e\.g\. [^>]*>", "Simplicity")
    });
    edit(fixture, "docs/ARCHITECTURE.md", |t| {
        delete_range(t, r"^- \*\*<Part>\*\*", r"^$", false)
    });
    edit(fixture, "docs/GLOSSARY.md", |t| {
        delete_range(t, r"^- \*\*<Term>\*\*", r"\A\z", false)
    });
    edit(fixture, "docs/CONVENTIONS.md", |t| {
        sub(t, r"^- \*\*<Convention>\*\*.*\n", "")
    });
}

/// The setup's steps done in the copy as an agent does them from their wording, and the setup
/// closed by `nuc setup --close` once step 1 named the project and the copy is committed, as
/// `Use this template` commits it; the failures of the close. An edit that finds nothing to
/// change does nothing.
#[cfg(unix)]
fn setup_steps(fixture: &Fixture, case: &str) -> Vec<String> {
    let mut failures = Vec::new();
    // Step 1: the project's identity, its title first, since the close refuses before it.
    edit(fixture, "README.md", |t| {
        sub(t, r"^# NUC — .*", "# Fixture")
    });
    fixture.commit("template");
    let output = setup(fixture, &["--close"]);
    if code(&output) != Some(0) {
        failures.push(format!(
            "{case}: the close of the setup exits {:?}: {}",
            code(&output),
            stderr(&output)
        ));
    }
    step_1_identity(fixture);
    step_3_documents(fixture);
    // Step 4: an accepted ADR for each role, harness and toolchain, but where one fills it already.
    for role in ["harness", "toolchain"] {
        if !role_filled(fixture, role) {
            role_adr(
                fixture,
                &support::cat_id("OPS", &format!("fixture-{role}")),
                role,
            );
        }
    }
    // Step 5: the README's Overview and Usage, and "none" where there is nothing to run.
    edit(fixture, "README.md", |t| {
        let mut t = sub(
            t,
            r"^Describe what this project does.*",
            "Fixture answers questions.",
        );
        t = sub(&t, r"^TODO — show a minimal example.*", "Run fixture ask.");
        for field in ["Build", "Test", "Lint", "Run"] {
            t = sub(
                &t,
                &format!(r"^- \*\*{field}:\*\* TODO.*"),
                &format!("- **{field}:** none"),
            );
        }
        t
    });
    // Step 7: the project's first part at the top level, named in the Project Layout once.
    fixture.write("src/fixture.sh", "#!/usr/bin/env bash\necho fixture\n");
    edit(fixture, "CONTRIBUTING.md", |t| {
        if re(r"^src/ ").is_match(t) {
            return t.to_owned();
        }
        let mut out = String::new();
        let mut done = false;
        for line in t.split_inclusive('\n') {
            out.push_str(line);
            if !done && line.starts_with("README.md ") {
                out.push_str("src/                  # the fixture's code\n");
                done = true;
            }
        }
        out
    });
    fixture.git(&["add", "-A"]);
    failures
}

/// The failures of `nuc gate` in the fixture once its setup is closed, its output's findings and
/// failed checks among them.
#[cfg(unix)]
fn gate_fails(fixture: &Fixture, case: &str) -> Vec<String> {
    if fixture.root().join(SETUP_FILE).exists() {
        return vec![format!(
            "{case}: the setup is not closed, so nuc gate does not run"
        )];
    }
    let output = fixture.nuc(&["gate"]);
    if code(&output) == Some(0) {
        return Vec::new();
    }
    let shown = re(r"\]$|FAIL|^  - ");
    let lines: Vec<String> = format!("{}{}", stdout(&output), stderr(&output))
        .lines()
        .filter(|line| shown.is_match(line))
        .map(|line| format!("    {line}"))
        .collect();
    vec![format!(
        "{case}: nuc gate exits {:?}\n{}",
        code(&output),
        lines.join("\n")
    )]
}

// Core case 5: every step done by edits that follow the steps' wording, and the setup closed by
// `nuc setup --close`: the close exits 0, no placeholder is left, and `nuc gate` passes. v0.19.0
// declares no [[check]] table, so the gate runs the list and the sensors alone.
#[cfg(unix)]
fn core_case_5(fixture: &Fixture) -> Vec<String> {
    let case = format!("{CORE_5} (every step done)");
    let mut failures = setup_steps(fixture, &case);
    let left = scaffold_tokens(fixture);
    if !left.is_empty() {
        failures.push(format!(
            "{case}: placeholders no step of the setup replaces, in: {}",
            left.join(" ")
        ));
    }
    failures.extend(gate_fails(fixture, &case));
    failures
}

#[cfg(unix)]
#[test]
fn core_case_5_every_step_done_and_the_gate_green() {
    assert!(
        !support::template::file("nuc.toml")
            .lines()
            .any(|line| line == "[[check]]"),
        "v0.19.0 declares no check"
    );
    holds(&core_case_5(&support::template::v0_19_0("case-core-5")));
    let broken = support::template::v0_19_0("case-core-5-broken");
    let spec = read(&broken, "docs/SPECIFICATION.md");
    broken.write(
        "docs/SPECIFICATION.md",
        &format!("{spec}\nThe <Project Name> answers.\n"),
    );
    breaks(CORE_5, &core_case_5(&broken));
}

// Core case 5, partway through the setup: a copy whose own accepted ADR fills the harness role
// already gets no second one, since a second fails as several, and the gate passes.
#[cfg(unix)]
#[test]
fn core_case_5_partway_with_a_harness_adr_of_the_copy_s_own() {
    let case = format!("{CORE_5} (partway, with a harness ADR of the copy's own)");
    let fixture = support::template::v0_19_0("case-core-5-partway");
    role_adr(&fixture, &support::cat_id("OPS", "own-harness"), "harness");
    let mut failures = setup_steps(&fixture, &case);
    let second = support::cat_id("OPS", "fixture-harness");
    if fixture
        .root()
        .join(format!("docs/adr/{second}.md"))
        .exists()
    {
        failures.push(format!(
            "{case}: the steps add a second harness ADR beside the copy's own"
        ));
    }
    failures.extend(gate_fails(&fixture, &case));
    holds(&failures);
}

// Core case 5 on the path of 'A small project' without a Dev Container: .devcontainer/ deleted and
// the rest of what the container brings removed as the path lists it, nothing superseded. The
// rules devcontainer/ stay on and pass.
#[cfg(unix)]
#[test]
fn core_case_5_without_a_dev_container() {
    let case = format!("{CORE_5} (the path without a Dev Container)");
    let fixture = support::template::v0_19_0("case-core-5-no-container");
    let mut failures = setup_steps(&fixture, &case);
    std::fs::remove_dir_all(fixture.root().join(".devcontainer")).expect("removed");
    edit(&fixture, ".vscode/settings.json", |t| {
        delete_range(t, r"^  // Manage the \*host", r"^  }$", false)
    });
    edit(&fixture, ".gitignore", |t| {
        delete_range(
            t,
            r"^# Dev Container:",
            r"\(NUC-container-hides-host-daemon §3\)\.$",
            false,
        )
    });
    edit(&fixture, "CONTRIBUTING.md", |t| {
        let t = delete_range(t, r"^## Dev Container$", r"^## Coding Agents$", true);
        let t = sub(&t, r"^\.devcontainer/ .*\n", "");
        delete_range(&t, r"^This Dev Container preinstalls", r"^$", false)
    });
    edit(&fixture, "SECURITY.md", |t| {
        delete_range(
            t,
            r"^- \*\*The Dev Container has no access",
            r"^- \*\*Nothing leaves",
            true,
        )
    });
    fixture.git(&["add", "-A"]);
    failures.extend(gate_fails(&fixture, &case));
    holds(&failures);
}

/// The fields of a form: its `## ` headings.
fn fields(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.starts_with("## "))
        .collect()
}

// Adapter case 4: the fields of the issue template for findings about the template are the
// fields of the first code block of the design-revision skill's template-findings.md, which the
// skill's section on cost names; a project on another host has removed the issue template, and the
// skill alone carries the form (NUC-host-is-an-adapter §6).
fn adapter_case_4(fixture: &Fixture) -> Vec<String> {
    let mut failures = Vec::new();
    let skill = read(fixture, ".agents/skills/design-revision/SKILL.md");
    let heading = re(r"^## [0-9]+\. What the work cost and what slowed it$");
    match heading.find(&skill) {
        None => failures.push(format!(
            "{ADAPTER_4}: the design-revision skill has no section on what the work cost and what \
             slowed it"
        )),
        Some(found) => {
            let section = skill[found.end()..]
                .split("\n## ")
                .next()
                .unwrap_or_default();
            if !section.contains("(template-findings.md)") {
                failures.push(format!(
                    "{ADAPTER_4}: the design-revision skill's section on cost does not name \
                     template-findings.md"
                ));
            }
        }
    }
    let form = std::fs::read_to_string(fixture.root().join(FINDING_FORM)).unwrap_or_default();
    let form_fields = fields(&form);
    if form_fields.is_empty() {
        failures.push(format!(
            "{ADAPTER_4}: the issue template {FINDING_FORM} is missing or has no field"
        ));
    }
    let findings = read(
        fixture,
        ".agents/skills/design-revision/template-findings.md",
    );
    let block = findings
        .split("\n```")
        .nth(1)
        .and_then(|block| block.split_once('\n'))
        .map_or("", |(_, body)| body);
    let skill_fields = fields(block);
    for field in &form_fields {
        if !skill_fields.contains(field) {
            failures.push(format!(
                "{ADAPTER_4}: the design-revision skill does not carry the field of the issue \
                 template: {field}"
            ));
        }
    }
    for field in &skill_fields {
        if !form_fields.contains(field) {
            failures.push(format!(
                "{ADAPTER_4}: the design-revision skill carries a field the issue template lacks: \
                 {field}"
            ));
        }
    }
    failures
}

#[test]
fn adapter_case_4_the_form_of_a_finding_stands_in_the_skill_too() {
    holds(&adapter_case_4(&support::template::v0_19_0(
        "case-adapter-4",
    )));
    let broken = support::template::v0_19_0("case-adapter-4-broken");
    let form = read(&broken, FINDING_FORM);
    broken.write(FINDING_FORM, &format!("{form}\n## Severity\n"));
    breaks(ADAPTER_4, &adapter_case_4(&broken));
}

// Adapter case 5: a project on another host deletes the adapter by the setup file's word
// (NUC-host-is-an-adapter §6), so the setup file names each path of .github/, whole and in
// backticks: a file added to the adapter fails until the setup file says what it is.
fn adapter_case_5(fixture: &Fixture) -> Vec<String> {
    let Ok(setup_file) = std::fs::read_to_string(fixture.root().join(SETUP_FILE)) else {
        return vec![format!("{ADAPTER_5}: the copy has no {SETUP_FILE}")];
    };
    listed(fixture, &[".github"])
        .into_iter()
        .filter(|path| !setup_file.contains(&format!("`{path}`")))
        .map(|path| format!("{ADAPTER_5}: {SETUP_FILE} does not name the adapter's path {path}"))
        .collect()
}

#[test]
fn adapter_case_5_the_setup_file_names_every_path_of_the_adapter() {
    let fixture = support::template::v0_19_0("case-adapter-5");
    assert!(
        listed(&fixture, &[".github"]).len() > 1,
        "the copy has .github/"
    );
    holds(&adapter_case_5(&fixture));
    let broken = support::template::v0_19_0("case-adapter-5-broken");
    broken.write(".github/FUNDING.yml", "github: [fixture]\n");
    breaks(ADAPTER_5, &adapter_case_5(&broken));
}

/// The judgment a line of `nuc upgrade` lists done as the project does it: a file both changed
/// merged by the command the line names, the release's setup part left, since the project closed
/// its setup. A failure for a line of another key, which the test does not know how to do.
#[cfg(unix)]
fn judge(project: &Fixture, line: &str) -> Option<String> {
    if line.ends_with("[upgrade/file:setup]") {
        return None;
    }
    // The wording `merge_command` of src/upgrade.rs gives the line.
    let merge = line
        .strip_suffix("[upgrade/file:both]")
        .and_then(|rest| rest.split_once("git merge-file "))
        .and_then(|(_, rest)| rest.split_once("; it exits"))
        .and_then(|(command, _)| command.split_once(" > "));
    let Some((args, path)) = merge else {
        return Some(format!("a judgment the take-up does not do: {line}"));
    };
    let mut argv = vec!["merge-file"];
    argv.extend(args.split(' '));
    let output = project.git(&argv);
    if code(&output) != Some(0) {
        return Some(format!(
            "git {} exits {:?}: {}",
            argv.join(" "),
            code(&output),
            stderr(&output)
        ));
    }
    project.write(path, &stdout(&output));
    None
}

/// G-15 on the set-up copy of core case 5, whose gate passes: taken up by `nuc upgrade` to a
/// made-up release that follows v0.19.0 (`support::upgrade::following_v0_19_0`), the judgments it
/// lists done as the project does them, and `nuc gate` passes. The release changes the base, a
/// `NUC-` ADR and `AGENTS.md` with their blob list, a skill, an issue template, and the setup file
/// the close removed, and adds a top-level file with its row in the Project Layout of
/// CONTRIBUTING.md, which the project changed too. Until that file is merged the gate fails on the
/// unnamed file, so the judgments are what turns it green. The test knows the judgments `both` and
/// `setup` only; the made-up release asks for no other.
/// Verifies: G-15
#[cfg(unix)]
#[test]
fn the_set_up_copy_taken_up_passes_the_gate_once_the_judgments_are_done() {
    let case = "the take-up of the set-up copy";
    let template = support::upgrade::following_v0_19_0();
    let project = support::template::v0_19_0("take-up-of-core-5");
    holds(&core_case_5(&project));
    project.commit("Set up");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    support::upgrade::fetch_release(&project, &template, "v0.19.0");
    support::upgrade::fetch_release(&project, &template, "v0.20.0");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    // The take-up is written: the release line moved, and the base, the skill, and the file the
    // release adds are the release's.
    assert!(
        read(&project, "README.md").contains("- **Template release:** v0.20.0 —"),
        "the release line moves"
    );
    let taken = [
        "AGENTS.md",
        "docs/adr/NUC.blobs",
        "docs/adr/NUC-base-is-fixed.md",
        ".agents/skills/work-tickets/SKILL.md",
        support::upgrade::FOLLOWING_ADDS.0,
    ];
    for path in taken {
        let release = project.git(&["show", &format!("refs/template/v0.20.0:{path}")]);
        assert!(
            read(&project, path) == stdout(&release),
            "{path} is not the release's"
        );
    }
    project.git(&["add", "-A"]);
    assert!(
        gate_fails(&project, case)
            .concat()
            .contains("[docs/project-layout:unnamed]"),
        "before the judgments, the gate fails on the file the release adds"
    );
    let listed = stdout(&output);
    assert_eq!(listed.lines().count(), 2, "{listed}");
    let mut failures: Vec<String> = listed
        .lines()
        .filter_map(|line| judge(&project, line))
        .collect();
    project.git(&["add", "-A"]);
    failures.extend(gate_fails(&project, case));
    holds(&failures);
    let contributing = read(&project, "CONTRIBUTING.md");
    assert!(
        contributing.contains("Thank you for your interest")
            && contributing.contains("\nCHANGELOG.md          # ")
            && contributing.contains("src/                  # the fixture's code"),
        "the merge keeps both sides:\n{contributing}"
    );
}
