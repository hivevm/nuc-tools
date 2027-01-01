//! `nuc sense adr-text`: a sensor of `nuc`'s own (API-adr-text-holds-accepted-text), which
//! ports this repository's `scripts/check-adr-text.sh`. It reads each commit of a range, merges
//! left out, and reports each that changes an accepted project ADR beyond its Status and Date
//! lines, or deletes one (NUC-decisions-are-proposed-then-accepted §5, §6), and each line a commit
//! adds to a project ADR whose sentence names another ADR by a status that still moves, which the
//! ADR can no longer follow once accepted. A commit whose message holds a line `ADR map:` alone, a
//! normalization or a take-up, passes. The core asks the history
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
              one (deleted). It reports too each line a commit adds to a project ADR, accepted \
              or not, whose sentence, read across the lines of its paragraph, names another ADR \
              by its identifier or as the proposed or the accepted ADR, and names it by a status \
              that still moves, proposed or accepted (named): an acceptance on a date or in the \
              past tense, an ADR in general, and the ADR's own status aside. A commit whose \
              message holds a line `ADR map:` alone, a normalization or a take-up, passes. With \
              `--require`, it fails on any finding.",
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
        NAMED,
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
/// The reason of a finding on an added line that names another ADR by a status that moves.
pub const NAMED: &str = "named";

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
    /// `git ls-tree -z --name-only <rev> docs/adr/`: the entries of the record at the revision.
    fn record(&mut self, rev: &str) -> Result<Vec<u8>, Refusal>;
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

/// The numbers of the lines a patch adds to the file or changes in it.
pub fn added_lines(patch: &[u8]) -> Vec<u64> {
    patch
        .split(|&b| b == b'\n')
        .filter_map(hunk_head)
        .flat_map(|(_, new, count)| new..new.saturating_add(count))
        .collect()
}

/// The categories of the identifiers of an ADR, from a listing of `git ls-tree -z --name-only`:
/// of each `docs/adr/<CAT>-<rest>.md`, the two to five capital letters of `<CAT>`.
pub fn categories(listing: &[u8]) -> Vec<Vec<u8>> {
    let file = regex!(r"(?-u)^docs/adr/([A-Z]{2,5})-.*[.]md$");
    listing
        .split(|&b| b == 0)
        .filter_map(|name| file.captures(name))
        .map(|caps| caps[1].to_vec())
        .collect()
}

/// Whether the byte is one of a word, as an identifier's: a letter, a digit, `_`, or `-`.
fn word(byte: Option<&u8>) -> bool {
    byte.is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The status words that still move, as a sentence writes them.
const STATUS_WORDS: [&[u8]; 4] = [b"proposed", b"Proposed", b"accepted", b"Accepted"];

/// Whether the status word at `at` of the sentence counts: a word of its own, and none of the
/// forms that name no status that moves.
fn counts(sentence: &[u8], at: usize) -> bool {
    let (before, after) = (&sentence[..at], &sentence[at + 8..]);
    if word(before.last()) || word(after.first()) {
        return false;
    }
    let on_a_date = regex!(r"(?-u)^ on [0-9]");
    let past = regex!(r"(?-u)(^|[^A-Za-z0-9_-])(was|were) $");
    let general = regex!(r"(?-u)(^|[^A-Za-z0-9_-])([Aa]n?|[Aa]ny|[Ee]ach|[Ee]very|[Nn]o|[Tt]wo) $");
    let an_adr = regex!(r"(?-u)^ (project )?ADR");
    let own = regex!(r"(?-u)(^|[^A-Za-z0-9_-])[Tt]his ADR (is|stays|remains) $");
    !(on_a_date.is_match(after)
        || past.is_match(before)
        || (general.is_match(before) && an_adr.is_match(after))
        || own.is_match(before))
}

/// What a sentence reader needs of the file: its own identifier, the lines the commit adds, and
/// the categories of identifiers.
pub struct Context<'a> {
    pub own: &'a [u8],
    pub added: &'a [u64],
    pub categories: &'a [Vec<u8>],
}

