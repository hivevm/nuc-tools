//! `nuc sense release-notes [--since <tag>]`: for each merge on the first-parent line since the
//! last release tag, the oldest first, the field `A derived project acts on` and where it came
//! from, the hand-off commit of the merge's branch or the merge message, as the template's
//! `scripts/sensor-release-notes.sh` reports it, reading git alone
//! (API-sensors-ported-settings-read-inside); then the release sum of `docs/budget.txt` where
//! `HEAD` holds one, and the last release found beside `main` too
//! (API-release-notes-sum-the-budget). The core asks git through [`History`], since the hand-off
//! commit of each merge is found commit by commit ([`change::merged_handoff`]).

use std::collections::{BTreeMap, BTreeSet};

use super::change::{self, Merges};
use super::{Refusal, Sensor};
use crate::{bash, budget};

/// The sensor, which reports from the earliest release `nuc` decides on.
pub const SENSOR: Sensor = Sensor {
    name: "release-notes",
    explain: "It reads the merges on the first-parent line since the last release tag, or \
                  since `--since <tag>`, and the hand-off commit of each merge's branch. The last \
                  release is the tag `v*` of the highest version whose commit `HEAD` holds, or \
                  whose commit's one parent it holds. It reports for each merge, the oldest \
                  first, the field `A derived project acts on` and where it came from, the \
                  hand-off or the merge message. Where `HEAD` holds `docs/budget.txt`, it then \
                  prints the release sum: each line that rose or entered since the tag, with its \
                  rise, and each malformed line.",
    decides: &[
        "NUC-handoff-has-five-sections",
        "API-release-notes-sum-the-budget",
    ],
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &[
        "git",
        "name",
        "tag",
        super::ENVIRONMENT,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// The label that opens the report.
pub const LABEL: &str = "Release notes sensor";

/// The field of the hand-off.
pub const FIELD: &[u8] = b"- A derived project acts on:";

/// What the sensor asks git beyond the branch of a merge, which only the shell answers
/// (API-sensors-ported-settings-read-inside).
pub trait History: Merges {
    /// Whether `git rev-parse -q --verify refs/tags/<name>` exits 0.
    fn is_tag(&mut self, name: &str) -> Result<bool, Refusal>;
    /// The lines of `git tag --list 'v*' --sort=-v:refname`, none where git fails before it writes
    /// any.
    fn tags(&mut self) -> Result<Vec<Vec<u8>>, Refusal>;
    /// The lines of `git tag --merged HEAD --list 'v*'`, the tags whose commit `HEAD` holds, none
    /// where git fails before it writes any, as where `HEAD` names no commit.
    fn merged_tags(&mut self) -> Result<Vec<Vec<u8>>, Refusal>;
    /// The commit `git rev-parse -q --verify 'refs/tags/<name>^{commit}'` names, none where the tag
    /// peels to no commit.
    fn peeled(&mut self, name: &str) -> Result<Option<String>, Refusal>;
    /// Whether `git rev-parse -q --verify 'HEAD^{commit}'` names a commit, not where `HEAD` is
    /// unborn.
    fn head_is_commit(&mut self) -> Result<bool, Refusal>;
    /// The parents of the commit, as `git rev-list --parents -n 1 <commit>` names them after it.
    fn parents(&mut self, commit: &str) -> Result<Vec<String>, Refusal>;
    /// Whether `git merge-base --is-ancestor <commit> HEAD` exits 0, not where it exits 1.
    fn holds(&mut self, commit: &str) -> Result<bool, Refusal>;
    /// The bytes of [`budget::LIST`] at the revision, where it is a regular file there, of mode
    /// 100644 or 100755; none where it is not, a symbolic link among them.
    fn list_at(&mut self, rev: &str) -> Result<Option<Vec<u8>>, Refusal>;
    /// The lines of `git log --reverse --first-parent --merges --format='%H %s' <since>..HEAD --`,
    /// none where git fails before it writes any.
    fn merges_since(&mut self, since: &str) -> Result<Vec<Vec<u8>>, Refusal>;
}

/// The tag `--since` names, `None` where none is given or the one given is empty, as the bash
/// reads them; or nothing where the arguments are not the sensor's: none, or `--since <tag>`.
pub fn parse<'a>(args: &[&'a str]) -> Option<Option<&'a str>> {
    match args {
        [] => Some(None),
        ["--since", tag] => Some(Some(*tag).filter(|tag| !tag.is_empty())),
        _ => None,
    }
}

