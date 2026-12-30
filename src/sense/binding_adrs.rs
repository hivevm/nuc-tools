//! `nuc sense binding-adrs`: the ADRs in force whose *Applies to* names a path the change touches,
//! or a path named with `--path`, and with `--sections` what a session reads of the record, as the
//! template's `scripts/sensor-binding-adrs.sh` reports them, and the paths a
//! proposed ADR drops from the *Applies to* of an ADR it supersedes. The shell
//! resolves the change, lists its paths, and reads the ADRs as the change has them; the sensor
//! reads them as the bash's grep, awk, sed, and `[[ ]]` do, under `LC_ALL=C`. `--compact` and
//! `--adr <ID>` are `nuc`'s own, which no bash parity holds (API-binding-adrs-prints-compact).

use std::collections::{BTreeMap, BTreeSet};

use regex::bytes::Regex;

mod compact;

use super::{Refusal, Sensor};
use crate::adr;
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
    name: "binding-adrs",
    explain: "It reads the paths a change touches, or those named with `--path`, and the \
                  *Applies to* of the ADRs in force. It reports the ADRs that bind those paths, \
                  with `--sections` the parts of each a session reads, and the paths a proposed \
                  ADR drops from the *Applies to* of an ADR it supersedes.",
    decides: &[
        "NUC-decisions-are-proposed-then-accepted §5",
        "API-binding-adrs-prints-compact",
    ],
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &[
        "ref",
        "git",
        "file",
        "name",
        "filter",
        "submodule",
        super::DRIVER,
        super::ENVIRONMENT,
        super::HUNK,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// The label that opens each line of the report.
pub const LABEL: &str = "Binding ADRs sensor";

/// The directory of the record.
pub const DIR: &str = "docs/adr";

/// The form of the report: the bash's default, its `--sections`, or `nuc`'s own `--compact`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Default,
    Sections,
    Compact,
}

/// What the arguments ask for, as the bash reads them, and `nuc`'s own options.
#[derive(Debug, PartialEq, Eq)]
pub struct Args<'a> {
    pub form: Form,
    /// The ADRs named with `--adr`, in the order named; none but where `--adr` stands alone.
    pub adrs: Vec<&'a str>,
    /// The paths named with `--path`, a leading `./` cut; none where the change is a range.
    pub named: Vec<&'a str>,
    pub base: Option<&'a str>,
    pub head: Option<&'a str>,
}

/// The arguments as the bash reads them, or `None` where `nuc sense` refuses them: `--root`
/// wherever it stands, `--path` without a path, and what [`super::positional`] refuses, one rule
/// for every sensor that takes a base and a head. Beside `--path` the sensor reads no base or
/// head, and refuses one. `--compact` with `--sections` is refused, and so is `--adr` beside any
/// other argument but `--adr` (API-binding-adrs-prints-compact §1, §6).
pub fn parse<'a>(args: &[&'a str]) -> Option<Args<'a>> {
    let (mut sections, mut compact) = (false, false);
    let mut parsed = Args {
        form: Form::Default,
        adrs: Vec::new(),
        named: Vec::new(),
        base: None,
        head: None,
    };
    // `--root` is refused before the options are read, so that `--path --root` names no path, as
    // the bash refuses it as the value of `--path`.
    if args.contains(&"--root") {
        return None;
    }
    let mut rest = args;
    loop {
        match rest {
            ["--sections", tail @ ..] => {
                sections = true;
                rest = tail;
            }
            ["--compact", tail @ ..] => {
                compact = true;
                rest = tail;
            }
            ["--adr", id, tail @ ..] if !id.is_empty() && !id.starts_with('-') => {
                parsed.adrs.push(id);
                rest = tail;
            }
            ["--adr", ..] => return None,
            ["--path", path, tail @ ..] if !path.is_empty() => {
                parsed.named.push(path.strip_prefix("./").unwrap_or(path));
                rest = tail;
            }
            ["--path", ..] => return None,
            _ => break,
        }
    }
    parsed.form = match (sections, compact) {
        (true, true) => return None,
        (true, false) => Form::Sections,
        (false, true) => Form::Compact,
        (false, false) => Form::Default,
    };
    let alone = !sections && !compact && parsed.named.is_empty() && rest.is_empty();
    if !parsed.adrs.is_empty() && !alone {
        return None;
    }
    let most = if parsed.named.is_empty() { 2 } else { 0 };
    let positional = super::positional(rest, most)?;
    parsed.base = positional.first().copied();
    parsed.head = positional.get(1).copied();
    Some(parsed)
}

