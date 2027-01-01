//! `nuc sense action-refs`: how the workflows reference the GitHub Actions they run, as the
//! template's `scripts/sensor-action-refs.sh` of the tree's release reports it, and with
//! `--require <major-tag|sha>` the check of the form the project decided. The shell lists the
//! workflows as the bash's globs do and reads them; the sensor reads each `uses:` line as the
//! bash's grep and sed do, under `LC_ALL=C`. Five options of `nuc`'s own, each opt-in, hold a
//! form per workflow, an allowlist of owners, a first party on a major tag, the version comment of
//! a SHA, and the Dependabot entry under `--require sha` (API-action-refs-forms-and-owners).

use regex::bytes::{Regex, RegexBuilder};

use super::Sensor;
use crate::bash;

/// The sensor.
pub const SENSOR: Sensor = Sensor {
    name: "action-refs",
    explain: "It reads each `uses:` line of the workflows under `.github/workflows`, and \
                  `.github/dependabot.yml`. It reports how many actions are referenced by a major \
                  tag, by a full version tag, and by a commit SHA, whether the forms are mixed, \
                  and each reference it cannot read: one that names no ref, an image that carries \
                  no tag, or a ref that is neither a version tag nor a commit SHA. With \
                  `--require sha`, it fails on a reference that is not on a commit SHA; with \
                  `--require major-tag`, on one that is not on a major tag, and on a \
                  `.github/dependabot.yml` without a `github-actions` entry; both fail on a full \
                  version tag and on a reference it cannot read. Its options of nuc's own, each \
                  changing nothing unless given: `--files <pathspec>`, repeatable, reads only the \
                  workflows git lists for the pathspecs, so that a form per workflow is two \
                  declared checks; `--owners <owner>[,<owner>]`, with either `--require`, fails a \
                  reference of another owner; with `--require sha`, `--first-party \
                  <owner>[,<owner>]` holds those owners' actions on a major tag and the rest on a \
                  SHA, `--version-comment` fails a SHA without a comment `# v<version>` on its \
                  line, and `--dependabot` fails a `.github/dependabot.yml` without a \
                  `github-actions` entry.",
    decides: &[
        "SEC-action-shas-declared-in-toml",
        "API-action-refs-forms-and-owners",
    ],
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &[
        "require",
        "file",
        "git",
        super::ENVIRONMENT,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// The directory of the workflows.
pub const WORKFLOWS: &str = ".github/workflows";

/// The file whose `github-actions` entry keeps a major tag current.
pub const DEPENDABOT: &str = ".github/dependabot.yml";

/// The form a `--require` names.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Form {
    MajorTag,
    Sha,
}

impl Form {
    /// The form of the flag's value, none for another.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "major-tag" => Some(Self::MajorTag),
            "sha" => Some(Self::Sha),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::MajorTag => "major-tag",
            Self::Sha => "sha",
        }
    }
}

/// The options of `nuc`'s own, each changing nothing unless given
/// (API-action-refs-forms-and-owners): the pathspecs of `--files`, whose workflows alone the shell
/// reads; the owners of `--owners`; the first party of `--first-party`; and whether
/// `--version-comment` and `--dependabot` are given.
#[derive(Default)]
pub struct Own {
    pub files: Vec<String>,
    owners: Option<Vec<String>>,
    first_party: Vec<String>,
    version_comment: bool,
    dependabot: bool,
}

/// Why the arguments are refused: a usage error, or a `--require` that names no form, with its
/// value.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    Usage,
    Require(String),
}

