//! The readings of the check lists that the rules `docs/check-lists` and `github/check-lists`
//! share here, beside them, so that no rule module calls another: the files the lists stand in,
//! the `# Not a gate:` lines and the `run` lines of `scripts/check-all.sh`, the one walk of a
//! workflow's jobs, their matrices, and the scripts their steps run, and the required checks of
//! `CONTRIBUTING.md`. Each rule keeps only what it decides from what [`walk`] hands it.
//! The template's GitHub adapter `scripts/host/github/check-github.sh` holds the GitHub side of
//! them, and its `scripts/check-docs.sh` the runner's. `nuc gate` reads the
//! runner's list through [`run_line`] (API-gate-runs-the-carried-list §1).

use crate::adr::show;
use crate::bash;
use crate::bash::{is_space, read_lines};
use crate::finding::Finding;

/// The files check 9 compares, each as `-f` finds it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckLists {
    /// `.github/workflows/checks.yml`.
    pub checks: Option<Vec<u8>>,
    /// `scripts/check-all.sh`.
    pub check_all: Option<Vec<u8>>,
    /// The workflows the bash's globs list, `*.yml` and then `*.yaml`, each sorted, by path.
    pub workflows: Vec<(String, Vec<u8>)>,
    /// The name of every file directly under `.github/workflows/`.
    pub workflow_files: std::collections::BTreeSet<String>,
    /// The name of every regular file `scripts/*.sh`, sorted, as `find -type f` lists them.
    pub scripts: Vec<String>,
    /// Each `scripts/host/<host>/<name>.sh` the bash's glob lists that is a file
    /// as `-f` finds it, in the order of the bytes of their paths.
    pub hosts: Vec<crate::host::Script>,
    /// Whether the work tree has no file and no directory `.github`: a project on another host,
    /// whose CI file no rule reads (API-tree-without-adapter-reports-nothing §2).
    pub without_adapter: bool,
}

pub const CHECKS: &str = ".github/workflows/checks.yml";

/// The directory of the GitHub adapter, which a project on another host deletes.
pub const ADAPTER: &str = ".github";

/// The rules that report nothing on a tree without [`ADAPTER`]
/// (API-tree-without-adapter-reports-nothing §1).
pub const WITHOUT_ADAPTER_RULES: &[&str] = &[
    "checks/declared",
    "github/check-lists",
    "github/opens-no-issue",
    "github/template-identity",
];

/// The line `nuc check` and `nuc gate` write once on the standard error where they run a rule of
/// [`WITHOUT_ADAPTER_RULES`] on a tree without [`ADAPTER`]: no finding, no key, no change of the
/// exit code (API-tree-without-adapter-reports-nothing §4).
pub fn without_adapter_note(command: &str) -> String {
    format!(
        "{command}: the tree has no .github/, so no CI file is read and the declared checks are \
         held to no job of CI (API-tree-without-adapter-reports-nothing §4)\n"
    )
}

pub const CHECK_ALL: &str = "scripts/check-all.sh";

/// The guide that holds the required checks.
pub const GUIDE: &str = "CONTRIBUTING.md";

/// A finding of `rule`, `docs/check-lists` or `github/check-lists`.
pub fn finding_of(
    rule: &'static str,
    reason: &'static str,
    file: &str,
    message: String,
) -> Finding {
    Finding {
        rule,
        reason,
        file: file.to_owned(),
        line: None,
        message,
    }
}

/// The three files the lists stand in, `checks.yml`, `check-all.sh`, and the guide, or the
/// finding `absent` of `rule` on the first of them that is missing.
pub fn compared<'a>(
    rule: &'static str,
    lists: &'a CheckLists,
    guide: Option<&'a str>,
) -> Result<(&'a [u8], &'a [u8], &'a str), Finding> {
    if let (Some(checks), Some(all), Some(text)) = (&lists.checks, &lists.check_all, guide) {
        return Ok((checks, all, text));
    }
    let missing = [
        (CHECKS, lists.checks.is_some()),
        (CHECK_ALL, lists.check_all.is_some()),
        (GUIDE, guide.is_some()),
    ]
    .into_iter()
    .find(|(_, present)| !present)
    .map_or(CHECKS, |(file, _)| file);
    Err(finding_of(
        rule,
        "absent",
        missing,
        "not found — the check lists cannot be compared".to_owned(),
    ))
}

/// The workflows named on `# Not a gate:` lines of `check-all.sh`, each one checked: no
/// `checks.yml`, and a file of `.github/workflows/`; a finding is the `rule`'s.
pub fn not_gate(
    rule: &'static str,
    all: &[u8],
    lists: &CheckLists,
    found: &mut Vec<Finding>,
) -> Vec<String> {
    let names: Vec<String> = bash::sed_lines(all)
        .filter_map(not_gate_name)
        .map(show)
        .collect();
    for name in &names {
        not_gate_checked(
            rule,
            name,
            lists,
            found,
            CHECK_ALL,
            &format!("'# Not a gate: {name}'"),
        );
    }
    names
}

