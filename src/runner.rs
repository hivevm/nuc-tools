//! The reading of the runner by `nuc gate` (API-gate-blobs-of-latest-known §1 to §3): the
//! `run` lines of `scripts/check-all.sh`, read as the rule `docs/check-lists` reads them, its range
//! arrays as no argument, or with `--ci` as the range of a pull request
//! (API-gate-runs-without-runner §14), and its host loop at its place, each a closed form; and the
//! host scripts the shell finds under `scripts/host/` put at the loop's place. `nuc gate` plans
//! from the list, and `nuc hook` reads the labels of its lines (API-hook-contract-without-nuc).

use crate::bash;
use crate::catalogue::{HOST_LIBRARY, host_blobs};
use crate::check_lists;

/// The runner whose list `nuc gate` runs.
pub const RUNNER: &str = "scripts/check-all.sh";

/// One `run` line of the runner: its number, its label, its script, its arguments, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub number: usize,
    pub label: String,
    pub script: String,
    pub args: Vec<String>,
    /// Whether an argument stands in the line as a plain word, not in a range array.
    pub plain: bool,
    pub text: String,
}

/// Whether a byte stands in an argument as a word of its own, without a shell reading it.
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"._-/=:,+@%".contains(&b)
}

/// The words of a `run` line that pass a range array: no argument without `--ci`, as the runner
/// leaves the arrays empty (API-gate-blobs-of-latest-known §2), and with it those
/// [`Range::of_word`] gives.
const RANGE_WORDS: [(&str, Word); 3] = [
    (r#""${range_base[@]}""#, Word::Base),
    (r#""${range_review[@]}""#, Word::Review),
    (r#""${range_fixups[@]}""#, Word::Fixups),
];

/// A range array of the runner, by what it passes for a pull request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
    /// `range_base`: the base.
    Base,
    /// `range_review`: the base and the head.
    Review,
    /// `range_fixups`: the target, the base, and the head.
    Fixups,
}

/// The range of a pull request, as CI hands it over with `--ci`: the branch it goes into and the
/// commits of its base and its head (API-gate-runs-without-runner §14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range<'a> {
    pub target: &'a str,
    pub base: &'a str,
    pub head: &'a str,
}

impl Range<'_> {
    /// Whether it is the range of a pull request: one with an empty target, as on a push, is none,
    /// and each check runs without a range (API-gate-runs-without-runner §14).
    pub fn is_pull_request(&self) -> bool {
        !self.target.is_empty()
    }

    /// The arguments `word` passes, as the third line of [`ARRAYS`] fills its array.
    pub fn of_word(&self, word: Word) -> Vec<String> {
        let args = match word {
            Word::Base => vec![self.base],
            Word::Review => vec![self.base, self.head],
            Word::Fixups => vec![self.target, self.base, self.head],
        };
        args.into_iter().map(str::to_owned).collect()
    }
}

/// The template's four lines of the range arrays, one after the other, as its runners hold them
/// (API-gate-blobs-of-latest-known §2).
const ARRAYS: [&str; 4] = [
    "range_base=() range_review=() range_fixups=()",
    r#"if [[ -n "${ci[0]:-}" ]]; then"#,
    r#"  range_base=("${ci[1]}") range_review=("${ci[1]}" "${ci[2]}") range_fixups=("${ci[@]}")"#,
    "fi",
];

/// The template's line that empties `ci` before the range arrays, so that no `ci` of the
/// environment reaches them.
const CI_EMPTIED: &str = "ci=()";

/// The template's host loop, its four lines one after the other, as its runners hold
/// it (API-gate-blobs-of-latest-known §3).
const LOOP: [&str; 4] = [
    "while IFS= read -r script; do",
    r#"  host="${script#scripts/host/}""#,
    r#"  run "${host%%/*}: ${script##*/}" "$script""#,
    r#"done < <(host_scripts "$ROOT")"#,
];

/// The template's line that sources the library of the host loop.
const HOST_SOURCE: &str = r#"source "$(dirname "${BASH_SOURCE[0]}")/lib/host.sh""#;

/// The names a runner with a range word or the host loop closes: only a line of
/// [`TEMPLATE_LINES`] or a `run` line [`read_runner`] reads may name one.
const RANGE_NAMES: [&str; 4] = ["range_base", "range_review", "range_fixups", "ci"];

/// The names a runner with the host loop closes as well: its functions, its library, and the shell
/// options and variables that change what the glob of `host_scripts` finds, or its order.
const HOST_NAMES: [&str; 6] = [
    "host_scripts",
    "host_on_instruction",
    "host.sh",
    "shopt",
    "GLOBIGNORE",
    "GLOBSORT",
];

