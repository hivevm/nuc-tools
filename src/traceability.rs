//! The traceability of the record, as the template's `scripts/check-traceability.sh` reads it: the
//! criteria `docs/SPECIFICATION.md` lists under its two criteria sections, and the identifiers the
//! `Verifies:` markers cite. The rules of the area `traceability` share these readings, as the
//! rules of the record share `crate::adr` (ADR-0002).
//!
//! The markers are read in the C locale, where `[[:space:]]` is ASCII. The template's grep and
//! `[[ =~ ]]` read the caller's locale, and under a UTF-8 one, such as C.UTF-8, glibc also counts
//! U+1680, U+2000 to U+2006, U+2008 to U+200A, U+2028, U+2029, U+205F, and U+3000 as space. A
//! marker's line that holds one of them, or the line after a marker the split check reads, is not
//! decided ([`unspaced`]), so that no tree passes that the bash fails under such a locale.

use crate::bash;
use std::collections::BTreeMap;

pub const SPECIFICATION: &str = "docs/SPECIFICATION.md";

/// The criteria the specification lists, and what is wrong with the list, each by its line.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Criteria {
    /// Every identifier, in the order of the specification, each as often as it appears.
    pub ids: Vec<String>,
    /// Each problem of the list, by its line when it has one, with its reason and as the bash
    /// words it.
    pub problems: Vec<(Option<usize>, &'static str, String)>,
}

/// The criteria of the specification, read as the bash reads it: line by line, a heading of two
/// hashes opening or closing a section, each list item of a section checked for its identifier.
pub fn criteria(specification: Option<&[u8]>) -> Criteria {
    let mut criteria = Criteria::default();
    let Some(text) = specification else {
        criteria.problems.push((
            None,
            "absent",
            "not found — the criteria cannot be read".to_owned(),
        ));
        return criteria;
    };
    let mut section = None;
    for (i, line) in bash::awk_lines(text).into_iter().enumerate() {
        if let Some(rest) = line.strip_prefix(b"##")
            && rest.first().copied().is_some_and(bash::is_space)
        {
            section = if line.starts_with(b"## Goals / Success Criteria") {
                Some(b'G')
            } else if line.starts_with(b"## Quality Goals") {
                Some(b'Q')
            } else {
                None
            };
            continue;
        }
        let Some(section) = section else { continue };
        let Some(body) = item_body(line) else {
            continue;
        };
        let lineno = Some(i + 1);
        match identifier(body) {
            Some((kind, id)) => {
                if kind != section {
                    criteria.problems.push((
                        lineno,
                        "section",
                        format!(
                            "'{id}' is listed under the wrong section — G-n belongs under Goals / \
                             Success Criteria, Q-n under Quality Goals"
                        ),
                    ));
                }
                if criteria.ids.contains(&id) {
                    criteria.problems.push((
                        lineno,
                        "twice",
                        format!("identifier '{id}' appears twice — identifiers are never reused"),
                    ));
                }
                criteria.ids.push(id);
            }
            None => {
                // The bash cuts the body at 60 characters of the C locale, which are bytes.
                let excerpt = String::from_utf8_lossy(&body[..body.len().min(60)]);
                criteria.problems.push((
                    lineno,
                    "unnamed",
                    format!(
                        "list item without a bold {}-n identifier: '{excerpt}'",
                        char::from(section)
                    ),
                ));
            }
        }
    }
    criteria
}

/// The text of a list item after its marker and the space that follows it, as
/// `^[[:space:]]*([-*+]|[0-9]+\.)[[:space:]]+(.*)$` captures it; none for any other line.
fn item_body(line: &[u8]) -> Option<&[u8]> {
    let start = line.iter().position(|&b| !bash::is_space(b))?;
    let rest = &line[start..];
    let rest = match rest.first()? {
        b'-' | b'*' | b'+' => &rest[1..],
        b'0'..=b'9' => {
            let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
            rest[digits..].strip_prefix(b".")?
        }
        _ => return None,
    };
    let spaces = rest.iter().take_while(|&&b| bash::is_space(b)).count();
    (spaces > 0).then(|| &rest[spaces..])
}