/// The report of the sensor on the repository `repo` answers for, since the tag given, else the
/// last release of [`last_release`]; then the lines on the budget of [`sum`] where `HEAD` holds a
/// list (API-release-notes-sum-the-budget).
pub fn report(repo: &mut dyn History, since: Option<&str>) -> Result<Vec<u8>, Refusal> {
    let (since, commit) = match since {
        Some(tag) => {
            if !repo.is_tag(tag)? {
                return Err(Refusal {
                    sensor: SENSOR.name,
                    reason: "tag",
                    message: format!("'{tag}' is no tag of the repository"),
                });
            }
            (tag.to_owned(), repo.peeled(tag)?)
        }
        None => match last_release(repo)? {
            Some((tag, commit)) => (tag, Some(commit)),
            None => {
                return Ok(format!(
                    "{LABEL}: no tag v* is reachable from HEAD — nothing to report; --since <tag> \
                     names one.\n"
                )
                .into_bytes());
            }
        },
    };
    let mut out = merges(repo, &since)?;
    if let Some(commit) = commit
        && let Some(new) = repo.list_at("HEAD")?
    {
        let old = repo.list_at(&commit)?;
        out.extend(sum(&since, old.as_deref(), &new));
    }
    Ok(out)
}

/// The last release, its tag and the commit it peels to: the first tag `v*` by `-v:refname` whose
/// commit `HEAD` holds, or whose commit has one parent and `HEAD` holds that parent; none where no
/// tag counts, as on an unborn `HEAD` (API-release-notes-sum-the-budget §1). A tag whose name is
/// no UTF-8, which nuc cannot hand back to git, is refused where `HEAD` holds its commit, as 0.16.9
/// refused it, and skipped otherwise.
fn last_release(repo: &mut dyn History) -> Result<Option<(String, String)>, Refusal> {
    if !repo.head_is_commit()? {
        return Ok(None);
    }
    let merged: BTreeSet<Vec<u8>> = repo.merged_tags()?.into_iter().collect();
    for tag in repo.tags()? {
        let held = merged.contains(&tag);
        let tag = match String::from_utf8(tag) {
            Ok(tag) => tag,
            Err(_) if !held => continue,
            Err(tag) => {
                return Err(Refusal {
                    sensor: SENSOR.name,
                    reason: "name",
                    message: format!(
                        "'{}': a tag git names that is no UTF-8, which nuc cannot hand back to git",
                        String::from_utf8_lossy(tag.as_bytes())
                    ),
                });
            }
        };
        let Some(commit) = repo.peeled(&tag)? else {
            continue;
        };
        if held {
            return Ok(Some((tag, commit)));
        }
        if let [parent] = repo.parents(&commit)?.as_slice()
            && repo.holds(parent)?
        {
            return Ok(Some((tag, commit)));
        }
    }
    Ok(None)
}