/// The paths the report reads.
#[derive(Debug)]
pub enum Listing {
    /// No base was given and there is no main to compare with.
    Nothing,
    /// The paths the change touches, as git lists them, sorted and unique; and its range.
    Changed { range: String, paths: Vec<Vec<u8>> },
    /// The paths named with `--path`, in the order given.
    Named(Vec<Vec<u8>>),
}

/// Of the lines `git ls-tree -r` lists under `docs/adr/` at a head,
/// `<mode> <type> <object><TAB><path>`, the paths `ADR_FILE_RE` matches, as git quotes them, so
/// that a name git quotes matches none; each with whether it is a regular file, of a mode
/// `100644` or `100755`, the one kind `git grep` reads at a commit.
pub fn listed_entries(ls_tree: &[u8]) -> Vec<(Vec<u8>, bool)> {
    bash::sed_lines(bash::substituted(ls_tree))
        .filter_map(|line| {
            let tab = line.iter().position(|&b| b == b'\t')?;
            let path = &line[tab + 1..];
            adr::is_listed_adr(path).then(|| (path.to_vec(), line.starts_with(b"100")))
        })
        .collect()
}

/// An ADR as the change has it: its path, `docs/adr/<name>`, its bytes as `cat` or `git show`
/// gives them, empty where they fail, and whether the bash's grep for the successors reads it: a
/// regular file, where a symbolic link at a commit is read as its target's path by `git show`
/// but skipped by `git grep`.
pub struct Adr {
    pub path: Vec<u8>,
    pub text: Vec<u8>,
    pub searched: bool,
}

/// The file at a path the change touches as `cat` or `git show` gives it, empty where they fail,
/// and `git diff -U0` of it, which the report reads for a file named with checks of its own.
pub struct Diffed {
    pub file: Vec<u8>,
    pub diff: Vec<u8>,
}

/// What the report reads of the record: the ADRs as the change has them; whether they are the
/// working tree's, the index as the change has
/// it, empty where it has none, and the file of each ADR [`superseded`] names, as `show` gives it.
#[derive(Default)]
pub struct Record {
    pub adrs: Vec<Adr>,
    pub worktree: bool,
    pub index: Vec<u8>,
    pub superseded: BTreeMap<Vec<u8>, Vec<u8>>,
}

/// Whether `xargs` may read the path otherwise than as one name: it holds a space, a tab, or a
/// newline, at which GNU `xargs` without `-0` splits, or a quote or a backslash, which it reads
/// as a quote or an escape.
fn splits_in_xargs(path: &[u8]) -> bool {
    path.iter()
        .any(|&b| matches!(b, b' ' | b'\t' | b'\n' | b'\'' | b'"' | b'\\'))
}

/// Refused where the ADRs are the working tree's and one is named so that
/// `xargs` may split it or stop at it: the bash lists the proposed successors by
/// `adr_list | xargs -r grep -l`, which then greps other names than the ADR's, or none after it.
pub fn refuse_split_names(record: &Record) -> Result<(), Refusal> {
    if !record.worktree {
        return Ok(());
    }
    match record.adrs.iter().find(|adr| splits_in_xargs(&adr.path)) {
        Some(adr) => Err(Refusal {
            sensor: SENSOR.name,
            reason: "name",
            message: format!(
                "'{}': an ADR whose name holds a space, a tab, a quote, or a backslash, which the bash's \
                 xargs reads otherwise than as one name",
                adr::show(&adr.path)
            ),
        }),
        None => Ok(()),
    }
}

