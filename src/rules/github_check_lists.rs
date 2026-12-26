//! The rule `github/check-lists` of the template's `scripts/host/github/check-github.sh`: every job
//! of a workflow under `.github/workflows/` runs the list of the runner `scripts/check-all.sh` on a
//! one-line `run: bash scripts/check-all.sh` step, or from v0.14.5 on a one-line `run: nuc gate
//! --ci` step with three variables in double quotes, and runs no other script itself; and the
//! required checks `CONTRIBUTING.md` names between its markers name the jobs of `checks.yml`, a job
//! with a matrix by its check runs. A workflow the runner names on a `# Not a gate:` line is
//! exempt, while each script it runs must be one the runner runs, by a `run` line or as a script
//! the host loop finds. Without the runner, a tree held to the list `nuc` carries names such a
//! workflow under `not_gates` in `nuc.toml` instead, and an entry there on a tree with the runner
//! is the finding `runner` (API-toml-names-no-gate-workflows). There, each script such a workflow
//! runs is one a `run` of a `[[check]]` table names or an entry of the list ports, and any other
//! is the finding `unrun` at `nuc.toml` (API-not-gates-scripts-held).
//!
//! The reading of the `# Not a gate:` lines, the walk of the jobs, their matrices, and their steps'
//! scripts, and the reading of the required checks stand in `src/check_lists.rs`, which
//! `docs/check-lists` shares; the rule decides from them what its
//! bash decides, as it counts the runner's calls.
use super::{EARLIEST, GATE_CI_STEP, GATE_STEP_KEYS, Input, Inputs, Rule, read_lines};
use crate::adr::show;
use crate::bash::{find, is_space};
use crate::check_lists::{
    CHECK_ALL, CHECKS, GUIDE, TOML, Walk, compared, finding_of, gate_ci_step, indented_key,
    job_line, key_at, key_line, line_script, not_gate, not_gates_declared, required_checks,
    run_line_script, skip_spaces, strategy_matrix, walk,
};
use crate::config::Version;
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
        "optional",
        "shell",
        "operator",
        "runner",
    ],
    explain: "Every job of a workflow under .github/workflows/ runs the list of the local \
              runner scripts/check-all.sh on a one-line 'run: bash scripts/check-all.sh' step, \
              or, from v0.14.5, 'run: nuc gate --ci', and runs no other script itself: a second \
              list drifts from the first, and a job off the list does work the local gate cannot. \
              From v0.15.0, that step has no 'if:', 'continue-on-error:', 'shell:', or \
              'working-directory:', its job no 'if:', 'continue-on-error:', or 'needs:', and \
              nothing follows its arguments: a gate that is skipped, or fails and passes, decides \
              nothing. Without the runner, the step runs the list nuc carries. The required \
              checks between the 'required-checks' markers of CONTRIBUTING.md name the jobs of \
              checks.yml, a job with a matrix by its check runs. A workflow that is no gate, on a \
              '# Not a gate:' line of the runner or under 'not_gates' of nuc.toml without it, may \
              run its own commands, each script one the gate runs; with the runner, an entry \
              under 'not_gates' is not read and fails.",
    reads: &[
        Input::Contributing,
        Input::CheckLists,
        Input::Release,
        Input::Toml,
    ],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

