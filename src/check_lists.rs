//! The readings of the check lists that the rules `docs/check-lists` and `github/check-lists`
//! share here, beside them, so that no rule module calls another: the files the lists stand in,
//! the `# Not a gate:` lines and the `run` lines of `scripts/check-all.sh`, the one walk of a
//! workflow's jobs, their matrices, and the scripts their steps run, and the required checks of
//! `CONTRIBUTING.md`. Each rule keeps only what it decides from what [`walk`] hands it.
//! The template's `scripts/check-docs.sh` held them before v0.13.1, and its GitHub adapter's
//! `scripts/host/github/check-github.sh` holds them unchanged from then on. `nuc gate` reads the
//! runner's list through [`run_line`] (API-gate-reads-closed-runner-forms §1).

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
    /// From v0.13.1 on, each `scripts/host/<host>/<name>.sh` the bash's glob lists that is a file
    /// as `-f` finds it, in the order of the bytes of their paths.
    pub hosts: Vec<crate::host::Script>,
}

pub const CHECKS: &str = ".github/workflows/checks.yml";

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
    let mut names = Vec::new();
    for line in bash::sed_lines(all) {
        let Some(name) = not_gate_name(line) else {
            continue;
        };
        let name = show(name);
        if name == CHECKS {
            found.push(finding_of(
                rule,
                "gate",
                CHECK_ALL,
                format!("'# Not a gate: {name}' names the workflow of the required checks"),
            ));
        } else if !is_workflow_path(&name)
            || !lists
                .workflow_files
                .contains(&name[".github/workflows/".len()..])
        {
            found.push(finding_of(
                rule,
                "nonworkflow",
                CHECK_ALL,
                format!("'# Not a gate: {name}' names no workflow of this repository"),
            ));
        }
        names.push(name);
    }
    names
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

