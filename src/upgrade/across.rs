//! The runner across the cut: where the old release's tree has `scripts/check-all.sh` and the new
//! release's has none, the runner is deleted, and each line of the project's own moves into
//! `nuc.toml` as a check where it can, or stands there as a comment and is listed
//! (API-upgrade-across-the-cut). Every function here is pure.

use std::collections::BTreeSet;

use super::{RUNNER_RULE, Tree, tag};
use crate::bash::find;
use crate::config::{self, Version};
use crate::finding::Finding;
use crate::runner::RUNNER;

/// A line of the project's own that does not move into `nuc.toml`.
pub const UNMOVED: &str = "unmoved";

/// A `run` line of the old runner that the project's runner lacks.
pub const DROPPED: &str = "dropped";

/// Whether the take-up crosses the cut: the old release's tree has the runner, and the new one's
/// has none.
pub fn crosses(old: &Tree, new: &Tree) -> bool {
    old.contains_key(RUNNER) && !new.contains_key(RUNNER)
}

/// What the runner leaves behind: `nuc.toml` with the checks and comments added and its `minimum`
/// raised, none where nothing changes, the judgments, and the raise.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub toml: Option<Vec<u8>>,
    pub judgments: Vec<Finding>,
    /// The `minimum` of `nuc.toml` before and after the take-up raised it, none where it stands.
    pub raised: Option<(Version, Version)>,
}

/// The inputs of [`moved`]: the old release's runner, the project's, none where it has none, and
/// `nuc.toml` as the plan leaves it, none where it leaves none.
pub struct Runners<'a> {
    pub old: &'a [u8],
    pub project: Option<&'a [u8]>,
    pub toml: Option<&'a [u8]>,
}

/// A check a line moves into: its label, and the words after `bash`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Check {
    label: String,
    words: Vec<String>,
}

/// The lines of the text, each without its line feed; a last line without one counts.
fn lines(text: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = text.split(|&b| b == b'\n').collect();
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines
}

/// The labels of the list `nuc` carries for the release, of the release it is read as, as
/// `nuc gate` reads it.
fn list_labels(release: Version) -> BTreeSet<&'static str> {
    crate::gate::lists::list_for(release)
        .map(|list| list.entries.iter().map(|entry| entry.label).collect())
        .unwrap_or_default()
}

/// The check a line of the form `run "<label>" <script> <argument>...` moves into, its words split
/// at spaces; why it does not move otherwise. A label holds no `"`, `\`, `$`, or backquote, which
/// the shell or TOML would read; each word is one a declared check accepts
/// (SEC-gate-executes-declared-checks §8).
fn parsed(line: &[u8]) -> Result<Check, String> {
    let form = "it is no line of the form run \"<label>\" <script> <argument>...".to_owned();
    let line = std::str::from_utf8(line).map_err(|_| form.clone())?;
    let rest = line.strip_prefix("run \"").ok_or_else(|| form.clone())?;
    let (label, rest) = rest.split_once('"').ok_or_else(|| form.clone())?;
    let rest = rest.strip_prefix(' ').ok_or_else(|| form.clone())?;
    if label.is_empty() || label.contains(['\\', '$', '`']) || label.chars().any(char::is_control) {
        return Err(form);
    }
    let words: Vec<String> = rest.split(' ').map(str::to_owned).collect();
    if let Some(word) = words
        .iter()
        .find(|word| word.is_empty() || !word.chars().all(config::is_plain))
    {
        return Err(format!(
            "the word '{word}' is none a declared check accepts, as a shell would read it or it is \
             empty"
        ));
    }
    Ok(Check {
        label: label.to_owned(),
        words,
    })
}

/// The labels `nuc.toml` declares, none where it cannot be read.
fn declared_labels(toml: Option<&[u8]>, running: Version) -> BTreeSet<String> {
    toml.and_then(|text| std::str::from_utf8(text).ok())
        .and_then(|text| config::load(text, running).ok())
        .map(|config| config.checks.into_iter().map(|check| check.label).collect())
        .unwrap_or_default()
}

/// A judgment of `upgrade/runner`.
fn judgment(reason: &'static str, line: Option<usize>, message: String) -> Finding {
    Finding {
        rule: RUNNER_RULE.id,
        reason,
        file: RUNNER.to_owned(),
        line,
        message,
    }
}