/// The report of the merges since the tag, or its line of no merge.
fn merges(repo: &mut dyn History, since: &str) -> Result<Vec<u8>, Refusal> {
    let merges = repo.merges_since(since)?;
    if merges.is_empty() {
        return Ok(format!("{LABEL}: no merge since {since} — nothing to report.\n").into_bytes());
    }
    let mut lines = Vec::new();
    for line in &merges {
        let (merge, subject) = change::merge_entry(SENSOR.name, line)?;
        let found = match change::merged_handoff(repo, &merge)? {
            Some(commit) => Found::HandOff(field(&repo.log(&commit, "%B")?)),
            None => Found::Message(field(&repo.log(&merge, "%B")?)),
        };
        lines.extend(entry(&change::merge_name(&subject), found));
    }
    let count = merges.len();
    let mut out = format!(
        "{LABEL}: what a derived project acts on, from the {count} merge{} listed since {since}:\n",
        if count == 1 { "" } else { "s" }
    )
    .into_bytes();
    for line in lines {
        out.extend_from_slice(&line);
        out.push(b'\n');
    }
    Ok(out)
}

/// A line of a list as the release sum reads it (API-release-notes-sum-the-budget §4).
enum Reading<'a> {
    /// An entry: its item and its count.
    Entry { item: &'a [u8], count: u64 },
    /// A line `budget/list` calls malformed, or one that holds a NUL byte or a count beyond a
    /// `u64`: its number from 1 and its bytes.
    Malformed { number: usize, line: Vec<u8> },
}

/// The lines of the list by [`budget::lines`], read as [`Reading`]s.
fn read(list: &[u8]) -> Vec<Reading<'_>> {
    budget::lines(list)
        .into_iter()
        .map(|line| match line {
            budget::Line::Entry { number, want, item } => {
                let count = std::str::from_utf8(want)
                    .ok()
                    .and_then(|want| want.parse::<u64>().ok());
                match count {
                    Some(count) if !item.contains(&0) => Reading::Entry { item, count },
                    _ => Reading::Malformed {
                        number,
                        line: [want, b" ", item].concat(),
                    },
                }
            }
            budget::Line::Malformed { number, line } => Reading::Malformed {
                number,
                line: line.to_vec(),
            },
        })
        .collect()
}

/// The lines on the budget, from the list at the last release, none where it holds none, and the
/// list at `HEAD`: the release sum and each rise, or the line of no rise; then each malformed line
/// at `HEAD` (API-release-notes-sum-the-budget §4 to §6).
pub fn sum(since: &str, old: Option<&[u8]>, new: &[u8]) -> Vec<u8> {
    let mut counts = BTreeMap::new();
    for line in old.map(read).unwrap_or_default() {
        if let Reading::Entry { item, count } = line {
            counts.entry(item).or_insert(count);
        }
    }
    let mut named = BTreeSet::new();
    let mut rises = Vec::new();
    let mut malformed = Vec::new();
    for line in read(new) {
        match line {
            Reading::Entry { item, count } => {
                if !named.insert(item) {
                    continue;
                }
                match counts.get(item) {
                    None => rises.push((item, None, count)),
                    Some(&was) if was < count => rises.push((item, Some(was), count)),
                    Some(_) => {}
                }
            }
            Reading::Malformed { number, mut line } => {
                line.retain(|&b| b != 0);
                malformed.push((number, line));
            }
        }
    }
    let list = budget::LIST;
    let mut out = if rises.is_empty() {
        format!("{LABEL}: no line of {list} rose or entered since {since}.\n").into_bytes()
    } else {
        let total: u128 = rises
            .iter()
            .map(|&(_, was, count)| u128::from(count - was.unwrap_or(0)))
            .sum();
        let k = rises.len();
        let mut out = format!(
            "{LABEL}: the release sum of {list} since {since} is +{total} {}, in {k} line{}:\n",
            if total == 1 { "word" } else { "words" },
            if k == 1 { "" } else { "s" }
        )
        .into_bytes();
        for (item, was, count) in rises {
            out.extend_from_slice(b"  - ");
            out.extend_from_slice(item);
            out.extend_from_slice(
                match was {
                    Some(was) => format!(": +{}, from {was} to {count}\n", count - was),
                    None => format!(": +{count}, entered\n"),
                }
                .as_bytes(),
            );
        }
        out
    };
    for (number, line) in malformed {
        out.extend_from_slice(
            format!("  - line {number} of {list} is malformed and not counted: ").as_bytes(),
        );
        out.extend_from_slice(&line);
        out.push(b'\n');
    }
    out
}

