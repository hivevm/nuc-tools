//! `nuc blobs <list>`: the writer of a blob list from the files of the working tree
//! (API-blob-lists-written-and-pinned). The core turns the bytes of a list and the blobs the shell
//! had
//! git compute into the new bytes, with no effect; the shell reads, hashes, and writes the one
//! file.

use std::collections::BTreeMap;
use std::fmt;

/// The rule a refusal of `nuc blobs` is keyed under, `[blobs/run:<reason>]`.
pub const RUN: &str = "blobs/run";

/// The reasons of a refusal, each a cause that keeps `nuc blobs` from writing
/// (API-blob-lists-written-and-pinned §6).
pub const RUN_REASONS: &[&str] = &["usage", "missing", "unreadable", "hash"];

/// The blob list of the base, which names each `NUC-` ADR and `AGENTS.md`.
pub const BASE: &str = "docs/adr/NUC.blobs";

/// The pin of the git hooks, whose blob lines name the hooks under `.githooks/`.
pub const HOOKS: &str = ".githooks/nuc.blobs";

/// The usage of the command.
pub const USAGE: &str = "usage: nuc blobs docs/adr/NUC.blobs|.githooks/nuc.blobs";

/// A refusal: nothing is written, and the run exits 2 with the key `[blobs/run:<reason>]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub reason: &'static str,
    pub message: String,
}

impl Refusal {
    pub fn new(reason: &'static str, message: impl Into<String>) -> Self {
        debug_assert!(RUN_REASONS.contains(&reason), "{reason}");
        Self {
            reason,
            message: message.into(),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} — not decided [{RUN}:{}]", self.message, self.reason)
    }
}

/// The list a run writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    /// `docs/adr/NUC.blobs`.
    Base,
    /// `.githooks/nuc.blobs`.
    Hooks,
}

impl List {
    /// The list the arguments name: one argument, one of the two paths from the root
    /// (API-blob-lists-written-and-pinned §1).
    pub fn parse(args: &[&str]) -> Result<Self, Refusal> {
        match args {
            [BASE] => Ok(List::Base),
            [HOOKS] => Ok(List::Hooks),
            _ => Err(Refusal::new("usage", USAGE)),
        }
    }

    /// Its path from the root.
    pub fn path(self) -> &'static str {
        match self {
            List::Base => BASE,
            List::Hooks => HOOKS,
        }
    }
}

/// The bytes of `docs/adr/NUC.blobs` for the blobs given, each `(name, blob)`: one line
/// `<blob> <name>` for each, in their order, which the shell gives as the byte order of the `NUC-`
/// names and then `AGENTS.md` (API-blob-lists-written-and-pinned §3).
pub fn base_list(blobs: &[(String, String)]) -> Vec<u8> {
    blobs
        .iter()
        .map(|(name, blob)| format!("{blob} {name}\n"))
        .collect::<String>()
        .into_bytes()
}

/// A line of `.githooks/nuc.blobs` as the writer reads it.
enum Line<'a> {
    /// A blob line: the bytes before its blob, its hook, and the bytes after the hook, a `\r`
    /// before the newline among them.
    Blob { hook: &'a str, after: &'a str },
    /// Any other line of a known form, kept byte for byte.
    Kept,
}

/// The form of a line of `.githooks/nuc.blobs`, without its newline: a comment, a blank line, the
/// `release` line, a `rule` line, or a blob line `<blob> <hook>`, the blob 40 or 64 hexadecimal
/// digits and the hook a name without `/`; none for any other.
fn line(text: &str) -> Option<Line<'_>> {
    let bare = text.strip_suffix('\r').unwrap_or(text);
    if bare.trim().is_empty()
        || bare.starts_with('#')
        || bare.starts_with("release ")
        || bare.starts_with("rule ")
    {
        return Some(Line::Kept);
    }
    let (blob, hook) = bare.split_once(' ')?;
    let hex = matches!(blob.len(), 40 | 64) && blob.bytes().all(|b| b.is_ascii_hexdigit());
    let named = !hook.is_empty() && !hook.contains(['/', '\\', ' ']) && hook != "." && hook != "..";
    (hex && named).then(|| Line::Blob {
        hook,
        after: &text[bare.len()..],
    })
}

/// The hooks the blob lines of `.githooks/nuc.blobs` name, in their order; a refusal
/// `unreadable` for a list that is no UTF-8 or holds a line of no known form
/// (API-blob-lists-written-and-pinned §4, §6).
pub fn hooks_named(list: &[u8]) -> Result<Vec<String>, Refusal> {
    let text = utf8(list)?;
    let mut hooks = Vec::new();
    for (n, text) in text.split('\n').enumerate() {
        match line(text) {
            Some(Line::Blob { hook, .. }) => hooks.push(hook.to_owned()),
            Some(Line::Kept) => {}
            None => {
                return Err(Refusal::new(
                    "unreadable",
                    format!(
                        "{HOOKS}:{}: a line that is no comment, release, rule, or '<blob> <hook>' line",
                        n + 1
                    ),
                ));
            }
        }
    }
    Ok(hooks)
}

