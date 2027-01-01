//! `docs/adr-applies-paths` (API-applies-paths-stand-in-backticks): the *Applies to* of a proposed
//! project ADR names each path in backticks, since `nuc sense binding-adrs` reads a path only
//! there. A path is a word outside the code spans that holds a `/`, is a file name with an
//! extension, or names a file the tree tracks. `nuc` has no bash check of this kind, and no
//! template release names the rule, so it ships off.

use super::{EARLIEST, Input, Inputs, Rule};
use crate::adr::{self, show};
use crate::bash;
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/adr-applies-paths";

/// The ADR that decides the rule, which its message cites.
pub const ADR: &str = "API-applies-paths-stand-in-backticks";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["bare"],
    explain: "The Applies to of a proposed project ADR, a file directly in docs/adr/ whose status \
              line holds 🟡 and whose name starts with no NUC-, names each path in backticks: nuc \
              sense binding-adrs reads a path of the field only in a code span, so a bare path \
              hides the ADR from a session that asks for the ADRs of that path. The field is read \
              with its continuation lines, from an ADR git tracks or not. A word outside the code \
              spans, its brackets, quotes, stars, and end marks trimmed, is a path where it holds \
              a '/', is a file name with an extension that starts with a letter, such as \
              deny.toml, or names a file the tree tracks, such as Makefile; single letters \
              between dots, such as e.g., are an abbreviation. Each path fails at its line, each \
              time it stands. An accepted ADR is not read. The rule ships off: it runs only where \
              the rules of nuc.toml name it, and no template release names it \
              (API-applies-paths-stand-in-backticks).",
    // The ADR joins once it is accepted: an entry of `decides` names an accepted ADR.
    decides: &[],
    reads: &[Input::Adr, Input::Tracked],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// The opening of the field, as the header writes it.
const FIELD: &[u8] = b"- **Applies to:**";

/// Each path the *Applies to* of a proposed project ADR names outside backticks.
fn check(inputs: &Inputs) -> Vec<Finding> {
    let mut found = Vec::new();
    for name in adr::category_names(&inputs.adr) {
        // The template ships its own ADRs, which a project does not edit (NUC-base-is-fixed §1).
        if name.starts_with("NUC-") {
            continue;
        }
        let text = &inputs.adr[name];
        let header = adr::named_header(text, None);
        let status = header.field("Status").unwrap_or(b"");
        if !bash::contains(status, "🟡".as_bytes()) {
            continue;
        }
        for (line, word, item) in bare_paths(text, &inputs.tracked) {
            found.push(Finding {
                rule: RULE_ID,
                reason: "bare",
                file: format!("docs/adr/{name}"),
                line: Some(line),
                message: format!(
                    "the Applies to names the path '{word}' outside backticks, in the item \
                     '{item}' — write it as `{word}`, since nuc sense binding-adrs reads only a \
                     path in backticks ({ADR})"
                ),
            });
        }
    }
    found
}

/// One byte of the field's value: the byte, its line, and whether a code span holds it.
struct Byte {
    byte: u8,
    line: usize,
    span: bool,
}

/// The value of the *Applies to* of the text, its first line after the label and each
/// continuation line after it, a newline between them, each byte with its line.
fn value(text: &[u8]) -> Vec<Byte> {
    let lines = bash::awk_lines(text);
    // The header ends at the first `## ` heading, as `src/adr.rs` reads a header field.
    let header = lines
        .iter()
        .position(|line| line.starts_with(b"## "))
        .unwrap_or(lines.len());
    let Some(first) = lines[..header]
        .iter()
        .position(|line| line.starts_with(FIELD))
    else {
        return Vec::new();
    };
    let mut value = Vec::new();
    for (n, line) in lines.iter().enumerate().skip(first) {
        let part = if n == first {
            &line[FIELD.len()..]
        } else if adr::continues(line) {
            value.push(Byte {
                byte: b'\n',
                line: n,
                span: false,
            });
            line
        } else {
            break;
        };
        value.extend(part.iter().map(|&byte| Byte {
            byte,
            line: n + 1,
            span: false,
        }));
    }
    // Each code span, from a backtick to the next, is a mark that holds no word.
    let mut open = None;
    for i in 0..value.len() {
        if value[i].byte != b'`' {
            continue;
        }
        match open.take() {
            None => open = Some(i),
            Some(start) => value[start..=i].iter_mut().for_each(|b| b.span = true),
        }
    }
    value
}

/// The bytes of the value from the first index up to the second.
type Range = (usize, usize);

