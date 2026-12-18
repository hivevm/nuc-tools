//! `nuc sense plain-rules`: the rules a change adds to, read as the template's
//! `scripts/sensor-plain-rules.sh` and `scripts/lib/rules.sh` of the tree's release read them:
//! each sentence over 25 words that holds an added line, each soft modal verb, and each word the
//! glossary lists under _Avoid:_ on an added line; with `--require`, a soft modal verb or an
//! avoided word in a project ADR fails, and from [`PROPOSED`] on a long sentence in a project ADR
//! proposed at the change, at its base, or at a commit of it. The shell resolves the change, lists
//! the files it touches, and reads each with its added lines, the glossary, and the ADR index as
//! the change has them; the sensor reads them as the bash's awk does, byte by byte under
//! `LC_ALL=C`, as mawk reads them. It asks the shell for the history of a project ADR through
//! [`History`], since the bash reads it commit by commit until one has the ADR proposed.

use std::collections::{BTreeMap, BTreeSet};

use super::{Refusal, Sensor};
use crate::adr;
use crate::bash::{self, awk_lines, find, is_space};
use crate::config::Version;

/// The sensor, which reports alike on every release from v0.11.0 on but at `TOKENS` and
/// `PROPOSED`.
pub const SENSOR: Sensor = Sensor {
    name: "plain-rules",
    since: super::EARLIEST,
    changes: &[TOKENS, PROPOSED],
    reasons: &[
        "file",
        "filter",
        "git",
        "name",
        "ref",
        super::DRIVER,
        super::ENVIRONMENT,
        super::HUNK,
        super::RELEASE,
    ],
};

/// The label that opens each line of the report.
pub const LABEL: &str = "Plain rules sensor";

/// The release from which an ADR identifier of a category the index defines reads as one token.
pub const TOKENS: Version = Version(0, 11, 1);

/// The release from which `--require` fails on a long sentence in a project ADR that is proposed
/// at the change, at its base, or at a commit of it, since it can still be revised.
pub const PROPOSED: Version = Version(0, 13, 0);

/// The longest sentence the rules may hold, `MAX_WORDS`.
const MAX_WORDS: usize = 25;

/// The soft modal verbs, in the order the bash looks for them.
const SOFT: [&[u8]; 4] = [b"should", b"could", b"might", b"ideally"];

/// Whether the change touches the path as a file of rules: `AGENTS.md`, or an ADR file directly in
/// `docs/adr/`, as `adr_is_file` names it.
pub fn is_rule_file(path: &[u8]) -> bool {
    if path == b"AGENTS.md" {
        return true;
    }
    adr::is_listed_adr(path)
}

/// Whether the file of rules is a project ADR, on whose findings `--require` fails: a file
/// directly in `docs/adr/` that is no `NUC-` ADR, as the awk's and the loop's patterns read it.
pub fn is_project_adr(path: &[u8]) -> bool {
    path.strip_prefix(b"docs/adr/")
        .is_some_and(|name| !name.is_empty() && !name.contains(&b'/'))
        && !path.starts_with(b"docs/adr/NUC-")
}

/// Where the shell reads a project ADR for [`History::file_at`]: at the base of the change, or at
/// a commit [`History::commits`] listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At<'a> {
    Base,
    Commit(&'a str),
}

/// What the sensor asks the shell, from [`PROPOSED`] on, of a project ADR the change touches whose
/// text at the change has it not proposed. The bash reads it at the base and then at each commit
/// of the range that touches it, and stops at the first that has it proposed, so no value read up
/// front tells the shell what to read (API-sensors-ported-while-git-only). Only the shell
/// implements it.
pub trait History {
    /// The commits `git rev-list <base>..<head> -- <path>` lists, in its order.
    fn commits(&mut self, path: &[u8]) -> Result<Vec<String>, Refusal>;
    /// The file as `git show <commit>:<path>` gives it, none where it fails.
    fn file_at(&mut self, at: At, path: &[u8]) -> Result<Option<Vec<u8>>, Refusal>;
}

/// Whether the ADR's first status line, as `grep -m1` finds it, names it proposed.
fn names_proposed(text: &[u8]) -> bool {
    let opening: &[u8] = b"- **Status:**";
    text.split(|&b| b == b'\n')
        .find(|line| line.starts_with(opening))
        .is_some_and(|line| bash::contains(line, "🟡".as_bytes()))
}

/// The project ADRs among the files that are proposed at the change, at its base, or at a commit
/// of it that touches them, read in that order until one has it proposed.
fn proposed(files: &[RuleFile], history: &mut dyn History) -> Result<BTreeSet<Vec<u8>>, Refusal> {
    let mut found = BTreeSet::new();
    for file in files.iter().filter(|file| is_project_adr(&file.path)) {
        let mut proposed = names_proposed(&file.text);
        if !proposed {
            let base = history.file_at(At::Base, &file.path)?;
            proposed = base.is_some_and(|text| names_proposed(&text));
        }
        if !proposed {
            for commit in history.commits(&file.path)? {
                let text = history.file_at(At::Commit(&commit), &file.path)?;
                if text.is_some_and(|text| names_proposed(&text)) {
                    proposed = true;
                    break;
                }
            }
        }
        if proposed {
            found.insert(file.path.clone());
        }
    }
    Ok(found)
}

/// The files the change touches as `rule_stream` lists them: the last path of each line of
/// `git diff --name-status`, with the path a rename came from, and each untracked file; sorted by
/// their bytes and each once, as `LC_ALL=C sort -u` sorts the lines `<path><TAB><from>`.
pub fn listed(diff: &[u8], untracked: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut lines = BTreeSet::new();
    for line in awk_lines(diff) {
        let fields: Vec<&[u8]> = line.split(|&b| b == b'\t').collect();
        let path = fields.last().copied().unwrap_or_default();
        let from: &[u8] = if fields[0].starts_with(b"R") {
            fields.get(1).copied().unwrap_or_default()
        } else {
            b""
        };
        lines.insert([path, b"\t", from].concat());
    }
    for line in awk_lines(untracked) {
        lines.insert([line, b"\t"].concat());
    }
    lines
        .into_iter()
        .filter_map(|line| {
            let tab = line.iter().position(|&b| b == b'\t')?;
            let path = line[..tab].to_vec();
            (!path.is_empty()).then(|| (path, line[tab + 1..].to_vec()))
        })
        .collect()
}

/// What a listing of `git diff --name-status` holds for rename detection: whether it names an old
/// side, a path deleted or renamed, and the paths on the new side of an addition or a rename, each
/// as its bytes, the quoting git gives a name undone.
pub struct NewSides {
    pub sources: bool,
    pub added: Vec<Vec<u8>>,
}

