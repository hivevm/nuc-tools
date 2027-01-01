//! `nuc remap`: the port of `.agents/skills/normalize/remap.sh` of template release v0.17.0, with
//! its contract (API-remap-moves-accepted-citations). The core reads the arguments, judges the
//! map, and rewrites the bytes of one file as the script's awk program rewrites them; the shell
//! reads the map and the files, writes what changed, and prints.
//!
//! The script's awk runs under `LC_ALL=C`, so every reading here is of bytes: the clause sign `§`
//! is the two bytes of its UTF-8, and a byte no character encodes passes through as it was.

use std::collections::{HashMap, HashSet};

use crate::adr;
use crate::bash::{awk_fields, awk_lines, contains, find, read_pair};

/// The clause sign as the bytes of its UTF-8.
const SIGN: &[u8] = "§".as_bytes();

/// The line of the script that every refusal and every list of its own starts with.
pub const PREFIX: &str = "remap: ";

/// The line before the references left for the hand, on the standard error.
pub const LEFT_HEADING: &str = "remap: references left to rewrite by hand:";

/// The line before the citations of a section of an ADR moved whole, on the standard error.
pub const SECTIONS_HEADING: &str = "remap: citations of a section to read:";

/// The sections of an ADR without a number: the name of each heading of `docs/adr/template.md`
/// as a line reads it, and its anchor (API-remap-lists-what-it-leaves §3, §4).
const SECTIONS: [(&str, &str); 7] = [
    ("Context", "context"),
    ("Decision", "decision"),
    ("Latitude", "latitude"),
    ("Alternatives considered", "alternatives-considered"),
    ("Sources", "sources--prior-art"),
    ("Consequences", "consequences"),
    ("Enforcement", "enforcement"),
];

/// The arguments of a run, as the script's loop reads them.
#[derive(Debug, PartialEq, Eq)]
pub struct Arguments<'a> {
    /// `--check`, wherever it stands.
    pub check: bool,
    /// The map, empty where none is named: the shell refuses it as no map file.
    pub map: &'a str,
    /// The repository `--repo` names, which the script does not read.
    pub repo: Option<&'a str>,
}

/// The arguments read in order, or the refusal of the first the script refuses: an option it does
/// not read, or a second map. `--repo` takes the argument after it, once.
pub fn arguments<'a>(args: &[&'a str]) -> Result<Arguments<'a>, String> {
    let mut read = Arguments {
        check: false,
        map: "",
        repo: None,
    };
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        if arg == "--check" {
            read.check = true;
        } else if arg == "--repo" && read.repo.is_none() {
            match rest.next() {
                Some(&repo) => read.repo = Some(repo),
                None => return Err(format!("{PREFIX}unknown argument '{arg}'")),
            }
        } else if arg.starts_with('-') {
            return Err(format!("{PREFIX}unknown argument '{arg}'"));
        } else if !read.map.is_empty() {
            return Err(format!("{PREFIX}one map file only, not also '{arg}'"));
        } else {
            read.map = arg;
        }
    }
    Ok(read)
}

/// The refusal of a map path that names no file.
pub fn no_map(map: &str) -> String {
    format!("{PREFIX}'{map}' is no map file")
}

/// The refusal outside a git working tree.
pub const OUTSIDE: &str = "remap: not inside a git repository";

/// A judged map: what each old identifier, clause, or criterion maps to, its targets joined by
/// one space as the script's awk joins its fields.
#[derive(Debug, Default)]
pub struct Map {
    adr: HashMap<Vec<u8>, Vec<u8>>,
    crit: HashMap<Vec<u8>, Vec<u8>>,
    /// The old identifiers and clauses that also move under `docs/adr/`, in an accepted project
    /// ADR and its row of the index: each of the category `NUC-` whose every new identifier has
    /// its file in the tree.
    held: HashSet<Vec<u8>>,
    /// The old identifiers and clauses left for the hand in every file: each of the category
    /// `NUC-` whose one new identifier has no file in the tree (API-remap-lists-what-it-leaves §4).
    lacking: HashSet<Vec<u8>>,
    /// The identifiers of the accepted project ADRs, in whose files and rows of the index the
    /// held lines move.
    accepted: HashSet<Vec<u8>>,
    /// The sections a section line marks, each `<ID>#<anchor>`: their citations stay
    /// (API-remap-lists-what-it-leaves §3).
    marked: HashSet<Vec<u8>>,
}

impl Map {
    /// The map with the lines that move under `docs/adr/` too, and those that move nowhere: each
    /// whose old identifier is of the category `NUC-` is held where `has_file` finds every new
    /// identifier as `docs/adr/<ID>.md`, and lacking where it finds not its one new identifier
    /// (API-remap-lists-what-it-leaves §4). A line `-` names no new one, and a split is left
    /// already.
    #[must_use]
    pub fn holding(mut self, has_file: impl Fn(&[u8]) -> bool) -> Self {
        for (old, new) in &self.adr {
            if !old.starts_with(b"NUC-") {
                continue;
            }
            let targets = awk_fields(new);
            let moved = |target: &&[u8]| {
                *target == b"-" || has_file(&[b"docs/adr/", word(target), b".md"].concat())
            };
            if targets.iter().all(moved) {
                self.held.insert(old.clone());
            } else if targets.len() == 1 {
                self.lacking.insert(old.clone());
            }
        }
        self
    }

    /// What the old identifier or clause maps to in a file or row where `adr` lets lines move, and
    /// whether its new file is lacking. A lacking line is read wherever the line would otherwise
    /// move, to be listed as left (API-remap-lists-what-it-leaves §4).
    fn lookup(&self, old: &[u8], adr: Adr) -> Option<(&Vec<u8>, bool)> {
        let lacking = self.lacking.contains(old);
        self.adr
            .get(old)
            .filter(|_| adr == Adr::All || lacking || self.held.contains(old))
            .map(|to| (to, lacking))
    }