/// The section letter and the identifier a body opens with, as `^\*\*([GQ])-([0-9]+)\*\*`
/// matches it; the digits as written.
fn identifier(body: &[u8]) -> Option<(u8, String)> {
    let rest = body.strip_prefix(b"**")?;
    let (&kind, rest) = rest.split_first()?;
    if kind != b'G' && kind != b'Q' {
        return None;
    }
    let rest = rest.strip_prefix(b"-")?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || !rest[digits..].starts_with(b"**") {
        return None;
    }
    let number = std::str::from_utf8(&rest[..digits]).expect("ASCII digits");
    Some((kind, format!("{}-{number}", char::from(kind))))
}

/// The marker as the bash's grep finds it.
const MARKER: &[u8] = b"Verifies:";

/// One identifier one marker cites.
#[derive(Debug, PartialEq, Eq)]
pub struct Citation {
    pub file: String,
    pub line: usize,
    pub id: String,
}

/// Every citation of every file, in the order of the files and their lines, each as often as it
/// is written, where a marker cites any word of capital letters, a hyphen, and the rest of the
/// word, and `and` joins two of them as a comma does.
pub fn citations(markers: &BTreeMap<String, Vec<u8>>) -> Vec<Citation> {
    let mut found = Vec::new();
    for (file, bytes) in markers {
        for (i, line) in bash::awk_lines(bytes).into_iter().enumerate() {
            for id in cited(line) {
                found.push(Citation {
                    file: file.clone(),
                    line: i + 1,
                    id: String::from_utf8_lossy(id).into_owned(),
                });
            }
        }
    }
    found
}

/// The identifiers the markers of one line cite, as `grep -oE` finds each marker
/// `Verifies:[[:space:]]*(ID)([[:space:],]+(ID))*`, leftmost and longest, the search going on
/// after it, and `grep -oE ID` takes the identifiers out of it. A separator may also be
/// `[[:space:]]+and[[:space:]]+`, as the bash's `IDS_RE` has it. Unlike the bash, the marker goes
/// on after the clauses an identifier names (API-markers-read-each-identifier).
pub fn cited(line: &[u8]) -> Vec<&[u8]> {
    marked(line)
        .into_iter()
        .flat_map(|marker| marker.ids.into_iter().map(|(id, _)| id))
        .collect()
}

/// One marker of a line: where its `Verifies:` starts, and its identifiers in their order, each
/// with the clauses it names.
struct Marker<'a> {
    at: usize,
    ids: Vec<(&'a [u8], Vec<u32>)>,
}

/// The markers of one line, in their order, as [`cited`] reads them. Each identifier names the
/// clauses after it, its ` §n` and each `, §m` after that, as
/// API-clause-citations-name-held-clauses reads them. The marker goes on after the clauses
/// (API-markers-read-each-identifier).
fn marked(line: &[u8]) -> Vec<Marker<'_>> {
    let mut markers = Vec::new();
    let mut from = 0;
    while let Some(at) = bash::find(&line[from..], MARKER) {
        let start = from + at + MARKER.len();
        let mut i = start + spaces(&line[start..]);
        let Some(length) = word_at(&line[i..]) else {
            from += at + 1;
            continue;
        };
        let mut ids = Vec::new();
        let mut word = Some((0, length));
        while let Some((gap, length)) = word {
            let id = &line[i + gap..i + gap + length];
            i += gap + length;
            let clauses = match crate::explain::clauses(&line[i..]) {
                Some((clauses, read)) => {
                    i += read;
                    clauses
                }
                None => Vec::new(),
            };
            ids.push((id, clauses));
            word = next_word(&line[i..]);
        }
        markers.push(Marker { at: from + at, ids });
        from = i;
    }
    markers
}

