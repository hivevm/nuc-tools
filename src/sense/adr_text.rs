//! `nuc sense adr-text`: a sensor of `nuc`'s own (API-adr-text-holds-accepted-text), which
//! ports this repository's `scripts/check-adr-text.sh`. It reads each commit of a range, merges
//! left out, and reports each that changes an accepted project ADR beyond its Status and Date
//! lines, or deletes one (NUC-decisions-are-proposed-then-accepted §5, §6). A commit whose message
//! holds a line `ADR map:` alone, a normalization or a take-up, passes. The core asks the history
//! through [`Repo`], which the shell answers with git; it reads no file and runs no process.

use regex::bytes::Regex;

use super::{Refusal, Sensor};

/// The expression, compiled once a run at the site that names it, as `src/adr.rs` keeps its own.
macro_rules! regex {
    ($pattern:literal) => {{
        static COMPILED: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        COMPILED.get_or_init(|| Regex::new($pattern).expect("a valid pattern"))
    }};
}

/// The sensor.
pub const SENSOR: Sensor = Sensor {
    name: "adr-text",
    explain: "A sensor of nuc's own, decided by API-adr-text-holds-accepted-text. It reads each \
              commit of a range, merges left out, the base the merge base of the head with \
              origin/main, else main, and the head HEAD where none is given. Of each commit it \
              reads the project ADRs directly under docs/adr/ the commit adds, changes, or \
              deletes, README.md, template.md, and the NUC- ADRs aside. It reports each commit \
              that changes an accepted ADR beyond its Status and Date lines (changed), or deletes \
              one (deleted). A commit whose message holds a line `ADR map:` alone, a \
              normalization or a take-up, passes. With `--require`, it fails on any finding.",
    // API-adr-text-holds-accepted-text joins these once it is accepted: an entry names an
    // accepted ADR alone.
    decides: &[
        "NUC-decisions-are-proposed-then-accepted §5",
        "NUC-decisions-are-proposed-then-accepted §6",
    ],
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &[
        CHANGED,
        DELETED,
        "git",
        "name",
        "ref",
        super::ENVIRONMENT,
        super::FLOOR,
    ],
};

/// The reason of a finding on a line of an accepted ADR changed beyond its Status and Date.
pub const CHANGED: &str = "changed";
/// The reason of a finding on an accepted ADR deleted.
pub const DELETED: &str = "deleted";

/// The label that opens the headline of the report.
pub const LABEL: &str = "ADR text sensor";

/// What the sensor asks the repository; the shell answers with git.
pub trait Repo {
    /// The commits of `git rev-list --reverse --no-merges <range>`, the oldest first.
    fn commits(&mut self, range: &str) -> Result<Vec<String>, Refusal>;
    /// The message of the commit, `git log -1 --format=%B <commit>`.
    fn message(&mut self, commit: &str) -> Result<Vec<u8>, Refusal>;
    /// The short hash `git rev-parse --short <rev>` gives.
    fn short(&mut self, rev: &str) -> Result<String, Refusal>;
    /// `git diff-tree -z --no-commit-id --no-renames -r --name-status <commit>`: each file the
    /// commit adds, changes, or deletes against its first parent, its status and its path.
    fn changes(&mut self, commit: &str) -> Result<Vec<u8>, Refusal>;
    /// The bytes of the file at the revision, none where the revision or the file is none.
    fn file(&mut self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, Refusal>;
    /// `git diff-tree -r --no-commit-id -p -U0 --no-color <commit> -- <path>`, the path literal.
    fn patch(&mut self, commit: &str, path: &str) -> Result<Vec<u8>, Refusal>;
}

/// The report and whether `--require` failed on it.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub report: Vec<u8>,
    pub failed: bool,
}

/// The status letter and the path of each entry of `git diff-tree -z --name-status`.
fn entries(listing: &[u8]) -> Vec<(&[u8], &[u8])> {
    let mut fields = listing.split(|&b| b == 0).filter(|field| !field.is_empty());
    let mut entries = Vec::new();
    while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
        entries.push((status, path));
    }
    entries
}