/// The new sides of the listing, as [`NewSides`] holds them.
pub fn new_sides(diff: &[u8]) -> NewSides {
    let mut sides = NewSides {
        sources: false,
        added: Vec::new(),
    };
    for line in awk_lines(diff) {
        let fields: Vec<&[u8]> = line.split(|&b| b == b'\t').collect();
        let status = fields[0];
        sides.sources |= status.starts_with(b"D") || status.starts_with(b"R");
        if status.starts_with(b"A") || status.starts_with(b"R") {
            sides
                .added
                .push(unquoted(fields.last().copied().unwrap_or_default()));
        }
    }
    sides
}

/// The name as git writes it unquoted: one in double quotes, as git writes a name with a `"`, a
/// `\`, or a control byte even under `core.quotePath=false`, with the escapes of C read as awk
/// reads them, each of which git's quoting writes; any other name as it stands.
pub fn unquoted(name: &[u8]) -> Vec<u8> {
    match name
        .strip_prefix(b"\"")
        .and_then(|rest| rest.strip_suffix(b"\""))
    {
        Some(inner) => adr::awk_unescape(inner),
        None => name.to_vec(),
    }
}

/// The active filter drivers of the configuration, from the output of
/// `git config -z --get-regexp '^filter\.'`, `<key> LF <value> NUL` a key: those that any entry
/// gives a `clean` or `process` command that is not empty, which git may run. An entry that empties
/// one later leaves it active, the side that never passes.
pub fn filter_drivers(config: &[u8]) -> BTreeSet<Vec<u8>> {
    let mut active = BTreeSet::new();
    for entry in config.split(|&b| b == 0).filter(|e| !e.is_empty()) {
        let (key, value) = match entry.iter().position(|&b| b == b'\n') {
            Some(at) => (&entry[..at], &entry[at + 1..]),
            None => (entry, &b""[..]),
        };
        // `filter.<name>.<variable>`, the name between the first and the last dot.
        let Some(rest) = key.strip_prefix(b"filter.") else {
            continue;
        };
        let Some(dot) = rest.iter().rposition(|&b| b == b'.') else {
            continue;
        };
        let (name, variable) = (&rest[..dot], &rest[dot + 1..]);
        if (variable == b"clean" || variable == b"process") && !value.is_empty() {
            active.insert(name.to_vec());
        }
    }
    active
}

/// The lines a diff of `git diff -U0` adds, by the new side of each hunk header as the bash's awk
/// reads its third field; not decided on a number awk reads inexactly.
pub fn added_lines(diff: &[u8]) -> Result<BTreeSet<usize>, Refusal> {
    let overflow = super::hunk_refusal(SENSOR.name);
    let mut added = BTreeSet::new();
    for line in awk_lines(diff) {
        let Some((start, count)) = bash::hunk_third_field(line).map_err(&overflow)? else {
            continue;
        };
        // `start + count`, the bound of awk's loop, one past the last line it adds: kept within
        // what awk holds exactly, one value early at worst.
        let end = bash::awk_sum(&[start, count]).map_err(&overflow)?;
        let usize_of = |n: u64| usize::try_from(n).map_err(|_| overflow(bash::Overflow));
        added.extend(usize_of(start)?..usize_of(end)?);
    }
    Ok(added)
}

/// Every line of the file, as an untracked file adds them.
pub fn every_line(text: &[u8]) -> BTreeSet<usize> {
    (1..=awk_lines(text).len()).collect()
}

/// A file of rules the change touches: its path, its text as the change has it, and the lines the
/// change adds.
pub struct RuleFile {
    pub path: Vec<u8>,
    pub text: Vec<u8>,
    pub added: BTreeSet<usize>,
}

/// What the run of the sensor gives: the report, and whether `--require` fails on it.
pub struct Outcome {
    pub report: Vec<u8>,
    pub failed: bool,
}

/// The report on the files of rules, in the order `listed` gives, with the glossary and the ADR
/// index as the change has them, empty where it has none; `range` names the change. From
/// [`PROPOSED`] on, it asks `history` whether a project ADR among the files was proposed.
pub fn report(
    release: Version,
    range: &str,
    files: &[RuleFile],
    (glossary, index): (&[u8], &[u8]),
    require: bool,
    history: &mut dyn History,
) -> Result<Outcome, Refusal> {
    let proposed = if release >= PROPOSED {
        proposed(files, history)?
    } else {
        BTreeSet::new()
    };
    let mut rows = Vec::new();
    for file in files {
        rows.push(Row::File(file.path.clone()));
        rows.extend(Reader::default().read(file));
    }
    let avoid = avoid_terms(glossary);
    // Before `TOKENS` no category is known, and no identifier reads as one token.
    let categories = if release >= TOKENS {
        adr::categories(Some(index))
    } else {
        Vec::new()
    };
    let findings = Findings::new(&avoid, categories).run(&rows, &proposed);
    let mut failing = 0;
    let mut lines = Vec::new();
    for (fails, mut line) in findings {
        if fails && require {
            failing += 1;
            let at = rfind(&line, b" [").unwrap_or(line.len());
            let key = line[at..].strip_prefix(b" [").unwrap_or(&line[..]).to_vec();
            line.truncate(at);
            line.extend_from_slice(b" (fails) [");
            line.extend_from_slice(&key);
        }
        lines.push(line);
    }
    let mut out = Vec::new();
    if lines.is_empty() {
        out.extend_from_slice(
            format!(
                "{LABEL} ({range}): no long sentence, no soft modal verb, and no avoided term on \
                 the lines the change adds to the rules.\n"
            )
            .as_bytes(),
        );
        return Ok(Outcome {
            report: out,
            failed: false,
        });
    }
    out.extend_from_slice(
        format!(
            "{LABEL} ({range}): {} to read on the lines the change adds to the rules (AGENTS.md \
             section 4):\n",
            lines.len()
        )
        .as_bytes(),
    );
    for line in &lines {
        out.extend_from_slice(b"  - ");
        out.extend_from_slice(line);
        out.push(b'\n');
    }
    if failing > 0 {
        let long = if release >= PROPOSED {
            ", or a long sentence in a proposed one"
        } else {
            ""
        };
        out.extend_from_slice(
            format!(
                "{LABEL}: {failing} of them fail: a soft modal verb or an avoided word in a \
                 project ADR{long} (NUC-documents-are-fixed §5).\n"
            )
            .as_bytes(),
        );
    }
    Ok(Outcome {
        report: out,
        failed: failing > 0,
    })
}

/// The position of the last occurrence of the needle.
fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).rposition(|w| w == needle)
}

/// A row of `rule_stream`: a file, the end of a run of prose, or a line of the rules with whether
/// the change adds it and its text as the reader leaves it.
#[derive(Debug, PartialEq, Eq)]
enum Row {
    File(Vec<u8>),
    Para,
    Line {
        nr: usize,
        added: bool,
        text: Vec<u8>,
    },
}

/// The line after its leading space, where `^[[:space:]]*` ends.
fn after_space(line: &[u8]) -> &[u8] {
    let n = line.iter().take_while(|&&b| is_space(b)).count();
    &line[n..]
}

