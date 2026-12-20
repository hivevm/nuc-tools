//! Markdown as the template's `scripts/check-docs.sh` reads it, line by line and byte by byte:
//! the inline links of a file outside fenced code, as its awk pass `scan_markdown` finds them,
//! and the target of one link, as its `link_target` reads it.

use crate::bash::{awk_lines, is_space};

/// `ADR_FENCE_AWK` of the template's `scripts/lib/adr.sh`: fenced code as its `fenced()` reads it.
#[derive(Debug, Default)]
pub struct Fence {
    open: Option<(u8, usize)>,
}

impl Fence {
    /// 2 on the line that opens a fence, 1 inside it and on the line that closes it, 0 elsewhere.
    pub fn fenced(&mut self, line: &[u8]) -> u8 {
        let t = &line[line.iter().take_while(|&&b| is_space(b)).count()..];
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

/// How a release reads the fenced code of a Markdown file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fences {
    /// Before v0.14.2: each line that opens with space or `>` and then three backquotes or tildes
    /// opens or closes a fence, whichever opened it; the headings are read inside a fence too.
    Toggled,
    /// From v0.14.2 on: as [`Fence`] reads it, one opened in a block quote after the marks of the
    /// quote and no further than the quote.
    Nested,
}

impl Fences {
    /// The reading of a release that nests the fences, or of one before it.
    pub fn nested(nests: bool) -> Self {
        if nests { Self::Nested } else { Self::Toggled }
    }
}

/// The lines of the file, numbered, each with whether `scan_markdown` of the bash reads it: it
/// stands outside every fence and is no line of one.
pub fn scanned_lines(text: &[u8], fences: Fences) -> Vec<(usize, &[u8], bool)> {
    let mut toggled = false;
    let mut fence = Fence::default();
    let mut quoted = false;
    awk_lines(text)
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            let read = match fences {
                Fences::Toggled if toggles_fence(line) => {
                    toggled = !toggled;
                    false
                }
                Fences::Toggled => !toggled,
                Fences::Nested => {
                    let content = quote_content(line);
                    if quoted && content.is_none() {
                        fence = Fence::default();
                    }
                    if fence.open.is_none() {
                        quoted = content.is_some();
                    }
                    fence.fenced(content.filter(|_| quoted).unwrap_or(line)) == 0
                }
            };
            (i + 1, line, read)
        })
        .collect()
}

/// What follows the marks of a block quote on the line, `^[[:space:]]*>[[:space:]>]*`; none where
/// it has none.
fn quote_content(line: &[u8]) -> Option<&[u8]> {
    let spaces = line.iter().take_while(|&&b| is_space(b)).count();
    (line.get(spaces) == Some(&b'>')).then(|| {
        let marks = line
            .iter()
            .take_while(|&&b| is_space(b) || b == b'>')
            .count();
        &line[marks..]
    })
}

/// Each inline link `[text](target)` of the file outside fenced code, with its line number.
pub fn links(text: &[u8], fences: Fences) -> Vec<(usize, &[u8])> {
    let mut found = Vec::new();
    for (n, line, read) in scanned_lines(text, fences) {
        if !read {
            continue;
        }
        let mut rest = line;
        while let Some((start, length)) = first_link(rest) {
            found.push((n, &rest[start..start + length]));
            rest = &rest[start + length..];
        }
    }
    found
}

/// Whether the line matches `^[[:space:]>]*(```|~~~)`.
fn toggles_fence(line: &[u8]) -> bool {
    let lead = line
        .iter()
        .take_while(|&&b| is_space(b) || b == b'>')
        .count();
    let rest = &line[lead..];
    rest.starts_with(b"```") || rest.starts_with(b"~~~")
}

/// The leftmost link `\[[^]]*\]\([^)]+\)` of the line, as its start and length.
fn first_link(line: &[u8]) -> Option<(usize, usize)> {
    (0..line.len())
        .filter(|&i| line[i] == b'[')
        .find_map(|start| {
            let close = start + 1 + line[start + 1..].iter().position(|&b| b == b']')?;
            if line.get(close + 1) != Some(&b'(') {
                return None;
            }
            let open = close + 1;
            let end = open + 1 + line[open + 1..].iter().position(|&b| b == b')')?;
            (end > open + 1).then_some((start, end + 1 - start))
        })
}

/// The text of a link, from its opening bracket to the first closing one.
pub fn link_text(link: &[u8]) -> &[u8] {
    let inner = link.strip_prefix(b"[").unwrap_or(link);
    inner
        .iter()
        .position(|&b| b == b']')
        .map_or(inner, |end| &inner[..end])
}

