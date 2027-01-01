//! `nuc sense revision-due`: whether a design revision is due, as the template's
//! `scripts/sensor-revision-due.sh` reports it (NUC-design-is-revised).
//!
//! The sensor reads the `Last design revision` line of `docs/ARCHITECTURE.md`; the shell asks git
//! for the commit that set its date, the count of the changes outside `docs/` since, and, where
//! the revision is due, the top-level entries those changes touched. The report is the bash's,
//! byte for byte: the first line, and where it is due one line per entry that still exists. It is
//! the bash's report under `LC_ALL=C`, as the parity harness ran it: the bash sets no locale, and
//! in another its `sort` orders tied entries, and `[[:space:]]` matches bytes, otherwise.
//!
//! The count leaves out the changes a closed spec covers and the fixups, and the report says how
//! many and of which specs. Which changes a spec covers, the bash finds by reading git
//! spec by spec, each read named by the answer before: the core asks the shell through
//! [`History`] (API-sensors-revision-due-departs).

use std::collections::{BTreeMap, BTreeSet, HashSet};

use regex::bytes::Regex;

use super::{Refusal, Sensor};
use crate::bash;

/// The expression, compiled once a run at the site that names it, as `src/adr.rs` keeps its own.
macro_rules! regex {
    ($pattern:literal) => {{
        static COMPILED: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        COMPILED.get_or_init(|| Regex::new($pattern).expect("a valid pattern"))
    }};
}