/// Whether a marker at `at` opens its line: only blanks and a comment mark stand before it, the
/// mark one to three characters, none of them a letter, a digit, or a blank
/// (API-citations-refuse-repeats-per-block §4).
fn opens(line: &[u8], at: usize) -> bool {
    let before = &line[..at];
    let lead = spaces(before);
    let trail = before
        .iter()
        .rev()
        .take_while(|&&b| bash::is_space(b))
        .count();
    let mark = &before[lead.min(before.len() - trail)..before.len() - trail];
    std::str::from_utf8(mark).is_ok_and(|mark| {
        mark.chars().count() <= 3
            && mark
                .chars()
                .all(|c| !c.is_alphanumeric() && !c.is_whitespace())
    })
}

/// Whether two namings of one identifier repeat it: both without a clause, or with a clause in
/// common (API-citations-refuse-repeats-per-block §4).
fn repeats(one: &[u32], other: &[u32]) -> bool {
    (one.is_empty() && other.is_empty()) || one.iter().any(|clause| other.contains(clause))
}

/// What one marker, or one block of markers, has named so far, and which of its identifiers it
/// has repeated.
#[derive(Default)]
struct Named<'a> {
    ids: Vec<(&'a [u8], Vec<u32>)>,
    told: Vec<&'a [u8]>,
}

impl<'a> Named<'a> {
    /// Reads the identifiers of a marker, and returns each the marker repeats for the first time.
    fn read(&mut self, ids: Vec<(&'a [u8], Vec<u32>)>) -> Vec<&'a [u8]> {
        let mut repeated = Vec::new();
        for (id, clauses) in ids {
            let again = self
                .ids
                .iter()
                .any(|(seen, before)| *seen == id && repeats(before, &clauses));
            if again && !self.told.contains(&id) {
                self.told.push(id);
                repeated.push(id);
            }
            self.ids.push((id, clauses));
        }
        repeated
    }
}

/// Each identifier a marker, or a block of markers on lines next to each other that a marker
/// opens, repeats, at the file and the line of the first marker that repeats it, once per
/// identifier and block, in the order of the files, their lines, and the places the repeats are
/// seen (API-citations-refuse-repeats-per-block §3, §4). A block reads the marker that opens each
/// of its lines; a further marker on such a line is read on its own.
pub fn repeated(markers: &BTreeMap<String, Vec<u8>>) -> Vec<Citation> {
    let mut found = Vec::new();
    for (file, bytes) in markers {
        let mut block = Named::default();
        for (i, line) in bash::awk_lines(bytes).into_iter().enumerate() {
            let mut marked = marked(line).into_iter().peekable();
            let opened = marked.next_if(|marker| opens(line, marker.at));
            let mut ids = Vec::new();
            match opened {
                Some(marker) => ids.extend(block.read(marker.ids)),
                None => block = Named::default(),
            }
            for marker in marked {
                ids.extend(Named::default().read(marker.ids));
            }
            found.extend(ids.into_iter().map(|id| Citation {
                file: file.clone(),
                line: i + 1,
                id: String::from_utf8_lossy(id).into_owned(),
            }));
        }
    }
    found
}

/// The separator and the identifier after it at the start of the bytes, by their lengths: a run of
/// spaces and commas, or a run of spaces, `and`, and a run of spaces. Both cannot
/// stand before an identifier, the first ending in a comma or before a capital letter and the
/// second before an `a`, so the one that does is the longest match.
fn next_word(text: &[u8]) -> Option<(usize, usize)> {
    let gap = text
        .iter()
        .take_while(|&&b| bash::is_space(b) || b == b',')
        .count();
    if let Some(length) = (gap > 0).then(|| word_at(&text[gap..])).flatten() {
        return Some((gap, length));
    }
    // An `and` stuck to the identifier before it is part of that word, so `before` is never 0
    // here; the bash's pattern asks for one space at least, and so does this.
    let before = spaces(text);
    let rest = text[before..].strip_prefix(b"and").filter(|_| before > 0)?;
    let gap = before + 3 + spaces(rest);
    (gap > before + 3).then(|| word_at(&text[gap..]).map(|length| (gap, length)))?
}

/// The length of the run of POSIX space the bytes start with.
fn spaces(text: &[u8]) -> usize {
    text.iter().take_while(|&&b| bash::is_space(b)).count()
}

/// The lines whose marker is split, by file and line, as part 3 of the bash reads them: the rest
/// of the line after its last `Verifies:` is identifiers that end in a comma or `and`, a comment's
/// closing mark or none after them; and the next line, one carriage return at its end dropped, is
/// identifiers only, behind a comment mark or none.
pub fn split(markers: &BTreeMap<String, Vec<u8>>) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    for (file, bytes) in markers {
        let lines = bash::awk_lines(bytes);
        for (i, line) in lines.iter().enumerate() {
            let Some(at) = line.windows(MARKER.len()).rposition(|w| w == MARKER) else {
                continue;
            };
            let continued = lines.get(i + 1).is_some_and(|next| {
                continuation().is_match(next.strip_suffix(b"\r").unwrap_or(next))
            });
            if continued && split_rest().is_match(&line[at + MARKER.len()..]) {
                found.push((file.clone(), i + 1));
            }
        }
    }
    found
}

/// The characters glibc's C.UTF-8 counts as `[[:space:]]` beyond ASCII, each as its UTF-8 bytes
/// and its code point: what a UTF-8 locale reads as space where `nuc` does not.
const UTF8_SPACES: &[(&[u8], &str)] = &[
    (b"\xe1\x9a\x80", "U+1680"),
    (b"\xe2\x80\x80", "U+2000"),
    (b"\xe2\x80\x81", "U+2001"),
    (b"\xe2\x80\x82", "U+2002"),
    (b"\xe2\x80\x83", "U+2003"),
    (b"\xe2\x80\x84", "U+2004"),
    (b"\xe2\x80\x85", "U+2005"),
    (b"\xe2\x80\x86", "U+2006"),
    (b"\xe2\x80\x88", "U+2008"),
    (b"\xe2\x80\x89", "U+2009"),
    (b"\xe2\x80\x8a", "U+200A"),
    (b"\xe2\x80\xa8", "U+2028"),
    (b"\xe2\x80\xa9", "U+2029"),
    (b"\xe2\x81\x9f", "U+205F"),
    (b"\xe3\x80\x80", "U+3000"),
];

/// The first character of the line that a UTF-8 locale reads as space and `nuc` does not.
fn utf8_space(line: &[u8]) -> Option<&'static str> {
    UTF8_SPACES
        .iter()
        .find(|(bytes, _)| bash::contains(line, bytes))
        .map(|&(_, name)| name)
}