/// The target of a link, trimmed, an optional `"title"` or `'title'` after it removed.
pub fn link_target(link: &[u8]) -> &[u8] {
    let mut target = link;
    let close = link.iter().position(|&b| b == b']');
    if let Some(close) = close.filter(|&c| {
        link.starts_with(b"[") && link[c + 1..].starts_with(b"(") && link.ends_with(b")")
    }) {
        target = &link[close + 2..link.len() - 1];
    }
    let start = target
        .iter()
        .position(|&b| !is_space(b))
        .unwrap_or(target.len());
    let end = target
        .iter()
        .rposition(|&b| !is_space(b))
        .map_or(start, |i| i + 1);
    let target = &target[start..end];
    let path_end = target
        .iter()
        .position(|&b| is_space(b))
        .unwrap_or(target.len());
    let title = &target[path_end..];
    let title = &title[title.iter().take_while(|&&b| is_space(b)).count()..];
    let quoted = |q: u8| {
        title.len() >= 2
            && title[0] == q
            && title[title.len() - 1] == q
            && !title[1..title.len() - 1].contains(&q)
    };
    if path_end > 0 && path_end < target.len() && (quoted(b'"') || quoted(b'\'')) {
        &target[..path_end]
    } else {
        target
    }
}

/// The leftmost link of the line, as its start and length, for a check that cuts a line at its
/// links.
pub fn leftmost_link(line: &[u8]) -> Option<(usize, usize)> {
    first_link(line)
}

/// A relative link of a Markdown file, as check 3 reads it: its line, its target, the path the
/// bash tests for it, joined to the file's directory as text and not resolved, and its fragment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub line: usize,
    pub target: Vec<u8>,
    /// The path relative to the root, as `${dir}/${path}` with the root's prefix taken off;
    /// none for an anchor into the file itself.
    pub path: Option<String>,
    pub fragment: Option<Vec<u8>>,
}

/// The template's placeholder in a link of `docs/adr/template.md`.
pub const PLACEHOLDER: &[u8] = b"<CAT>";

/// The relative links of the Markdown file at `file`, a path from the root: every link outside
/// fences but those to `http://`, `https://`, and `mailto:`, and those whose target carries the
/// template's `placeholder`.
pub fn relative_targets(
    file: &str,
    text: &[u8],
    placeholder: &[u8],
    fences: Fences,
) -> Vec<Target> {
    let dir = file.rsplit_once('/').map(|(dir, _)| dir);
    links(text, fences)
        .into_iter()
        .filter_map(|(line, link)| {
            let target = link_target(link);
            let skipped = [&b"http://"[..], b"https://", b"mailto:"]
                .iter()
                .any(|p| target.starts_with(p))
                || crate::bash::contains(target, placeholder);
            if skipped {
                return None;
            }
            let hash = target.iter().position(|&b| b == b'#');
            let path_part = &target[..hash.unwrap_or(target.len())];
            let fragment = hash.map(|at| target[at + 1..].to_vec());
            let path = (!path_part.is_empty()).then(|| {
                let path_part = String::from_utf8_lossy(path_part);
                match dir {
                    Some(dir) => format!("{dir}/{path_part}"),
                    None => path_part.into_owned(),
                }
            });
            Some(Target {
                line,
                target: target.to_vec(),
                path,
                fragment,
            })
        })
        .collect()
}

/// The anchor of each ATX heading of the file, as the bash's extract_heading_slugs makes it:
/// lower case, every byte but `a-z 0-9 space _ -` dropped, then a hyphen for each space. Where the
/// fences nest, a heading inside one has none.
pub fn heading_slugs(text: &[u8], fences: Fences) -> Vec<Vec<u8>> {
    let mut fence = Fence::default();
    awk_lines(text)
        .into_iter()
        .filter(|line| fences == Fences::Toggled || fence.fenced(line) == 0)
        .filter_map(|line| {
            let hashes = line.iter().take_while(|&&b| b == b'#').count();
            let spaces = line[hashes..].iter().take_while(|&&b| is_space(b)).count();
            if hashes == 0 || spaces == 0 || hashes > 6 {
                return None;
            }
            let text = strip_closing(&line[hashes + spaces..]);
            Some(
                text.iter()
                    .map(u8::to_ascii_lowercase)
                    .filter(|b| {
                        b.is_ascii_lowercase()
                            || b.is_ascii_digit()
                            || matches!(b, b' ' | b'_' | b'-')
                    })
                    .map(|b| if b == b' ' { b'-' } else { b })
                    .collect(),
            )
        })
        .collect()
}

