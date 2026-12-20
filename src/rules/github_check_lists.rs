//! The rule `github/check-lists` of the template's `scripts/host/github/check-github.sh`, from
//! v0.13.1 on: every job of a workflow under `.github/workflows/` calls the runner
//! `scripts/check-all.sh` on a one-line `run: bash scripts/check-all.sh` step and runs no other
//! script itself, and the required checks `CONTRIBUTING.md` names between its markers name the jobs
//! of `checks.yml`, a job with a matrix by its check runs. A workflow the runner names on a
//! `# Not a gate:` line is exempt, while each script it runs must be one the runner runs, by a
//! `run` line or as a script the host loop finds. Before v0.13.1 the rule `docs/check-lists` held
//! the workflows, and this rule reports nothing.
//!
//! The reading of the `# Not a gate:` lines, the walk of the jobs, their matrices, and their steps'
//! scripts, and the reading of the required checks, which the bash moved here unchanged, are
//! shared with `docs/check-lists` in `src/check_lists.rs`; the rule decides from them what its
//! bash decides, as it counts the runner's calls.

use super::{ANY_JOB_NAME, HOST_ADAPTERS, Input, Inputs, Rule, read_lines};
use crate::adr::show;
use crate::check_lists::{
    CHECK_ALL, CHECKS, Reading, Walk, compared, finding_of, not_gate, required_checks,
    run_line_script, walk,
};
use crate::finding::Finding;

pub const RULE_ID: &str = "github/check-lists";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &[
        "absent",
        "gate",
        "nonworkflow",
        "inline",
        "direct",
        "jobless",
        "unrun",
        "unnamed",
        "unreported",
        "matrix",
        "nomatrix",
        "ungated",
    ],
    explain: "Every job of a workflow under .github/workflows/ calls the local runner \
              scripts/check-all.sh on a one-line 'run: bash scripts/check-all.sh' step and runs no \
              other script itself: a script a job runs beside the runner is a second list that \
              drifts from the first, and a job that does not call the runner does work CI does and \
              the local gate cannot. The required checks named between the 'required-checks' \
              markers of CONTRIBUTING.md name the jobs of checks.yml, a job with a matrix by its \
              check runs. A workflow the runner names on a '# Not a gate:' line publishes rather \
              than checks and may run its own commands, while each script it runs must be one the \
              runner runs. From template release v0.13.1 on; before, docs/check-lists held the \
              workflows. From v0.14.1 on, a job is seen by any name of letters, digits, '-', and \
              '_', and the jobs end at the next key of the top level.",
    reads: &[Input::Contributing, Input::CheckLists, Input::Release],
    since: HOST_ADAPTERS,
    check: |inputs| check(inputs).into(),
};

fn finding(reason: &'static str, file: &str, message: String) -> Finding {
    finding_of(RULE_ID, reason, file, message)
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    if !inputs.carries_at_least(RULE.since) {
        return Vec::new();
    }
    let lists = &inputs.check_lists;
    let (checks, all, text) = match compared(RULE_ID, lists, inputs.contributing.as_deref()) {
        Ok(files) => files,
        Err(absent) => return vec![absent],
    };
    let mut found = Vec::new();
    let not_gate = not_gate(RULE_ID, all, lists, &mut found);
    let reading = if inputs.carries_at_least(ANY_JOB_NAME) {
        Reading::AnyName
    } else {
        Reading::Adapter
    };
    let mut workflows = Workflows::default();
    for (rel, text) in &lists.workflows {
        let is_checks = rel == CHECKS;
        let text = if is_checks { checks } else { text };
        let is_gate = !not_gate.iter().any(|name| name == rel);
        workflows.read_one(rel, walk(text, reading), is_checks, is_gate, &mut found);
    }
    if workflows.jobs.is_empty() {
        found.push(finding(
            "jobless",
            CHECKS,
            "no jobs found under 'jobs:' — the check lists cannot be compared".to_owned(),
        ));
        return found;
    }
    // The runner's `run` lines, and, where it has one, every script the host loop finds; a runner
    // that runs nothing is `docs/check-lists`' to report.
    let mut all_scripts: Vec<Vec<u8>> = read_lines(all)
        .into_iter()
        .filter_map(run_line_script)
        .map(<[u8]>::to_vec)
        .collect();
    if !all_scripts.is_empty() {
        all_scripts.extend(
            lists
                .hosts
                .iter()
                .filter(|host| host.runs())
                .map(|host| host.path.clone().into_bytes()),
        );
        for s in &workflows.published {
            if !all_scripts.contains(s) {
                found.push(finding(
                    "unrun",
                    CHECK_ALL,
                    format!(
                        "does not run '{}', which a workflow that is no gate runs — CI and the \
                         local gate disagree",
                        show(s)
                    ),
                ));
            }
        }
    }
    required_checks(
        RULE_ID,
        text.as_bytes(),
        &workflows.jobs,
        &workflows.matrix_jobs,
        reading,
        &mut found,
    );
    found
}

