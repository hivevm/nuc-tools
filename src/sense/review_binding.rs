//! `nuc sense review-binding`: the commits of a change and the review that binds them, as the
//! template's `scripts/sensor-review-binding.sh` reports them. The hand-off is a commit, which
//! [`change::find_handoff`] finds by its trailers `Reviewed-tree:` and `Reviewed-base:`: the review
//! binds while the head keeps the reviewed tree, and the commits that change the tree after the
//! newest one with it are listed. The merges between the base and the head are listed, as the
//! branch integrates linearly, and so is every commit that changes the text of an ADR together
//! with another path, a correction of the template's own ADRs and a take-up aside. The sensor asks
//! the repository through [`Repo`], which the shell answers with git, in the order the bash asks;
//! it reads the answers as the bash's grep, sed, awk, and `[[ ]]` do, under `LC_ALL=C`.

use regex::bytes::Regex;

use super::change::{self, Merges};
use super::{Refusal, Sensor};
use crate::adr;
use crate::bash;

/// The expression, compiled once a run at the site that names it, as `src/adr.rs` keeps its own.
macro_rules! regex {
    ($pattern:literal) => {{
        static COMPILED: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        COMPILED.get_or_init(|| Regex::new($pattern).expect("a valid pattern"))
    }};
}

/// The sensor.
pub const SENSOR: Sensor = Sensor {
    name: "review-binding",
    explain: "It reads the commits of a change and its hand-off commit, found by its trailers \
                  `Reviewed-tree:` and `Reviewed-base:`. It reports whether the review still binds \
                  the head, the commits that change the tree after the reviewed one, the merges \
                  between the base and the head, and each commit that changes the text of an ADR \
                  together with another path. The template's correction of its own accepted `NUC-` \
                  ADRs with their lines of the budget list is not listed, the removal of such an \
                  ADR with its line among them. Nor is a take-up: a commit whose message holds a \
                  line `ADR map:` alone, or one of a tree without `TEMPLATE-SETUP.md` that \
                  changes no ADR text but the base's `NUC-` ADRs. With `--require`, which stands \
                  before the base and the head, it exits 1 where the range holds a commit and no \
                  hand-off commit binds the review at the head: none, one whose trailer names no \
                  hash or that changes files, or one after whose reviewed tree a commit changes \
                  the tree. It exits 1 too where no base is given and no main is there to \
                  compare with. A merge or a mixed commit fails nothing by itself. The report is \
                  the same with `--require` or without it.",
    decides: &[
        "NUC-decisions-are-proposed-then-accepted §4",
        "OPS-template-corrects-in-place §1",
        "API-review-binding-passes-take-ups",
        "API-review-binding-fails-unbound",
        "NUC-main-only-via-pr §5",
        "NUC-main-only-via-pr §8",
    ],
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &[
        "ref",
        "git",
        "file",
        super::ENVIRONMENT,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// The label that opens each headline of the report.
pub const LABEL: &str = "Review binding sensor";

/// The arguments as the bash reads them, and `nuc`'s own `--require`.
#[derive(Debug, PartialEq, Eq)]
pub struct Args<'a> {
    pub require: bool,
    pub base: Option<&'a str>,
    pub head: Option<&'a str>,
}

/// The arguments as the bash reads them, the base and the head, after an optional `--require` of
/// `nuc`'s own, which stands first (API-review-binding-fails-unbound §1); none where `nuc sense`
/// refuses them: `--root` wherever it stands (API-sensors-revision-due-departs), and what
/// [`super::positional`] refuses, one rule for every sensor that takes a base and a head, among
/// them `--hand-off`, which the bash refuses as an argument it does not read, and `--require`
/// after the base.
pub fn parse<'a>(args: &[&'a str]) -> Option<Args<'a>> {
    if args.contains(&"--root") {
        return None;
    }
    let (require, rest) = match args {
        ["--require", rest @ ..] => (true, rest),
        rest => (false, rest),
    };
    let positional = super::positional(rest, 2)?;
    Some(Args {
        require,
        base: positional.first().copied(),
        head: positional.get(1).copied(),
    })
}