/// The proposed successors among the ADRs, as `successors` finds them and `drops` keeps them: a
/// line of the file starts the item `- **Supersedes:**`, and the first status line names the ADR
/// proposed.
fn proposed_successors(record: &Record) -> impl Iterator<Item = (&Adr, Text<'_>)> {
    record
        .adrs
        .iter()
        .filter(|adr| adr.searched)
        .filter_map(|adr| {
            let text = Text::of(&adr.text);
            let successor = text
                .lines
                .iter()
                .any(|line| line.starts_with(b"- **Supersedes:**"));
            let proposed = text
                .field_line(b"Status")
                .is_some_and(|line| bash::contains(line, "🟡".as_bytes()));
            (successor && proposed).then_some((adr, text))
        })
}

/// The identifiers a proposed successor's *Supersedes* field cites, its continuation lines
/// included, as `adr_refs` reads them from `adr_field_block`, each once.
fn cited(text: &Text, categories: &[String]) -> Vec<Vec<u8>> {
    let block = adr::field_block(&text.lines, "Supersedes").join(&b'\n');
    let mut cited: Vec<Vec<u8>> = Vec::new();
    for id in adr::named_references(&block, categories) {
        if !cited.iter().any(|seen| seen == id) {
            cited.push(id.to_vec());
        }
    }
    cited
}

