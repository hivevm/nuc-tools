//! What `--compact` prints of an ADR: an ADR of prose as its title, and an ADR that names a path
//! as its decision and the headings of its clauses (API-binding-adrs-prints-compact §3, §4).

use super::{Adr, Text};
use crate::adr;
use crate::bash;
use crate::markdown::Fence;

/// The last line of the compact report, which names the way to read an ADR's sections (§5).
pub(super) const LAST: &[u8] =
    b"\nRead an ADR's header, Decision, and Enforcement with: nuc sense binding-adrs --adr <ID>\n";

/// The row of an ADR of prose: its identifier and the heading of its file after the first colon;
/// the identifier alone where that is empty.
pub(super) fn prose_row(adr: &Adr) -> Vec<u8> {
    let mut row = adr::identifier(&adr.path);
    let heading = adr::title(&adr.text).map_or(&[][..], |line| &line[2..]);
    let title = heading
        .iter()
        .position(|&b| b == b':')
        .map_or(heading, |at| &heading[at + 1..])
        .trim_ascii();
    if !title.is_empty() {
        row.extend(b": ");
        row.extend(title);
    }
    row
}

/// An ADR that names a path: the line `=== <ID> ===`, its sentence that starts `We will` on one
/// line, and one line per heading of its Decision.
pub(super) fn print(out: &mut Vec<u8>, adr: &Adr) {
    let text = Text::of(&adr.text);
    out.extend(b"\n=== ");
    out.extend(adr::identifier(&adr.path));
    out.extend(b" ===\n");
    let decision = adr::section(text.stream(), "Decision");
    if let Some(sentence) = sentence(&decision) {
        out.extend(sentence);
        out.push(b'\n');
    }
    let mut fence = Fence::default();
    for line in decision {
        if fence.fenced(line) != 0 {
            continue;
        }
        if let Some(heading) = heading(line) {
            out.extend(heading);
            out.push(b'\n');
        }
    }
}

/// The sentence of the Decision that starts `We will`, its lines joined by a space: it ends at
/// the first `.` outside backticks that a blank or the end of a line follows, or at the end of
/// its paragraph. None where no line outside a fence holds `We will` at a word's start.
fn sentence(lines: &[&[u8]]) -> Option<Vec<u8>> {
    let mut fence = Fence::default();
    let mut out: Vec<u8> = Vec::new();
    let mut started = false;
    let mut code = false;
    for line in lines {
        let fenced = fence.fenced(line) != 0;
        let mut rest = line.trim_ascii();
        if !started {
            let Some(at) = start(line).filter(|_| !fenced) else {
                continue;
            };
            rest = line[at..].trim_ascii();
            started = true;
        } else if fenced || rest.is_empty() {
            break;
        } else {
            out.push(b' ');
        }
        for (i, &b) in rest.iter().enumerate() {
            out.push(b);
            if b == b'`' {
                code = !code;
            }
            let ends = rest
                .get(i + 1)
                .is_none_or(|&next| next == b' ' || next == b'\t');
            if b == b'.' && !code && ends {
                return Some(out);
            }
        }
    }
    started.then_some(out)
}

/// Where `We will` starts a word of the line.
fn start(line: &[u8]) -> Option<usize> {
    let mut from = 0;
    while let Some(at) = bash::find(&line[from..], b"We will") {
        let at = from + at;
        if at == 0 || matches!(line[at - 1], b' ' | b'\t' | b'*' | b'_') {
            return Some(at);
        }
        from = at + 1;
    }
    None
}

/// A heading of the Decision: the bold words that open a line at the margin, `<n>. **<words>**`
/// as `  §<n> <words>` and `- **<words>**` as `  - <words>`, a trailing `.` or `:` dropped.
fn heading(line: &[u8]) -> Option<Vec<u8>> {
    let (mut printed, rest) = if let Some(rest) = line.strip_prefix(b"- **") {
        (b"  - ".to_vec(), rest)
    } else {
        let digits = line.iter().take_while(|b| b.is_ascii_digit()).count();
        let rest = line[digits..]
            .strip_prefix(b". **")
            .filter(|_| digits > 0)?;
        let mut printed = "  §".as_bytes().to_vec();
        printed.extend(&line[..digits]);
        printed.push(b' ');
        (printed, rest)
    };
    let words = rest[..bash::find(rest, b"**")?].trim_ascii();
    let words = words
        .strip_suffix(b".")
        .or_else(|| words.strip_suffix(b":"))
        .unwrap_or(words)
        .trim_ascii_end();
    if words.is_empty() {
        return None;
    }
    printed.extend(words);
    Some(printed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies: API-binding-adrs-prints-compact
    #[test]
    fn a_heading_is_the_bold_words_that_open_a_line_at_the_margin() {
        let shown = |line: &str| heading(line.as_bytes()).map(|h| String::from_utf8(h).unwrap());
        assert_eq!(
            shown("1. **The option `--compact`.** It takes"),
            Some("  §1 The option `--compact`".to_owned())
        );
        assert_eq!(
            shown("12. **What it keeps:** x"),
            Some("  §12 What it keeps".to_owned())
        );
        assert_eq!(
            shown("- **Out of scope:**"),
            Some("  - Out of scope".to_owned())
        );
        for none in [
            "   - **indented**",
            "**bold alone**",
            "1. plain",
            ". **x**",
            "- **",
        ] {
            assert_eq!(shown(none), None, "{none}");
        }
    }

    /// Verifies: API-binding-adrs-prints-compact
    #[test]
    fn the_sentence_ends_at_a_full_stop_outside_backticks() {
        let lines: Vec<&[u8]> = vec![
            b"## Decision",
            b"",
            b"We will have `a.b. c` print",
            b"a line. Then more.",
            b"",
        ];
        assert_eq!(
            sentence(&lines).as_deref(),
            Some(&b"We will have `a.b. c` print a line."[..])
        );
        let unended: Vec<&[u8]> = vec![b"Here We will go", b"on", b"", b"no."];
        assert_eq!(sentence(&unended).as_deref(), Some(&b"We will go on"[..]));
        let none: Vec<&[u8]> = vec![b"SWe will not.", b"Nothing."];
        assert_eq!(sentence(&none), None);
    }
}