    /// Whether a section line marks the section of the ADR by its anchor.
    fn marks(&self, id: &[u8], anchor: &str) -> bool {
        self.marked
            .contains(&[id, b"#", anchor.as_bytes()].concat())
    }

    /// The map with the identifiers of the accepted project ADRs, in whose files and rows of the
    /// index the held lines move (API-remap-moves-accepted-citations §4).
    #[must_use]
    pub fn accepting(mut self, accepted: HashSet<Vec<u8>>) -> Self {
        self.accepted = accepted;
        self
    }
}

/// The identifier of the project ADR at the path, where its text names it accepted: a file
/// directly in `docs/adr/` named by category, outside the base, whose status is accepted.
pub fn accepted_adr(path: &[u8], bytes: &[u8]) -> Option<Vec<u8>> {
    let name = path.strip_prefix(b"docs/adr/")?;
    let status = adr::named_header(bytes, None);
    (adr::is_listed_adr(path)
        && !name.starts_with(b"NUC-")
        && adr::names_accepted(status.field("Status").unwrap_or(b"")))
    .then(|| adr::identifier(path))
}

/// The identifier a row of the index names, `| [<ID>](`, where the line is one.
fn row_identifier(line: &[u8]) -> Option<&[u8]> {
    let rest = line.strip_prefix(b"| [")?;
    let end = find(rest, b"](")?;
    Some(&rest[..end])
}

/// Whether the bytes are a criterion, `^[GQ]-[0-9]+$`.
fn is_criterion(word: &[u8]) -> bool {
    matches!(word, [b'G' | b'Q', b'-', digits @ ..] if !digits.is_empty() && digits.iter().all(u8::is_ascii_digit))
}

/// Whether the bytes start as a criterion does for the awk program, `^[GQ]-`.
fn starts_as_criterion(word: &[u8]) -> bool {
    matches!(word, [b'G' | b'Q', b'-', ..])
}

