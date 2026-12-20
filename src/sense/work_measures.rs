//! `nuc sense work-measures`: for each of the ten newest merges on the first-parent line of main,
//! the branch, the whole hours from its first commit to its merge, and the rounds of review of the
//! Measures line of its hand-off commit, and from v0.13.3 on its tokens, as the template's
//! `scripts/sensor-work-measures.sh` of the tree's release reports them. Before v0.13.1 the bash
//! reads the rounds through the host's CLI, and `nuc` does not decide the tree
//! (API-sensors-ported-while-git-only). The core asks git through [`History`], since the hand-off
//! commit of each merge is found commit by commit ([`change::merged_handoff`]).

use super::change::{self, Merges};
use super::{Refusal, Sensor};
use crate::bash;
use crate::config::Version;

/// The release from which the bash reads git alone, and `nuc` reports.
const GIT_ONLY: Version = Version(0, 13, 1);

/// The release from which the bash reads the Measures line by its fields, and the repeats beside
/// the rounds.
pub const REPEATS: Version = Version(0, 13, 2);

/// The release from which the bash reads the tokens of the Measures line, and its headline counts
/// the merges read whose tokens are unknown.
pub const TOKENS: Version = Version(0, 13, 3);

/// The sensor, which reports from v0.13.1 on.
pub const SENSOR: Sensor = Sensor {
    name: "work-measures",
    since: GIT_ONLY,
    changes: &[GIT_ONLY, REPEATS, TOKENS],
    reasons: &["git", super::ENVIRONMENT, super::RELEASE],
};

/// The label that opens the report.
pub const LABEL: &str = "Work measures sensor";

/// The merges read, the newest first.
pub const LAST: usize = 10;

/// The candidates for main, in the order the bash tries them: the second is taken unverified.
pub const MAINS: [&str; 2] = ["origin/main", "main"];

/// What the sensor asks git beyond the branch of a merge, which only the shell answers
/// (API-sensors-ported-while-git-only).
pub trait History: Merges {
    /// Whether `git rev-parse -q --verify <rev>^{commit}` exits 0.
    fn is_commit(&mut self, rev: &str) -> Result<bool, Refusal>;
    /// The lines of `git log --first-parent --merges --format='%H %s' <main> --`, none where git
    /// fails before it writes any, as where main names nothing.
    fn merges(&mut self, main: &str) -> Result<Vec<Vec<u8>>, Refusal>;
    /// The first line of `git log --reverse --format=%at <range>`, empty where it writes none.
    fn first_authored(&mut self, range: &str) -> Result<Vec<u8>, Refusal>;
}

/// The report of the sensor of the release on the repository `repo` answers for.
pub fn report(repo: &mut dyn History, release: Version) -> Result<Vec<u8>, Refusal> {
    let main = if repo.is_commit(MAINS[0])? {
        MAINS[0]
    } else {
        MAINS[1]
    };
    let merges = repo.merges(main)?;
    if merges.is_empty() {
        return Ok(format!("{LABEL}: no merge on main — nothing to report.\n").into_bytes());
    }
    let read = merges.len().min(LAST);
    let mut out = Vec::new();
    let mut untokened = 0;
    for line in &merges[..read] {
        let (merge, subject) = change::merge_entry(SENSOR.name, line)?;
        let merged_at = repo.log(&merge, "%ct")?;
        let merged_at = timestamp(bash::substituted(&merged_at))?;
        let first_at = repo.first_authored(&format!("{merge}^1..{merge}^2"))?;
        // `${first_at:-$merged_at}`: a branch without a commit of its own took no time.
        let first_at = if first_at.is_empty() {
            merged_at
        } else {
            timestamp(&first_at)?
        };
        let hours = merged_at.wrapping_sub(first_at) / 3600;
        let body = match change::merged_handoff(repo, &merge)? {
            Some(commit) => repo.log(&commit, "%B")?,
            None => Vec::new(),
        };
        out.extend_from_slice(b"  - ");
        out.extend_from_slice(&change::merge_name(&subject));
        out.extend_from_slice(
            format!(": {hours} h from its first commit to its merge, ").as_bytes(),
        );
        let measures = measures_line(&body);
        out.extend_from_slice(&reviews(measures.as_deref(), release));
        if release >= TOKENS {
            let tokens = tokens(measures.as_deref().unwrap_or_default());
            untokened += usize::from(tokens.is_none());
            out.extend_from_slice(b", ");
            out.extend_from_slice(tokens.as_deref().unwrap_or(b"tokens unknown"));
        }
        out.push(b'\n');
    }
    let missing = match untokened {
        0 => String::new(),
        1 => "; 1 of them carries no tokens".to_owned(),
        n => format!("; {n} of them carry no tokens"),
    };
    let mut report = format!(
        "{LABEL}: {} merge{} on main, the newest {read} read{missing}.\n",
        merges.len(),
        if merges.len() == 1 { "" } else { "s" }
    )
    .into_bytes();
    report.extend(out);
    Ok(report)
}