/// The names `grep -oE` finds on the line: `` `[a-z][a-z0-9-]*` ``, with an optional
/// ` (<values>)` before the closing backquote.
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
pub fn check_name_at(s: &[u8]) -> Option<usize> {
    if s.first() != Some(&b'`') || !s.get(1).is_some_and(u8::is_ascii_lowercase) {
        return None;
    }
    let name = 2 + s[2..]
        .iter()
        .take_while(|&&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        .count();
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

/// A job line, `^  ([a-z][a-z0-9-]*):[[:space:]]*$`: its name.
fn job_line(line: &[u8]) -> Option<&[u8]> {
    let rest = line.strip_prefix(b"  ")?;
    if !rest.first()?.is_ascii_lowercase() {
        return None;
    }
    let length = rest
        .iter()
        .take_while(|&&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        .count();
    let after = rest[length..].strip_prefix(b":")?;
    after
        .iter()
        .all(|&b| is_space(b))
        .then_some(&rest[..length])
}

/// A key of the job, `^ {4}([a-z][a-z-]*):`: its name.
fn key_line(line: &[u8]) -> Option<&[u8]> {
    let rest = line.strip_prefix(b"    ")?;
    if !rest.first()?.is_ascii_lowercase() {
        return None;
    }
    let length = rest
        .iter()
        .take_while(|&&b| b.is_ascii_lowercase() || b == b'-')
        .count();
    rest[length..].starts_with(b":").then_some(&rest[..length])
}

/// Whether the line opens the matrix of the job's strategy, in block style under its key
/// `strategy:` or in flow style on that line; a `matrix` elsewhere is no strategy of the job.
fn strategy_matrix(key: Option<&[u8]>, line: &[u8]) -> bool {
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
}

/// The walk of a workflow as the bash's awk pass reads it. Only the lines after a `jobs:` count, a
/// job line opens a job and forgets the key the job before it stood under, and a step's script is
/// [`step_script`]'s, a host's among them where `hosts` says so, as from v0.13.1 on.
pub fn walk(text: &[u8], hosts: bool) -> Walk<'_> {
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
        if !in_jobs {
            continue;
        }
        if let Some(name) = job_line(line) {
            walk.jobs.push(Job {
                name,
                matrix: false,
                scripts: Vec::new(),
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
        if let Some(script) = step_script(line, hosts) {
            match walk.jobs.last_mut() {
                Some(job) => job.scripts.push(script),
                None => walk.lead.push(script),
            }
        }
    }
    walk
}

/// The script a step runs, `run:[[:space:]]+bash[[:space:]]+(scripts/[A-Za-z0-9._-]+\.sh)`, the
/// leftmost match and the longest there. Where `hosts` says so, as from v0.13.1 on, the pattern
/// takes a host's script too, `scripts/(host/[A-Za-z0-9._-]+/)?[A-Za-z0-9._-]+\.sh`.
fn step_script(line: &[u8], hosts: bool) -> Option<&[u8]> {
    (0..line.len()).find_map(|i| {
        let rest = line[i..].strip_prefix(b"run:")?;
        let rest = space_then(rest, b"bash")?;
        let spaces = rest.iter().take_while(|&&b| is_space(b)).count();
        if spaces == 0 {
            return None;
        }
        let s = &rest[spaces..];
        hosts
            .then(|| host_script_at(s))
            .flatten()
            .or_else(|| script_at(s, false))
    })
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

/// The script a `run "<label>" <script>` line of `check-all.sh` runs.
pub fn run_line_script(line: &[u8]) -> Option<&[u8]> {
    run_line(line).map(|(_, script, _)| script)
}

/// A `run "<label>" <script>` line of `check-all.sh` as the rules read it,
/// `^[[:space:]]*run[[:space:]]+"([^"]*)"[[:space:]]+(scripts/[A-Za-z0-9._-]+\.sh)`: the label
/// between its quotes, the script, and the bytes after the script. `nuc gate` reads its list
/// through it (API-gate-reads-closed-runner-forms §1).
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
        }
    }

    /// What stands before `jobs:` is no job; a step before the first job runs its script in none;
    /// a job forgets the strategy of the job before it; and a matrix opens only under a strategy.
    #[test]
    fn the_walk_reads_the_jobs_as_the_bash_s_awk_pass_reads_them() {
        let text = b"on:\n  push:\njobs:\n      - run: bash scripts/a.sh\n  docs:\n    strategy:\n  build:\n      matrix:\n  test:\n    strategy:\n      matrix:\n        os: [a]\n      - run: bash scripts/b.sh\n";
        assert_eq!(
            walk(text, false),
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
        assert_eq!(walk(b"on: [push]\n", false), none);
    }

    /// A job line is a name at two spaces and nothing but space after its colon.
    #[test]
    fn a_job_line_is_a_name_at_two_spaces() {
        assert_eq!(job_line(b"  build-1:\r"), Some(&b"build-1"[..]));
        assert_eq!(job_line(b"   build:"), None);
    }

    /// A step's script follows `run:`, spaces, `bash`, and spaces; a host's script, from v0.13.1
    /// on, needs a host and a name before `.sh`, and is the longest the pattern takes.
    #[test]
    fn a_step_s_script_is_the_longest_the_pattern_takes_a_host_s_where_the_release_has_them() {
        for (line, hosts, script) in [
            (
                "- run: bash scripts/a.sh.sh --x",
                false,
                Some("scripts/a.sh.sh"),
            ),
            (
                "      - run:  bash  scripts/a.sh.sh --x",
                false,
                Some("scripts/a.sh.sh"),
            ),
            ("- run: bash scripts/.sh", false, None),
            ("- run: bashscripts/a.sh", false, None),
            (
                "- run: bash scripts/host/g/a.sh.sh",
                true,
                Some("scripts/host/g/a.sh.sh"),
            ),
            ("- run: bash scripts/host/g/a.sh", false, None),
            ("- run: bash scripts/host//a.sh", true, None),
            ("- run: bash scripts/host/g/.sh", true, None),
            (
                "- run: bash scripts/host/g/a.sh",
                true,
                Some("scripts/host/g/a.sh"),
            ),
        ] {
            assert_eq!(
                step_script(line.as_bytes(), hosts),
                script.map(str::as_bytes),
                "{line} {hosts}"
            );
        }
    }
}
