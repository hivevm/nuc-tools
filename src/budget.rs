//! The reading of the template's `scripts/check-budget.sh`, which the rules `budget/list` and
//! `budget/size` share here, beside them, so that no rule module calls another: the items of the
//! rule text, the lines of `docs/budget.txt`, and the words of an item as the bash counts them,
//! by bytes itself.

use std::collections::{BTreeMap, BTreeSet};

use crate::bash::{awk_lines, byte_words, is_space};

/// The list of the counts, under the root: from template release v0.15.0, which ships no
/// `scripts/`, it stands in `docs/` (API-rules-read-list-without-scripts §4).
pub const LIST: &str = "docs/budget.txt";

/// The ADR the check's messages cite, the template's, which this repository does not carry. It is
/// assembled so that this file cites none: a copied message's identifier is no citation of this
/// record (TEST-copies-keep-foreign-identifiers §2).
pub const ADR: &str = concat!("NUC-", "rule-text-is-budgeted");

/// What the budget check reads: the list, and the items of the rule text the tree has.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Budget {
    /// The bytes of the list where it is a file, as `-f` finds it.
    pub list: Option<Vec<u8>>,
    /// Each item of the rule text the tree has, by its path as a line names it: `AGENTS.md` where
    /// it is a file, `.agents/skills/<name>/` for each directory there whose name starts with no
    /// `.`, and `docs/adr/NUC-<slug>.md` for each file there; with the bytes the bash hands
    /// `wc -w` where it counts the item, the ADR's file whole, and none where it does not.
    pub items: BTreeMap<String, Option<Vec<u8>>>,
}

/// A line of the list that is no comment and not blank, by its number from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line<'a> {
    /// `<count> <item>`: the digits and the item, as the bash's regular expression takes them.
    Entry {
        number: usize,
        want: &'a [u8],
        item: &'a [u8],
    },
    /// Any other line.
    Malformed { number: usize, line: &'a [u8] },
}

/// The lines of the list as the bash reads them with `while IFS= read -r line || [[ -n "$line" ]]`,
/// an unterminated last line kept: each that `^[[:space:]]*(#|$)` matches is skipped, and each
/// other one is an entry where `^([0-9]+)\ ([^ ]+)$` matches it under `LC_ALL=C`. The shell refuses
/// a list with a NUL byte, which `read` drops.
pub fn lines(list: &[u8]) -> Vec<Line<'_>> {
    let mut found = Vec::new();
    for (i, line) in awk_lines(list).into_iter().enumerate() {
        let number = i + 1;
        let rest = &line[line.iter().take_while(|&&b| is_space(b)).count()..];
        if rest.is_empty() || rest[0] == b'#' {
            continue;
        }
        let digits = line.iter().take_while(|b| b.is_ascii_digit()).count();
        let item = line.get(digits + 1..).unwrap_or_default();
        if digits > 0
            && line.get(digits) == Some(&b' ')
            && !item.is_empty()
            && !item.contains(&b' ')
        {
            found.push(Line::Entry {
                number,
                want: &line[..digits],
                item,
            });
        } else {
            found.push(Line::Malformed { number, line });
        }
    }
    found
}

/// The items the entries of the list name, for the shell, which reads the text of an item only
/// where the bash counts it.
pub fn listed(list: &[u8]) -> BTreeSet<Vec<u8>> {
    lines(list)
        .into_iter()
        .filter_map(|line| match line {
            Line::Entry { item, .. } => Some(item.to_vec()),
            Line::Malformed { .. } => None,
        })
        .collect()
}

/// Whether the item is one of the base, which every project keeps as the template's
/// (NUC-base-is-fixed): `AGENTS.md`, or a `NUC-` ADR.
pub fn is_base_item(name: &str) -> bool {
    name == "AGENTS.md"
        || name
            .strip_prefix("docs/adr/NUC-")
            .is_some_and(|rest| rest.ends_with(".md") && !rest.contains('/'))
}

/// The `NUC-` ADRs of the tree that are no item of the rule text: an ADR is one only while its
/// status reads neither superseded nor rejected, as `docs/adr-refs` reads a status
/// (API-budget-holds-adrs-in-force §2). The status is read from the text the shell read, which it
/// reads wherever the budget counts the ADR; an ADR it did not read is counted by no rule.
pub fn no_items(budget: &Budget) -> BTreeSet<String> {
    let record: crate::adr::Dir = budget
        .items
        .iter()
        .filter_map(|(name, text)| Some((name.strip_prefix("docs/adr/")?, text.as_ref()?)))
        .map(|(name, text)| (name.to_owned(), text.clone()))
        .collect();
    crate::adr::named_inactive_paths(&record)
}

/// The item of the tree the bytes name, if they name one that is an item: none of `no_items`.
pub fn item<'a>(
    budget: &'a Budget,
    no_items: &BTreeSet<String>,
    name: &[u8],
) -> Option<(&'a str, Option<&'a [u8]>)> {
    let name = std::str::from_utf8(name).ok()?;
    budget
        .items
        .get_key_value(name)
        .filter(|(name, _)| !no_items.contains(*name))
        .map(|(name, text)| (name.as_str(), text.as_deref()))
}

/// The words of the item as `words` of the bash counts them, by [`byte_words`]: the Decision and
/// the Enforcement of an ADR without their headings, every other item whole; or why `nuc` does not
/// decide them.
pub fn words(name: &str, text: Option<&[u8]>) -> Result<u64, String> {
    let Some(text) = text else {
        return Err(format!(
            "{name}: the shell did not read the item the budget check counts — not decided"
        ));
    };
    Ok(if name.ends_with('/') || !name.starts_with("docs/adr/") {
        byte_words(text)
    } else {
        byte_words(&crate::adr::rule_text(text))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_are_read_as_the_bash_s_patterns_read_them() {
        let list = b"# c\n \t\x0b\x0c\r\n  # indented\n3 AGENTS.md\n3\n3 a b\n 3 a\n03 a\n3  a\nx a\n3 a\t\r\n3 \xff\n a\n AGENTS.md\nlast 1";
        let read: Vec<String> = lines(list)
            .iter()
            .map(|line| match line {
                Line::Entry { number, want, item } => format!(
                    "{number} {} [{}]",
                    String::from_utf8_lossy(want),
                    String::from_utf8_lossy(item)
                ),
                Line::Malformed { number, line } => {
                    format!("{number} malformed {}", String::from_utf8_lossy(line))
                }
            })
            .collect();
        assert_eq!(
            read,
            [
                "4 3 [AGENTS.md]",
                "5 malformed 3",
                "6 malformed 3 a b",
                "7 malformed  3 a",
                "8 03 [a]",
                "9 malformed 3  a",
                "10 malformed x a",
                "11 3 [a\t\r]",
                "12 3 [\u{fffd}]",
                "13 malformed  a",
                "14 malformed  AGENTS.md",
                "15 malformed last 1",
            ]
        );
        assert!(lines(b"").is_empty());
        assert_eq!(
            listed(b"1 a\n2 b\nx\n"),
            [b"a".to_vec(), b"b".to_vec()].into()
        );
    }
}