/// Whether the line opens a list item: `^[[:space:]]*([-*+]|[0-9]+\.)[[:space:]]`.
fn is_item(line: &[u8]) -> bool {
    let t = after_space(line);
    let marker = match t.first() {
        Some(b'-' | b'*' | b'+') => 1,
        Some(b) if b.is_ascii_digit() => {
            let digits = t.iter().take_while(|b| b.is_ascii_digit()).count();
            if t.get(digits) == Some(&b'.') {
                digits + 1
            } else {
                return false;
            }
        }
        _ => return false,
    };
    t.get(marker).is_some_and(|&b| is_space(b))
}

/// Whether the line ends a run of prose and is no prose itself: a heading, a block quote, a table,
/// or a blank line.
fn is_break(line: &[u8]) -> bool {
    let t = after_space(line);
    line.starts_with(b"#") || matches!(t.first(), Some(b'>' | b'|') | None)
}

/// `ADR_FENCE_AWK`: fenced code as `fenced()` reads it.
#[derive(Default)]
struct Fence {
    open: Option<(u8, usize)>,
}

impl Fence {
    /// 2 on the line that opens a fence, 1 inside it and on the line that closes it, 0 elsewhere.
    fn fenced(&mut self, line: &[u8]) -> u8 {
        let t = after_space(line);
        let run = |c: u8| t.iter().take_while(|&&b| b == c).count();
        match self.open {
            None => {
                if !(t.starts_with(b"```") || t.starts_with(b"~~~")) {
                    return 0;
                }
                let n = run(t[0]);
                if t[0] == b'`' && t[n..].contains(&b'`') {
                    return 0;
                }
                self.open = Some((t[0], n));
                2
            }
            Some((c, len)) => {
                let n = run(c);
                if n >= len && t[n..].iter().all(|&b| is_space(b)) {
                    self.open = None;
                }
                1
            }
        }
    }
}

/// The reader of `rule_stream`: a run of prose held until it ends, so that a code span or an italic
/// may wrap.
#[derive(Default)]
struct Reader {
    rows: Vec<Row>,
    gap: bool,
    held: Vec<usize>,
    buf: Vec<u8>,
}

impl Reader {
    fn read(mut self, file: &RuleFile) -> Vec<Row> {
        let adr = file.path != b"AGENTS.md";
        let mut fence = Fence::default();
        let mut inside = false;
        for (i, line) in awk_lines(&file.text).into_iter().enumerate() {
            match fence.fenced(line) {
                2 => {
                    self.para(file);
                    continue;
                }
                1 => continue,
                _ => {}
            }
            if line.starts_with(b"## ") {
                self.para(file);
                if adr {
                    inside = line == b"## Decision" || line == b"## Enforcement";
                }
                continue;
            }
            if adr && !inside {
                continue;
            }
            if is_break(line) {
                self.para(file);
                continue;
            }
            if is_item(line) {
                self.para(file);
            }
            if !self.held.is_empty() {
                self.buf.push(b'\n');
            }
            self.held.push(i + 1);
            self.buf.extend_from_slice(line);
        }
        self.flush(file);
        self.rows
    }

    fn para(&mut self, file: &RuleFile) {
        self.flush(file);
        if !self.gap {
            self.rows.push(Row::Para);
        }
        self.gap = true;
    }

    fn flush(&mut self, file: &RuleFile) {
        if self.held.is_empty() {
            return;
        }
        let plain = plain(&self.buf);
        let parts: Vec<&[u8]> = plain.split(|&b| b == b'\n').collect();
        for (i, &nr) in self.held.iter().enumerate() {
            self.rows.push(Row::Line {
                nr,
                added: file.added.contains(&nr),
                text: parts.get(i).copied().unwrap_or_default().to_vec(),
            });
        }
        self.held.clear();
        self.buf.clear();
        self.gap = false;
    }
}

/// The line breaks of the bytes, all that is kept of a code span or an italic.
fn breaks(bytes: &[u8]) -> impl Iterator<Item = u8> + '_ {
    bytes.iter().copied().filter(|&b| b == b'\n')
}

/// `spans`: the text without code spans; a run of backticks opens one and the next run of the same
/// length closes it; a run that no other closes is text.
fn spans(s: &[u8]) -> Vec<u8> {
    let run = |i: usize| s[i..].iter().take_while(|&&b| b == b'`').count();
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if s[i] != b'`' {
            out.push(s[i]);
            i += 1;
            continue;
        }
        let n = run(i);
        let mut j = i + n;
        let mut closed = None;
        while j < s.len() {
            let m = if s[j] == b'`' { run(j) } else { 1 };
            if m == n && s[j] == b'`' {
                closed = Some(j);
                break;
            }
            j += m;
        }
        match closed {
            Some(j) => {
                out.extend(breaks(&s[i..j + n]));
                i = j + n;
            }
            None => {
                out.extend_from_slice(&s[i..i + n]);
                i += n;
            }
        }
    }
    out
}

/// Each link target `](...)` left as `]`: one that holds no `)` and no line break.
fn targets_out(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i] == b']' && s.get(i + 1) == Some(&b'(') {
            let rest = &s[i + 2..];
            let end = rest.iter().position(|&b| b == b')' || b == b'\n');
            if let Some(end) = end.filter(|&end| rest[end] == b')') {
                out.push(b']');
                i += 2 + end + 1;
                continue;
            }
        }
        out.push(s[i]);
        i += 1;
    }
    out
}

/// Each `**` and `__` as one marker byte, left to right, as the bash's `gsub` swaps them.
fn mark_bold(s: &[u8]) -> Vec<u8> {
    // Two passes: `**` first, then `__` on what the first left.
    let mut first = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'*' && s.get(i + 1) == Some(&b'*') {
            first.push(1);
            i += 2;
        } else {
            first.push(s[i]);
            i += 1;
        }
    }
    let mut out = Vec::with_capacity(first.len());
    let mut i = 0;
    while i < first.len() {
        if first[i] == b'_' && first.get(i + 1) == Some(&b'_') {
            out.push(2);
            i += 2;
        } else {
            out.push(first[i]);
            i += 1;
        }
    }
    out
}

/// The markers of `mark_bold` back as `**` and `__`, and every such byte the text held besides.
fn unmark_bold(s: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for b in s {
        match b {
            1 => out.extend_from_slice(b"**"),
            2 => out.extend_from_slice(b"__"),
            b => out.push(b),
        }
    }
    out
}

/// `plain`: the text without code spans, link targets, and italics, each italic a space
/// at either end with its line breaks kept. A star or an underscore opens an italic before a
/// non-space where a closer follows; an underscore inside a word does not. Bold is no italic.
fn plain(s: &[u8]) -> Vec<u8> {
    let s = mark_bold(&targets_out(&spans(s)));
    let mut out = Vec::with_capacity(s.len());
    let mut prev = b' ';
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let opens = (c == b'*' || (c == b'_' && !prev.is_ascii_alphanumeric()))
            && s.get(i + 1).is_some_and(|&b| !is_space(b));
        if let Some(j) = opens.then(|| closer(&s, i, c)).flatten() {
            out.push(b' ');
            out.extend(breaks(&s[i..=j]));
            out.push(b' ');
            i = j;
        } else {
            out.push(c);
        }
        prev = c;
        i += 1;
    }
    unmark_bold(out)
}