/// The `--require` and the options of `nuc`'s own the arguments give, in any order, or why they
/// are refused (API-action-refs-forms-and-owners §7). A value that reads as an option is no value.
pub fn parse(args: &[&str]) -> Result<(Option<Form>, Own), Refused> {
    let mut require: Option<Result<Form, String>> = None;
    let mut own = Own::default();
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        let mut value = || match rest.next() {
            Some(&value) if !value.starts_with('-') => Ok(value),
            _ => Err(Refused::Usage),
        };
        match arg {
            "--require" if require.is_none() => {
                let value = value()?;
                require = Some(Form::parse(value).ok_or_else(|| value.to_owned()));
            }
            "--files" => {
                let value = value()?;
                if value.is_empty() {
                    return Err(Refused::Usage);
                }
                own.files.push(value.to_owned());
            }
            "--owners" if own.owners.is_none() => own.owners = Some(owners(value()?)?),
            "--first-party" if own.first_party.is_empty() => own.first_party = owners(value()?)?,
            "--version-comment" if !own.version_comment => own.version_comment = true,
            "--dependabot" if !own.dependabot => own.dependabot = true,
            _ => return Err(Refused::Usage),
        }
    }
    // A usage error is refused before a value of `--require` that names no form, so that the
    // arguments the bash sensor takes are refused as they were.
    let sha = matches!(require, Some(Ok(Form::Sha)));
    let needs_sha = !own.first_party.is_empty() || own.version_comment || own.dependabot;
    if (own.owners.is_some() && require.is_none()) || (needs_sha && !sha) {
        return Err(Refused::Usage);
    }
    let require = require.transpose().map_err(Refused::Require)?;
    Ok((require, own))
}

/// The owners of a list separated by commas, none of them empty.
fn owners(value: &str) -> Result<Vec<String>, Refused> {
    let owners: Vec<String> = value.split(',').map(str::to_owned).collect();
    if owners.iter().any(String::is_empty) {
        return Err(Refused::Usage);
    }
    Ok(owners)
}

/// An expression as grep and bash read it in the C locale: bytes, not characters.
fn expression(text: &str) -> Regex {
    RegexBuilder::new(text)
        .unicode(false)
        .build()
        .expect("a valid expression")
}

/// The space class of POSIX, as `[[:space:]]` in an expression.
const SPACE: &str = r"[ \t\n\x0B\x0C\r]";

/// What the run found: the counts of the three forms, the findings for the reviewer, and with a
/// `--require` the references outside the form, under the options of `nuc`'s own it counts for.
#[derive(Default)]
pub struct Count {
    major: usize,
    full: usize,
    sha: usize,
    findings: Vec<Vec<u8>>,
    excluded: Vec<Vec<u8>>,
    own: Own,
}

impl Count {
    /// A count under the options of `nuc`'s own.
    pub fn new(own: Own) -> Self {
        Self {
            own,
            ..Self::default()
        }
    }
}

/// Where the comment of a `uses:` value begins: at the first run of space followed by `#`.
fn comment_at(v: &[u8]) -> Option<usize> {
    (0..v.len()).find(|&at| {
        let run = v[at..].iter().take_while(|&&b| bash::is_space(b)).count();
        run > 0 && v.get(at + run) == Some(&b'#')
    })
}

/// The value of a `uses:` line as the bash's sed strips it: the key and the space after it, a
/// comment after space, one quote at either end, and the trailing space.
fn value(line: &[u8]) -> Vec<u8> {
    let key = expression(&format!(r"^{SPACE}*(- )?uses:{SPACE}*"));
    let mut v = match key.find(line) {
        Some(m) => line[m.end()..].to_vec(),
        None => line.to_vec(),
    };
    if let Some(at) = comment_at(&v) {
        v.truncate(at);
    }
    if matches!(v.first(), Some(b'"' | b'\'')) {
        v.remove(0);
    }
    if matches!(v.last(), Some(b'"' | b'\'')) {
        v.pop();
    }
    while v.last().is_some_and(|&b| bash::is_space(b)) {
        v.pop();
    }
    v
}

/// Whether the comment after a `uses:` value names a version, as `--version-comment` asks: blanks,
/// `#`, optional blanks, `v`, and numbers joined by dots, with nothing but blanks after it.
fn names_version(line: &[u8]) -> bool {
    let key = expression(&format!(r"^{SPACE}*(- )?uses:{SPACE}*"));
    let rest = key.find(line).map_or(line, |m| &line[m.end()..]);
    let version = expression(r"^[ \t]+#[ \t]*v[0-9]+(\.[0-9]+)*[ \t\r]*$");
    comment_at(rest).is_some_and(|at| version.is_match(&rest[at..]))
}

