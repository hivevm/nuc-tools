//! The GitHub adapter's part of `nuc setup`, as the template's `.github/scripts/setup.sh` of
//! v0.18.0 did it, run after the core's part where the tree holds `.github/`
//! (API-close-always-removes-budget-list §3, NUC-host-is-an-adapter §2). Its `--open` lists step 6
//! while the setup file exists; its `--close` plans the removal of the issue template for findings
//! about the template (§7), which the shell writes after the core's plan.

use std::sync::OnceLock;

use regex::bytes::Regex;

use crate::bash::awk_lines;

use super::close::{Plan, Step};

/// The adapter's setup script, which a tree `nuc setup` runs on no longer ships.
pub const SCRIPT: &str = ".github/scripts/setup.sh";

/// The setup scripts whose presence refuses a tree, the core's and the adapter's
/// (API-close-always-removes-budget-list §2). The list stands here, as the core's part names no
/// path of the host (NUC-host-is-an-adapter §5).
pub const SCRIPTS: [&str; 2] = [super::SCRIPT, SCRIPT];

/// The self-test of the adapter's setup script, a setup part `nuc upgrade` leaves out of a tree
/// without the setup file (API-upgrade-leaves-clean-merges); `nuc setup` neither removes nor
/// refuses it.
pub const SELF_TEST: &str = ".github/scripts/test-setup.sh";

/// The workflow whose jobs step 6 reads.
pub const WORKFLOW: &str = ".github/workflows/checks.yml";

/// The README, whose commands step 6 reads.
pub const README: &str = "README.md";

/// The issue template for findings about the template, which the close removes: a finding goes
/// to the template's repository, not to the project's (NUC-template-learns-from-projects §6).
pub use crate::identity::FINDING_FORM;

/// The line the adapter's part of the close ends with, the script's
/// (API-close-always-removes-budget-list §10).
pub const CLOSED: &str = "The GitHub adapter's part of the setup closed.";

/// The line of step 6, the script's.
pub const STEP_6: &str =
    "  - step 6: the job of .github/workflows/checks.yml sets no toolchain up before its gate step";

/// What the adapter's part of `--open` lists while the setup file exists: step 6, where it is
/// open (API-close-always-removes-budget-list §5). `readme` and `workflow` are the bytes of the
/// two files, each none where it is no file.
pub fn open(readme: Option<&[u8]>, workflow: Option<&[u8]>) -> Vec<Vec<u8>> {
    match workflow {
        Some(workflow) if !runs_nothing(readme) && !sets_toolchain_up(workflow) => {
            vec![STEP_6.as_bytes().to_vec()]
        }
        _ => Vec::new(),
    }
}

/// The adapter's part of `--close` planned: the issue template for findings about the template
/// removed, and the script's last line (API-close-always-removes-budget-list §7). It runs only
/// after the core's part has planned, whose refusals stand for the command, the template's title
/// among them (§8). The script removed itself and its self-test too; a tree `nuc setup` runs on
/// ships neither (§2).
pub fn close() -> Plan {
    Plan {
        steps: vec![Step::Remove(FINDING_FORM.to_owned())],
        lines: vec![CLOSED.as_bytes().to_vec()],
    }
}

/// Whether the README names `none` for all four commands: the script's
/// `grep -cE '^- \*\*(Build|Test|Lint|Run):\*\* none$'` counts four lines, whichever they are.
fn runs_nothing(readme: Option<&[u8]>) -> bool {
    let none = |line: &&[u8]| {
        ["Build", "Test", "Lint", "Run"]
            .iter()
            .any(|field| *line == format!("- **{field}:** none").as_bytes())
    };
    readme.is_some_and(|text| crate::bash::sed_lines(text).filter(none).count() == 4)
}

/// The patterns of the script's awk program, compiled once, each of bytes as awk reads them in
/// the C locale.
struct Patterns {
    skipped: Regex,
    jobs: Regex,
    job: Regex,
    steps: Regex,
    key: Regex,
    item: Regex,
    gate: Regex,
    given: Regex,
}

fn patterns() -> &'static Patterns {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let re = |pattern: &str| Regex::new(&format!("(?-u){pattern}")).expect("a valid pattern");
        Patterns {
            skipped: re(r"^[[:space:]]*(#|$)"),
            jobs: re(r"^jobs:"),
            job: re(r"^  [a-z][a-z0-9_-]*:[[:space:]]*$"),
            steps: re(r"^    steps:[[:space:]]*$"),
            key: re(r"^    [a-z]"),
            item: re(r"^(    |      )- "),
            gate: re(r"run:[[:space:]]+nuc[[:space:]]+gate[[:space:]]"),
            given: re(r"uses:[[:space:]]+(actions/checkout|hivevm/nuc-tools)@"),
        }
    })
}