/// The sensor.
pub const SENSOR: Sensor = Sensor {
    name: "revision-due",
    explain: "It reads the `Last design revision` line of `docs/ARCHITECTURE.md` and the \
                  changes outside `docs/` since the commit that set its date, leaving out those a \
                  closed spec covers and the fixups. It reports whether a design revision is due \
                  and, where it is, each top-level entry those changes touched.",
    decides: &[
        "NUC-design-is-revised §4",
        "NUC-design-is-revised §5",
        "API-revision-due-reads-ticket-merges",
    ],
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &[
        "overview",
        "file",
        "line",
        "unreadable",
        "number",
        "git",
        super::DRIVER,
        super::ENVIRONMENT,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// The file that holds the line.
pub const OVERVIEW: &str = "docs/ARCHITECTURE.md";

/// The text that starts the line, which `grep -m1 -F` looks for.
const MARK: &[u8] = b"**Last design revision:**";

/// What the line says: the date and its ordinal as written, none for `none yet`; and the number of
/// changes after which the next revision is due, as written and as a number.
#[derive(Debug, PartialEq, Eq)]
pub struct Line {
    pub date: Option<Vec<u8>>,
    pub number: Vec<u8>,
    pub due_after: u64,
}

/// The line of the overview, read as the bash reads it: the first line that holds the mark, matched
/// against the line's pattern. The overview is none where it is no file.
pub fn read(overview: Option<&[u8]>) -> Result<Line, Refusal> {
    let refuse = |reason, message: &str| Refusal {
        sensor: SENSOR.name,
        reason,
        message: format!("{OVERVIEW}: {message}"),
    };
    let overview = overview.ok_or_else(|| {
        refuse(
            "overview",
            "not found — the 'Last design revision' line lives there",
        )
    })?;
    let line = bash::awk_lines(overview)
        .into_iter()
        .find(|line| bash::contains(line, MARK))
        .ok_or_else(|| refuse("line", "has no '**Last design revision:**' line"))?;
    let (date, number) = matched(line).ok_or_else(|| {
        refuse(
            "unreadable",
            "the 'Last design revision' line is unreadable",
        )
    })?;
    // The bash compares the count with the number in its arithmetic, which a number past the
    // largest it holds wraps around: what it reports then is no comparison nuc can make.
    let due_after = std::str::from_utf8(&number)
        .ok()
        .and_then(|n| n.parse::<i64>().ok())
        .ok_or_else(|| {
            refuse(
                "number",
                "the number of changes is past the largest the bash's arithmetic holds, where it wraps around",
            )
        })?;
    Ok(Line {
        date: (date != b"none yet").then_some(date),
        number,
        due_after: due_after as u64,
    })
}

/// The date and the number of the leftmost match of the line's pattern in the line, as `=~`
/// matches it in the C locale: the mark, POSIX space, the date and its ordinal, `(2)`, or
/// `none yet`, a comma, space, `due after`, space, a number without a leading zero, space, and
/// `changes.`.
fn matched(line: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    (0..line.len())
        .filter(|&at| line[at..].starts_with(MARK))
        .find_map(|at| matched_after(&line[at + MARK.len()..]))
}

/// The date and the number where the rest of the pattern matches at the start of `rest`.
fn matched_after(rest: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let rest = spaces(rest)?;
    let (date, rest) = if let Some(rest) = rest.strip_prefix(b"none yet") {
        (b"none yet".to_vec(), rest)
    } else {
        let after = digits(rest, 4)
            .and_then(|r| r.strip_prefix(b"-"))
            .and_then(|r| digits(r, 2))
            .and_then(|r| r.strip_prefix(b"-"))
            .and_then(|r| digits(r, 2))?;
        let after = match ordinal(after) {
            Some(after) if after.starts_with(b",") => after,
            _ => after,
        };
        (rest[..rest.len() - after.len()].to_vec(), after)
    };
    let rest = rest.strip_prefix(b",")?;
    let rest = spaces(rest)?.strip_prefix(b"due after")?;
    let rest = spaces(rest)?;
    let len = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if len == 0 || rest[0] == b'0' {
        return None;
    }
    let number = rest[..len].to_vec();
    spaces(&rest[len..])?
        .starts_with(b"changes.")
        .then_some((date, number))
}

/// The bytes after `n` ASCII digits at the start, none where there are fewer.
fn digits(text: &[u8], n: usize) -> Option<&[u8]> {
    (text.len() >= n && text[..n].iter().all(u8::is_ascii_digit)).then(|| &text[n..])
}

/// The bytes after an ordinal ` (<n>)` at the start, `n` a number without a leading zero.
fn ordinal(text: &[u8]) -> Option<&[u8]> {
    let rest = text.strip_prefix(b" (")?;
    let len = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if len == 0 || rest[0] == b'0' {
        return None;
    }
    rest[len..].strip_prefix(b")")
}

/// The bytes after one or more POSIX spaces at the start, none where there is none.
fn spaces(text: &[u8]) -> Option<&[u8]> {
    let n = text.iter().take_while(|&&b| bash::is_space(b)).count();
    (n > 0).then(|| &text[n..])
}

/// The pattern of `git log -G` that finds the commits whose diff of the overview adds or removes
/// the line with this date: the date and its ordinal up to the comma, its brackets as classes.
pub fn anchor_pattern(date: &[u8]) -> Vec<u8> {
    let mut pattern = b"Last design revision:.. *".to_vec();
    for &b in date {
        match b {
            b'(' => pattern.extend_from_slice(b"[(]"),
            b')' => pattern.extend_from_slice(b"[)]"),
            _ => pattern.push(b),
        }
    }
    pattern.push(b',');
    pattern
}

/// The top-level entries the changes touched, each with the number of changes, from the output of
/// `git log --no-merges --name-only --format=%x01`: an entry once per commit, the directory of a
/// path with its slash; ordered as `sort | uniq -c | sort -rn` orders them, the most changes
/// first, ties by the line descending, and each read back as `read -r n entry` reads it. The shell
/// leaves out each that no longer exists.
pub fn scopes(log: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut counts: BTreeMap<Vec<u8>, u64> = BTreeMap::new();
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for line in bash::awk_lines(log) {
        if line == b"\x01" {
            seen.clear();
            continue;
        }
        if line.is_empty() {
            continue;
        }
        let entry = match line.iter().position(|&b| b == b'/') {
            Some(at) => line[..=at].to_vec(),
            None => line.to_vec(),
        };
        if !seen.contains(&entry) {
            *counts.entry(entry.clone()).or_default() += 1;
            seen.push(entry);
        }
    }
    let mut lines: Vec<(u64, Vec<u8>)> = counts
        .into_iter()
        .map(|(entry, n)| {
            let mut line = format!("{n:>7} ").into_bytes();
            line.extend_from_slice(&entry);
            (n, line)
        })
        .collect();
    lines.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    lines
        .into_iter()
        .map(|(_, line)| bash::read_pair(&line))
        .collect()
}

/// The pathspecs of the changes the sensor counts: everything outside `docs/`.
pub const OUTSIDE_DOCS: [&str; 2] = [".", ":(exclude)docs"];

/// The pathspec of the specs of the plan, as git matches it, its `*` across a slash too.
const SPEC_FILES: &str = "docs/plan/*/spec.md";

/// What the sensor asks the shell of the history of the closed specs.
/// The bash reads it spec by spec, and what it reads next is named by the answer before: the
/// commit that bounds a spec's changes, the merge that closes it, and the branch that merge
/// brings in. No value read up front tells the shell what to read
/// (API-sensors-revision-due-departs). Only the shell implements it.
pub trait History {
    /// The lines of `git rev-list <options> <range> [-- <pathspecs>]`, each as `read -r` reads it.
    fn rev_list(
        &mut self,
        options: &[&str],
        range: &str,
        pathspecs: &[&str],
    ) -> Result<Vec<String>, Refusal>;
    /// The output of `git log <options> <range> [-- <pathspecs>]`.
    fn log(
        &mut self,
        options: &[&str],
        range: &str,
        pathspecs: &[&str],
    ) -> Result<Vec<u8>, Refusal>;
    /// Whether `git merge-base --is-ancestor <ancestor> <commit>` exits 0.
    fn is_ancestor(&mut self, ancestor: &str, commit: &str) -> Result<bool, Refusal>;
}

/// The changes of the count a closed spec covers, each kept by the first spec that took it, and the
/// specs that left one out, each once, in the order the bash names them; and the fixups among the
/// changes, which no spec takes.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    pub changes: BTreeSet<String>,
    pub specs: Vec<Vec<u8>>,
    pub fixups: BTreeSet<String>,
}

/// The changes the count leaves out, of the `changes` git lists for the range, `<anchor>..HEAD` or
/// `HEAD`, asked of `history` as the bash asks git; none where the range holds no change, where the
/// bash asks nothing.
pub fn left_out(
    range: &str,
    changes: &[String],
    history: &mut dyn History,
) -> Result<LeftOut, Refusal> {
    let mut out = LeftOut::default();
    if changes.is_empty() {
        return Ok(out);
    }
    let log = history.log(&["--no-merges", "--format=%H %s"], range, &OUTSIDE_DOCS)?;
    out.fixups = fixups(&log);
    let first_parent = history.rev_list(&["--first-parent"], "HEAD", &[])?;
    let on_first_parent: HashSet<&String> = first_parent.iter().collect();
    let all_specs =
        spec_names(&history.log(&["--format=", "--name-only"], "HEAD", &[SPEC_FILES])?);
    let closers = closers(&history.log(
        &["--diff-filter=D", "--format=%x01%H", "--name-only"],
        "HEAD",
        &[SPEC_FILES],
    )?);
    let anchor = range.strip_suffix("..HEAD");
    // The range up to its HEAD, which the bound takes the place of.
    let from = range.strip_suffix("HEAD").unwrap_or(range);
    for (closer, spec) in closers {
        // A spec closed before the line covers no change of the count.
        if let Some(anchor) = anchor
            && history.is_ancestor(&closer, anchor)?
        {
            continue;
        }
        let mut holding: HashSet<String> = history
            .rev_list(&["--ancestry-path"], &format!("{closer}..HEAD"), &[])?
            .into_iter()
            .collect();
        holding.insert(closer.clone());
        // The oldest commit on HEAD's first-parent line that holds the closer.
        let bound = first_parent
            .iter()
            .rev()
            .find(|commit| holding.contains(*commit))
            .ok_or_else(|| Refusal {
                sensor: SENSOR.name,
                reason: "git",
                message: format!("no commit of HEAD's first-parent line holds {closer}"),
            })?;
        let span = format!("{from}{bound}");
        let mut of_spec: HashSet<String> = HashSet::new();
        let dir = format!("docs/plan/{}/", utf8(&spec)?);
        // The commits of the span that delete a file of the spec's directory, and those of them
        // that delete a ticket file, any file there but its `spec.md`
        // (API-revision-due-reads-ticket-merges).
        let (deletions, ticket_deletions) = deletions(&history.log(
            &["--diff-filter=D", "--format=%x01%H", "--name-only"],
            &span,
            &[&dir],
        )?);
        of_spec.extend(deletions);
        let mut ticket = b"ticket/".to_vec();
        ticket.extend_from_slice(&spec);
        ticket.push(b'/');
        let mut deleting_merges = Vec::new();
        for (merge, subject) in merges(&history.log(&["--merges", "--format=%H %s"], &span, &[])?) {
            let brought_in = format!("{merge}^1..{merge}");
            if merged_branch(&subject).starts_with(&ticket) {
                of_spec.extend(history.rev_list(&[], &brought_in, &[])?);
            } else if !ticket_deletions.is_empty() && on_first_parent.contains(&merge) {
                let branch = history.rev_list(&[], &brought_in, &[])?;
                if branch
                    .iter()
                    .any(|commit| ticket_deletions.contains(commit))
                {
                    deleting_merges.push((brought_in, branch));
                }
            }
        }
        for (brought_in, branch) in deleting_merges {
            let others = elsewhere(&brought_in, &spec, &all_specs, history)?;
            of_spec.extend(branch.into_iter().filter(|commit| !others.contains(commit)));
        }
        of_spec.extend(closing_commits(&closer, bound, &spec, &all_specs, history)?);
        of_spec.extend(named_commits(&span, &spec, history)?);
        let mut n = 0;
        for commit in history.rev_list(&["--no-merges"], &span, &OUTSIDE_DOCS)? {
            // The first spec that takes a change keeps it.
            if of_spec.contains(&commit)
                && !out.fixups.contains(&commit)
                && out.changes.insert(commit)
            {
                n += 1;
            }
        }
        if n > 0 && !out.specs.contains(&spec) {
            out.specs.push(spec);
        }
    }
    Ok(out)
}

/// The commits of the lines `<commit> <subject>` whose subject is a fixup's, as the bash matches
/// `^(fixup|squash|amend)!\ ` in what follows the first space.
fn fixups(log: &[u8]) -> BTreeSet<String> {
    let marks = [&b"fixup! "[..], b"squash! ", b"amend! "];
    bash::read_lines(log)
        .into_iter()
        .filter_map(|line| {
            let blank = line.iter().position(|&b| b == b' ')?;
            let subject = &line[blank + 1..];
            marks
                .iter()
                .any(|mark| subject.starts_with(mark))
                .then(|| String::from_utf8_lossy(&line[..blank]).into_owned())
        })
        .collect()
}

/// The commits of the closing merge its spec takes: the innermost merge up to the bound whose range
/// holds the closer, unless it merges a `feat/` branch, which carries topics of no spec too. `all`
/// names every spec the history held, and the spec takes only the commits no other reading of the
/// clause gives to another of them.
fn closing_commits(
    closer: &str,
    bound: &str,
    spec: &[u8],
    all: &[Vec<u8>],
    history: &mut dyn History,
) -> Result<Vec<String>, Refusal> {
    let mut closing = None;
    for merge in history.rev_list(
        &["--merges", "--topo-order", "--ancestry-path"],
        &format!("{closer}..{bound}"),
        &[],
    )? {
        if !history.is_ancestor(closer, &format!("{merge}^1"))? {
            closing = Some(merge);
        }
    }
    let Some(closing) = closing else {
        return Ok(Vec::new());
    };
    // The subject as `$(…)` gives it: its trailing newlines and its NUL bytes dropped.
    let subject = history.log(&["-1", "--format=%s"], &closing, &[])?;
    let subject: Vec<u8> = bash::substituted(&subject)
        .iter()
        .copied()
        .filter(|&b| b != 0)
        .collect();
    if merged_branch(&subject).starts_with(b"feat/") {
        return Ok(Vec::new());
    }
    let brought_in = format!("{closing}^1..{closing}");
    let others = elsewhere(&brought_in, spec, all, history)?;
    Ok(history
        .rev_list(&[], &brought_in, &[])?
        .into_iter()
        .filter(|commit| !others.contains(commit))
        .collect())
}

/// The changes the count keeps: those of `changes` that no closed spec covers and that are no
/// fixup, in their order.
pub fn counted<'a>(changes: &'a [String], left: &LeftOut) -> Vec<&'a str> {
    changes
        .iter()
        .filter(|commit| !left.changes.contains(*commit) && !left.fixups.contains(*commit))
        .map(String::as_str)
        .collect()
}

