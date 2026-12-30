//! The rule `github/check-lists` of the template's `scripts/host/github/check-github.sh`, as the
//! last runner of v0.15.0 read it on a tree held to the list `nuc` carries: every job of a workflow
//! under `.github/workflows/` runs that list on a one-line `run: nuc gate --ci` step with three
//! variables in double quotes, and runs no other script itself; and the required checks
//! `CONTRIBUTING.md` names between its markers name the jobs of `checks.yml`, a job with a matrix
//! by its check runs. A workflow `not_gates` of `nuc.toml` names is exempt
//! (API-toml-minimum-rules-workflows), while each script it runs is one a `run` of a `[[check]]`
//! table names or an entry of the list ports, and any other is the finding `unrun` at `nuc.toml`
//! (API-check-lists-hold-every-gate). Every tree the floor keeps is held to the list
//! (API-floor-at-v0-16-0 §1).
//!
//! The walk of the jobs, their matrices, and their steps' scripts, and the reading of the required
//! checks stand in `src/check_lists.rs`; the rule decides from them what its bash decided.
use super::{EARLIEST, Input, Inputs, Rule, read_lines};
use crate::adr::show;
use crate::bash::{find, is_space};
use crate::check_lists::{
    CHECKS, GUIDE, TOML, UNDECIDING_JOB_KEYS, UNDECIDING_STEP_KEYS, finding_of, gate_ci_only,
    gate_run, indented_key, job_line, key_at, key_line, line_script, not_gates_declared,
    required_checks, run_key, skip_spaces, strategy_matrix,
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
        "missed",
        "label",
    ],
    explain: "Every job of a workflow under .github/workflows/ runs the list nuc carries on a \
              one-line 'run: nuc gate --ci' step, and runs no other script itself: a second list \
              drifts from the first, and a job off the list does work the local gate cannot. That \
              step has no 'if:', 'continue-on-error:', 'shell:', or 'working-directory:', its job \
              no 'if:', 'continue-on-error:', or 'needs:', and nothing follows its arguments: a \
              gate that is skipped, or fails and passes, decides nothing. The required checks \
              between the 'required-checks' markers of CONTRIBUTING.md name the jobs of \
              checks.yml, a job with a matrix by its check runs. A workflow that is no gate, under \
              'not_gates' of nuc.toml, may run its own commands, each script one the gate runs. \
              Gate jobs may split the list by --only: then each check of it runs in some job. A \
              tree without .github/ reports nothing.",
    decides: &["NUC-checks-run-by-nuc §3", "NUC-host-is-an-adapter §4"],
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
    // A tree without `.github/` has no workflow to compare
    // (API-tree-without-adapter-reports-nothing §3).
    if lists.without_adapter {
        return Vec::new();
    }
    // Every tree the floor keeps is held to the list nuc carries, of the release it is read as
    // (API-check-lists-hold-every-gate §3).
    let carried = inputs.release.unwrap_or_else(crate::placement::newest);
    let list = crate::gate::lists::list_for(carried).map_or(EARLIEST, |list| list.release);
    let (Some(checks), Some(text)) = (&lists.checks, inputs.contributing.as_deref()) else {
        let file = if lists.checks.is_none() {
            CHECKS
        } else {
            GUIDE
        };
        return vec![finding(
            "absent",
            file,
            "not found — the check lists cannot be compared".to_owned(),
        )];
    };
    let mut found = Vec::new();
    // `nuc.toml` names the workflows that are no gate (API-toml-minimum-rules-workflows §12).
    let declared = inputs
        .toml
        .as_ref()
        .map_or(&[][..], |config| config.not_gates.as_slice());
    let not_gate = not_gates_declared(RULE_ID, declared, lists, &mut found);
    let mut workflows = Workflows {
        list,
        whole: false,
        named: Vec::new(),
        jobs: Vec::new(),
        matrix_jobs: Vec::new(),
        published: Vec::new(),
    };
    for (rel, text) in &lists.workflows {
        let is_checks = rel == CHECKS;
        let text = if is_checks { checks.as_slice() } else { text };
        let is_gate = !not_gate.iter().any(|name| name == rel);
        workflows.read_from_v0_15_0(rel, text, is_checks, is_gate, &mut found);
    }
    if workflows.jobs.is_empty() {
        found.push(finding(
            "jobless",
            CHECKS,
            "no jobs found under 'jobs:' — the check lists cannot be compared".to_owned(),
        ));
        return found;
    }
    held_to_tables(inputs, list, &workflows.published, &mut found);
    held_to_jobs(inputs, &workflows, &mut found);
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
/// other is `unrun` at `nuc.toml` (API-check-lists-hold-every-gate §6, §4).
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