/// Whether a job of the workflow that runs `nuc gate` has a step beside the checkout, the install
/// of `nuc`, and its gate step, as the script's awk program decides it: a step is a list item
/// under a job's `steps:`, its continuation lines joined to it by newlines, and comments and blank
/// lines are skipped.
fn sets_toolchain_up(workflow: &[u8]) -> bool {
    let p = patterns();
    let mut scan = Scan::default();
    let mut in_jobs = false;
    for line in awk_lines(workflow) {
        if p.skipped.is_match(line) {
            continue;
        }
        if p.jobs.is_match(line) {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if p.job.is_match(line) {
            scan.job_done();
        } else if p.steps.is_match(line) {
            scan.in_steps = true;
        } else if p.key.is_match(line) {
            scan.step_done();
            scan.in_steps = false;
        } else if scan.in_steps && p.item.is_match(line) {
            scan.step_done();
            scan.step = line.to_vec();
        } else if scan.in_steps {
            scan.step.push(b'\n');
            scan.step.extend_from_slice(line);
        }
    }
    scan.job_done();
    scan.found
}

/// The state of the script's awk program.
#[derive(Default)]
struct Scan {
    step: Vec<u8>,
    gate: bool,
    other: bool,
    in_steps: bool,
    found: bool,
}

impl Scan {
    /// The awk's `step_done`: the step read is the gate step, or one beside the checkout and the
    /// install of `nuc`.
    fn step_done(&mut self) {
        let p = patterns();
        if !self.step.is_empty() {
            if p.gate.is_match(&self.step) {
                self.gate = true;
            } else if !p.given.is_match(&self.step) {
                self.other = true;
            }
        }
        self.step.clear();
    }

    /// The awk's `job_done`: a job with its gate step and another found it.
    fn job_done(&mut self) {
        self.step_done();
        if self.gate && self.other {
            self.found = true;
        }
        self.gate = false;
        self.other = false;
        self.in_steps = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scaffold's job of the adapter's self-test: the checkout, the install of nuc, and the
    /// gate step.
    const JOB: &str = "jobs:\n  checks:\n    runs-on: ubuntu-latest\n    steps:\n      \
                       - uses: actions/checkout@v7\n        with:\n          fetch-depth: 0\n      \
                       - name: Install nuc\n        uses: hivevm/nuc-tools@v0\n      \
                       - name: Run the checks, the sensors, and the self-tests\n        \
                       run: nuc gate --verbose\n";

    const TODO: &str = "- **Build:** TODO: the command the toolchain ADR chose.\n\
                        - **Test:** TODO: the command the toolchain ADR chose.\n\
                        - **Lint:** TODO: the command the toolchain ADR chose.\n\
                        - **Run:** TODO: the command the toolchain ADR chose.\n";

    fn open_on(readme: &str, workflow: &str) -> bool {
        !open(Some(readme.as_bytes()), Some(workflow.as_bytes())).is_empty()
    }

    // The cases of step 6 of the adapter's self-test, case 2, on its scaffold.
    #[test]
    fn step_6_is_open_until_the_gate_job_sets_a_toolchain_up() {
        assert!(open_on(TODO, JOB));
        // A job of the project's own that runs no gate step sets nothing up for it.
        let own = format!(
            "{JOB}  build:\n    runs-on: ubuntu-latest\n    steps:\n      \
             - uses: actions/setup-something@v1\n      - run: make\n"
        );
        assert!(open_on(TODO, &own));
        let set_up = own.replace(
            "      - name: Run the checks",
            "      - uses: actions/setup-something@v1\n      - name: Run the checks",
        );
        assert!(!open_on(TODO, &set_up));
        let none = "- **Build:** none\n- **Test:** none\n- **Lint:** none\n- **Run:** none\n";
        assert!(!open_on(none, JOB));
        // Four lines of one field count as four, as grep -c counts them; three do not.
        assert!(!open_on(&"- **Build:** none\n".repeat(4), JOB));
        assert!(open_on(&"- **Build:** none\n".repeat(3), JOB));
        assert!(open_on(&"- **Build:** none\n".repeat(5), JOB));
        // The step that closes it comes before a long one.
        let long = format!(
            "jobs:\n  checks:\n    steps:\n      - run: make deps\n      - name: z{}\n        \
             run: nuc gate --verbose\n",
            "z".repeat(200_000)
        );
        assert!(!open_on("- **Build:** make\n", &long));
    }

    // Without the workflow nothing is open; without the README the commands are not none.
    #[test]
    fn step_6_needs_the_workflow_and_reads_a_missing_readme_as_commands() {
        assert!(open(Some(TODO.as_bytes()), None).is_empty());
        assert_eq!(
            open(None, Some(JOB.as_bytes())),
            [STEP_6.as_bytes().to_vec()]
        );
    }

    // The close removes the issue template for findings and ends with the script's line.
    #[test]
    fn the_close_removes_the_form_for_findings() {
        let plan = close();
        assert_eq!(plan.steps, [Step::Remove(FINDING_FORM.to_owned())]);
        assert_eq!(plan.lines, [CLOSED.as_bytes().to_vec()]);
    }

    // The gate step needs a blank after `gate`, which a step of one line ending there lacks; a
    // comment and a blank line are skipped, and a key of the job ends its steps.
    #[test]
    fn a_step_is_read_as_the_script_s_awk_joins_it() {
        let one_line = "jobs:\n  checks:\n    steps:\n      - run: make\n      - run: nuc gate\n";
        assert!(open_on(TODO, one_line));
        let spaced = "jobs:\n  checks:\n    steps:\n      - run: make\n\n      # c\n      \
                      - run: nuc gate --verbose\n";
        assert!(!open_on(TODO, spaced));
        let ended = "jobs:\n  checks:\n    steps:\n      - run: nuc gate --verbose\n    \
                     env:\n      - run: make\n";
        assert!(open_on(TODO, ended));
        let before_jobs = "steps:\n      - run: make\n      - run: nuc gate --verbose\n";
        assert!(open_on(TODO, before_jobs));
    }
}