/// A time git writes with `%at` or `%ct`, as bash's arithmetic reads it. Git writes digits alone;
/// anything else is not decided.
fn timestamp(text: &[u8]) -> Result<i64, Refusal> {
    let refused = || Refusal {
        sensor: SENSOR.name,
        reason: "git",
        message: format!(
            "git log wrote the time '{}', which nuc does not read as the bash does",
            String::from_utf8_lossy(text)
        ),
    };
    if text.is_empty() || !text.iter().all(u8::is_ascii_digit) {
        return Err(refused());
    }
    bash::bash_number(text).ok_or_else(refused)
}

/// The first line of the hand-off commit's message that starts with `- Measures:`, as
/// `grep -m1 '^- Measures:' <<< "$body"` finds it in the message as `$(git log -1 --format=%B)`
/// gives it, each NUL byte dropped.
pub fn measures_line(message: &[u8]) -> Option<Vec<u8>> {
    let body: Vec<u8> = message.iter().copied().filter(|&b| b != 0).collect();
    bash::substituted(&body)
        .split(|&b| b == b'\n')
        .find(|line| line.starts_with(b"- Measures:"))
        .map(<[u8]>::to_vec)
}

/// What the report says of the rounds of review of the Measures line, none where the branch has no
/// hand-off commit or the commit no such line, as the bash of the release words it.
pub fn reviews(line: Option<&[u8]>, release: Version) -> Vec<u8> {
    let line = line.unwrap_or_default();
    let (rounds, repeats) = if release >= REPEATS {
        by_fields(line)
    } else {
        (one_figure(line), Repeats::None)
    };
    // `[[ -n "$rounds" ]] && ((rounds > 0))`: a figure bash's arithmetic does not read, as `08`,
    // makes the test false.
    let Some((rounds, count)) =
        rounds.and_then(|r| bash::bash_number(&r).filter(|&n| n > 0).map(|n| (r, n)))
    else {
        return b"rounds of review unknown".to_vec();
    };
    let mut out = rounds;
    out.extend_from_slice(if count == 1 { b" round" } else { b" rounds" });
    out.extend_from_slice(b" of review");
    match repeats {
        Repeats::None => {}
        Repeats::One(figure)
            if bash::bash_number(&figure).is_some_and(|repeats| repeats < count) =>
        {
            out.extend_from_slice(b", ");
            out.extend_from_slice(&figure);
            out.extend_from_slice(b" of them repeats");
        }
        Repeats::One(_) | Repeats::Unknown => out.extend_from_slice(b", repeats unknown"),
    }
    out
}

/// The repeats field of a Measures line, as the bash of v0.13.2 reads it.
#[derive(Debug, PartialEq, Eq)]
enum Repeats {
    /// No field starts with `repeats`.
    None,
    /// One field, `repeats <n>` and nothing else: its figure.
    One(Vec<u8>),
    /// One field that holds more, or several.
    Unknown,
}