fn finding(reason: &'static str, file: &str, message: String) -> Finding {
    finding_of(RULE_ID, reason, file, message)
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    let lists = &inputs.check_lists;
    // A tree held to a list nuc carries, by the release of that list, is held to it
    // (API-rules-read-list-without-scripts §3).
    let list = inputs.held;
    let (checks, all, text) = match (list, &lists.checks, inputs.contributing.as_deref()) {
        (Some(_), Some(checks), Some(text)) => (checks.as_slice(), &[][..], text),
        (Some(_), checks, _) => {
            let file = if checks.is_none() { CHECKS } else { GUIDE };
            return vec![finding(
                "absent",
                file,
                "not found — the check lists cannot be compared".to_owned(),
            )];
        }
        (None, ..) => match compared(RULE_ID, lists, inputs.contributing.as_deref()) {
            Ok(files) => files,
            Err(absent) => return vec![absent],
        },
    };
    let mut found = Vec::new();
    // Without the runner, `nuc.toml` names the workflows that are no gate; with it, the runner's
    // lines do, and an entry of `nuc.toml` is not read (API-toml-names-no-gate-workflows §2, §3).
    let declared = inputs
        .toml
        .as_ref()
        .map_or(&[][..], |config| config.not_gates.as_slice());
    let not_gate = if list.is_some() {
        not_gates_declared(RULE_ID, declared, lists, &mut found)
    } else {
        let names = not_gate(RULE_ID, all, lists, &mut found);
        for name in declared {
            found.push(finding(
                "runner",
                TOML,
                format!(
                    "'not_gates' entry '{name}' is not read on a tree with the runner — a \
                     '# Not a gate:' line of {CHECK_ALL} names a workflow that is no gate there"
                ),
            ));
        }
        names
    };
    let mut workflows = Workflows {
        gate_ci: inputs.carries_at_least(GATE_CI_STEP),
        list,
        ..Workflows::default()
    };
    let from_v0_15_0 = inputs.carries_at_least(GATE_STEP_KEYS);
    for (rel, text) in &lists.workflows {
        let is_checks = rel == CHECKS;
        let text = if is_checks { checks } else { text };
        let is_gate = !not_gate.iter().any(|name| name == rel);
        if from_v0_15_0 {
            workflows.read_from_v0_15_0(rel, text, is_checks, is_gate, &mut found);
        } else {
            workflows.read_one(rel, walk(text), is_checks, is_gate, &mut found);
        }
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
    if let Some(release) = list {
        held_to_tables(inputs, release, &workflows.published, &mut found);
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

/// On a tree held to the list of `release`, each script a workflow under `not_gates` runs is held
/// to a `run` of a `[[check]]` table, or to an entry of that list by the script it ports, and any
/// other is `unrun` at `nuc.toml` (API-not-gates-scripts-held §3, §4).
fn held_to_tables(
    inputs: &Inputs,
    release: Version,
    published: &[Vec<u8>],
    found: &mut Vec<Finding>,
) {
    let tables = inputs
        .toml
        .as_ref()
        .map_or(&[][..], |config| config.checks.as_slice());
    let ported = ported_by(release);
    for s in published {
        let run = tables.iter().any(|check| {
            std::iter::once(&check.program)
                .chain(&check.args)
                .any(|word| word.as_bytes() == s.as_slice())
        });
        if !run && !ported.contains(&s.as_slice()) {
            found.push(finding(
                "unrun",
                TOML,
                format!(
                    "no [[check]] runs '{}' and no entry of template release v{release} ports it, \
                     though a workflow under 'not_gates' runs it — CI and the local gate disagree",
                    show(s)
                ),
            ));
        }
    }
}

/// The scripts an entry of the list of `release` ports, by the table of the scripts `nuc gate`
/// ports; none for a release without a list.
fn ported_by(release: Version) -> Vec<&'static [u8]> {
    let Some(list) = crate::gate::lists::list_for(release) else {
        return Vec::new();
    };
    crate::gate::PORTED
        .iter()
        .filter(|(_, port)| list.entries.iter().any(|entry| entry.port == *port))
        .map(|(script, _)| script.as_bytes())
        .collect()
}

/// What the workflows say: the jobs of `checks.yml`, those with a matrix, and every script a step
/// of a workflow that is no gate runs, in order; whether the tree is checked as the bash of
/// v0.14.5 or later, which counts a `nuc gate --ci` step as a run of the runner's list and words
/// its findings so; and the release whose list `nuc` carries, on a tree without the runner that
/// is held to it.
#[derive(Default)]
struct Workflows {
    gate_ci: bool,
    list: Option<Version>,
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
            let mut runner = usize::from(self.gate_ci && job.gate_ci);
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
                let step = if self.gate_ci {
                    format!(
                        "does not run the list of {CHECK_ALL} on a one-line 'run: bash \
                         {CHECK_ALL}' or 'run: nuc gate --ci' step"
                    )
                } else {
                    format!("does not call {CHECK_ALL} on a one-line 'run: bash {CHECK_ALL}' step")
                };
                found.push(finding(
                    "inline",
                    rel,
                    format!(
                        "job '{}' {step} — the local gate cannot run what it does",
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
                    "job '{}' runs {} itself — a gate job {} {CHECK_ALL}, which runs it",
                    show(job),
                    show(script),
                    if self.gate_ci {
                        "runs the list of"
                    } else {
                        "calls"
                    }
                ),
            ));
        } else {
            self.published.push(script.to_vec());
        }
        false
    }
}

// The reading of a workflow by the template's bash of v0.15.0, `check_check_lists` at the last
// runner of that release (hivevm/nuc#148), line by line as its loop reads it. A gate step that may
// be skipped or fail green is `optional`, one with its own shell or directory is `shell`, and a
// run of the runner whose words go on after its arguments or on a deeper line is `operator`. A
// step is an item of the job's `steps:` list at the indentation of its first item, its keys two
// columns further in, the first on the item's line; a key of the workflow, such as `defaults:`, is
// no key of the step. A step runs a script only where its line opens with the `run:`. On a tree
// without the runner that is held to the list `nuc` carries, only a `nuc gate --ci` step runs it,
// every workflow that `not_gates` of `nuc.toml` does not name is a gate, and a
// `bash scripts/check-all.sh` step is a script run beside it (API-rules-read-list-without-scripts
// §3, API-toml-names-no-gate-workflows §2).