/// The name of a spec as text, which a pathspec of git takes; a name git wrote that is no UTF-8,
/// as it writes one under `core.quotePath=false`, is not decided.
fn utf8(spec: &[u8]) -> Result<&str, Refusal> {
    std::str::from_utf8(spec).map_err(|_| Refusal {
        sensor: SENSOR.name,
        reason: "git",
        message: format!(
            "git log wrote the spec docs/plan/{}/, whose name is no UTF-8",
            String::from_utf8_lossy(spec)
        ),
    })
}

/// The merges of `git log --merges --format='%H %s'`, each as `read -r m subject` reads it.
fn merges(out: &[u8]) -> Vec<(String, Vec<u8>)> {
    bash::read_lines(out)
        .into_iter()
        .map(|line| {
            let (merge, subject) = bash::read_pair(line);
            (String::from_utf8_lossy(&merge).into_owned(), subject)
        })
        .collect()
}

/// The commits of `git log --diff-filter=D --format=%x01%H --name-only -- docs/plan/<spec>/`, and
/// those of them that delete a ticket file: a path other than the directory's `spec.md`.
fn deletions(out: &[u8]) -> (Vec<String>, HashSet<String>) {
    let mut all = Vec::new();
    let mut tickets = HashSet::new();
    for line in bash::awk_lines(out) {
        if let Some(rest) = line.strip_prefix(b"\x01") {
            all.push(String::from_utf8_lossy(rest).into_owned());
        } else if !line.is_empty()
            && spec_of(line).is_none()
            && let Some(commit) = all.last()
        {
            tickets.insert(commit.clone());
        }
    }
    (all, tickets)
}