/// The take-up of the runner across the cut from `old` to `new`, for a `nuc` of version `running`.
/// Each line of the project's runner the old one has is the template's and is not moved. A blank
/// or comment line of the project's own is dropped. A `run` line whose label is new among the
/// checks of `nuc.toml` and of the new release's list, and whose words a declared check accepts,
/// moves as a check `bash <script> <argument>...`; any other line of the project's own is
/// `unmoved` and stands as a comment. Each `run` line of the old runner the project's lacks is
/// `dropped`. The additions follow the bytes of `nuc.toml`; where the file with them cannot be
/// read, every check stands as a comment instead.
pub fn moved(runners: &Runners<'_>, (old, new): (Version, Version), running: Version) -> Moved {
    let lifted = runners.toml.and_then(|text| lifted(text, new, running));
    let raised = lifted.as_ref().map(|(_, from, to)| (*from, *to));
    let toml = lifted
        .as_ref()
        .map_or(runners.toml, |(text, _, _)| Some(text.as_slice()));
    let ours: BTreeSet<&[u8]> = lines(runners.old).into_iter().collect();
    let project = runners.project.map(lines).unwrap_or_default();
    let theirs: BTreeSet<&[u8]> = project.iter().copied().collect();
    let mut judgments = Vec::new();
    let mut taken: BTreeSet<String> = declared_labels(toml, running);
    taken.extend(list_labels(new).into_iter().map(str::to_owned));
    let mut checks = Vec::new();
    let mut unmoved: Vec<&[u8]> = Vec::new();
    for (n, &line) in project.iter().enumerate() {
        let trimmed = line.trim_ascii();
        if ours.contains(line) || trimmed.is_empty() || trimmed.starts_with(b"#") {
            continue;
        }
        let why = match parsed(line) {
            Ok(check) if taken.contains(&check.label) => Err(format!(
                "its label '{}' is a check of nuc.toml or of the list of {} already",
                check.label,
                tag(new)
            )),
            other => other,
        };
        match why {
            Ok(check) => {
                taken.insert(check.label.clone());
                checks.push((n + 1, line, check));
            }
            Err(why) => {
                judgments.push(unmoved_judgment(n + 1, &why));
                unmoved.push(line);
            }
        }
    }
    for line in lines(runners.old) {
        if line.trim_ascii_start().starts_with(b"run ") && !theirs.contains(line) {
            judgments.push(judgment(
                DROPPED,
                None,
                format!(
                    "the project's runner lacks the line '{}' of {}, and the list of {} runs that \
                     check; turn its rules off in nuc.toml if the project means to",
                    String::from_utf8_lossy(line.trim_ascii()),
                    tag(old),
                    tag(new)
                ),
            ));
        }
    }
    if checks.is_empty() && unmoved.is_empty() {
        return Moved {
            toml: lifted.map(|(text, _, _)| text),
            judgments,
            raised,
        };
    }
    let with = added(toml, &checks, &unmoved, (old, new));
    let readable = std::str::from_utf8(&with)
        .ok()
        .is_some_and(|text| config::read(text, running).is_ok());
    if readable {
        return Moved {
            toml: Some(with),
            judgments,
            raised,
        };
    }
    // The file with the checks would not read, as one whose minimum is before the tables: each
    // stands as a comment, and is listed.
    for (n, _, _) in &checks {
        judgments.push(unmoved_judgment(
            *n,
            "nuc.toml with it as a check would not read; set its minimum, then declare it",
        ));
    }
    unmoved.extend(checks.iter().map(|(_, line, _)| *line));
    let lines_at: BTreeSet<&[u8]> = unmoved.iter().copied().collect();
    let unmoved: Vec<&[u8]> = project
        .iter()
        .copied()
        .filter(|line| lines_at.contains(line))
        .collect();
    Moved {
        toml: Some(added(toml, &[], &unmoved, (old, new))),
        judgments,
        raised,
    }
}

/// The judgment of a line not moved, at its line of the project's runner.
fn unmoved_judgment(n: usize, why: &str) -> Finding {
    judgment(
        UNMOVED,
        Some(n),
        format!(
            "a line of the project's own that nuc upgrade does not move into nuc.toml: {why}; it \
             stands there as a comment, to declare as a [[check]] or to drop"
        ),
    )
}

/// The columns a comment line `nuc upgrade` writes into `nuc.toml` holds at most, as the
/// conventions hold a comment of code.
const WIDTH: usize = 100;