/// The bytes of `.githooks/nuc.blobs` with the blob of each blob line replaced by the one `blobs`
/// gives its hook; every other line, and every byte of a blob line but its blob, stays as it was
/// (API-blob-lists-written-and-pinned §4). A hook without a blob is refused `hash`.
pub fn hooks_list(list: &[u8], blobs: &BTreeMap<String, String>) -> Result<Vec<u8>, Refusal> {
    hooks_named(list)?;
    let text = utf8(list)?;
    let mut out = Vec::with_capacity(list.len());
    for (n, text) in text.split('\n').enumerate() {
        if n > 0 {
            out.push(b'\n');
        }
        match line(text) {
            Some(Line::Blob { hook, after }) => {
                let blob = blobs.get(hook).ok_or_else(|| {
                    Refusal::new("hash", format!(".githooks/{hook}: no blob computed"))
                })?;
                out.extend_from_slice(format!("{blob} {hook}{after}").as_bytes());
            }
            _ => out.extend_from_slice(text.as_bytes()),
        }
    }
    Ok(out)
}

/// The list as UTF-8, or the refusal `unreadable`.
fn utf8(list: &[u8]) -> Result<&str, Refusal> {
    std::str::from_utf8(list).map_err(|_| Refusal::new("unreadable", format!("{HOOKS}: no UTF-8")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";

    /// Verifies: API-blob-lists-written-and-pinned
    #[test]
    fn the_argument_is_one_of_the_two_lists() {
        assert_eq!(List::parse(&[BASE]), Ok(List::Base));
        assert_eq!(List::parse(&[HOOKS]), Ok(List::Hooks));
        for bad in [&[][..], &["x"], &[BASE, HOOKS], &["./docs/adr/NUC.blobs"]] {
            assert_eq!(
                List::parse(bad).map_err(|r| r.reason),
                Err("usage"),
                "{bad:?}"
            );
        }
    }

    /// Verifies: API-blob-lists-written-and-pinned
    #[test]
    fn the_base_list_is_one_line_a_file_in_the_order_given() {
        let blobs = [
            ("NUC-a.md".to_owned(), A.to_owned()),
            ("AGENTS.md".to_owned(), B.to_owned()),
        ];
        assert_eq!(
            base_list(&blobs),
            format!("{A} NUC-a.md\n{B} AGENTS.md\n").into_bytes()
        );
        assert_eq!(base_list(&[]), b"");
    }

    /// Verifies: API-blob-lists-written-and-pinned
    #[test]
    fn the_hooks_list_changes_its_blobs_alone() {
        let list = format!(
            "# a comment\r\nrelease v0.16.0\n{A} pre-push\r\n\nrule hook/x\n{A} pre-commit"
        );
        let blobs: BTreeMap<String, String> = [
            ("pre-push".to_owned(), B.to_owned()),
            ("pre-commit".to_owned(), B.to_owned()),
        ]
        .into();
        assert_eq!(
            hooks_named(list.as_bytes()).unwrap(),
            ["pre-push", "pre-commit"]
        );
        assert_eq!(
            hooks_list(list.as_bytes(), &blobs).unwrap(),
            format!(
                "# a comment\r\nrelease v0.16.0\n{B} pre-push\r\n\nrule hook/x\n{B} pre-commit"
            )
            .into_bytes()
        );
        let missing: BTreeMap<String, String> = [("pre-push".to_owned(), B.to_owned())].into();
        assert_eq!(
            hooks_list(list.as_bytes(), &missing).map_err(|r| r.reason),
            Err("hash")
        );
    }

    /// Verifies: API-blob-lists-written-and-pinned
    #[test]
    fn a_line_of_no_known_form_or_no_utf8_is_unreadable() {
        for bad in [
            format!("{A}  pre-push\n"),
            format!("{A} ../x\n"),
            "abc pre-push\n".to_owned(),
            "something\n".to_owned(),
        ] {
            assert_eq!(
                hooks_named(bad.as_bytes()).map_err(|r| r.reason),
                Err("unreadable"),
                "{bad:?}"
            );
        }
        assert_eq!(
            hooks_named(b"\xff\n").map_err(|r| r.reason),
            Err("unreadable")
        );
        let refusal = Refusal::new("usage", USAGE).to_string();
        assert!(
            refusal.ends_with("— not decided [blobs/run:usage]"),
            "{refusal}"
        );
    }
}