/// Why the markers are not decided, if they are not: a line holding `Verifies:` with a character
/// that a UTF-8 locale reads as space, or the line after a marker whose rest the split check
/// matches. Either is read by the bash in the caller's locale,
/// and its reading there may differ from the C locale's.
pub fn unspaced(markers: &BTreeMap<String, Vec<u8>>) -> Option<String> {
    for (file, bytes) in markers {
        let lines = bash::awk_lines(bytes);
        for (i, line) in lines.iter().enumerate() {
            let Some(at) = bash::find(line, MARKER) else {
                continue;
            };
            let (n, what, space) = match utf8_space(line) {
                Some(space) => (i + 1, "a line with a 'Verifies:' marker", space),
                None if split_rest().is_match(&line[at + MARKER.len()..]) => {
                    match lines.get(i + 1).and_then(|next| utf8_space(next)) {
                        Some(space) => (
                            i + 2,
                            "the line after a marker that ends in a comma or 'and'",
                            space,
                        ),
                        None => continue,
                    }
                }
                None => continue,
            };
            return Some(format!(
                "{file}:{n}: {what} holds {space}, which the bash's [[:space:]] reads as a space \
                 under a UTF-8 locale and nuc does not — not decided"
            ));
        }
    }
    None
}

/// The identifiers of a marker, separated by spaces, commas, or `and`: the bash's `IDS_RE`.
const IDS: &str =
    r"[A-Z]+-[A-Za-z0-9_-]+(?:(?:[[:space:],]+|[[:space:]]+and[[:space:]]+)[A-Z]+-[A-Za-z0-9_-]+)*";