impl Context<'_> {
    /// Whether the sentence names another ADR: by an identifier of a known category with no
    /// letter, digit, `_`, or `-` beside it, not the file's own; or as the proposed or the
    /// accepted ADR.
    fn names_other(&self, sentence: &[u8]) -> bool {
        let sibling = regex!(r"(?-u)(^|[^A-Za-z0-9_-])[Tt]he (proposed|accepted) (project )?ADR");
        if sibling.is_match(sentence) {
            return true;
        }
        let id = regex!(r"(?-u)[A-Z][A-Z]+-[a-z0-9]+(-[a-z0-9]+)*");
        let mut from = 0;
        while let Some(found) = id.find_at(sentence, from) {
            let (start, end) = (found.start(), found.end());
            let before = start.checked_sub(1).and_then(|at| sentence.get(at));
            let name = found.as_bytes();
            let category = &name[..name.iter().position(|&b| b == b'-').unwrap_or(name.len())];
            if !word(before)
                && !word(sentence.get(end))
                && self.categories.iter().any(|known| known == category)
                && name != self.own
            {
                return true;
            }
            from = start + 1;
        }
        false
    }
}

/// The paragraph being read: its text, the lines joined by a space, and of each line the offset
/// it starts at in the text and its number in the file.
#[derive(Default)]
struct Paragraph {
    text: Vec<u8>,
    starts: Vec<usize>,
    numbers: Vec<u64>,
}

impl Paragraph {
    /// The line joined, its leading blanks dropped.
    fn add(&mut self, line: &[u8], number: u64) {
        let line = &line[line
            .iter()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .count()..];
        if !self.starts.is_empty() {
            self.text.push(b' ');
        }
        self.starts.push(self.text.len());
        self.numbers.push(number);
        self.text.extend_from_slice(line);
    }

    /// The index of the line the offset stands on.
    fn line_at(&self, at: usize) -> usize {
        let mut i = self.starts.len().saturating_sub(1);
        while i > 0 && self.starts[i] > at {
            i -= 1;
        }
        i
    }

    /// Each sentence of the paragraph read, and the paragraph emptied. A sentence ends at `.`,
    /// `!`, or `?` before a space or the end, after any closing `*`, `_`, `)`, `"`, or `` ` ``.
    fn flush(&mut self, context: &Context, found: &mut Vec<u64>) {
        let text = std::mem::take(&mut self.text);
        let n = text.len();
        let (mut from, mut k) = (0, 0);
        while k < n {
            if !matches!(text[k], b'.' | b'!' | b'?') {
                k += 1;
                continue;
            }
            let mut end = k + 1;
            while end < n && matches!(text[end], b'*' | b'_' | b')' | b'"' | b'`') {
                end += 1;
            }
            if end < n && text[end] != b' ' {
                k += 1;
                continue;
            }
            self.sentence(&text, from, end, context, found);
            from = end + 1;
            k = end + 1;
        }
        if from < n {
            self.sentence(&text, from, n, context, found);
        }
        self.starts.clear();
        self.numbers.clear();
    }

    /// The line of each status word that counts in the sentence `text[from..to]`, where it names
    /// another ADR and spans a line the commit adds, each line once.
    fn sentence(
        &self,
        text: &[u8],
        from: usize,
        to: usize,
        context: &Context,
        found: &mut Vec<u64>,
    ) {
        let sentence = &text[from..to];
        let moving = regex!(r"(?-u)[Pp]roposed|[Aa]ccepted");
        if !moving.is_match(sentence) || !context.names_other(sentence) {
            return;
        }
        let (first, last) = (
            self.line_at(from),
            self.line_at(to.saturating_sub(1).max(from)),
        );
        if !(first..=last).any(|i| context.added.contains(&self.numbers[i])) {
            return;
        }
        for at in 0..sentence.len().saturating_sub(7) {
            if STATUS_WORDS.contains(&&sentence[at..at + 8]) && counts(sentence, at) {
                let number = self.numbers[self.line_at(from + at)];
                if !found.contains(&number) {
                    found.push(number);
                }
            }
        }
    }
}