/// `closer`: where the italic the byte at i opens closes, the same byte after a non-space, an
/// underscore not before a letter or digit.
fn closer(s: &[u8], i: usize, c: u8) -> Option<usize> {
    (i + 2..s.len()).find(|&j| {
        s[j] == c
            && !is_space(s[j - 1])
            && (c == b'*' || !s.get(j + 1).is_some_and(u8::is_ascii_alphanumeric))
    })
}

/// The rows of `avoid_terms`, as its awk prints them: `A<TAB>word<TAB>term<TAB>qualifier`,
/// `T<TAB>term`, and `U<TAB>line<TAB>item<TAB>term`.
fn avoid_terms(glossary: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut term: Vec<u8> = Vec::new();
    let mut entry = false;
    let mut open = false;
    let mut list: Vec<u8> = Vec::new();
    let mut from = 0;
    let done = |out: &mut Vec<u8>, open: &mut bool, list: &[u8], from: usize, term: &[u8]| {
        if *open {
            take(out, list, from, term);
        }
        *open = false;
    };
    for (i, line) in awk_lines(glossary).into_iter().enumerate() {
        let opens_entry = entry_term(line);
        if let Some(t) = opens_entry {
            done(&mut out, &mut open, &list, from, &term);
            term = t.to_vec();
            entry = true;
            out.extend_from_slice(b"T\t");
            out.extend(term.iter().map(u8::to_ascii_lowercase));
            out.push(b'\n');
        }
        let indented = line.first().is_some_and(|&b| is_space(b))
            && line.iter().find(|&&b| !is_space(b)).is_some();
        if !line.starts_with(b"- **") && !indented {
            done(&mut out, &mut open, &list, from, &term);
            open = false;
            entry = false;
            term.clear();
        }
        if line.first().is_some_and(|&b| is_space(b)) && is_item(line) {
            done(&mut out, &mut open, &list, from, &term);
            open = false;
        }
        let at = find(line, b"_Avoid:_");
        let continues = line.first().is_some_and(|&b| is_space(b))
            && line
                .iter()
                .find(|&&b| !is_space(b))
                .is_some_and(|&b| b != b'-');
        if entry && open && at.is_none() && continues {
            list.push(3);
            list.extend_from_slice(line);
            continue;
        }
        if let Some(at) = at.filter(|_| entry && !term.is_empty()) {
            done(&mut out, &mut open, &list, from, &term);
            open = true;
            from = i + 1;
            list = line[at + 8..].to_vec();
        }
    }
    done(&mut out, &mut open, &list, from, &term);
    out
}

/// The term of a line `^- \*\*[^*]+\*\*`: what stands between `- **` and the next `**`.
fn entry_term(line: &[u8]) -> Option<&[u8]> {
    let rest = line.strip_prefix(b"- **")?;
    let end = rest.iter().position(|&b| b == b'*')?;
    (end > 0 && rest.get(end + 1) == Some(&b'*')).then(|| &rest[..end])
}

/// `take`: the items of a list that starts on the line, each `\003` where a line of
/// it breaks.
fn take(out: &mut Vec<u8>, list: &[u8], mut line: usize, term: &[u8]) {
    for part in list.split(|&b| b == b',' || b == b';') {
        let mut w = [b" ", part, b" "].concat();
        let lead = w.iter().take_while(|&&b| is_space(b) || b == 3).count();
        let at = line + w[..lead].iter().filter(|&&b| b == 3).count();
        line += w.iter().filter(|&&b| b == 3).count();
        w.retain(|&b| b != 3 && b != b'*' && b != b'`');
        // An underscore beside a byte that is no letter or digit is dropped, one at a time from
        // the left, as the loop of `match` and `substr` drops it.
        while let Some(p) = (0..w.len().saturating_sub(1)).find(|&p| {
            (!w[p].is_ascii_alphanumeric() && w[p + 1] == b'_')
                || (w[p] == b'_' && !w[p + 1].is_ascii_alphanumeric())
        }) {
            w.remove(if w[p] == b'_' { p } else { p + 1 });
        }
        let mut squeezed = Vec::with_capacity(w.len());
        for b in w.iter().map(u8::to_ascii_lowercase) {
            if is_space(b) {
                if squeezed.last() != Some(&b' ') {
                    squeezed.push(b' ');
                }
            } else {
                squeezed.push(b);
            }
        }
        let mut w = trim_item(&squeezed);
        if w.is_empty() || w.contains(&b'<') || w.contains(&b'>') {
            continue;
        }
        let mut qualifier: &[u8] = b"";
        if let Some(word) = w.strip_suffix(b" alone") {
            qualifier = b"alone";
            w = word.to_vec();
        } else if let Some(word) = w.strip_suffix(b" in prose") {
            w = word.to_vec();
        }
        let words = w.split(|&b| b == b' ').filter(|s| !s.is_empty()).count();
        let odd = b"[]!\"#$%&()*+,/:;<=>?@\\^_`{|}~";
        let unread = words > 3
            || matches!(w.first(), Some(b'-' | b'.' | b'\''))
            || w.iter().any(|b| odd.contains(b));
        if unread {
            out.extend_from_slice(format!("U\t{at}\t").as_bytes());
            out.extend_from_slice(&w);
            if !qualifier.is_empty() {
                out.push(b' ');
                out.extend_from_slice(qualifier);
            }
            out.push(b'\t');
            out.extend_from_slice(term);
        } else {
            out.extend_from_slice(b"A\t");
            out.extend_from_slice(&w);
            out.push(b'\t');
            out.extend_from_slice(term);
            out.push(b'\t');
            out.extend_from_slice(qualifier);
        }
        out.push(b'\n');
    }
}

/// `gsub(/^ (and )?| ?[.]? ?$/, "", w)` on an item whose white space is single spaces.
fn trim_item(w: &[u8]) -> Vec<u8> {
    let tail = |s: &[u8]| {
        let mut s = s;
        s = s.strip_prefix(b" ").unwrap_or(s);
        s = s.strip_prefix(b".").unwrap_or(s);
        s = s.strip_prefix(b" ").unwrap_or(s);
        s.is_empty()
    };
    // At the start the longer of the two matches wins, and the tail matches the whole only where
    // the item is no more than such a tail.
    if tail(w) {
        return Vec::new();
    }
    let head = if w.starts_with(b" and ") {
        5
    } else {
        usize::from(w.starts_with(b" "))
    };
    let rest = &w[head..];
    let cut = (0..=rest.len())
        .find(|&p| tail(&rest[p..]))
        .unwrap_or(rest.len());
    rest[..cut].to_vec()
}