/// What the workflows say: the jobs of `checks.yml`, those with a matrix, and every script a step
/// of a workflow that is no gate runs, in order.
#[derive(Default)]
struct Workflows {
    jobs: Vec<Vec<u8>>,
    matrix_jobs: Vec<Vec<u8>>,
    published: Vec<Vec<u8>>,
}

impl Workflows {
    /// One workflow: a job of a gate that does not call the runner is `inline`, and a script a
    /// gate's step runs beside it is `direct`, named by its job, none before the first.
    fn read_one(
        &mut self,
        rel: &str,
        walk: Walk,
        is_checks: bool,
        is_gate: bool,
        found: &mut Vec<Finding>,
    ) {
        // A step before the first job runs its script in none, named as the empty job.
        for &script in &walk.lead {
            self.step(rel, b"", script, is_gate, found);
        }
        for job in walk.jobs {
            let mut runner = 0;
            for &script in &job.scripts {
                if self.step(rel, job.name, script, is_gate, found) {
                    runner += 1;
                }
            }
            if is_checks {
                self.jobs.push(job.name.to_vec());
                if job.matrix {
                    self.matrix_jobs.push(job.name.to_vec());
                }
            }
            if is_gate && runner == 0 {
                found.push(finding(
                    "inline",
                    rel,
                    format!(
                        "job '{}' does not call {CHECK_ALL} on a one-line 'run: bash {CHECK_ALL}' \
                         step — the local gate cannot run what it does",
                        show(job.name)
                    ),
                ));
            }
        }
    }