/// The lines of the text of an ADR that name another ADR by a status that still moves, in the
/// order they are found, each once. A paragraph ends at a blank line; a heading and a table row
/// stand alone, a list item opens a paragraph, and a fenced block and the Status line are not read.
pub fn status_named(text: &[u8], context: &Context) -> Vec<u64> {
    let fence = regex!(r"(?-u)^[ \t]*(```|~~~)");
    let row = regex!(r"(?-u)^[ \t]*\|");
    let item = regex!(r"(?-u)^[ \t]*([-*+]|[0-9]+\.)[ \t]");
    let mut found = Vec::new();
    let mut paragraph = Paragraph::default();
    let mut fenced = false;
    let mut lines: Vec<&[u8]> = text.split(|&b| b == b'\n').collect();
    if text.ends_with(b"\n") {
        lines.pop();
    }
    for (number, line) in (1u64..).zip(lines) {
        if fence.is_match(line) {
            paragraph.flush(context, &mut found);
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if line.starts_with(b"- **Status:**") || line.iter().all(|&b| b == b' ' || b == b'\t') {
            paragraph.flush(context, &mut found);
            continue;
        }
        if line.starts_with(b"#") || row.is_match(line) {
            paragraph.flush(context, &mut found);
            paragraph.add(line, number);
            paragraph.flush(context, &mut found);
            continue;
        }
        if item.is_match(line) {
            paragraph.flush(context, &mut found);
        }
        paragraph.add(line, number);
    }
    paragraph.flush(context, &mut found);
    found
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

/// What the reading of a range has found so far.
struct Reading<'h> {
    head: &'h str,
    /// The categories of the head, asked once, so that a category only a later commit adds counts.
    of_head: Option<Vec<Vec<u8>>>,
    findings: Vec<Vec<u8>>,
    /// The changes of accepted ADRs.
    held_changes: usize,
}

impl Reading<'_> {
    /// A finding of the commit on the path, its line where it names one, and its reason.
    fn finding(&mut self, short: &str, at: &str, message: &str, reason: &str) {
        self.findings.push(
            format!("{short}: {at}: {message} [sense/{}:{reason}]", SENSOR.name).into_bytes(),
        );
    }

    /// The findings of the status words on the lines `added` the commit adds to the held path.
    fn named(
        &mut self,
        repo: &mut dyn Repo,
        (commit, short): (&str, &str),
        path: &str,
        added: &[u64],
    ) -> Result<(), Refusal> {
        // A path that names no blob, such as a submodule, has no text to read.
        let text = repo.file(commit, path)?.unwrap_or_default();
        if self.of_head.is_none() {
            self.of_head = Some(categories(&repo.record(self.head)?));
        }
        let mut known = categories(&repo.record(commit)?);
        known.extend(self.of_head.iter().flatten().cloned());
        let own = path.rsplit('/').next().unwrap_or(path);
        let context = Context {
            own: own.strip_suffix(".md").unwrap_or(own).as_bytes(),
            added,
            categories: &known,
        };
        for line in status_named(&text, &context) {
            self.finding(
                short,
                &format!("{path}:{line}"),
                "a line names the status of another ADR, which moves on while this text cannot \
                 once accepted — name the ADR without it",
                NAMED,
            );
        }
        Ok(())
    }

    /// The findings of the commit on the held path, whose status in the commit is `status`.
    fn path(
        &mut self,
        repo: &mut dyn Repo,
        (commit, short): (&str, &str),
        status: &[u8],
        path: &str,
    ) -> Result<(), Refusal> {
        // A deletion adds no line, so no line of it names a status.
        let deleted = status == b"D";
        let patch = if deleted {
            Vec::new()
        } else {
            repo.patch(commit, path)?
        };
        let added = added_lines(&patch);
        if !added.is_empty() {
            self.named(repo, (commit, short), path, &added)?;
        }
        if !accepted(repo.file(&format!("{commit}^"), path)?.as_deref())
            && !accepted(repo.file(commit, path)?.as_deref())
        {
            return Ok(());
        }
        self.held_changes += 1;
        if deleted {
            self.finding(
                short,
                path,
                "an accepted ADR deleted outside a normalization",
                DELETED,
            );
        }
        for line in beyond_flip(&patch) {
            self.finding(
                short,
                &format!("{path}:{line}"),
                "a line of an accepted ADR changed outside its Status and Date — supersede it, or \
                 leave it to a normalization",
                CHANGED,
            );
        }
        Ok(())
    }
}