/// Each line of code of the template's runners that names a closed name,
/// byte for byte, its indentation included, but their `run` lines: the lines a runner may hold
/// that name one (API-gate-blobs-of-latest-known §2, §3).
const TEMPLATE_LINES: &[&str] = &[
    HOST_SOURCE,
    CI_EMPTIED,
    r#"      ci=("$2" "$3" "$4")"#,
    ARRAYS[0],
    ARRAYS[1],
    ARRAYS[2],
    r#"  if [[ -n "$merged" && "$merged" == "$(git -C "$ROOT" rev-parse -q --verify "${ci[2]}^{commit}" 2>/dev/null)" ]]; then"#,
    r#"    base="$(git -C "$ROOT" merge-base "${ci[1]}" HEAD 2>/dev/null)""#,
    r#"    echo "check-all: the base '${ci[1]}' names no commit here, so every self-test runs" >&2"#,
    LOOP[3],
];

/// The variables of the environment through which bash sets the options of `shopt`, or the order
/// of the glob, of a runner it starts: `BASHOPTS` and `GLOBSORT`
/// (API-gate-blobs-of-latest-known §3). No line of the runner names them.
pub const GLOB_ENVIRONMENT: [&str; 2] = ["BASHOPTS", "GLOBSORT"];

/// Whether the host loop is decided with the variables of [`GLOB_ENVIRONMENT`] that `set` names as
/// set in the environment of `nuc gate`: only where none is, since the runner's `host_scripts`
/// would find other scripts, or order them otherwise, than `nuc gate` does.
pub fn glob_environment(set: &[&str]) -> Result<(), String> {
    match set.first() {
        None => Ok(()),
        Some(name) => Err(format!(
            "{RUNNER}: the host loop runs host_scripts in a bash that takes {name} from the \
             environment, which is set, so the runner may find other scripts than nuc gate \
             finds — unset it — not decided"
        )),
    }
}

/// Whether the tree's `scripts/lib/host.sh`, by its blob as the shell hashed it, or why it has
/// none, is the template's library of a release whose runner has the host loop. Otherwise the
/// loop is not decided, since `host_scripts` may find other scripts than `nuc gate` does.
pub fn host_library(blob: Result<&str, &str>) -> Result<(), String> {
    let refused = |why: String| {
        Err(format!(
            "{RUNNER}: the host loop runs host_scripts of {HOST_LIBRARY}, which {why}, so nuc gate \
             cannot find the scripts it runs — not decided"
        ))
    };
    match blob {
        Ok(blob) if host_blobs().any(|(_, template)| template == blob) => Ok(()),
        Ok(_) => refused(
            "is not the template's library of a release whose runner has the loop, by its blob"
                .to_owned(),
        ),
        Err(why) => refused(format!("has no blob to compare: {why}")),
    }
}

/// The arguments after the script of a `run` line, its words separated by spaces or tabs: whether
/// one was a plain word, and whether one was a word of [`RANGE_WORDS`], which passes what `range`
/// gives it, nothing without one; none where another word has a byte that is no plain word byte,
/// which a shell might read otherwise.
fn plain_words(rest: &[u8], range: Option<&Range<'_>>) -> Option<(Vec<String>, bool, bool)> {
    let mut words = Vec::new();
    let (mut plain, mut ranged) = (false, false);
    for word in rest
        .split(|&b| b == b' ' || b == b'\t')
        .filter(|word| !word.is_empty())
    {
        if let Some((_, array)) = RANGE_WORDS.iter().find(|(w, _)| w.as_bytes() == word) {
            ranged = true;
            words.extend(range.map(|range| range.of_word(*array)).unwrap_or_default());
        } else if word.iter().all(|&b| is_word_byte(b)) {
            plain = true;
            words.push(String::from_utf8_lossy(word).into_owned());
        } else {
            return None;
        }
    }
    Some((words, plain, ranged))
}

/// The runner as `nuc gate` reads it: the `run` lines of its list, in their order, and the place
/// of each host loop among them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runner {
    pub lines: Vec<Line>,
    pub hosts: Vec<Hosts>,
}

/// The place of a host loop: the number of `run` lines of the list before it, and the number and
/// text of the loop's `run` line, which each host script's check names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hosts {
    pub at: usize,
    pub number: usize,
    pub text: String,
}

/// The `run` lines of the runner's text, as [`read_runner`] reads them, without the host scripts:
/// the lines whose labels the hooks read (API-hook-contract-without-nuc).
pub fn read_list(text: &[u8]) -> Result<Vec<Line>, String> {
    read_runner(text, None).map(|runner| runner.lines)
}