/// Read one workflow at its path under the root, counting its references and noting what the form
/// excludes.
pub fn read(count: &mut Count, path: &str, text: &[u8], require: Option<Form>) {
    let uses = expression(&format!(r"^{SPACE}*(- )?uses:"));
    let major = expression(r"^v?[0-9]+$");
    let full = expression(r"^v?[0-9]+\.[0-9]+(\.[0-9]+)?$");
    let sha = expression(r"^[0-9a-f]{40}$");
    for (index, line) in bash::awk_lines(text).into_iter().enumerate() {
        if !uses.is_match(line) {
            continue;
        }
        let value = value(line);
        let at = format!("{path}:{}", index + 1);
        // `<at>: '<value>'<tail>`, the value byte for byte.
        let says = |tail: &str| {
            let mut line = format!("{at}: '").into_bytes();
            line.extend_from_slice(&value);
            line.push(b'\'');
            line.extend_from_slice(tail.as_bytes());
            line
        };
        if value.starts_with(b"./") {
            continue;
        }
        if let Some(image) = value.strip_prefix(b"docker://") {
            let last = image
                .iter()
                .rposition(|&b| b == b'/')
                .map_or(image, |at| &image[at + 1..]);
            if !last.contains(&b':') {
                count.findings.push(says(" carries no tag"));
            }
            continue;
        }
        // The owner, the part before the first `/`, and the lines the options of `nuc`'s own add
        // for the reference, after the line of its form.
        let owner = value.split(|&b| b == b'/').next().unwrap_or(&value);
        let named = |list: &[String]| list.iter().any(|o| o.as_bytes() == owner);
        let first_party = named(&count.own.first_party);
        let mut own = Vec::new();
        if let Some(owners) = &count.own.owners
            && require.is_some()
            && !named(owners)
        {
            let mut line = says(" is of the owner '");
            line.extend_from_slice(owner);
            line.extend_from_slice(b"', which --owners does not name");
            own.push(line);
        }
        let Some(sign) = value.iter().rposition(|&b| b == b'@') else {
            count.findings.push(says(" names no ref"));
            count.excluded.append(&mut own);
            continue;
        };
        let reference = &value[sign + 1..];
        if major.is_match(reference) {
            count.major += 1;
            if require == Some(Form::Sha) && !first_party {
                count
                    .excluded
                    .push(says(" is on a major tag, not on a commit SHA"));
            }
        } else if full.is_match(reference) {
            count.full += 1;
            if require.is_some() {
                count.excluded.push(says(
                    " is on a full version tag, which the decision excludes",
                ));
            }
        } else if sha.is_match(reference) {
            count.sha += 1;
            if require == Some(Form::MajorTag) {
                count
                    .excluded
                    .push(says(" is on a commit SHA, not on a major tag"));
            } else if require == Some(Form::Sha) && first_party {
                count.excluded.push(says(
                    " is of a first party on a commit SHA, not on a major tag, as --first-party asks",
                ));
            } else if require == Some(Form::Sha)
                && count.own.version_comment
                && !names_version(line)
            {
                count.excluded.push(says(
                    " is on a commit SHA without a comment '# v<version>', which --version-comment \
                     asks for",
                ));
            }
        } else {
            let mut line = says(" references '");
            line.extend_from_slice(reference);
            line.extend_from_slice(b"', which is neither a version tag nor a commit SHA");
            count.findings.push(line);
        }
        count.excluded.append(&mut own);
    }
}

/// Whether `.github/dependabot.yml` has a `github-actions` entry, as the bash's grep finds one.
pub fn keeps_actions(dependabot: Option<&[u8]>) -> bool {
    let entry = expression(&format!(
        r"^{SPACE}*-?{SPACE}*package-ecosystem:{SPACE}*.?github-actions"
    ));
    dependabot.is_some_and(|text| bash::awk_lines(text).into_iter().any(|l| entry.is_match(l)))
}

/// The report where there is no workflow.
pub fn no_workflow() -> Vec<u8> {
    format!("Action references sensor: no workflow under {WORKFLOWS} — nothing to report.\n")
        .into_bytes()
}

/// The outcome of a run: the report on the standard output, and with a `--require` that fails, the
/// references outside the form for the standard error, where the bash writes them and exits 1.
pub struct Outcome {
    pub report: Vec<u8>,
    pub failed: Option<Vec<u8>>,
}