/// The workflows `nuc.toml` names under `not_gates`, each checked as a `# Not a gate:` line is,
/// at `nuc.toml` (API-toml-names-no-gate-workflows §2); a finding is the `rule`'s.
pub fn not_gates_declared(
    rule: &'static str,
    names: &[String],
    lists: &CheckLists,
    found: &mut Vec<Finding>,
) -> Vec<String> {
    for name in names {
        not_gate_checked(
            rule,
            name,
            lists,
            found,
            TOML,
            &format!("'not_gates' entry '{name}'"),
        );
    }
    names.to_vec()
}

/// `nuc.toml`, where `not_gates` names the workflows that are no gate.
pub const TOML: &str = "nuc.toml";

/// The finding of `rule` at `file` where `name`, as `named` quotes it, is `checks.yml` or no
/// workflow of the repository.
fn not_gate_checked(
    rule: &'static str,
    name: &str,
    lists: &CheckLists,
    found: &mut Vec<Finding>,
    file: &str,
    named: &str,
) {
    if name == CHECKS {
        found.push(finding_of(
            rule,
            "gate",
            file,
            format!("{named} names the workflow of the required checks"),
        ));
    } else if !is_workflow_path(name)
        || !lists
            .workflow_files
            .contains(&name[".github/workflows/".len()..])
    {
        found.push(finding_of(
            rule,
            "nonworkflow",
            file,
            format!("{named} names no workflow of this repository"),
        ));
    }
}

/// Whether the name matches `^\.github/workflows/[A-Za-z0-9._-]+\.ya?ml$`.
pub fn is_workflow_path(name: &str) -> bool {
    let Some(file) = name.strip_prefix(".github/workflows/") else {
        return false;
    };
    let stem = file
        .strip_suffix(".yml")
        .or_else(|| file.strip_suffix(".yaml"));
    stem.is_some_and(|stem| !stem.is_empty() && stem.bytes().all(is_script_byte))
}

/// The required checks between the markers of the guide against the jobs of `checks.yml` and
/// those of them with a matrix; a finding is the `rule`'s.
pub fn required_checks(
    rule: &'static str,
    text: &[u8],
    jobs: &[Vec<u8>],
    matrix_jobs: &[Vec<u8>],
    found: &mut Vec<Finding>,
) {
    let mut in_block = false;
    let mut names: Vec<Vec<u8>> = Vec::new();
    for line in read_lines(text) {
        if crate::bash::contains(line, b"required-checks begin") {
            in_block = true;
            continue;
        }
        if crate::bash::contains(line, b"required-checks end") {
            in_block = false;
            continue;
        }
        if in_block {
            names.extend(check_names(line));
        }
    }
    if names.is_empty() {
        found.push(finding_of(
            rule,
            "unnamed",
            GUIDE,
            "no job names between the 'required-checks' markers — the required status checks are unverifiable"
                .to_owned(),
        ));
        return;
    }
    let mut bases: Vec<&[u8]> = Vec::new();
    for name in &names {
        let base = crate::bash::find(name, b" (").map_or(name.as_slice(), |at| &name[..at]);
        bases.push(base);
        let (shown, shown_base) = (show(name), show(base));
        let is_job = jobs.iter().any(|j| j == base);
        let has_matrix = matrix_jobs.iter().any(|j| j == base);
        let (reason, message) = if !is_job {
            (
                "unreported",
                format!(
                    "required check '{shown}' is not a job of {CHECKS} — a ruleset would wait for a check that never reports"
                ),
            )
        } else if name.as_slice() == base && has_matrix {
            (
                "matrix",
                format!(
                    "required check '{shown}' is a job with a matrix, which reports as '{shown} (<values>)' — name each check run"
                ),
            )
        } else if name.as_slice() != base && !has_matrix {
            (
                "nomatrix",
                format!(
                    "required check '{shown}' names a check run of '{shown_base}', which has no matrix and reports as '{shown_base}'"
                ),
            )
        } else {
            continue;
        };
        found.push(finding_of(rule, reason, GUIDE, message));
    }
    for job in jobs {
        if !bases.contains(&job.as_slice()) {
            found.push(finding_of(rule, "ungated", GUIDE, format!(
                "job '{}' of {CHECKS} is missing from the required checks — it would run without gating a merge",
                show(job)
            )));
        }
    }
}

/// The length of the job name the bytes open with, `[A-Za-z_][A-Za-z0-9_-]*`; none where they
/// open with none.
fn job_name(s: &[u8]) -> Option<usize> {
    let opens = |b: u8| b.is_ascii_alphabetic() || b == b'_';
    opens(*s.first()?).then(|| {
        s.iter()
            .take_while(|&&b| opens(b) || b.is_ascii_digit() || b == b'-')
            .count()
    })
}

/// The names `grep -oE` finds on the line: a job name in backquotes, with an
/// optional ` (<values>)` before the closing one.
pub fn check_names(line: &[u8]) -> Vec<Vec<u8>> {
    let mut names = Vec::new();
    let mut i = 0;
    while i < line.len() {
        match check_name_at(&line[i..]) {
            Some(length) => {
                names.push(line[i + 1..i + length - 1].to_vec());
                i += length;
            }
            None => i += 1,
        }
    }
    names
}