/// Each path of the *Applies to* of the text outside backticks: the line that holds it, the word,
/// and the item of the field it stands in.
fn bare_paths(
    text: &[u8],
    tracked: &std::collections::BTreeSet<Vec<u8>>,
) -> Vec<(usize, String, String)> {
    let value = value(text);
    // The words and the commas outside the code spans, in order, each by its range.
    let mut parts: Vec<Range> = Vec::new();
    let mut i = 0;
    while i < value.len() {
        let at = &value[i];
        if at.span || bash::is_space(at.byte) {
            i += 1;
            continue;
        }
        if at.byte == b',' {
            parts.push((i, i + 1));
            i += 1;
            continue;
        }
        let start = i;
        while i < value.len()
            && !value[i].span
            && !bash::is_space(value[i].byte)
            && value[i].byte != b','
        {
            i += 1;
        }
        parts.push((start, i));
    }
    let bytes = |(from, to): Range| -> Vec<u8> { value[from..to].iter().map(|b| b.byte).collect() };
    // The items, split at each comma and each word `and`, each by its range and its words.
    let mut items: Vec<(Range, Vec<Range>)> = Vec::new();
    let mut from = 0;
    let mut words = Vec::new();
    for &part in &parts {
        let text = bytes(part);
        if text == b"," || text == b"and" {
            items.push(((from, part.0), std::mem::take(&mut words)));
            from = part.1;
        } else {
            words.push(part);
        }
    }
    items.push(((from, value.len()), words));
    let mut found = Vec::new();
    for (range, words) in items {
        for word in words {
            let raw = bytes(word);
            let trimmed = stripped(&raw);
            if is_path(trimmed, tracked) {
                found.push((value[word.0].line, show(trimmed), shown(&bytes(range))));
            }
        }
    }
    found
}

/// The item as a message shows it: its blanks at each end cut, and each run of blanks inside it
/// one space.
fn shown(item: &[u8]) -> String {
    let words: Vec<String> = item
        .split(|&b| bash::is_space(b))
        .filter(|word| !word.is_empty())
        .map(show)
        .collect();
    words.join(" ")
}

/// The word without the brackets, the quotes, and the stars of emphasis at either end, nor the
/// marks that end a clause at its end.
fn stripped(word: &[u8]) -> &[u8] {
    const WRAPS: &[u8] = b"()[]{}<>\"'`*";
    const ENDS: &[u8] = b".,;:!?";
    let mut word = word;
    while let Some((&first, rest)) = word.split_first()
        && WRAPS.contains(&first)
    {
        word = rest;
    }
    while let Some((&last, rest)) = word.split_last()
        && (WRAPS.contains(&last) || ENDS.contains(&last))
    {
        word = rest;
    }
    word
}

/// Whether the trimmed word is a path: it holds a `/`, is a file name with an extension, or names
/// a file the tree tracks; a word of single letters between dots is an abbreviation.
fn is_path(word: &[u8], tracked: &std::collections::BTreeSet<Vec<u8>>) -> bool {
    if word.is_empty() || is_abbreviation(word) {
        return false;
    }
    word.contains(&b'/') || is_file_name(word) || tracked.contains(word)
}

/// Whether the word is single letters between dots, such as `e.g`.
fn is_abbreviation(word: &[u8]) -> bool {
    word.split(|&b| b == b'.')
        .all(|part| part.len() == 1 && part[0].is_ascii_alphabetic())
        && word.contains(&b'.')
}

/// Whether the word is a file name with an extension: letters, digits, `_`, `.`, and `-`, no `.`
/// or `-` first, and after its last dot letters and digits that start with a letter.
fn is_file_name(word: &[u8]) -> bool {
    let named = word
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'));
    let Some(dot) = word.iter().rposition(|&b| b == b'.') else {
        return false;
    };
    let extension = &word[dot + 1..];
    named
        && !matches!(word[0], b'.' | b'-')
        && extension.first().is_some_and(u8::is_ascii_alphabetic)
        && extension.iter().all(u8::is_ascii_alphanumeric)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words a path and not.
    #[test]
    fn a_path_holds_a_slash_an_extension_or_names_a_tracked_file() {
        let tracked = [b"Makefile".to_vec()].into();
        for word in [
            "crates/",
            "/run/x/node.sock",
            "deny.toml",
            "rust-toolchain.toml",
            "Makefile",
            "a_b.rs",
        ] {
            assert!(is_path(word.as_bytes(), &tracked), "{word}");
        }
        for word in [
            "e.g", "i.e", "4.4", "v0.19.0", "Justfile", ".hidden", "-x.md", "a.", "a.1x", "the",
        ] {
            assert!(!is_path(word.as_bytes(), &tracked), "{word}");
        }
        assert_eq!(stripped(b"(**deny.toml**)."), b"deny.toml");
        assert_eq!(stripped(b".github/"), b".github/");
    }
}
