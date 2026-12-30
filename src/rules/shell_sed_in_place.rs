//! The rule `shell/sed-in-place` of the template's `scripts/check-shell.sh` of v0.14.5, ported as
//! ARCH-rules-ported-gh-for-settings decides: it reads the text of the shell scripts git lists, as
//! the bash read it, and is off until `nuc.toml` names it. A script is a file whose path ends in
//! `.sh`, or a file under `.githooks/` but its blob lists; a file the blob list of the hooks pins
//! is no text file of the run. It reads no line whose first character after its indentation is `#`.
//! `shell/grep-q-pipefail` reads the scripts by the same functions.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::finding::Finding;

pub const RULE_ID: &str = "shell/sed-in-place";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["flag"],
    explain: "A shell script calls no GNU sed in place, sed -i, which BSD sed on macOS reads as \
              taking the next word as a suffix. It reads the .sh files git lists and the files \
              under .githooks/ but its blob lists, a line whose first character is # left out. \
              A line fails where sed stands at its start or after ;, &, |, (, a backtick, or a \
              blank, and its option words -<letters> hold one that ends in i before a blank or the \
              line's end, or --in-place. sed -i.bak passes, as both seds read the suffix. It reads \
              text, so a flag after a script passes and a sed -i inside a string fails. The rule is \
              off until the rules of nuc.toml name it (ARCH-rules-ported-gh-for-settings §2).",
    decides: &["ARCH-rules-ported-gh-for-settings §2"],
    reads: &[Input::TextFiles],
    since: EARLIEST,
    check,
};

/// Whether the rules read the file at `path`: a `.sh` file, or one under `.githooks/` but a blob
/// list (ARCH-rules-ported-gh-for-settings §1).
pub(super) fn script(path: &str) -> bool {
    path.ends_with(".sh") || (path.starts_with(".githooks/") && !path.ends_with(".blobs"))
}

/// The lines of the text the rules read, each with its number: no line whose first character
/// after its indentation is `#`, and none that is no valid UTF-8, which no pattern of either rule
/// matches but in its ASCII words.
pub(super) fn lines(text: &[u8]) -> impl Iterator<Item = (usize, String)> + '_ {
    text.split(|&b| b == b'\n')
        .enumerate()
        .map(|(i, line)| (i + 1, String::from_utf8_lossy(line).into_owned()))
        .filter(|(_, line)| !line.trim_start().starts_with('#'))
}

/// The words after a command at `rest`, separated by blanks, a carriage return among them as the
/// bash's `[[:space:]]` reads it, up to and with the first that is no option of letters.
pub(super) fn words(rest: &str) -> Vec<&str> {
    const BLANKS: [char; 3] = [' ', '\t', '\r'];
    let mut found = Vec::new();
    let mut at = rest;
    loop {
        let trimmed = at.trim_start_matches(BLANKS);
        if trimmed.len() == at.len() || trimmed.is_empty() {
            return found;
        }
        let end = trimmed.find(BLANKS).unwrap_or(trimmed.len());
        let word = &trimmed[..end];
        found.push(word);
        at = &trimmed[end..];
        let letters = word
            .strip_prefix('-')
            .is_some_and(|tail| !tail.is_empty() && tail.chars().all(|c| c.is_ascii_alphabetic()));
        if !letters {
            return found;
        }
    }
}

/// Whether the line calls `sed` in place (ARCH-rules-ported-gh-for-settings §2).
pub fn in_place(line: &str) -> bool {
    line.match_indices("sed").any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let starts = before.is_none_or(|c| matches!(c, ';' | '&' | '|' | '(' | '`' | ' ' | '\t'));
        starts
            && words(&line[at + 3..]).into_iter().any(|word| {
                word.starts_with("--in-place")
                    || word.strip_prefix('-').is_some_and(|tail| {
                        tail.ends_with('i') && tail.chars().all(|c| c.is_ascii_alphabetic())
                    })
            })
    })
}

/// The findings of `shell/sed-in-place`.
fn check(inputs: &Inputs) -> Outcome {
    let mut found = Vec::new();
    for (file, text) in inputs.text_files.iter().filter(|(file, _)| script(file)) {
        for (n, _) in lines(text).filter(|(_, line)| in_place(line)) {
            found.push(Finding {
                rule: RULE_ID,
                reason: "flag",
                file: file.clone(),
                line: Some(n),
                message: "GNU sed's in-place flag does not run on macOS; write through a \
                          temporary file instead, in place so FILE keeps its mode: sed 'SCRIPT' \
                          FILE > FILE.tmp && cat FILE.tmp > FILE && rm FILE.tmp"
                    .to_owned(),
            });
        }
    }
    found.into()
}

#[cfg(test)]
mod tests {
    //! Verifies: ARCH-rules-ported-gh-for-settings
    use super::*;

    #[test]
    fn sed_in_place_reads_the_forms_the_adr_names() {
        for line in [
            "sed -i 's/a/b/' f",
            "sed -i '' 's/a/b/' f",
            "sed -Ei 's/a/b/' f",
            "sed -n -i 's/a/b/' f",
            "x; sed -i s f",
            "x && sed -i s f",
            "y | sed -i s f",
            "(sed -i s f)",
            "`sed -i s f`",
            "sed --in-place s f",
            "sed -i",
            "sed -i\r",
            "echo \"a sed -i s f\"",
        ] {
            assert!(in_place(line), "{line}");
        }
        for line in [
            "sed -i.bak 's/a/b/' f",
            "sed -e s/a/b/ -i f",
            "parsed -i f",
            "sed 's/a/b/' f > f.tmp",
            "sed -E 's/a/b/' f",
            "echo \"sed -i s f\"",
            "sed -ix s f",
        ] {
            assert!(!in_place(line), "{line}");
        }
    }

    fn found(check: fn(&Inputs) -> Outcome, files: &[(&str, &str)]) -> Vec<String> {
        let mut inputs = Inputs::default();
        for (path, text) in files {
            inputs
                .text_files
                .insert((*path).to_owned(), text.as_bytes().to_vec());
        }
        check(&inputs)
            .findings
            .into_iter()
            .map(|f| format!("{}:{} {}", f.file, f.line.unwrap_or(0), f.rule))
            .collect()
    }

    #[test]
    fn the_rules_read_scripts_and_hooks_and_no_comment_line() {
        let text = "#!/usr/bin/env bash\nset -o pipefail\n  # sed -i s f | grep -q a\nsed -i s f\n\
                    x | grep -q a\n";
        let files = [
            ("a.sh", text),
            (".github/scripts/b.sh", text),
            (".githooks/pre-push", text),
            (".githooks/nuc.blobs", text),
            ("a.py", text),
        ];
        assert_eq!(
            found(check, &files),
            [
                ".githooks/pre-push:4 shell/sed-in-place",
                ".github/scripts/b.sh:4 shell/sed-in-place",
                "a.sh:4 shell/sed-in-place"
            ]
        );
        assert_eq!(
            found(super::super::shell_grep_q_pipefail::RULE.check, &files),
            [
                ".githooks/pre-push:5 shell/grep-q-pipefail",
                ".github/scripts/b.sh:5 shell/grep-q-pipefail",
                "a.sh:5 shell/grep-q-pipefail"
            ]
        );
        // Without pipefail, the pipe has grep's status.
        assert_eq!(
            found(
                super::super::shell_grep_q_pipefail::RULE.check,
                &[("a.sh", "#!/usr/bin/env bash\nx | grep -q a\n")]
            ),
            Vec::<String>::new()
        );
    }
}