/// The length of a backquoted check name at the start of `s`, the backquotes included.
fn check_name_at(s: &[u8]) -> Option<usize> {
    let name = 1 + job_name(s.strip_prefix(b"`")?)?;
    if s[name..].starts_with(b" (") {
        let values = s[name + 2..]
            .iter()
            .take_while(|&&b| !matches!(b, b'`' | b'(' | b')'))
            .count();
        let close = name + 2 + values;
        if values > 0 && s[close..].starts_with(b")`") {
            return Some(close + 2);
        }
    }
    (s.get(name) == Some(&b'`')).then_some(name + 1)
}

/// A job line, `^  <name>:[[:space:]]*$`: its name. A comment may follow the colon after a space,
/// `[[:space:]]+#.*`.
pub fn job_line(line: &[u8]) -> Option<&[u8]> {
    let rest = line.strip_prefix(b"  ")?;
    let length = job_name(rest)?;
    let after = rest[length..].strip_prefix(b":")?;
    let spaces = after.iter().take_while(|&&b| is_space(b)).count();
    let comment = spaces > 0 && after.get(spaces) == Some(&b'#');
    (spaces == after.len() || comment).then_some(&rest[..length])
}

/// A key of the job, `^ {4}([a-z][a-z-]*):`: its name.
pub fn key_line(line: &[u8]) -> Option<&[u8]> {
    indented_key(line, 4)
}

/// A key at `n` spaces, `^ {n}([a-z][a-z-]*):`: its name.
pub fn indented_key(line: &[u8], n: usize) -> Option<&[u8]> {
    let spaces = line.get(..n)?;
    if !spaces.iter().all(|&b| b == b' ') {
        return None;
    }
    key_at(&line[n..])
}

/// A key at the start of the text, `^([a-z][a-z-]*):`: its name.
pub fn key_at(s: &[u8]) -> Option<&[u8]> {
    if !s.first()?.is_ascii_lowercase() {
        return None;
    }
    let length = s
        .iter()
        .take_while(|&&b| b.is_ascii_lowercase() || b == b'-')
        .count();
    s[length..].starts_with(b":").then_some(&s[..length])
}

/// Whether the line opens the matrix of the job's strategy, in block style under its key
/// `strategy:` or in flow style on that line; a `matrix` elsewhere is no strategy of the job.
pub fn strategy_matrix(key: Option<&[u8]>, line: &[u8]) -> bool {
    (key == Some(b"strategy") && indented(line, 6, b"matrix:")) || flow_matrix(line)
}

/// Whether the line is `^ {n}<word>`: exactly `n` spaces, then the word.
fn indented(line: &[u8], n: usize, word: &[u8]) -> bool {
    line.len() > n && line[..n].iter().all(|&b| b == b' ') && line[n..].starts_with(word)
}

/// Whether the line is a strategy in flow style, `^ {4}strategy:.*[{,][[:space:]]*matrix:`.
fn flow_matrix(line: &[u8]) -> bool {
    if !indented(line, 4, b"strategy:") {
        return false;
    }
    let rest = &line[4 + b"strategy:".len()..];
    rest.iter().enumerate().any(|(i, &b)| {
        matches!(b, b'{' | b',') && {
            let after = &rest[i + 1..];
            let spaces = after.iter().take_while(|&&b| is_space(b)).count();
            after[spaces..].starts_with(b"matrix:")
        }
    })
}

/// A workflow as the bash's awk pass walks it: what its steps run before the first job, in no job,
/// and its jobs.
#[derive(Debug, PartialEq, Eq)]
pub struct Walk<'a> {
    /// The script each step under `jobs:` before the first job runs, in order.
    pub lead: Vec<&'a [u8]>,
    /// The jobs, in order.
    pub jobs: Vec<Job<'a>>,
}

/// A job of a workflow as the bash's awk pass walks it.
#[derive(Debug, PartialEq, Eq)]
pub struct Job<'a> {
    /// Its name.
    pub name: &'a [u8],
    /// Whether a line of it opens the matrix of its strategy.
    pub matrix: bool,
    /// The script each of its steps runs, in order.
    pub scripts: Vec<&'a [u8]>,
    /// Whether a step of it runs the runner's list by [`gate_ci_step`], which the template's bash
    /// counts from v0.14.5 on.
    pub gate_ci: bool,
}