/// Whether the bytes are an identifier or a clause, the script's `^ID(§[0-9]+)?$` with the
/// identifier `[A-Z]{2,5}-[a-z0-9]+(-[a-z0-9]+){1,4}`.
fn is_identifier_or_clause(word: &[u8]) -> bool {
    let (id, clause) = match find(word, SIGN) {
        Some(at) => (&word[..at], Some(&word[at + SIGN.len()..])),
        None => (word, None),
    };
    if let Some(clause) = clause
        && (clause.is_empty() || !clause.iter().all(u8::is_ascii_digit))
    {
        return false;
    }
    let category = id.iter().take_while(|b| b.is_ascii_uppercase()).count();
    if !(2..=5).contains(&category) || id.get(category) != Some(&b'-') {
        return false;
    }
    let parts: Vec<&[u8]> = id[category + 1..].split(|&b| b == b'-').collect();
    (2..=5).contains(&parts.len())
        && parts.iter().all(|part| {
            !part.is_empty()
                && part
                    .iter()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Whether the bytes hold the clause sign, as the script's `*§*`.
fn has_sign(word: &[u8]) -> bool {
    contains(word, SIGN)
}

/// The identifier of a target, without its clause: the bytes before the first clause sign.
fn word(target: &[u8]) -> &[u8] {
    find(target, SIGN).map_or(target, |at| &target[..at])
}

/// The identifier and the anchor of a section line's old field, `<CAT>-<slug>#<section>`, where
/// the bytes before the first `#` are an identifier without a clause.
fn section_of(old: &[u8]) -> Option<(&[u8], &[u8])> {
    let at = old.iter().position(|&b| b == b'#')?;
    let id = &old[..at];
    (is_identifier_or_clause(id) && !has_sign(id)).then(|| (id, &old[at + 1..]))
}

/// The refusal of a section line by its anchor and its new field, where either is not one a
/// section line takes (API-remap-lists-what-it-leaves §3).
fn section_line(old: &[u8], anchor: &[u8], new: &[u8]) -> Result<(), Vec<u8>> {
    if !SECTIONS.iter().any(|(_, a)| a.as_bytes() == anchor) {
        Err(refusal(&[b"'", anchor, b"' is no section of an ADR"]))
    } else if new != b"-" {
        Err(refusal(&[
            b"'",
            old,
            b"' maps a section, which only '-' follows",
        ]))
    } else {
        Ok(())
    }
}

/// Whether a line's new field moves an ADR whole: one identifier, no `-` and no split.
fn moves_whole(to: &[u8]) -> bool {
    to != b"-" && !to.contains(&b' ')
}

/// The line of a refusal from its parts, each the bytes the script prints, so that a byte no
/// character encodes passes through as it was.
fn refusal(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// The map judged as the script judges it before it touches a file: every bad line one refusal
/// `remap: map line <n>: <why>`, then each section line whose ADR no line moves whole, then each
/// successor that is itself mapped, then a map without a line to apply. The lines are read as
/// `while IFS= read -r line || [[ -n $line ]]` reads them.
pub fn read_map(bytes: &[u8]) -> Result<Map, Vec<Vec<u8>>> {
    let mut errors = Vec::new();
    let mut seen: Vec<Vec<u8>> = Vec::new();
    let mut olds: Vec<Vec<u8>> = Vec::new();
    let mut news: Vec<Vec<u8>> = Vec::new();
    // Each section line read: its number, its identifier, and its old field.
    let mut sections: Vec<(usize, Vec<u8>, Vec<u8>)> = Vec::new();
    let mut map = Map::default();
    for (n, line) in awk_lines(bytes).into_iter().enumerate() {
        let n = n + 1;
        let head = format!("{PREFIX}map line {n}: ");
        let mut err = |why: &[u8]| errors.push(refusal(&[head.as_bytes(), why]));
        let line: Vec<u8> = line.iter().copied().filter(|&b| b != 0).collect();
        let lead = line
            .iter()
            .position(|&b| !crate::bash::is_space(b))
            .unwrap_or(line.len());
        if lead == line.len() || line[lead] == b'#' {
            continue;
        }
        // A field that starts with `#` ends the line: the rest is a comment.
        let end = (lead..line.len())
            .find(|&at| line[at] == b'#' && matches!(line[at - 1], b' ' | b'\t' | b'\n'))
            .unwrap_or(line.len());
        let (old, new) = read_pair(&line[..end]);
        let targets = awk_fields(&new);
        if targets.is_empty() {
            err(b"expected 'OLD NEW'");
            continue;
        }
        if let Some((id, anchor)) = section_of(&old) {
            match section_line(&old, anchor, &new) {
                Ok(()) => {
                    sections.push((n, id.to_vec(), old.clone()));
                    map.marked.insert(old.clone());
                }
                Err(why) => err(&why),
            }
        } else if is_criterion(&old) {
            let single = targets.len() == 1
                && (new == b"-" || (is_criterion(&new) && new.first() == old.first()));
            if !single {
                err(&refusal(&[
                    b"'",
                    &new,
                    b"' is no single '",
                    &old[..1],
                    b"-n' and no '-'",
                ]));
            }
            map.crit.insert(old.clone(), targets.join(&b' '));
        } else if is_identifier_or_clause(&old) {
            if new != b"-" {
                for target in &targets {
                    if !is_identifier_or_clause(target) {
                        err(&refusal(&[b"'", target, b"' is no identifier and no '-'"]));
                        continue;
                    }
                    if has_sign(target) && (!has_sign(&old) || targets.len() > 1) {
                        err(&refusal(&[
                            b"'",
                            target,
                            b"' is a clause, which only a clause maps to, and alone",
                        ]));
                    }
                    news.push(target.to_vec());
                }
            }
            if has_sign(&old) && targets.len() > 1 {
                err(b"a clause maps to one clause or to '-'");
            }
            if !olds.contains(&old) {
                olds.push(old.clone());
            }
            map.adr.insert(old.clone(), targets.join(&b' '));
        } else {
            err(&refusal(&[
                b"'",
                &old,
                b"' is no identifier, clause, or criterion",
            ]));
            continue;
        }
        if seen.contains(&old) {
            err(&refusal(&[&old, b" is mapped twice"]));
        }
        seen.push(old);
    }
    errors.extend(unmoved_sections(&map.adr, &sections));
    errors.extend(chained(&news, &olds));
    if !errors.is_empty() {
        return Err(errors);
    }
    if seen.is_empty() {
        return Err(vec![refusal(&[PREFIX.as_bytes(), b"the map is empty"])]);
    }
    Ok(map)
}

/// The refusal of each section line, by its number, identifier, and old field, whose ADR no line
/// of the map moves whole to one identifier (API-remap-lists-what-it-leaves §3).
fn unmoved_sections(
    adr: &HashMap<Vec<u8>, Vec<u8>>,
    sections: &[(usize, Vec<u8>, Vec<u8>)],
) -> Vec<Vec<u8>> {
    sections
        .iter()
        .filter(|(_, id, _)| !adr.get(id).is_some_and(|to| moves_whole(to)))
        .map(|(n, _, old)| {
            refusal(&[
                format!("{PREFIX}map line {n}: '").as_bytes(),
                old,
                b"' marks a section of an ADR no line moves whole",
            ])
        })
        .collect()
}

/// The refusal of each successor that is itself mapped, whole or by a clause, which would move
/// again on the next run.
fn chained(news: &[Vec<u8>], olds: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut errors = Vec::new();
    for t in news {
        for o in olds {
            if t == o || word(t) == o.as_slice() || (!has_sign(t) && word(o) == t.as_slice()) {
                errors.push(refusal(&[
                    PREFIX.as_bytes(),
                    b"map line ?: ",
                    t,
                    b" is mapped and is a successor: an identifier is never used twice, so a map has no chain or cycle",
                ]));
            }
        }
    }
    errors
}

/// Which ADR identifiers and clauses a file may have rewritten, by its path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adr {
    /// Every line of the map: a file outside `docs/adr/`.
    All,
    /// The lines the map holds under `docs/adr/`: an accepted project ADR, and its row of the
    /// index.
    Held,
    /// None: every other file and row under `docs/adr/`.
    None,
}

/// Where a file stands, by its path, for the ADR identifiers and clauses it may have rewritten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// Outside `docs/adr/`.
    Outside,
    /// The base, each `docs/adr/NUC-*.md` and `docs/adr/NUC.blobs`.
    Base,
    /// The index, `docs/adr/README.md`.
    Index,
    /// Any other file under `docs/adr/`, an ADR of the project among them.
    Record,
}

impl Place {
    fn of(path: &[u8]) -> Self {
        match path.strip_prefix(b"docs/adr/") {
            None => Self::Outside,
            Some(b"NUC.blobs") => Self::Base,
            Some(b"README.md") => Self::Index,
            Some(name)
                if name.starts_with(b"NUC-") && name.ends_with(b".md") && !name.contains(&b'/') =>
            {
                Self::Base
            }
            Some(_) => Self::Record,
        }
    }
}

/// Which kinds of reference a line may have rewritten, by its file and, in the index, its row.
#[derive(Clone, Copy, Debug)]
pub struct Kinds {
    /// ADR identifiers and clauses: all outside `docs/adr/`, the held ones in an accepted project
    /// ADR and its row of the index, none elsewhere under `docs/adr/`.
    pub adr: Adr,
    /// Criteria: neither in `docs/SPECIFICATION.md` nor in the base.
    pub crit: bool,
    /// Criteria on every line, not only on a marker line: in Markdown.
    pub all_crit: bool,
}

/// A file rewritten: its new bytes, and the lines of the moves `--check` prints, of the
/// references left, and of the citations of a section to read, each `file:line: …`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Rewritten {
    pub bytes: Vec<u8>,
    pub moves: Vec<Vec<u8>>,
    pub left: Vec<Vec<u8>>,
    /// The citations of a section of an ADR moved whole, each `file:line: OLD#<section> -> NEW`.
    pub sections: Vec<Vec<u8>>,
}

/// Whether the byte makes a match part of a longer word, `[A-Za-z0-9_-]`.
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

/// The count of the bytes from the start that pass the test.
fn run_of(bytes: &[u8], test: impl Fn(u8) -> bool) -> usize {
    bytes.iter().take_while(|&&b| test(b)).count()
}

/// The length of the longest match at the start of the bytes of
/// `[A-Z][A-Z]+-[a-z0-9]+(-[a-z0-9]+)*( §[0-9]+)?|[GQ]-[0-9]+`, none where neither matches.
fn match_at(bytes: &[u8]) -> Option<usize> {
    let slug = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    let caps = run_of(bytes, |b| b.is_ascii_uppercase());
    if caps >= 2 && bytes.get(caps) == Some(&b'-') {
        let first = run_of(&bytes[caps + 1..], slug);
        if first > 0 {
            let mut end = caps + 1 + first;
            while bytes.get(end) == Some(&b'-') {
                let part = run_of(&bytes[end + 1..], slug);
                if part == 0 {
                    break;
                }
                end += 1 + part;
            }
            let rest = &bytes[end..];
            if rest.first() == Some(&b' ') && rest[1..].starts_with(SIGN) {
                let digits = run_of(&rest[1 + SIGN.len()..], |b| b.is_ascii_digit());
                if digits > 0 {
                    end += 1 + SIGN.len() + digits;
                }
            }
            return Some(end);
        }
    }
    if matches!(bytes, [b'G' | b'Q', b'-', ..]) {
        let digits = run_of(&bytes[2..], |b| b.is_ascii_digit());
        if digits > 0 {
            return Some(2 + digits);
        }
    }
    None
}

/// The leftmost match in the bytes, as awk's `match` finds it: its start and its length.
fn scan(bytes: &[u8]) -> Option<(usize, usize)> {
    (0..bytes.len()).find_map(|at| match_at(&bytes[at..]).map(|len| (at, len)))
}

/// The bytes from the 0-based start on, empty past the end, as awk's `substr(s, start + 1)`.
fn from(bytes: &[u8], start: usize) -> &[u8] {
    bytes.get(start..).unwrap_or_default()
}

/// One line of a file, rewritten as the script's awk rewrites it.
struct Line<'a> {
    map: &'a Map,
    path: &'a [u8],
    number: usize,
    orig: &'a [u8],
    marker: bool,
    moves: &'a mut Vec<Vec<u8>>,
    left: &'a mut Vec<Vec<u8>>,
    sections: &'a mut Vec<Vec<u8>>,
}

