//! Check 9 of the template's `scripts/check-docs.sh`: the jobs of `.github/workflows/checks.yml`
//! and the required checks `CONTRIBUTING.md` names agree, the workflows and `scripts/check-all.sh`
//! run the same scripts, every job runs a script, and every script under `scripts/` runs. A
//! workflow `check-all.sh` names on a `# Not a gate:` line is exempt from running a script, and a
//! job with a matrix is named by its check runs, `<job> (<values>)`.
//!
//! From v0.13.1 on, the workflows and the required checks are the GitHub adapter's, and the rule
//! holds only that `check-all.sh` runs every script under `scripts/`: by a `run` line, by the host
//! loop, which finds the scripts of each subdirectory of `scripts/host/` by their names, or on an
//! `# On instruction:` line, of the runner for a script of `scripts/`, of its own header for a
//! host's.
//!
//! The readings the rule shares with `github/check-lists` stand in `src/check_lists.rs`.

use super::{EARLIEST, HOST_ADAPTERS, Input, Inputs, ONE_LINE_STEPS, Rule, read_lines};
use crate::adr::show;
use crate::bash;
use crate::check_lists::CheckLists;
use crate::check_lists::{
    CHECK_ALL, CHECKS, Reading, comment_value, compared, finding_of, not_gate, required_checks,
    run_line_script, script_at, walk,
};
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/check-lists";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &[
        "absent",
        "jobless",
        "runless",
        "unrun",
        "extra",
        "orphan",
        "gate",
        "nonworkflow",
        "inline",
        "unnamed",
        "unreported",
        "matrix",
        "nomatrix",
        "ungated",
    ],
    explain: "The jobs of .github/workflows/checks.yml and the required checks named between the \
              'required-checks' markers of CONTRIBUTING.md list the same jobs, and the workflows \
              and scripts/check-all.sh run the same scripts. A check that runs in only one of \
              them is a gate somebody believes in and does not have. A job that runs no script \
              runs in CI and never in the local gate, and a script neither list runs is a check \
              nobody runs, unless check-all.sh names it on an '# On instruction:' line. A \
              workflow named on a '# Not a gate:' line publishes rather than checks, and a job \
              with a matrix is named by its check runs. From template release v0.13.1 on, the \
              workflows and the required checks are the host adapter's, and the rule holds only \
              that check-all.sh runs every script under scripts/, a host's script found by its \
              name unless its header says '# On instruction:'.",
    reads: &[Input::Contributing, Input::CheckLists, Input::Release],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// What the messages `extra` and `orphan` say of a step from v0.12.2 on.
const STEP: &str = " on a one-line 'run: bash' step";

fn finding(reason: &'static str, file: &str, message: String) -> Finding {
    finding_of(RULE_ID, reason, file, message)
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    if inputs.carries_at_least(HOST_ADAPTERS) {
        return runner_runs_all(&inputs.check_lists);
    }
    let lists = &inputs.check_lists;
    let (checks, all, text) = match compared(RULE_ID, lists, inputs.contributing.as_deref()) {
        Ok(files) => files,
        Err(absent) => return vec![absent],
    };
    // From v0.12.2 on, the bash names the one-line step it reads in three of its messages.
    let one_line = inputs.carries_at_least(ONE_LINE_STEPS);
    let step = if one_line { STEP } else { "" };
    let mut found = Vec::new();
    let not_gate = not_gate(RULE_ID, all, lists, &mut found);
    let workflows = Workflows::read(lists, checks, &not_gate, one_line, &mut found);
    if workflows.jobs.is_empty() {
        found.push(finding(
            "jobless",
            CHECKS,
            "no jobs found under 'jobs:' — the check lists cannot be compared".to_owned(),
        ));
        return found;
    }
    let all_scripts: Vec<Vec<u8>> = read_lines(all)
        .into_iter()
        .filter_map(run_line_script)
        .map(<[u8]>::to_vec)
        .collect();
    if all_scripts.is_empty() {
        found.push(finding(
            "runless",
            CHECK_ALL,
            "no 'run <label> <script>' invocations found — the check lists cannot be compared"
                .to_owned(),
        ));
        return found;
    }
    for s in &workflows.scripts {
        if !all_scripts.contains(s) {
            found.push(finding(
                "unrun",
                CHECK_ALL,
                format!(
                    "does not run '{}', which a workflow runs — CI and the local gate disagree",
                    show(s)
                ),
            ));
        }
    }
    for s in &all_scripts {
        if !workflows.scripts.contains(s) {
            found.push(finding(
                "extra",
                CHECK_ALL,
                format!(
                    "runs '{}', which no job of a workflow runs{step} — CI and the local gate \
                     disagree",
                    show(s)
                ),
            ));
        }
    }
    let on_instruction: Vec<&[u8]> = bash::sed_lines(all)
        .filter_map(on_instruction_script)
        .collect();
    for name in &lists.scripts {
        let s = format!("scripts/{name}");
        if s == CHECK_ALL {
            continue;
        }
        let runs =
            all_scripts.iter().any(|a| a == s.as_bytes()) || on_instruction.contains(&s.as_bytes());
        if !runs {
            let runs_it = if one_line {
                format!("no workflow runs it{step}, and {CHECK_ALL} does not")
            } else {
                format!("no workflow and not {CHECK_ALL} runs it")
            };
            found.push(finding("orphan", &s, format!(
                "{runs_it} — add it to both lists, or name it on an '# On instruction:' line of {CHECK_ALL}"
            )));
        }
    }
    required_checks(
        RULE_ID,
        text.as_bytes(),
        &workflows.jobs,
        &workflows.matrix_jobs,
        Reading::Core,
        &mut found,
    );
    found
}