/// The runner's text read as a closed set of forms (API-gate-blobs-of-latest-known §1 to §3): the
/// `run` lines, in their order, as `docs/check-lists` reads them, each line whose first word is
/// `run`, its label in double quotes, its script under `scripts/`, and plain words or the words of
/// [`RANGE_WORDS`] as its arguments, which `range` fills; and each host loop, by its four lines of
/// [`LOOP`]. A line the bash would run otherwise than so read is refused, as is one the rule does
/// not read, such as a last line without its newline, and a runner without any. A runner with a
/// range word or the loop must hold the template's lines that make the arrays empty and the loop
/// the template's, and no other line of code that names a closed name. Each refusal is not decided
/// (Q-1).
pub fn read_runner(text: &[u8], range: Option<&Range<'_>>) -> Result<Runner, String> {
    let terminated = bash::read_lines(text).len();
    let all = bash::awk_lines(text);
    let loops = blocks(&all, &LOOP);
    if let Some(why) = differing(&all, &LOOP, 2, &loops, "host loop") {
        return Err(why);
    }
    let mut lines = Vec::new();
    let mut hosts = Vec::new();
    let mut ranged = None;
    let mut read = vec![false; all.len()];
    for (i, line) in all.iter().enumerate() {
        let number = i + 1;
        let shown = String::from_utf8_lossy(line);
        if let Some(start) = loops.iter().find(|&&start| (start..start + 4).contains(&i)) {
            if i == start + 2 {
                hosts.push(Hosts {
                    at: lines.len(),
                    number,
                    text: shown.into_owned(),
                });
            }
            continue;
        }
        // A line the bash runs as `run`, or one the rule reads as a `run` line.
        if bash::first_word(line) != b"run" && check_lists::run_line(line).is_none() {
            continue;
        }
        if i >= terminated {
            return Err(format!(
                "{RUNNER}:{number}: '{shown}' has no newline at its end, so the rule \
                 docs/check-lists does not read it — not decided"
            ));
        }
        let parsed = check_lists::run_line(line).and_then(|(label, script, rest)| {
            let blank = rest.first().is_none_or(|&b| b == b' ' || b == b'\t');
            let plain = !label
                .iter()
                .any(|b| b"$`\\".contains(b) || b.is_ascii_control());
            let indented = line
                .iter()
                .take_while(|&&b| bash::is_space(b))
                .all(|&b| b == b' ' || b == b'\t');
            (blank && plain && indented).then_some(())?;
            let (args, plain, has_range) = plain_words(rest, range)?;
            if has_range && ranged.is_none() {
                ranged = Some(number);
            }
            Some(Line {
                number,
                label: String::from_utf8_lossy(label).into_owned(),
                script: String::from_utf8_lossy(script).into_owned(),
                args,
                plain,
                text: shown.clone().into_owned(),
            })
        });
        match parsed {
            Some(line) => {
                read[i] = true;
                lines.push(line);
            }
            None => {
                return Err(format!(
                    "{RUNNER}:{number}: cannot read '{shown}' as 'run \"<label>\" <script> \
                     [<argument>...]' with plain words or a range array alone, as the bash would \
                     run it — not decided"
                ));
            }
        }
    }
    if lines.is_empty() && hosts.is_empty() {
        return Err(format!(
            "{RUNNER}: no 'run <label> <script>' line found — nuc gate has no check to run — not \
             decided"
        ));
    }
    if ranged.is_some() || !loops.is_empty() {
        closed_names(&all, &read, !loops.is_empty())?;
    }
    if let Some(number) = ranged {
        emptied(&all, number)?;
    }
    if let Some(start) = loops.first()
        && !all.iter().any(|line| *line == HOST_SOURCE.as_bytes())
    {
        return Err(format!(
            "{RUNNER}:{}: the host loop stands without the template's line '{HOST_SOURCE}', so \
             nuc gate cannot tell which host_scripts it runs — not decided",
            start + 1
        ));
    }
    Ok(Runner { lines, hosts })
}

/// The places of the block of the template's `lines` among `all`, each by the index of its first
/// line, where every line of the block stands byte for byte, one after the other.
fn blocks(all: &[&[u8]], lines: &[&str]) -> Vec<usize> {
    (0..(all.len() + 1).saturating_sub(lines.len()))
        .filter(|&start| {
            lines
                .iter()
                .zip(&all[start..])
                .all(|(template, line)| template.as_bytes() == *line)
        })
        .collect()
}

