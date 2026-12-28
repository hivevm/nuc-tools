//! The rule `boundary/core` of the template's `scripts/check-boundary.sh`: no code
//! line of a core script calls `gh`, the host's CLI (`cli`), or names the adapter's directory
//! `.github/` (`adapter`).
//!
//! The lines are read as the bash reads them under `LC_ALL=C`, as the parity harness ran it:
//! those `grep -nF -e gh -e .github/` gives, numbered as grep numbers them; a line whose first
//! non-blank byte is `#` skipped; a trailing comment cut at the first blank followed by `#`; and
//! what is left matched byte by byte against the bash's extended regular expressions `cli_re`,
//! `default_re`, and `assign_re`. Quotes are read as code, as the bash reads them, its two known
//! gaps included: a pattern in a string that matches a call is one, and a ` #` in a string cuts
//! the line there.
//!
//! A blank is every Unicode white space character, as `char::is_whitespace` decides it, so that
//! no such space hides a call (API-boundary-core-reads-unicode-blanks): each one outside ASCII is
//! read as the byte of a space before the line is read. A byte of no UTF-8 is read as the bash
//! read it, as no blank and no letter; a letter, a digit, and `_` of a name stay ASCII.
use std::borrow::Cow;
use std::sync::OnceLock;

use regex::bytes::Regex;

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::bash::{awk_lines, contains, is_space};
use crate::finding::Finding;

pub const RULE_ID: &str = "boundary/core";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["cli", "adapter"],
    explain: "No code line of a core script calls gh, the host's CLI, or names the adapter's \
              directory .github/. A blank is any Unicode white space character. The core scripts \
              are each file of .githooks/, each script *.sh \
              under .agents/skills/, and a project's own scripts/*.sh and files of scripts/lib/, \
              the self-tests test-*.sh left out. A call is gh as a command at the start of a line \
              or after ';', '&', '|', '(', '$(', or a backtick, past the words and assignments \
              that may stand before a command; gh as the default of a variable; or gh assigned to \
              a variable. A comment line and a trailing comment are not read, and quotes are read \
              as code. A line that must call the host or read its files belongs in the adapter's \
              directory, .github/ for GitHub, its scripts under .github/scripts/.",
    decides: &["NUC-host-is-an-adapter §5"],
    reads: &[Input::CoreScripts],
    since: EARLIEST,
    check,
};

/// The ADR the check's messages cite, the template's, which this repository does not carry. It is
/// assembled so that this file cites none: a copied message's identifier is no citation of this
/// record (TEST-copies-keep-foreign-identifiers §2).
const ADR: &str = concat!("NUC-", "host-is-an-adapter");

/// The adapter's directory and its slash, which the bash's `grep -F` looks for.
const ADAPTER: &[u8] = b".github/";

/// The words that may stand before a command, then the assignments: the bash's `prefix`.
const PREFIX: &str = r"(?:(?:if|then|else|elif|do|while|until|!|\{|exec|command|env|time|xargs|[A-Za-z_][A-Za-z0-9_]*=[^[:space:]]*)[[:space:]]+)";

/// The bash's `cli_re`, `default_re`, and `assign_re`, in that order, as `[[ =~ ]]` matches them
/// under `LC_ALL=C`: byte by byte, the classes those of ASCII.
fn calls() -> &'static [Regex; 3] {
    static CALLS: OnceLock<[Regex; 3]> = OnceLock::new();
    CALLS.get_or_init(|| {
        let call = format!(r"(?-u)(?:^|[;&|(`])[[:space:]]*{PREFIX}*gh(?:[[:space:]);|&`]|$)");
        let default = r"(?-u)\$\{[A-Za-z_][A-Za-z0-9_]*:?[-=]gh\}";
        let assign =
            r#"(?-u)(?:^|[^A-Za-z0-9_])[A-Za-z_][A-Za-z0-9_]*=["']?gh["']?(?:[[:space:]);|&`]|$)"#;
        [call.as_str(), default, assign].map(|re| Regex::new(re).expect("a valid pattern"))
    })
}