impl Line<'_> {
    /// The start of a listed line, `file:line: `.
    fn at(&self) -> Vec<u8> {
        let mut line = self.path.to_vec();
        line.extend(format!(":{}: ", self.number).as_bytes());
        line
    }

    /// Whether the original line names the identifier as a word, as the awk's `has` finds it: each
    /// occurrence tested in what is left after the one before.
    fn has(&self, id: &[u8]) -> bool {
        if id.is_empty() {
            return false;
        }
        let mut s = self.orig;
        while let Some(at) = find(s, id) {
            let before = at == 0 || !is_word_byte(s[at - 1]);
            let after = s.get(at + id.len()).is_none_or(|&b| !is_word_byte(b));
            if before && after {
                return true;
            }
            s = &s[at + id.len()..];
        }
        false
    }

    /// The anchors of the sections the original line names for the identifier, in the order of
    /// the template: each whose name stands on the line as a word, and each a link's target
    /// `<ID>.md#<anchor>` names (API-remap-lists-what-it-leaves §4).
    fn sections_of(&self, id: &[u8]) -> Vec<&'static str> {
        let file = [id, b".md#"].concat();
        SECTIONS
            .iter()
            .filter(|(name, anchor)| {
                self.has(name.as_bytes())
                    || self.has(&[file.as_slice(), anchor.as_bytes()].concat())
            })
            .map(|(_, anchor)| *anchor)
            .collect()
    }

    /// The replacement of the identifier of `tok`, with its clause, by a line that maps the
    /// identifier: itself where its new file is lacking, and listed; by [`Self::whole`] where no
    /// clause follows it, or where its line names a section the map marks, so that a link stays
    /// whole; else resolved (API-remap-lists-what-it-leaves §4).
    fn by_id(&mut self, tok: &[u8], id: &[u8], clause: &[u8], to: &[u8], lacking: bool) -> Vec<u8> {
        if lacking {
            self.lacks(tok, &with_clause(to, clause));
            return id.to_vec();
        }
        let sections = if moves_whole(to) {
            self.sections_of(id)
        } else {
            Vec::new()
        };
        if clause.is_empty() || sections.iter().any(|a| self.map.marks(id, a)) {
            self.whole(id, to, sections)
        } else {
            self.resolve(id, to)
        }
    }

    /// The identifier, a citation of the sections it stands for, moved whole to `to`: kept and
    /// listed as left where the map marks any of them, else moved, each section listed to read,
    /// once per line (API-remap-lists-what-it-leaves §4, §5).
    fn whole(&mut self, id: &[u8], to: &[u8], sections: Vec<&'static str>) -> Vec<u8> {
        let cited = |anchor: &str| [id, b"#", anchor.as_bytes()].concat();
        let kept = sections.iter().any(|anchor| self.map.marks(id, anchor));
        let r = if kept {
            id.to_vec()
        } else {
            self.resolve(id, to)
        };
        if r.is_empty() {
            return r;
        }
        for anchor in sections {
            let mut line = self.at();
            line.extend(cited(anchor));
            if kept {
                line.extend(b" has no successor");
            } else {
                line.extend(b" -> ");
                line.extend(to);
            }
            let list = if kept {
                &mut *self.left
            } else {
                &mut *self.sections
            };
            if !list.contains(&line) {
                list.push(line);
            }
        }
        r
    }

    /// Lists `tok` as left, since the file of `new`, what it would move to, is not in the tree
    /// (API-remap-lists-what-it-leaves §5).
    fn lacks(&mut self, tok: &[u8], new: &[u8]) {
        let mut line = self.at();
        line.extend(tok);
        line.extend(b" -> ");
        line.extend(new);
        line.extend(b", whose file the tree lacks");
        self.left.push(line);
    }

    /// The replacement of `tok` mapped to `to`: itself where it is left for the hand, and listed;
    /// empty where a marker already names a successor of an ADR.
    fn resolve(&mut self, tok: &[u8], to: &[u8]) -> Vec<u8> {
        let dedupe = self.marker && !starts_as_criterion(tok);
        if to == b"-" || to.contains(&b' ') {
            if dedupe && to != b"-" && awk_fields(to).iter().any(|part| self.has(word(part))) {
                return Vec::new();
            }
            let mut line = self.at();
            line.extend(tok);
            if to == b"-" {
                line.extend(b" has no successor");
            } else {
                line.extend(b" is split into ");
                line.extend(to);
            }
            self.left.push(line);
            return tok.to_vec();
        }
        if dedupe && self.has(word(to)) {
            return Vec::new();
        }
        to.to_vec()
    }

    /// The line rewritten, match by match.
    fn rewrite(&mut self, kinds: Kinds) -> Vec<u8> {
        let map = self.map;
        let do_crit = kinds.crit && (kinds.all_crit || self.marker);
        let mut line = self.orig.to_vec();
        let mut out: Vec<u8> = Vec::new();
        while let Some((at, mut len)) = scan(&line) {
            let mut tok = line[at..at + len].to_vec();
            let before = at.checked_sub(1).map(|i| line[i]);
            let after = line.get(at + len).copied();
            let mut rep = tok.clone();
            if before.is_some_and(is_word_byte) || after.is_some_and(is_word_byte) {
                // part of a longer word
            } else if starts_as_criterion(&tok) {
                if do_crit && let Some(to) = map.crit.get(&tok) {
                    rep = self.resolve(&tok, to);
                }
            } else if kinds.adr != Adr::None {
                let (id, clause) = match find(&tok, b" \xc2\xa7") {
                    Some(sp) => (tok[..sp].to_vec(), tok[sp + 3..].to_vec()),
                    None => (tok.clone(), Vec::new()),
                };
                let key = [id.as_slice(), SIGN, clause.as_slice()].concat();
                let get = |old: &[u8]| map.lookup(old, kinds.adr);
                if let Some((to, lacking)) = get(&key).filter(|_| !clause.is_empty()) {
                    let r = if lacking {
                        // A clause mapped to a whole ADR is listed as the map names it, not
                        // by awk's quirk of a move.
                        let new = if has_sign(to) {
                            clause_moved(to)
                        } else {
                            to.clone()
                        };
                        self.lacks(&tok, &new);
                        tok.clone()
                    } else {
                        self.resolve(&tok, to)
                    };
                    if r != tok {
                        rep = if r.is_empty() {
                            Vec::new()
                        } else {
                            clause_moved(&r)
                        };
                        // The file of a link whose text is this citation moves with it.
                        if !r.is_empty() {
                            line = moved_link(&line, at + len, &id, word(&r));
                        }
                    }
                } else if let Some((to, lacking)) = get(&id) {
                    let r = self.by_id(&tok, &id, &clause, to, lacking);
                    if r != id {
                        rep = with_clause(&r, &clause);
                    }
                } else if !clause.is_empty() {
                    // only the identifier is a match; the clause after it is text
                    len = id.len();
                    tok.clone_from(&id);
                    rep = id;
                }
            }
            if rep.is_empty() && !tok.is_empty() {
                // A dropped identifier takes one separator with it: the one before, or after a
                // colon the one after.
                let mut pre = line[..at].to_vec();
                let mut post = line[at + len..].to_vec();
                let joined = [out.as_slice(), pre.as_slice()].concat();
                let blanks = joined
                    .iter()
                    .rev()
                    .take_while(|&&b| b == b' ' || b == b'\t')
                    .count();
                if joined.len() > blanks && joined[joined.len() - blanks - 1] == b':' {
                    let strip = run_of(&post, |b| b == b' ' || b == b',');
                    post.drain(..strip);
                } else {
                    let strip = pre
                        .iter()
                        .rev()
                        .take_while(|&&b| b == b' ' || b == b',')
                        .count();
                    pre.truncate(pre.len() - strip);
                }
                line = [pre, post].concat();
                let mut moved = self.at();
                moved.extend(&tok);
                moved.extend(b" -> (dropped, its successor is named)");
                self.moves.push(moved);
                continue;
            }
            if rep != tok {
                let mut moved = self.at();
                moved.extend(&tok);
                moved.extend(b" -> ");
                moved.extend(&rep);
                self.moves.push(moved);
            }
            out.extend(&line[..at]);
            out.extend(&rep);
            line.drain(..at + len);
        }
        out.extend(line);
        out
    }
}