/// Where the gate steps of `checks.yml` split the list by `--only`, and none runs it whole, each
/// entry of the list runs in some job by its label, or is `missed`; one whose rules `nuc.toml`
/// all leaves off needs none. A label of `--only` that names no entry and no check `nuc.toml`
/// declares is `label` (API-check-lists-hold-every-gate §3).
fn held_to_jobs(inputs: &Inputs, workflows: &Workflows, found: &mut Vec<Finding>) {
    if workflows.named.is_empty() {
        return;
    }
    let Some(list) = crate::gate::lists::list_for(workflows.list) else {
        return;
    };
    let config = inputs.toml.as_ref();
    let on = |rule: &&str| config.is_none_or(|config| config.rules.iter().any(|on| on == rule));
    let named = |label: &str| workflows.named.iter().any(|named| named == label);
    for entry in list.entries.iter().filter(|_| !workflows.whole) {
        let off = match entry.port {
            crate::gate::Port::Rules(rules) => !rules.iter().any(on),
            _ => false,
        };
        if !off && !named(entry.label) {
            found.push(finding(
                "missed",
                CHECKS,
                format!(
                    "no job runs the check '{}' of the list of template release v{}, by the whole \
                     list or by its label after --only — a check of the local gate that no job \
                     runs holds nowhere in CI (API-check-lists-hold-every-gate §3)",
                    entry.label, list.release
                ),
            ));
        }
    }
    let declared = config.map_or(&[][..], |config| config.checks.as_slice());
    let mut seen: Vec<&str> = Vec::new();
    for label in &workflows.named {
        let known = list.entries.iter().any(|entry| entry.label == label)
            || declared.iter().any(|check| check.label == *label);
        if !known && !seen.contains(&label.as_str()) {
            seen.push(label);
            found.push(finding(
                "label",
                CHECKS,
                format!(
                    "a gate step runs --only '{label}', which names no check of the list and none \
                     nuc.toml declares — the step runs nothing it means to \
                     (API-check-lists-hold-every-gate §3)"
                ),
            ));
        }
    }
}

/// The scripts an entry of the list of `release` ports, each by the script the entry names; none
/// for a release without a list. The entry of the documentation rules of v0.17.0 names
/// `scripts/check-docs.sh`, whose rules it runs but `docs/check-lists`
/// (API-gate-runs-lists-per-release §8); an entry that runs a few rules of another script names
/// none of it.
fn ported_by(release: Version) -> Vec<&'static [u8]> {
    crate::gate::lists::list_for(release).map_or_else(Vec::new, |list| {
        list.entries
            .iter()
            .filter_map(|entry| entry.script)
            .map(str::as_bytes)
            .collect()
    })
}

/// What the workflows say: the jobs of `checks.yml`, those with a matrix, and every script a step
/// of a workflow that is no gate runs, in order; and the release whose list `nuc` carries, which
/// the tree is held to.
struct Workflows {
    list: Version,
    /// Whether a gate step of `checks.yml` runs the whole list.
    whole: bool,
    /// The labels of `--only` of the gate steps of `checks.yml`, in their order.
    named: Vec<String>,
    jobs: Vec<Vec<u8>>,
    matrix_jobs: Vec<Vec<u8>>,
    published: Vec<Vec<u8>>,
}