    /// One step of the job: whether it calls the runner. Any other script is `direct` in a gate
    /// and published in a workflow that is no gate.
    fn step(
        &mut self,
        rel: &str,
        job: &[u8],
        script: &[u8],
        is_gate: bool,
        found: &mut Vec<Finding>,
    ) -> bool {
        if script == CHECK_ALL.as_bytes() {
            return true;
        }
        if is_gate {
            found.push(finding(
                "direct",
                rel,
                format!(
                    "job '{}' runs {} itself — a gate job calls {CHECK_ALL}, which runs it",
                    show(job),
                    show(script)
                ),
            ));
        } else {
            self.published.push(script.to_vec());
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_lists::CheckLists;

    const CHECKS_YML: &str = "jobs:\n  docs:\n    steps:\n      - run: bash scripts/check-all.sh\n";
    const ALL: &str =
        "#!/usr/bin/env bash\nrun \"Documentation consistency\" scripts/check-docs.sh\n";
    const GUIDE_TEXT: &str = "# Contributing\n\n## Repository settings\n\n<!-- required-checks begin -->\n`docs`\n<!-- required-checks end -->\n";

    /// The base tree of the template's table `check-github.txt`, and what a case adds to it.
    struct Tree {
        release: Option<crate::config::Version>,
        checks: Option<String>,
        all: Option<String>,
        contributing: Option<String>,
        workflows: Vec<(String, String)>,
        hosts: Vec<crate::host::Script>,
    }

    impl Tree {
        fn new() -> Self {
            Self {
                release: Some(HOST_ADAPTERS),
                checks: Some(CHECKS_YML.to_owned()),
                all: Some(ALL.to_owned()),
                contributing: Some(GUIDE_TEXT.to_owned()),
                workflows: Vec::new(),
                hosts: Vec::new(),
            }
        }

        fn findings(&self) -> Vec<Finding> {
            let mut workflows: Vec<(String, Vec<u8>)> = self
                .checks
                .iter()
                .map(|text| (CHECKS.to_owned(), text.clone().into_bytes()))
                .collect();
            workflows.extend(
                self.workflows
                    .iter()
                    .map(|(p, t)| (p.clone(), t.clone().into_bytes())),
            );
            workflows.sort();
            let inputs = Inputs {
                release: self.release,
                contributing: self.contributing.clone(),
                check_lists: CheckLists {
                    checks: self.checks.clone().map(String::into_bytes),
                    check_all: self.all.clone().map(String::into_bytes),
                    workflow_files: workflows
                        .iter()
                        .map(|(p, _)| p[".github/workflows/".len()..].to_owned())
                        .collect(),
                    workflows,
                    scripts: Vec::new(),
                    hosts: self.hosts.clone(),
                },
                ..Inputs::default()
            };
            check(&inputs)
        }

        fn messages(&self) -> Vec<String> {
            self.findings()
                .into_iter()
                .map(|f| format!("{}: {} [{}:{}]", f.file, f.message, f.rule, f.reason))
                .collect()
        }
    }

    #[test]
    fn the_base_tree_of_the_table_passes() {
        assert_eq!(Tree::new().messages(), Vec::<String>::new());
    }

    /// The keys of the lists that disagree as the rule shares them with `docs/check-lists`: a
    /// required check that is no job and a job no required check names, a `# Not a gate:` line of
    /// the required checks' workflow or of no workflow, a check run of a job without a matrix,
    /// and a guide that names no job.
    #[test]
    fn the_lists_that_disagree_end_in_their_keys() {
        let keys = |tree: &Tree| -> Vec<String> {
            tree.findings()
                .into_iter()
                .map(|f| format!("{}:{}", f.rule, f.reason))
                .collect()
        };
        let mut tree = Tree::new();
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`build`"));
        assert_eq!(
            keys(&tree),
            [
                "github/check-lists:unreported",
                "github/check-lists:ungated"
            ]
        );
        for (line, key) in [
            (
                "# Not a gate: .github/workflows/checks.yml",
                "github/check-lists:gate",
            ),
            (
                "# Not a gate: .github/workflows/gone.yml",
                "github/check-lists:nonworkflow",
            ),
        ] {
            let mut tree = Tree::new();
            tree.all = Some(format!("{ALL}{line}\n"));
            assert_eq!(keys(&tree), [key], "{line}");
        }
        let mut tree = Tree::new();
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs (a)`"));
        assert_eq!(keys(&tree), ["github/check-lists:nomatrix"]);
        let mut tree = Tree::new();
        tree.contributing = Some("# P\n".to_owned());
        assert_eq!(keys(&tree), ["github/check-lists:unnamed"]);
    }

    /// A job that runs a script beside the runner, a job that does not call it, and a matrix job
    /// named by its bare name: the messages are those the template's bash of v0.13.1 prints on
    /// the same tree.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn a_direct_script_an_inline_job_and_a_bare_matrix_name_fail_as_the_bash_words_them() {
        let mut tree = Tree::new();
        tree.checks = Some(
            "jobs:\n  docs:\n    steps:\n      - run: bash scripts/check-all.sh\n      - run: bash scripts/check-docs.sh\n  build:\n    steps:\n      - run: make\n  test:\n    strategy:\n      matrix:\n        os: [a, b]\n    steps:\n      - run: bash scripts/check-all.sh\n"
                .to_owned(),
        );
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `build`, `test`"));
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job 'docs' runs scripts/check-docs.sh itself — a gate job calls scripts/check-all.sh, which runs it [github/check-lists:direct]",
                ".github/workflows/checks.yml: job 'build' does not call scripts/check-all.sh on a one-line 'run: bash scripts/check-all.sh' step — the local gate cannot run what it does [github/check-lists:inline]",
                "CONTRIBUTING.md: required check 'test' is a job with a matrix, which reports as 'test (<values>)' — name each check run [github/check-lists:matrix]",
            ]
        );
    }

    /// What the template's bash of v0.13.1 decides on four trees: a runner without a `run` line
    /// holds no published script to anything, which `docs/check-lists` reports; a `checks.yml`
    /// without jobs stops the rule before the required checks; a matrix of another workflow is
    /// no matrix of the required checks; and a step's script is the longest the pattern takes, of
    /// `scripts/` or of a host's subdirectory.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn the_runner_s_lines_the_jobs_the_matrix_and_the_script_read_as_the_bash_reads_them() {
        let mut tree = Tree::new();
        tree.all =
            Some("#!/usr/bin/env bash\n# Not a gate: .github/workflows/release.yml\n".to_owned());
        tree.workflows.push((
            ".github/workflows/release.yml".to_owned(),
            "jobs:\n  publish:\n    steps:\n      - run: bash scripts/sign.sh\n".to_owned(),
        ));
        assert_eq!(tree.messages(), Vec::<String>::new());

        let mut tree = Tree::new();
        tree.checks = Some("on: [push]\n".to_owned());
        tree.contributing = Some("# C\n".to_owned());
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: no jobs found under 'jobs:' — the check lists cannot be compared [github/check-lists:jobless]"
            ]
        );

        let mut tree = Tree::new();
        tree.workflows.push((
            ".github/workflows/other.yml".to_owned(),
            "jobs:\n  docs:\n    strategy:\n      matrix:\n        os: [a]\n    steps:\n      - run: bash scripts/check-all.sh\n".to_owned(),
        ));
        assert_eq!(tree.messages(), Vec::<String>::new());

        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "{CHECKS_YML}      - run: bash scripts/host/g/a.sh.sh --x\n      - run: bash scripts/a.sh.sh\n"
        ));
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job 'docs' runs scripts/host/g/a.sh.sh itself — a gate job calls scripts/check-all.sh, which runs it [github/check-lists:direct]",
                ".github/workflows/checks.yml: job 'docs' runs scripts/a.sh.sh itself — a gate job calls scripts/check-all.sh, which runs it [github/check-lists:direct]",
            ]
        );
    }

    /// Three trees on which the template's bash of v0.13.1 reports nothing: a key `on:` whose
    /// entry reads as a job before `jobs:`; a job whose last key is a strategy without a matrix,
    /// then a job whose first line under it is `matrix:`; and steps whose script is no script of
    /// the pattern: no space after `bash`, an empty host, and an empty name.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn what_stands_before_the_jobs_another_job_s_strategy_and_a_script_of_no_name_pass() {
        let mut tree = Tree::new();
        tree.checks = Some(
            "on:\n  push:\njobs:\n  checks:\n    steps:\n      - run: bash scripts/check-all.sh\n"
                .to_owned(),
        );
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`checks`"));
        assert_eq!(tree.messages(), Vec::<String>::new());

        let mut tree = Tree::new();
        tree.checks = Some(
            "jobs:\n  docs:\n    steps:\n      - run: bash scripts/check-all.sh\n    strategy:\n  build:\n      matrix:\n        os: [a]\n    steps:\n      - run: bash scripts/check-all.sh\n"
                .to_owned(),
        );
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `build`"));
        assert_eq!(tree.messages(), Vec::<String>::new());

        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "{CHECKS_YML}      - run: bashscripts/x.sh\n      - run: bash scripts/host//a.sh\n      - run: bash scripts/host/g/.sh\n"
        ));
        assert_eq!(tree.messages(), Vec::<String>::new());
    }

    /// A step under `jobs:` before the first job runs its script in no job: in a gate it is
    /// `direct` under the empty job, as the bash's awk pass names it, and in a workflow that is
    /// no gate it is held to the runner.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn a_step_before_the_first_job_is_direct_in_a_gate_and_held_to_the_runner_elsewhere() {
        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "jobs:\n      - run: bash scripts/lead.sh\n{}",
            &CHECKS_YML["jobs:\n".len()..]
        ));
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job '' runs scripts/lead.sh itself — a gate job calls scripts/check-all.sh, which runs it [github/check-lists:direct]"
            ]
        );
        let mut tree = Tree::new();
        tree.all = Some(format!(
            "{ALL}# Not a gate: .github/workflows/release.yml\n"
        ));
        tree.workflows.push((
            ".github/workflows/release.yml".to_owned(),
            "jobs:\n      - run: bash scripts/sign.sh\n  publish:\n    steps:\n      - run: make\n"
                .to_owned(),
        ));
        assert_eq!(
            tree.messages(),
            [
                "scripts/check-all.sh: does not run 'scripts/sign.sh', which a workflow that is no gate runs — CI and the local gate disagree [github/check-lists:unrun]"
            ]
        );
    }

    /// Before v0.13.1, `docs/check-lists` holds the workflows, and this rule reports nothing.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn before_v0_13_1_the_rule_reports_nothing() {
        let mut tree = Tree::new();
        tree.checks = None;
        tree.release = Some(crate::rules::CHECK_TABLES);
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.release = None;
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: not found — the check lists cannot be compared [github/check-lists:absent]"
            ]
        );
    }
}