/// The sensor's awk: the findings of the rows, each with whether `--require` fails on it.
struct Findings {
    words: Vec<(Vec<u8>, Vec<u8>)>,
    terms: Vec<Vec<u8>>,
    unread: Vec<Vec<u8>>,
    categories: Vec<String>,
    /// Whether `--require` fails on a long sentence of the file being read, `longfails`.
    long_fails: bool,
    out: Vec<(bool, Vec<u8>)>,
}

/// The sentence being counted: its words, the line it starts on, and the lines it holds with
/// whether the change adds each.
#[derive(Default)]
struct Sentence {
    count: usize,
    start: usize,
    seen: BTreeMap<usize, bool>,
}

impl Findings {
    fn new(avoid: &[u8], categories: Vec<String>) -> Self {
        let mut words = Vec::new();
        let mut terms = Vec::new();
        let mut unread = Vec::new();
        for row in avoid.split(|&b| b == b'\n') {
            let kv: Vec<&[u8]> = row.split(|&b| b == b'\t').collect();
            let field = |i: usize| kv.get(i).copied().unwrap_or_default().to_vec();
            match kv[0] {
                b"A" => words.push((field(1), field(2))),
                b"T" => terms.push(field(1)),
                b"U" => {
                    let mut line = b"docs/GLOSSARY.md:".to_vec();
                    line.extend_from_slice(&field(1));
                    line.extend_from_slice(b": cannot read \"");
                    line.extend_from_slice(&field(2));
                    line.extend_from_slice(b"\" under _Avoid:_ of \"");
                    line.extend_from_slice(&field(3));
                    line.extend_from_slice(b"\" [rules/avoid-list:unread]");
                    unread.push(line);
                }
                _ => {}
            }
        }
        Self {
            words,
            terms,
            unread,
            categories,
            long_fails: false,
            out: Vec::new(),
        }
    }

    /// The findings of the rows; a long sentence fails in a file of `proposed`.
    fn run(mut self, rows: &[Row], proposed: &BTreeSet<Vec<u8>>) -> Vec<(bool, Vec<u8>)> {
        self.out = self.unread.drain(..).map(|line| (false, line)).collect();
        let mut file: Vec<u8> = Vec::new();
        let mut fails = false;
        let mut sentence = Sentence::default();
        let mut prev: Vec<u8> = Vec::new();
        let mut prev_nr = 0;
        let mut prev_added = false;
        let mut told: BTreeSet<(usize, usize)> = BTreeSet::new();
        for row in rows {
            match row {
                Row::File(path) => {
                    self.flush(&mut sentence, &file);
                    file.clone_from(path);
                    prev.clear();
                    told.clear();
                    fails = is_project_adr(&file);
                    self.long_fails = proposed.contains(&file);
                }
                Row::Para => {
                    self.flush(&mut sentence, &file);
                    prev.clear();
                }
                Row::Line { nr, added, text } => {
                    let text = text.split(|&b| b == b'\t').next().unwrap_or_default();
                    self.line(
                        &file,
                        fails,
                        (*nr, *added, text),
                        (&mut prev, &mut prev_nr, &mut prev_added),
                        &mut told,
                    );
                    self.count(&mut sentence, &file, *nr, *added, text);
                }
            }
        }
        self.flush(&mut sentence, &file);
        self.out
    }

    /// The soft modal verbs and avoided words of a line, a listed word counted across the line
    /// break of a paragraph.
    fn line(
        &mut self,
        file: &[u8],
        fails: bool,
        (nr, added, text): (usize, bool, &[u8]),
        (prev, prev_nr, prev_added): (&mut Vec<u8>, &mut usize, &mut bool),
        told: &mut BTreeSet<(usize, usize)>,
    ) {
        let prose = unref(text, &self.categories);
        let low = squash(&prose);
        if !prev.is_empty() && (added || *prev_added) {
            let joined = [&prev[..], b" ", &low[1..]].concat();
            let at = prev.len() + 1;
            for i in 0..self.words.len() {
                if found(&self.bare(&joined, i), &self.words[i].0, at).is_some() {
                    let on = if *prev_added { *prev_nr } else { nr };
                    self.avoided(file, fails, on, i, told);
                }
            }
        }
        let lowered: Vec<u8> = prose.iter().map(u8::to_ascii_lowercase).collect();
        let lead = lowered.iter().take_while(|&&b| is_space(b)).count();
        *prev = [b" ", &lowered[lead..]].concat();
        *prev_nr = nr;
        *prev_added = added;
        if !added {
            return;
        }
        for verb in SOFT {
            if bounded(&low, verb) {
                let mut line = self.at(file, nr);
                line.extend_from_slice(b": the soft modal verb \"");
                line.extend_from_slice(verb);
                line.extend_from_slice(b"\" [rules/soft-modal:verb]");
                self.out.push((fails, line));
            }
        }
        for i in 0..self.words.len() {
            if found(&self.bare(&low, i), &self.words[i].0, 0).is_some() {
                self.avoided(file, fails, nr, i, told);
            }
        }
    }

    fn at(&self, file: &[u8], nr: usize) -> Vec<u8> {
        let mut line = file.to_vec();
        line.extend_from_slice(format!(":{nr}").as_bytes());
        line
    }

    fn avoided_line(&self, file: &[u8], nr: usize, i: usize) -> Vec<u8> {
        let (word, term) = &self.words[i];
        let mut line = self.at(file, nr);
        line.extend_from_slice(b": \"");
        line.extend_from_slice(word);
        line.extend_from_slice(
            "\" is listed under _Avoid:_ in docs/GLOSSARY.md — write \"".as_bytes(),
        );
        line.extend_from_slice(term);
        line.extend_from_slice(b"\" [rules/avoided-term:listed]");
        line
    }

    fn avoided(
        &mut self,
        file: &[u8],
        fails: bool,
        nr: usize,
        i: usize,
        told: &mut BTreeSet<(usize, usize)>,
    ) {
        if told.insert((nr, i)) {
            let line = self.avoided_line(file, nr, i);
            self.out.push((fails, line));
        }
    }

    /// `bare`: the text with each longer term of the glossary that holds the word of item i
    /// blanked.
    fn bare(&self, s: &[u8], i: usize) -> Vec<u8> {
        let mut s = s.to_vec();
        let word = &self.words[i].0;
        for t in &self.terms {
            if t == word || found(&[b" ", &t[..], b" "].concat(), word, 0).is_none() {
                continue;
            }
            while let Some(at) = found(&s, t, 0) {
                s[at..at + t.len()].fill(b' ');
            }
        }
        s
    }