/// The file of each ADR a proposed successor supersedes, `docs/adr/<id>.md`, each once in the order
/// `drops` first reads it, which the shell reads for the report. Which files these are depends on
/// the ADRs and the index alone (API-sensors-ported-settings-read-inside).
pub fn superseded(record: &Record) -> Vec<Vec<u8>> {
    let categories = adr::categories(Some(&record.index));
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for (_, text) in proposed_successors(record) {
        for id in cited(&text, &categories) {
            let path = [b"docs/adr/".as_slice(), &id, b".md"].concat();
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    paths
}

/// The drops `drops` prints: each path of a predecessor's *Applies to* that its proposed successor
/// names neither itself nor by a directory above it, the path as the predecessor writes it. A
/// predecessor the shell did not read for [`superseded`] is refused, never read as empty.
fn drops(out: &mut Vec<u8>, record: &Record) -> Result<(), Refusal> {
    let categories = adr::categories(Some(&record.index));
    let mut lines: Vec<Vec<u8>> = Vec::new();
    for (adr, text) in proposed_successors(record) {
        let cited = cited(&text, &categories);
        if cited.is_empty() {
            continue;
        }
        let own: Vec<Vec<u8>> = bound_paths(text.field_line(b"Applies to").unwrap_or_default())
            .into_iter()
            .map(|bound| bound.path)
            .collect();
        for id in cited {
            let path = [b"docs/adr/".as_slice(), &id, b".md"].concat();
            let Some(file) = record.superseded.get(&path) else {
                return Err(Refusal {
                    sensor: SENSOR.name,
                    reason: "file",
                    message: format!(
                        "{}: a predecessor not read for the report",
                        adr::show(&path)
                    ),
                });
            };
            let predecessor = Text::of(file);
            let applies = predecessor.field_line(b"Applies to").unwrap_or_default();
            for bound in bound_paths(applies) {
                let mut p = bound.path;
                if p.is_empty() {
                    continue;
                }
                let named = own
                    .iter()
                    .any(|o| p == *o || p.starts_with(&[o.as_slice(), b"/"].concat()));
                if named {
                    continue;
                }
                if bash::contains(applies, &[b"`", p.as_slice(), b"/`"].concat()) {
                    p.push(b'/');
                }
                p.extend(" — in the Applies to of ".as_bytes());
                p.extend(&id);
                p.extend(b", not of its successor ");
                p.extend(adr::identifier(&adr.path));
                lines.push(p);
            }
        }
    }
    if lines.is_empty() {
        return Ok(());
    }
    out.extend(
        b"\nPaths a proposed ADR drops from the Applies to of an ADR it supersedes; judge each \
          drop:\n",
    );
    for line in &lines {
        out.extend(b"  - ");
        out.extend(line);
        out.push(b'\n');
    }
    Ok(())
}

/// The file and the diff of each path [`checked_paths`] names, by its path.
pub type Diffs = BTreeMap<Vec<u8>, Diffed>;

/// The paths the bash runs `checked` on, each once, in the order its loop over the ADRs first
/// reaches them: a changed path that an ADR in force binds by its checks, where no path of the
/// same *Applies to* without checks matched it first. Which paths these are depends on the record
/// and the paths alone, never on a diff, so the shell reads exactly these before the report
/// (API-sensors-ported-settings-read-inside). Named paths are read for no checks.
pub fn checked_paths(listing: &Listing, record: &Record) -> Vec<Vec<u8>> {
    let Listing::Changed { paths, .. } = listing else {
        return Vec::new();
    };
    let mut checked: Vec<Vec<u8>> = Vec::new();
    for adr in &record.adrs {
        let text = Text::of(&adr.text);
        if !text.in_force() {
            continue;
        }
        let applies = text.field_line(b"Applies to").unwrap_or_default();
        let bound = bound_paths(applies);
        for changed in paths {
            // The first bound path that matches decides whether `checked` runs: one without checks
            // binds and ends the search, one with checks reads the file's diff.
            if let Some(path) = bound.iter().find(|path| path.matches(changed, false))
                && path.checks.is_some()
                && !checked.contains(changed)
            {
                checked.push(changed.clone());
            }
        }
    }
    checked
}

/// The report, as the bash writes it on the standard output. `diffs` holds the file and the diff
/// of each path [`checked_paths`] names, which the shell read for it.
pub fn report(
    form: Form,
    listing: &Listing,
    record: &Record,
    diffs: &Diffs,
) -> Result<Vec<u8>, Refusal> {
    let end = |out: &mut Vec<u8>, files: &[&Adr]| -> Result<(), Refusal> {
        drops(out, record)?;
        finish(out, form, record, files);
        Ok(())
    };
    let mut out = Vec::new();
    let (paths, range, verb, named): (&[Vec<u8>], &str, &str, bool) = match listing {
        Listing::Nothing => {
            out.extend(super::change::nothing_to_compare(LABEL));
            end(&mut out, &[])?;
            return Ok(out);
        }
        Listing::Changed { range, paths } => (paths, range, "changed", false),
        Listing::Named(paths) => (paths, "named paths", "named", true),
    };
    if paths.is_empty() {
        out.extend(
            format!(
                "{LABEL} ({range}): nothing to compare — no path changed. Name the paths the work \
                 will touch with --path.\n"
            )
            .bytes(),
        );
        end(&mut out, &[])?;
        return Ok(out);
    }
    let (found, files) = bind(&record.adrs, paths, named, diffs)?;
    let (hint, hint_list) = if form != Form::Default {
        (
            "The ADRs whose Applies to is prose follow below.",
            "the ADRs whose Applies to is prose, below:",
        )
    } else {
        (
            "Read the index for the ADRs whose Applies to is prose.",
            "the index for the ADRs whose Applies to is prose:",
        )
    };
    let count = paths.len();
    if found.is_empty() {
        out.extend(
            format!(
                "{LABEL} ({range}): {count} path(s) {verb}; no ADR in force names one of them. \
                 {hint}\n"
            )
            .bytes(),
        );
    } else {
        out.extend(
            format!(
                "{LABEL} ({range}): {count} path(s) {verb}; {} ADR(s) in force name one of them. \
                 Read these, and {hint_list}\n",
                found.len()
            )
            .bytes(),
        );
        for line in &found {
            out.extend(b"  - ");
            out.extend(line);
            out.push(b'\n');
        }
    }
    end(&mut out, &files)?;
    Ok(out)
}

/// The line of each ADR in force that binds a path, and the ADR, as the bash's loop over the ADRs
/// finds them.
fn bind<'r>(
    adrs: &'r [Adr],
    paths: &[Vec<u8>],
    named: bool,
    diffs: &Diffs,
) -> Result<(Vec<Vec<u8>>, Vec<&'r Adr>), Refusal> {
    let mut touched: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
    let mut found = Vec::new();
    let mut files = Vec::new();
    for adr in adrs {
        let text = Text::of(&adr.text);
        if !text.in_force() {
            continue;
        }
        let applies = text.field_line(b"Applies to").unwrap_or_default();
        let bound = bound_paths(applies);
        if bound.is_empty() {
            continue;
        }
        let mut hits: Vec<&[u8]> = Vec::new();
        for changed in paths {
            for path in &bound {
                if !path.matches(changed, named) {
                    continue;
                }
                let Some(checks) = path.checks.as_deref().filter(|_| !named) else {
                    hits.push(changed);
                    break;
                };
                if !touched.contains_key(changed) {
                    let got = diffs
                        .get(changed)
                        .expect("the shell read every path checked_paths names");
                    touched.insert(changed.clone(), held_in_hunks(got)?);
                }
                if in_checks(&touched[changed], checks) {
                    hits.push(changed);
                    break;
                }
            }
        }
        if hits.is_empty() {
            continue;
        }
        let mut line = adr::identifier(&adr.path);
        line.extend(b" (");
        line.extend(&adr.path);
        line.extend(") — ".as_bytes());
        line.extend(hits.iter().take(3).copied().collect::<Vec<_>>().join(&b' '));
        if hits.len() > 3 {
            line.extend(format!(", and {} more", hits.len() - 3).bytes());
        }
        found.push(line);
        files.push(adr);
    }
    Ok((found, files))
}

/// What `finish` prints for `--sections`: the prose of the ADRs in force not listed, and of each
/// ADR listed its header and the sections `ADR_RULE_SECTIONS` names. `--compact` prints the title
/// of an ADR of prose, each ADR listed as [`compact::print`] has it, and a last line that names
/// `--adr` (API-binding-adrs-prints-compact §2-§5).
fn finish(out: &mut Vec<u8>, form: Form, record: &Record, files: &[&Adr]) {
    if form == Form::Default {
        return;
    }
    let compact = form == Form::Compact;
    let (rows, prose) = prose_rows(record, files, compact);
    out.push(b'\n');
    if rows == 0 {
        out.extend(
            b"No ADR in force found in docs/adr/; read the index for the ADRs whose Applies to is \
              prose.\n",
        );
    } else if prose.is_empty() {
        out.extend(
            b"Every other ADR in force names paths alone, and none of them names one of the \
              work.\n",
        );
    } else {
        out.extend(
            b"The ADRs in force no path above decides, by their Applies to; match the prose \
              against the work:\n",
        );
        for row in &prose {
            out.extend(b"  - ");
            out.extend(row);
            out.push(b'\n');
        }
    }
    for adr in files {
        if compact {
            compact::print(out, adr);
        } else {
            print_sections(out, adr);
        }
    }
    if compact {
        out.extend(compact::LAST);
    }
}

/// What `--adr` prints of the ADRs named, in the order named: of each what `--sections` prints of
/// an ADR listed (API-binding-adrs-prints-compact §6).
pub fn named_sections(adrs: &[Adr]) -> Vec<u8> {
    let mut out = Vec::new();
    for adr in adrs {
        print_sections(&mut out, adr);
    }
    out
}

/// How many ADRs in force `finish` counts, and the prose of each it prints, read from the ADRs'
/// files; an ADR listed left out. Prose is what [`has_prose`] finds; `compact`, the row is the
/// ADR's title.
fn prose_rows(record: &Record, files: &[&Adr], compact: bool) -> (usize, Vec<Vec<u8>>) {
    let mut rows = 0;
    let mut prose: Vec<Vec<u8>> = Vec::new();
    let mut listed = b" ".to_vec();
    listed.extend(
        files
            .iter()
            .map(|adr| adr.path.as_slice())
            .collect::<Vec<_>>()
            .join(&b' '),
    );
    listed.push(b' ');
    for adr in &record.adrs {
        let text = Text::of(&adr.text);
        if !text.in_force() {
            continue;
        }
        rows += 1;
        if bash::contains(&listed, &[b" ", adr.path.as_slice(), b" "].concat()) {
            continue;
        }
        let applies = adr::applies_value(text.field_line(b"Applies to").unwrap_or_default());
        if has_prose(applies) && compact {
            prose.push(compact::prose_row(adr));
        } else if has_prose(applies) {
            let mut row = adr::identifier(&adr.path);
            row.extend(b": ");
            row.extend(applies);
            prose.push(row);
        }
    }
    (rows, prose)
}

/// Of an ADR listed, its banner, its header, and the sections `ADR_RULE_SECTIONS` names.
fn print_sections(out: &mut Vec<u8>, adr: &Adr) {
    let text = Text::of(&adr.text);
    out.extend(b"\n=== ");
    out.extend(adr::identifier(&adr.path));
    out.extend(b" (");
    out.extend(&adr.path);
    out.extend(b"): the header, the Decision, and the Enforcement ===\n");
    for line in &text.lines {
        if line.starts_with(b"## ") {
            break;
        }
        out.extend(*line);
        out.push(b'\n');
    }
    for (at, part) in ["Decision", "Enforcement"].into_iter().enumerate() {
        if at > 0 {
            out.push(b'\n');
        }
        for line in adr::section(text.stream(), part) {
            out.extend(line);
            out.push(b'\n');
        }
    }
}

/// An ADR's text as `text="$(show "$file")"` holds it and `<<< "$text"` hands it on: its newlines
/// at the end dropped, and one added.
struct Text<'a> {
    stream: Vec<u8>,
    lines: Vec<&'a [u8]>,
}

