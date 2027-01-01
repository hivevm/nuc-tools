//! Check 14 of the template's `scripts/check-docs.sh`: `README.md` carries a
//! `**Template release:**` line naming a `vX.Y.Z` tag or `unreleased`
//! (NUC-releases-are-semver-tags).

use super::{Carried, EARLIEST, Input, Inputs, Rule};
use crate::adr;
use crate::bash;
use crate::config::Version;
use crate::explain::RELEASES_HOME;
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/template-release";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["line", "version", "proposed"],
    explain: "README.md names the release of the template the repository carries on a \
              '**Template release:**' line: a 'vX.Y.Z' tag, or 'unreleased'. Tags do not travel \
              with GitHub's template mechanism, so the line is the one thing that tells a derived \
              project which release it carries; a release moves it, and a project that takes a \
              release up moves it. A change that moves the line, against the merge base with \
              origin/main or else main, fails while a NUC- ADR is proposed: a release carries only \
              accepted NUC- ADRs.",
    decides: &[
        "NUC-releases-are-semver-tags §4",
        "OPS-template-cuts-its-releases §4",
    ],
    reads: &[Input::Readme, Input::Adr, Input::ReleaseBase],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

const README: &str = "README.md";
const LABEL: &str = "**Template release:**";

/// The ADR on releases.
pub const RELEASES_ADR: &str = "NUC-releases-are-semver-tags";

/// The citation of a finding, `line` or `version`, as the bash words it.
fn citation(reason: &str) -> String {
    let clauses = if reason == "version" {
        "§1, §4"
    } else {
        "§4"
    };
    format!("({RELEASES_ADR} {clauses})")
}

/// The finding for the README, if it lacks the line or the line names no release. Without a
/// README there is nothing to report: the shell refuses such a tree before a rule runs.
fn check(inputs: &Inputs) -> Vec<Finding> {
    let Some(readme) = &inputs.readme else {
        return Vec::new();
    };
    let found = readme
        .split('\n')
        .enumerate()
        .find(|(_, line)| is_release_line(line));
    let (line, reason, message) = match found {
        None => (
            None,
            "line",
            "no '**Template release:**' line — the Template section names the release of the \
             template this repository carries, or 'unreleased'",
        ),
        Some((_, text)) if names_release(after_label(text)) => return moved(inputs, readme),
        Some((i, _)) => (
            Some(i + 1),
            "version",
            "the Template release line names neither a 'vX.Y.Z' tag nor 'unreleased' — a \
             release moves it to the tag it cuts",
        ),
    };
    vec![Finding {
        rule: RULE_ID,
        reason,
        file: README.to_owned(),
        line,
        message: format!("{message} {}", citation(reason)),
    }]
}

/// The findings of a change that moves the release line while a `NUC-` ADR is proposed: one at
/// each proposed `NUC-` ADR, where the README at the merge base with `main` names another release
/// than the README now, or none. It compares the line as text, as the bash does, a tag `carried`
/// cannot place among them. Each cites the clause's `OPS-` home, on every tree
/// (API-citations-name-homes-in-force §5).
fn moved(inputs: &Inputs, readme: &str) -> Vec<Finding> {
    let (Some(now), Some(base)) = (release_of(readme), inputs.release_base.as_deref()) else {
        return Vec::new();
    };
    let was = release_of(&String::from_utf8_lossy(base));
    if was.as_deref() == Some(now.as_str()) {
        return Vec::new();
    }
    let was = was
        .filter(|w| w != "-")
        .unwrap_or_else(|| "none".to_owned());
    adr::named_headers(&inputs.adr)
        .into_iter()
        .filter(|(name, header)| {
            name.starts_with("NUC-")
                && header
                    .field("Status")
                    .is_some_and(|status| bash::contains(status, "🟡".as_bytes()))
        })
        .map(|(name, _)| Finding {
            rule: RULE_ID,
            reason: "proposed",
            file: format!("docs/adr/{name}"),
            line: None,
            message: format!(
                "proposed, and the change moves the Template release line from {was} to {now} — \
                 a release carries only accepted NUC- ADRs ({RELEASES_HOME} §4)"
            ),
        })
        .collect()
}