/// The rounds before v0.13.2: the figure of `review rounds <n>` with the line's end or a `|`
/// after it, spaces between, as
/// `grep -oE 'review rounds [0-9]+[[:space:]]*(\||$)' | grep -oE '[0-9]+'` gives it. Where the line
/// holds several, the figures stand one a line, which bash's arithmetic does not read: none.
fn one_figure(line: &[u8]) -> Option<Vec<u8>> {
    const HEAD: &[u8] = b"review rounds ";
    let mut figures = Vec::new();
    let mut at = 0;
    while at < line.len() {
        let Some(found) = bash::find(&line[at..], HEAD) else {
            break;
        };
        let start = at + found + HEAD.len();
        let digits = line[start..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        let mut end = start + digits;
        end += line[end..]
            .iter()
            .take_while(|&&b| bash::is_space(b))
            .count();
        if digits > 0 && (end == line.len() || line[end] == b'|') {
            figures.push(line[start..start + digits].to_vec());
            at = (end + 1).min(line.len());
        } else {
            at += found + 1;
        }
    }
    match figures.len() {
        1 => figures.pop(),
        _ => None,
    }
}

/// The rounds and the repeats from v0.13.2: the fields of the line after `- Measures:`, between
/// `|`, each trimmed of spaces and tabs as `read -r` trims them. A field `review rounds <n>` gives
/// the rounds, the last one standing; each field that starts with `repeats` counts, and its figure
/// counts where the field is `repeats <n>`.
fn by_fields(line: &[u8]) -> (Option<Vec<u8>>, Repeats) {
    let rest = line.strip_prefix(b"- Measures:").unwrap_or_default();
    let mut rounds = None;
    let mut figure = None;
    let mut fields = 0;
    for field in rest.split(|&b| b == b'|') {
        let field = read_trimmed(field);
        if let Some(n) = field
            .strip_prefix(b"review rounds ")
            .filter(|n| !n.is_empty() && n.iter().all(u8::is_ascii_digit))
        {
            rounds = Some(n.to_vec());
        } else if field.starts_with(b"repeats") {
            fields += 1;
            if let Some(n) = field
                .strip_prefix(b"repeats ")
                .filter(|n| !n.is_empty() && n.iter().all(u8::is_ascii_digit))
            {
                figure = Some(n.to_vec());
            }
        }
    }
    let repeats = match (fields, figure) {
        (0, _) => Repeats::None,
        (1, Some(figure)) => Repeats::One(figure),
        _ => Repeats::Unknown,
    };
    (rounds, repeats)
}

/// The tokens field of the line, from v0.13.3: the one field that starts with `tokens`, where it is
/// `tokens <fresh> + <cache reads> cached` and nothing else; none where no field, several, or any
/// other one does.
fn tokens(line: &[u8]) -> Option<Vec<u8>> {
    let rest = line.strip_prefix(b"- Measures:").unwrap_or_default();
    let mut fields = rest
        .split(|&b| b == b'|')
        .map(read_trimmed)
        .filter(|field| field.starts_with(b"tokens"));
    let field = fields.next()?;
    let figures = field.strip_prefix(b"tokens ")?.strip_suffix(b" cached")?;
    let plus = crate::bash::find(figures, b" + ")?;
    let digits = |text: &[u8]| !text.is_empty() && text.iter().all(u8::is_ascii_digit);
    (fields.next().is_none() && digits(&figures[..plus]) && digits(&figures[plus + 3..]))
        .then(|| field.to_vec())
}

/// The field as `read -r field <<< "$field"` gives it: without the spaces, tabs, and newlines of
/// the default IFS at either end.
fn read_trimmed(field: &[u8]) -> &[u8] {
    let ifs = |b: &u8| matches!(b, b' ' | b'\t' | b'\n');
    let start = field.iter().position(|b| !ifs(b)).unwrap_or(field.len());
    let end = field.iter().rposition(|b| !ifs(b)).map_or(start, |i| i + 1);
    &field[start..end]
}

#[cfg(test)]
mod tests;