/// The rule from v0.13.1 on: `check-all.sh` runs every script under `scripts/`, by a `run` line,
/// by the host loop, or on an `# On instruction:` line.
fn runner_runs_all(lists: &CheckLists) -> Vec<Finding> {
    let Some(all) = &lists.check_all else {
        return vec![finding(
            "absent",
            CHECK_ALL,
            "not found — the check lists cannot be compared".to_owned(),
        )];
    };
    let all_scripts: Vec<&[u8]> = read_lines(all)
        .into_iter()
        .filter_map(run_line_script)
        .collect();
    if all_scripts.is_empty() {
        return vec![finding(
            "runless",
            CHECK_ALL,
            "no 'run <label> <script>' invocations found — the check lists cannot be compared"
                .to_owned(),
        )];
    }
    let on_instruction: Vec<&[u8]> = bash::sed_lines(all)
        .filter_map(on_instruction_script)
        .collect();
    let mut found = Vec::new();
    for name in &lists.scripts {
        let s = format!("scripts/{name}");
        if s == CHECK_ALL {
            continue;
        }
        let runs = all_scripts.contains(&s.as_bytes()) || on_instruction.contains(&s.as_bytes());
        if !runs {
            found.push(finding("orphan", &s, format!(
                "{CHECK_ALL} does not run it — add a 'run' line, or name it on an '# On instruction:' line of {CHECK_ALL}"
            )));
        }
    }
    // The host loop finds a script by its name, a sensor only where its header does not say it
    // runs on instruction; a script it does not find is exempt where its header says so. No `run`
    // line names a script below `scripts/`.
    for host in &lists.hosts {
        if !host.runs() && !host.on_instruction {
            found.push(finding("orphan", &host.path, format!(
                "{CHECK_ALL} does not find it — name it test-, check-, or sensor-*.sh, or say in its header '# On instruction: <why>'"
            )));
        }
    }
    found
}

/// What the workflows say: the jobs of `checks.yml`, those with a matrix, and every script a
/// step of any workflow runs, in order.
struct Workflows {
    jobs: Vec<Vec<u8>>,
    matrix_jobs: Vec<Vec<u8>>,
    scripts: Vec<Vec<u8>>,
}

impl Workflows {
    fn read(
        lists: &CheckLists,
        checks: &[u8],
        not_gate: &[String],
        one_line: bool,
        found: &mut Vec<Finding>,
    ) -> Self {
        let mut workflows = Self {
            jobs: Vec::new(),
            matrix_jobs: Vec::new(),
            scripts: Vec::new(),
        };
        for (rel, text) in &lists.workflows {
            let is_checks = rel == CHECKS;
            let text = if is_checks { checks } else { text };
            let is_gate = !not_gate.iter().any(|name| name == rel);
            workflows.read_one(rel, text, is_checks, is_gate, one_line, found);
        }
        workflows
    }