/// Whether the path is a project ADR the sensor holds: a file `docs/adr/<name>.md` directly under
/// `docs/adr/`, `README.md`, `template.md`, and each `NUC-` ADR aside.
pub fn held(path: &[u8]) -> bool {
    let Some(name) = path.strip_prefix(b"docs/adr/") else {
        return false;
    };
    name.ends_with(b".md")
        && !name.contains(&b'/')
        && name != b"README.md"
        && name != b"template.md"
        && !name.starts_with(b"NUC-")
}

/// Whether the text is accepted: its first line that starts `- **Status:**` holds `accepted`. A
/// binary file, one with a NUL byte, has no line to read, as grep reads none of it.
pub fn accepted(text: Option<&[u8]>) -> bool {
    let Some(text) = text.filter(|text| !text.contains(&0)) else {
        return false;
    };
    text.split(|&b| b == b'\n')
        .find(|line| line.starts_with(b"- **Status:**"))
        .is_some_and(|line| line.windows(8).any(|w| w == b"accepted"))
}

/// Whether a line of the file is a Status or a Date line, which a flip changes.
fn flip_line(line: &[u8]) -> bool {
    line.starts_with(b"- **Status:**") || line.starts_with(b"- **Date:**")
}

/// A hunk's head `@@ -<a>[,<b>] +<c>[,<d>] @@`: the old start, the new start, and the new count.
fn hunk_head(line: &[u8]) -> Option<(u64, u64, u64)> {
    let head = regex!(r"(?-u)^@@ -([0-9]+)(?:,[0-9]+)? \+([0-9]+)(?:,([0-9]+))? @@");
    let caps = head.captures(line)?;
    let number = |i: usize| -> Option<u64> {
        caps.get(i).map_or(Some(1), |m| {
            std::str::from_utf8(m.as_bytes()).ok()?.parse().ok()
        })
    };
    Some((number(1)?, number(2)?, number(3)?))
}

/// The line of each hunk of a patch that changes a line other than a Status or a Date line: in
/// the commit's file, or in the parent's where the hunk adds no line. Inside a hunk a line of
/// `---` or `+++` is a line of the file; the headers of the file stand before the first hunk.
pub fn beyond_flip(patch: &[u8]) -> Vec<u64> {
    let mut lines = Vec::new();
    let mut hunk: Option<(u64, bool)> = None;
    for line in patch.split(|&b| b == b'\n') {
        if let Some((old, new, count)) = hunk_head(line) {
            if let Some((at, true)) = hunk {
                lines.push(at);
            }
            hunk = Some((if count == 0 { old } else { new }, false));
        } else if let Some((_, beyond)) = hunk.as_mut()
            && let Some((&first, rest)) = line.split_first()
            && (first == b'-' || first == b'+')
            && !flip_line(rest)
        {
            *beyond = true;
        }
    }
    if let Some((at, true)) = hunk {
        lines.push(at);
    }
    lines
}

/// `s` where the count is not one.
fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

/// The path as text, which git takes back as an argument; refused where it is no UTF-8.
fn spelled(path: &[u8]) -> Result<&str, Refusal> {
    std::str::from_utf8(path).map_err(|_| Refusal {
        sensor: SENSOR.name,
        reason: "name",
        message: format!(
            "'{}': a name git gives that is no UTF-8, which nuc cannot hand back to git",
            String::from_utf8_lossy(path)
        ),
    })
}