/// The release the first Template release line names, as the bash's `release_of` reads it: the
/// tag or `unreleased` as written, `-` for a line that names neither, none without a line.
fn release_of(readme: &str) -> Option<String> {
    let line = readme.split('\n').find(|line| is_release_line(line))?;
    let value = after_label(line);
    if !names_release(value) {
        return Some("-".to_owned());
    }
    let value = value.strip_prefix(['[', '`']).unwrap_or(value);
    let rest = value
        .strip_prefix("unreleased")
        .or_else(|| tag(value))
        .unwrap_or(value);
    Some(value[..value.len() - rest.len()].to_owned())
}

/// Whether the line is the label, after leading space and at most one list marker.
fn is_release_line(line: &str) -> bool {
    let rest = line.trim_start_matches(bash::is_space_char);
    let rest = rest
        .strip_prefix("- ")
        .or_else(|| rest.strip_prefix("* "))
        .unwrap_or(rest);
    rest.starts_with(LABEL)
}

/// The text after the first label on the line, without its leading space.
fn after_label(line: &str) -> &str {
    line.split_once(LABEL)
        .map_or("", |(_, rest)| rest)
        .trim_start_matches(bash::is_space_char)
}

/// Whether the value opens with a release, in a link's brackets or backticks or bare, followed
/// by the end, a space, a punctuation mark, or a full stop that ends the sentence.
fn names_release(value: &str) -> bool {
    let value = value.strip_prefix(['[', '`']).unwrap_or(value);
    let rest = value.strip_prefix("unreleased").or_else(|| tag(value));
    let Some(rest) = rest else {
        return false;
    };
    let mut chars = rest.chars();
    match chars.next() {
        None => true,
        Some(c) if bash::is_space_char(c) || "[],;:)`".contains(c) => true,
        Some('.') => chars.next().is_none_or(bash::is_space_char),
        Some(_) => false,
    }
}

/// The release the README carries, as the first Template release line names it: a tag, or
/// `Unreleased`; none when no line names one, as this rule reports.
pub fn carried(readme: &str) -> Option<Carried> {
    release_at(readme.as_bytes()).map(|(carried, _)| carried)
}

/// The tag the first Template release line names where `carried` cannot place it, as one past the
/// range of a version: the rule reads it as a release, so it reports no finding on it. None where
/// the line names a release `carried` places, names none, or is missing.
pub fn unplaceable(readme: &str) -> Option<String> {
    if carried(readme).is_some() {
        return None;
    }
    release_of(readme).filter(|tag| tag != "-")
}

/// The release the first Template release line of the README's bytes names, as `carried` reads
/// it, with the byte range of its tag or `unreleased` in the README; none when that line names
/// none or is no UTF-8. The first line is the first that reads as one with each byte that is no
/// UTF-8 replaced, so that a later line never stands in for it.
pub fn release_at(readme: &[u8]) -> Option<(Carried, std::ops::Range<usize>)> {
    let mut start = 0;
    let mut lines = readme.split(|&b| b == b'\n');
    let line = loop {
        let line = lines.next()?;
        if is_release_line(&String::from_utf8_lossy(line)) {
            break std::str::from_utf8(line).ok()?;
        }
        start += line.len() + 1;
    };
    let value = after_label(line);
    if !names_release(value) {
        return None;
    }
    let value = value.strip_prefix(['[', '`']).unwrap_or(value);
    let at = start + (line.len() - value.len());
    if value.starts_with("unreleased") {
        return Some((Carried::Unreleased, at..at + "unreleased".len()));
    }
    let rest = tag(value)?;
    let end = value.len() - rest.len();
    let version = Version::parse(&value[1..end])?;
    Some((Carried::Release(version), at..at + end))
}

