//! The rule `shell/grep-q-pipefail` of the template's `scripts/check-shell.sh` of v0.14.5, ported
//! as ARCH-rules-ported-gh-for-settings decides: it reads the scripts as `shell/sed-in-place` does,
//! and only one that sets `pipefail`, and is off until `nuc.toml` names it.

use super::shell_sed_in_place::{lines, script, words};
use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::finding::Finding;

pub const RULE_ID: &str = "shell/grep-q-pipefail";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["pipe"],
    explain: "A shell script that sets pipefail pipes into no grep -q, which exits at its match \
              before the producer has written its last line, so the pipe fails under load. It \
              reads the .sh files git lists and the files under .githooks/ but its blob lists, a \
              line whose first character is # left out, and only a file with a line that holds \
              pipefail before a comment. A line fails where a single |, not ||, is followed by grep \
              and option words -<letters> among which is --quiet, --silent, or one of letters \
              with a q, as -q, -Fq, and -qE. The rule is off until the rules of nuc.toml name it \
              (ARCH-rules-ported-gh-for-settings §3).",
    decides: &["ARCH-rules-ported-gh-for-settings §3"],
    reads: &[Input::TextFiles],
    since: EARLIEST,
    check,
};

/// Whether the line pipes into `grep -q` (ARCH-rules-ported-gh-for-settings §3).
pub fn quiet_pipe(line: &str) -> bool {
    line.match_indices('|').any(|(at, _)| {
        if line[..at].ends_with('|') {
            return false;
        }
        let rest = line[at + 1..].trim_start_matches([' ', '\t']);
        let Some(rest) = rest.strip_prefix("grep") else {
            return false;
        };
        words(rest).into_iter().any(|word| {
            word.starts_with("--quiet")
                || word.starts_with("--silent")
                || word.strip_prefix('-').is_some_and(|tail| {
                    tail.chars()
                        .take_while(char::is_ascii_alphabetic)
                        .any(|c| c == 'q')
                })
        })
    })
}

/// Whether the text sets `pipefail`: a line holds the word before a `#` that starts a comment,
/// one at the line's start or after a blank (ARCH-rules-ported-gh-for-settings §3).
pub fn sets_pipefail(text: &[u8]) -> bool {
    text.split(|&b| b == b'\n').any(|line| {
        let line = String::from_utf8_lossy(line);
        let comment = line
            .char_indices()
            .find(|&(i, c)| c == '#' && (i == 0 || line[..i].ends_with([' ', '\t'])))
            .map_or(line.len(), |(i, _)| i);
        line[..comment].contains("pipefail")
    })
}

/// The findings of `shell/grep-q-pipefail`.
fn check(inputs: &Inputs) -> Outcome {
    let mut found = Vec::new();
    for (file, text) in inputs.text_files.iter().filter(|(file, _)| script(file)) {
        if !sets_pipefail(text) {
            continue;
        }
        for (n, _) in lines(text).filter(|(_, line)| quiet_pipe(line)) {
            found.push(Finding {
                rule: RULE_ID,
                reason: "pipe",
                file: file.clone(),
                line: Some(n),
                message: "a pipe into grep -q fails under pipefail when grep exits at its match \
                          before the producer has written its last line; read the input whole \
                          instead: grep -q PATTERN <<< \"$(PRODUCER)\", or count with grep -c"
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
    fn grep_q_reads_a_single_pipe_into_its_quiet_options() {
        for line in [
            "x | grep -q a",
            "x |grep -Fq a",
            "x | grep -qE a",
            "x | grep -E -q a",
            "x | grep --quiet a",
            "x | grep --silent a",
        ] {
            assert!(quiet_pipe(line), "{line}");
        }
        for line in [
            "x || grep -q a f",
            "x | grep -c a",
            "grep -q a <<< \"$(x)\"",
            "x | grep a -q",
            "x | grepq -q a",
        ] {
            assert!(!quiet_pipe(line), "{line}");
        }
    }

    #[test]
    fn a_file_sets_pipefail_on_a_line_that_holds_it_before_a_comment() {
        assert!(sets_pipefail(b"set -euo pipefail\n"));
        assert!(sets_pipefail(b"n=${#a[@]}; set -o pipefail\n"));
        assert!(sets_pipefail(b"set +o pipefail\n"));
        assert!(!sets_pipefail(b"# set -o pipefail\nx\n"));
        assert!(!sets_pipefail(b"x # pipefail\n"));
    }
}
