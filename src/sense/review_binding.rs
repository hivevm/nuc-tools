//! `nuc sense review-binding`: the commits of a change and the review that binds them, as the
//! template's `scripts/sensor-review-binding.sh` reports them. The line `Reviewed at: <commit>` of
//! a hand-off is held against the commits between a base and a head: the hand-off of the branch
//! alone binds them, and the merges between them are listed, as the branch integrates linearly.
//! Every commit that changes the text of an ADR together with another path is listed too. The
//! sensor asks the repository through [`Repo`], which the shell answers with git, in the order the
//! bash asks; it reads the answers as the bash's grep, sed, awk, and `[[ ]]` do, under `LC_ALL=C`.
//!
//! From [`FOLD`] on, a field of the hand-off counts only on a line of its own, outside HTML
//! comments and fenced blocks; the report lists each heading and field of [`TEMPLATE`] the hand-off
//! lacks; and a hand-off reviewed at the head that names a fold on `Folded from:` binds by the tree
//! and the base it recorded.
//!
//! From [`HAND_OFF_COMMIT`] on, the hand-off is a commit, which [`change::find_handoff`] finds by
//! its trailers `Reviewed-tree:` and `Reviewed-base:`, and no file is read: the review binds while
//! the head keeps the reviewed tree, and the commits that change the tree after the newest one with
//! it are listed.

use regex::bytes::Regex;

use super::change::{self, Merges};
use super::{Refusal, Sensor};
use crate::adr;
use crate::bash;
use crate::config::Version;

/// The expression, compiled once a run at the site that names it, as `src/adr.rs` keeps its own.
macro_rules! regex {
    ($pattern:literal) => {{
        static COMPILED: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        COMPILED.get_or_init(|| Regex::new($pattern).expect("a valid pattern"))
    }};
}

/// The sensor, which reports alike on every release from v0.11.0 on but at `FOLD` and
/// `HAND_OFF_COMMIT` and `CORRECTION`.
pub const SENSOR: Sensor = Sensor {
    name: "review-binding",
    since: crate::rules::EARLIEST,
    changes: &[FOLD, HAND_OFF_COMMIT, CORRECTION],
    reasons: &["ref", "git", "file", super::ENVIRONMENT, super::RELEASE],
};

/// The release from which the hand-off is read by its lines of their own, the template's headings
/// and fields it lacks are listed, and a fold that keeps the reviewed tree and base keeps the
/// review.
pub const FOLD: Version = Version(0, 13, 0);

/// The release from which the hand-off is a commit, which `change::find_handoff` finds by its
/// trailers `Reviewed-tree:` and `Reviewed-base:`, and the sensor takes no `--hand-off`.
pub const HAND_OFF_COMMIT: Version = Version(0, 13, 1);

/// The release from which the template repository's correction of its own accepted ADRs with their
/// lines of the budget is no commit that mixes ADR text with other paths.
pub const CORRECTION: Version = Version(0, 14, 1);

/// Whether the sensor of the release takes `--hand-off <file>`, which the bash refuses from
/// [`HAND_OFF_COMMIT`] on as an argument it does not read.
pub fn takes_hand_off(release: Version) -> bool {
    release < HAND_OFF_COMMIT
}

/// The pull request template whose headings and fields a hand-off is held to from [`FOLD`] on.
pub const TEMPLATE: &str = ".github/PULL_REQUEST_TEMPLATE.md";

/// The label that opens each headline of the report.
pub const LABEL: &str = "Review binding sensor";

/// The arguments as the bash reads them.
#[derive(Debug, PartialEq, Eq)]
pub struct Args<'a> {
    /// The path `--hand-off` names, from where `nuc` runs: none where `--hand-off` is not given,
    /// and empty where it is given without a value or with an empty one.
    pub hand_off: Option<&'a str>,
    pub base: Option<&'a str>,
    pub head: Option<&'a str>,
}

/// The arguments as the bash reads them: `--hand-off <file>` first, then the base
/// and the head; none where `nuc sense` refuses them: `--root` wherever it stands
/// (API-sensors-ported-while-git-only), and what [`super::positional`] refuses, one rule for every
/// sensor that takes a base and a head.
pub fn parse<'a>(args: &[&'a str]) -> Option<Args<'a>> {
    if args.contains(&"--root") {
        return None;
    }
    let (hand_off, rest) = match args {
        ["--hand-off", path, rest @ ..] => (Some(*path), rest),
        ["--hand-off"] => (Some(""), &[][..]),
        rest => (None, rest),
    };
    let positional = super::positional(rest, 2)?;
    Some(Args {
        hand_off,
        base: positional.first().copied(),
        head: positional.get(1).copied(),
    })
}