/// The closing commit and the spec of each `spec.md` the output of
/// `git log --diff-filter=D --format=%x01%H --name-only` deletes, as the awk prints them,
/// `docs/plan/<spec>/spec.md` alone, and `read -r closer spec` reads them back.
fn closers(out: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut commit: &[u8] = b"";
    let mut found = Vec::new();
    for line in bash::awk_lines(out) {
        if let Some(rest) = line.strip_prefix(b"\x01") {
            commit = rest;
        } else if let Some(spec) = spec_of(line).filter(|spec| !spec.is_empty()) {
            let (closer, spec) = bash::read_pair(&[commit, b" ", spec].concat());
            found.push((String::from_utf8_lossy(&closer).into_owned(), spec));
        }
    }
    found
}

/// The name of the spec a path `docs/plan/<spec>/spec.md` holds, `<spec>` without a slash.
fn spec_of(path: &[u8]) -> Option<&[u8]> {
    let name = path
        .strip_prefix(b"docs/plan/")?
        .strip_suffix(b"/spec.md")?;
    (!name.contains(&b'/')).then_some(name)
}

/// The directory of the plan a path stands in, as `^docs/plan/[^/]+/` matches it: none where it
/// stands in none.
fn plan_dir(path: &[u8]) -> Option<&[u8]> {
    let rest = path.strip_prefix(b"docs/plan/")?;
    let end = rest.iter().position(|&b| b == b'/')?;
    (end > 0).then(|| &rest[..end])
}

/// Every spec the history has held a `spec.md` for, from `git log --format= --name-only`, as sed
/// cuts it out and `sort -u` keeps each once.
fn spec_names(out: &[u8]) -> Vec<Vec<u8>> {
    let names: BTreeSet<Vec<u8>> = bash::sed_lines(out)
        .filter_map(spec_of)
        .map(<[u8]>::to_vec)
        .collect();
    names.into_iter().collect()
}

/// The branch a merge's subject names as the one merged, as a pull request's merge and git write
/// it, `merged_branch` of the bash; empty otherwise.
fn merged_branch(subject: &[u8]) -> Vec<u8> {
    let pull = regex!(r"(?-u)^Merge pull request #[0-9]+ from [^/ ]+/([^ ]+)");
    let branch = regex!(r"(?-u)^Merge (remote-tracking )?branch '([^']+)'");
    if let Some(found) = pull.captures(subject) {
        return found[1].to_vec();
    }
    let Some(found) = branch.captures(subject) else {
        return Vec::new();
    };
    let name = &found[2];
    if found.get(1).is_none() {
        return name.to_vec();
    }
    // `${name#*/}`: the shortest prefix up to a slash dropped, the whole name where it has none.
    match name.iter().position(|&b| b == b'/') {
        Some(at) => name[at + 1..].to_vec(),
        None => name.to_vec(),
    }
}

/// Whether the awk's `p[3] != spec` holds for the two names. Both come from input, `split` and
/// `-v`, so awk compares them as numbers where both are numeric strings, and as strings otherwise:
/// `1` and `01` are the same spec there. A name that awks read otherwise is not decided where the
/// other name may be a number too and the two differ as strings: a decimal form out of the range
/// of a normal double, which mawk reads as text, and a hexadecimal number, `inf`, or `nan`.
fn awk_differs(a: &[u8], b: &[u8]) -> Result<bool, Refusal> {
    match (spec_number(a), spec_number(b)) {
        (AwkNumber::Number(x), AwkNumber::Number(y)) => Ok(x != y),
        _ if a == b => Ok(false),
        (AwkNumber::Text, _) | (_, AwkNumber::Text) => Ok(true),
        _ => Err(Refusal {
            sensor: SENSOR.name,
            reason: "git",
            message: format!(
                "the specs '{}' and '{}' read as numbers in one awk and as text in another",
                String::from_utf8_lossy(a),
                String::from_utf8_lossy(b)
            ),
        }),
    }
}

/// How awks read a name as a number.
#[derive(Debug, PartialEq)]
enum AwkNumber {
    /// A numeric string every awk reads with this value: a decimal form within the range of a
    /// normal double, or zero.
    Number(f64),
    /// A name that awks read otherwise: a decimal form that overflows, underflows, or is
    /// subnormal, which mawk reads as text, or a hexadecimal number, `inf`, or `nan` as a whole.
    Ambiguous,
    /// A name no awk reads as a number.
    Text,
}

/// The name read as awks read a numeric string: blanks around it, a sign, then the number.
fn spec_number(name: &[u8]) -> AwkNumber {
    let blank = |b: &u8| matches!(b, b' ' | b'\t' | b'\n');
    let start = name.iter().position(|b| !blank(b)).unwrap_or(name.len());
    let end = name
        .iter()
        .rposition(|b| !blank(b))
        .map_or(start, |i| i + 1);
    let text = &name[start..end];
    let unsigned = text
        .strip_prefix(b"+")
        .or_else(|| text.strip_prefix(b"-"))
        .unwrap_or(text);
    if let Some(mantissa) = decimal_mantissa(unsigned) {
        let value: f64 = std::str::from_utf8(text)
            .ok()
            .and_then(|text| text.parse().ok())
            .expect("a decimal form parses");
        let nonzero = mantissa.iter().any(|&b| (b'1'..=b'9').contains(&b));
        // An infinite value is no normal one either.
        return if (value != 0.0 && !value.is_normal()) || (value == 0.0 && nonzero) {
            AwkNumber::Ambiguous
        } else {
            AwkNumber::Number(value)
        };
    }
    let lower = unsigned.to_ascii_lowercase();
    if is_hexadecimal(&lower)
        || lower == b"inf"
        || lower == b"infinity"
        || lower == b"nan"
        || lower
            .strip_prefix(b"nan(")
            .and_then(|rest| rest.strip_suffix(b")"))
            .is_some_and(|inner| {
                inner
                    .iter()
                    .all(|&b| b.is_ascii_alphanumeric() || b == b'_')
            })
    {
        return AwkNumber::Ambiguous;
    }
    AwkNumber::Text
}