/// What the sensor asks the repository, each as the bash asks git; the shell answers. A revision is
/// passed as the bash passes it, such as `<merge>^2`. It extends [`change::Merges`], what the
/// finder of the hand-off commit asks.
pub trait Repo: Merges {
    /// The object `git rev-parse <rev>` names.
    fn full(&mut self, rev: &str) -> Result<String, Refusal>;
    /// The short hash `git rev-parse --short <rev>` gives.
    fn short(&mut self, rev: &str) -> Result<String, Refusal>;
    /// The lines of `git rev-list <options> <range>`.
    fn rev_list(&mut self, options: &[&str], range: &str) -> Result<Vec<Vec<u8>>, Refusal>;
    /// `git rev-list --count <options> <range>`.
    fn count(&mut self, options: &[&str], range: &str) -> Result<u64, Refusal>;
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

/// The commit as a hash, where it reads as one, `^[0-9a-fA-F]{7,40}$`: a name that is none, such
/// as a branch's or `HEAD~1`, resolves to wherever it points now, not to what the review saw.
fn as_hash(word: &[u8]) -> Option<&str> {
    let hash = (7..=40).contains(&word.len()) && word.iter().all(u8::is_ascii_hexdigit);
    hash.then(|| std::str::from_utf8(word).expect("hex digits are ASCII"))
}

/// The first seven bytes of a hash, as `${x:0:7}` gives them.
fn seven(hash: &str) -> &str {
    &hash[..hash.len().min(7)]
}

/// `s` where the count is not one, as the bash's `$( ((n == 1)) || echo s)`.
fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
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

/// The list of the budget, whose lines a correction of the template's ADRs may change: in a commit
/// of a release before v0.15.0, or one with the runner, `scripts/budget.txt`; from v0.15.0 on, in a
/// commit without the runner, the moved list (API-check-lists-hold-all-gates). A commit of the
/// history may carry any release, whatever the tree the floor kept.
const BUDGET: &str = "scripts/budget.txt";
const MOVED_BUDGET: &str = crate::budget::LIST;

/// The list of the budget the commit changes alone beside the record: `scripts/budget.txt`, or
/// `docs/budget.txt` where the commit's tree is held to a list `nuc` carries, as its README and
/// its `scripts/check-all.sh` place it; none otherwise.
fn budget_of(
    repo: &mut dyn Repo,
    commit: &str,
    others: &[Vec<u8>],
) -> Result<Option<&'static str>, Refusal> {
    Ok(match others {
        [one] if one == BUDGET.as_bytes() => Some(BUDGET),
        [one] if one == MOVED_BUDGET.as_bytes() && held(repo, commit)? => Some(MOVED_BUDGET),
        _ => None,
    })
}

/// Whether the tree of the commit is held to a list `nuc` carries, read as the rules read a tree:
/// by the release line of its README and whether it has `scripts/check-all.sh`.
fn held(repo: &mut dyn Repo, commit: &str) -> Result<bool, Refusal> {
    let readme = repo.file(commit, "README.md")?;
    let placed = match readme.as_deref().map(std::str::from_utf8) {
        None => crate::placement::of(None),
        Some(Ok(text)) => crate::placement::of(Some(text)),
        Some(Err(_)) => crate::placement::Placed::Unreadable,
    };
    let runner = repo.exists(&format!("{commit}:{}", crate::check_lists::CHECK_ALL))?;
    Ok(!runner && crate::gate::lists::held_to(&placed).is_some())
}

/// Whether the commit is the template repository's correction of the ADRs `texts`, as
/// `is_correction` of the bash decides it: its tree holds
/// `TEMPLATE-SETUP.md`, each ADR is a `NUC-` ADR accepted before the commit and after it, and the
/// lines of the budget it changes are theirs. An ADR the commit removes, its path no entry of the
/// commit's tree, counts as corrected where it was accepted before the commit and the budget's
/// patch deletes a line of its path and adds none (API-review-binding-passes-take-ups).
fn is_correction(
    repo: &mut dyn Repo,
    commit: &str,
    texts: &[Vec<u8>],
    budget: &str,
) -> Result<bool, Refusal> {
    if !repo.exists(&format!("{commit}:{}", crate::setup::SETUP_FILE))? {
        return Ok(false);
    }
    let mut theirs: Vec<&[u8]> = Vec::new();
    let mut removed: Vec<&[u8]> = Vec::new();
    for path in texts {
        let Some(name) = std::str::from_utf8(path)
            .ok()
            .filter(|path| is_plain_nuc_adr(path))
        else {
            return Ok(false);
        };
        if !accepted(repo.file(&format!("{commit}~1"), name)?.as_deref()) {
            return Ok(false);
        }
        match repo.file(commit, name)? {
            Some(text) if accepted(Some(&text)) => {}
            Some(_) => return Ok(false),
            // A path the commit keeps as another kind of entry counts as kept, without a Status.
            None if repo.exists(&format!("{commit}:{name}"))? => return Ok(false),
            None => removed.push(path),
        }
        theirs.push(path);
    }
    let patch = repo.patch(commit, &[budget])?;
    let mut hunk = false;
    let mut deleted: Vec<&[u8]> = Vec::new();
    for line in bash::awk_lines(&patch) {
        if line.starts_with(b"@@ ") {
            hunk = true;
        } else if hunk {
            let Some(path) = budget_line(line).filter(|path| theirs.contains(path)) else {
                return Ok(false);
            };
            if removed.contains(&path) {
                if line.starts_with(b"+") {
                    return Ok(false);
                }
                deleted.push(path);
            }
        }
    }
    Ok(removed.iter().all(|path| deleted.contains(path)))
}