/// The text after a `vX.Y.Z` tag at the start of the value, each number without a leading zero.
pub fn tag(value: &str) -> Option<&str> {
    let mut rest = value.strip_prefix('v')?;
    for i in 0..3 {
        if i > 0 {
            rest = rest.strip_prefix('.')?;
        }
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if digits == 0 || (digits > 1 && rest.starts_with('0')) {
            return None;
        }
        rest = &rest[digits..];
    }
    Some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn findings(readme: &str) -> Vec<Finding> {
        check(&Inputs {
            readme: Some(readme.to_owned()),
            ..Inputs::default()
        })
    }

    fn readme(line: &str) -> String {
        format!("# Project\n\n## Template\n\n{line}\n")
    }

    /// A line that names a release or `unreleased` passes in each form the pattern admits: a list
    /// marker or none, a link or backquotes, and text after the tag.
    #[test]
    fn a_release_or_unreleased_passes() {
        for line in [
            "- **Template release:** unreleased",
            "- **Template release:** v1.4.0 of the template ([tags](https://example.invalid/tags)).",
            "**Template release:** v0.2.0",
            "* **Template release:** [v1.4.0](https://example.invalid/releases/tag/v1.4.0), taken up in full.",
            "- **Template release:** `v1.4.0`",
            "  - **Template release:** v10.0.0.",
            "- **Template release:**v0.5.0;",
            "- **Template release:** v0.5.0\r",
        ] {
            assert_eq!(findings(&readme(line)), [], "{line}");
        }
    }

    #[test]
    fn a_line_without_a_release_fails_at_its_line() {
        for line in [
            "- **Template release:** v01.4.0",
            "- **Template release:** 1.4",
            "- **Template release:** v1.4.0-rc1",
            "- **Template release:** latest",
            "- **Template release:** v1.4.0.1",
            "- **Template release:** v1.4.0.x",
            "- **Template release:**",
        ] {
            let found = findings(&readme(line));
            assert_eq!(found.len(), 1, "{line}");
            assert_eq!(
                (found[0].file.as_str(), found[0].line),
                (README, Some(5)),
                "{line}"
            );
        }
    }

    #[test]
    fn no_line_fails_without_a_line_number() {
        for text in [
            readme("Created from the template."),
            readme("- - **Template release:** v1.0.0"),
        ] {
            let found = findings(&text);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].line, None);
            assert!(
                found[0]
                    .message
                    .starts_with("no '**Template release:**' line")
            );
        }
    }

    #[test]
    fn only_the_first_release_line_counts() {
        let text = readme("- **Template release:** latest\n- **Template release:** v1.0.0");
        assert_eq!(findings(&text).len(), 1);
    }

    #[test]
    fn a_finding_cites_the_adr_on_releases() {
        let message = |line: &str| findings(&readme(line))[0].message.clone();
        assert!(message("").ends_with(&format!("({RELEASES_ADR} §4)")));
        assert!(
            message("- **Template release:** latest")
                .ends_with(&format!("({RELEASES_ADR} §1, §4)"))
        );
    }

    #[test]
    fn without_a_readme_there_is_nothing_to_report() {
        assert_eq!(check(&Inputs::default()), []);
    }

    #[test]
    fn the_carried_release_is_read_from_the_first_line_in_each_form() {
        let v = |a, b, c| Some(Carried::Release(Version(a, b, c)));
        for (line, want) in [
            ("- **Template release:** v0.6.0", v(0, 6, 0)),
            ("- **Template release:** `v0.5.1`", v(0, 5, 1)),
            (
                "* **Template release:** [v10.2.3](https://x.invalid).",
                v(10, 2, 3),
            ),
            ("**Template release:**v0.5.0;", v(0, 5, 0)),
            (
                "- **Template release:** unreleased",
                Some(Carried::Unreleased),
            ),
            ("- **Template release:** v0.6", None),
            ("- **Template release:** v01.0.0", None),
            ("- **Template release:** latest", None),
        ] {
            assert_eq!(carried(&readme(line)), want, "{line}");
        }
        assert_eq!(carried("# Project\n"), None);
        let two = readme("- **Template release:** v0.5.0\n- **Template release:** v0.6.0");
        assert_eq!(carried(&two), v(0, 5, 0));
    }

    #[test]
    fn the_release_is_read_with_the_bytes_of_its_tag_from_the_first_line_only() {
        let v = |a, b, c| Carried::Release(Version(a, b, c));
        let text =
            b"# P\n\ncaf\xe9 v0.1.0\n- **Template release:** [v0.12.0](x) \xe2\x80\x94 v0.12.0\n";
        let (carried, at) = release_at(text).unwrap();
        assert_eq!(carried, v(0, 12, 0));
        assert_eq!(&text[at], b"v0.12.0");
        let unreleased = b"**Template release:** unreleased.\n";
        let (carried, at) = release_at(unreleased).unwrap();
        assert_eq!(carried, Carried::Unreleased);
        assert_eq!(&unreleased[at], b"unreleased");
        // A first line that names none, or is no UTF-8, is the line: a later one never stands in.
        for first in [
            &b"- **Template release:** soon"[..],
            b"- **Template release:** v0.5.0 \xe9",
        ] {
            let text = [first, b"\n**Template release:** v0.6.0\n"].concat();
            assert_eq!(release_at(&text), None);
        }
    }

    #[test]
    fn a_moved_line_fails_at_each_proposed_nuc_adr() {
        let nuc =
            |status: &str| format!("# {RELEASES_ADR}: x\n\n- **Status:** {status}\n").into_bytes();
        let moved = |now: &str, base: Option<&str>, status: &str| -> Vec<String> {
            check(&Inputs {
                readme: Some(readme(&format!("- **Template release:** {now}"))),
                release_base: base.map(|b| readme(b).into_bytes()),
                adr: [
                    (format!("{RELEASES_ADR}.md"), nuc(status)),
                    (
                        format!("{}.md", crate::testing::cat_id("SEC", "x-rule")),
                        nuc("🟡 proposed"),
                    ),
                ]
                .into(),
                ..Inputs::default()
            })
            .into_iter()
            .map(|f| format!("{}: {}", f.file, f.message))
            .collect()
        };
        let base = Some("- **Template release:** v0.11.1");
        assert_eq!(
            moved("v0.12.0", base, "🟡 proposed"),
            [format!(
                "docs/adr/{RELEASES_ADR}.md: proposed, and the change moves the Template release \
                 line from v0.11.1 to v0.12.0 — a release carries only accepted NUC- ADRs \
                 ({RELEASES_HOME} §4)"
            )]
        );
        assert_eq!(
            moved("unreleased", Some("No line."), "🟡 proposed").len(),
            1
        );
        assert!(
            moved("unreleased", Some("No line."), "🟡 proposed")[0]
                .contains("from none to unreleased")
        );
        // The line as it was, an accepted base, and no merge base.
        assert!(moved("v0.11.1", base, "🟡 proposed").is_empty());
        assert!(moved("v0.12.0", base, "🟢 accepted").is_empty());
        assert!(moved("v0.12.0", None, "🟡 proposed").is_empty());
        // A tag the line names and nuc cannot place, as one past the range of a version, is
        // compared as text, as the bash compares it.
        let unplaced = "v99999999999999999999.0.0";
        assert_eq!(
            carried(&readme(&format!("- **Template release:** {unplaced}"))),
            None
        );
        assert_eq!(
            moved(unplaced, base, "🟡 proposed"),
            [format!(
                "docs/adr/{RELEASES_ADR}.md: proposed, and the change moves the Template release \
                 line from v0.11.1 to {unplaced} — a release carries only accepted NUC- ADRs \
                 ({RELEASES_HOME} §4)"
            )]
        );
        assert!(
            moved(
                unplaced,
                Some(&format!("- **Template release:** {unplaced}")),
                "🟡 proposed"
            )
            .is_empty()
        );
    }

    #[test]
    fn a_tag_past_the_range_of_a_version_is_named_as_one_nuc_cannot_place() {
        let tag = "v99999999999999999999.0.0";
        for (line, want) in [
            (format!("- **Template release:** `{tag}`."), Some(tag)),
            (
                format!("- **Template release:** v0.1.{}", &tag[1..21]),
                Some("v0.1.99999999999999999999"),
            ),
            ("- **Template release:** v0.12.0".to_owned(), None),
            // The largest number a version holds is placed, as a release newer than any nuc
            // knows; one more is not.
            (
                "- **Template release:** v18446744073709551615.0.0".to_owned(),
                None,
            ),
            (
                "- **Template release:** v18446744073709551616.0.0".to_owned(),
                Some("v18446744073709551616.0.0"),
            ),
            ("- **Template release:** unreleased".to_owned(), None),
            ("- **Template release:** soon".to_owned(), None),
            ("No release line.".to_owned(), None),
        ] {
            assert_eq!(unplaceable(&readme(&line)).as_deref(), want, "{line}");
        }
    }
}