/// What the sensor asks the repository, each as the bash asks git; the shell answers. A revision is
/// passed as the bash passes it, such as `<merge>^2`. It extends [`change::Merges`], what the
/// finder of the hand-off commit asks.
pub trait Repo: Merges {
    /// The commit `git rev-parse --verify -q <rev>^{commit}` names, none where it fails.
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal>;
    /// The object `git rev-parse <rev>` names.
    fn full(&mut self, rev: &str) -> Result<String, Refusal>;
    /// The short hash `git rev-parse --short <rev>` gives.
    fn short(&mut self, rev: &str) -> Result<String, Refusal>;
    /// Whether `git merge-base --is-ancestor <ancestor> <rev>` exits 0.
    fn is_ancestor(&mut self, ancestor: &str, rev: &str) -> Result<bool, Refusal>;
    /// The lines of `git rev-list <options> <range>`.
    fn rev_list(&mut self, options: &[&str], range: &str) -> Result<Vec<Vec<u8>>, Refusal>;
    /// `git rev-list --count <options> <range>`.
    fn count(&mut self, options: &[&str], range: &str) -> Result<u64, Refusal>;
    /// The lines of `git log --format='%h %s' <range>`.
    fn subjects(&mut self, range: &str) -> Result<Vec<Vec<u8>>, Refusal>;
    /// `git log -1 --format='%h %s' <commit>`, as a command substitution gives it.
    fn subject(&mut self, commit: &str) -> Result<Vec<u8>, Refusal>;
    /// The lines of `git diff --stat <from> <to>`.
    fn stat(&mut self, from: &str, to: &str) -> Result<Vec<Vec<u8>>, Refusal>;
    /// `git diff-tree -r --root --no-commit-id -p -U0 --no-color <commit> -- <pathspecs>`.
    fn patch(&mut self, commit: &str, pathspecs: &[&str]) -> Result<Vec<u8>, Refusal>;
    /// The lines of `git diff-tree -r --root --no-commit-id --name-only <commit> -- . <exclude>`,
    /// the paths outside `docs/adr/`.
    fn outside_record(&mut self, commit: &str) -> Result<Vec<Vec<u8>>, Refusal>;
    /// The bytes `git show <rev>:<path>` gives for a file, none where the revision or the file is
    /// none.
    fn file(&mut self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, Refusal>;
    /// The bytes of the hand-off, read only where the bash reads it.
    fn hand_off(&mut self) -> Result<Vec<u8>, Refusal>;
    /// The bytes of [`TEMPLATE`] in the tree where `-f` finds it, none where it is no file.
    fn template(&mut self) -> Result<Option<Vec<u8>>, Refusal>;
    /// Whether `git cat-file -e <object>` exits 0.
    fn exists(&mut self, object: &str) -> Result<bool, Refusal>;
    /// The object `git rev-parse <rev>` names, none where it fails, as for the parent of a root
    /// commit.
    fn object(&mut self, rev: &str) -> Result<Option<String>, Refusal>;
}

/// The pathspecs of the ADR files whose text a commit can change, as the bash's glob names them.
fn adr_pathspecs() -> Vec<String> {
    adr::CATEGORY_PATTERNS
        .iter()
        .map(|pattern| format!(":(glob)docs/adr/{pattern}"))
        .collect()
}

/// The pathspecs of the paths outside the record, the index under `docs/adr/` among those left out.
pub const OUTSIDE_RECORD: [&str; 2] = [".", ":(exclude)docs/adr/"];

/// The commit a message's first `Reviewed at:` line names, as grep finds the line and sed cuts the
/// commit out of it, before [`FOLD`]: a line that may open with a list mark. None where no line
/// names one.
fn reviewed(message: &[u8]) -> Option<Vec<u8>> {
    let pattern =
        regex!(r"(?-u)^[[:space:]]*([-*][[:space:]]+)?Reviewed at:[[:space:]]*[^[:space:]]");
    let line = bash::sed_lines(message).find(|line| pattern.is_match(line))?;
    cut_reviewed(line)
}

/// The commit the first field `Reviewed at:` names among the lines of the hand-off, as grep finds
/// it among the fields from [`FOLD`] on. None where no field names one.
fn reviewed_field(lines: &[Line]) -> Option<Vec<u8>> {
    let pattern = regex!(r"(?-u)^Reviewed at:[[:space:]]*[^[:space:]]");
    let line = fields(lines).find(|line| pattern.is_match(line))?;
    cut_reviewed(line)
}

/// The commit sed cuts out of a `Reviewed at:` line: the word after the first colon, up to a space
/// or a comma, its backticks dropped; none where that leaves nothing.
fn cut_reviewed(line: &[u8]) -> Option<Vec<u8>> {
    let colon = line
        .iter()
        .position(|&b| b == b':')
        .expect("the line has its colon");
    let rest = &line[colon + 1..];
    let rest = &rest[rest
        .iter()
        .position(|&b| !bash::is_space(b))
        .unwrap_or(rest.len())..];
    let ends = |b: u8| bash::is_space(b) || b == b',';
    let word = &rest[..rest.iter().position(|&b| ends(b)).unwrap_or(rest.len())];
    let word: Vec<u8> = word.iter().copied().filter(|&b| b != b'`').collect();
    (!word.is_empty()).then_some(word)
}

/// The commit as a hash, where it reads as one, `^[0-9a-fA-F]{7,40}$`: a name that is none, such
/// as a branch's or `HEAD~1`, resolves to wherever it points now, not to what the review saw.
fn as_hash(word: &[u8]) -> Option<&str> {
    let hash = (7..=40).contains(&word.len()) && word.iter().all(u8::is_ascii_hexdigit);
    hash.then(|| std::str::from_utf8(word).expect("hex digits are ASCII"))
}

/// What a `Reviewed at:` line binds among the commits after one up to a tip.
#[derive(Debug, PartialEq, Eq)]
pub enum Binding {
    /// No line names a commit.
    Unnamed,
    /// The line names what is no commit of them, as written.
    Elsewhere(Vec<u8>),
    /// The review saw the tip.
    AtTip,
    /// Commits landed after the review: their count, the short hash of the reviewed one, and the
    /// lines of their log and of the diffstat they add up to.
    After {
        count: u64,
        short: String,
        log: Vec<Vec<u8>>,
        stat: Vec<Vec<u8>>,
    },
}

/// What the word of the `Reviewed at:` line binds among the commits after `before` up to `tip`, as
/// `bind` of the bash asks git: a hash only, that names a commit the tip has and `before` has not,
/// and whose ref git does not prefer to it.
fn bind(
    repo: &mut dyn Repo,
    word: Option<Vec<u8>>,
    tip: &str,
    before: &str,
) -> Result<Binding, Refusal> {
    let Some(word) = word else {
        return Ok(Binding::Unnamed);
    };
    let mut sha = None;
    if let Some(hash) = as_hash(&word) {
        sha = repo
            .commit(hash)?
            .filter(|sha| sha.starts_with(&hash.to_ascii_lowercase()));
    }
    let Some(sha) = sha else {
        return Ok(Binding::Elsewhere(word));
    };
    if !repo.is_ancestor(&sha, tip)? || repo.is_ancestor(&sha, before)? {
        return Ok(Binding::Elsewhere(word));
    }
    if sha == repo.full(tip)? {
        return Ok(Binding::AtTip);
    }
    let range = format!("{sha}..{tip}");
    Ok(Binding::After {
        count: repo.count(&[], &range)?,
        short: repo.short(&sha)?,
        log: repo.subjects(&range)?,
        stat: repo.stat(&sha, tip)?,
    })
}

/// A line of the hand-off as `hand_off_lines` of the bash prints it, from [`FOLD`] on: a heading,
/// its trailing blanks dropped, or a line that stands where a field can, its list mark and
/// indentation dropped.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    Heading(Vec<u8>),
    Field(Vec<u8>),
}