impl<'a> Text<'a> {
    fn of(bytes: &'a [u8]) -> Self {
        let kept = bash::substituted(bytes);
        let mut stream = kept.to_vec();
        stream.push(b'\n');
        Self {
            stream,
            lines: kept.split(|&b| b == b'\n').collect(),
        }
    }

    fn stream(&self) -> &[u8] {
        &self.stream
    }

    /// The first line `grep -m1 -E "^- [*][*]<field>:[*][*]"` finds.
    fn field_line(&self, field: &[u8]) -> Option<&'a [u8]> {
        let opening = [b"- **".as_slice(), field, b":**"].concat();
        self.lines
            .iter()
            .find(|line| line.starts_with(&opening))
            .copied()
    }

    /// Whether the status line names the ADR accepted or proposed, by its emoji.
    fn in_force(&self) -> bool {
        self.field_line(b"Status").is_some_and(adr::names_in_force)
    }
}

/// Whether an *Applies to* holds a word outside its code spans and the separators of a list, as
/// `has_prose` reads it: each code span, from a backtick to the next, and each comma become a
/// space, and a word `read -a` splits off at a space, a tab, or a newline is neither `and` nor
/// `or`.
fn has_prose(applies: &[u8]) -> bool {
    let mut plain = Vec::new();
    let mut i = 0;
    while i < applies.len() {
        if applies[i] == b'`'
            && let Some(len) = applies[i + 1..].iter().position(|&b| b == b'`')
        {
            plain.push(b' ');
            i += len + 2;
            continue;
        }
        plain.push(if applies[i] == b',' { b' ' } else { applies[i] });
        i += 1;
    }
    plain
        .split(|&b| matches!(b, b' ' | b'\t' | b'\n'))
        .filter(|word| !word.is_empty())
        .any(|word| word != b"and" && word != b"or")
}