/// The mantissa of an unsigned decimal form, digits with one optional point and at least one
/// digit, then an optional exponent; none where the text is no such form.
fn decimal_mantissa(text: &[u8]) -> Option<&[u8]> {
    let end = text
        .iter()
        .position(|&b| b == b'e' || b == b'E')
        .unwrap_or(text.len());
    let (mantissa, exponent) = text.split_at(end);
    let mantissa_ok = mantissa.iter().filter(|&&b| b == b'.').count() <= 1
        && mantissa.iter().any(u8::is_ascii_digit)
        && mantissa.iter().all(|&b| b.is_ascii_digit() || b == b'.');
    let exponent_ok = match exponent {
        [] => true,
        [_, rest @ ..] => {
            let rest = rest
                .strip_prefix(b"+")
                .or_else(|| rest.strip_prefix(b"-"))
                .unwrap_or(rest);
            !rest.is_empty() && rest.iter().all(u8::is_ascii_digit)
        }
    };
    (mantissa_ok && exponent_ok).then_some(mantissa)
}

/// Whether the lower-case text is a whole hexadecimal number as `strtod` reads one: `0x`, hex
/// digits with one optional point and at least one digit, and an optional binary exponent.
fn is_hexadecimal(text: &[u8]) -> bool {
    let Some(rest) = text.strip_prefix(b"0x") else {
        return false;
    };
    let end = rest.iter().position(|&b| b == b'p').unwrap_or(rest.len());
    let (mantissa, exponent) = rest.split_at(end);
    let mantissa_ok = mantissa.iter().filter(|&&b| b == b'.').count() <= 1
        && mantissa.iter().any(u8::is_ascii_hexdigit)
        && mantissa.iter().all(|&b| b.is_ascii_hexdigit() || b == b'.');
    let exponent_ok = match exponent {
        [] => true,
        [_, rest @ ..] => {
            let rest = rest
                .strip_prefix(b"+")
                .or_else(|| rest.strip_prefix(b"-"))
                .unwrap_or(rest);
            !rest.is_empty() && rest.iter().all(u8::is_ascii_digit)
        }
    };
    mantissa_ok && exponent_ok
}

/// Whether the text holds ` <name> `, as the bash's `[[ … == *" $name "* ]]` and the awk's `index`
/// find a name in the specs joined by spaces.
fn among(joined: &[u8], name: &[u8]) -> bool {
    let mut needle = vec![b' '];
    needle.extend_from_slice(name);
    needle.push(b' ');
    bash::contains(joined, &needle)
}

/// The commits of the range that another reading of the clause gives to another spec, one of
/// `all`: it deletes a file under `docs/plan/<other>/`, the merge of a branch `ticket/<other>/`
/// brings it in, or its message names `<other>`; `elsewhere` of the bash.
fn elsewhere(
    range: &str,
    spec: &[u8],
    all: &[Vec<u8>],
    history: &mut dyn History,
) -> Result<HashSet<String>, Refusal> {
    let mut joined = vec![b' '];
    joined.extend_from_slice(&all.join(&b' '));
    joined.push(b' ');
    let mut found = HashSet::new();
    let deleted = history.log(
        &["--diff-filter=D", "--format=%x01%H", "--name-only"],
        range,
        &["docs/plan/"],
    )?;
    let mut commit: &[u8] = b"";
    for line in bash::awk_lines(&deleted) {
        if let Some(rest) = line.strip_prefix(b"\x01") {
            commit = rest;
        } else if let Some(other) = plan_dir(line)
            && among(&joined, other)
            && awk_differs(other, spec)?
        {
            found.insert(String::from_utf8_lossy(commit).into_owned());
        }
    }
    for (merge, subject) in merges(&history.log(&["--merges", "--format=%H %s"], range, &[])?) {
        let branch = merged_branch(&subject);
        let Some(rest) = branch.strip_prefix(b"ticket/") else {
            continue;
        };
        let Some(end) = rest.iter().position(|&b| b == b'/') else {
            continue;
        };
        let other = &rest[..end];
        if other != spec && among(&joined, other) {
            found.extend(history.rev_list(&[], &format!("{merge}^1..{merge}"), &[])?);
        }
    }
    for other in all.iter().filter(|other| other.as_slice() != spec) {
        found.extend(named_commits(range, other, history)?);
    }
    Ok(found)
}

/// The commits of the range whose message names a ticket of the spec or the spec, as the bash's
/// `git log --no-merges --format='%x01%H%n%B'` and its awk read them; none for a name the bash
/// does not read so.
fn named_commits(
    range: &str,
    spec: &[u8],
    history: &mut dyn History,
) -> Result<Vec<String>, Refusal> {
    let Some(names) = naming(spec) else {
        return Ok(Vec::new());
    };
    let log = history.log(&["--no-merges", "--format=%x01%H%n%B"], range, &[])?;
    Ok(named_in(&log, &names))
}

/// The expression of the awk that finds a ticket of the spec or the spec named as a word of its
/// own: `ticket 03 of <spec>`, `tickets 01, 02 and 03 of <spec>`, or `spec <spec>`, the first
/// letter of either case. None for a name of other bytes than letters, digits, `.`, `_`, and `-`.
fn naming(spec: &[u8]) -> Option<Regex> {
    let plain = |b: &u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-');
    if spec.is_empty() || !spec.iter().all(plain) {
        return None;
    }
    let name = String::from_utf8_lossy(spec).replace('.', "[.]");
    Some(
        Regex::new(&format!(
            r"(?-u)(^|[^A-Za-z0-9_-])([Tt]ickets? [0-9]+(( ?, ?|,? and )[0-9]+)* of|[Ss]pec) {name}([^A-Za-z0-9_-]|$)"
        ))
        .expect("a valid pattern"),
    )
}