/// The lines that stand where a field can, as `sed -n 's/^F //p'` gives them.
fn fields(lines: &[Line]) -> impl Iterator<Item = &[u8]> {
    lines.iter().filter_map(|line| match line {
        Line::Field(field) => Some(field.as_slice()),
        Line::Heading(_) => None,
    })
}

/// Whether awk's `[ \t]` matches the byte.
fn is_blank(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

/// The line with each span of inline code blanked, as `UNCOMMENT_AWK` masks it: each match of
/// `` `[^`]*` ``, from the left, replaced by as many spaces.
fn masked(line: &[u8]) -> Vec<u8> {
    let mut out = line.to_vec();
    let mut from = 0;
    while let Some(open) = out[from..].iter().position(|&b| b == b'`') {
        let open = from + open;
        let Some(close) = out[open + 1..].iter().position(|&b| b == b'`') else {
            break;
        };
        let close = open + 1 + close;
        out[open..=close].fill(b' ');
        from = close + 1;
    }
    out
}

/// The line with its HTML comments cut out, as `uncomment` of the bash's `UNCOMMENT_AWK` cuts
/// them, the one cutter both readers share: `comment` carries an open comment over to the next
/// line, which it ends at its first `-->`, inside inline code too; outside one, a `<!--` inside
/// inline code opens none.
fn uncomment(comment: &mut bool, line: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = line;
    while !rest.is_empty() {
        if *comment {
            let Some(at) = bash::find(rest, b"-->") else {
                return out;
            };
            rest = &rest[at + 3..];
            *comment = false;
        } else {
            let Some(at) = bash::find(&masked(rest), b"<!--") else {
                out.extend_from_slice(rest);
                return out;
            };
            out.extend_from_slice(&rest[..at]);
            rest = &rest[at + 4..];
            *comment = true;
        }
    }
    out
}

/// Each heading and each field of the pull request template outside its comments, as
/// `read_template` of the bash prints them: `## <heading>` with its trailing space dropped, and
/// `- <field>:` up to its first colon, a `**` right after it kept. The bash drops a carriage
/// return that ends a line first, which changes nothing read here: the trailing space a heading
/// drops takes it, and a field ends at its colon.
fn template_fields(template: &[u8]) -> Vec<Vec<u8>> {
    let field = regex!(r"(?-u)^- [^:]+:(\*\*)?");
    let mut comment = false;
    let mut out = Vec::new();
    for line in bash::awk_lines(template) {
        let line = uncomment(&mut comment, line);
        if line.starts_with(b"## ") {
            let end = line
                .iter()
                .rposition(|&b| !bash::is_space(b))
                .map_or(0, |at| at + 1);
            out.push(line[..end].to_vec());
        } else if let Some(found) = field.find(&line) {
            out.push(found.as_bytes().to_vec());
        }
    }
    out
}

/// The key of a field of the template, as the bash holds a line to it: the field without its list
/// mark and without a `**` that ends it.
fn field_key(field: &[u8]) -> &[u8] {
    let key = field.strip_prefix(b"- ").unwrap_or(field);
    key.strip_suffix(b"**").unwrap_or(key)
}

/// The fields a line at the left margin may follow as a trailer follows another, as `known_fields`
/// of the bash prints them: `Reviewed at:`, `Folded from:`, and the template's own.
fn known_fields(template: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut known = vec![b"Reviewed at:".to_vec(), b"Folded from:".to_vec()];
    known.extend(
        template
            .iter()
            .filter(|f| f.starts_with(b"- "))
            .map(|f| field_key(f).to_vec()),
    );
    known
}

/// Where the line before stood, as `hand_off_lines` of the bash tracks it in `prev`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Prev {
    Blank,
    Heading,
    Field,
    Item,
    Other,
}

/// The run of one fence character, backticks or tildes, three or more, that the bytes open with,
/// as `(```+|~~~+)` matches it.
fn fence_run(bytes: &[u8]) -> Option<&[u8]> {
    let mark = *bytes.first()?;
    if mark != b'`' && mark != b'~' {
        return None;
    }
    let len = bytes.iter().take_while(|&&b| b == mark).count();
    (len >= 3).then(|| &bytes[..len])
}