/// The identifier `r` with the clause of its citation, where it has one and `r` is not dropped.
fn with_clause(r: &[u8], clause: &[u8]) -> Vec<u8> {
    if r.is_empty() || clause.is_empty() {
        r.to_vec()
    } else {
        [r, b" ", SIGN, clause].concat()
    }
}

/// The citation a clause line moves to, from its target: awk's `substr(r, index(r, "§") + 2)`,
/// past the sign, or from the second byte where there is none.
fn clause_moved(r: &[u8]) -> Vec<u8> {
    let start = find(r, SIGN).map_or(1, |at| at + SIGN.len());
    [word(r), b" ", SIGN, from(r, start)].concat()
}

/// The line with the file of the link after `end` moved from `id` to `to`: where the bytes from
/// `end` on match `^\]\([A-Za-z0-9._/-]*ID\.md`, longest, the `ID.md` that ends the match becomes
/// `TO.md`.
fn moved_link(line: &[u8], end: usize, id: &[u8], to: &[u8]) -> Vec<u8> {
    let rest = &line[end..];
    if !rest.starts_with(b"](") {
        return line.to_vec();
    }
    let path = run_of(&rest[2..], |b| {
        b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-')
    });
    let file = [id, b".md"].concat();
    let run = &rest[2..2 + path];
    let Some(at) = (0..=run.len().saturating_sub(file.len()))
        .rev()
        .find(|&at| run[at..].starts_with(&file))
    else {
        return line.to_vec();
    };
    let matched = 2 + at + file.len();
    [&line[..end], &rest[..2 + at], to, b".md", &rest[matched..]].concat()
}