/// A path an *Applies to* names, with the directory of its module's children, and the checks of
/// the file it is named with, their rule keys, each a word as `for n in $1` splits them; none where
/// it binds the whole file.
struct Bound {
    path: Vec<u8>,
    dir: Vec<u8>,
    checks: Option<Vec<Vec<u8>>>,
}

impl Bound {
    /// Whether the changed or named path lies at or under the path, under the directory of its
    /// module's children, or, named, above it.
    fn matches(&self, changed: &[u8], named: bool) -> bool {
        let p = &self.path;
        let under = |prefix: &[u8], path: &[u8]| path.starts_with(prefix);
        let mut slashed = p.clone();
        slashed.push(b'/');
        if changed == p.as_slice() || under(&slashed, changed) {
            return true;
        }
        if !self.dir.is_empty() && under(&self.dir, changed) {
            return true;
        }
        if named {
            let mut above = changed.strip_suffix(b"/").unwrap_or(changed).to_vec();
            above.push(b'/');
            return under(&above, p);
        }
        false
    }
}

/// The paths the *Applies to* line names, as the bash reads them.
fn bound_paths(applies: &[u8]) -> Vec<Bound> {
    adr::rule_path_bytes(applies)
        .into_iter()
        .map(|(path, rules)| {
            // printf '%s\t%s\n' "${p%/}" "$rules" read back by `IFS=$'\t' read -r p rules`.
            let printed = [path.as_slice(), b"\t", &rules.join(&b' ')].concat();
            let (path, rules) = bash::read_tab_pair(&printed);
            Bound {
                dir: module_dir(&path),
                checks: (!rules.is_empty()).then(|| words(&rules)),
                path,
            }
        })
        .collect()
}