/// The lines of the hand-off as `hand_off_lines` of the bash prints them, given the fields a line
/// at the left margin may follow as a trailer: a fenced block skipped up to a fence of the same
/// character at least as long, an HTML comment cut out outside fences and inline code, and each
/// heading and each line that stands where a field can.
fn hand_off_lines(text: &[u8], known: &[Vec<u8>]) -> Vec<Line> {
    let mut out = Vec::new();
    let mut prev = Prev::Blank;
    let mut comment = false;
    let mut fence: Option<(u8, usize)> = None;
    // No field is empty, which the bash's `field[i] != ""` leaves out.
    let is_field = |line: &[u8]| known.iter().any(|f| line.starts_with(f));
    for line in bash::awk_lines(text) {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let indent = line.iter().take_while(|&&b| is_blank(b)).count();
        if let Some((mark, len)) = fence {
            let run = fence_run(&line[indent..]);
            if let Some(run) = run
                && line[indent + run.len()..].iter().all(|&b| is_blank(b))
                && run[0] == mark
                && run.len() >= len
            {
                fence = None;
                prev = Prev::Blank;
            }
            continue;
        }
        if !comment && let Some(run) = fence_run(&line[indent..]) {
            fence = Some((run[0], run.len()));
            prev = Prev::Other;
            continue;
        }
        let line = uncomment(&mut comment, line);
        if line.iter().all(|&b| is_blank(b)) {
            prev = Prev::Blank;
            continue;
        }
        let hashes = line.iter().take_while(|&&b| b == b'#').count();
        if (1..=6).contains(&hashes) && line.get(hashes).is_none_or(|&b| is_blank(b)) {
            let end = line
                .iter()
                .rposition(|&b| !is_blank(b))
                .map_or(0, |at| at + 1);
            out.push(Line::Heading(line[..end].to_vec()));
            prev = Prev::Heading;
            continue;
        }
        let indent = line.iter().take_while(|&&b| is_blank(b)).count();
        let marked = line
            .get(indent)
            .is_some_and(|&b| matches!(b, b'-' | b'*' | b'+'))
            && line.get(indent + 1).is_some_and(|&b| is_blank(b));
        if marked {
            let after = indent
                + 1
                + line[indent + 1..]
                    .iter()
                    .take_while(|&&b| is_blank(b))
                    .count();
            out.push(Line::Field(line[after..].to_vec()));
            prev = Prev::Item;
            continue;
        }
        if indent == 0 && matches!(prev, Prev::Blank | Prev::Heading | Prev::Field) {
            prev = if is_field(&line) {
                Prev::Field
            } else {
                Prev::Other
            };
            out.push(Line::Field(line));
            continue;
        }
        prev = Prev::Other;
    }
    out
}

/// The finding that lists each heading and field of the template the hand-off lacks, as `lacking`
/// of the bash adds it; none where it lacks none. A heading is held to a heading of the hand-off
/// whole, a field to the start of a line that stands where a field can.
fn lacking(template: &[Vec<u8>], lines: &[Line]) -> Option<Vec<u8>> {
    let missing: Vec<&Vec<u8>> = template
        .iter()
        .filter(|f| {
            if f.starts_with(b"## ") {
                !lines.iter().any(|line| line == &Line::Heading(f.to_vec()))
            } else {
                let key = field_key(f);
                !fields(lines).any(|line| line.starts_with(key))
            }
        })
        .collect();
    if missing.is_empty() {
        return None;
    }
    let what = if missing.len() == 1 {
        "heading or field"
    } else {
        "headings and fields"
    };
    let mut out =
        format!("the hand-off lacks {} {what} of {TEMPLATE}:", missing.len()).into_bytes();
    for f in missing {
        out.extend_from_slice(b"\n    ");
        out.extend_from_slice(f);
    }
    Some(out)
}

/// What a hand-off reviewed at the head says of a fold, as `fold` of the bash decides it.
#[derive(Debug, PartialEq, Eq)]
enum Fold {
    /// No field `Folded from:`.
    Absent,
    /// The fold kept the recorded tree and base: the folded head, as its first seven digits.
    Kept(String),
    /// The fold binds nothing, with the finding that says why.
    Broken(Vec<u8>),
}

/// The first seven bytes of a hash, as `${x:0:7}` gives them.
fn seven(hash: &str) -> &str {
    &hash[..hash.len().min(7)]
}