/// The outcome of the references counted, with or without a `--require`.
pub fn outcome(count: Count, require: Option<Form>, keeps_actions: bool) -> Outcome {
    let Count {
        major,
        full,
        sha,
        mut findings,
        mut excluded,
        own,
    } = count;
    let summary =
        format!("{major} on a major tag, {full} on a full version tag, {sha} on a commit SHA");
    if let Some(form) = require {
        excluded.append(&mut findings);
        if form == Form::MajorTag && !keeps_actions {
            excluded.push(
                format!("{DEPENDABOT}: no 'github-actions' entry — a major tag without Dependabot never learns of the next major")
                    .into_bytes(),
            );
        }
        if form == Form::Sha && own.dependabot && !keeps_actions {
            excluded.push(
                format!("{DEPENDABOT}: no 'github-actions' entry, which --dependabot asks for")
                    .into_bytes(),
            );
        }
        if excluded.is_empty() {
            return Outcome {
                report: format!(
                    "Action references check ({}): {summary} — every reference is in the decided form.\n",
                    form.name()
                )
                .into_bytes(),
                failed: None,
            };
        }
        let mut failed = format!(
            "Action references check ({}): {} reference(s) outside the decided form:\n",
            form.name(),
            excluded.len()
        )
        .into_bytes();
        for line in &excluded {
            failed.extend_from_slice(b"  - ");
            failed.extend_from_slice(line);
            failed.push(b'\n');
        }
        return Outcome {
            report: Vec::new(),
            failed: Some(failed),
        };
    }
    let forms = [major, full, sha].iter().filter(|&&n| n > 0).count();
    if forms > 1 {
        findings.insert(0, format!("mixed forms — {summary}").into_bytes());
    }
    let report = if findings.is_empty() {
        format!("Action references sensor: {summary} — nothing to report.\n").into_bytes()
    } else {
        let mut out = format!(
            "Action references sensor: {} finding(s) for the reviewer — each is held against the project's decision on action references:\n",
            findings.len()
        )
        .into_bytes();
        for line in &findings {
            out.extend_from_slice(b"  - ");
            out.extend_from_slice(line);
            out.push(b'\n');
        }
        out
    };
    Outcome {
        report,
        failed: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(bytes: &[u8]) -> String {
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[test]
    fn a_value_loses_its_key_comment_quotes_and_trailing_space() {
        assert_eq!(value(b"      - uses: \"a/b@v4\"  # pinned "), b"a/b@v4");
        assert_eq!(value(b"  uses: 'a/b@main'\r"), b"a/b@main'");
        assert_eq!(
            value(b"uses: a/b@v1#not-a-comment"),
            b"a/b@v1#not-a-comment"
        );
    }

    #[test]
    fn each_form_is_counted_and_what_is_no_release_is_found() {
        let workflow = b"steps:\n  - uses: a/b@v4\n  - uses: c/d@1.2.3\n  - uses: e/f@0123456789abcdef0123456789abcdef01234567\n  - uses: g/h@main\n  - uses: ./local\n  - uses: docker://alpine\n  - uses: docker://host:5000/img:1\n  - uses: i/j\n  # - uses: k/l@main\n";
        let mut count = Count::default();
        read(&mut count, "w.yml", workflow, None);
        let out = outcome(count, None, false);
        assert_eq!(
            text(&out.report),
            "Action references sensor: 4 finding(s) for the reviewer — each is held against the project's decision on action references:\n  - mixed forms — 1 on a major tag, 1 on a full version tag, 1 on a commit SHA\n  - w.yml:5: 'g/h@main' references 'main', which is neither a version tag nor a commit SHA\n  - w.yml:7: 'docker://alpine' carries no tag\n  - w.yml:9: 'i/j' names no ref\n"
        );
    }

    #[test]
    fn a_require_fails_on_the_other_forms_and_the_missing_dependabot_entry() {
        let mut count = Count::default();
        read(
            &mut count,
            "w.yml",
            b"- uses: a/b@v4\n",
            Some(Form::MajorTag),
        );
        let out = outcome(count, Some(Form::MajorTag), false);
        assert!(out.report.is_empty());
        assert!(
            text(&out.failed.unwrap())
                .contains(".github/dependabot.yml: no 'github-actions' entry")
        );
        let mut count = Count::default();
        read(
            &mut count,
            "w.yml",
            b"- uses: a/b@v4\n",
            Some(Form::MajorTag),
        );
        let out = outcome(count, Some(Form::MajorTag), true);
        assert_eq!(
            text(&out.report),
            "Action references check (major-tag): 1 on a major tag, 0 on a full version tag, 0 on a commit SHA — every reference is in the decided form.\n"
        );
        assert!(keeps_actions(Some(
            b"updates:\n  - package-ecosystem: \"github-actions\"\n"
        )));
        assert!(!keeps_actions(Some(
            b"updates:\n  - package-ecosystem: cargo\n"
        )));
    }
    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    /// The outcome of one workflow under `--require` and the options of `nuc`'s own the arguments
    /// give, with a `github-actions` entry where `keeps` says so.
    fn run(args: &[&str], workflow: &str, keeps: bool) -> Outcome {
        let (require, own) = parse(args).unwrap();
        let mut count = Count::new(own);
        read(&mut count, "w.yml", workflow.as_bytes(), require);
        outcome(count, require, keeps)
    }

    /// The references outside the form, each line without its list mark, or none where it held.
    fn failed(out: &Outcome) -> Vec<String> {
        out.failed.as_ref().map_or_else(Vec::new, |failed| {
            text(failed)
                .lines()
                .skip(1)
                .map(|line| line.trim_start_matches("  - ").to_owned())
                .collect()
        })
    }

    /// Verifies: API-action-refs-forms-and-owners
    #[test]
    fn the_arguments_read_in_any_order_and_each_usage_error_is_refused() {
        let (require, own) = parse(&[
            "--files",
            ":!a.yml",
            "--version-comment",
            "--require",
            "sha",
            "--files",
            "b.yml",
        ])
        .unwrap();
        assert!(require == Some(Form::Sha));
        assert_eq!(own.files, [":!a.yml", "b.yml"]);
        assert!(own.version_comment);
        assert!(parse(&[]).is_ok());
        assert!(parse(&["--files", "a"]).is_ok());
        assert!(parse(&["--require", "major-tag", "--owners", "a,b"]).is_ok());
        for args in [
            &["--owners", "a"][..],
            &["--first-party", "a"],
            &["--require", "major-tag", "--first-party", "a"],
            &["--version-comment"],
            &["--require", "major-tag", "--version-comment"],
            &["--dependabot"],
            &["--require", "major-tag", "--dependabot"],
            &["--require", "sha", "--owners", "a", "--owners", "a"],
            &[
                "--require",
                "sha",
                "--first-party",
                "a",
                "--first-party",
                "a",
            ],
            &["--require", "sha", "--version-comment", "--version-comment"],
            &["--require", "sha", "--dependabot", "--dependabot"],
            &["--require", "sha", "--owners", ""],
            &["--require", "sha", "--owners", ",a"],
            &["--require", "sha", "--first-party", "a,,b"],
            &["--files"],
            &["--files", ""],
            &["--files", "--dependabot"],
            &["--require"],
            &["--require", "-x"],
            &["--require", "sha", "--require", "sha"],
            &["--require", "tag", "extra"],
            &["--root", "."],
        ] {
            assert_eq!(parse(args).err(), Some(Refused::Usage), "{args:?}");
        }
        assert_eq!(
            parse(&["--require", "tag"]).err(),
            Some(Refused::Require("tag".to_owned()))
        );
    }

    /// Verifies: API-action-refs-forms-and-owners
    #[test]
    fn an_owner_outside_the_list_fails_under_either_form_and_a_local_action_or_image_passes() {
        let workflow = "- uses: actions/checkout@v4\n- uses: other/x@v1\n- uses: ./local\n- uses: docker://alpine:3\n- uses: lone\n";
        let out = run(
            &["--require", "major-tag", "--owners", "actions,other"],
            workflow,
            true,
        );
        // A reference it cannot read stands after the references outside the form, as without
        // the option.
        assert_eq!(
            failed(&out),
            [
                "w.yml:5: 'lone' is of the owner 'lone', which --owners does not name",
                "w.yml:5: 'lone' names no ref"
            ]
        );
        let out = run(
            &["--require", "major-tag", "--owners", "actions"],
            "- uses: actions/checkout@v4\n- uses: other/x@v1\n- uses: ./local\n- uses: docker://alpine:3\n",
            true,
        );
        assert_eq!(
            failed(&out),
            ["w.yml:2: 'other/x@v1' is of the owner 'other', which --owners does not name"]
        );
        let out = run(
            &["--require", "sha", "--owners", "Actions"],
            &format!("- uses: actions/checkout@{SHA}\n"),
            true,
        );
        assert_eq!(
            failed(&out),
            [format!(
                "w.yml:1: 'actions/checkout@{SHA}' is of the owner 'actions', which --owners does not name"
            )]
        );
    }

    /// Verifies: API-action-refs-forms-and-owners
    #[test]
    fn a_first_party_stands_on_a_major_tag_and_every_other_owner_on_a_sha() {
        let args = ["--require", "sha", "--first-party", "actions,hivevm"];
        let out = run(
            &args,
            &format!("- uses: actions/checkout@v4\n- uses: hivevm/x@v1\n- uses: o/t@{SHA}\n"),
            false,
        );
        assert!(out.failed.is_none());
        assert_eq!(
            text(&out.report),
            "Action references check (sha): 2 on a major tag, 0 on a full version tag, 1 on a commit SHA — every reference is in the decided form.\n"
        );
        let out = run(
            &args,
            &format!("- uses: actions/checkout@{SHA}\n- uses: actions/x@v4.1\n- uses: o/t@v2\n"),
            false,
        );
        assert_eq!(
            failed(&out),
            [
                format!(
                    "w.yml:1: 'actions/checkout@{SHA}' is of a first party on a commit SHA, not on a major tag, as --first-party asks"
                ),
                "w.yml:2: 'actions/x@v4.1' is on a full version tag, which the decision excludes"
                    .to_owned(),
                "w.yml:3: 'o/t@v2' is on a major tag, not on a commit SHA".to_owned(),
            ]
        );
    }

    /// Verifies: API-action-refs-forms-and-owners
    #[test]
    fn a_sha_needs_a_comment_that_names_a_version() {
        let args = [
            "--require",
            "sha",
            "--version-comment",
            "--first-party",
            "actions",
        ];
        let passing = format!(
            "- uses: a/b@{SHA} # v4.2.2\n- uses: a/c@{SHA}\t#v4  \n- uses: \"a/d@{SHA}\" # v1.2\n- uses: actions/checkout@v4\n"
        );
        assert!(run(&args, &passing, false).failed.is_none());
        for line in [
            format!("- uses: a/b@{SHA}"),
            format!("- uses: a/b@{SHA} # pinned"),
            format!("- uses: a/b@{SHA} # v4.2.2 latest"),
            format!("- uses: a/b@{SHA} # 4.2.2"),
            format!("- uses: a/b@{SHA} # v4."),
        ] {
            let out = run(&args, &format!("{line}\n"), false);
            let lines = failed(&out);
            assert_eq!(lines.len(), 1, "{line}: {lines:?}");
            assert!(
                lines[0].ends_with("is on a commit SHA without a comment '# v<version>', which --version-comment asks for"),
                "{line}: {lines:?}"
            );
        }
    }

    /// Verifies: API-action-refs-forms-and-owners
    #[test]
    fn the_dependabot_entry_is_asked_under_sha_only_with_the_option() {
        let workflow = format!("- uses: a/b@{SHA}\n");
        assert!(
            run(&["--require", "sha"], &workflow, false)
                .failed
                .is_none()
        );
        assert_eq!(
            failed(&run(
                &["--require", "sha", "--dependabot"],
                &workflow,
                false
            )),
            [".github/dependabot.yml: no 'github-actions' entry, which --dependabot asks for"]
        );
        assert!(
            run(&["--require", "sha", "--dependabot"], &workflow, true)
                .failed
                .is_none()
        );
    }

    /// Without an option of `nuc`'s own, a count under no options reports what the default count
    /// reports, for each form and without one. A pin: it passed before the options existed.
    /// Verifies: API-action-refs-forms-and-owners
    #[test]
    fn without_the_options_each_report_keeps_its_bytes() {
        let workflow = format!(
            "- uses: a/b@v4\n- uses: c/d@1.2.3\n- uses: e/f@{SHA}\n- uses: g/h@main\n- uses: i/j\n- uses: docker://alpine\n"
        );
        for require in [None, Some(Form::Sha), Some(Form::MajorTag)] {
            for keeps in [false, true] {
                let mut count = Count::default();
                read(&mut count, "w.yml", workflow.as_bytes(), require);
                let before = outcome(count, require, keeps);
                let mut args = Vec::new();
                if let Some(form) = require {
                    args = vec!["--require", form.name()];
                }
                let after = run(&args, &workflow, keeps);
                assert_eq!(before.report, after.report);
                assert_eq!(before.failed, after.failed);
            }
        }
    }
}