// The reading of a workflow by the template's bash of v0.15.0, `check_check_lists` at the last
// runner of that release (hivevm/nuc#148), line by line as its loop reads it. A gate step that may
// be skipped or fail green is `optional`, one with its own shell or directory is `shell`, and a
// run of the list whose words go on on a deeper line is `operator`. A step is an item of the
// job's `steps:` list at the indentation of its first item, its keys two columns further in, the
// first on the item's line; a key of the workflow, such as `defaults:`, is no key of the step. A
// step runs a script only where its line opens with the `run:`. Only a `nuc gate --ci` step runs
// the list nuc carries, every workflow that `not_gates` of `nuc.toml` does not name is a gate, and
// a `bash scripts/check-all.sh` step is a script run beside it
// (API-check-lists-hold-every-gate §3, API-toml-minimum-rules-workflows §12).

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
        let lines = read_lines(text);
        // The line of a block scalar of one line that is a gate step, read with its `run:`.
        let mut skip = None;
        for (at, &line) in lines.iter().enumerate() {
            if skip == Some(at) {
                continue;
            }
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
                if !r.job.is_empty() && UNDECIDING_JOB_KEYS.iter().any(|key| key.as_bytes() == k) {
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
            if let Some(labels) = gate_ci_only(line) {
                r.ran(line, is_checks, labels);
                continue;
            }
            if let Some((labels, content)) = block_gate(&lines, at) {
                r.ran(line, is_checks, labels);
                r.run_col = None;
                skip = Some(content);
                continue;
            }
            let Some((script, _)) = line_script(line) else {
                continue;
            };
            r.script(script);
        }
        r.job_done();
    }
}

/// The labels of a gate step whose `run:` on line `at` is a block scalar, `|` or `>`, of one line
/// of content deeper than the `run:`, and the index of that line; `None` for any other line. Its
/// command is read as a one-line `run:` is (SEC-gate-jobs-split-declared-checks §8).
fn block_gate(lines: &[&[u8]], at: usize) -> Option<(Vec<String>, usize)> {
    let line = lines[at];
    let value = run_key(line)?;
    if !matches!(skip_spaces(value).first(), Some(b'|' | b'>')) {
        return None;
    }
    let col = find(line, b"run:")?;
    // A `#` line deeper than the `run:` is content of the block in YAML, not a comment.
    let content = |l: &&[u8]| !skip_spaces(l).is_empty();
    let deeper = |l: &[u8]| l.iter().take_while(|&&b| b == b' ').count() > col;
    let mut below = lines[at + 1..]
        .iter()
        .enumerate()
        .filter(|(_, l)| content(l))
        .take_while(|(_, l)| deeper(l));
    let (first, text) = below.next()?;
    if below.next().is_some() {
        return None;
    }
    Some((gate_run(value, &[text])?, at + 1 + first))
}