/// The walk of a workflow as the bash's awk pass reads it. Only the lines after a `jobs:` count, a
/// job line opens a job and forgets the key the job before it stood under, and a step's script is
/// [`step_script`]'s, a host's among them. Another key of the top level, `^[^[:space:]#]`, ends
/// the jobs, as `on:` may stand below them.
pub fn walk(text: &[u8]) -> Walk<'_> {
    let mut walk = Walk {
        lead: Vec::new(),
        jobs: Vec::new(),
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
        if let Some(name) = job_line(line) {
            walk.jobs.push(Job {
                name,
                matrix: false,
                scripts: Vec::new(),
                gate_ci: false,
            });
            key = None;
            continue;
        }
        if let Some(k) = key_line(line) {
            key = Some(k);
        }
        if strategy_matrix(key, line)
            && let Some(job) = walk.jobs.last_mut()
        {
            job.matrix = true;
        }
        if gate_ci_step(line) {
            // The bash goes on to the next line, and in no job counts for none.
            if let Some(job) = walk.jobs.last_mut() {
                job.gate_ci = true;
            }
            continue;
        }
        if let Some(script) = step_script(line) {
            match walk.jobs.last_mut() {
                Some(job) => job.scripts.push(script),
                None => walk.lead.push(script),
            }
        }
    }
    walk
}

/// Whether the line is a one-line step that runs the list by `nuc gate --ci`, as
/// [`gate_ci_only`] reads it, by the whole list or by labels.
pub fn gate_ci_step(line: &[u8]) -> bool {
    gate_ci_only(line).is_some()
}

/// The labels of the options `--only` of a one-line step `nuc gate --ci`, none for a step that
/// runs every check, and `None` for a line that is no such step. The step is the line the
/// template's bash of v0.14.5 matches,
/// `^[[:space:]]*(-[[:space:]]+)?run:[[:space:]]+nuc[[:space:]]+gate([[:space:]]+--verbose)?`
/// `[[:space:]]+--ci([[:space:]]+"\$[A-Z0-9_]+"){3}([[:space:]]+--verbose)?[[:space:]]*$`, with
/// none or more options `--only <label>` after its three values and before the last `--verbose`,
/// each label one word as [`only_label`] reads it. The value of the `run:` may stand in YAML
/// quotes, as [`run_value`] reads it (SEC-gate-jobs-split-declared-checks §8, §10).
pub fn gate_ci_only(line: &[u8]) -> Option<Vec<String>> {
    let value = run_key(line)?;
    gate_ci_command(&run_value(value, &[])?)
}

/// The text after the `run:` of a line that opens with it, an item's `- ` before it allowed, and
/// one blank or more after it.
pub fn run_key(line: &[u8]) -> Option<&[u8]> {
    let mut s = skip_spaces(line);
    if let Some(rest) = s.strip_prefix(b"-") {
        s = spaces_then(rest)?;
    }
    spaces_then(s.strip_prefix(b"run:")?)
}

/// The value of a `run:`, as YAML reads it, from the text after its colon and the lines of
/// content below it, where the value is one line: a plain scalar as it stands, the scalar of a
/// single- or double-quoted string, where a double-quoted one escapes only `"` and `\`, and the
/// one line of a block scalar `|` or `>`. A comment may follow a quoted string or the indicator of
/// a block. `None` for any other form, such as a plain or quoted scalar that goes on below
/// (SEC-gate-jobs-split-declared-checks §8).
pub fn run_value(value: &[u8], below: &[&[u8]]) -> Option<Vec<u8>> {
    let value = trim_spaces(value);
    // After the closing quote: nothing, or a comment after a blank.
    let ends = |after: &[u8]| {
        let rest = skip_spaces(after);
        rest.is_empty() || (rest.len() < after.len() && rest[0] == b'#')
    };
    match value.first() {
        Some(b'|' | b'>') => {
            let indicator = value[1..]
                .strip_prefix(b"-")
                .or(value[1..].strip_prefix(b"+"));
            let indicator = indicator.unwrap_or(&value[1..]);
            let header = skip_spaces(indicator);
            let blank = header.len() < indicator.len() || indicator.is_empty();
            let [line] = below else {
                return None;
            };
            (header.is_empty() || (blank && header[0] == b'#')).then(|| trim_spaces(line).to_vec())
        }
        Some(b'\'') if below.is_empty() => {
            let mut out = Vec::new();
            let mut i = 1;
            while i < value.len() {
                match (value[i], value.get(i + 1)) {
                    (b'\'', Some(b'\'')) => {
                        out.push(b'\'');
                        i += 2;
                    }
                    (b'\'', _) => return ends(&value[i + 1..]).then_some(out),
                    (b, _) => {
                        out.push(b);
                        i += 1;
                    }
                }
            }
            None
        }
        Some(b'"') if below.is_empty() => {
            let mut out = Vec::new();
            let mut i = 1;
            while i < value.len() {
                match (value[i], value.get(i + 1)) {
                    (b'\\', Some(&escaped @ (b'"' | b'\\'))) => {
                        out.push(escaped);
                        i += 2;
                    }
                    (b'\\', _) => return None,
                    (b'"', _) => return ends(&value[i + 1..]).then_some(out),
                    (b, _) => {
                        out.push(b);
                        i += 1;
                    }
                }
            }
            None
        }
        Some(_) if below.is_empty() => Some(value.to_vec()),
        _ => None,
    }
}

/// The text without its leading and trailing spaces.
fn trim_spaces(s: &[u8]) -> &[u8] {
    let s = skip_spaces(s);
    let end = s.iter().rposition(|&b| !is_space(b)).map_or(0, |at| at + 1);
    &s[..end]
}