    /// The words of a line counted into the sentence, which a stop ends.
    fn count(&mut self, sentence: &mut Sentence, file: &[u8], nr: usize, added: bool, text: &[u8]) {
        for token in space_split(text) {
            if !token.iter().any(u8::is_ascii_alphanumeric) {
                let stop = |b: &u8| matches!(b, b'.' | b'!' | b'?');
                if sentence.count > 0 && token.iter().any(stop) {
                    self.flush(sentence, file);
                }
                continue;
            }
            if sentence.count == 0 {
                sentence.start = nr;
            }
            sentence.count += 1;
            if !sentence.seen.contains_key(&nr) || added {
                sentence.seen.insert(nr, added);
            }
            let closers = token
                .iter()
                .rev()
                .take_while(|b| matches!(b, b')' | b'*' | b'_' | b'"'))
                .count();
            if token[..token.len() - closers]
                .last()
                .is_some_and(|b| matches!(b, b'.' | b'!' | b'?'))
            {
                self.flush(sentence, file);
            }
        }
    }

    fn flush(&mut self, sentence: &mut Sentence, file: &[u8]) {
        if sentence.count > MAX_WORDS && sentence.seen.values().any(|&added| added) {
            let mut line = self.at(file, sentence.start);
            line.extend_from_slice(
                format!(
                    ": a sentence of {} words [rules/long-sentence:words]",
                    sentence.count
                )
                .as_bytes(),
            );
            self.out.push((self.long_fails, line));
        }
        *sentence = Sentence::default();
    }
}

/// The tokens of `split(text, words, /[[:space:]]+/)`: an empty one before a leading run of space
/// and after a trailing one, none for an empty text.
fn space_split(text: &[u8]) -> Vec<&[u8]> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut tokens = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < text.len() {
        if is_space(text[i]) {
            tokens.push(&text[start..i]);
            while i < text.len() && is_space(text[i]) {
                i += 1;
            }
            start = i;
        } else {
            i += 1;
        }
    }
    tokens.push(&text[start..]);
    tokens
}

/// `squash`: the text in lower case without the white space at its ends, one space at either end.
fn squash(text: &[u8]) -> Vec<u8> {
    let low: Vec<u8> = text.iter().map(u8::to_ascii_lowercase).collect();
    let start = low.iter().take_while(|&&b| is_space(b)).count();
    let end = low.len()
        - low[start..]
            .iter()
            .rev()
            .take_while(|&&b| is_space(b))
            .count();
    [b" ", &low[start..end], b" "].concat()
}

/// Whether the byte joins a word for `found`: `[a-z0-9_]`.
fn joins(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'
}

/// Whether the verb stands in the text between two bytes that join no word, `[^a-z0-9_]`.
fn bounded(text: &[u8], verb: &[u8]) -> bool {
    (1..text.len()).any(|at| {
        text[at..].starts_with(verb)
            && !joins(text[at - 1])
            && text.get(at + verb.len()).is_some_and(|&b| !joins(b))
    })
}

/// `found`: where the word stands whole in the text, by its index from 1 as awk counts; with a
/// break, only where it spans that position.
fn found(s: &[u8], w: &[u8], b: usize) -> Option<usize> {
    if w.is_empty() {
        return None;
    }
    let mut off = 0;
    while let Some(at) = find(&s[off..], w) {
        let at = at + off + 1;
        // mawk reads `substr(s, 0, 1)` as the first byte of s.
        let before = s[at.saturating_sub(2)];
        let after = s.get(at - 1 + w.len()).copied();
        if !joins(before) && !after.is_some_and(joins) && (b == 0 || (at < b && at + w.len() > b)) {
            return Some(at - 1);
        }
        off = at;
    }
    None
}

/// `unref`: the text with each ADR identifier of a known category blanked where it stands as a
/// word of its own and its slug has two to five parts.
fn unref(s: &[u8], categories: &[String]) -> Vec<u8> {
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    let mut out: Vec<u8> = Vec::with_capacity(s.len());
    let mut rest = s;
    while let Some((start, len)) = leftmost_reference(rest, categories) {
        let id = &rest[start..start + len];
        let parts = id.iter().filter(|&&b| b == b'-').count();
        let before = if start > 0 {
            Some(rest[start - 1])
        } else {
            out.last().copied()
        };
        let after = rest.get(start + len).copied();
        out.extend_from_slice(&rest[..start]);
        if !before.is_some_and(word) && !after.is_some_and(word) && (2..=5).contains(&parts) {
            out.extend(std::iter::repeat_n(b' ', len));
        } else {
            out.extend_from_slice(id);
        }
        rest = &rest[start + len..];
    }
    out.extend_from_slice(rest);
    out
}