/// The fold the first field `Folded from:` names, its backticks dropped, held to the head and the
/// base as `fold` of the bash asks git: the recorded tree and base against the head's, and, where
/// the folded head resolves, against its own first.
fn fold(repo: &mut dyn Repo, lines: &[Line], head: &str, base: &str) -> Result<Fold, Refusal> {
    let Some(line) = fields(lines).find(|line| line.starts_with(b"Folded from:")) else {
        return Ok(Fold::Absent);
    };
    let line: Vec<u8> = line.iter().copied().filter(|&b| b != b'`').collect();
    let pattern = regex!(
        r"(?-u)^Folded from:[[:space:]]*([0-9a-fA-F]{7,40})[[:space:]]*,[[:space:]]*tree[[:space:]]+([0-9a-fA-F]{7,40})[[:space:]]*,[[:space:]]*base[[:space:]]+([0-9a-fA-F]{7,40})([^0-9a-fA-F]|$)"
    );
    let Some(caps) = pattern.captures(&line) else {
        return Ok(Fold::Broken(
            "the hand-off: its 'Folded from:' line names no '<commit>, tree <tree>, base \
             <commit>' — the fold binds nothing"
                .as_bytes()
                .to_vec(),
        ));
    };
    let hex =
        |at: usize| String::from_utf8(caps[at].to_ascii_lowercase()).expect("hex digits are ASCII");
    let (folded, tree, base_at) = (hex(1), hex(2), hex(3));
    let head_tree = repo.full(&format!("{head}^{{tree}}"))?;
    let merge = repo.merge_base(head, base)?.unwrap_or_default();
    let from = format!("the hand-off: the fold from {}", seven(&folded));
    let broken = |text: String| Ok(Fold::Broken(text.into_bytes()));
    if repo.exists(&format!("{folded}^{{commit}}"))? {
        let own = repo.full(&format!("{folded}^{{tree}}"))?;
        if !own.starts_with(&tree) {
            return broken(format!(
                "{from} recorded the tree {}, but the folded head has the tree {}: the review \
                 binds nothing",
                seven(&tree),
                seven(&own)
            ));
        }
        let own = repo.merge_base(&folded, base)?.unwrap_or_default();
        if !own.starts_with(&base_at) {
            return broken(format!(
                "{from} recorded the base {}, but the folded head stands on {}: the review binds \
                 nothing",
                seven(&base_at),
                seven(&own)
            ));
        }
    }
    if !merge.starts_with(&base_at) {
        // Where the head and the base have no merge base, the bash's `git rev-parse --short ""`
        // fails and writes nothing on the standard output.
        let short = if merge.is_empty() {
            String::new()
        } else {
            repo.short(&merge)?
        };
        return broken(format!(
            "{from} recorded the base {}, but the head stands on {short}: the base moved, and the \
             review binds nothing",
            seven(&base_at)
        ));
    }
    if !head_tree.starts_with(&tree) {
        let mut finding = format!(
            "{from} recorded the tree {}, but the head has the tree {}: the change is unreviewed",
            seven(&tree),
            seven(&head_tree)
        )
        .into_bytes();
        if repo.exists(&format!("{tree}^{{tree}}"))? {
            finding.push(b':');
            for line in repo.stat(&tree, &head_tree)? {
                finding.extend_from_slice(b"\n   ");
                finding.extend_from_slice(&line);
            }
        } else {
            finding.extend_from_slice(
                b"; the recorded tree is not in this clone, so its diff is not shown",
            );
        }
        return Ok(Fold::Broken(finding));
    }
    Ok(Fold::Kept(seven(&folded).to_owned()))
}

/// The lines of the hand-off and the finding of what it lacks, read as the bash reads them from
/// [`FOLD`] on: the template's headings and fields first, then the hand-off. Not decided: a NUL
/// byte in either file, which the awks do not all read as the other bytes, and a field of the
/// template with a backslash, which awk's `-v` reads as an escape, one awk otherwise than another.
fn read_hand_off(repo: &mut dyn Repo) -> Result<(Vec<Line>, Option<Vec<u8>>), Refusal> {
    let refused = |message: String| Refusal {
        sensor: SENSOR.name,
        reason: "file",
        message,
    };
    let nul = |what: &str| {
        refused(format!(
            "{what} holds a NUL byte, which the awks do not all read as the other bytes"
        ))
    };
    let template = match repo.template()? {
        Some(bytes) if bytes.contains(&0) => return Err(nul(TEMPLATE)),
        Some(bytes) => template_fields(&bytes),
        None => Vec::new(),
    };
    if let Some(f) = template
        .iter()
        .find(|f| !f.starts_with(b"## ") && f.contains(&b'\\'))
    {
        return Err(refused(format!(
            "{TEMPLATE}: the field '{}' holds a backslash, which awk reads as an escape",
            String::from_utf8_lossy(f)
        )));
    }
    let text = repo.hand_off()?;
    if text.contains(&0) {
        return Err(nul("the hand-off"));
    }
    let lines = hand_off_lines(&text, &known_fields(&template));
    let lacks = lacking(&template, &lines);
    Ok((lines, lacks))
}

/// `s` where the count is not one, as the bash's `$( ((n == 1)) || echo s)`.
fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

/// The finding of the hand-off's binding; none for a review at the tip.
fn finding(binding: &Binding) -> Option<Vec<u8>> {
    let mut out = b"the hand-off".to_vec();
    match binding {
        Binding::AtTip => return None,
        Binding::Unnamed => out.extend_from_slice(
            ": no 'Reviewed at:' commit in its message — the review is bound to nothing".as_bytes(),
        ),
        Binding::Elsewhere(word) => {
            out.extend_from_slice(b": reviewed at '");
            out.extend_from_slice(word);
            out.extend_from_slice(b"', which is no commit of the branch since the base");
        }
        Binding::After {
            count,
            short,
            log,
            stat,
        } => {
            let n = usize::try_from(*count).unwrap_or(usize::MAX);
            out.extend_from_slice(
                format!(
                    ": {count} commit{} after the review at {short}, unreviewed:",
                    plural(n)
                )
                .as_bytes(),
            );
            for line in log {
                out.extend_from_slice(b"\n    ");
                out.extend_from_slice(line);
            }
            for line in stat {
                out.extend_from_slice(b"\n   ");
                out.extend_from_slice(line);
            }
        }
    }
    Some(out)
}

/// The ADR files whose text a commit's patch changes, as the bash's awk reads it: the last field of
/// each `diff --git` line, its `b/` dropped, once each in the order they come, where a line it
/// adds or removes is no Status, Date, or Deciders line.
fn adr_texts(patch: &[u8]) -> Vec<Vec<u8>> {
    let flip = regex!(r"(?-u)^[-+]- [*][*](Status|Date|Deciders):[*][*]");
    let mut file: &[u8] = b"";
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for line in bash::awk_lines(patch) {
        if line.starts_with(b"diff --git ") {
            let last = bash::awk_fields(line).last().copied().unwrap_or_default();
            file = last.strip_prefix(b"b/").unwrap_or(last);
            continue;
        }
        if line.starts_with(b"+++ ") || line.starts_with(b"--- ") {
            continue;
        }
        let changed = line.first().is_some_and(|&b| b == b'-' || b == b'+');
        if changed && !flip.is_match(line) && !seen.iter().any(|known| known == file) {
            seen.push(file.to_vec());
        }
    }
    seen
}