/// The code of a line the bash reads, or none for a comment line: the line cut before its first
/// blank followed by `#`, as `${line%%[[:space:]]#*}` cuts it. A comment line behind blanks would
/// be cut to its leading blanks, which match no pattern, so the comment branch decides only a `#`
/// in the first column; the cut must stay the bash's for both.
fn code(line: &[u8]) -> Option<&[u8]> {
    match line.iter().position(|&b| !is_space(b)) {
        Some(at) if line[at] == b'#' => None,
        _ => {
            let cut = line
                .windows(2)
                .position(|pair| is_space(pair[0]) && pair[1] == b'#');
            Some(cut.map_or(line, |at| &line[..at]))
        }
    }
}

/// The line with each Unicode white space character outside ASCII read as the byte of a space,
/// the only blank the patterns know besides the other five of POSIX; a byte of no UTF-8 is kept.
fn blanks_as_spaces(line: &[u8]) -> Cow<'_, [u8]> {
    if line.is_ascii() {
        return Cow::Borrowed(line);
    }
    let mut read = Vec::with_capacity(line.len());
    for chunk in line.utf8_chunks() {
        for c in chunk.valid().chars() {
            if !c.is_ascii() && c.is_whitespace() {
                read.push(b' ');
            } else {
                let mut buf = [0; 4];
                read.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            }
        }
        read.extend_from_slice(chunk.invalid());
    }
    Cow::Owned(read)
}

/// The reasons the bash gives a line of a core script, in its order.
fn reasons(line: &[u8]) -> Vec<&'static str> {
    let mut reasons = Vec::new();
    let line = blanks_as_spaces(line);
    let Some(code) = code(&line) else {
        return reasons;
    };
    if calls().iter().any(|re| re.is_match(code)) {
        reasons.push("cli");
    }
    if contains(code, ADAPTER) {
        reasons.push("adapter");
    }
    reasons
}

/// A finding as the bash words it.
fn finding(reason: &'static str, file: &str, line: usize) -> Finding {
    let message = match reason {
        "cli" => format!(
            "calls gh, the host's CLI — a core script needs no host; the call belongs in the \
             adapter's directory, .github/scripts/ for GitHub ({ADR} §5)"
        ),
        _ => format!(
            "names the adapter's directory .github/ — a core script reads no file of the host; the \
             reading belongs in a script of the adapter, under .github/scripts/ ({ADR} §5)"
        ),
    };
    Finding {
        rule: RULE_ID,
        reason,
        file: file.to_owned(),
        line: Some(line),
        message,
    }
}