/// The labels of the options `--only` of a command `nuc gate --ci`, the value of a `run:`, none
/// for a command that runs every check, and `None` for any other: `nuc gate`, `--verbose` or not,
/// `--ci` and three variables in double quotes, none or more options `--only <label>`, each label
/// one word as [`only_label`] reads it, and `--verbose` or not, the words apart by blanks. Both
/// `checks/declared` and `github/check-lists` read a gate step by it
/// (SEC-gate-jobs-split-declared-checks §8).
pub fn gate_ci_command(command: &[u8]) -> Option<Vec<String>> {
    let mut s = skip_spaces(command)
        .strip_prefix(b"nuc")
        .and_then(|s| space_then(s, b"gate"))?;
    if let Some(rest) = space_then(s, b"--verbose") {
        s = rest;
    }
    let mut s = space_then(s, b"--ci")?;
    for _ in 0..3 {
        let rest = spaces_then(s).and_then(|s| s.strip_prefix(b"\"$"))?;
        let name = rest
            .iter()
            .take_while(|&&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            .count();
        s = rest[name..].strip_prefix(b"\"").filter(|_| name > 0)?;
    }
    let mut labels = Vec::new();
    while let Some(rest) = space_then(s, b"--only").and_then(spaces_then) {
        let (label, after) = only_label(rest)?;
        labels.push(label);
        s = after;
    }
    if let Some(rest) = space_then(s, b"--verbose") {
        s = rest;
    }
    skip_spaces(s).is_empty().then_some(labels)
}

/// The label of an option `--only` that opens `s`, and the text after it, where it is one word in
/// one of three forms: the label as it stands, of characters no POSIX shell reads specially; the
/// label in double quotes, without `"`, `$`, a backtick, a backslash, or a line break; or the label
/// in single quotes, without `'` or a line break. A space or the end follows the word
/// (SEC-gate-jobs-split-declared-checks §8).
pub fn only_label(s: &[u8]) -> Option<(String, &[u8])> {
    let (label, after) = match s.first()? {
        quote @ (b'"' | b'\'') => {
            let inner = &s[1..];
            let end = inner.iter().position(|b| b == quote)?;
            let label = &inner[..end];
            let barred: &[u8] = if *quote == b'"' { b"$`\\\n\r" } else { b"\n\r" };
            if label.iter().any(|b| barred.contains(b)) {
                return None;
            }
            (label, &inner[end + 1..])
        }
        _ => {
            let end = s.iter().position(|&b| is_space(b)).unwrap_or(s.len());
            let word = &s[..end];
            if !word.iter().all(|&b| crate::config::is_plain(char::from(b))) {
                return None;
            }
            (word, &s[end..])
        }
    };
    if after.first().is_some_and(|&b| !is_space(b)) {
        return None;
    }
    Some((String::from_utf8(label.to_vec()).ok()?, after))
}

/// The text after its leading spaces.
pub fn skip_spaces(s: &[u8]) -> &[u8] {
    &s[s.iter().take_while(|&&b| is_space(b)).count()..]
}

/// The text after one or more spaces.
fn spaces_then(s: &[u8]) -> Option<&[u8]> {
    let rest = skip_spaces(s);
    (rest.len() < s.len()).then_some(rest)
}

/// The script a step runs, `run:[[:space:]]+bash[[:space:]]+(scripts/[A-Za-z0-9._-]+\.sh)`, the
/// leftmost match and the longest there, a host's script among them,
/// `scripts/(host/[A-Za-z0-9._-]+/)?[A-Za-z0-9._-]+\.sh`.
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

/// A step that runs a script, as the template's bash of v0.15.0 matches it from the start of the
/// line, `^[[:space:]]*(-[[:space:]]+)?run:[[:space:]]+bash[[:space:]]+`
/// `(scripts/(host/[A-Za-z0-9._-]+/)?[A-Za-z0-9._-]+\.sh)([[:space:]].*)?$`: the script, and the
/// bytes after it, empty or opening with a space.
pub fn line_script(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let mut s = skip_spaces(line);
    if let Some(rest) = s.strip_prefix(b"-") {
        s = spaces_then(rest)?;
    }
    let s = space_then(s.strip_prefix(b"run:")?, b"bash")?;
    let s = spaces_then(s)?;
    let word = s.iter().take_while(|&&b| !is_space(b)).count();
    let (word, rest) = s.split_at(word);
    let script = host_script_at(word).or_else(|| script_at(word, false))?;
    (script.len() == word.len()).then_some((script, rest))
}

/// The script of a host's subdirectory at the start of `s`,
/// `scripts/host/[A-Za-z0-9._-]+/[A-Za-z0-9._-]+\.sh`, as long as it can be.
fn host_script_at(s: &[u8]) -> Option<&[u8]> {
    let dir = crate::host::DIR.as_bytes();
    let rest = s.strip_prefix(dir)?.strip_prefix(b"/")?;
    let host = rest.iter().take_while(|&&b| is_script_byte(b)).count();
    if host == 0 || rest.get(host) != Some(&b'/') {
        return None;
    }
    let name = &rest[host + 1..];
    let run = name.iter().take_while(|&&b| is_script_byte(b)).count();
    (4..=run)
        .rev()
        .find(|&end| name[..end].ends_with(b".sh"))
        .map(|end| &s[..dir.len() + 1 + host + 1 + end])
}

/// Whether the byte is in `[A-Za-z0-9._-]`.
fn is_script_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')
}

