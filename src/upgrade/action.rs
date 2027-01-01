//! The pins of the nuc Action in the workflows a take-up leaves, each below the minimum of the
//! `nuc.toml` it leaves a judgment `upgrade/pin:old` (API-upgrade-names-what-it-leaves).

use std::collections::BTreeMap;

use crate::config::Version;
use crate::finding::Finding;

use super::{OLD, PIN};

/// Whether the path is a workflow: a file directly under `.github/workflows/` whose name ends in
/// `.yml` or `.yaml`.
fn workflow(path: &str) -> bool {
    path.strip_prefix(".github/workflows/").is_some_and(|name| {
        !name.contains('/') && (name.ends_with(".yml") || name.ends_with(".yaml"))
    })
}

/// The version a line pins the nuc Action at: a `uses:` value, quoted or not, that starts with
/// `hivevm/nuc-tools@` or `hivevm/nuc-tools/`, followed by the comment `# v<X.Y.Z>` and nothing
/// but blanks; none for any other line.
fn pinned(line: &str) -> Option<Version> {
    let rest = line.trim_start();
    let rest = rest.strip_prefix('-').map_or(rest, str::trim_start);
    let rest = rest.strip_prefix("uses:")?.trim_start();
    let (value, rest) = match rest.chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let close = rest[1..].find(quote)? + 1;
            (&rest[1..close], &rest[close + 1..])
        }
        _ => rest.split_at(rest.find([' ', '\t']).unwrap_or(rest.len())),
    };
    if !(value.starts_with("hivevm/nuc-tools@") || value.starts_with("hivevm/nuc-tools/")) {
        return None;
    }
    let version = rest.trim_start().strip_prefix("# v")?;
    Version::parse(version.trim_end())
}

/// Each line of a workflow among `files`, the files the plan leaves by path with their bytes, that
/// pins the nuc Action below `minimum`, the minimum of the `nuc.toml` the plan leaves; none
/// without it. A file with a NUL byte or of no UTF-8 is not read.
pub fn old_pins<T: AsRef<[u8]>>(
    files: &BTreeMap<String, T>,
    minimum: Option<Version>,
) -> Vec<Finding> {
    let Some(minimum) = minimum else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (path, bytes) in files.iter().filter(|(path, _)| workflow(path)) {
        let bytes = bytes.as_ref();
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        if bytes.contains(&0) {
            continue;
        }
        for (n, line) in text.split('\n').enumerate() {
            let Some(version) = pinned(line).filter(|version| *version < minimum) else {
                continue;
            };
            found.push(Finding {
                rule: PIN.id,
                reason: OLD,
                file: path.clone(),
                line: Some(n + 1),
                message: format!(
                    "pins the nuc Action at v{version}, below the minimum {minimum} of the \
                     nuc.toml the take-up leaves; raise the pin to a release at or above it, its \
                     commit and its comment"
                ),
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pin_is_a_uses_value_of_the_nuc_action_with_a_version_comment() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        for (line, version) in [
            (
                format!("      - uses: hivevm/nuc-tools@{sha} # v0.16.10"),
                Some(Version(0, 16, 10)),
            ),
            (
                format!("uses: \"hivevm/nuc-tools/x@{sha}\" # v1.2.3 \r"),
                Some(Version(1, 2, 3)),
            ),
            (
                format!("- uses: 'hivevm/nuc-tools@{sha}'\t# v0.1.0"),
                Some(Version(0, 1, 0)),
            ),
            (
                format!("-\tuses:\thivevm/nuc-tools@{sha} # v0.1.0"),
                Some(Version(0, 1, 0)),
            ),
            (
                format!("- uses: hivevm/nuc-tools@{sha} # v0.16.10 pinned"),
                None,
            ),
            (format!("- uses: hivevm/nuc-tools@{sha} #v0.16.10"), None),
            (format!("- uses: hivevm/nuc-tools@{sha} # 0.16.10"), None),
            (format!("- uses: hivevm/nuc-tools@{sha}# v0.16.10"), None),
            ("- uses: hivevm/nuc-tools@v0".to_owned(), None),
            (format!("- uses: hivevm/nuc-toolsx@{sha} # v0.1.0"), None),
            (format!("- uses: actions/checkout@{sha} # v0.1.0"), None),
            (format!("# uses: hivevm/nuc-tools@{sha} # v0.1.0"), None),
            (
                format!("- run: echo uses: hivevm/nuc-tools@{sha} # v0.1.0"),
                None,
            ),
            ("- uses: \"hivevm/nuc-tools@open # v0.1.0".to_owned(), None),
        ] {
            assert_eq!(pinned(&line), version, "{line}");
        }
    }

    #[test]
    fn only_a_pin_below_the_minimum_in_a_workflow_is_listed() {
        let pin = |version: &str| format!("- uses: hivevm/nuc-tools@abc # v{version}\n");
        let files = BTreeMap::from([
            (
                ".github/workflows/a.yml".to_owned(),
                format!("on: push\n{}", pin("0.16.12")),
            ),
            (".github/workflows/b.yaml".to_owned(), pin("0.16.13")),
            (".github/workflows/c.yml".to_owned(), pin("0.16.14")),
            (".github/workflows/d.txt".to_owned(), pin("0.1.0")),
            (".github/workflows/e/f.yml".to_owned(), pin("0.1.0")),
            (".github/action.yml".to_owned(), pin("0.1.0")),
            (
                ".github/workflows/nul.yml".to_owned(),
                format!("\0{}", pin("0.1.0")),
            ),
        ]);
        let found = old_pins(&files, Some(Version(0, 16, 13)));
        let at: Vec<(&str, Option<usize>, &str)> = found
            .iter()
            .map(|f| (f.file.as_str(), f.line, f.reason))
            .collect();
        assert_eq!(at, [(".github/workflows/a.yml", Some(2), OLD)]);
        assert!(
            found[0]
                .message
                .contains("v0.16.12, below the minimum 0.16.13")
        );
        assert!(old_pins(&files, None).is_empty());
        let mut bytes = BTreeMap::new();
        bytes.insert(".github/workflows/x.yml".to_owned(), b"\xff".to_vec());
        assert!(old_pins(&bytes, Some(Version(9, 0, 0))).is_empty());
    }
}