/// Whether the text holds a Status line, as the bash's sed reads the first, that holds 🟢.
fn accepted(text: Option<&[u8]>) -> bool {
    bash::sed_lines(text.unwrap_or_default())
        .into_iter()
        .find(|line| line.starts_with(b"- **Status:**"))
        .is_some_and(|line| bash::contains(line, "🟢".as_bytes()))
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
/// together with a path outside the record, each as its entry, a correction of the template's own
/// ADRs and a take-up left out.
fn mixed(repo: &mut dyn Repo, range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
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
        if let Some(budget) = budget_of(repo, &commit, &others)?
            && is_correction(repo, &commit, &texts, budget)?
        {
            continue;
        }
        if is_take_up(repo, &commit, &texts)? {
            continue;
        }
        entries.push(mixed_entry(&repo.subject(&commit)?, &texts, &others));
    }
    Ok(entries)
}

/// Whether a commit that would be listed as mixed is a take-up (API-review-binding-passes-take-ups
/// §6): its tree holds no `TEMPLATE-SETUP.md` and each ADR `texts` names is a file of the base, or
/// its message holds a line `ADR map:` alone. The message is asked for only where the base does not
/// pass the commit.
fn is_take_up(repo: &mut dyn Repo, commit: &str, texts: &[Vec<u8>]) -> Result<bool, Refusal> {
    let base = texts
        .iter()
        .all(|path| std::str::from_utf8(path).is_ok_and(is_plain_nuc_adr));
    if base && !repo.exists(&format!("{commit}:{}", crate::setup::SETUP_FILE))? {
        return Ok(true);
    }
    let message = repo.log(commit, "%B")?;
    Ok(message
        .split(|&b| b == b'\n')
        .any(|line| line == b"ADR map:"))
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

/// The headline of the report where the range holds a commit, as the
/// bash words it once it has found the hand-off commit, the findings of the binding added to
/// `findings`: the hand-off commit `change::find_handoff` finds, held to the head, or the one it
/// passed over, or that only a hand-off commit binds the commits; and whether that hand-off commit
/// binds the review at the head.
fn by_commit(
    repo: &mut dyn Repo,
    range: &Range,
    findings: &mut Vec<Vec<u8>>,
    mixed: &[Vec<u8>],
) -> Result<(String, bool), Refusal> {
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
            return Ok((
                format!(
                    "{LABEL}: {commits} since {since}, bound only by a hand-off commit with the \
                     trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5){}.\n",
                    below(findings.len(), mixed)
                ),
                false,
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
        return Ok((
            format!(
                "{LABEL}: {commits} since {since}, with no hand-off commit of their own{}.\n",
                below(findings.len(), mixed)
            ),
            false,
        ));
    };
    let binds = git_bind(repo, &hand_off, base, head, findings)?;
    let short = repo.short(&hand_off)?;
    let headline = if binds {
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
    };
    Ok((headline, binds))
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

/// What the sensor reported: its report, and whether the review does not bind the head of a range
/// that holds a commit, what `--require` fails on (API-review-binding-fails-unbound §2).
#[derive(Debug)]
pub struct Outcome {
    pub report: Vec<u8>,
    pub unbound: bool,
}

/// The report on the change from `base` to `head`, as the bash writes it: the merges between the
/// base and the head listed, and the commits bound by the hand-off commit of the branch alone.
pub fn report(repo: &mut dyn Repo, base: &str, head: &str) -> Result<Outcome, Refusal> {
    let range = format!("{base}..{head}");
    let mixed = mixed(repo, &range)?;
    let merges = repo.rev_list(&["--merges", "--reverse"], &range)?;
    let n = repo.count(&["--no-merges"], &range)?;
    let commits = format!(
        "{n} commit{}",
        plural(usize::try_from(n).unwrap_or(usize::MAX))
    );
    let since = repo.short(base)?;
    let mut findings = Vec::new();
    findings.extend(merge_finding(repo, &merges)?);
    let mut out = Vec::new();
    // `--require` fails where the range holds a commit and the review does not bind its head.
    let mut unbound = false;
    if n == 0 && merges.is_empty() {
        // The bash's `find_handoff` finds nothing in the empty range, and nuc does not ask.
        out.extend_from_slice(
            format!(
                "{LABEL}: no commit since {since} — nothing to read{}.\n",
                below(findings.len(), &mixed)
            )
            .as_bytes(),
        );
    } else {
        let range = Range {
            base,
            head,
            commits: &commits,
            since: &since,
        };
        let (headline, binds) = by_commit(repo, &range, &mut findings, &mixed)?;
        unbound = !binds;
        out.extend_from_slice(headline.as_bytes());
    }
    list(&mut out, &findings);
    report_mixed(&mut out, &mixed);
    Ok(Outcome {
        report: out,
        unbound,
    })
}

#[cfg(test)]
mod tests;