/// The leftmost longest match of `(<categories>)-[a-z0-9]+(-[a-z0-9]+)+`: its start and length.
fn leftmost_reference(s: &[u8], categories: &[String]) -> Option<(usize, usize)> {
    let part = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    (0..s.len()).find_map(|start| {
        categories
            .iter()
            .filter_map(|category| {
                let rest = s[start..].strip_prefix(category.as_bytes())?;
                let rest = rest.strip_prefix(b"-")?;
                let mut len = rest.iter().take_while(|b| part(b)).count();
                if len == 0 {
                    return None;
                }
                let mut parts = 1;
                while rest.get(len) == Some(&b'-') && rest.get(len + 1).is_some_and(part) {
                    len += 1 + rest[len + 1..].iter().take_while(|b| part(b)).count();
                    parts += 1;
                }
                (parts >= 2).then_some(category.len() + 1 + len)
            })
            .max()
            .map(|len| (start, len))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEWEST: Version = Version(0, 12, 0);

    fn file(path: &str, text: &str, added: &[usize]) -> RuleFile {
        RuleFile {
            path: path.as_bytes().to_vec(),
            text: text.as_bytes().to_vec(),
            added: added.iter().copied().collect(),
        }
    }

    /// A history the shell answers from a map: the commits of each path, newest first, and the
    /// text of a path at the base and at each commit; it records each question.
    #[derive(Default)]
    struct Fake {
        commits: BTreeMap<Vec<u8>, Vec<String>>,
        texts: BTreeMap<(String, Vec<u8>), Vec<u8>>,
        asked: Vec<String>,
    }

    impl History for Fake {
        fn commits(&mut self, path: &[u8]) -> Result<Vec<String>, Refusal> {
            self.asked.push(format!("commits {}", adr::show(path)));
            Ok(self.commits.get(path).cloned().unwrap_or_default())
        }

        fn file_at(&mut self, at: At, path: &[u8]) -> Result<Option<Vec<u8>>, Refusal> {
            let at = match at {
                At::Base => "base".to_owned(),
                At::Commit(commit) => commit.to_owned(),
            };
            self.asked.push(format!("{at}:{}", adr::show(path)));
            Ok(self.texts.get(&(at, path.to_vec())).cloned())
        }
    }

    /// The report on the files, with no glossary, under a history that has nothing.
    fn run(release: Version, files: &[RuleFile], index: &[u8], require: bool) -> Outcome {
        report(
            release,
            "a..b",
            files,
            (b"", index),
            require,
            &mut Fake::default(),
        )
        .expect("decided")
    }

    fn lines(report: &[u8]) -> Vec<String> {
        String::from_utf8_lossy(report)
            .lines()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn the_files_of_rules_are_named_as_adr_is_file_names_them() {
        for (path, rules) in [
            ("AGENTS.md", true),
            ("docs/adr/0001-x.md", false),
            ("docs/adr/draft-x.md", true),
            ("docs/adr/NUC-x.md", true),
            ("docs/adr/A-.md", true),
            ("docs/adr/A1-x.md", false),
            ("docs/adr/README.md", false),
            ("docs/adr/sub/NUC-x.md", false),
            ("docs/AGENTS.md", false),
        ] {
            assert_eq!(is_rule_file(path.as_bytes()), rules, "{path}");
        }
    }

    #[test]
    fn the_listing_pairs_a_rename_with_its_source_and_sorts_the_lines_as_sort_does() {
        let diff = b"M\tdocs/adr/b.md\nR087\tdocs/adr/old.md\tdocs/adr/a.md\nA\tAGENTS.md\n";
        let got = listed(diff, b"docs/adr/a.md\n");
        let shown: Vec<(String, String)> = got
            .iter()
            .map(|(p, f)| (adr::show(p), adr::show(f)))
            .collect();
        assert_eq!(
            shown,
            [
                ("AGENTS.md".into(), String::new()),
                ("docs/adr/a.md".into(), String::new()),
                ("docs/adr/a.md".into(), "docs/adr/old.md".into()),
                ("docs/adr/b.md".into(), String::new()),
            ]
        );
    }

    #[test]
    fn the_new_sides_and_the_drivers_read_as_git_writes_them() {
        let sides = new_sides(b"M\ta\nA\t\"z\\\"q\\\\\\tr\\303\\251.bin\"\nR090\tx\ty\n");
        assert!(sides.sources);
        assert_eq!(
            sides.added,
            [b"z\"q\\\tr\xc3\xa9.bin".to_vec(), b"y".to_vec()]
        );
        assert!(!new_sides(b"A\ta\nM\tb\n").sources);
        assert_eq!(unquoted(b"plain\\name"), b"plain\\name");
        let drivers = filter_drivers(b"filter.lfs.clean\ngit-lfs clean\0filter.a.b.process\nx\0filter.off.clean\n\0filter.req.required\ntrue\0");
        let names = |set: &BTreeSet<Vec<u8>>| set.iter().map(|n| adr::show(n)).collect::<Vec<_>>();
        assert_eq!(names(&drivers), ["a.b", "lfs"]);
    }

    #[test]
    fn the_added_lines_are_the_new_side_of_each_hunk() {
        let diff =
            b"diff --git a/x b/x\n@@ -1,2 +3,2 @@ ctx\n+a\n@@ -9 +12 @@\n@@ -20,3 +30,0 @@\n";
        assert_eq!(added_lines(diff).unwrap(), BTreeSet::from([3, 4, 12]));
        assert_eq!(every_line(b"a\nb"), BTreeSet::from([1, 2]));
    }

    #[test]
    fn a_hunk_head_awk_reads_inexactly_is_not_decided() {
        for diff in [
            &b"@@ -1 +99999999999999999999 @@\n"[..],
            b"@@ -1 +9007199254740993 @@\n",
            b"@@ -1 +9007199254740992,5 @@\n",
        ] {
            let refusal = added_lines(diff).unwrap_err();
            assert!(
                refusal.to_string().ends_with("[sense/plain-rules:hunk]"),
                "{refusal}"
            );
        }
        assert_eq!(
            added_lines(b"@@ -1 +9007199254740990,2 @@\n").unwrap(),
            BTreeSet::from([9007199254740990, 9007199254740991])
        );
    }

    #[test]
    fn the_glossary_reads_items_as_avoid_terms_reads_them() {
        let glossary = "# G\n\n- **Node shape** — a form.\n  _Avoid:_ *shape* alone, self-edge in prose,\n  include\n  file, Größe.\n- **Pipeline** — what runs.\n  _Avoid:_ `pin`, ci/cd, -flag, .dot, 'quoted, and card; <x>.\n";
        let rows = String::from_utf8(avoid_terms(glossary.as_bytes())).unwrap();
        // A sub-list ends the list under _Avoid:_.
        let ticket = "- **Ticket** — work.\n  _Avoid:_ story,\n  - kept apart,\n    lanes.\n";
        assert_eq!(
            String::from_utf8(avoid_terms(ticket.as_bytes())).unwrap(),
            "T\tticket\nA\tstory\tTicket\t\n"
        );
        assert_eq!(
            rows,
            "T\tnode shape\nA\tshape\tNode shape\talone\nA\tself-edge\tNode shape\t\n\
             A\tinclude file\tNode shape\t\nA\tgröße\tNode shape\t\nT\tpipeline\n\
             A\tpin\tPipeline\t\nU\t8\tci/cd\tPipeline\nU\t8\t-flag\tPipeline\n\
             U\t8\t.dot\tPipeline\nU\t8\t'quoted\tPipeline\nA\tcard\tPipeline\t\n"
        );
    }

    #[test]
    fn an_identifier_of_a_known_category_standing_alone_is_blanked() {
        let categories: Vec<String> = ["NUC", "UI"].map(String::from).to_vec();
        // `NUC:` stands for `NUC-`, so that no reader of references reads one here.
        let id = |s: &str| s.replace("NUC:", "NUC-");
        let blank = |s: &str| String::from_utf8(unref(id(s).as_bytes(), &categories)).unwrap();
        assert_eq!(blank("see NUC:a-b."), format!("see {}.", " ".repeat(7)));
        assert_eq!(blank("xNUC:a-b"), id("xNUC:a-b"));
        assert_eq!(blank("NUC:a"), id("NUC:a"));
        assert_eq!(blank("UI-a-b-c-d-e-f"), "UI-a-b-c-d-e-f");
        // An identifier right after one that is no word of its own stays words.
        assert_eq!(blank("NUC:a-bNUC:c-d"), id("NUC:a-bNUC:c-d"));
        assert_eq!(blank("FIX-a-b"), "FIX-a-b");
    }

    #[test]
    fn require_fails_on_a_project_adr_and_marks_each_finding() {
        let adr = "# X\n\n## Decision\n\nIt should run.\n";
        let files = [
            file("docs/adr/FIX-x.md", adr, &[5]),
            file("docs/adr/NUC-x.md", adr, &[5]),
        ];
        let outcome = run(NEWEST, &files, b"", true);
        assert!(outcome.failed);
        assert_eq!(
            lines(&outcome.report)[1..],
            [
                "  - docs/adr/FIX-x.md:5: the soft modal verb \"should\" (fails) [rules/soft-modal:verb]",
                "  - docs/adr/NUC-x.md:5: the soft modal verb \"should\" [rules/soft-modal:verb]",
                "Plain rules sensor: 1 of them fail: a soft modal verb or an avoided word in a project ADR (NUC-documents-are-fixed §5).",
            ]
        );
        let outcome = run(NEWEST, &files, b"", false);
        assert!(!outcome.failed);
        assert_eq!(lines(&outcome.report).len(), 3);
    }

    /// From v0.13.0 a long sentence fails with `--require` in a project ADR proposed at the change,
    /// at its base, or at a commit of the range that touches it, read in that order until one has
    /// it proposed; before, and in a `NUC-` ADR or `AGENTS.md`, it is reported only.
    #[test]
    fn a_long_sentence_fails_in_a_project_adr_proposed_from_v0_13_0() {
        let long = "one two three four five six seven eight nine ten eleven twelve thirteen";
        let adr = |status: &str| {
            format!("# X\n\n- **Status:** {status}\n\n## Decision\n\n{long} {long}.\n")
        };
        let accepted = adr("🟢 accepted");
        let proposed = adr("🟡 proposed");
        let x = b"docs/adr/FIX-x.md".to_vec();
        let found = |release, text: &str, fake: &mut Fake| {
            let files = [
                file("docs/adr/FIX-x.md", text, &[7]),
                file("docs/adr/NUC-x.md", &proposed, &[7]),
                file("AGENTS.md", &format!("# A\n\n{long} {long}.\n"), &[3]),
            ];
            report(release, "a..b", &files, (b"", b""), true, fake).expect("decided")
        };
        // Proposed at the change: no question asked.
        let mut fake = Fake::default();
        let outcome = found(PROPOSED, &proposed, &mut fake);
        assert!(outcome.failed);
        assert_eq!(
            lines(&outcome.report)[1..],
            [
                "  - docs/adr/FIX-x.md:7: a sentence of 26 words (fails) [rules/long-sentence:words]",
                "  - docs/adr/NUC-x.md:7: a sentence of 26 words [rules/long-sentence:words]",
                "  - AGENTS.md:3: a sentence of 26 words [rules/long-sentence:words]",
                "Plain rules sensor: 1 of them fail: a soft modal verb or an avoided word in a project ADR, or a long sentence in a proposed one (NUC-documents-are-fixed §5).",
            ]
        );
        assert!(fake.asked.is_empty(), "{:?}", fake.asked);
        // Before v0.13.0, nothing is asked and nothing fails.
        let outcome = found(Version(0, 12, 3), &proposed, &mut fake);
        assert!(!outcome.failed);
        assert!(fake.asked.is_empty(), "{:?}", fake.asked);
        // Accepted at the change and proposed at the base.
        let mut fake = Fake::default();
        fake.texts
            .insert(("base".into(), x.clone()), proposed.clone().into_bytes());
        assert!(found(PROPOSED, &accepted, &mut fake).failed);
        assert_eq!(fake.asked, ["base:docs/adr/FIX-x.md"]);
        // Proposed at the second of three commits, the newest first: the oldest is not read.
        let mut fake = Fake::default();
        fake.commits
            .insert(x.clone(), vec!["c3".into(), "c2".into(), "c1".into()]);
        fake.texts
            .insert(("c3".into(), x.clone()), accepted.clone().into_bytes());
        fake.texts
            .insert(("c2".into(), x.clone()), proposed.clone().into_bytes());
        assert!(found(PROPOSED, &accepted, &mut fake).failed);
        assert_eq!(
            fake.asked,
            [
                "base:docs/adr/FIX-x.md",
                "commits docs/adr/FIX-x.md",
                "c3:docs/adr/FIX-x.md",
                "c2:docs/adr/FIX-x.md",
            ]
        );
        // Accepted everywhere: reported only.
        let mut fake = Fake::default();
        let outcome = found(PROPOSED, &accepted, &mut fake);
        assert!(!outcome.failed);
        assert_eq!(
            lines(&outcome.report)[1],
            "  - docs/adr/FIX-x.md:7: a sentence of 26 words [rules/long-sentence:words]"
        );
    }

    #[test]
    fn a_paragraph_is_held_so_that_an_italic_and_a_span_wrap() {
        let text = "# X\n\n## Decision\n\nSay *must\nshould* and `a\nmight` b.\n";
        let line = |nr, text: &str| Row::Line {
            nr,
            added: true,
            text: text.as_bytes().to_vec(),
        };
        // The paragraph is held: the italic and the span close on the next line, which they blank.
        let rows = Reader::default().read(&file("docs/adr/FIX-x.md", text, &[5, 6, 7]));
        assert_eq!(
            rows[1..],
            [line(5, "Say  "), line(6, "  and "), line(7, " b.")]
        );
    }

    #[test]
    fn a_long_sentence_counts_across_lines_and_ends_at_a_stop() {
        let long = "one two three four five six seven eight nine ten eleven twelve thirteen";
        let text = format!("# Agent Guide\n\n{long}\n{long}.\nShort.\n");
        let outcome = run(NEWEST, &[file("AGENTS.md", &text, &[4])], b"", false);
        assert_eq!(
            lines(&outcome.report)[1],
            "  - AGENTS.md:3: a sentence of 26 words [rules/long-sentence:words]"
        );
        // A token without a letter or a digit ends the sentence wherever it holds a stop.
        let text = format!("# Agent Guide\n\n{long} ).\n{long}\n");
        let outcome = run(NEWEST, &[file("AGENTS.md", &text, &[3, 4])], b"", false);
        assert_eq!(
            lines(&outcome.report).len(),
            1,
            "{:?}",
            lines(&outcome.report)
        );
    }

    #[test]
    fn a_link_target_ends_at_its_parenthesis_on_its_line() {
        assert_eq!(plain(b"see [x](y) end"), b"see [x] end");
        assert_eq!(plain(b"see [x](y\nz) end"), b"see [x](y\nz) end");
    }

    /// From v0.11.1 an ADR identifier of a category the index defines reads as one token, so that
    /// a soft modal verb in its slug counts for nothing; v0.11.0 reads its words.
    #[test]
    fn an_identifier_reads_as_one_token_from_tokens_on() {
        let text = "# Agent Guide\n\nSee FIX-could-be-it for it.\n";
        let files = [file("AGENTS.md", text, &[3])];
        let found = |release, categories: &[u8]| {
            let index = [b"## Categories\n\n".as_slice(), categories].concat();
            lines(&run(release, &files, &index, false).report)
        };
        let fix = b"- **FIX** - fixes.\n";
        assert_eq!(
            found(Version(0, 11, 0), fix)[1..],
            ["  - AGENTS.md:3: the soft modal verb \"could\" [rules/soft-modal:verb]"]
        );
        assert_eq!(found(TOKENS, fix).len(), 1);
        assert_eq!(found(NEWEST, fix).len(), 1);
        assert_eq!(found(NEWEST, b"").len(), 2);
    }
}
