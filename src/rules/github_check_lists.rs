//! The rule `github/check-lists` of the template's `scripts/host/github/check-github.sh`, from
//! v0.13.1 on: every job of a workflow under `.github/workflows/` calls the runner
//! `scripts/check-all.sh` on a one-line `run: bash scripts/check-all.sh` step and runs no other
//! script itself, and the required checks `CONTRIBUTING.md` names between its markers name the jobs
//! of `checks.yml`, a job with a matrix by its check runs. A workflow the runner names on a
//! `# Not a gate:` line is exempt, while each script it runs must be one the runner runs, by a
//! `run` line or as a script the host loop finds. Before v0.13.1 the rule `docs/check-lists` held
//! the workflows, and this rule reports nothing.
//!
//! The reading of the `# Not a gate:` lines, of the jobs and their matrices, and of the required
//! checks, which the bash moved here unchanged, is shared with `docs/check-lists` in
//! `src/check_lists.rs`; the job loop is this rule's own, as the bash's counts the runner's calls.

use super::{HOST_ADAPTERS, Input, Inputs, Rule, read_lines};
use crate::adr::show;
use crate::bash::is_space;
use crate::check_lists::{
    CHECK_ALL, CHECKS, compared, finding_of, is_script_byte, job_line, key_line, not_gate,
    required_checks, run_line_script, script_at, space_then, strategy_matrix,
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
              workflows.",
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
    let mut workflows = Workflows::default();
    for (rel, text) in &lists.workflows {
        let is_checks = rel == CHECKS;
        let text = if is_checks { checks } else { text };
        let is_gate = !not_gate.iter().any(|name| name == rel);
        workflows.read_one(rel, text, is_checks, is_gate, &mut found);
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
        text: &[u8],
        is_checks: bool,
        is_gate: bool,
        found: &mut Vec<Finding>,
    ) {
        let mut job: Option<Vec<u8>> = None;
        let mut runner = 0;
        let mut in_jobs = false;
        let mut key: Option<&[u8]> = None;
        let job_done = |job: &mut Option<Vec<u8>>, runner: usize, found: &mut Vec<Finding>| {
            if let Some(name) = job.take()
                && is_gate
                && runner == 0
            {
                found.push(finding(
                    "inline",
                    rel,
                    format!(
                        "job '{}' does not call {CHECK_ALL} on a one-line 'run: bash {CHECK_ALL}' \
                         step — the local gate cannot run what it does",
                        show(&name)
                    ),
                ));
            }
        };
        for line in read_lines(text) {
            if line.starts_with(b"jobs:") {
                in_jobs = true;
                continue;
            }
            if !in_jobs {
                continue;
            }
            if let Some(name) = job_line(line) {
                job_done(&mut job, runner, found);
                job = Some(name.to_vec());
                runner = 0;
                if is_checks {
                    self.jobs.push(name.to_vec());
                }
                key = None;
                continue;
            }
            if let Some(k) = key_line(line) {
                key = Some(k);
            }
            if is_checks
                && strategy_matrix(key, line)
                && let Some(name) = &job
                && !self.matrix_jobs.contains(name)
            {
                self.matrix_jobs.push(name.clone());
            }
            let Some(script) = step_script(line) else {
                continue;
            };
            if script == CHECK_ALL.as_bytes() {
                runner += 1;
            } else if is_gate {
                found.push(finding(
                    "direct",
                    rel,
                    format!(
                        "job '{}' runs {} itself — a gate job calls {CHECK_ALL}, which runs it",
                        show(job.as_deref().unwrap_or_default()),
                        show(script)
                    ),
                ));
            } else {
                self.published.push(script.to_vec());
            }
        }
        job_done(&mut job, runner, found);
    }
}

/// The script a step runs,
/// `run:[[:space:]]+bash[[:space:]]+(scripts/(host/[A-Za-z0-9._-]+/)?[A-Za-z0-9._-]+\.sh)`, the
/// leftmost match and the longest there: a script of `scripts/` or of a host's subdirectory.
fn step_script(line: &[u8]) -> Option<&[u8]> {
    (0..line.len()).find_map(|i| {
        let rest = line[i..].strip_prefix(b"run:")?;
        let rest = space_then(rest, b"bash")?;
        let spaces = rest.iter().take_while(|&&b| is_space(b)).count();
        if spaces == 0 {
            return None;
        }
        let s = &rest[spaces..];
        host_script_at(s).or_else(|| script_at(s, false))
    })
}

/// The script of a host's subdirectory at the start of `s`,
/// `scripts/host/[A-Za-z0-9._-]+/[A-Za-z0-9._-]+\.sh`, as long as it can be.
fn host_script_at(s: &[u8]) -> Option<&[u8]> {
    let rest = s.strip_prefix(b"scripts/host/")?;
    let host = rest.iter().take_while(|&&b| is_script_byte(b)).count();
    if host == 0 || rest.get(host) != Some(&b'/') {
        return None;
    }
    let name = &rest[host + 1..];
    let run = name.iter().take_while(|&&b| is_script_byte(b)).count();
    (4..=run)
        .rev()
        .find(|&end| name[..end].ends_with(b".sh"))
        .map(|end| &s[..b"scripts/host/".len() + host + 1 + end])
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