    /// One workflow: a job of a gate whose steps run no script is `inline`.
    fn read_one(
        &mut self,
        rel: &str,
        text: &[u8],
        is_checks: bool,
        is_gate: bool,
        one_line: bool,
        found: &mut Vec<Finding>,
    ) {
        let walk = walk(text, Reading::Core);
        self.scripts
            .extend(walk.lead.iter().map(|script| script.to_vec()));
        for job in walk.jobs {
            self.scripts
                .extend(job.scripts.iter().map(|script| script.to_vec()));
            if is_checks {
                self.jobs.push(job.name.to_vec());
                if job.matrix {
                    self.matrix_jobs.push(job.name.to_vec());
                }
            }
            if is_gate && job.scripts.is_empty() {
                let step = if one_line {
                    " on a one-line 'run: bash scripts/<name>.sh' step"
                } else {
                    ""
                };
                found.push(finding("inline", rel, format!(
                    "job '{}' runs no script under scripts/{step} — the local gate cannot run what it does",
                    show(job.name)
                )));
            }
        }
    }
}

/// The script an `# On instruction:` line names, `scripts/[A-Za-z0-9._-]*\.sh`.
fn on_instruction_script(line: &[u8]) -> Option<&[u8]> {
    script_at(comment_value(line, b"On instruction:")?, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_lists::check_names;

    const CHECKS_YML: &str =
        "on: [push]\njobs:\n  docs:\n    steps:\n      - run: bash scripts/check-docs.sh\n";
    const ALL: &str = "#!/usr/bin/env bash\nrun \"Docs\" scripts/check-docs.sh\n";
    const GUIDE_TEXT: &str =
        "# P\n\n<!-- required-checks begin -->\n`docs`\n<!-- required-checks end -->\n";

    struct Tree {
        release: Option<crate::config::Version>,
        hosts: Vec<crate::host::Script>,
        checks: Option<String>,
        all: Option<String>,
        readme: Option<String>,
        contributing: Option<String>,
        workflows: Vec<(String, String)>,
        scripts: Vec<String>,
    }

    impl Tree {
        fn new() -> Self {
            Self {
                release: Some(crate::rules::EARLIEST),
                hosts: Vec::new(),
                checks: Some(CHECKS_YML.to_owned()),
                all: Some(ALL.to_owned()),
                readme: None,
                contributing: Some(GUIDE_TEXT.to_owned()),
                workflows: Vec::new(),
                scripts: vec!["check-all.sh".to_owned(), "check-docs.sh".to_owned()],
            }
        }

        fn messages(&self) -> Vec<String> {
            self.findings()
                .into_iter()
                .map(|f| format!("{}: {}", f.file, f.message))
                .collect()
        }

        /// The file and the reason of each finding.
        fn keys(&self) -> Vec<String> {
            self.findings()
                .into_iter()
                .map(|f| format!("{} {}", f.file, f.reason))
                .collect()
        }

        /// The key of each finding, `<rule ID>:<reason>`.
        fn rule_keys(&self) -> Vec<String> {
            self.findings()
                .into_iter()
                .map(|f| format!("{}:{}", f.rule, f.reason))
                .collect()
        }

        fn findings(&self) -> Vec<Finding> {
            let mut workflows = vec![(
                CHECKS.to_owned(),
                self.checks.clone().unwrap_or_default().into_bytes(),
            )];
            workflows.extend(
                self.workflows
                    .iter()
                    .map(|(p, t)| (p.clone(), t.clone().into_bytes())),
            );
            workflows.sort();
            let inputs = Inputs {
                release: self.release,
                readme: self.readme.clone(),
                contributing: self.contributing.clone(),
                check_lists: CheckLists {
                    checks: self.checks.clone().map(String::into_bytes),
                    check_all: self.all.clone().map(String::into_bytes),
                    workflow_files: workflows
                        .iter()
                        .map(|(p, _)| p[".github/workflows/".len()..].to_owned())
                        .collect(),
                    workflows,
                    scripts: self.scripts.clone(),
                    hosts: self.hosts.clone(),
                },
                ..Inputs::default()
            };
            check(&inputs)
        }
    }

    #[test]
    fn lists_that_agree_pass() {
        assert_eq!(Tree::new().messages(), Vec::<String>::new());
    }

    #[test]
    fn a_missing_file_stops_the_check() {
        let mut tree = Tree::new();
        tree.all = None;
        tree.contributing = None;
        assert_eq!(
            tree.messages(),
            ["scripts/check-all.sh: not found — the check lists cannot be compared"]
        );
    }

    #[test]
    fn a_job_missing_from_the_guide_and_a_name_that_is_no_job_fail() {
        let mut tree = Tree::new();
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`build`"));
        assert_eq!(
            tree.messages(),
            [
                "CONTRIBUTING.md: required check 'build' is not a job of .github/workflows/checks.yml — a ruleset would wait for a check that never reports",
                "CONTRIBUTING.md: job 'docs' of .github/workflows/checks.yml is missing from the required checks — it would run without gating a merge",
            ]
        );
        assert_eq!(
            tree.rule_keys(),
            ["docs/check-lists:unreported", "docs/check-lists:ungated"]
        );
    }

    #[test]
    fn scripts_that_run_in_one_list_only_or_in_none_fail() {
        let mut tree = Tree::new();
        tree.all = Some(format!("{ALL}run \"Shell\" scripts/check-shell.sh\n"));
        tree.scripts.push("sensor-x.sh".to_owned());
        tree.workflows.push((
            ".github/workflows/other.yml".to_owned(),
            "jobs:\n  lint:\n    steps:\n      - run: make lint\n  t:\n    steps:\n      - run: bash scripts/test-x.sh\n".to_owned(),
        ));
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/other.yml: job 'lint' runs no script under scripts/ — the local gate cannot run what it does",
                "scripts/check-all.sh: does not run 'scripts/test-x.sh', which a workflow runs — CI and the local gate disagree",
                "scripts/check-all.sh: runs 'scripts/check-shell.sh', which no job of a workflow runs — CI and the local gate disagree",
                "scripts/sensor-x.sh: no workflow and not scripts/check-all.sh runs it — add it to both lists, or name it on an '# On instruction:' line of scripts/check-all.sh",
            ]
        );
        tree.all = Some(format!(
            "{ALL}run \"Shell\" scripts/check-shell.sh\n# On instruction: scripts/sensor-x.sh\n"
        ));
        assert_eq!(tree.messages().len(), 3);
    }

    #[test]
    fn a_last_line_without_a_newline_is_not_read_as_bash_reads_it() {
        let mut tree = Tree::new();
        tree.all = Some(ALL.trim_end().to_owned());
        assert_eq!(
            tree.messages(),
            [
                "scripts/check-all.sh: no 'run <label> <script>' invocations found — the check lists cannot be compared"
            ]
        );
    }

    fn release(publish: &str) -> (String, String) {
        (
            ".github/workflows/release.yml".to_owned(),
            format!("on: [push]\njobs:\n  publish:\n    steps:\n      - run: make dist\n{publish}"),
        )
    }

    #[test]
    fn a_workflow_named_as_no_gate_runs_no_script() {
        let mut tree = Tree::new();
        tree.workflows.push(release(""));
        let unnamed = tree.messages();
        assert_eq!(
            unnamed,
            [
                ".github/workflows/release.yml: job 'publish' runs no script under scripts/ — the local gate cannot run what it does"
            ]
        );
        tree.all = Some(format!(
            "{ALL}# Not a gate: .github/workflows/release.yml\n"
        ));
        assert_eq!(tree.messages(), Vec::<String>::new());
        for (line, message, key) in [
            (
                "# Not a gate: .github/workflows/gone.yml",
                "scripts/check-all.sh: '# Not a gate: .github/workflows/gone.yml' names no workflow of this repository",
                "docs/check-lists:nonworkflow",
            ),
            (
                "# Not a gate: README.md",
                "scripts/check-all.sh: '# Not a gate: README.md' names no workflow of this repository",
                "docs/check-lists:nonworkflow",
            ),
            (
                "# Not a gate: .github/workflows/checks.yml",
                "scripts/check-all.sh: '# Not a gate: .github/workflows/checks.yml' names the workflow of the required checks",
                "docs/check-lists:gate",
            ),
        ] {
            tree.all = Some(format!(
                "{ALL}# Not a gate: .github/workflows/release.yml\n{line}"
            ));
            assert_eq!(tree.messages(), [message], "{line}");
            assert_eq!(tree.rule_keys(), [key], "{line}");
        }
        tree.workflows = vec![release("      - run: bash scripts/sign.sh\n")];
        tree.all = Some(format!(
            "{ALL}# Not a gate: .github/workflows/release.yml\n"
        ));
        assert_eq!(
            tree.messages(),
            [
                "scripts/check-all.sh: does not run 'scripts/sign.sh', which a workflow runs — CI and the local gate disagree"
            ]
        );
    }

    fn matrix_tree(names: &str, strategy: &str) -> Tree {
        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "{CHECKS_YML}  build:\n{strategy}    steps:\n      - run: bash scripts/check-build.sh\n"
        ));
        tree.all = Some(format!("{ALL}run \"Build\" scripts/check-build.sh\n"));
        tree.scripts.push("check-build.sh".to_owned());
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", &format!("`docs`, {names}")));
        tree
    }

    const BLOCK: &str = "    strategy:\n      matrix:\n        os: [ubuntu-latest, macos-latest]\n";
    const FLOW: &str =
        "    strategy: { fail-fast: false, matrix: { os: [ubuntu-latest, macos-latest] } }\n";
    const OUTPUT: &str = "    outputs:\n      matrix: ${{ steps.m.outputs.matrix }}\n";
    const RUNS: &str = "`build (ubuntu-latest)`, `build (macos-latest)`";

    #[test]
    fn a_job_with_a_matrix_is_named_by_its_check_runs() {
        assert_eq!(matrix_tree(RUNS, BLOCK).messages(), Vec::<String>::new());
        assert_eq!(matrix_tree(RUNS, FLOW).messages(), Vec::<String>::new());
        assert_eq!(
            matrix_tree("`build`", OUTPUT).messages(),
            Vec::<String>::new()
        );
        assert_eq!(
            matrix_tree("`build`", BLOCK).messages(),
            [
                "CONTRIBUTING.md: required check 'build' is a job with a matrix, which reports as 'build (<values>)' — name each check run"
            ]
        );
        assert_eq!(
            matrix_tree("`build`", BLOCK).rule_keys(),
            ["docs/check-lists:matrix"]
        );
        assert_eq!(
            matrix_tree("`build (ubuntu-latest)`", "").messages(),
            [
                "CONTRIBUTING.md: required check 'build (ubuntu-latest)' names a check run of 'build', which has no matrix and reports as 'build'"
            ]
        );
        assert_eq!(
            matrix_tree("`build (ubuntu-latest)`", "").rule_keys(),
            ["docs/check-lists:nomatrix"]
        );
    }

    #[test]
    fn the_required_checks_stand_in_the_contributing_guide() {
        // A README that holds the markers stands in for no missing guide.
        let mut tree = Tree::new();
        tree.readme = Some(GUIDE_TEXT.to_owned());
        tree.contributing = None;
        assert_eq!(
            tree.messages(),
            ["CONTRIBUTING.md: not found — the check lists cannot be compared"]
        );
        tree.contributing = Some("# P\n".to_owned());
        assert_eq!(
            tree.messages(),
            [
                "CONTRIBUTING.md: no job names between the 'required-checks' markers — the required status checks are unverifiable"
            ]
        );
        assert_eq!(tree.rule_keys(), ["docs/check-lists:unnamed"]);
    }

    #[test]
    fn a_checks_yml_without_jobs_stops_the_check() {
        let mut tree = Tree::new();
        tree.checks = Some("on: [push]\n".to_owned());
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: no jobs found under 'jobs:' — the check lists cannot be compared"
            ]
        );
        assert_eq!(tree.rule_keys(), ["docs/check-lists:jobless"]);
    }

    #[test]
    fn the_patterns_read_as_the_bash_reads_them() {
        assert_eq!(
            on_instruction_script(b"#On instruction:scripts/.sh"),
            Some(&b"scripts/.sh"[..])
        );
        assert_eq!(
            check_names(b"`docs` `Build` ` x` `a (b)` `c ()` `d (e`", Reading::Core),
            [b"docs".to_vec(), b"a (b)".to_vec()]
        );
    }

    /// Before v0.13.1 the pattern of a step takes no host's script: a job whose only step runs
    /// one runs no script, and no list holds it.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn before_v0_13_1_a_host_s_script_is_no_script_a_step_runs() {
        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "{CHECKS_YML}  host:\n    steps:\n      - run: bash scripts/host/github/check-github.sh\n"
        ));
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `host`"));
        for release in [crate::rules::EARLIEST, crate::rules::CHECK_TABLES] {
            tree.release = Some(release);
            assert_eq!(
                tree.keys(),
                [".github/workflows/checks.yml inline"],
                "{release:?}"
            );
        }
    }

    /// A step under `jobs:` before the first job runs its script in no job, and the workflows
    /// run it all the same, as the bash's awk pass counts it.
    #[test]
    fn a_step_before_the_first_job_runs_its_script_in_the_workflows() {
        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "jobs:\n      - run: bash scripts/lead.sh\n{}",
            &CHECKS_YML["on: [push]\njobs:\n".len()..]
        ));
        tree.scripts.push("lead.sh".to_owned());
        tree.all = Some(format!("{ALL}run \"Lead\" scripts/lead.sh\n"));
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.all = Some(ALL.to_owned());
        assert_eq!(
            tree.keys(),
            ["scripts/check-all.sh unrun", "scripts/lead.sh orphan"]
        );
    }

    #[test]
    fn a_toolchain_job_with_its_commands_inline_runs_no_script() {
        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "{CHECKS_YML}  build:\n    steps:\n      - uses: actions/setup-something@v1\n      - run: make test\n"
        ));
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `build`"));
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job 'build' runs no script under scripts/ — the local gate cannot run what it does"
            ]
        );
    }

    /// A job of another workflow is no required check, and a step that sets up runs no script.
    #[test]
    fn another_workflow_and_a_setup_step_read_as_the_bash_reads_them() {
        let other = (
            ".github/workflows/other.yml".to_owned(),
            "jobs:\n  lint:\n    steps:\n      - run: bash scripts/check-docs.sh\n".to_owned(),
        );
        let mut tree = Tree::new();
        tree.workflows.push(other.clone());
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `lint`"));
        assert_eq!(
            tree.messages(),
            [
                "CONTRIBUTING.md: required check 'lint' is not a job of .github/workflows/checks.yml — a ruleset would wait for a check that never reports"
            ]
        );
        let mut tree = Tree::new();
        tree.checks = Some(
            "jobs:\n  docs:\n    steps:\n      - uses: actions/checkout@v5\n      - run: bash scripts/check-docs.sh\n"
                .to_owned(),
        );
        assert_eq!(tree.messages(), Vec::<String>::new());
    }

    /// From v0.12.2 on, the messages `inline`, `extra`, and `orphan` name the one-line step the
    /// bash reads; before, they do not. The other messages stay.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn from_v0_12_2_three_messages_name_the_one_line_step() {
        let mut tree = Tree::new();
        tree.all = Some(format!("{ALL}run \"Shell\" scripts/check-shell.sh\n"));
        tree.scripts.push("sensor-x.sh".to_owned());
        tree.workflows.push((
            ".github/workflows/other.yml".to_owned(),
            "jobs:\n  lint:\n    steps:\n      - run: make lint\n  t:\n    steps:\n      - run: bash scripts/test-x.sh\n".to_owned(),
        ));
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/other.yml: job 'lint' runs no script under scripts/ — the local gate cannot run what it does",
                "scripts/check-all.sh: does not run 'scripts/test-x.sh', which a workflow runs — CI and the local gate disagree",
                "scripts/check-all.sh: runs 'scripts/check-shell.sh', which no job of a workflow runs — CI and the local gate disagree",
                "scripts/sensor-x.sh: no workflow and not scripts/check-all.sh runs it — add it to both lists, or name it on an '# On instruction:' line of scripts/check-all.sh",
            ]
        );
        // v0.12.1, the release just before, words them as v0.11.0 does.
        let before = tree.messages();
        tree.release = Some(crate::config::Version(0, 12, 1));
        assert_eq!(tree.messages(), before);
        for release in [Some(ONE_LINE_STEPS), Some(crate::rules::CHECK_TABLES)] {
            tree.release = release;
            assert_eq!(
                tree.messages(),
                [
                    ".github/workflows/other.yml: job 'lint' runs no script under scripts/ on a one-line 'run: bash scripts/<name>.sh' step — the local gate cannot run what it does",
                    "scripts/check-all.sh: does not run 'scripts/test-x.sh', which a workflow runs — CI and the local gate disagree",
                    "scripts/check-all.sh: runs 'scripts/check-shell.sh', which no job of a workflow runs on a one-line 'run: bash' step — CI and the local gate disagree",
                    "scripts/sensor-x.sh: no workflow runs it on a one-line 'run: bash' step, and scripts/check-all.sh does not — add it to both lists, or name it on an '# On instruction:' line of scripts/check-all.sh",
                ],
                "{release:?}"
            );
        }
    }

    fn host(path: &str, on_instruction: bool) -> crate::host::Script {
        crate::host::Script {
            path: path.to_owned(),
            on_instruction,
        }
    }

    /// From v0.13.1 on, the workflows and the required checks are the adapter's: a script only a
    /// workflow runs, one only the runner runs, a job of no script, and a guide without the
    /// required checks pass, while a script the runner does not run still fails, worded anew.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn from_v0_13_1_only_the_runner_is_held_to_the_scripts() {
        let mut tree = Tree::new();
        tree.all = Some(format!("{ALL}run \"Shell\" scripts/check-shell.sh\n"));
        tree.scripts.push("check-shell.sh".to_owned());
        tree.scripts.push("sensor-x.sh".to_owned());
        tree.checks = Some(format!(
            "{CHECKS_YML}      - run: bash scripts/test-x.sh\n  build:\n    steps:\n      - run: make\n"
        ));
        tree.contributing = Some("# P\n".to_owned());
        assert_eq!(
            tree.keys(),
            [
                ".github/workflows/checks.yml inline",
                "scripts/check-all.sh unrun",
                "scripts/check-all.sh extra",
                "scripts/sensor-x.sh orphan",
                "CONTRIBUTING.md unnamed",
            ],
            "v0.12.0"
        );
        tree.contributing = None;
        for release in [Some(HOST_ADAPTERS), None] {
            tree.release = release;
            assert_eq!(
                tree.messages(),
                [
                    "scripts/sensor-x.sh: scripts/check-all.sh does not run it — add a 'run' line, or name it on an '# On instruction:' line of scripts/check-all.sh"
                ],
                "{release:?}"
            );
        }
        tree.checks = None;
        tree.all = Some(format!(
            "{ALL}run \"Shell\" scripts/check-shell.sh\n# On instruction: scripts/sensor-x.sh\n"
        ));
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.all = None;
        assert_eq!(
            tree.messages(),
            ["scripts/check-all.sh: not found — the check lists cannot be compared"]
        );
        tree.all = Some("# no run line\n".to_owned());
        assert_eq!(
            tree.messages(),
            [
                "scripts/check-all.sh: no 'run <label> <script>' invocations found — the check lists cannot be compared"
            ]
        );
    }

    /// From v0.13.1 on, the host loop finds a host's script by its name, and one it does not find
    /// fails unless its header says it runs on instruction; before, no host's script counts.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn a_host_s_script_the_loop_does_not_find_fails_unless_its_header_says_on_instruction() {
        let mut tree = Tree::new();
        tree.hosts = vec![
            host("scripts/host/a/check-a.sh", false),
            host("scripts/host/a/deploy.sh", false),
            host("scripts/host/a/notes.sh", true),
            host("scripts/host/a/sensor-a.sh", true),
            host("scripts/host/a/test-check-a.sh", false),
        ];
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.release = Some(HOST_ADAPTERS);
        assert_eq!(
            tree.messages(),
            [
                "scripts/host/a/deploy.sh: scripts/check-all.sh does not find it — name it test-, check-, or sensor-*.sh, or say in its header '# On instruction: <why>'"
            ]
        );
    }
}
