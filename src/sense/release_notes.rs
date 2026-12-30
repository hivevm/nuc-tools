//! `nuc sense release-notes [--since <tag>]`: for each merge on the first-parent line since the
//! last release tag, the oldest first, the field `A derived project acts on` and where it came
//! from, the hand-off commit of the merge's branch or the merge message, as the template's
//! `scripts/sensor-release-notes.sh` reports it, reading git alone
//! (API-sensors-ported-settings-read-inside). The core asks git through [`History`], since the
//! hand-off commit of each merge is found commit by commit ([`change::merged_handoff`]).

use super::change::{self, Merges};
use super::{Refusal, Sensor};
use crate::bash;

/// The sensor, which reports from the earliest release `nuc` decides on.
pub const SENSOR: Sensor = Sensor {
    name: "release-notes",
    explain: "It reads the merges on the first-parent line since the last release tag, or \
                  since `--since <tag>`, and the hand-off commit of each merge's branch. It \
                  reports for each merge, the oldest first, the field `A derived project acts on` \
                  and where it came from, the hand-off or the merge message.",
    decides: &["NUC-handoff-has-five-sections"],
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
    /// The first line of `git tag --merged HEAD --list 'v*' --sort=-v:refname`, empty where it
    /// writes none, as where `HEAD` names no commit.
    fn newest_tag(&mut self) -> Result<Vec<u8>, Refusal>;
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
/// tag `v*` of the highest version `HEAD` holds.
pub fn report(repo: &mut dyn History, since: Option<&str>) -> Result<Vec<u8>, Refusal> {
    let since = match since {
        Some(tag) => {
            if !repo.is_tag(tag)? {
                return Err(Refusal {
                    sensor: SENSOR.name,
                    reason: "tag",
                    message: format!("'{tag}' is no tag of the repository"),
                });
            }
            tag.to_owned()
        }
        None => {
            let tag = repo.newest_tag()?;
            if tag.is_empty() {
                return Ok(format!(
                    "{LABEL}: no tag v* is reachable from HEAD — nothing to report; --since <tag> \
                     names one.\n"
                )
                .into_bytes());
            }
            String::from_utf8(tag).map_err(|tag| Refusal {
                sensor: SENSOR.name,
                reason: "name",
                message: format!(
                    "'{}': a tag git names that is no UTF-8, which nuc cannot hand back to git",
                    String::from_utf8_lossy(tag.as_bytes())
                ),
            })?
        }
    };
    let merges = repo.merges_since(&since)?;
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