/// The heading text without a closing run, as `sub(/[[:space:]]+#*[[:space:]]*$/, "")` takes the
/// leftmost such run that reaches the end.
fn strip_closing(text: &[u8]) -> &[u8] {
    let after_spaces = text
        .iter()
        .rposition(|&b| !is_space(b))
        .map_or(0, |i| i + 1);
    let after_hashes = text[..after_spaces]
        .iter()
        .rposition(|&b| b != b'#')
        .map_or(0, |i| i + 1);
    let before = text[..after_hashes]
        .iter()
        .rposition(|&b| !is_space(b))
        .map_or(0, |i| i + 1);
    if after_hashes < after_spaces && before < after_hashes {
        &text[..before]
    } else if after_spaces < text.len() {
        &text[..after_spaces]
    } else {
        text
    }
}

/// Whether a fragment is a line anchor `Lnn` or `Lnn-Lmm`, as the bash's pattern
/// `^L([0-9]+)(-L([0-9]+))?$` matches it.
pub fn is_line_anchor(fragment: &[u8]) -> bool {
    line_numbers(fragment).is_some()
}

/// The digits of a line anchor's start and end, the end the start's when the anchor names one
/// line.
fn line_numbers(fragment: &[u8]) -> Option<(&[u8], &[u8])> {
    let digits = |s: &[u8]| !s.is_empty() && s.iter().all(u8::is_ascii_digit);
    let rest = fragment.strip_prefix(b"L")?;
    let (start, end) = match rest.iter().position(|&b| b == b'-') {
        Some(dash) => (&rest[..dash], rest[dash + 1..].strip_prefix(b"L")?),
        None => (rest, rest),
    };
    (digits(start) && digits(end)).then_some((start, end))
}