/// The report on the commits from `base` to `head`, and whether `--require` fails on it.
pub fn report(
    repo: &mut dyn Repo,
    base: &str,
    head: &str,
    require: bool,
) -> Result<Outcome, Refusal> {
    let commits = repo.commits(&format!("{base}..{head}"))?;
    let mut findings: Vec<Vec<u8>> = Vec::new();
    let mut held_changes = 0usize;
    for commit in &commits {
        let message = repo.message(commit)?;
        if message
            .split(|&b| b == b'\n')
            .any(|line| line == b"ADR map:")
        {
            continue;
        }
        let short = repo.short(commit)?;
        for (status, path) in entries(&repo.changes(commit)?) {
            if !held(path) {
                continue;
            }
            let path = spelled(path)?;
            let parent = format!("{commit}^");
            if !accepted(repo.file(&parent, path)?.as_deref())
                && !accepted(repo.file(commit, path)?.as_deref())
            {
                continue;
            }
            held_changes += 1;
            if status == b"D" {
                findings.push(
                    format!(
                        "{short}: {path}: an accepted ADR deleted outside a normalization \
                         [sense/{}:{DELETED}]",
                        SENSOR.name
                    )
                    .into_bytes(),
                );
                continue;
            }
            for line in beyond_flip(&repo.patch(commit, path)?) {
                findings.push(
                    format!(
                        "{short}: {path}:{line}: a line of an accepted ADR changed outside its \
                         Status and Date — supersede it, or leave it to a normalization \
                         [sense/{}:{CHANGED}]",
                        SENSOR.name
                    )
                    .into_bytes(),
                );
            }
        }
    }
    let range = format!("{}..{}", repo.short(base)?, repo.short(head)?);
    let read = format!(
        "{LABEL} ({range}): {} commit{} read, {held_changes} change{} of accepted ADRs",
        commits.len(),
        plural(commits.len()),
        plural(held_changes)
    );
    let mut out = Vec::new();
    if findings.is_empty() {
        out.extend_from_slice(format!("{read}, each a flip.\n").as_bytes());
    } else {
        out.extend_from_slice(
            format!(
                "{read}; {} finding{} below (NUC-decisions-are-proposed-then-accepted §6):\n",
                findings.len(),
                plural(findings.len())
            )
            .as_bytes(),
        );
        for finding in &findings {
            out.extend_from_slice(b"  - ");
            out.extend_from_slice(finding);
            out.push(b'\n');
        }
    }
    Ok(Outcome {
        report: out,
        failed: require && !findings.is_empty(),
    })
}

#[cfg(test)]
mod tests {
    //! Verifies: API-adr-text-holds-accepted-text, NUC-decisions-are-proposed-then-accepted

    use super::*;

    #[test]
    fn a_held_adr_is_a_project_adr_directly_under_docs_adr() {
        for (path, is) in [
            (&b"docs/adr/API-a.md"[..], true),
            (b"docs/adr/NUC-a.md", false),
            (b"docs/adr/README.md", false),
            (b"docs/adr/template.md", false),
            (b"docs/adr/sub/API-a.md", false),
            (b"docs/adr/API-a.txt", false),
            (b"docs/API-a.md", false),
        ] {
            assert_eq!(held(path), is, "{}", String::from_utf8_lossy(path));
        }
    }

    #[test]
    fn accepted_reads_the_first_status_line_and_no_binary_file() {
        let text = |status: &str| format!("# T\n\n- **Status:** {status}\n");
        assert!(accepted(Some(text("🟢 accepted").as_bytes())));
        assert!(!accepted(Some(text("🟡 proposed").as_bytes())));
        assert!(!accepted(Some(text("⚪ superseded by X").as_bytes())));
        assert!(!accepted(Some(
            b"- **Status:** proposed\n- **Status:** accepted\n"
        )));
        assert!(!accepted(Some(b"- **Status:** accepted\0\n")));
        assert!(!accepted(None));
    }

    #[test]
    fn a_hunk_beyond_the_flip_is_named_by_its_line() {
        let patch = b"diff --git a/f b/f\n--- a/f\n+++ b/f\n\
                      @@ -3 +3 @@\n-- **Status:** p\n+- **Status:** a\n\
                      @@ -4,0 +5,2 @@\n+x\n+y\n\
                      @@ -9 +10,0 @@\n-gone\n\
                      @@ -12 +12 @@\n---- \n++++\n";
        assert_eq!(beyond_flip(patch), vec![5, 9, 12]);
        assert_eq!(
            beyond_flip(b"@@ -4 +4 @@\n-- **Date:** 1\n+- **Date:** 2\n"),
            Vec::<u64>::new()
        );
    }

    #[test]
    fn the_listing_reads_as_pairs() {
        assert_eq!(
            entries(b"M\0docs/adr/a.md\0D\0b c\0"),
            vec![(&b"M"[..], &b"docs/adr/a.md"[..]), (b"D", b"b c")]
        );
    }
}
