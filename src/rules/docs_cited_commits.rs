//! `docs/cited-commits` (API-cited-commits-reachable, API-cited-template-commits-pass): a tracked
//! Markdown file under `docs/`, a `NUC-` ADR aside, cites no commit that neither `HEAD` nor a ref
//! under `refs/template/` reaches, such as one a rebase rewrote. The core reads the words of 7 to
//! 40 lower-case hex digits; the shell asks git which object each names, whether `HEAD` reaches
//! each commit, whether a ref of the template reaches each that `HEAD` does not, and whether the
//! clone is shallow, and hands the answers over as values (ARCH-core-folds-index-rows). No
//! template release names the rule, so it ships off.

use std::collections::{BTreeMap, BTreeSet};

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/cited-commits";

/// The ADR that decides the rule, which its message cites.
pub const ADR: &str = "API-cited-commits-reachable";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["unreachable", "shallow"],
    explain: "A Markdown file git tracks under docs/, a NUC- ADR aside, cites no commit that HEAD \
              does not reach, such as one a rebase rewrote. The rule reads each word, a run of \
              letters, digits, and '_', of 7 to 40 lower-case hex digits, in a code span too. git \
              answers which object each names, as cat-file --batch-check does; a word of more \
              than one object, a blob, a tree, and a tag pass. A commit HEAD does not reach, as \
              merge-base --is-ancestor answers, fails as unreachable, but one a ref under \
              refs/template/ reaches passes as the template's, in a shallow clone too. In a \
              shallow clone, which cannot tell an ancestor beyond its end from a commit no branch \
              holds, such a commit and a word of no object fail as shallow; elsewhere a word of \
              no object passes. So the rule needs a clone that is not shallow. An untracked file, \
              a file outside docs/, and one that is no Markdown are not read. The rule ships off: \
              it runs only where the rules of nuc.toml name it (API-cited-commits-reachable, \
              API-cited-template-commits-pass).",
    decides: &["API-cited-commits-reachable"],
    reads: &[Input::CitedCommits],
    since: EARLIEST,
    check,
};

/// The documents the rule reads and what git answers for the words they hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cited {
    /// Each document the rule reads, by its path, as the working tree holds it.
    pub files: BTreeMap<String, Vec<u8>>,
    /// The commit each word names, by the word: only a word that names one commit.
    pub commits: BTreeMap<String, String>,
    /// Whether `HEAD` reaches each commit, by its id.
    pub reached: BTreeMap<String, bool>,
    /// The commits `HEAD` does not reach that a ref under `refs/template/` reaches, by their id:
    /// the template's (API-cited-template-commits-pass).
    pub template: BTreeSet<String>,
    /// The words that name no object, as `cat-file --batch-check` answers `missing`.
    pub missing: BTreeSet<String>,
    /// Whether the repository is shallow; asked only where a commit is not reached or a word
    /// names no object.
    pub shallow: bool,
}

/// Whether the rule reads the tracked path: a Markdown file under `docs/`, but a `NUC-` ADR.
pub fn reads(path: &str) -> bool {
    let nuc = path
        .strip_prefix("docs/adr/NUC-")
        .is_some_and(|rest| !rest.contains('/'));
    path.starts_with("docs/") && path.ends_with(".md") && !nuc
}

/// The words of the text the rule reads, each with its line: a run of letters, digits, and `_`
/// of 7 to 40 characters, each a digit or one of `a` to `f`.
pub fn words(text: &[u8]) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (n, line) in text.split(|&b| b == b'\n').enumerate() {
        for word in line.split(|&b| !(b.is_ascii_alphanumeric() || b == b'_')) {
            if (7..=40).contains(&word.len())
                && word
                    .iter()
                    .all(|&b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                found.push((n + 1, String::from_utf8_lossy(word).into_owned()));
            }
        }
    }
    found
}

/// The distinct words of the documents, which the shell asks git for.
pub fn asked(files: &BTreeMap<String, Vec<u8>>) -> BTreeSet<String> {
    files
        .values()
        .flat_map(|text| words(text))
        .map(|(_, word)| word)
        .collect()
}

/// Each word of a document that names a commit `HEAD` does not reach, and in a shallow clone each
/// that names no object.
fn check(inputs: &Inputs) -> Outcome {
    let cited = &inputs.cited;
    let mut findings = Vec::new();
    for (path, text) in &cited.files {
        for (line, word) in words(text) {
            let Some(commit) = cited.commits.get(&word) else {
                // A clone by `--depth` lacks the ancestors beyond its end (Q-1).
                if cited.shallow && cited.missing.contains(&word) {
                    findings.push(Finding {
                        rule: RULE_ID,
                        reason: "shallow",
                        file: path.clone(),
                        line: Some(line),
                        message: format!(
                            "cites '{word}', which names no object in this shallow clone, where \
                             it may name an ancestor beyond its end — fetch the whole history \
                             ({ADR})"
                        ),
                    });
                }
                continue;
            };
            let Some(&reached) = cited.reached.get(commit) else {
                return Outcome {
                    refusal: Some(format!(
                        "{RULE_ID}: git was not asked whether HEAD reaches {commit} — not decided"
                    )),
                    ..Outcome::default()
                };
            };
            if reached || cited.template.contains(commit) {
                continue;
            }
            let (reason, why) = if cited.shallow {
                (
                    "shallow",
                    "which HEAD does not reach in this shallow clone, where git cannot tell an \
                     ancestor beyond its end from a commit no branch holds — fetch the whole \
                     history",
                )
            } else {
                (
                    "unreachable",
                    "which HEAD does not reach, as after a rebase rewrote it or where another \
                     branch holds it — cite the commit this branch holds",
                )
            };
            findings.push(Finding {
                rule: RULE_ID,
                reason,
                file: path.clone(),
                line: Some(line),
                message: format!("cites the commit '{word}', {why} ({ADR})"),
            });
        }
    }
    findings.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A word ends at any byte but a letter, a digit, and `_`; only 7 to 40 lower-case hex
    /// digits are read, decimal digits alone among them.
    #[test]
    fn a_word_is_seven_to_forty_lower_case_hex_digits() {
        let text = format!(
            "a-abcdef0 `1234567` g1234567 1234567z ABCDEF0 abcdef 0123456_x\n{} {}\n",
            "a".repeat(40),
            "b".repeat(41)
        );
        let read: Vec<(usize, String)> = words(text.as_bytes());
        assert_eq!(
            read,
            [
                (1, "abcdef0".to_owned()),
                (1, "1234567".to_owned()),
                (2, "a".repeat(40)),
            ]
        );
    }

    /// The Markdown files under `docs/` are read, a `NUC-` ADR directly in `docs/adr/` aside.
    #[test]
    fn the_rule_reads_the_markdown_under_docs_but_the_nuc_adrs() {
        for path in [
            "docs/x.md",
            "docs/a/b.md",
            "docs/adr/OPS-x.md",
            "docs/adr/old/NUC-x.md",
        ] {
            assert!(reads(path), "{path}");
        }
        for path in [
            "docs/adr/NUC-x.md",
            "docs/x.txt",
            "README.md",
            "x/docs/y.md",
        ] {
            assert!(!reads(path), "{path}");
        }
    }
}