/// The commits of the log whose message the expression matches, each message read with its lines
/// joined by a space and each run of spaces and tabs as one space, as the awk reads them.
fn named_in(log: &[u8], names: &Regex) -> Vec<String> {
    let mut found = Vec::new();
    let mut commit: &[u8] = b"";
    let mut body: Vec<u8> = Vec::new();
    let mut close = |commit: &[u8], body: &[u8]| {
        if !commit.is_empty() && names.is_match(&squeezed(body)) {
            found.push(String::from_utf8_lossy(commit).into_owned());
        }
    };
    for line in bash::awk_lines(log) {
        if let Some(rest) = line.strip_prefix(b"\x01") {
            close(commit, &body);
            commit = rest;
            body.clear();
        } else {
            body.push(b' ');
            body.extend_from_slice(line);
        }
    }
    close(commit, &body);
    found
}

/// The text with each run of spaces and tabs as one space, as `gsub(/[ \t]+/, " ")` writes it.
fn squeezed(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for &b in text {
        let blank = matches!(b, b' ' | b'\t');
        if blank && out.last() == Some(&b' ') {
            continue;
        }
        out.push(if blank { b' ' } else { b });
    }
    out
}

/// Whether the revision is due: the count has reached the number.
pub fn is_due(line: &Line, count: u64) -> bool {
    count >= line.due_after
}

/// The path the bash tests for existence for an entry: the entry without one trailing slash.
pub fn scope_path(entry: &[u8]) -> &[u8] {
    entry.strip_suffix(b"/").unwrap_or(entry)
}

/// The report: the count against the number, the line on the changes a closed spec covers and the
/// one on the fixups, each where any was left out, and where the revision is due, the entries that
/// still exist with the number of changes each, as `scopes` gives them.
pub fn report(line: &Line, count: u64, left: &LeftOut, scopes: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
    let from = match &line.date {
        Some(date) => String::from_utf8_lossy(date).into_owned(),
        None => "the first commit".to_owned(),
    };
    let number = String::from_utf8_lossy(&line.number);
    let due = is_due(line, count);
    let mut out = if due {
        format!(
            "Design revision sensor: {count} changes outside docs/ since {from}, due after {number} — DUE: run the design-revision skill over the directories they touched, then move the line (NUC-design-is-revised §5).\n"
        )
    } else {
        format!(
            "Design revision sensor: {count} of {number} changes outside docs/ since {from} — not yet due.\n"
        )
    }
    .into_bytes();
    out.extend(left_line(left));
    out.extend(fixups_line(left.fixups.len()).into_bytes());
    if !due {
        return out;
    }
    for (n, entry) in scopes {
        out.extend_from_slice(b"  - ");
        out.extend_from_slice(entry);
        out.extend_from_slice(b" (");
        out.extend_from_slice(n);
        out.extend_from_slice(if n == b"1" {
            b" change)\n"
        } else {
            b" changes)\n"
        });
    }
    out
}

/// The line on the fixups left out, none where there is none.
fn fixups_line(n: usize) -> String {
    match n {
        0 => String::new(),
        1 => "  1 fixup is left out: the rebuild of its branch folds it into the commit it names \
              (NUC-design-is-revised §4).\n"
            .to_owned(),
        _ => format!(
            "  {n} fixups are left out: the rebuild of their branch folds each into the commit it \
             names (NUC-design-is-revised §4).\n"
        ),
    }
}