/// The text as comment lines of at most [`WIDTH`] columns, each opening with `# ` and ending in a
/// line feed, broken at spaces; a word longer than a line stands on a line of its own.
fn wrapped(text: &str) -> String {
    let mut out = String::new();
    let mut line = String::from("#");
    for word in text.split(' ').filter(|word| !word.is_empty()) {
        if line.len() > 1 && line.chars().count() + 1 + word.chars().count() > WIDTH {
            out.push_str(&line);
            out.push('\n');
            line = String::from("#");
        }
        line.push(' ');
        line.push_str(word);
    }
    out.push_str(&line);
    out.push('\n');
    out
}

/// The oldest `nuc` that reads a `nuc.toml` of a tree held to the list of `new`: the first that
/// carries that list, the first that reads `not_gates` where `not_gates` names a workflow, and
/// the first that reads the tables where `checks` holds one.
fn floor(checks: &[config::Declared], new: Version) -> Version {
    let list = crate::gate::lists::carried_since(new).unwrap_or(config::TABLES_SINCE);
    if checks.is_empty() {
        list
    } else {
        list.max(config::TABLES_SINCE)
    }
}

/// `nuc.toml` with its `minimum` raised to the oldest `nuc` that reads it on a tree of `new`, with
/// the minimum before and after; none where the file cannot be read or its minimum is that or
/// later, since a take-up never lowers it. Only the value between the quotes of the `minimum`
/// line changes.
fn lifted(text: &[u8], new: Version, running: Version) -> Option<(Vec<u8>, Version, Version)> {
    let config = config::read(std::str::from_utf8(text).ok()?, running).ok()?;
    let mut to = floor(&config.checks, new);
    if !config.not_gates.is_empty() {
        to = to.max(config::NOT_GATES_SINCE);
    }
    if config.minimum >= to {
        return None;
    }
    let quoted = format!("\"{}\"", config.minimum_text);
    let mut at = 0;
    for line in text.split_inclusive(|&b| b == b'\n') {
        let key = line.split(|&b| b == b'=').next().unwrap_or_default();
        if key.trim_ascii() == b"minimum"
            && let Some(start) = find(line, quoted.as_bytes())
        {
            let Version(x, y, z) = to;
            let mut out = text[..at + start].to_vec();
            out.extend_from_slice(format!("\"{x}.{y}.{z}\"").as_bytes());
            out.extend_from_slice(&text[at + start + quoted.len()..]);
            return Some((out, config.minimum, to));
        }
        at += line.len();
    }
    None
}

/// Whether the line stands as a comment in `nuc.toml`: UTF-8 without a control character but a tab.
fn commentable(line: &[u8]) -> bool {
    std::str::from_utf8(line).is_ok_and(|text| !text.chars().any(|c| c.is_control() && c != '\t'))
}

/// `nuc.toml` with the checks and then the comments added at its end, the comments under one that
/// names the runner, wrapped at [`WIDTH`]; a check stands under no comment. A file that does not
/// end in a line feed gets one first; where there is no file, the new one names the minimum that
/// reads its tables and the list of the new release, and turns no rule on.
fn added(
    toml: Option<&[u8]>,
    checks: &[(usize, &[u8], Check)],
    unmoved: &[&[u8]],
    (old, new): (Version, Version),
) -> Vec<u8> {
    let mut out = match toml {
        Some(text) => text.to_vec(),
        None => {
            let Version(x, y, z) = floor(&[], new);
            format!("minimum = \"{x}.{y}.{z}\"\nrules = []\n").into_bytes()
        }
    };
    if !out.is_empty() && !out.ends_with(b"\n") {
        out.push(b'\n');
    }
    let (from, to) = (tag(old), tag(new));
    for (_, _, check) in checks {
        out.extend_from_slice(b"\n[[check]]\n");
        out.extend_from_slice(format!("label = \"{}\"\nrun = [\"bash\"", check.label).as_bytes());
        for word in &check.words {
            out.extend_from_slice(format!(", \"{word}\"").as_bytes());
        }
        out.extend_from_slice(b"]\n");
    }
    if !unmoved.is_empty() {
        out.push(b'\n');
        out.extend_from_slice(
            wrapped(&format!(
                "The lines of {RUNNER} that nuc upgrade {from} -> {to} did not move; declare each \
                 as a [[check]] or drop it."
            ))
            .as_bytes(),
        );
        // A line that is no UTF-8, or holds a control character but a tab, would break the file:
        // it is listed alone.
        for line in unmoved.iter().filter(|line| commentable(line)) {
            out.extend_from_slice(b"# ");
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out
}

#[cfg(test)]
mod tests;