/// The script at the start of `s`, `scripts/[A-Za-z0-9._-]+\.sh` with `+` (or `*` when
/// `empty`) as long as it can be.
pub fn script_at(s: &[u8], empty: bool) -> Option<&[u8]> {
    let rest = s.strip_prefix(b"scripts/")?;
    let run = rest.iter().take_while(|&&b| is_script_byte(b)).count();
    let least = if empty { 3 } else { 4 };
    (least..=run)
        .rev()
        .find(|&end| rest[..end].ends_with(b".sh"))
        .map(|end| &s[..b"scripts/".len() + end])
}

/// The text after one or more spaces and then the word.
fn space_then<'a>(s: &'a [u8], word: &[u8]) -> Option<&'a [u8]> {
    let spaces = s.iter().take_while(|&&b| is_space(b)).count();
    if spaces == 0 {
        return None;
    }
    s[spaces..].strip_prefix(word)
}

/// A `run "<label>" <script>` line of `check-all.sh` as the rules read it,
/// `^[[:space:]]*run[[:space:]]+"([^"]*)"[[:space:]]+(scripts/[A-Za-z0-9._-]+\.sh)`: the label
/// between its quotes, the script, and the bytes after the script. `nuc gate` reads its list
/// through it (API-gate-runs-the-carried-list §1).
pub fn run_line(line: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let spaces = line.iter().take_while(|&&b| is_space(b)).count();
    let rest = line[spaces..].strip_prefix(b"run")?;
    let spaces = rest.iter().take_while(|&&b| is_space(b)).count();
    if spaces == 0 {
        return None;
    }
    let rest = rest[spaces..].strip_prefix(b"\"")?;
    let close = rest.iter().position(|&b| b == b'"')?;
    let label = &rest[..close];
    let rest = &rest[close + 1..];
    let spaces = rest.iter().take_while(|&&b| is_space(b)).count();
    if spaces == 0 {
        return None;
    }
    let script = script_at(&rest[spaces..], false)?;
    Some((label, script, &rest[spaces + script.len()..]))
}

/// The text after `^#[[:space:]]*<label>[[:space:]]*`.
pub fn comment_value<'a>(line: &'a [u8], label: &[u8]) -> Option<&'a [u8]> {
    let rest = line.strip_prefix(b"#")?;
    let spaces = rest.iter().take_while(|&&b| is_space(b)).count();
    let rest = rest[spaces..].strip_prefix(label)?;
    let spaces = rest.iter().take_while(|&&b| is_space(b)).count();
    Some(&rest[spaces..])
}

