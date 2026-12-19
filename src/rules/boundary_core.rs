//! The rule `boundary/core` of the template's `scripts/check-boundary.sh` from v0.13.1 on: no code
//! line of a core script calls `gh`, the host's CLI (`cli`), or names the adapter's directory
//! `.github/` (`adapter`). A tree of an earlier release has no such check.
//!
//! The lines are read as the bash reads them under `LC_ALL=C`, as the parity harness runs it:
//! those `grep -nF -e gh -e .github/` gives, numbered as grep numbers them; a line whose first
//! non-blank byte is `#` skipped; a trailing comment cut at the first blank followed by `#`; and
//! what is left matched byte by byte against the bash's extended regular expressions `cli_re`,
//! `default_re`, and `assign_re`. Quotes are read as code, as the bash reads them, its two known
//! gaps included: a pattern in a string that matches a call is one, and a ` #` in a string cuts
//! the line there.
//!
//! The template's CI runs the bash under `C.UTF-8`, where it reads otherwise: glibc's
//! `[[:space:]]` matches a Unicode space such as U+2003, so `gh<U+2003>api` is a call there and
//! none here, and grep leaves out a matched line with a byte of no UTF-8. Deciding as `LC_ALL=C`
//! follows the parity corpus; docs/backlog/ records the gap.

use std::sync::OnceLock;

use regex::bytes::Regex;

use super::{CORE_NEEDS_NO_HOST, HOST_ADAPTERS, Input, Inputs, Outcome, Rule};
use crate::bash::{awk_lines, contains, is_space};
use crate::finding::Finding;

pub const RULE_ID: &str = "boundary/core";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["cli", "adapter"],
    explain: "No code line of a core script calls gh, the host's CLI, or names the adapter's \
              directory .github/: each scripts/*.sh, each file of scripts/lib/ and .githooks/, and \
              each script *.sh under .agents/skills/, the self-tests test-*.sh left out. A call is \
              gh as a command at the start of a line or after ';', '&', '|', '(', '$(', or a \
              backtick, past the words and assignments that may stand before a command; gh as the \
              default of a variable; or gh assigned to a variable. A comment line and a trailing \
              comment are not read, and quotes are read as code, as the template's check reads \
              them. A line that must call the host or read its files belongs in the host's \
              subdirectory of scripts/host/. From template release v0.13.1 on.",
    reads: &[Input::CoreScripts, Input::Release],
    since: HOST_ADAPTERS,
    check,
};

/// The ADR the check's messages cite, the template's, which this repository does not carry. It is
/// assembled so that this file cites none: a copied message's identifier is no citation of this
/// record (TEST-copies-keep-old-identifiers §2).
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

/// The reasons the bash gives a line of a core script, in its order.
fn reasons(line: &[u8]) -> Vec<&'static str> {
    let mut reasons = Vec::new();
    let Some(code) = code(line) else {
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

/// A finding as the bash of the tree's release words it: from v0.13.2 on, `cli` says that a core
/// script needs no host.
fn finding(inputs: &Inputs, reason: &'static str, file: &str, line: usize) -> Finding {
    let needs = if inputs.carries_at_least(CORE_NEEDS_NO_HOST) {
        "no host"
    } else {
        "git and bash only"
    };
    let message = match reason {
        "cli" => format!(
            "calls gh, the host's CLI — a core script needs {needs}; the call belongs in the \
             host's subdirectory of scripts/host/ ({ADR} §5)"
        ),
        _ => format!(
            "names the adapter's directory .github/ — a core script reads no file of the host; the \
             reading belongs in the host's subdirectory of scripts/host/ ({ADR} §5)"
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
    if !inputs.carries_at_least(RULE.since) {
        return Outcome::default();
    }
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
                findings.push(finding(inputs, reason, path, at + 1));
            }
        }
    }
    findings.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Version;

    fn inputs(files: &[(&str, &[u8])], release: Option<Version>) -> Inputs {
        Inputs {
            core_scripts: files
                .iter()
                .map(|(path, text)| ((*path).to_owned(), text.to_vec()))
                .collect(),
            release,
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
    /// a file of these lines as `scripts/check-x.sh`.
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
        (b"gh\xe2\x80\x83api", &[]),
        (b"\xe2\x80\x83gh api", &[]),
        (b"\xc2\x85gh api", &[]),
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

    /// The lines are numbered as grep numbers them, an unterminated last line read, and each
    /// reason of a line is reported, the call before the directory; the call is worded as the
    /// bash of v0.13.1 words it there, and as that of v0.13.2 from that release on.
    #[test]
    fn a_finding_names_its_file_and_line_and_both_reasons() {
        let text: &[u8] = b"# gh\ngit log\ngh api .github/x\n\ncat .github/y";
        let worded = [
            (Some(Version(0, 13, 1)), "git and bash only"),
            (Some(Version(0, 13, 2)), "no host"),
            (None, "no host"),
        ];
        for (release, needs) in worded {
            let outcome = check(&inputs(&[("scripts/x.sh", text)], release));
            assert_eq!(outcome.refusal, None);
            assert_eq!(
                keys(&outcome),
                [
                    "scripts/x.sh:3 cli",
                    "scripts/x.sh:3 adapter",
                    "scripts/x.sh:5 adapter"
                ]
            );
            let cli = format!(
                "calls gh, the host's CLI — a core script needs {needs}; the call belongs in the \
                 host's subdirectory of scripts/host/ (NUC-"
            );
            assert!(outcome.findings[0].message.starts_with(&cli), "{release:?}");
            assert!(outcome.findings[1].message.starts_with(
                "names the adapter's directory .github/ — a core script reads no file of the \
                 host; the reading belongs in the host's subdirectory of scripts/host/ (NUC-"
            ));
        }
    }

    /// A tree before v0.13.1 has no such check.
    #[test]
    fn a_tree_before_v0_13_1_reports_nothing() {
        let files: &[(&str, &[u8])] = &[("scripts/x.sh", b"gh api\n\0")];
        let outcome = check(&inputs(files, Some(Version(0, 13, 0))));
        assert_eq!(outcome, Outcome::default());
        let outcome = check(&inputs(files, Some(Version(0, 13, 1))));
        assert!(outcome.refusal.is_some_and(|r| r.contains("NUL byte")));
    }

    /// A NUL byte in a file that holds neither gh nor the directory leaves grep with no match,
    /// whatever its version; in one that holds either, it is not decided.
    #[test]
    fn a_nul_byte_is_not_decided_where_grep_would_match() {
        let outcome = check(&inputs(&[("scripts/x.sh", b"git log\n\0x\n")], None));
        assert_eq!(outcome, Outcome::default());
        let outcome = check(&inputs(&[("scripts/x.sh", b"cat .github/x\n\0")], None));
        assert!(
            outcome
                .refusal
                .is_some_and(|r| r.starts_with("scripts/x.sh: holds a NUL byte"))
        );
    }
}