/// Where the field of a merge was read, and the field there, none where it has none.
#[derive(Debug)]
pub enum Found {
    /// The hand-off commit of the merge's branch.
    HandOff(Option<Vec<u8>>),
    /// The merge message, since the branch has no hand-off commit.
    Message(Option<Vec<u8>>),
}

/// The lines of the report for the merge of that name: one that says where the field came from,
/// and the field on it where it is empty or says none in one line, else one line each, indented.
pub fn entry(name: &[u8], found: Found) -> Vec<Vec<u8>> {
    let mut head = b"  - ".to_vec();
    head.extend_from_slice(name);
    let (value, source) = match found {
        Found::HandOff(Some(value)) => (value, "from its hand-off commit"),
        Found::Message(Some(value)) => (
            value,
            "from its merge message, since its branch has no hand-off commit",
        ),
        Found::HandOff(None) => {
            head.extend_from_slice(
                b": its hand-off commit has no field 'A derived project acts on'.",
            );
            return vec![head];
        }
        Found::Message(None) => {
            head.extend_from_slice(
                b": its branch has no hand-off commit, and its merge message has no field \
                  'A derived project acts on'.",
            );
            return vec![head];
        }
    };
    head.extend_from_slice(b", ");
    head.extend_from_slice(source.as_bytes());
    if value.is_empty() {
        head.extend_from_slice(b": empty");
        return vec![head];
    }
    if says_none(&value) {
        head.extend_from_slice(b": ");
        head.extend_from_slice(&value);
        return vec![head];
    }
    head.push(b':');
    let mut lines = vec![head];
    // `while IFS= read -r l ... <<< "$value"`: every line, the last one included.
    for line in value.split(|&b| b == b'\n') {
        let mut indented = b"      ".to_vec();
        indented.extend_from_slice(line);
        lines.push(indented);
    }
    lines
}

/// The field `A derived project acts on` of a message as git writes it with `%B`, as
/// `$(... | tr -d '\r' | awk ...)` gives it: the text after its colon and each line after it that
/// starts with a space or a tab and holds more than spaces and tabs, the indent removed, one a
/// line, carriage returns and NUL bytes dropped and the newlines at its end; none where no line
/// starts with the field.
pub fn field(message: &[u8]) -> Option<Vec<u8>> {
    let text: Vec<u8> = message.iter().copied().filter(|&b| b != b'\r').collect();
    let indent = |b: &u8| matches!(b, b' ' | b'\t');
    let mut found = false;
    let mut out = Vec::new();
    for line in bash::awk_lines(&text) {
        if found {
            if line.first().is_none_or(|b| !indent(b)) || line.iter().all(indent) {
                break;
            }
            let start = line.iter().position(|b| !indent(b)).unwrap_or(line.len());
            out.extend_from_slice(&line[start..]);
            out.push(b'\n');
        } else if let Some(rest) = line.strip_prefix(FIELD) {
            found = true;
            let start = rest.iter().position(|b| !indent(b)).unwrap_or(rest.len());
            if start < rest.len() {
                out.extend_from_slice(&rest[start..]);
                out.push(b'\n');
            }
        }
    }
    found.then(|| {
        out.retain(|&b| b != 0);
        bash::substituted(&out).to_vec()
    })
}

/// Whether the field says there is nothing to act on, as `grep -qiE '^(none|nothing|-)\.?$'` finds
/// under the C locale in a field of one line, the one the bash asks it of: a field of several
/// lines is never one of these words.
fn says_none(value: &[u8]) -> bool {
    let value = value.strip_suffix(b".").unwrap_or(value);
    [&b"none"[..], b"nothing", b"-"]
        .iter()
        .any(|word| value.eq_ignore_ascii_case(word))
}

#[cfg(test)]
mod tests;