/// The entry of a commit that changes the text of the ADRs together with the paths outside the
/// record: its `%h %s`, the ADRs, and the first three paths, with a count of the rest.
fn mixed_entry(subject: &[u8], texts: &[Vec<u8>], others: &[Vec<u8>]) -> Vec<u8> {
    let mut out = subject.to_vec();
    out.extend_from_slice(b": changes the text of ");
    out.extend_from_slice(&texts.join(&b' '));
    out.extend_from_slice(b" together with ");
    out.extend_from_slice(&others[..others.len().min(3)].join(&b' '));
    if others.len() > 3 {
        out.extend_from_slice(format!(" and {} more", others.len() - 3).as_bytes());
    }
    out
}

/// The list of the budget, whose lines a correction of the template's ADRs may change.
const BUDGET: &str = "scripts/budget.txt";

/// Whether the commit is the template repository's correction of the ADRs `texts`, as
/// `is_correction` of the bash decides it from [`CORRECTION`] on: its tree holds
/// `TEMPLATE-SETUP.md`, each ADR is a `NUC-` ADR accepted before the commit and after it, and the
/// lines of the budget it changes are theirs.
fn is_correction(repo: &mut dyn Repo, commit: &str, texts: &[Vec<u8>]) -> Result<bool, Refusal> {
    if !repo.exists(&format!("{commit}:TEMPLATE-SETUP.md"))? {
        return Ok(false);
    }
    let mut theirs: Vec<&[u8]> = Vec::new();
    for path in texts {
        let Some(name) = std::str::from_utf8(path)
            .ok()
            .filter(|path| is_plain_nuc_adr(path))
        else {
            return Ok(false);
        };
        for rev in [format!("{commit}~1"), commit.to_owned()] {
            let text = repo.file(&rev, name)?.unwrap_or_default();
            let status = bash::sed_lines(&text)
                .into_iter()
                .find(|line| line.starts_with(b"- **Status:**"));
            if !status.is_some_and(|line| bash::contains(line, "🟢".as_bytes())) {
                return Ok(false);
            }
        }
        theirs.push(path);
    }
    let patch = repo.patch(commit, &[BUDGET])?;
    let mut hunk = false;
    for line in bash::awk_lines(&patch) {
        if line.starts_with(b"@@ ") {
            hunk = true;
        } else if hunk && !budget_line(line).is_some_and(|path| theirs.contains(&path)) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether the path is a `NUC-` ADR whose name holds letters, digits, `_`, and `-` alone, as every
/// valid identifier does. The bash puts the name into a pattern, which a byte such as `+` keeps
/// from matching itself; a name with another byte, such as `.`, is listed here though the bash
/// passes it.
fn is_plain_nuc_adr(path: &str) -> bool {
    path.strip_prefix("docs/adr/NUC-")
        .and_then(|rest| rest.strip_suffix(".md"))
        .is_some_and(|slug| {
            slug.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        })
}

/// The path a line of the budget's patch names, `^[-+][0-9]+ <path>$`.
fn budget_line(line: &[u8]) -> Option<&[u8]> {
    let rest = line
        .strip_prefix(b"-")
        .or_else(|| line.strip_prefix(b"+"))?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    (digits > 0)
        .then(|| rest[digits..].strip_prefix(b" "))
        .flatten()
}

/// The commits between the base and the head, merges left out, that change the text of an ADR
/// together with a path outside the record, each as its entry; from [`CORRECTION`] on, a correction
/// of the template's own ADRs left out.
fn mixed(repo: &mut dyn Repo, release: Version, range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
    let mut entries = Vec::new();
    let pathspecs = adr_pathspecs();
    let pathspecs: Vec<&str> = pathspecs.iter().map(String::as_str).collect();
    for commit in repo.rev_list(&["--no-merges", "--reverse"], range)? {
        let commit = String::from_utf8_lossy(&commit).into_owned();
        let texts = adr_texts(&repo.patch(&commit, &pathspecs)?);
        if texts.is_empty() {
            continue;
        }
        let others = repo.outside_record(&commit)?;
        if others.is_empty() {
            continue;
        }
        if release >= CORRECTION
            && others == [BUDGET.as_bytes()]
            && is_correction(repo, &commit, &texts)?
        {
            continue;
        }
        entries.push(mixed_entry(&repo.subject(&commit)?, &texts, &others));
    }
    Ok(entries)
}

/// The commits that mix ADR text with other paths, under their headline; nothing where there are
/// none.
fn report_mixed(out: &mut Vec<u8>, mixed: &[Vec<u8>]) {
    if mixed.is_empty() {
        return;
    }
    out.extend_from_slice(
        format!(
            "{LABEL}: {} commit{} mixing ADR text with other paths, which \
             NUC-decisions-are-proposed-then-accepted §4 keeps in commits apart:\n",
            mixed.len(),
            plural(mixed.len())
        )
        .as_bytes(),
    );
    list(out, mixed);
}

/// Each entry as an item under a headline.
fn list(out: &mut Vec<u8>, entries: &[Vec<u8>]) {
    for entry in entries {
        out.extend_from_slice(b"  - ");
        out.extend_from_slice(entry);
        out.push(b'\n');
    }
}

/// What a headline says of the findings listed under it, the mixed commits counted as one; nothing
/// where there are none.
fn below(findings: usize, mixed: &[Vec<u8>]) -> String {
    let k = findings + usize::from(!mixed.is_empty());
    if k == 0 {
        return String::new();
    }
    format!("; {k} finding{} below", plural(k))
}

/// The finding that lists the merges between the base and the head by their `%h %s`; none where
/// there are none.
fn merge_finding(repo: &mut dyn Repo, merges: &[Vec<u8>]) -> Result<Option<Vec<u8>>, Refusal> {
    if merges.is_empty() {
        return Ok(None);
    }
    let one = merges.len() == 1;
    let mut entry = format!(
        "{} merge{} between the base and the head; a feat/ branch carries none \
         (NUC-main-only-via-pr §5), and no review is read from {} message{}:",
        merges.len(),
        plural(merges.len()),
        if one { "its" } else { "their" },
        plural(merges.len())
    )
    .into_bytes();
    for merge in merges {
        entry.extend_from_slice(b"\n    ");
        entry.extend_from_slice(&repo.subject(&String::from_utf8_lossy(merge))?);
    }
    Ok(Some(entry))
}

/// What the headline of the report says of the range, as the bash words it.
struct Range<'a> {
    base: &'a str,
    head: &'a str,
    /// `<n> commit` or `<n> commits`.
    commits: &'a str,
    /// The short hash of the base.
    since: &'a str,
}

/// The headline of the report from [`HAND_OFF_COMMIT`] on, where the range holds a commit, as the
/// bash words it once it has found the hand-off commit, the findings of the binding added to
/// `findings`: the hand-off commit `change::find_handoff` finds, held to the head, or the one it
/// passed over, or that only a hand-off commit binds the commits.
fn by_commit(
    repo: &mut dyn Repo,
    range: &Range,
    findings: &mut Vec<Vec<u8>>,
    mixed: &[Vec<u8>],
) -> Result<String, Refusal> {
    let Range {
        base,
        head,
        commits,
        since,
    } = *range;
    // The bash asks `git merge-base` once for itself and once in `find_handoff`, alike.
    let (merge, found) = change::handoff(repo, base, head)?;
    let Some(hand_off) = found.commit else {
        let Some(other) = found.passed_over else {
            return Ok(format!(
                "{LABEL}: {commits} since {since}, bound only by a hand-off commit with the \
                 trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5){}.\n",
                below(findings.len(), mixed)
            ));
        };
        let short = repo.short(&other)?;
        let at = change::first_value(&repo.log(&other, &change::trailer_format("Reviewed-base"))?);
        let at = String::from_utf8_lossy(&at[..at.len().min(7)]).into_owned();
        // Where the head and the base have no merge base, the bash's `git rev-parse --short ""`
        // fails and writes nothing on the standard output.
        let stands = if merge.is_empty() {
            String::new()
        } else {
            repo.short(&merge)?
        };
        findings.push(
            format!(
                "the hand-off commit {short}: the review saw the base {at}, but the head stands on \
                 {stands} — a rebase since the review, or a ticket's hand-off on a feat/ branch; \
                 only a review of the whole branch binds"
            )
            .into_bytes(),
        );
        return Ok(format!(
            "{LABEL}: {commits} since {since}, with no hand-off commit of their own{}.\n",
            below(findings.len(), mixed)
        ));
    };
    let binds = git_bind(repo, &hand_off, base, head, findings)?;
    let short = repo.short(&hand_off)?;
    Ok(if binds {
        format!(
            "{LABEL}: the hand-off commit {short} binds the review at the head, {}, which covers \
             the {commits} since {since}{}.\n",
            repo.short(head)?,
            below(findings.len(), mixed)
        )
    } else {
        format!(
            "{LABEL}: {commits} since {since}, bound only by the hand-off commit {short}{}.\n",
            below(findings.len(), mixed)
        )
    })
}

/// Whether the trailers of the hand-off commit bind the review at the head, as `git_bind` of the
/// bash holds them: the head keeps the reviewed tree. Where they bind nothing, or commits change
/// the tree after the newest one with the reviewed tree, the finding that says so is added.
fn git_bind(
    repo: &mut dyn Repo,
    hand_off: &str,
    base: &str,
    head: &str,
    findings: &mut Vec<Vec<u8>>,
) -> Result<bool, Refusal> {
    let short = repo.short(hand_off)?;
    let tree = change::first_value(&repo.log(hand_off, &change::trailer_format("Reviewed-tree"))?);
    let at = change::first_value(&repo.log(hand_off, &change::trailer_format("Reviewed-base"))?);
    for (key, value) in [("Reviewed-tree", &tree), ("Reviewed-base", &at)] {
        if as_hash(value).is_none() {
            findings.push(
                format!(
                    "the hand-off commit {short}: its '{key}:' trailer names no hash — the review \
                     is bound to nothing"
                )
                .into_bytes(),
            );
            return Ok(false);
        }
    }
    let tree = String::from_utf8(tree.to_ascii_lowercase()).expect("hex digits are ASCII");
    let own = repo.full(&format!("{hand_off}^{{tree}}"))?;
    if repo.object(&format!("{hand_off}~1^{{tree}}"))?.as_deref() != Some(own.as_str()) {
        findings.push(
            format!(
                "the hand-off commit {short} changes files; a hand-off commit has an empty diff — \
                 the review is bound to nothing"
            )
            .into_bytes(),
        );
        return Ok(false);
    }
    if repo.full(&format!("{head}^{{tree}}"))?.starts_with(&tree) {
        return Ok(true);
    }
    // The newest commit with the reviewed tree; what changed the tree after it is unreviewed.
    let mut seen = None;
    for commit in repo.rev_list(&[], &format!("{base}..{head}"))? {
        let commit = String::from_utf8_lossy(&commit).into_owned();
        if repo.full(&format!("{commit}^{{tree}}"))?.starts_with(&tree) {
            seen = Some(commit);
            break;
        }
    }
    let Some(seen) = seen else {
        findings.push(
            format!(
                "the hand-off commit {short}: no commit since the base has the reviewed tree {} — \
                 only a review of the whole branch binds",
                seven(&tree)
            )
            .into_bytes(),
        );
        return Ok(false);
    };
    let mut finding = format!(
        "the hand-off commit {short}: the review saw {}; these commits change the tree after it, \
         unreviewed:",
        repo.short(&seen)?
    )
    .into_bytes();
    for commit in repo.rev_list(&["--reverse", "--no-merges"], &format!("{seen}..{head}"))? {
        let commit = String::from_utf8_lossy(&commit).into_owned();
        let own = repo.full(&format!("{commit}^{{tree}}"))?;
        if repo.object(&format!("{commit}~1^{{tree}}"))?.as_deref() == Some(own.as_str()) {
            continue;
        }
        finding.extend_from_slice(b"\n    ");
        finding.extend_from_slice(&repo.subject(&commit)?);
    }
    for line in repo.stat(&seen, head)? {
        finding.extend_from_slice(b"\n   ");
        finding.extend_from_slice(&line);
    }
    findings.push(finding);
    Ok(false)
}

/// The report on the change from `base` to `head`, the hand-off given or not, as the bash of the
/// release writes it: the merges between the base and the head listed, and the commits bound by
/// the hand-off of the branch alone. From [`FOLD`] on, a hand-off given is read, and what it lacks
/// listed, before the commits are counted, and a fold that keeps the reviewed tree and base keeps
/// the review. From [`HAND_OFF_COMMIT`] on, the hand-off commit binds them, and no hand-off is
/// given, since the shell refuses `--hand-off` there.
pub fn report(
    repo: &mut dyn Repo,
    release: Version,
    base: &str,
    head: &str,
    hand_off: bool,
) -> Result<Vec<u8>, Refusal> {
    let range = format!("{base}..{head}");
    let mixed = mixed(repo, release, &range)?;
    let merges = repo.rev_list(&["--merges", "--reverse"], &range)?;
    let n = repo.count(&["--no-merges"], &range)?;
    let commits = format!(
        "{n} commit{}",
        plural(usize::try_from(n).unwrap_or(usize::MAX))
    );
    let since = repo.short(base)?;
    let mut findings = Vec::new();
    findings.extend(merge_finding(repo, &merges)?);
    let lines = if hand_off && release >= FOLD {
        let (lines, lacks) = read_hand_off(repo)?;
        findings.extend(lacks);
        Some(lines)
    } else {
        None
    };
    let mut out = Vec::new();
    if n == 0 && merges.is_empty() {
        // Before FOLD no finding stands here, so the headline names none. From HAND_OFF_COMMIT on,
        // the bash's `find_handoff` finds nothing in the empty range, and nuc does not ask.
        out.extend_from_slice(
            format!(
                "{LABEL}: no commit since {since} — nothing to read{}.\n",
                below(findings.len(), &mixed)
            )
            .as_bytes(),
        );
    } else if release >= HAND_OFF_COMMIT {
        let range = Range {
            base,
            head,
            commits: &commits,
            since: &since,
        };
        out.extend_from_slice(by_commit(repo, &range, &mut findings, &mixed)?.as_bytes());
    } else if hand_off {
        let word = match &lines {
            Some(lines) => reviewed_field(lines),
            // Before FOLD, the bash reads the hand-off as `$(cat …)` gives it, its NUL bytes
            // dropped.
            None => reviewed(
                &repo
                    .hand_off()?
                    .into_iter()
                    .filter(|&b| b != 0)
                    .collect::<Vec<_>>(),
            ),
        };
        let binding = bind(repo, word, head, base)?;
        let fold = match (&binding, &lines) {
            (Binding::AtTip, Some(lines)) => fold(repo, lines, head, base)?,
            _ => Fold::Absent,
        };
        let headline = match (&binding, fold) {
            (Binding::AtTip, Fold::Kept(folded)) => format!(
                "{LABEL}: the hand-off was reviewed at {folded} and binds at the head, {}, by a \
                 fold of the same tree on the same base, which covers the {commits} since \
                 {since}{}.\n",
                repo.short(head)?,
                below(findings.len(), &mixed)
            ),
            (Binding::AtTip, Fold::Absent) => format!(
                "{LABEL}: the hand-off was reviewed at the head, {}, which covers the {commits} \
                 since {since}{}.\n",
                repo.short(head)?,
                below(findings.len(), &mixed)
            ),
            (_, held) => {
                findings.extend(finding(&binding));
                if let Fold::Broken(why) = held {
                    findings.push(why);
                }
                format!(
                    "{LABEL}: {commits} since {since}, bound only by the hand-off{}.\n",
                    below(findings.len(), &mixed)
                )
            }
        };
        out.extend_from_slice(headline.as_bytes());
    } else {
        out.extend_from_slice(
            format!(
                "{LABEL}: {commits} since {since}, bound only by a hand-off: name the pull \
                 request's description with --hand-off <file>{}.\n",
                below(findings.len(), &mixed)
            )
            .as_bytes(),
        );
    }
    list(&mut out, &findings);
    report_mixed(&mut out, &mixed);
    Ok(out)
}

#[cfg(test)]
mod tests;