/// The words of the keys as `for n in $1` splits them with the default IFS.
fn words(keys: &[u8]) -> Vec<Vec<u8>> {
    keys.split(|&b| b == b' ' || b == b'\t' || b == b'\n')
        .filter(|word| !word.is_empty())
        .map(<[u8]>::to_vec)
        .collect()
}

/// The extension whose files lay out a module's children in the directory of the file's name, and
/// the names of that extension that do not, as `module_dir` lists them.
const MODULE_EXTENSION: &[u8] = b"rs";
const NOT_MODULE_DIRS: [&[u8]; 4] = [b"lib.rs", b"main.rs", b"mod.rs", b"build.rs"];

/// The directory that holds the children of the module in the file, with its trailing slash, as
/// `module_dir` finds it; empty for a path that names none.
fn module_dir(path: &[u8]) -> Vec<u8> {
    let name = adr::file_name(path);
    // `?*.*`: a dot after the first byte.
    if name.len() < 2 || !name[1..].contains(&b'.') {
        return Vec::new();
    }
    let dot = name.iter().rposition(|&b| b == b'.').expect("a dot");
    if &name[dot + 1..] != MODULE_EXTENSION || NOT_MODULE_DIRS.contains(&name) {
        return Vec::new();
    }
    let at = path.iter().rposition(|&b| b == b'.').expect("a dot");
    let mut dir = path[..at].to_vec();
    dir.push(b'/');
    dir
}