fn check(inputs: &Inputs) -> Outcome {
    let mut findings = Vec::new();
    for (path, text) in &inputs.core_scripts {
        // Only a line that holds gh or the directory can break the rule, as grep finds them.
        if !contains(text, b"gh") && !contains(text, ADAPTER) {
            continue;
        }
        // grep reads a file with a NUL byte as binary, which it reports on the standard output or
        // the standard error and with or without the lines before the byte, by its version.
        if text.contains(&0) {
            return Outcome {
                refusal: Some(format!(
                    "{path}: holds a NUL byte and gh or .github/, which grep reads as binary and \
                     reports by its version — not decided"
                )),
                ..Outcome::default()
            };
        }
        for (at, line) in awk_lines(text).into_iter().enumerate() {
            for reason in reasons(line) {
                findings.push(finding(reason, path, at + 1));
            }
        }
    }
    findings.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs(files: &[(&str, &[u8])]) -> Inputs {
        Inputs {
            core_scripts: files
                .iter()
                .map(|(path, text)| ((*path).to_owned(), text.to_vec()))
                .collect(),
            ..Inputs::default()
        }
    }

    fn keys(outcome: &Outcome) -> Vec<String> {
        outcome
            .findings
            .iter()
            .map(|f| format!("{}:{} {}", f.file, f.line.unwrap_or(0), f.reason))
            .collect()
    }

    /// Each line with the reasons the template's bash of v0.13.1 gives it under `LC_ALL=C`, run on
    /// a file of these lines as `scripts/check-x.sh`; but a Unicode white space character outside
    /// ASCII is a blank here, where the bash read its bytes as none.
    const LINES: &[(&[u8], &[&str])] = &[
        (b"gh pr list", &["cli"]),
        (b"    gh api x", &["cli"]),
        (b"true;gh api x", &["cli"]),
        (b"true && gh api x", &["cli"]),
        (b"echo x |gh api x", &["cli"]),
        (b"body=\"$(gh pr view 1)\"", &["cli"]),
        (b"x=`gh api y`", &["cli"]),
        (b"GH=\"${GH:-gh}\"", &["cli"]),
        (b": \"${GH:=gh}\"", &["cli"]),
        (b"GH=\"${GH-gh}\"", &["cli"]),
        (b"GH=\"${GH=gh}\"", &["cli"]),
        (b"GH=gh;\"$GH\" api x", &["cli"]),
        (b"local cli=\"gh\"", &["cli"]),
        (b"local cli='gh'", &["cli"]),
        (b"env A=1 B=2 gh api x", &["cli"]),
        (b"GH_PAGER= gh api x", &["cli"]),
        (b"if ! gh api x;then :;fi", &["cli"]),
        (b"{ gh api x;}", &["cli"]),
        (b"gh", &["cli"]),
        (b"gh\r", &["cli"]),
        (b"x;\tgh\tapi", &["cli"]),
        (b"xargs -0 gh api", &[]),
        (b"time -p gh api", &[]),
        (b"sudo gh api", &[]),
        (b"nohup gh api x", &[]),
        (b"\"gh\" api", &[]),
        (b"'gh' api", &[]),
        (b"\\gh api", &[]),
        (b"x=$(  gh)", &["cli"]),
        (b"a=b=c gh", &["cli"]),
        (b"a=\xff gh", &["cli"]),
        (b"9a=1 gh", &[]),
        (b"if then else gh x", &["cli"]),
        (b"ifgh x", &[]),
        (b"high=1;ghost=2", &[]),
        (b"sigh;echo sigh", &[]),
        (b"NAME=ghost;branch=gh-pages", &[]),
        (b"gh-pages -d dist;git push origin gh-pages", &[]),
        (b"if ghost;then sigh;fi", &[]),
        (b"x=gh_y", &[]),
        (b"x=ghx", &[]),
        (b"x=gh)", &["cli"]),
        (b"gh|jq .", &["cli"]),
        (b"gh&", &["cli"]),
        (b"x=`gh`", &["cli"]),
        (b"x=gh y", &["cli"]),
        (b"x=gh|y", &["cli"]),
        (b"x=gh&", &["cli"]),
        (b"x=gh`", &["cli"]),
        (b"x=\"gh", &["cli"]),
        (b"x=gh\"", &["cli"]),
        (b"x=\"gh'", &["cli"]),
        (b"x=\"\"gh", &[]),
        (b"_x=gh", &["cli"]),
        (b"\xffx=gh", &["cli"]),
        (b"9x=gh", &[]),
        (b"${x:+gh}", &[]),
        (b"${x::-gh}", &[]),
        (b"${9:-gh}", &[]),
        (b"${x:-gh }", &[]),
        (b"${x:-gh}", &["cli"]),
        (b"grep -E '(^|;)gh ' x", &[]),
        (b"if (c ~ word(\"gh[[:space:]]+api\")) return \"api\"", &[]),
        (b"echo \"use gh\"", &[]),
        (b"echo 'x;gh api'", &["cli"]),
        (b"echo \"a # b\";gh api x", &[]),
        (b"echo \"a#b\";gh api x", &["cli"]),
        (b"git log # then gh pr list on .github/x", &[]),
        (b"git log #gh", &[]),
        (b"git log\t# gh", &[]),
        (b"git log;# gh", &[]),
        (b"git log;#gh", &[]),
        (b"# gh pr list reads .github/x", &[]),
        (b"   # gh api", &[]),
        (b"\t\x0b\x0c\r# gh api", &[]),
        (b"#!/usr/bin/env gh", &[]),
        (b"cat .github/CODEOWNERS", &["adapter"]),
        (b"cat .github/x # a comment", &["adapter"]),
        (b"cat .github", &[]),
        (b"cat .GITHUB/x", &[]),
        (b"gh api .github/x", &["cli", "adapter"]),
        (
            b"echo \"Not a gate: .github/workflows/release.yml\"",
            &["adapter"],
        ),
        (b"x=a.github/", &["adapter"]),
        (b"gh\xa0api", &[]),
        (b"gh\xe2\x80\x83api", &["cli"]),
        (b"\xe2\x80\x83gh api", &["cli"]),
        (b"\xc2\x85gh api", &["cli"]),
        (b"x;\x0bgh\x0capi", &["cli"]),
        (b"(gh api x)", &["cli"]),
        (b"!gh api x", &[]),
        (b"! gh api x", &["cli"]),
        (b"{gh api x", &[]),
        (b"a=1 if gh", &["cli"]),
        (b"x && command env time gh", &["cli"]),
        (b"x &&command gh", &["cli"]),
        (b"x | while gh", &["cli"]),
        (b"x|&gh", &["cli"]),
        (b"exec  gh", &["cli"]),
        (b"execgh", &[]),
        (b"eval gh", &[]),
    ];

    /// Each line of [`LINES`] gets the reasons the bash gives it.
    #[test]
    fn each_line_gets_the_reasons_of_the_bash() {
        for (line, want) in LINES {
            assert_eq!(
                reasons(line),
                *want,
                "{}",
                String::from_utf8_lossy(line).escape_debug()
            );
        }
    }

    /// Every Unicode white space character is a blank, in the patterns, in the skip of a comment
    /// line, and in the cut of a trailing comment; a byte of no UTF-8 is read as before.
    /// Verifies: API-boundary-core-reads-unicode-blanks
    #[test]
    fn a_unicode_space_is_a_blank_and_a_byte_of_no_utf8_is_read_as_before() {
        let lines: &[(&[u8], &[&str])] = &[
            ("gh\u{2003}api".as_bytes(), &["cli"]),
            ("\u{2003}gh api".as_bytes(), &["cli"]),
            ("gh\u{a0}api".as_bytes(), &["cli"]),
            ("\u{85}gh api".as_bytes(), &["cli"]),
            ("x=gh\u{2003}y".as_bytes(), &["cli"]),
            ("A=1\u{2003}gh api".as_bytes(), &["cli"]),
            ("x;\u{3000}gh\u{2028}api".as_bytes(), &["cli"]),
            ("\u{2003}# gh api".as_bytes(), &[]),
            ("git log\u{2003}# gh".as_bytes(), &[]),
            ("cat .github/x\u{a0}# a comment".as_bytes(), &["adapter"]),
            ("a=x\u{2003}y gh".as_bytes(), &[]),
            ("gh\u{200b}api".as_bytes(), &[]),
            ("a\u{e9}=gh".as_bytes(), &[]),
            (b"\xffx=gh", &["cli"]),
            (b"a=\xff gh", &["cli"]),
            (b"gh\xa0api", &[]),
            (b"gh\xe2\x80api", &[]),
        ];
        for (line, want) in lines {
            assert_eq!(
                reasons(line),
                *want,
                "{}",
                String::from_utf8_lossy(line).escape_debug()
            );
        }
    }

    /// The lines are numbered as grep numbers them, an unterminated last line read, and each
    /// reason of a line is reported, the call before the directory.
    #[test]
    fn a_finding_names_its_file_and_line_and_both_reasons() {
        let text: &[u8] = b"# gh\ngit log\ngh api .github/x\n\ncat .github/y";
        let outcome = check(&inputs(&[("scripts/x.sh", text)]));
        assert_eq!(outcome.refusal, None);
        assert_eq!(
            keys(&outcome),
            [
                "scripts/x.sh:3 cli",
                "scripts/x.sh:3 adapter",
                "scripts/x.sh:5 adapter"
            ]
        );
        let cli = "calls gh, the host's CLI — a core script needs no host; the call belongs in \
                   the adapter's directory, .github/scripts/ for GitHub (NUC-";
        assert!(outcome.findings[0].message.starts_with(cli));
        assert!(outcome.findings[1].message.starts_with(
            "names the adapter's directory .github/ — a core script reads no file of the \
             host; the reading belongs in a script of the adapter, under .github/scripts/ (NUC-"
        ));
    }

    /// A NUL byte in a file that holds neither gh nor the directory leaves grep with no match,
    /// whatever its version; in one that holds either, it is not decided.
    #[test]
    fn a_nul_byte_is_not_decided_where_grep_would_match() {
        let outcome = check(&inputs(&[("scripts/x.sh", b"git log\n\0x\n")]));
        assert_eq!(outcome, Outcome::default());
        let outcome = check(&inputs(&[("scripts/x.sh", b"cat .github/x\n\0")]));
        assert!(
            outcome
                .refusal
                .is_some_and(|r| r.starts_with("scripts/x.sh: holds a NUL byte"))
        );
    }
}