/// What may close a comment after a marker or its continuation, then the end: the bash's
/// `TRAIL_RE`, for C, HTML, OCaml, Haskell, Lua, and Python.
const TRAIL: &str = r#"[[:space:]]*(?:\*/|-->|\*\)|-\}|\]\]|"""|''')?[[:space:]]*$"#;

/// A comment mark a continuation may stand behind: the bash's `LEAD_RE`.
const LEAD: &str = r"(?:#+|//+!?|--+(?:\[\[)?|;+|/?\*+|%+|!+|'+|\(\*|<!--|\{-)";

/// The rest of a split marker after its colon: the bash's `SPLIT_RE`.
fn split_rest() -> &'static regex::bytes::Regex {
    static SPLIT: std::sync::OnceLock<regex::bytes::Regex> = std::sync::OnceLock::new();
    SPLIT.get_or_init(|| {
        regex::bytes::Regex::new(&format!(
            r"(?-u)^[[:space:]]*{IDS}(?:[[:space:]]*,|[[:space:]]+and){TRAIL}"
        ))
        .expect("a valid pattern")
    })
}

/// A line of identifiers only, behind a comment mark or none: the bash's `CONTINUED_RE`.
fn continuation() -> &'static regex::bytes::Regex {
    static CONTINUED: std::sync::OnceLock<regex::bytes::Regex> = std::sync::OnceLock::new();
    CONTINUED.get_or_init(|| {
        regex::bytes::Regex::new(&format!(
            r"(?-u)^[[:space:]]*(?:{LEAD}[[:space:]]*)?{IDS}[[:space:],]*{TRAIL}"
        ))
        .expect("a valid pattern")
    })
}