/// The job keys that keep a gate job from deciding.
const JOB_KEYS: [&[u8]; 3] = [b"if", b"continue-on-error", b"needs"];

/// The state of the bash's loop over one workflow.
struct Reading<'a, 'w> {
    rel: &'a str,
    is_gate: bool,
    workflows: &'w mut Workflows,
    found: &'w mut Vec<Finding>,
    job: &'a [u8],
    runner: usize,
    job_keys: Vec<&'a [u8]>,
    step_ind: Option<usize>,
    in_step: bool,
    step_gate: bool,
    step_keys: Vec<&'a [u8]>,
    run_col: Option<usize>,
}

impl Workflows {
    /// One workflow as the bash of v0.15.0 reads it, each finding in the order it adds them.
    fn read_from_v0_15_0<'a>(
        &mut self,
        rel: &'a str,
        text: &'a [u8],
        is_checks: bool,
        is_gate: bool,
        found: &mut Vec<Finding>,
    ) {
        let mut r = Reading {
            rel,
            is_gate,
            workflows: self,
            found,
            job: b"",
            runner: 0,
            job_keys: Vec::new(),
            step_ind: None,
            in_step: false,
            step_gate: false,
            step_keys: Vec::new(),
            run_col: None,
        };
        let mut in_jobs = false;
        let mut key: Option<&[u8]> = None;
        for line in read_lines(text) {
            if line.starts_with(b"jobs:") {
                in_jobs = true;
                continue;
            }
            if line.first().is_some_and(|&b| !is_space(b) && b != b'#') {
                in_jobs = false;
            }
            if !in_jobs {
                continue;
            }
            r.continued(line);
            if let Some(name) = job_line(line) {
                r.job_done();
                r.job = name;
                r.runner = 0;
                if is_checks {
                    r.workflows.jobs.push(name.to_vec());
                }
                key = None;
                continue;
            }
            if let Some(k) = key_line(line) {
                key = Some(k);
                r.step_done();
                r.step_ind = None;
                if !r.job.is_empty() && JOB_KEYS.contains(&k) {
                    r.job_keys.push(k);
                }
            }
            r.step_line(key, line);
            if is_checks
                && !r.job.is_empty()
                && strategy_matrix(key, line)
                && !r.workflows.matrix_jobs.iter().any(|j| j == r.job)
            {
                r.workflows.matrix_jobs.push(r.job.to_vec());
            }
            if gate_ci_step(line) {
                r.ran(line);
                continue;
            }
            let Some((script, rest)) = line_script(line) else {
                continue;
            };
            r.script(script, rest, line);
        }
        r.job_done();
    }
}