/// The report on the commits from `base` to `head`, and whether `--require` fails on it.
pub fn report(
    repo: &mut dyn Repo,
    base: &str,
    head: &str,
    require: bool,
) -> Result<Outcome, Refusal> {
    let commits = repo.commits(&format!("{base}..{head}"))?;
    let mut reading = Reading {
        head,
        of_head: None,
        findings: Vec::new(),
        held_changes: 0,
    };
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
            if held(path) {
                reading.path(repo, (commit, &short), status, spelled(path)?)?;
            }
        }
    }
    let range = format!("{}..{}", repo.short(base)?, repo.short(head)?);
    let Reading {
        findings,
        held_changes,
        ..
    } = reading;
    let read = format!(
        "{LABEL} ({range}): {} commit{} read, {held_changes} change{} of accepted ADRs",
        commits.len(),
        plural(commits.len()),
        plural(held_changes)
    );
    let mut out = Vec::new();
    if findings.is_empty() {
        out.extend_from_slice(
            format!("{read}, each a flip; no added line names the status of another ADR.\n")
                .as_bytes(),
        );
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

    fn named(text: &str, added: &[u64]) -> Vec<u64> {
        let categories = vec![b"API".to_vec()];
        let context = Context {
            own: b"API-own",
            added,
            categories: &categories,
        };
        status_named(text.as_bytes(), &context)
    }

    #[test]
    fn a_line_gives_one_finding_and_only_an_added_sentence_counts() {
        let other = crate::testing::cat_id("API", "other");
        let text = format!("{other} is proposed. {other} stays accepted.\nIt is {other}.\n");
        assert_eq!(named(&text, &[1]), vec![1]);
        assert_eq!(named(&text, &[2]), Vec::<u64>::new());
        let own = "API-own stays proposed.\n";
        assert_eq!(named(own, &[1]), Vec::<u64>::new());
    }

    #[test]
    fn a_sentence_is_read_across_its_paragraph_and_a_fence_is_not_read() {
        let other = crate::testing::cat_id("API", "other");
        let text = format!(
            "The keys, which\n{other} declares, stay\nproposed.\n\n```\n{other} is proposed\n```\n"
        );
        assert_eq!(named(&text, &[1]), vec![3]);
        assert_eq!(named(&text, &[6]), Vec::<u64>::new());
        assert!(!counts(b"It was accepted on 2026-01-01", 7));
        assert!(!counts(b"an accepted ADR", 3));
        assert!(counts(b"an accepted rule", 3));
        assert!(!counts(b"unaccepted", 2));
    }

    #[test]
    fn the_added_lines_and_the_categories_are_read() {
        assert_eq!(
            added_lines(b"@@ -1 +1 @@\n-a\n+b\n@@ -4,0 +5,2 @@\n+c\n+d\n@@ -9 +10,0 @@\n-e\n"),
            vec![1, 5, 6]
        );
        assert_eq!(
            categories(b"docs/adr/API-a.md\0docs/adr/README.md\0docs/adr/TOOLONG-a.md\0docs/adr/OPS-b.md\0"),
            vec![b"API".to_vec(), b"OPS".to_vec()]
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