/// Whether a fragment `Lnn` or `Lnn-Lmm` names lines of the file, a last line without a newline
/// counted, compared as bash's `((…))` compares them; none when the fragment is no line anchor.
/// Where `exact` does not say so, the line after the last newline counts even where the file ends
/// in one, as the bash before v0.14.0 counts it.
pub fn line_anchor_resolves(fragment: &[u8], text: &[u8], exact: bool) -> Option<bool> {
    let (start, end) = line_numbers(fragment)?;
    let (Some(start), Some(end)) = (
        crate::bash::bash_number(start),
        crate::bash::bash_number(end),
    ) else {
        return Some(false);
    };
    let lines = text.iter().filter(|&&b| b == b'\n').count() as i64;
    // `$(tail -c 1 "$file")` is empty for a newline and for a NUL byte, which bash drops.
    let unterminated = text.last().is_some_and(|&b| b != b'\n' && b != 0);
    let last = lines.wrapping_add(i64::from(!exact || unterminated));
    Some(start >= 1 && end >= start && end <= last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_found_outside_fences_leftmost_and_in_turn() {
        let text = b"See [a](x.md) and [b](y.md#s).\n```\n[c](z.md)\n```\n> ~~~\n[d](w.md)\n> ~~~\n[[e]](v.md) [f] (u) [g]()\n[x [y](z)\n";
        let found: Vec<(usize, &[u8])> = links(text, Fences::Toggled);
        assert_eq!(
            found,
            [
                (1, &b"[a](x.md)"[..]),
                (1, &b"[b](y.md#s)"[..]),
                (9, &b"[x [y](z)"[..])
            ]
        );
    }

    /// Where the fences nest, a fence ends at a run of its own mark as long as the one that opened
    /// it, or with the block quote it opened in, and a backquote after an opening run opens none.
    #[test]
    fn a_nested_fence_is_read_as_markdown_reads_it() {
        let read = |text: &str, fences| -> Vec<usize> {
            scanned_lines(text.as_bytes(), fences)
                .into_iter()
                .filter_map(|(n, _, read)| read.then_some(n))
                .collect()
        };
        for (text, nested, toggled) in [
            ("````\n```\na\n````\nb", &[5][..], &[3][..]),
            ("```\n~~~\n```\nb", &[4], &[]),
            ("```sh\n```sh\n```\nb", &[4], &[]),
            ("```a`b\nc", &[1, 2], &[]),
            ("> ```\n> a\nb\n> ```\nc", &[3, 5], &[5]),
            ("> ```\n> ```\nb", &[3], &[3]),
            ("```\n> ```\na\n```\nb", &[5], &[3]),
            (">> ~~~\n> ~~~\nb", &[3], &[3]),
        ] {
            assert_eq!(read(text, Fences::Nested), nested, "nested: {text}");
            assert_eq!(read(text, Fences::Toggled), toggled, "toggled: {text}");
        }
        let text = b"# A\n```\n# B\n```\n> ```\n# C\n";
        assert_eq!(heading_slugs(text, Fences::Nested), [b"a", b"c"]);
        assert_eq!(heading_slugs(text, Fences::Toggled), [b"a", b"b", b"c"]);
    }

    #[test]
    fn the_target_is_trimmed_and_loses_its_title() {
        assert_eq!(link_target(b"[a]( x.md )"), b"x.md");
        assert_eq!(link_target(b"[a](x.md \"The title\")"), b"x.md");
        assert_eq!(link_target(b"[a](x.md 'The title')"), b"x.md");
        assert_eq!(link_target(b"[a](x.md title)"), b"x.md title");
        assert_eq!(link_text(b"[ADR-x](y.md)"), b"ADR-x");
    }
    #[test]
    fn heading_slugs_are_made_as_the_awk_makes_them() {
        let text = b"# Title ##\n## Bar & Done ##\n### C#\n#### C# \n##### Title#\n####### Seven\n#NoSpace\n## 3. ADR rules\n#\tTab\n## \xc3\x9cber\n";
        let slugs: Vec<Vec<u8>> = heading_slugs(text, Fences::Toggled);
        let expected: [&[u8]; 8] = [
            b"title",
            b"bar--done",
            b"c",
            b"c",
            b"title",
            b"3-adr-rules",
            b"tab",
            b"ber",
        ];
        assert_eq!(slugs, expected.map(<[u8]>::to_vec));
    }

    #[test]
    fn a_line_anchor_names_lines_a_last_one_without_newline_counted() {
        assert_eq!(line_anchor_resolves(b"L2", b"a\nb\nc", true), Some(true));
        assert_eq!(line_anchor_resolves(b"L1-L3", b"a\nb\nc", true), Some(true));
        assert_eq!(line_anchor_resolves(b"L4", b"a\nb\nc", true), Some(false));
        assert_eq!(
            line_anchor_resolves(b"L3-L2", b"a\nb\nc\n", true),
            Some(false)
        );
        // The line after a last newline is none, but for the bash before v0.14.0. A NUL byte at the
        // end is none to bash, which drops it.
        for text in [&b"a\nb\nc\n"[..], b"a\nb\nc\n\0"] {
            assert_eq!(line_anchor_resolves(b"L4", text, true), Some(false));
            assert_eq!(line_anchor_resolves(b"L4", text, false), Some(true));
            assert_eq!(line_anchor_resolves(b"L5", text, false), Some(false));
        }
        assert_eq!(line_anchor_resolves(b"L0", b"a\n", true), Some(false));
        assert_eq!(line_anchor_resolves(b"top", b"a\n", true), None);
        let eight = b"1\n2\n3\n4\n5\n6\n7\n8\n";
        assert_eq!(line_anchor_resolves(b"L010", eight, true), Some(true));
        assert_eq!(line_anchor_resolves(b"L012", eight, true), Some(false));
        assert_eq!(line_anchor_resolves(b"L09", eight, true), Some(false));
        assert_eq!(line_anchor_resolves(b"L5-L09", eight, true), Some(false));
        assert_eq!(
            line_anchor_resolves(b"L99999999999999999999", eight, true),
            Some(false)
        );
        assert_eq!(
            line_anchor_resolves(b"L18446744073709551617", eight, true),
            Some(true)
        );
    }

    #[test]
    fn relative_targets_join_the_directory_and_skip_the_web_and_placeholders() {
        let text = b"[a](../x.md#s) [b](#top) [c](https://e.invalid) [d](mailto:m) [e](NNNN-x.md) [f](y/)\n";
        let found = relative_targets("docs/adr/0001-a.md", text, b"NNNN", Fences::Nested);
        let paths: Vec<Option<&str>> = found.iter().map(|t| t.path.as_deref()).collect();
        assert_eq!(paths, [Some("docs/adr/../x.md"), None, Some("docs/adr/y/")]);
        assert_eq!(found[0].fragment.as_deref(), Some(&b"s"[..]));
        assert_eq!(
            relative_targets("README.md", b"[a](x.md)\n", b"NNNN", Fences::Nested)[0]
                .path
                .as_deref(),
            Some("x.md")
        );
    }
}