impl<'a> Reading<'a, '_> {
    fn add(&mut self, reason: &'static str, message: String) {
        self.found.push(finding(reason, self.rel, message));
    }

    /// The name of the list a gate job runs, in the findings that name it.
    fn list(&self) -> String {
        self.workflows.list.map_or_else(
            || CHECK_ALL.to_owned(),
            |release| format!("template release v{release}"),
        )
    }

    /// The line after a run of the list: one indented deeper than its `run:` carries the run's
    /// value on, as YAML folds a plain scalar. A blank line or a comment waits for the next.
    fn continued(&mut self, line: &[u8]) {
        let Some(col) = self.run_col else {
            return;
        };
        let rest = skip_spaces(line);
        if rest.is_empty() || rest[0] == b'#' {
            return;
        }
        self.run_col = None;
        let spaces = line.iter().take_while(|&&b| b == b' ').count();
        if spaces > col && self.is_gate {
            let message = format!(
                "job '{}' runs the list on a 'run:' that goes on on the next line — the step's \
                 words end on its line, or a red gate may pass (NUC-host-is-an-adapter §4)",
                show(self.job)
            );
            self.add("operator", message);
        }
    }

    /// A step of the job opens on an item of its `steps:` at the indentation of the first, and
    /// gathers the keys two columns in from its `- `.
    fn step_line(&mut self, key: Option<&[u8]>, line: &'a [u8]) {
        if !self.job.is_empty()
            && key == Some(b"steps")
            && let Some((ind, rest)) = item(line)
            && self.step_ind.is_none_or(|at| at == ind)
        {
            self.step_ind = Some(ind);
            self.step_done();
            self.in_step = true;
            if let Some(k) = key_at(rest) {
                self.step_keys.push(k);
            }
        } else if self.in_step
            && let Some(at) = self.step_ind
            && let Some(k) = indented_key(line, at + 2)
        {
            self.step_keys.push(k);
        }
    }

    /// A run of the list on the line: the job runs it, the step is a gate step, and the next line
    /// must not carry it on deeper than its `run:`.
    fn ran(&mut self, line: &[u8]) {
        self.runner += 1;
        self.step_gate = true;
        self.run_col = find(line, b"run:");
    }

    /// A step that runs a script: the runner, where the tree has one, or a script beside it.
    fn script(&mut self, script: &[u8], rest: &[u8], line: &[u8]) {
        if self.workflows.list.is_none() && script == CHECK_ALL.as_bytes() {
            self.ran(line);
            if self.is_gate
                && let Some(at) = rest.iter().position(|b| b"|&;#<>`()\\".contains(b))
            {
                let message = format!(
                    "job '{}' runs {CHECK_ALL} with '{}' after its arguments — the step's words \
                     end there, or a red gate may pass (NUC-host-is-an-adapter §4)",
                    show(self.job),
                    show(&rest[at..])
                );
                self.add("operator", message);
            }
        } else if self.is_gate {
            let runs = match self.workflows.list {
                None => format!("runs the list of {CHECK_ALL}, which runs it"),
                Some(_) => format!(
                    "runs the list of {} on a one-line 'run: nuc gate --ci' step",
                    self.list()
                ),
            };
            let message = format!(
                "job '{}' runs {} itself — a gate job {runs}",
                show(self.job),
                show(script)
            );
            self.add("direct", message);
        } else {
            self.workflows.published.push(script.to_vec());
        }
    }

    /// The step just read, reported by each of its keys that keeps a gate step from deciding.
    fn step_done(&mut self) {
        if self.in_step && self.step_gate && self.is_gate {
            for k in std::mem::take(&mut self.step_keys) {
                let job = show(self.job);
                let key = show(k);
                match k {
                    b"if" | b"continue-on-error" => self.add(
                        "optional",
                        format!(
                            "job '{job}' runs the list on a step with its own '{key}:' — a gate \
                             that is skipped, or that fails and still passes, decides nothing \
                             (NUC-host-is-an-adapter §4)"
                        ),
                    ),
                    b"shell" | b"working-directory" => self.add(
                        "shell",
                        format!(
                            "job '{job}' runs the list on a step with its own '{key}:' — a gate \
                             step runs the list in the shell and the directory the local gate \
                             runs it in (NUC-host-is-an-adapter §4)"
                        ),
                    ),
                    _ => {}
                }
            }
        }
        self.in_step = false;
        self.step_gate = false;
        self.step_keys.clear();
    }

    /// The job just read: `inline` where no step ran the list, and `optional` by each of its keys
    /// that keeps it from deciding where one did.
    fn job_done(&mut self) {
        self.step_done();
        if !self.job.is_empty() && self.is_gate {
            let job = show(self.job);
            if self.runner == 0 {
                let step = match self.workflows.list {
                    None => format!("'run: bash {CHECK_ALL}' or 'run: nuc gate --ci'"),
                    Some(_) => "'run: nuc gate --ci'".to_owned(),
                };
                let message = format!(
                    "job '{job}' does not run the list of {} on a one-line {step} step — the \
                     local gate cannot run what it does",
                    self.list()
                );
                self.add("inline", message);
            } else {
                for k in std::mem::take(&mut self.job_keys) {
                    let message = format!(
                        "job '{job}' runs the list with '{}:' on the job — a gate that is \
                         skipped, or that fails and still passes, decides nothing \
                         (NUC-host-is-an-adapter §4)",
                        show(k)
                    );
                    self.add("optional", message);
                }
            }
        }
        self.job = b"";
        self.job_keys.clear();
        self.step_ind = None;
    }
}