/// The line on the changes a closed spec covers, none where none was left out: their number, and
/// the specs, three at most and the number of the rest, joined as the bash joins them, each comma
/// followed by a space, those inside a name too.
fn left_line(left: &LeftOut) -> Vec<u8> {
    let n = left.changes.len();
    if n == 0 {
        return Vec::new();
    }
    let (specs, whose) = match left.specs.as_slice() {
        [one] => ([b"spec ".as_slice(), one].concat(), "the spec's revision"),
        all => {
            let shown = all[..all.len().min(3)].join(&b',');
            let mut specs = b"specs ".to_vec();
            for &b in &shown {
                specs.extend_from_slice(if b == b',' {
                    b", "
                } else {
                    std::slice::from_ref(&b)
                });
            }
            if all.len() > 3 {
                specs.extend_from_slice(format!(" and {} more", all.len() - 3).as_bytes());
            }
            (specs, "each spec's revision")
        }
    };
    let (s, is, them) = if n == 1 {
        ("", "is", "it")
    } else {
        ("s", "are", "them")
    };
    let mut line = format!("  {n} change{s} of the closed ").into_bytes();
    line.extend_from_slice(&specs);
    line.extend_from_slice(
        format!(" {is} left out: {whose} surveyed {them} (NUC-design-is-revised §4).\n").as_bytes(),
    );
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str) -> Result<Line, &'static str> {
        read(Some(text.as_bytes())).map_err(|refusal| refusal.reason)
    }

    #[test]
    fn the_line_reads_its_date_ordinal_and_number() {
        let read =
            line("x\n> **Last design revision:** 2026-11-18 (2), due after 20 changes. The\n")
                .unwrap();
        assert_eq!(read.date.as_deref(), Some(&b"2026-11-18 (2)"[..]));
        assert_eq!(read.number, b"20");
        assert_eq!(read.due_after, 20);
        let none = line("**Last design revision:**\tnone yet,  due after 50 changes.");
        assert_eq!(none.unwrap().date, None);
    }

    #[test]
    fn a_missing_overview_line_or_shape_is_refused_by_its_reason() {
        assert_eq!(read(None).map_err(|r| r.reason), Err("overview"));
        assert_eq!(line("no line here\n"), Err("line"));
        // The first line with the mark is the one read, even where a later one would match.
        assert_eq!(
            line(
                "**Last design revision:** soon\n**Last design revision:** none yet, due after 5 changes.\n"
            ),
            Err("unreadable")
        );
        assert_eq!(
            line("**Last design revision:** none yet, due after 05 changes."),
            Err("unreadable")
        );
        assert_eq!(
            line("**Last design revision:** none yet, due after 99999999999999999999 changes."),
            Err("number")
        );
        let key = |overview: Option<&[u8]>| read(overview).map(|_| ()).map_err(|r| r.to_string());
        assert!(
            key(None)
                .unwrap_err()
                .ends_with(" [sense/revision-due:overview]")
        );
        let past = b"**Last design revision:** none yet, due after 99999999999999999999 changes.\n";
        assert!(
            key(Some(past))
                .unwrap_err()
                .ends_with(" [sense/revision-due:number]")
        );
    }

    #[test]
    fn a_later_mark_on_the_line_matches_where_the_first_does_not() {
        let read = line(
            "**Last design revision:** x **Last design revision:** none yet, due after 3 changes.",
        )
        .unwrap();
        assert_eq!(read.number, b"3");
    }

    #[test]
    fn the_anchor_takes_the_ordinal_up_to_the_comma() {
        assert_eq!(
            anchor_pattern(b"2026-11-18 (2)"),
            b"Last design revision:.. *2026-11-18 [(]2[)],".to_vec()
        );
    }

    #[test]
    fn scopes_count_each_entry_once_a_commit_and_order_as_sort_rn() {
        let log =
            b"\x01\n\nsrc/a.rs\nsrc/b.rs\nREADME.md\n\x01\n\nsrc/c.rs\nscripts/x.sh\n\x01\n\nb\n";
        let got: Vec<(String, String)> = scopes(log)
            .into_iter()
            .map(|(n, e)| (String::from_utf8(n).unwrap(), String::from_utf8(e).unwrap()))
            .collect();
        let want = [
            ("2", "src/"),
            ("1", "scripts/"),
            ("1", "b"),
            ("1", "README.md"),
        ];
        let want: Vec<(String, String)> = want
            .iter()
            .map(|(n, e)| (n.to_string(), e.to_string()))
            .collect();
        assert_eq!(got, want);
    }

    #[test]
    fn the_report_cites_the_adr_and_counts_changes() {
        let due = Line {
            date: Some(b"2026-01-01".to_vec()),
            number: b"2".to_vec(),
            due_after: 2,
        };
        let scopes = vec![
            (b"2".to_vec(), b"src/".to_vec()),
            (b"1".to_vec(), b"x".to_vec()),
        ];
        let out = String::from_utf8(report(&due, 3, &LeftOut::default(), &scopes)).unwrap();
        assert_eq!(
            out,
            "Design revision sensor: 3 changes outside docs/ since 2026-01-01, due after 2 — DUE: run the design-revision skill over the directories they touched, then move the line (NUC-design-is-revised §5).\n  - src/ (2 changes)\n  - x (1 change)\n"
        );
        let not_yet = Line {
            date: None,
            number: b"50".to_vec(),
            due_after: 50,
        };
        assert_eq!(
            String::from_utf8(report(&not_yet, 7, &LeftOut::default(), &[])).unwrap(),
            "Design revision sensor: 7 of 50 changes outside docs/ since the first commit — not yet due.\n"
        );
    }

    #[test]
    fn a_merged_branch_is_the_one_a_subject_names_as_merged() {
        let cases: [(&[u8], &[u8]); 7] = [
            (
                b"Merge pull request #1 from o/ticket/s1/01-a",
                b"ticket/s1/01-a",
            ),
            (b"Merge pull request #2 from o/feat/x more", b"feat/x"),
            (b"Merge branch 'ticket/s1/02-b'", b"ticket/s1/02-b"),
            (b"Merge branch 'main' into ticket/s1/01-a", b"main"),
            (
                b"Merge remote-tracking branch 'origin/ticket/s1/03-c'",
                b"ticket/s1/03-c",
            ),
            (b"Merge remote-tracking branch 'local'", b"local"),
            (b"merge ticket/s1/01-a", b""),
        ];
        for (subject, branch) in cases {
            assert_eq!(merged_branch(subject), branch.to_vec(), "{subject:?}");
        }
    }

    #[test]
    fn a_message_names_a_ticket_or_the_spec_as_a_word_of_its_own() {
        let names = naming(b"s1").unwrap();
        let log = b"\x01a\nticket 03 of s1\n\n\x01b\nTickets 01, 02, and 03 of s1.\n\x01c\nthe revision of spec s1\n\x01d\ncites NUC-s1\n\x01e\nspec s1x and tickets 01 of s1-two\n\x01f\nLands ticket 01 of\ns1, wrapped.\n\x01g\ntickets\t01,02 of s1\n\x01h\nNUC-spec s1\n\x01i\nxticket 01 of s1\n";
        assert_eq!(named_in(log, &names), ["a", "b", "c", "f", "g"]);
        // A dot in the name is a dot, and a name of other bytes is not read.
        let dotted = naming(b"v0.13").unwrap();
        assert_eq!(
            named_in(b"\x01a\nspec v0x13\n\x01b\nspec v0.13\n", &dotted),
            ["b"]
        );
        assert!(naming(b"a b").is_none());
        assert!(naming(b"").is_none());
    }

    #[test]
    fn the_closers_are_the_deleted_specs_of_the_plan_alone() {
        let log = b"\x01c2\n\ndocs/plan/s2/spec.md\ndocs/plan/a/b/spec.md\n\x01c1\n\ndocs/plan/s1/spec.md\n\"docs/plan/\\303/spec.md\"\n";
        assert_eq!(
            closers(log),
            [
                ("c2".to_owned(), b"s2".to_vec()),
                ("c1".to_owned(), b"s1".to_vec())
            ]
        );
        let names = b"docs/plan/s2/spec.md\ndocs/plan/s1/spec.md\ndocs/plan/s2/spec.md\ndocs/plan/x/y/spec.md\n";
        assert_eq!(spec_names(names), [b"s1".to_vec(), b"s2".to_vec()]);
    }

    #[test]
    fn the_left_out_line_names_three_specs_and_counts_the_rest() {
        let left = |n: usize, specs: &[&str]| LeftOut {
            changes: (0..n).map(|i| i.to_string()).collect(),
            specs: specs.iter().map(|s| s.as_bytes().to_vec()).collect(),
            fixups: BTreeSet::new(),
        };
        let line = |left: LeftOut| String::from_utf8(left_line(&left)).unwrap();
        assert_eq!(line(left(0, &[])), "");
        assert_eq!(
            line(left(1, &["s1"])),
            "  1 change of the closed spec s1 is left out: the spec's revision surveyed it (NUC-design-is-revised §4).\n"
        );
        assert_eq!(
            line(left(2, &["s2", "s1"])),
            "  2 changes of the closed specs s2, s1 are left out: each spec's revision surveyed them (NUC-design-is-revised §4).\n"
        );
        // A comma inside a name is followed by a space too, as the bash's substitution writes it.
        assert_eq!(
            line(left(5, &["s4", "a,b", "s2", "s1"])),
            "  5 changes of the closed specs s4, a, b, s2 and 1 more are left out: each spec's revision surveyed them (NUC-design-is-revised §4).\n"
        );
    }

    #[test]
    fn a_fixup_is_named_by_the_mark_that_opens_its_subject() {
        let log = b"a1 fixup! x\nb2 squash! x\nc3 amend! x\nd4 fixup!x\ne5 fix: a fixup! x\nf6\na7  fixup! x\n";
        let found: Vec<String> = fixups(log).into_iter().collect();
        assert_eq!(found, ["a1", "b2", "c3"]);
    }

    #[test]
    fn the_fixups_stand_on_a_line_of_their_own_after_the_specs() {
        let left = |n: usize| LeftOut {
            changes: ["s".to_owned()].into(),
            specs: vec![b"s1".to_vec()],
            fixups: (0..n).map(|i| i.to_string()).collect(),
        };
        let line = Line {
            date: None,
            due_after: 5,
            number: b"5".to_vec(),
        };
        let lines = |n| {
            let report = String::from_utf8(report(&line, 2, &left(n), &[])).expect("UTF-8");
            report
                .lines()
                .skip(2)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        assert!(lines(0).is_empty());
        assert_eq!(
            lines(1),
            [
                "  1 fixup is left out: the rebuild of its branch folds it into the commit it \
              names (NUC-design-is-revised §4)."
            ]
        );
        assert_eq!(
            lines(2),
            [
                "  2 fixups are left out: the rebuild of their branch folds each into the commit \
              it names (NUC-design-is-revised §4)."
            ]
        );
        let changes = ["s", "0", "k"].map(str::to_owned);
        assert_eq!(counted(&changes, &left(1)), ["k"]);
    }

    #[test]
    fn without_a_change_nothing_is_asked() {
        struct Unasked;
        impl History for Unasked {
            fn rev_list(
                &mut self,
                _: &[&str],
                _: &str,
                _: &[&str],
            ) -> Result<Vec<String>, Refusal> {
                unreachable!("asked")
            }
            fn log(&mut self, _: &[&str], _: &str, _: &[&str]) -> Result<Vec<u8>, Refusal> {
                unreachable!("asked")
            }
            fn is_ancestor(&mut self, _: &str, _: &str) -> Result<bool, Refusal> {
                unreachable!("asked")
            }
        }
        let none = left_out("HEAD", &[], &mut Unasked).unwrap();
        assert_eq!(none, LeftOut::default());
    }

    #[test]
    fn a_closed_spec_whose_name_is_no_utf8_is_not_decided() {
        struct Fake;
        impl History for Fake {
            fn rev_list(
                &mut self,
                _: &[&str],
                _: &str,
                _: &[&str],
            ) -> Result<Vec<String>, Refusal> {
                Ok(vec!["c".to_owned()])
            }
            fn log(&mut self, options: &[&str], _: &str, _: &[&str]) -> Result<Vec<u8>, Refusal> {
                // The fixups and the names of the specs are read before the closers.
                if options[0] != "--diff-filter=D" {
                    return Ok(Vec::new());
                }
                Ok(b"\x01c\n\ndocs/plan/\xff/spec.md\n".to_vec())
            }
            fn is_ancestor(&mut self, _: &str, _: &str) -> Result<bool, Refusal> {
                unreachable!("the range has no anchor")
            }
        }
        let changes = ["c".to_owned()];
        let refusal = left_out("HEAD", &changes, &mut Fake).unwrap_err();
        assert_eq!(refusal.reason, "git");
    }

    #[test]
    fn two_spec_names_differ_as_awk_compares_them() {
        // As mawk 1.3.4 compares `p[3] != spec`: as numbers where both are decimal numbers within
        // the range of a normal double, blanks around them allowed.
        let cases: [(&[u8], &[u8], bool); 23] = [
            (b"1", b"01", false),
            (b"1.0", b"1", false),
            (b"1e0", b"1", false),
            (b"+1", b"1", false),
            (b"+.5", b"0.5", false),
            (b".5", b"0.5", false),
            (b"1.", b"1", false),
            (b"-0", b"0", false),
            (b"0e5", b"0", false),
            (b" 01", b"1", false),
            (b"01 ", b"1", false),
            (b"1a", b"1b", true),
            (b"1_", b"1", true),
            (b"1e", b"1", true),
            (b"s1", b"s2", true),
            (b"", b"0", true),
            (b" ", b"", true),
            (b"infra", b"01", true),
            (b"info", b"1", true),
            (b"nano", b"1", true),
            (b"0xg", b"1", true),
            (b" nan-", b"1", true),
            (b"inf", b"s1", true),
        ];
        for (a, b, differ) in cases {
            assert_eq!(awk_differs(a, b).unwrap(), differ, "{a:?} {b:?}");
        }
        assert!(!awk_differs(b"nan", b"nan").unwrap());
        assert!(!awk_differs(b"1e999", b"1e999").unwrap());
        // A name awks read otherwise is not decided against one that may be a number: hexadecimal,
        // inf, nan, and a decimal form that overflows, underflows, or is subnormal, which mawk
        // reads as text.
        let ambiguous: [(&[u8], &[u8]); 14] = [
            (b"0x1", b"1"),
            (b"inf", b"INF"),
            (b"infinity", b"1"),
            (b"nan", b"1"),
            (b"nan(x1)", b"1"),
            (b"1e999", b"2e999"),
            (b"1e999", b"1e1000"),
            (b"-1e999", b"-2e999"),
            (b"1e-400", b"2e-400"),
            (b"1e-999", b"0"),
            (b"1e-320", b"1.0e-320"),
            (b"4e-324", b"5e-324"),
            (b"1.7976931348623159e308", b"1e999"),
            (b"1e999", b"1"),
        ];
        for (a, b) in ambiguous {
            assert_eq!(awk_differs(a, b).unwrap_err().reason, "git", "{a:?} {b:?}");
        }
    }
}