impl<'a> Reading<'a, '_> {
    fn add(&mut self, reason: &'static str, message: String) {
        self.found.push(finding(reason, self.rel, message));
    }

    /// The name of the list a gate job runs, in the findings that name it.
    fn list(&self) -> String {
        format!("template release v{}", self.workflows.list)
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
    /// must not carry it on deeper than its `run:`. In `checks.yml`, its labels of `--only` are
    /// the entries it runs, none for the whole list (API-check-lists-hold-every-gate §3).
    fn ran(&mut self, line: &[u8], is_checks: bool, labels: Vec<String>) {
        if is_checks {
            if labels.is_empty() {
                self.workflows.whole = true;
            }
            self.workflows.named.extend(labels);
        }
        self.runner += 1;
        self.step_gate = true;
        self.run_col = find(line, b"run:");
    }

    /// A step that runs a script beside the list.
    fn script(&mut self, script: &[u8]) {
        if self.is_gate {
            let runs = format!(
                "runs the list of {} on a one-line 'run: nuc gate --ci' step",
                self.list()
            );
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
                    k if UNDECIDING_STEP_KEYS.iter().any(|key| key.as_bytes() == k) => self.add(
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
                let step = "'run: nuc gate --ci'";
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

    /// The scripts a list ports are those its entries name: the documentation check on every list,
    /// though the list of v0.17.0 runs it without `docs/check-lists`, and no script of the shell
    /// lint, whose rules an entry of their own runs.
    #[test]
    fn a_list_ports_the_scripts_its_entries_name() {
        for at in [EARLIEST, crate::config::Version(0, 17, 0)] {
            let ported = ported_by(at);
            assert!(ported.contains(&&b"scripts/check-docs.sh"[..]), "{at:?}");
            assert!(ported.contains(&&b"scripts/check-hooks.sh"[..]), "{at:?}");
            assert!(!ported.contains(&&b"scripts/check-shell.sh"[..]), "{at:?}");
        }
    }

    const CHECKS_YML: &str =
        "jobs:\n  docs:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n";
    const GUIDE_TEXT: &str = "# Contributing\n\n## Repository settings\n\n<!-- required-checks begin -->\n`docs`\n<!-- required-checks end -->\n";

    /// The base tree of the template's table `check-github.txt` at v0.15.0, held to the list
    /// `nuc` carries, and what a case adds to it, and the release it is checked as.
    struct Tree {
        release: Option<crate::config::Version>,
        checks: Option<String>,
        contributing: Option<String>,
        workflows: Vec<(String, String)>,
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
                contributing: Some(GUIDE_TEXT.to_owned()),
                workflows: Vec::new(),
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
                contributing: self.contributing.clone(),
                check_lists: CheckLists {
                    checks: self.checks.clone().map(String::into_bytes),
                    check_all: None,
                    workflow_files: workflows
                        .iter()
                        .map(|(p, _)| p[".github/workflows/".len()..].to_owned())
                        .collect(),
                    workflows,
                    scripts: Vec::new(),
                    hosts: Vec::new(),
                    without_adapter: false,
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
                        lanes: crate::config::Lanes::default(),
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

        fn keys(&self) -> Vec<String> {
            self.findings()
                .into_iter()
                .map(|f| format!("{}:{}", f.rule, f.reason))
                .collect()
        }
    }

    #[test]
    fn the_base_tree_of_the_table_passes() {
        assert_eq!(Tree::new().messages(), Vec::<String>::new());
    }

    /// The keys of the lists that disagree: a required check that is no job and a job no
    /// required check names, a `not_gates` entry of the required checks' workflow or of no
    /// workflow, a check run of a job without a matrix, and a guide that names no job.
    /// Verifies: API-toml-minimum-rules-workflows
    #[test]
    fn the_lists_that_disagree_end_in_their_keys() {
        let mut tree = Tree::new();
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`build`"));
        assert_eq!(
            tree.keys(),
            [
                "github/check-lists:unreported",
                "github/check-lists:ungated"
            ]
        );
        for (entry, key) in [
            (CHECKS, "github/check-lists:gate"),
            (
                ".github/workflows/gone.yml",
                "github/check-lists:nonworkflow",
            ),
        ] {
            let mut tree = Tree::new();
            tree.not_gates = Some(vec![entry.to_owned()]);
            assert_eq!(tree.keys(), [key], "{entry}");
        }
        let mut tree = Tree::new();
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs (a)`"));
        assert_eq!(tree.keys(), ["github/check-lists:nomatrix"]);
        let mut tree = Tree::new();
        tree.contributing = Some("# P\n".to_owned());
        assert_eq!(tree.keys(), ["github/check-lists:unnamed"]);
    }

    /// A job that runs a script beside the list, the runner's step among them, a job that does
    /// not run the list, and a matrix job named by its bare name, in the words of the bash of
    /// v0.15.0; a `checks.yml` without jobs stops the rule before the required checks.
    /// Verifies: API-floor-at-v0-16-0 API-check-lists-hold-every-gate
    #[test]
    fn a_direct_script_an_inline_job_and_a_bare_matrix_name_fail_as_the_bash_words_them() {
        let gate = "      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n";
        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "jobs:\n  docs:\n    steps:\n{gate}      - run: bash scripts/check-all.sh\n  build:\n    steps:\n      - run: make\n  test:\n    strategy:\n      matrix:\n        os: [a, b]\n    steps:\n{gate}"
        ));
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `build`, `test`"));
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job 'docs' runs scripts/check-all.sh itself — a gate job runs the list of template release v0.16.0 on a one-line 'run: nuc gate --ci' step [github/check-lists:direct]",
                ".github/workflows/checks.yml: job 'build' does not run the list of template release v0.16.0 on a one-line 'run: nuc gate --ci' step — the local gate cannot run what it does [github/check-lists:inline]",
                "CONTRIBUTING.md: required check 'test' is a job with a matrix, which reports as 'test (<values>)' — name each check run [github/check-lists:matrix]",
            ]
        );

        let mut tree = Tree::new();
        tree.checks = Some("on: [push]\n".to_owned());
        tree.contributing = Some("# C\n".to_owned());
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: no jobs found under 'jobs:' — the check lists cannot be compared [github/check-lists:jobless]"
            ]
        );
    }

    /// A gate step's own `if:` or `continue-on-error:` and its job's `if:`,
    /// `continue-on-error:`, or `needs:` are `optional`, its own `shell:` or `working-directory:`
    /// is `shell`, each once per key, in the words of the bash of v0.15.0.
    /// Verifies: API-floor-at-v0-16-0
    #[test]
    fn a_gate_step_or_job_that_may_be_skipped_is_optional() {
        let checks = "jobs:\n  docs:\n    needs: build\n    if: always()\n    continue-on-error: true\n    steps:\n      - uses: actions/checkout@v4\n      - if: always()\n        continue-on-error: true\n        shell: bash\n        working-directory: x\n        run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n";
        let mut tree = Tree::new();
        tree.checks = Some(checks.to_owned());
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
    }

    /// A `shell:` under `defaults:` of the job or of the workflow is no key of the step, nor a
    /// key of a step that does not run the list, and a deeper item is no step.
    /// Verifies: API-floor-at-v0-16-0
    #[test]
    fn a_shell_of_the_defaults_or_another_step_passes() {
        let mut tree = Tree::new();
        tree.checks = Some(
            "defaults:\n  run:\n    shell: bash\njobs:\n  docs:\n    defaults:\n      run:\n        shell: bash\n        working-directory: x\n    steps:\n      - name: setup\n        if: always()\n        shell: bash\n        run: make\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n        with:\n          - if: x\n"
                .to_owned(),
        );
        assert_eq!(tree.messages(), Vec::<String>::new());
    }

    /// A run of the list whose value goes on on a deeper line is `operator`; a comment or a
    /// blank line between waits for the next line, and one no deeper than the `run:` passes.
    /// Verifies: API-floor-at-v0-16-0
    #[test]
    fn a_run_of_the_list_that_goes_on_on_a_deeper_line_fails() {
        let mut tree = Tree::new();
        tree.checks = Some(
            "jobs:\n  docs:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n\n# c\n          || true\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n      - uses: x\n"
                .to_owned(),
        );
        assert_eq!(
            tree.messages(),
            [
                ".github/workflows/checks.yml: job 'docs' runs the list on a 'run:' that goes on on the next line — the step's words end on its line, or a red gate may pass (NUC-host-is-an-adapter §4) [github/check-lists:operator]",
            ]
        );
    }

    /// A tree of `unreleased` is held to the newest list, as `nuc gate` runs it, a patch release
    /// to the list of its minor release, and a tree without `checks.yml` or the guide reports
    /// `absent`.
    /// Verifies: API-check-lists-hold-every-gate API-floor-at-v0-16-0
    #[test]
    fn every_tree_is_held_to_the_list_nuc_carries() {
        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "{CHECKS_YML}  build:\n    steps:\n      - run: make\n"
        ));
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `build`"));
        let held = tree.messages();
        assert_eq!(held.len(), 1, "{held:?}");
        tree.release = Some(crate::config::Version(
            EARLIEST.0,
            EARLIEST.1,
            EARLIEST.2 + 1,
        ));
        assert_eq!(tree.messages(), held);
        tree.release = None;
        let newest = crate::gate::lists::list_for(crate::placement::newest())
            .map_or(EARLIEST, |list| list.release);
        assert_eq!(
            tree.messages(),
            [held[0].replace(&format!("v{EARLIEST}"), &format!("v{newest}"))]
        );
        let absent = |file: &str| {
            format!(
                "{file}: not found — the check lists cannot be compared [github/check-lists:absent]"
            )
        };
        let mut tree = Tree::new();
        tree.contributing = None;
        assert_eq!(tree.messages(), [absent(GUIDE)]);
        tree.checks = None;
        assert_eq!(tree.messages(), [absent(CHECKS)]);
    }

    /// Gate jobs that split the list by `--only` run it together: every entry by its label in
    /// some job of `checks.yml` passes, each entry no job names is `missed`, and a label that
    /// names no entry and no declared check is `label`. A step that runs the whole list leaves
    /// nothing missed; an entry whose rules `nuc.toml` all leaves off needs no job; and each such
    /// job is named as a required check. A label holds `: `, so the step that names it stands in
    /// YAML quotes or as a block scalar, each read as its one line.
    /// Verifies: API-check-lists-hold-every-gate, SEC-gate-jobs-split-declared-checks
    #[test]
    fn gate_jobs_that_split_the_list_run_every_entry_by_its_label() {
        let list = crate::gate::lists::list_for(EARLIEST).expect("a list");
        let gate = "nuc gate --ci \"$A\" \"$B\" \"$C\"";
        let step = |labels: &[&str]| {
            let only: Vec<String> = labels.iter().map(|l| format!(" --only \"{l}\"")).collect();
            format!("      - run: '{gate}{}'\n", only.concat())
        };
        let labels: Vec<&str> = list.entries.iter().map(|entry| entry.label).collect();
        let (first, rest) = labels.split_at(3);
        let mut tree = Tree::new();
        tree.checks = Some(format!(
            "jobs:\n  docs:\n    steps:\n{}  more:\n    steps:\n{}",
            step(first),
            step(rest)
        ));
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `more`"));
        assert_eq!(tree.messages(), Vec::<String>::new());
        let block = |labels: &[&str], indicator: &str| {
            let only: Vec<String> = labels.iter().map(|l| format!(" --only '{l}'")).collect();
            format!(
                "      - run: {indicator}\n          {gate}{}\n",
                only.concat()
            )
        };
        let double = |labels: &[&str]| {
            let only: Vec<String> = labels
                .iter()
                .map(|l| format!(" --only \\\"{l}\\\""))
                .collect();
            let gate = gate.replace('"', "\\\"");
            format!("      - run: \"{gate}{}\" # by label\n", only.concat())
        };
        for (docs, more) in [
            (block(first, "|"), block(rest, ">-")),
            (double(first), double(rest)),
        ] {
            tree.checks = Some(format!(
                "jobs:\n  docs:\n    steps:\n{docs}  more:\n    steps:\n{more}"
            ));
            assert_eq!(tree.messages(), Vec::<String>::new(), "{docs}{more}");
        }
        // A block of two lines is no step of the gate: neither job runs the list.
        tree.checks = Some(format!(
            "jobs:\n  docs:\n    steps:\n      - run: |\n          {gate}\n          true\n"
        ));
        tree.contributing = Some(GUIDE_TEXT.to_owned());
        assert_eq!(tree.keys(), ["github/check-lists:inline"]);
        // A `#` line in a block is content: `>-` folds it into a comment before the command.
        tree.checks = Some(format!(
            "jobs:\n  docs:\n    steps:\n      - run: >-\n          # c\n          {gate}\n"
        ));
        assert_eq!(tree.keys(), ["github/check-lists:inline"]);
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`docs`, `more`"));
        let (dropped, kept) = rest.split_last().expect("an entry");
        tree.checks = Some(format!(
            "jobs:\n  docs:\n    steps:\n{}  more:\n    steps:\n{}",
            step(first),
            step(&[kept, &["nothing here"]].concat())
        ));
        assert_eq!(
            tree.keys(),
            ["github/check-lists:missed", "github/check-lists:label"]
        );
        let messages = tree.messages();
        assert!(
            messages[0].contains(&format!("the check '{dropped}' of the list")),
            "{messages:?}"
        );
        assert!(
            messages[1].contains("--only 'nothing here'"),
            "{messages:?}"
        );
        tree.checks = Some(format!(
            "jobs:\n  docs:\n    steps:\n      - run: {gate}\n  more:\n    steps:\n{}",
            step(first)
        ));
        assert_eq!(tree.keys(), Vec::<String>::new());
        tree.checks = Some(format!(
            "jobs:\n  docs:\n    steps:\n{}",
            step(&labels[1..])
        ));
        tree.contributing = Some(GUIDE_TEXT.to_owned());
        assert_eq!(tree.keys(), ["github/check-lists:missed"]);
        tree.not_gates = Some(Vec::new());
        assert_eq!(
            tree.keys(),
            Vec::<String>::new(),
            "rules = [] leaves every entry of rules off"
        );
    }

    /// On a tree without `.github/`, the rule reports nothing; with `.github/` and without
    /// `checks.yml`, it fails with `absent`, as before.
    /// Verifies: API-tree-without-adapter-reports-nothing
    #[test]
    fn a_tree_without_the_adapter_has_no_check_lists_to_compare() {
        let keys = |without_adapter: bool| -> Vec<String> {
            let inputs = Inputs {
                contributing: Some(GUIDE_TEXT.to_owned()),
                check_lists: CheckLists {
                    without_adapter,
                    ..CheckLists::default()
                },
                ..Inputs::default()
            };
            check(&inputs)
                .into_iter()
                .map(|f| format!("{}:{}", f.rule, f.reason))
                .collect()
        };
        assert_eq!(keys(true), Vec::<String>::new());
        assert_eq!(keys(false), ["github/check-lists:absent"]);
    }

    /// `not_gates` of `nuc.toml` frees a workflow from the gate, each entry checked at
    /// `nuc.toml`, and the required checks are still compared.
    /// Verifies: API-toml-minimum-rules-workflows
    #[test]
    fn the_workflows_nuc_toml_names_are_no_gate() {
        let release = ".github/workflows/release.yml";
        let publish = "jobs:\n  publish:\n    steps:\n      - run: cargo publish\n";
        let mut tree = Tree::new();
        tree.workflows = vec![(release.to_owned(), publish.to_owned())];
        let inline = ".github/workflows/release.yml: job 'publish' does not run the list of template release v0.16.0 on a one-line 'run: nuc gate --ci' step — the local gate cannot run what it does [github/check-lists:inline]";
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
        tree.not_gates = Some(vec![release.to_owned()]);
        tree.contributing = Some(GUIDE_TEXT.replace("`docs`", "`lint`"));
        assert_eq!(
            tree.keys(),
            [
                "github/check-lists:unreported",
                "github/check-lists:ungated"
            ]
        );
    }

    /// A script a workflow under `not_gates` runs is held to a `run` of a `[[check]]` table or
    /// to an entry of the list by the script it ports, and one that neither holds fails at
    /// `nuc.toml`.
    /// Verifies: API-check-lists-hold-every-gate, API-gate-runs-lists-per-release
    #[test]
    fn a_script_a_workflow_under_not_gates_runs_is_held_to_a_table_or_the_list_nuc_carries() {
        let release = ".github/workflows/release.yml";
        let runs =
            |script: &str| format!("jobs:\n  publish:\n    steps:\n      - run: bash {script}\n");
        let mut tree = Tree::new();
        tree.not_gates = Some(vec![release.to_owned()]);
        tree.workflows = vec![(release.to_owned(), runs("scripts/release.sh"))];
        assert_eq!(
            tree.messages(),
            [
                "nuc.toml: no [[check]] runs 'scripts/release.sh' and no entry of template release v0.16.0 ports it, though a workflow under 'not_gates' runs it — CI and the local gate disagree [github/check-lists:unrun]"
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
        tree.declared = Vec::new();
        // The entry of the documentation rules ports its script on v0.17.0 as well, where it
        // runs them without `docs/check-lists` (API-gate-runs-lists-per-release §8).
        for at in [EARLIEST, crate::config::Version(0, 17, 0)] {
            tree.release = Some(at);
            for script in [
                "scripts/check-docs.sh",
                "scripts/host/github/check-github.sh",
            ] {
                tree.workflows = vec![(release.to_owned(), runs(script))];
                assert_eq!(tree.messages(), Vec::<String>::new(), "{at}: {script}");
            }
        }
        tree.workflows = vec![(release.to_owned(), runs("scripts/check-shell.sh"))];
        assert_eq!(tree.messages().len(), 1);
    }
}