/// The length of the word a marker cites at the start of the bytes, as `[A-Z]+-[A-Za-z0-9_-]+`
/// matches there, longest: the rest of the word read whole, so that a malformed identifier is seen
/// as one.
fn word_at(text: &[u8]) -> Option<usize> {
    let capitals = text.iter().take_while(|b| b.is_ascii_uppercase()).count();
    if capitals == 0 || text.get(capitals) != Some(&b'-') {
        return None;
    }
    let rest = text[capitals + 1..]
        .iter()
        .take_while(|&&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        .count();
    (rest > 0).then_some(capitals + 1 + rest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{mark, verifies};

    fn ids(line: String) -> Vec<String> {
        cited(line.as_bytes())
            .into_iter()
            .map(|id| String::from_utf8_lossy(id).into_owned())
            .collect()
    }

    #[test]
    fn a_marker_reads_as_the_bash_pattern_reads_it() {
        let v = verifies();
        assert_eq!(
            ids(format!("x {v} G-1, Q-2\tG-3 and G-4")),
            ["G-1", "Q-2", "G-3", "G-4"]
        );
        assert_eq!(ids(format!("{v}G-1,,G-2")), ["G-1", "G-2"]);
        assert_eq!(ids(format!("{v} G-1 andG-2")), ["G-1"]);
        assert_eq!(ids(format!("{v} none; {v} Q-1 {v} G-2")), ["Q-1", "G-2"]);
        assert!(ids(format!("{v} g-1 verifies: G-1")).is_empty());
        assert_eq!(ids(format!("{v}\r\x0bG-1\r")), ["G-1"]);
    }

    #[test]
    fn a_marker_cites_each_word_of_capitals_and_a_hyphen_read_whole() {
        let v = verifies();
        let named = crate::testing::cat_id("SEC", "a-rule");
        let numbered = crate::testing::adr_id(3);
        assert_eq!(
            ids(format!("{v} {named}, G-1 {numbered} Q-2x")),
            [named.as_str(), "G-1", &numbered, "Q-2x"]
        );
        let long = crate::testing::cat_id("API", "a-b-c-d-e-f_G");
        assert_eq!(ids(format!("{v} {long}")), [long]);
        assert!(ids(format!("{v} Sec-a-rule G-1")).is_empty());
        assert!(ids(format!("{v} SEC- G-1")).is_empty());
        assert_eq!(ids(format!("{v} x {v}G-1")), ["G-1"]);
    }

    /// Verifies: API-markers-read-each-identifier
    #[test]
    fn a_marker_goes_on_after_the_clauses_of_an_identifier() {
        let v = verifies();
        let a = crate::testing::cat_id("API", "a-rule");
        assert_eq!(
            ids(format!(
                "{v} {a} \u{a7}1, G-6 and {a} \u{a7}2, \u{a7}3 Q-1,G-2"
            )),
            [a.as_str(), "G-6", &a, "Q-1", "G-2"]
        );
        let clauses: Vec<Vec<u32>> =
            marked(format!("{v} {a} \u{a7}1, G-6 {a} \u{a7}2, \u{a7}3").as_bytes())
                .into_iter()
                .flat_map(|marker| marker.ids.into_iter().map(|(_, clauses)| clauses))
                .collect();
        assert_eq!(clauses, [vec![1], vec![], vec![2, 3]]);
        // A clause sign without its number ends the marker, as before.
        assert_eq!(ids(format!("{v} {a} \u{a7}x, G-6")), [a]);
    }

    #[test]
    fn lines_are_numbered_as_grep_numbers_them() {
        // The marker stands on a last line without a newline, which awk reads as a line.
        let text = format!("a\n\n{}", mark("G-9").trim_end());
        assert_eq!(
            citations(&[("f".to_owned(), text.into_bytes())].into_iter().collect(),),
            [Citation {
                file: "f".to_owned(),
                line: 3,
                id: "G-9".to_owned()
            }]
        );
    }

    // `and` between spaces joins two identifiers as a comma does, and stops the marker where no
    // identifier follows it.
    #[test]
    fn and_joins_the_identifiers_of_a_marker() {
        let v = verifies();
        let line = format!("x {v} G-1, Q-2\tG-3 and G-4");
        assert_eq!(ids(line), ["G-1", "Q-2", "G-3", "G-4"]);
        assert_eq!(
            ids(format!("{v} G-1\tand\r\x0bQ-1 and G-2")),
            ["G-1", "Q-1", "G-2"]
        );
        for stop in [
            "G-1 and",
            "G-1 andQ-1",
            "G-1 and, Q-1",
            "G-1 , and Q-1",
            "G-1 and and Q-1",
            "G-1 AND Q-1",
        ] {
            let found = ids(format!("{v} {stop}"));
            assert_eq!(found, ["G-1"], "{stop}");
        }
        assert_eq!(ids(format!("{v} G-1 and {v} Q-1")), ["G-1", "Q-1"]);
        // A word stuck to `and` is read whole, and the marker goes on after it.
        assert_eq!(ids(format!("{v} G-1and Q-1")), ["G-1and", "Q-1"]);
    }

    fn split_lines(text: &str) -> Vec<usize> {
        split(
            &[("f".to_owned(), text.as_bytes().to_vec())]
                .into_iter()
                .collect(),
        )
        .into_iter()
        .map(|(_, line)| line)
        .collect()
    }

    // A line's second marker split over two lines is read from the last marker on.
    #[test]
    fn a_second_marker_split_is_read_from_the_last_marker_on() {
        let v = verifies();
        let id = crate::testing::cat_id("SEC", "a-rule");
        let text = format!("# {v} G-1. {v} G-1,\n# {id}\n");
        assert_eq!(split_lines(&text), [1]);
        let none = format!("# {v} none, {v} G-1,\n# {id}\n");
        assert_eq!(split_lines(&none), [1]);
        let one = format!("# {v} G-1,\n# {id}\n");
        assert_eq!(split_lines(&one), [1]);
    }

    // A marker is split where its line ends in a comma or `and` after its identifiers, a comment's
    // closing mark or none after them, and the next line holds identifiers only, behind a comment
    // mark or none.
    #[test]
    fn a_split_marker_is_read_as_the_bash_s_patterns_read_it() {
        let v = verifies();
        let id = crate::testing::cat_id("SEC", "a-rule");
        for (first, next) in [
            (format!("# {v} G-1,"), format!("# {id}")),
            (format!("# {v} G-1 and"), format!("# {id}")),
            (format!("// {v} G-1,"), format!("// {id}")),
            (format!("//! {v} G-1,"), format!("//! {id}")),
            (format!("# {v} G-1,"), format!("# {id}, Q-1,")),
            (format!("{v} G-1,"), format!("    {id}")),
            (format!("<!-- {v} G-1,"), format!("{id} -->")),
            (format!("<!-- {v} G-1, -->"), format!("<!-- {id} -->")),
            (format!("{{- {v} G-1,"), format!("{{- {id} -}}")),
            (format!("--[[ {v} G-1,"), format!("--[[ {id} ]]")),
            (format!("/* {v} G-1 and {id},"), format!(" * {id} */")),
            (format!("(* {v} G-1,\r"), format!("(* {id} *)\r")),
            (format!("% {v} G-1 ,"), format!("%% {id}")),
            (format!("; {v} G-1,"), format!(";; {id}")),
            (format!("' {v} G-1,"), format!("' {id}")),
            (format!("\"\"\" {v} G-1,"), format!("{id} \"\"\"")),
            (format!("x {v} G-1,"), format!("! {id}")),
        ] {
            assert_eq!(
                split_lines(&format!("{first}\n{next}\n")),
                [1],
                "{first} / {next}"
            );
        }
        for (first, next) in [
            (format!("# {v} G-1"), format!("# {id}")),
            (
                format!("# {v} G-1,"),
                format!("# {id} is what this test decides"),
            ),
            (format!("# {v} G-1,"), format!("check_it {id}")),
            (format!("# {v} G-1,,"), format!("# {id}")),
            (format!("# {v} G-1, x"), format!("# {id}")),
            (format!("# {v} G-1,"), String::new()),
            (format!("# {v} G-1 andx"), format!("# {id}")),
        ] {
            assert!(
                split_lines(&format!("{first}\n{next}\n")).is_empty(),
                "{first} / {next}"
            );
        }
        // The last line has no next line, and a next line without its newline is read.
        assert!(split_lines(&format!("# {v} G-1,\n")).is_empty());
        assert_eq!(split_lines(&format!("x\n# {v} G-1,\n# {id}")), [2]);
    }

    // A marker's line with a character a UTF-8 locale reads as space is not decided, and so is
    // the line after a split marker; the C locale's reading is no longer at stake elsewhere.
    #[test]
    fn a_space_of_a_utf8_locale_on_a_marker_s_line_is_not_decided() {
        let v = verifies();
        let files = |text: String| -> BTreeMap<String, Vec<u8>> {
            [("t.sh".to_owned(), text.into_bytes())]
                .into_iter()
                .collect()
        };
        let marker = files(format!("# {v}\u{3000}G-1\n"));
        assert_eq!(
            unspaced(&marker).as_deref(),
            Some(
                "t.sh:1: a line with a 'Verifies:' marker holds U+3000, which the bash's \
                 [[:space:]] reads as a space under a UTF-8 locale and nuc does not — not \
                 decided"
            )
        );
        let next = files(format!("# {v} G-1,\n#\u{3000}Q-1\n"));
        assert!(
            unspaced(&next)
                .unwrap()
                .starts_with("t.sh:2: the line after a marker")
        );
        for clean in [
            format!("# {v} G-1\n#\u{3000}Q-1\n"),
            "# \u{3000} no marker\n".to_owned(),
            format!("# {v} G-1\u{a0}and\u{2007}Q-1\n"),
        ] {
            assert_eq!(unspaced(&files(clean.clone())), None, "{clean}");
        }
        for (bytes, name) in UTF8_SPACES {
            let c = std::str::from_utf8(bytes).expect("UTF-8");
            let code = u32::from(c.chars().next().expect("a character"));
            assert_eq!(format!("U+{code:04X}"), *name);
        }
    }
}