/// An item of a list, `^( +)-[[:space:]]+(.*)$`: the spaces before its `-`, at least one, and the
/// text after the spaces that follow it.
fn item(line: &[u8]) -> Option<(usize, &[u8])> {
    let ind = line.iter().take_while(|&&b| b == b' ').count();
    if ind == 0 {
        return None;
    }
    let after = line[ind..].strip_prefix(b"-")?;
    let rest = skip_spaces(after);
    (rest.len() < after.len()).then_some((ind, rest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_lists::CheckLists;
    use crate::rules::WITHOUT_SCRIPTS;

    const CHECKS_YML: &str = "jobs:\n  docs:\n    steps:\n      - run: bash scripts/check-all.sh\n";
    const ALL: &str =
        "#!/usr/bin/env bash\nrun \"Documentation consistency\" scripts/check-docs.sh\n";
    const GUIDE_TEXT: &str = "# Contributing\n\n## Repository settings\n\n<!-- required-checks begin -->\n`docs`\n<!-- required-checks end -->\n";

    /// The base tree of the template's table `check-github.txt`, and what a case adds to it, and
    /// the release it is checked as: v0.14.2 unless a test sets another.
    struct Tree {
        release: Option<crate::config::Version>,
        checks: Option<String>,
        all: Option<String>,
        contributing: Option<String>,
        workflows: Vec<(String, String)>,
        hosts: Vec<crate::host::Script>,
        /// The `not_gates` of `nuc.toml`; none gives the rule no `nuc.toml`.
        not_gates: Option<Vec<String>>,
        /// The `[[check]]` tables of `nuc.toml`, read where `not_gates` gives it one.
        declared: Vec<crate::config::Declared>,
    }

    impl Tree {
        fn new() -> Self {
            Self {
                release: Some(EARLIEST),
                checks: Some(CHECKS_YML.to_owned()),
                all: Some(ALL.to_owned()),
                contributing: Some(GUIDE_TEXT.to_owned()),
                workflows: Vec::new(),
                hosts: Vec::new(),
                not_gates: None,
                declared: Vec::new(),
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
                held: crate::rules::held_of(self.release, self.all.is_some()),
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
                toml: self
                    .not_gates
                    .clone()
                    .map(|not_gates| crate::config::Config {
                        minimum: crate::config::Version(0, 13, 0),
                        minimum_text: "0.13.0".to_owned(),
                        rules: Vec::new(),
                        not_gates,
                        checks: self.declared.clone(),
                    }),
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
    /// Verifies: API-releases-from-v0-15-0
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
    /// Verifies: API-releases-from-v0-15-0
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
    /// Verifies: API-releases-from-v0-15-0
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
    /// Verifies: API-releases-from-v0-15-0 API-toml-rules-and-hooks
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

    /// From v0.14.5, and on a tree of `unreleased`, a one-line `nuc gate --ci` step runs the
    /// runner's list for its job, and the findings name both steps; at v0.14.4, the release just
    /// before, and at v0.14.2 the job does not call the runner, in the words of their bash.
    /// Verifies: API-releases-from-v0-15-0
    #[test]
    fn a_gate_ci_step_runs_the_list_from_v0_14_5_and_not_before() {
        let gate = "jobs:\n  docs:\n    steps:\n      - run: nuc gate --verbose --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\"\n";
        for release in [Some(GATE_CI_STEP), None] {
            let mut tree = Tree::new();
            tree.release = release;
            tree.checks = Some(gate.to_owned());
            assert_eq!(tree.messages(), Vec::<String>::new(), "{release:?}");
        }
        for release in [crate::config::Version(0, 14, 4), EARLIEST] {
            let mut tree = Tree::new();
            tree.release = Some(release);
            tree.checks = Some(gate.to_owned());
            assert_eq!(
                tree.messages(),
                [
                    ".github/workflows/checks.yml: job 'docs' does not call scripts/check-all.sh on a one-line 'run: bash scripts/check-all.sh' step — the local gate cannot run what it does [github/check-lists:inline]"
                ],
                "v{release}"
            );
        }
    }

    /// From v0.14.5 a step of two values, a job of another script, and a step without `--ci`
    /// fail in the words of the bash of v0.14.5.
    /// Verifies: API-releases-from-v0-15-0
    #[test]
    fn from_v0_14_5_an_inline_and_a_direct_job_fail_as_the_bash_words_them() {
        let mut tree = Tree::new();
        tree.release = Some(GATE_CI_STEP);
        tree.checks = Some(
            "jobs:\n  docs:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\"\n      - run: bash scripts/check-docs.sh\n  build:\n    steps:\n      - run: nuc gate --verbose\n"
                .to_owned(),
        );
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `build`"));
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job 'docs' runs scripts/check-docs.sh itself — a gate job runs the list of scripts/check-all.sh, which runs it [github/check-lists:direct]",
                ".github/workflows/checks.yml: job 'docs' does not run the list of scripts/check-all.sh on a one-line 'run: bash scripts/check-all.sh' or 'run: nuc gate --ci' step — the local gate cannot run what it does [github/check-lists:inline]",
                ".github/workflows/checks.yml: job 'build' does not run the list of scripts/check-all.sh on a one-line 'run: bash scripts/check-all.sh' or 'run: nuc gate --ci' step — the local gate cannot run what it does [github/check-lists:inline]",
            ]
        );
    }

    /// From v0.15.0 a gate step's own `if:` or `continue-on-error:` and its job's `if:`,
    /// `continue-on-error:`, or `needs:` are `optional`, its own `shell:` or `working-directory:`
    /// is `shell`, each once per key; at v0.14.5, the release just before, none of them is
    /// reported, in the words of their bash.
    /// Verifies: API-releases-from-v0-15-0
    #[test]
    fn from_v0_15_0_a_gate_step_or_job_that_may_be_skipped_is_optional() {
        let checks = "jobs:\n  docs:\n    needs: build\n    if: always()\n    continue-on-error: true\n    steps:\n      - uses: actions/checkout@v4\n      - if: always()\n        continue-on-error: true\n        shell: bash\n        working-directory: x\n        run: bash scripts/check-all.sh\n";
        let mut tree = Tree::new();
        tree.checks = Some(checks.to_owned());
        tree.release = Some(GATE_STEP_KEYS);
        let step = |key: &str, reason: &str, why: &str| {
            format!(
                ".github/workflows/checks.yml: job 'docs' runs the list on a step with its own \
                 '{key}:' — {why} (NUC-host-is-an-adapter §4) [github/check-lists:{reason}]"
            )
        };
        let skipped = "a gate that is skipped, or that fails and still passes, decides nothing";
        let shell =
            "a gate step runs the list in the shell and the directory the local gate runs it in";
        let job = |key: &str| {
            format!(
                ".github/workflows/checks.yml: job 'docs' runs the list with '{key}:' on the job \
                 — {skipped} (NUC-host-is-an-adapter §4) [github/check-lists:optional]"
            )
        };
        assert_eq!(
            tree.messages(),
            [
                step("if", "optional", skipped),
                step("continue-on-error", "optional", skipped),
                step("shell", "shell", shell),
                step("working-directory", "shell", shell),
                job("needs"),
                job("if"),
                job("continue-on-error"),
            ]
        );
        tree.release = Some(GATE_CI_STEP);
        assert_eq!(tree.messages(), Vec::<String>::new());
    }

    /// From v0.15.0 a `shell:` under `defaults:` of the job or of the workflow is no key of the
    /// step, nor a key of a step that does not run the list, and a deeper item is no step.
    /// Verifies: API-releases-from-v0-15-0
    #[test]
    fn from_v0_15_0_a_shell_of_the_defaults_or_another_step_passes() {
        let mut tree = Tree::new();
        tree.release = Some(GATE_STEP_KEYS);
        tree.checks = Some(
            "defaults:\n  run:\n    shell: bash\njobs:\n  docs:\n    defaults:\n      run:\n        shell: bash\n        working-directory: x\n    steps:\n      - name: setup\n        if: always()\n        shell: bash\n        run: make\n      - run: bash scripts/check-all.sh\n        with:\n          - if: x\n"
                .to_owned(),
        );
        assert_eq!(tree.messages(), Vec::<String>::new());
    }

    /// From v0.15.0 a run of the runner with an operator or a comment after its arguments, and a
    /// run of the list whose value goes on on a deeper line, are `operator`; a comment or a blank
    /// line between waits for the next line, and one no deeper than the `run:` passes. A step of
    /// the runner whose line does not open with its `run:` runs no script; at v0.14.5 it does.
    /// Verifies: API-releases-from-v0-15-0
    #[test]
    fn from_v0_15_0_an_operator_after_the_runner_or_on_a_deeper_line_fails() {
        let mut tree = Tree::new();
        tree.release = Some(GATE_STEP_KEYS);
        tree.checks = Some(
            "jobs:\n  docs:\n    steps:\n      - run: bash scripts/check-all.sh || true\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n\n# c\n          || true\n      - run: bash scripts/check-all.sh\n      - run: make\n"
                .to_owned(),
        );
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job 'docs' runs scripts/check-all.sh with '|| true' after its arguments — the step's words end there, or a red gate may pass (NUC-host-is-an-adapter §4) [github/check-lists:operator]",
                ".github/workflows/checks.yml: job 'docs' runs the list on a 'run:' that goes on on the next line — the step's words end on its line, or a red gate may pass (NUC-host-is-an-adapter §4) [github/check-lists:operator]",
            ]
        );
        let prefixed =
            "jobs:\n  docs:\n    steps:\n      - name: x; run: bash scripts/check-all.sh\n";
        let mut tree = Tree::new();
        tree.checks = Some(prefixed.to_owned());
        tree.release = Some(GATE_CI_STEP);
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.release = Some(GATE_STEP_KEYS);
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job 'docs' does not run the list of scripts/check-all.sh on a one-line 'run: bash scripts/check-all.sh' or 'run: nuc gate --ci' step — the local gate cannot run what it does [github/check-lists:inline]"
            ]
        );
    }

    /// On a tree of v0.15.0 without the runner, the workflows are held to the list `nuc` carries: a
    /// `nuc gate --ci` step runs it and nothing is `absent`, while a step of the runner is a script
    /// run beside it, and a job without a `nuc gate --ci` step is `inline`. A tree of `unreleased`
    /// without the runner is held to the newest list, as `nuc gate` runs it. A tree of v0.14.5
    /// without the runner reports `absent` as before, and so does one of v0.15.0 without
    /// `checks.yml` or the guide.
    /// Verifies: API-rules-read-list-without-scripts API-releases-from-v0-15-0
    #[test]
    fn without_the_runner_a_tree_of_v0_15_0_is_held_to_the_list_nuc_carries() {
        let gate = "jobs:\n  docs:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n";
        let release = Some(WITHOUT_SCRIPTS);
        let mut tree = Tree::new();
        tree.release = release;
        tree.all = None;
        tree.checks = Some(gate.to_owned());
        assert_eq!(tree.messages(), Vec::<String>::new(), "{release:?}");
        tree.checks = Some(CHECKS_YML.to_owned());
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job 'docs' runs scripts/check-all.sh itself — a gate job runs the list of template release v0.15.0 on a one-line 'run: nuc gate --ci' step [github/check-lists:direct]",
                ".github/workflows/checks.yml: job 'docs' does not run the list of template release v0.15.0 on a one-line 'run: nuc gate --ci' step — the local gate cannot run what it does [github/check-lists:inline]",
            ],
            "{release:?}"
        );
        let absent = |file: &str| {
            format!(
                "{file}: not found — the check lists cannot be compared [github/check-lists:absent]"
            )
        };
        let mut tree = Tree::new();
        tree.release = Some(GATE_CI_STEP);
        tree.all = None;
        assert_eq!(tree.messages(), [absent(CHECK_ALL)]);
        tree.release = Some(WITHOUT_SCRIPTS);
        let held = tree.messages();
        assert!(!held.contains(&absent(CHECK_ALL)), "{held:?}");
        tree.release = None;
        assert_eq!(tree.messages(), held);
        let patch =
            crate::config::Version(WITHOUT_SCRIPTS.0, WITHOUT_SCRIPTS.1, WITHOUT_SCRIPTS.2 + 1);
        tree.release = Some(patch);
        assert_eq!(
            tree.messages(),
            held,
            "v{patch} is read as v{WITHOUT_SCRIPTS}"
        );
        tree.release = Some(WITHOUT_SCRIPTS);
        tree.contributing = None;
        assert_eq!(tree.messages(), [absent(GUIDE)]);
        tree.checks = None;
        assert_eq!(tree.messages(), [absent(CHECKS)]);
    }

    /// On a tree held to the list, `not_gates` of `nuc.toml` frees a workflow from the gate as a
    /// `# Not a gate:` line did, each entry checked as such a line, at `nuc.toml`, and the
    /// required checks are still compared; on a tree with the runner, an entry fails `runner`
    /// and the runner's lines still decide.
    /// Verifies: API-toml-names-no-gate-workflows
    #[test]
    fn the_workflows_nuc_toml_names_are_no_gate_without_the_runner_and_unread_with_it() {
        let gate = "jobs:\n  docs:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n";
        let release = ".github/workflows/release.yml";
        let publish = "jobs:\n  publish:\n    steps:\n      - run: cargo publish\n";
        let mut tree = Tree::new();
        tree.release = Some(WITHOUT_SCRIPTS);
        tree.all = None;
        tree.checks = Some(gate.to_owned());
        tree.workflows = vec![(release.to_owned(), publish.to_owned())];
        let inline = ".github/workflows/release.yml: job 'publish' does not run the list of template release v0.15.0 on a one-line 'run: nuc gate --ci' step — the local gate cannot run what it does [github/check-lists:inline]";
        assert_eq!(tree.messages(), [inline]);
        tree.not_gates = Some(Vec::new());
        assert_eq!(tree.messages(), [inline]);
        tree.not_gates = Some(vec![release.to_owned()]);
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.not_gates = Some(vec![
            release.to_owned(),
            CHECKS.to_owned(),
            ".github/workflows/gone.yml".to_owned(),
            "release.yml".to_owned(),
        ]);
        assert_eq!(
            tree.messages(),
            [
                "nuc.toml: 'not_gates' entry '.github/workflows/checks.yml' names the workflow of the required checks [github/check-lists:gate]",
                "nuc.toml: 'not_gates' entry '.github/workflows/gone.yml' names no workflow of this repository [github/check-lists:nonworkflow]",
                "nuc.toml: 'not_gates' entry 'release.yml' names no workflow of this repository [github/check-lists:nonworkflow]",
            ]
        );
        // The required checks are still compared.
        tree.not_gates = Some(vec![release.to_owned()]);
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`lint`"));
        let keys: Vec<String> = tree
            .findings()
            .into_iter()
            .map(|f| format!("{}:{}", f.rule, f.reason))
            .collect();
        assert_eq!(
            keys,
            [
                "github/check-lists:unreported",
                "github/check-lists:ungated"
            ]
        );

        // With the runner, the `# Not a gate:` lines decide and an entry of nuc.toml fails.
        let mut tree = Tree::new();
        tree.workflows = vec![(release.to_owned(), publish.to_owned())];
        tree.not_gates = Some(vec![release.to_owned()]);
        let runner = "nuc.toml: 'not_gates' entry '.github/workflows/release.yml' is not read on a tree with the runner — a '# Not a gate:' line of scripts/check-all.sh names a workflow that is no gate there [github/check-lists:runner]";
        let messages = tree.messages();
        assert!(messages.contains(&runner.to_owned()), "{messages:?}");
        assert!(
            messages
                .iter()
                .any(|m| m.ends_with("[github/check-lists:inline]")),
            "{messages:?}"
        );
        tree.all = Some(format!("{ALL}# Not a gate: {release}\n"));
        assert_eq!(tree.messages(), [runner]);
    }

    /// On a tree held to the list, a script a workflow under `not_gates` runs is held to a `run`
    /// of a `[[check]]` table or to an entry of the list by the script it ports, and one that
    /// neither holds fails at `nuc.toml`; a tree of v0.14.5 with its runner is held to the runner's
    /// `run` lines, as its bash holds it.
    /// Verifies: API-not-gates-scripts-held
    #[test]
    fn a_script_a_workflow_under_not_gates_runs_is_held_to_a_table_or_the_list_nuc_carries() {
        let gate = "jobs:\n  docs:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n";
        let release = ".github/workflows/release.yml";
        let runs =
            |script: &str| format!("jobs:\n  publish:\n    steps:\n      - run: bash {script}\n");
        let mut tree = Tree::new();
        tree.release = Some(WITHOUT_SCRIPTS);
        tree.all = None;
        tree.checks = Some(gate.to_owned());
        tree.not_gates = Some(vec![release.to_owned()]);
        tree.workflows = vec![(release.to_owned(), runs("scripts/release.sh"))];
        assert_eq!(
            tree.messages(),
            [
                "nuc.toml: no [[check]] runs 'scripts/release.sh' and no entry of template release v0.15.0 ports it, though a workflow under 'not_gates' runs it — CI and the local gate disagree [github/check-lists:unrun]"
            ]
        );
        let table = |program: &str, args: &[&str]| crate::config::Declared {
            line: 1,
            label: "Release".to_owned(),
            program: program.to_owned(),
            args: args.iter().map(|&a| a.to_owned()).collect(),
            files: Vec::new(),
            sensor: false,
            alone: false,
        };
        tree.declared = vec![table("bash", &["scripts/release.sh", "--dry-run"])];
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.declared = vec![table("scripts/release.sh", &[])];
        assert_eq!(tree.messages(), Vec::<String>::new());
        tree.declared = vec![table("bash", &["scripts/other.sh"])];
        assert_eq!(tree.messages().len(), 1);
        // A script an entry of the list ports, a host's among them, is held by that entry.
        tree.declared = Vec::new();
        for script in [
            "scripts/check-docs.sh",
            "scripts/host/github/check-github.sh",
        ] {
            tree.workflows = vec![(release.to_owned(), runs(script))];
            assert_eq!(tree.messages(), Vec::<String>::new(), "{script}");
        }
        // A script the list ports no entry of fails: `scripts/check-shell.sh` runs as bash.
        tree.workflows = vec![(release.to_owned(), runs("scripts/check-shell.sh"))];
        assert_eq!(tree.messages().len(), 1);

        // Pin: v0.14.5 with its runner holds the script to the runner's `run` lines, at the
        // runner, and reads no table.
        let mut tree = Tree::new();
        tree.release = Some(GATE_CI_STEP);
        tree.all = Some(format!("{ALL}# Not a gate: {release}\n"));
        tree.workflows = vec![(release.to_owned(), runs("scripts/release.sh"))];
        tree.not_gates = Some(Vec::new());
        tree.declared = vec![table("bash", &["scripts/release.sh"])];
        assert_eq!(
            tree.messages(),
            [
                "scripts/check-all.sh: does not run 'scripts/release.sh', which a workflow that is no gate runs — CI and the local gate disagree [github/check-lists:unrun]"
            ]
        );
        tree.all = Some(format!(
            "{ALL}run \"Release\" scripts/release.sh\n# Not a gate: {release}\n"
        ));
        assert_eq!(tree.messages(), Vec::<String>::new());
    }
}