/// The bytes of the file at `path` rewritten by the map, as the script's awk writes them: each
/// line as awk reads it, a missing final newline kept, with the moves `--check` prints.
pub fn rewrite(map: &Map, path: &[u8], bytes: &[u8]) -> Rewritten {
    let place = Place::of(path);
    let held = |accepted: bool| if accepted { Adr::Held } else { Adr::None };
    let file_adr = match place {
        Place::Outside => Adr::All,
        Place::Base | Place::Index => Adr::None,
        Place::Record => {
            held(adr::is_listed_adr(path) && map.accepted.contains(&adr::identifier(path)))
        }
    };
    let kinds = |line: &[u8]| Kinds {
        adr: match place {
            Place::Index => held(row_identifier(line).is_some_and(|id| map.accepted.contains(id))),
            _ => file_adr,
        },
        crit: path != b"docs/SPECIFICATION.md" && place != Place::Base,
        all_crit: path.ends_with(b".md"),
    };
    let mut moves = Vec::new();
    let mut left = Vec::new();
    let mut sections = Vec::new();
    let lines: Vec<Vec<u8>> = awk_lines(bytes)
        .into_iter()
        .enumerate()
        .map(|(n, orig)| {
            Line {
                map,
                path,
                number: n + 1,
                orig,
                marker: contains(orig, b"Verifies:"),
                moves: &mut moves,
                left: &mut left,
                sections: &mut sections,
            }
            .rewrite(kinds(orig))
        })
        .collect();
    let mut out = lines.join(&b'\n');
    if !lines.is_empty() && bytes.last() == Some(&b'\n') {
        out.push(b'\n');
    }
    Rewritten {
        bytes: out,
        moves,
        left,
        sections,
    }
}

/// Whether the script reads the file at all: `grep -Iq .` finds a line in it, so it is neither
/// empty, nor of newlines alone, nor holds a NUL byte.
pub fn is_text(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && bytes.iter().any(|&b| b != b'\n')
}

/// The line that ends the standard error of a run without `--check`: how many citations moved in
/// how many files, or that nothing moved (API-remap-lists-what-it-leaves §5).
pub fn closing(citations: usize, files: usize) -> String {
    let s = |n: usize| if n == 1 { "" } else { "s" };
    if citations == 0 {
        format!("{PREFIX}nothing to move")
    } else {
        format!(
            "{PREFIX}moved {citations} citation{} in {files} file{}",
            s(citations),
            s(files)
        )
    }
}