/// Why the block of the template's `lines` is not the template's, a line of `what`: a line equal
/// to its line at the offset `anchor` stands outside every whole block of `starts`. The block it
/// places starts `anchor` lines above it, and the first line there that differs is named. Where
/// the runner ends inside the block, the anchor is named with the first template line missing;
/// where it starts after the block's start, with the block's first line. None where no such line
/// stands.
fn differing(
    all: &[&[u8]],
    lines: &[&str],
    anchor: usize,
    starts: &[usize],
    what: &str,
) -> Option<String> {
    let i = (0..all.len()).find(|&i| {
        all[i] == lines[anchor].as_bytes()
            && !i
                .checked_sub(anchor)
                .is_some_and(|start| starts.contains(&start))
    })?;
    let differs = |start: usize| {
        let k = (0..lines.len()).find(|&k| all.get(start + k) != Some(&lines[k].as_bytes()))?;
        Some(match all.get(start + k) {
            Some(_) => (start + k, "is not", lines[k]),
            None => (i, "stands without", lines[k]),
        })
    };
    let (at, said, template) =
        i.checked_sub(anchor)
            .and_then(differs)
            .unwrap_or((i, "stands without", lines[0]));
    Some(format!(
        "{RUNNER}:{}: '{}' {said} the template's line '{template}' of the {what}, which nuc gate \
         reads by its lines alone — not decided",
        at + 1,
        String::from_utf8_lossy(all[at])
    ))
}

/// Whether a line is a comment, whose first byte past its blanks is `#`, which no rule reads.
fn is_comment(line: &[u8]) -> bool {
    line.iter().find(|&&b| b != b' ' && b != b'\t') == Some(&b'#')
}

/// Whether `line` names `name`: it stands there with no letter, digit, `_`, or `-` on either side.
fn names(line: &[u8], name: &str) -> bool {
    let name = name.as_bytes();
    let part =
        |b: Option<&u8>| b.is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    (0..line.len().saturating_sub(name.len() - 1)).any(|at| {
        line[at..].starts_with(name)
            && !part(at.checked_sub(1).and_then(|before| line.get(before)))
            && !part(line.get(at + name.len()))
    })
}

/// No line of code of the runner names a closed name but a line of [`TEMPLATE_LINES`] or a `run`
/// line `read` marks as read: the names of the range arrays, and with `hosts` those of the host
/// loop as well. The first other line that names one is not decided, whatever it does with it
/// (API-gate-blobs-of-latest-known §2, §3).
fn closed_names(all: &[&[u8]], read: &[bool], hosts: bool) -> Result<(), String> {
    let closed: Vec<&str> = RANGE_NAMES
        .iter()
        .chain(HOST_NAMES.iter().filter(|_| hosts))
        .copied()
        .collect();
    for (i, line) in all.iter().enumerate() {
        if read[i] || is_comment(line) || TEMPLATE_LINES.iter().any(|t| t.as_bytes() == *line) {
            continue;
        }
        if let Some(name) = closed.iter().find(|name| names(line, name)) {
            return Err(format!(
                "{RUNNER}:{}: '{}' names '{name}', which only the template's lines and the run \
                 lines nuc gate reads may name in a runner with the range arrays or the host loop \
                 — not decided",
                i + 1,
                String::from_utf8_lossy(line)
            ));
        }
    }
    Ok(())
}

/// The runner, whose line `number` passes a range array, holds the template's lines of the arrays
/// and its `ci=()` before them, so that the arrays are empty without `--ci`, and hold with it
/// what [`Range::of_word`] gives.
fn emptied(all: &[&[u8]], number: usize) -> Result<(), String> {
    let starts = blocks(all, &ARRAYS);
    let Some(&start) = starts.first() else {
        if let Some(why) = [0, 2]
            .iter()
            .find_map(|&anchor| differing(all, &ARRAYS, anchor, &starts, "range arrays"))
        {
            return Err(why);
        }
        return Err(format!(
            "{RUNNER}:{number}: the line passes a range array, but the runner lacks the template's \
             lines of the arrays, '{}' and the three after it — not decided",
            ARRAYS[0]
        ));
    };
    if !all[..start]
        .iter()
        .any(|line| *line == CI_EMPTIED.as_bytes())
    {
        return Err(format!(
            "{RUNNER}:{}: the range arrays stand without the template's line '{CI_EMPTIED}' \
             before them, so a ci of the environment would reach them — not decided",
            start + 1
        ));
    }
    Ok(())
}

/// The list of the runner with the scripts `found` under `scripts/host/` at the place of each host
/// loop, as the loop runs them: each labelled `<host>: <name>.sh`, without arguments
/// (API-gate-blobs-of-latest-known §3). Each takes the number and text of the loop's `run`
/// line.
pub fn with_hosts(runner: Runner, found: &[String]) -> Vec<Line> {
    let mut list = Vec::new();
    let mut lines = runner.lines.into_iter();
    let mut taken = 0;
    for hosts in runner.hosts {
        list.extend(lines.by_ref().take(hosts.at - taken));
        taken = hosts.at;
        for script in found {
            let (dir, name) = crate::host::host_and_name(script);
            list.push(Line {
                number: hosts.number,
                label: format!("{dir}: {name}"),
                script: script.clone(),
                args: Vec::new(),
                plain: false,
                text: hosts.text.clone(),
            });
        }
    }
    list.extend(lines);
    list
}

#[cfg(test)]
mod tests;