/// What `checked` reads of a file the change touches: the string its awk prints of the checks
/// that hold the lines of each hunk and the lines on either side, ` <held> <held> … `, where a line
/// outside every check is `all`; ` ` where the diff has no hunk.
fn held_in_hunks(diffed: &Diffed) -> Result<Vec<u8>, Refusal> {
    let held = held(&diffed.file);
    let overflow = super::hunk_refusal(SENSOR.name);
    let mut touched: BTreeSet<&[u8]> = BTreeSet::new();
    for line in bash::sed_lines(&diffed.diff) {
        let Some((start, count)) = bash::hunk_new_side(line).map_err(&overflow)? else {
            continue;
        };
        // A bound one past the largest number awk computes of the two, `start - 1 + count + 1`:
        // kept within what awk holds exactly, one value early at worst.
        bash::awk_sum(&[start, count, 1]).map_err(&overflow)?;
        let (start, count) = (start as i64, count as i64);
        let first = start - i64::from(count > 0);
        let last = first + count + 1;
        // Each line of the range; one outside the file holds no check.
        let within = |i: i64| i >= 1 && i <= held.len() as i64;
        if !within(first) || !within(last) {
            touched.insert(b"all");
        }
        let from = first.max(1);
        let to = last.min(held.len() as i64);
        for i in from..=to {
            let line = held[(i - 1) as usize].as_slice();
            touched.insert(if awk_true(line) { line } else { b"all" });
        }
    }
    // `o = o " " k` for each key, then `print o " "`.
    let mut out = b" ".to_vec();
    for key in touched {
        out.extend(key);
        out.push(b' ');
    }
    Ok(out)
}

/// Whether awk reads the line `held` printed as true: a line of digits as its number, any other
/// line as a string, which is true unless empty.
fn awk_true(line: &[u8]) -> bool {
    if line.is_empty() {
        return false;
    }
    if line.iter().all(u8::is_ascii_digit) {
        return line.iter().any(|&b| b != b'0');
    }
    true
}

/// Of each line of the file, and one more, what `held` prints: the rule key of the check whose
/// function holds it and the old keys its item carries in the header; empty outside.
fn held(file: &[u8]) -> Vec<Vec<u8>> {
    let item = regex!(r"(?-u)^#   [a-z]+/[a-z0-9-]+ \(was: [^)]+\)$");
    let check = regex!(r"(?-u)^check_[a-z_]+\(\) \{  # [a-z]+/[a-z0-9-]+$");
    let mut out = Vec::new();
    let mut header = true;
    let mut old: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
    let mut n: Vec<u8> = Vec::new();
    for line in bash::awk_lines(file) {
        if line.starts_with(b"set ") {
            header = false;
        }
        if header && item.is_match(line) {
            let rest = &line[b"#   ".len()..];
            let after = bash::find(rest, b" (was: ").expect("the item matched") + 7;
            let keys: Vec<u8> = rest[after..rest.len() - 1]
                .iter()
                .copied()
                .filter(|&b| b != b',')
                .collect();
            let fields = bash::awk_fields(line);
            let mut value = b" ".to_vec();
            value.extend(keys);
            old.insert(fields[1].to_vec(), value);
        }
        if check.is_match(line) {
            n = bash::awk_fields(line).last().expect("a field").to_vec();
        }
        let mut printed = n.clone();
        printed.extend(old.get(&n).map(Vec::as_slice).unwrap_or_default());
        out.push(printed);
        if line.starts_with(b"}") {
            n.clear();
        }
    }
    out.push(Vec::new());
    out
}

/// Whether `checked` finds the change in one of the checks: a hunk in the function of a check
/// whose key is among them, or outside every check, or no hunk at all.
fn in_checks(touched: &[u8], checks: &[Vec<u8>]) -> bool {
    touched == b" "
        || checks
            .iter()
            .map(Vec::as_slice)
            .chain([&b"all"[..]])
            .any(|word| bash::contains(touched, &[b" ", word, b" "].concat()))
}

/// The refusal of a path the sensor reads that holds a NUL byte, which the bash's command
/// substitution drops and awk does not read as the other bytes (Q-1).
pub fn with_nul(path: &str) -> Refusal {
    Refusal {
        sensor: SENSOR.name,
        reason: "file",
        message: format!("{path}: a NUL byte, which the bash does not read as the other bytes"),
    }
}

#[cfg(test)]
mod tests;