/// How a run ends, by the script's exit: 1 where `--check` found a move, 2 where references are
/// left, else 0.
pub fn exit(check: bool, changed: bool, left: bool) -> u8 {
    if check && changed {
        1
    } else if left {
        2
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(word: &str) -> String {
        format!("{}-rule-{word}", "SEC")
    }

    #[test]
    fn a_match_is_the_longest_at_the_leftmost_start() {
        let one = id("one");
        let line = format!("x {one} §3 and G-12.");
        let (at, len) = scan(line.as_bytes()).expect("a match");
        assert_eq!(&line[at..at + len], format!("{one} §3"));
        assert_eq!(match_at(b"G-12."), Some(4));
        assert_eq!(match_at(b"G-x"), None);
        assert_eq!(match_at(b"AB-"), None);
    }

    #[test]
    fn the_identifier_reading_follows_the_script() {
        assert!(is_identifier_or_clause(id("one").as_bytes()));
        assert!(is_identifier_or_clause(
            format!("{}§2", id("one")).as_bytes()
        ));
        assert!(!is_identifier_or_clause(
            format!("{}§", id("one")).as_bytes()
        ));
        assert!(!is_identifier_or_clause(b"ABCDEF-a-b"));
        assert!(!is_identifier_or_clause(b"AB-a"));
        assert!(!is_identifier_or_clause(b"AB-a-b-c-d-e-f"));
        assert!(is_criterion(b"Q-3"));
        assert!(!is_criterion(b"Q-"));
    }

    #[test]
    fn a_clause_mapped_to_an_identifier_reads_as_the_awk_reads_it() {
        let map = read_map(format!("{}§3 {}\n", id("one"), id("two")).as_bytes()).expect("valid");
        let line = format!("{} §3\n", id("one"));
        let out = rewrite(&map, b"a.md", line.as_bytes());
        // awk's substr past an index of 0 starts at the second byte.
        let two = id("two");
        assert_eq!(out.bytes, format!("{two} §{}\n", &two[1..]).into_bytes());
    }

    /// Verifies: API-remap-lists-what-it-leaves
    #[test]
    fn a_clause_mapped_to_an_adr_without_a_file_is_listed_as_the_map_names_it() {
        let old = format!("{}-rule-old", "NUC");
        let map = read_map(format!("{old}§3 {}\n", id("two")).as_bytes())
            .expect("valid")
            .holding(|_| false);
        let line = format!("{old} §3\n");
        let out = rewrite(&map, b"a.md", line.as_bytes());
        assert_eq!(out.bytes, line.as_bytes());
        assert_eq!(
            out.left,
            [format!(
                "a.md:1: {old} §3 -> {}, whose file the tree lacks",
                id("two")
            )
            .into_bytes()]
        );
    }

    #[test]
    fn repo_without_its_path_and_a_bad_target_are_refused() {
        assert_eq!(
            arguments(&["map", "--repo"]),
            Err("remap: unknown argument '--repo'".to_owned())
        );
        let errors = read_map(format!("{} x-bad\n", id("one")).as_bytes()).expect_err("refused");
        assert_eq!(
            errors,
            [b"remap: map line 1: 'x-bad' is no identifier and no '-'".to_vec()]
        );
    }

    #[test]
    fn a_slug_ends_before_a_hyphen_with_nothing_after_it() {
        assert_eq!(match_at(b"AB-a-"), Some(4));
        assert_eq!(match_at(b"AB-a-b-"), Some(6));
    }

    #[test]
    fn a_marker_drops_a_clause_whose_successor_it_names_past_a_longer_word() {
        let map = read_map(format!("{}§3 {}§1\n", id("one"), id("two")).as_bytes()).expect("valid");
        // The first occurrence of the successor is part of a longer word, the second is a word.
        let line = format!(
            "{v}: X{two} {two} §1, {one} §3\n",
            v = concat!("Verif", "ies"),
            one = id("one"),
            two = id("two")
        );
        let out = rewrite(&map, b"t.sh", line.as_bytes());
        assert_eq!(
            out.bytes,
            format!(
                "{}: X{two} {two} §1\n",
                concat!("Verif", "ies"),
                two = id("two")
            )
            .into_bytes()
        );
        assert_eq!(
            out.moves,
            [format!(
                "t.sh:1: {} §3 -> (dropped, its successor is named)",
                id("one")
            )
            .into_bytes()]
        );
    }

    #[test]
    fn a_link_to_another_file_keeps_its_file_when_its_clause_moves() {
        let map = read_map(format!("{}§3 {}§1\n", id("one"), id("two")).as_bytes()).expect("valid");
        let line = format!("[{} §3](other.md)\n", id("one"));
        let out = rewrite(&map, b"a.md", line.as_bytes());
        assert_eq!(
            out.bytes,
            format!("[{} §1](other.md)\n", id("two")).into_bytes()
        );
    }

    #[test]
    fn a_clause_without_successor_is_left_and_listed() {
        let map = read_map(format!("{}§3 -\n", id("one")).as_bytes()).expect("valid");
        let line = format!("{} §3\n", id("one"));
        let out = rewrite(&map, b"a.md", line.as_bytes());
        assert_eq!(out.bytes, line.as_bytes());
        assert_eq!(
            out.left,
            [format!("a.md:1: {} §3 has no successor", id("one")).into_bytes()]
        );
    }

    #[test]
    fn an_empty_identifier_is_named_nowhere() {
        let map = Map::default();
        let (mut moves, mut left, mut sections) = (Vec::new(), Vec::new(), Vec::new());
        let line = Line {
            map: &map,
            path: b"a.md",
            number: 1,
            orig: b"text",
            marker: false,
            moves: &mut moves,
            left: &mut left,
            sections: &mut sections,
        };
        assert!(!line.has(b""));
    }

    /// Verifies: API-remap-lists-what-it-leaves
    #[test]
    fn the_closing_line_counts_in_the_singular_and_the_plural() {
        assert_eq!(closing(0, 0), "remap: nothing to move");
        assert_eq!(closing(1, 1), "remap: moved 1 citation in 1 file");
        assert_eq!(closing(2, 1), "remap: moved 2 citations in 1 file");
        assert_eq!(closing(3, 2), "remap: moved 3 citations in 2 files");
    }

    /// Verifies: API-remap-lists-what-it-leaves
    #[test]
    fn a_section_line_is_refused_without_a_whole_move_with_another_new_or_section() {
        let (one, two) = (id("one"), id("two"));
        let refused = |map: String| read_map(map.as_bytes()).expect_err("refused");
        assert_eq!(
            refused(format!("{one}#latitude -\n")),
            [format!(
                "remap: map line 1: '{one}#latitude' marks a section of an ADR no line moves whole"
            )
            .into_bytes()]
        );
        // A line `-` and a split move no ADR whole.
        for whole in [format!("{one} -"), format!("{one} {two} {}", id("three"))] {
            assert_eq!(
                refused(format!("{whole}\n{one}#decision -\n")),
                [format!(
                    "remap: map line 2: '{one}#decision' marks a section of an ADR no line moves whole"
                )
                .into_bytes()],
                "{whole}"
            );
        }
        assert_eq!(
            refused(format!("{one} {two}\n{one}#latitude {two}\n")),
            [
                format!(
                    "remap: map line 2: '{one}#latitude' maps a section, which only '-' follows"
                )
                .into_bytes()
            ]
        );
        assert_eq!(
            refused(format!("{one} {two}\n{one}#motivation -\n")),
            [b"remap: map line 2: 'motivation' is no section of an ADR".to_vec()]
        );
        // A clause has no sections: its line is no section line.
        assert_eq!(
            refused(format!("{one} {two}\n{one}§3#latitude -\n")),
            [format!(
                "remap: map line 2: '{one}§3#latitude' is no identifier, clause, or criterion"
            )
            .into_bytes()]
        );
    }

    /// Verifies: API-remap-lists-what-it-leaves
    #[test]
    fn a_section_line_beside_a_whole_move_keeps_a_line_naming_its_section() {
        let (one, two) = (id("one"), id("two"));
        let text = format!(
            "The Decision and the Latitude of {one}.\nThe Alternatives considered of {one}.\nThe Latitudes of {one} and {one} {S}3.\n",
            S = "§"
        );
        let map = read_map(format!("{one} {two}\n").as_bytes()).expect("valid");
        let out = rewrite(&map, b"a.md", text.as_bytes());
        assert_eq!(
            out.sections,
            [
                format!("a.md:1: {one}#decision -> {two}").into_bytes(),
                format!("a.md:1: {one}#latitude -> {two}").into_bytes(),
                format!("a.md:2: {one}#alternatives-considered -> {two}").into_bytes(),
            ],
            "each section named as a word, once per line; a clause and a longer word are none"
        );
        assert_eq!(out.left, Vec::<Vec<u8>>::new());
        let map = read_map(format!("{one} {two}\n{one}#latitude -\n").as_bytes()).expect("valid");
        let out = rewrite(&map, b"a.md", text.as_bytes());
        assert_eq!(
            out.left,
            [
                format!("a.md:1: {one}#decision has no successor").into_bytes(),
                format!("a.md:1: {one}#latitude has no successor").into_bytes(),
            ],
            "a line naming a marked section stays, listed once per section it names"
        );
        assert_eq!(
            out.sections,
            [format!("a.md:2: {one}#alternatives-considered -> {two}").into_bytes()]
        );
        let lines: Vec<&str> = std::str::from_utf8(&out.bytes)
            .expect("UTF-8")
            .lines()
            .collect();
        assert_eq!(lines[0], format!("The Decision and the Latitude of {one}."));
        assert_eq!(lines[2], format!("The Latitudes of {two} and {two} §3."));
    }

    /// Verifies: API-remap-lists-what-it-leaves
    #[test]
    fn a_link_to_a_section_is_a_citation_of_it_by_its_text_and_its_target() {
        let (one, two) = (id("one"), id("two"));
        let map = read_map(format!("{one} {two}\n{one}#sources--prior-art -\n").as_bytes())
            .expect("valid");
        let text = format!("[here]({one}.md#sources--prior-art), [{one}]({one}.md#enforcement)\n");
        let out = rewrite(&map, b"a.md", text.as_bytes());
        assert_eq!(
            out.bytes,
            text.as_bytes(),
            "the line names a marked section"
        );
        assert_eq!(
            out.left,
            [
                format!("a.md:1: {one}#sources--prior-art has no successor").into_bytes(),
                format!("a.md:1: {one}#enforcement has no successor").into_bytes(),
            ]
        );
    }

    /// Verifies: API-remap-lists-what-it-leaves
    #[test]
    fn a_link_citing_a_clause_keeps_its_text_and_its_target_together() {
        let (one, two) = (id("one"), id("two"));
        let text = format!("See [{one} §2]({one}.md#decision) here.\n");
        let map = read_map(format!("{one} {two}\n{one}#decision -\n").as_bytes()).expect("valid");
        let out = rewrite(&map, b"a.md", text.as_bytes());
        assert_eq!(
            out.bytes,
            text.as_bytes(),
            "the marked section keeps the link whole"
        );
        assert_eq!(
            out.left,
            [format!("a.md:1: {one}#decision has no successor").into_bytes()]
        );
        let map = read_map(format!("{one} {two}\n").as_bytes()).expect("valid");
        let out = rewrite(&map, b"a.md", text.as_bytes());
        assert_eq!(
            out.bytes,
            format!("See [{two} §2]({two}.md#decision) here.\n").into_bytes(),
            "an unmarked section moves the link whole"
        );
        assert_eq!(
            out.sections,
            [format!("a.md:1: {one}#decision -> {two}").into_bytes()]
        );
        // A clause anywhere in a link's text, and a link of the same line without a section.
        let text = format!("[{one} §2 there]({one}.md#decision), [{one} §3]({one}.md)\n");
        let out = rewrite(&map, b"a.md", text.as_bytes());
        assert_eq!(
            out.bytes,
            format!("[{two} §2 there]({two}.md#decision), [{two} §3]({two}.md)\n").into_bytes()
        );
        let marked =
            read_map(format!("{one} {two}\n{one}#decision -\n").as_bytes()).expect("valid");
        let out = rewrite(&marked, b"a.md", text.as_bytes());
        assert_eq!(
            out.bytes,
            text.as_bytes(),
            "a line that names a marked section keeps every citation of its ADR"
        );
        // An anchor of two words, behind a directory.
        let text = format!("[{one} §4](adr/{one}.md#alternatives-considered)\n");
        let map = read_map(format!("{one} {two}\n{one}#alternatives-considered -\n").as_bytes())
            .expect("valid");
        let out = rewrite(&map, b"a.md", text.as_bytes());
        assert_eq!(out.bytes, text.as_bytes());
        // A clause in prose beside a section's name is no citation of it, but stays where the
        // section is marked.
        let prose = format!("The Decision of {one} §2.\n");
        let out = rewrite(&marked, b"a.md", prose.as_bytes());
        assert_eq!(out.bytes, prose.as_bytes());
        assert_eq!(
            out.left,
            [format!("a.md:1: {one}#decision has no successor").into_bytes()]
        );
        let map = read_map(format!("{one} {two}\n").as_bytes()).expect("valid");
        let out = rewrite(&map, b"a.md", prose.as_bytes());
        assert_eq!(
            out.bytes,
            format!("The Decision of {two} §2.\n").into_bytes()
        );
        assert!(out.left.is_empty() && out.sections.is_empty());
    }

    #[test]
    fn the_exit_follows_the_script() {
        assert_eq!(exit(true, true, true), 1);
        assert_eq!(exit(false, true, true), 2);
        assert_eq!(exit(true, false, false), 0);
    }
}