/// The workflow a `# Not a gate:` line names: everything up to the first space.
pub fn not_gate_name(line: &[u8]) -> Option<&[u8]> {
    let value = comment_value(line, b"Not a gate:")?;
    Some(&value[..value.iter().take_while(|&&b| !is_space(b)).count()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job<'a>(name: &'a str, matrix: bool, scripts: &[&'a str]) -> Job<'a> {
        Job {
            name: name.as_bytes(),
            matrix,
            scripts: scripts.iter().map(|s| s.as_bytes()).collect(),
            gate_ci: false,
        }
    }

    /// A step runs the runner's list by `nuc gate --ci` where the template's bash of v0.14.5
    /// matches it: each line decided as `[[ $line =~ $gate_ci ]]` of `check-github.sh` decides it
    /// under `LC_ALL=C`.
    #[test]
    fn a_gate_ci_step_is_the_line_the_bash_of_v0_14_5_matches() {
        for (line, is) in [
            (
                "      - run: nuc gate --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\"",
                true,
            ),
            (
                "      - run: nuc gate --verbose --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\"",
                true,
            ),
            (
                "      - run: nuc gate --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\" --verbose",
                true,
            ),
            (
                "      - run: nuc gate --verbose --ci \"$A\" \"$B\" \"$C\" --verbose",
                true,
            ),
            ("        run: nuc gate --ci \"$1\" \"$_\" \"$A_2\"  ", true),
            ("run:\tnuc\tgate\t--ci\t\"$A\"\t\"$B\"\t\"$C\"", true),
            ("-\trun: nuc gate --ci \"$A\" \"$B\" \"$C\"", true),
            ("      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\r", true),
            ("      - run: nuc gate --ci \"$A\" \"$B\"", false),
            ("      - run: nuc gate --ci main \"$B\" \"$C\"", false),
            (
                "      - run: nuc gate --only docs --ci \"$A\" \"$B\" \"$C\"",
                false,
            ),
            ("      - run: nuc gate --verbose", false),
            ("      - run: nuc gate --ci \"$a\" \"$B\" \"$C\"", false),
            ("      - run: nuc gate --ci \"$\" \"$B\" \"$C\"", false),
            ("      - run: nuc gate --ci \"${A}\" \"$B\" \"$C\"", false),
            (
                "      - run: nuc gate --ci \"$A\" \"$B\" \"$C\" \"$D\"",
                false,
            ),
            (
                "      - run: nuc gate --ci \"$A\" \"$B\" \"$C\" # all",
                false,
            ),
            ("      - run: nuc gate --ci \"$A\"\"$B\" \"$C\"", false),
            ("      - run:nuc gate --ci \"$A\" \"$B\" \"$C\"", false),
            ("      -run: nuc gate --ci \"$A\" \"$B\" \"$C\"", false),
            (
                "      - run: nuc  gate --ci \"$A\" \"$B\" \"$C\" --verbose --verbose",
                false,
            ),
            (
                "      - run: nuc gate --ci --verbose \"$A\" \"$B\" \"$C\"",
                false,
            ),
            (
                "      - run: bash scripts/check-all.sh --ci \"$A\" \"$B\" \"$C\"",
                false,
            ),
            ("      - - run: nuc gate --ci \"$A\" \"$B\" \"$C\"", false),
        ] {
            assert_eq!(gate_ci_step(line.as_bytes()), is, "{line:?}");
        }
    }

    /// The value of a `run:` as YAML reads it where it is one line: plain, single-quoted with `''`
    /// for a quote, double-quoted with `\"` and `\\`, a comment after the closing quote, and a
    /// block `|` or `>` of one line; any other form is none.
    /// Verifies: SEC-gate-jobs-split-declared-checks
    #[test]
    fn a_run_value_is_read_in_its_yaml_forms_where_it_is_one_line() {
        let value = |text: &str, below: &[&str]| {
            let below: Vec<&[u8]> = below.iter().map(|l| l.as_bytes()).collect();
            run_value(text.as_bytes(), &below).map(|v| String::from_utf8(v).expect("UTF-8"))
        };
        let one = |text: &str| value(text, &[]);
        assert_eq!(one(" a b ").as_deref(), Some("a b"));
        assert_eq!(one(" 'it''s: \"x\"' ").as_deref(), Some("it's: \"x\""));
        assert_eq!(
            one(" \"say \\\"x\\\" \\\\\" # c").as_deref(),
            Some("say \"x\" \\")
        );
        assert_eq!(value(" |", &["  cmd: a  "]).as_deref(), Some("cmd: a"));
        assert_eq!(value(" >- # c", &["cmd"]).as_deref(), Some("cmd"));
        for (text, below) in [
            (" 'open", &[][..]),
            (" \"open", &[]),
            (" 'x' y", &[]),
            (" 'x'# c", &[]),
            (" \"\\n\"", &[]),
            (" plain", &["more"]),
            (" 'x'", &["more"]),
            (" |", &["a", "b"]),
            (" |", &[]),
            (" |2", &["a"]),
            (" |# c", &["a"]),
        ] {
            assert_eq!(value(text, below), None, "{text:?} {below:?}");
        }
        assert_eq!(
            gate_ci_only(
                b"  - run: 'nuc gate --ci \"$A\" \"$B\" \"$C\" --only \"github: adapter check\"'"
            ),
            Some(vec!["github: adapter check".to_owned()])
        );
    }

    /// A step `nuc gate --ci` may name checks by `--only` after its three values, each label one
    /// word in one of three forms; a label in another form, or `--only` before `--ci`, makes the
    /// line no gate step.
    /// Verifies: SEC-gate-jobs-split-declared-checks
    #[test]
    fn a_gate_ci_step_takes_labels_by_only() {
        let ci = "      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"";
        for (rest, labels) in [
            ("", Some(vec![])),
            (" --only docs", Some(vec!["docs"])),
            (" --only docs --verbose", Some(vec!["docs"])),
            (
                " --only \"Budget check\"  --only 'Fixups check'",
                Some(vec!["Budget check", "Fixups check"]),
            ),
            ("\t--only\ta", Some(vec!["a"])),
            (" --only \"a$b\"", None),
            (" --only 'a", None),
            (" --only a\"b\"", None),
            (" --only \"a\"b", None),
            (" --only a;b", None),
            (" --only", None),
            (" --onlya", None),
            (" --verbose --only a", None),
        ] {
            let line = format!("{ci}{rest}");
            let want =
                labels.map(|l: Vec<&str>| l.into_iter().map(str::to_owned).collect::<Vec<_>>());
            assert_eq!(gate_ci_only(line.as_bytes()), want, "{line:?}");
        }
    }

    /// A `nuc gate --ci` step marks its job, and before the first job it marks none.
    #[test]
    fn a_gate_ci_step_marks_its_job() {
        let text = b"jobs:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n  a:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n  b:\n      - run: make\n";
        let jobs = walk(text).jobs;
        assert_eq!(
            jobs.iter()
                .map(|job| (job.name, job.gate_ci, job.scripts.len()))
                .collect::<Vec<_>>(),
            [(&b"a"[..], true, 0), (&b"b"[..], false, 0)]
        );
    }

    /// What stands before `jobs:` is no job; a step before the first job runs its script in none;
    /// a job forgets the strategy of the job before it; and a matrix opens only under a strategy.
    #[test]
    fn the_walk_reads_the_jobs_as_the_bash_s_awk_pass_reads_them() {
        let text = b"on:\n  push:\njobs:\n      - run: bash scripts/a.sh\n  docs:\n    strategy:\n  build:\n      matrix:\n  test:\n    strategy:\n      matrix:\n        os: [a]\n      - run: bash scripts/b.sh\n";
        assert_eq!(
            walk(text),
            Walk {
                lead: vec![&b"scripts/a.sh"[..]],
                jobs: vec![
                    job("docs", false, &[]),
                    job("build", false, &[]),
                    job("test", true, &["scripts/b.sh"]),
                ],
            }
        );
        let none = Walk {
            lead: Vec::new(),
            jobs: Vec::new(),
        };
        assert_eq!(walk(b"on: [push]\n"), none);
    }

    /// A job line is a name at two spaces and nothing but space or a comment after its colon.
    #[test]
    fn a_job_line_is_a_name_at_two_spaces() {
        assert_eq!(job_line(b"  build-1:\r"), Some(&b"build-1"[..]));
        for line in [
            "   build:",
            "  1build:",
            "  -build:",
            "  \"build\":",
            "  build :",
            "  build: {}",
            "  build:# c",
        ] {
            assert_eq!(job_line(line.as_bytes()), None, "{line}");
        }
    }

    /// A job's name may hold a capital or an underscore and a comment may follow its colon, and
    /// the next key of the top level ends the jobs, a comment there not.
    #[test]
    fn a_job_of_any_name_is_seen_up_to_the_next_key_of_the_top_level() {
        for line in ["  Build_it:", "  _a:", "  build: # why", "  build:\t#"] {
            let name = line.trim_start().split(':').next().expect("a name");
            assert_eq!(job_line(line.as_bytes()), Some(name.as_bytes()), "{line}");
        }
        let text = b"jobs:\n  a:\n# c\n\n  b:\non:\n  push:\njobs:\n  c:\n";
        let names: Vec<&[u8]> = walk(text).jobs.iter().map(|job| job.name).collect();
        assert_eq!(names, [&b"a"[..], b"b", b"c"]);
        let line = b"`docs` `Build` `_a (x)` `1a`";
        assert_eq!(check_names(line), [&b"docs"[..], b"Build", b"_a (x)"]);
    }

    /// A step's script follows `run:`, spaces, `bash`, and spaces; a host's script needs a host
    /// and a name before `.sh`, and is the longest the pattern takes.
    #[test]
    fn a_step_s_script_is_the_longest_the_pattern_takes_a_host_s_among_them() {
        for (line, script) in [
            ("- run: bash scripts/a.sh.sh --x", Some("scripts/a.sh.sh")),
            (
                "      - run:  bash  scripts/a.sh.sh --x",
                Some("scripts/a.sh.sh"),
            ),
            ("- run: bash scripts/.sh", None),
            ("- run: bashscripts/a.sh", None),
            (
                "- run: bash scripts/host/g/a.sh.sh",
                Some("scripts/host/g/a.sh.sh"),
            ),
            ("- run: bash scripts/host//a.sh", None),
            ("- run: bash scripts/host/g/.sh", None),
            (
                "- run: bash scripts/host/g/a.sh",
                Some("scripts/host/g/a.sh"),
            ),
        ] {
            assert_eq!(
                step_script(line.as_bytes()),
                script.map(str::as_bytes),
                "{line}"
            );
        }
    }

    /// From v0.15.0 a step runs a script only where its line opens with the `run:`, and the
    /// script ends at a space or the end of the line, as the bash of v0.15.0 matches it.
    #[test]
    fn a_step_s_script_of_v0_15_0_stands_at_the_start_of_its_line() {
        for (line, read) in [
            (
                "      - run: bash scripts/check-all.sh",
                Some(("scripts/check-all.sh", "")),
            ),
            (
                "run:\tbash\tscripts/a.sh\t|| true",
                Some(("scripts/a.sh", "\t|| true")),
            ),
            (
                "  -  run: bash scripts/host/g/a.sh.sh x",
                Some(("scripts/host/g/a.sh.sh", " x")),
            ),
            (
                "      - run: bash scripts/check-all.sh\r",
                Some(("scripts/check-all.sh", "\r")),
            ),
            ("      - run: bash scripts/check-all.sh;true", None),
            ("      - run: bash scripts/check-all.shx", None),
            ("      - name: x run: bash scripts/a.sh", None),
            ("      -run: bash scripts/a.sh", None),
            ("      - run: bash scripts/host//a.sh", None),
            ("      - run: bashscripts/a.sh", None),
        ] {
            let read =
                read.map(|(script, rest): (&str, &str)| (script.as_bytes(), rest.as_bytes()));
            assert_eq!(line_script(line.as_bytes()), read, "{line:?}");
        }
    }
}
