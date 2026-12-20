use std::collections::{BTreeMap, BTreeSet};

use super::*;

const HEAD: &str = "cccccccccccccccccccccccccccccccccccccccc";
const MID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// A repository that answers what a test gives it, and fails the test on any other question: a
/// hand-off it was not given is not read.
#[derive(Default)]
struct Fake {
    commits: BTreeMap<String, String>,
    refs: BTreeMap<String, String>,
    ancestors: BTreeSet<(String, String)>,
    lists: BTreeMap<String, Vec<String>>,
    counts: BTreeMap<String, u64>,
    subjects: BTreeMap<String, String>,
    patches: BTreeMap<String, String>,
    outside: BTreeMap<String, Vec<String>>,
    hand_off: Option<String>,
    template: Option<String>,
    trees: BTreeMap<String, String>,
    merge_bases: BTreeMap<(String, String), String>,
    objects: BTreeSet<String>,
    named: BTreeMap<String, String>,
    files: BTreeMap<(String, String), String>,
    logs: BTreeMap<(String, String), String>,
    asked: Vec<String>,
}

fn lines(items: &[String]) -> Vec<Vec<u8>> {
    items.iter().map(|s| s.as_bytes().to_vec()).collect()
}

impl Repo for Fake {
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        self.asked.push(format!("commit {rev}"));
        let rev = rev
            .strip_suffix("^{commit}")
            .unwrap_or(rev)
            .to_ascii_lowercase();
        if let Some(sha) = self.refs.get(&rev) {
            return Ok(Some(sha.clone()));
        }
        Ok(self
            .commits
            .values()
            .find(|sha| sha.starts_with(&rev))
            .cloned())
    }
    fn full(&mut self, rev: &str) -> Result<String, Refusal> {
        if let Some(tree) = self.trees.get(rev) {
            self.asked.push(format!("full {rev}"));
            return Ok(tree.clone());
        }
        Ok(if rev == "HEAD" { HEAD } else { rev }.to_owned())
    }
    fn short(&mut self, rev: &str) -> Result<String, Refusal> {
        let full = self.full(rev)?;
        Ok(full[..7].to_owned())
    }
    fn is_ancestor(&mut self, ancestor: &str, rev: &str) -> Result<bool, Refusal> {
        Ok(self
            .ancestors
            .contains(&(ancestor.to_owned(), rev.to_owned())))
    }
    fn rev_list(&mut self, options: &[&str], range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        let key = format!("{} {range}", options.join(" "));
        self.asked.push(format!("rev-list {key}"));
        Ok(lines(self.lists.get(&key).map_or(&[][..], Vec::as_slice)))
    }
    fn count(&mut self, options: &[&str], range: &str) -> Result<u64, Refusal> {
        let key = format!("{} {range}", options.join(" "));
        self.asked.push(format!("count {key}"));
        Ok(*self
            .counts
            .get(&key)
            .unwrap_or_else(|| panic!("count {key}")))
    }
    fn subjects(&mut self, range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        Ok(vec![format!("log {range}").into_bytes()])
    }
    fn subject(&mut self, commit: &str) -> Result<Vec<u8>, Refusal> {
        let subject = self.subjects.get(commit).cloned();
        Ok(subject
            .unwrap_or_else(|| format!("{} {commit}", &commit[..7.min(commit.len())]))
            .into_bytes())
    }
    fn stat(&mut self, from: &str, to: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        Ok(vec![
            format!(" stat {} {to} | 1 +", &from[..7]).into_bytes(),
            b" 1 file changed, 1 insertion(+)".to_vec(),
        ])
    }
    fn patch(&mut self, commit: &str, pathspecs: &[&str]) -> Result<Vec<u8>, Refusal> {
        assert!(!pathspecs.is_empty());
        let key = match pathspecs {
            [BUDGET] => format!("{commit} {BUDGET}"),
            _ => commit.to_owned(),
        };
        Ok(self
            .patches
            .get(&key)
            .cloned()
            .unwrap_or_default()
            .into_bytes())
    }
    fn outside_record(&mut self, commit: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        Ok(lines(
            self.outside.get(commit).map_or(&[][..], Vec::as_slice),
        ))
    }
    fn file(&mut self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, Refusal> {
        let file = self.files.get(&(rev.to_owned(), path.to_owned()));
        Ok(file.map(|text| text.clone().into_bytes()))
    }
    fn hand_off(&mut self) -> Result<Vec<u8>, Refusal> {
        self.asked.push("hand-off".to_owned());
        Ok(self
            .hand_off
            .clone()
            .expect("the hand-off is read only where the bash reads it")
            .into_bytes())
    }
    fn template(&mut self) -> Result<Option<Vec<u8>>, Refusal> {
        self.asked.push("template".to_owned());
        Ok(self.template.clone().map(String::into_bytes))
    }
    fn exists(&mut self, object: &str) -> Result<bool, Refusal> {
        self.asked.push(format!("exists {object}"));
        Ok(self.objects.contains(object))
    }
    fn object(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        self.asked.push(format!("object {rev}"));
        Ok(self.named.get(rev).cloned())
    }
}

impl change::Merges for Fake {
    fn merge_base(&mut self, one: &str, other: &str) -> Result<Option<String>, Refusal> {
        self.asked.push(format!("merge-base {one} {other}"));
        Ok(self
            .merge_bases
            .get(&(one.to_owned(), other.to_owned()))
            .cloned())
    }
    fn no_merges(&mut self, range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        self.rev_list(&["--no-merges"], range)
    }
}

impl change::Log for Fake {
    fn log(&mut self, commit: &str, format: &str) -> Result<Vec<u8>, Refusal> {
        self.asked.push(format!("log {commit} {format}"));
        let key = (commit.to_owned(), format.to_owned());
        Ok(self
            .logs
            .get(&key)
            .cloned()
            .unwrap_or_default()
            .into_bytes())
    }
}

/// The release before the fold, whose readings the tests above `FOLD`'s own hold.
const BEFORE: Version = Version(0, 12, 3);

/// A branch of two commits on a base, MID and HEAD, the hand-off as given.
fn branch(hand_off: Option<&str>) -> Fake {
    let mut fake = Fake {
        hand_off: hand_off.map(str::to_owned),
        ..Fake::default()
    };
    let range = format!("{BASE}..HEAD");
    fake.lists.insert(
        format!("--no-merges --reverse {range}"),
        vec![MID.to_owned(), HEAD.to_owned()],
    );
    fake.counts.insert(format!("--no-merges {range}"), 2);
    fake.counts.insert(format!(" {MID}..HEAD"), 1);
    for sha in [MID, HEAD] {
        fake.commits.insert(sha[..7].to_owned(), sha.to_owned());
        fake.commits.insert(sha.to_owned(), sha.to_owned());
        fake.ancestors.insert((sha.to_owned(), "HEAD".to_owned()));
    }
    fake.commits.insert(BASE[..9].to_owned(), BASE.to_owned());
    fake.ancestors.insert((BASE.to_owned(), "HEAD".to_owned()));
    fake.ancestors.insert((BASE.to_owned(), BASE.to_owned()));
    fake
}

fn run(fake: &mut Fake, hand_off: bool) -> String {
    run_at(fake, BEFORE, hand_off)
}

fn run_at(fake: &mut Fake, release: Version, hand_off: bool) -> String {
    let report = report(fake, release, BASE, "HEAD", hand_off).expect("a report");
    String::from_utf8(report).expect("UTF-8")
}

#[test]
fn the_arguments_read_as_the_bash_reads_them() {
    let args = |hand_off, base, head| {
        Some(Args {
            hand_off,
            base,
            head,
        })
    };
    assert_eq!(parse(&[]), args(None, None, None));
    assert_eq!(
        parse(&["--hand-off", "h.md", "main", "work"]),
        args(Some("h.md"), Some("main"), Some("work"))
    );
    // `--hand-off` without a value names no file, which the shell refuses as the bash does.
    assert_eq!(parse(&["--hand-off"]), args(Some(""), None, None));
    // A value that reads as an option is a path from where the sensor runs.
    assert_eq!(parse(&["--hand-off", "-h"]), args(Some("-h"), None, None));
    // `--hand-off` only before the base and the head.
    assert_eq!(parse(&["main", "--hand-off", "h.md"]), None);
    assert_eq!(parse(&["--hand-off", "a", "--hand-off", "b"]), None);
    // `--root` anywhere, as API-sensors-ported-while-git-only refuses it.
    assert_eq!(parse(&["--hand-off", "--root"]), None);
    assert_eq!(parse(&["main", "work", "--root"]), None);
    // A third positional argument is refused.
    assert_eq!(parse(&["main", "work", "x"]), None);
    // An argument that reads as an option is refused, wherever it stands.
    assert_eq!(parse(&["main", "work", "--x"]), None);
    assert_eq!(parse(&["--hand-off", "h.md", "-x"]), None);
}

#[test]
fn the_reviewed_commit_is_cut_from_the_first_line_that_names_one() {
    let word =
        |message: &str| reviewed(message.as_bytes()).map(|w| String::from_utf8(w).expect("UTF-8"));
    assert_eq!(word("Reviewed at: abc1234\n").as_deref(), Some("abc1234"));
    assert_eq!(
        word("x\n  * Reviewed at:\t`abc1234` (head)\r\n").as_deref(),
        Some("abc1234")
    );
    assert_eq!(
        word("- Reviewed at:   abc1234\r").as_deref(),
        Some("abc1234")
    );
    // A line without a word after the colon is passed over; the first with one is read.
    assert_eq!(
        word("Reviewed at:\nReviewed at: work\nReviewed at: abc1234").as_deref(),
        Some("work")
    );
    // A comma ends the word.
    assert_eq!(
        word("Reviewed at: abc1234, after fixes").as_deref(),
        Some("abc1234")
    );
    // Backticks alone are no word; a mark other than - or * is none the line allows.
    assert_eq!(word("Reviewed at: `` x"), None);
    assert_eq!(word("+ Reviewed at: abc1234"), None);
    assert_eq!(word("Reviewed at abc1234"), None);
    assert_eq!(as_hash(b"abc123"), None);
    assert_eq!(as_hash(b"ABC1234"), Some("ABC1234"));
    assert_eq!(as_hash(&[b'a'; 41]), None);
}

#[test]
fn the_text_of_an_adr_is_any_line_but_its_status_date_and_deciders() {
    let patch = "diff --git a/docs/adr/FIX-a.md b/docs/adr/FIX-a.md\n\
                 --- a/docs/adr/FIX-a.md\n+++ b/docs/adr/FIX-a.md\n\
                 @@ -3 +3 @@\n-- **Status:** 🟡 proposed\n+- **Status:** 🟢 accepted\n\
                 diff --git a/docs/adr/FIX-b c.md b/docs/adr/FIX-b c.md\n\
                 @@ -9 +9 @@\n-old\n+new\n\
                 diff --git \"a/docs/adr/FIX-\\303\\274.md\" \"b/docs/adr/FIX-\\303\\274.md\"\n\
                 @@ -1 +1 @@\n--- a removed line read as a header\n+++ and an added one\n+text\n+more";
    let texts: Vec<String> = adr_texts(patch.as_bytes())
        .into_iter()
        .map(|t| String::from_utf8(t).expect("UTF-8"))
        .collect();
    // The flip is no text; awk's last field of a name with a space is its last word, and a quoted
    // name keeps its quotes.
    assert_eq!(texts, ["c.md", "\"b/docs/adr/FIX-\\303\\274.md\""]);
}

#[test]
fn a_branch_without_a_hand_off_is_bound_only_by_one() {
    let mut fake = branch(None);
    assert_eq!(
        run(&mut fake, false),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by a hand-off: name the pull \
         request's description with --hand-off <file>.\n"
    );
}

#[test]
fn a_hand_off_reviewed_at_the_head_covers_the_branch() {
    for message in [
        "## Review\n\n- Reviewed at: `ccccccc`\n",
        "Reviewed at: CCCCCCCCCCCC\n",
    ] {
        let mut fake = branch(Some(message));
        let text = run(&mut fake, true);
        assert!(
            text.starts_with(
                "Review binding sensor: the hand-off was reviewed at the head, ccccccc"
            ),
            "{message}: {text}"
        );
    }
    let mut fake = branch(Some("Reviewed at: ccccccc\n"));
    assert_eq!(
        run(&mut fake, true),
        "Review binding sensor: the hand-off was reviewed at the head, ccccccc, which covers the 2 \
         commits since aaaaaaa.\n"
    );
}

#[test]
fn a_hand_off_reviewed_earlier_lists_what_came_after() {
    let mut fake = branch(Some("Reviewed at: bbbbbbb\n"));
    assert_eq!(
        run(&mut fake, true),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by the hand-off; 1 finding \
         below.\n  - the hand-off: 1 commit after the review at bbbbbbb, unreviewed:\n    \
         log bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb..HEAD\n    stat bbbbbbb HEAD | 1 +\n    \
         1 file changed, 1 insertion(+)\n"
    );
}

#[test]
fn a_hand_off_that_names_no_commit_of_the_branch_binds_nothing() {
    for (message, word) in [
        ("Reviewed at: work\n", "work"),
        ("Reviewed at: aaaaaaaaa\n", "aaaaaaaaa"),
        ("Reviewed at: deadbee\n", "deadbee"),
    ] {
        let mut fake = branch(Some(message));
        let text = run(&mut fake, true);
        assert!(
            text.ends_with(&format!(
                "  - the hand-off: reviewed at '{word}', which is no commit of the branch since the base\n"
            )),
            "{message}: {text}"
        );
    }
    let mut fake = branch(Some("No review.\n"));
    let text = run(&mut fake, true);
    assert!(text.ends_with("  - the hand-off: no 'Reviewed at:' commit in its message — the review is bound to nothing\n"), "{text}");
    // A name is never handed to git as a revision.
    let asked = branch(Some("Reviewed at: work\n")).asked_after(true);
    assert_eq!(asked.last().map(String::as_str), Some("hand-off"));
    assert!(!asked.iter().any(|q| q.starts_with("commit ")), "{asked:?}");
}

impl Fake {
    fn asked_after(mut self, hand_off: bool) -> Vec<String> {
        run(&mut self, hand_off);
        self.asked
    }
}

#[test]
fn nothing_to_read_reads_no_hand_off() {
    let mut fake = Fake {
        counts: BTreeMap::from([(format!("--no-merges {BASE}..HEAD"), 0)]),
        ..Fake::default()
    };
    assert_eq!(
        run(&mut fake, true),
        "Review binding sensor: no commit since aaaaaaa — nothing to read.\n"
    );
}

/// Each merge between the base and the head is listed, its message not read: the branch
/// integrates linearly, and its hand-off alone binds.
#[test]
fn each_merge_between_the_base_and_the_head_is_listed() {
    let merge = "dddddddddddddddddddddddddddddddddddddddd";
    let other = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
    let mut fake = Fake::default();
    let range = format!("{BASE}..HEAD");
    fake.lists.insert(
        format!("--merges --reverse {range}"),
        vec![merge.to_owned(), other.to_owned()],
    );
    fake.counts.insert(format!("--no-merges {range}"), 3);
    let text = run(&mut fake, false);
    assert_eq!(
        text,
        "Review binding sensor: 3 commits since aaaaaaa, bound only by a hand-off: name the pull \
         request's description with --hand-off <file>; 1 finding below.\n  - 2 merges between the \
         base and the head; a feat/ branch carries none (NUC-main-only-via-pr §5), and no review \
         is read from their messages:\n    ddddddd dddddddddddddddddddddddddddddddddddddddd\n    \
         eeeeeee eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\n"
    );
    // One merge, and no commit besides: the merge alone is something to read.
    fake.lists.insert(
        format!("--merges --reverse {range}"),
        vec![merge.to_owned()],
    );
    fake.counts.insert(format!("--no-merges {range}"), 0);
    let text = run(&mut fake, false);
    assert!(
        text.ends_with(
            "  - 1 merge between the base and the head; a feat/ branch carries none \
             (NUC-main-only-via-pr §5), and no review is read from its message:\n    \
             ddddddd dddddddddddddddddddddddddddddddddddddddd\n"
        ),
        "{text}"
    );
    assert!(
        text.starts_with("Review binding sensor: 0 commits since aaaaaaa,"),
        "{text}"
    );
}

#[test]
fn a_commit_mixing_adr_text_with_other_paths_is_listed_under_its_own_headline() {
    let mut fake = branch(None);
    fake.patches.insert(
        MID.to_owned(),
        "diff --git a/docs/adr/FIX-a.md b/docs/adr/FIX-a.md\n@@ -9 +9 @@\n-old\n+new\n".to_owned(),
    );
    fake.outside.insert(
        MID.to_owned(),
        ["a.py", "b.py", "c.py", "d.py", "e.py"]
            .map(str::to_owned)
            .to_vec(),
    );
    // A flip with code, and text without code, are not listed.
    fake.patches.insert(
        HEAD.to_owned(),
        "diff --git a/docs/adr/FIX-a.md b/docs/adr/FIX-a.md\n@@ -3 +3 @@\n-- **Date:** 1\n+- **Date:** 2\n"
            .to_owned(),
    );
    fake.outside
        .insert(HEAD.to_owned(), vec!["x.py".to_owned()]);
    fake.subjects
        .insert(MID.to_owned(), "bbbbbbb implement".to_owned());
    let text = run(&mut fake, false);
    assert!(
        text.ends_with(
            "--hand-off <file>; 1 finding below.\nReview binding sensor: 1 commit mixing ADR text \
             with other paths, which NUC-decisions-are-proposed-then-accepted §4 keeps in commits \
             apart:\n  - bbbbbbb implement: changes the text of docs/adr/FIX-a.md together with \
             a.py b.py c.py and 2 more\n"
        ),
        "{text}"
    );
}

/// From v0.14.1 on, the template's correction of its own accepted ADRs with their lines of the
/// budget mixes nothing; each condition that fails leaves the commit listed, as before that
/// release.
#[test]
fn a_correction_of_the_template_s_adrs_with_their_budget_lines_is_not_listed() {
    const ADR: &str = "docs/adr/NUC-a.md";
    const ACCEPTED: &str = "# T\n\n- **Status:** 🟢 accepted\n";
    let budget = |lines: &str| {
        format!(
            "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n{lines}\n@@ -9 +9 @@\n{lines}\n"
        )
    };
    let own = budget("-1 docs/adr/NUC-a.md\n+22 docs/adr/NUC-a.md");
    let corrected = || {
        let mut fake = branch(None);
        fake.patches.insert(
            MID.to_owned(),
            format!("diff --git a/{ADR} b/{ADR}\n@@ -9 +9 @@\n-old\n+new\n"),
        );
        fake.patches
            .insert(format!("{MID} scripts/budget.txt"), own.clone());
        fake.outside
            .insert(MID.to_owned(), vec!["scripts/budget.txt".to_owned()]);
        fake.objects.insert(format!("{MID}:TEMPLATE-SETUP.md"));
        for rev in [format!("{MID}~1"), MID.to_owned()] {
            fake.files
                .insert((rev, ADR.to_owned()), ACCEPTED.to_owned());
        }
        fake
    };
    let listed = |fake: &mut Fake, release| {
        let out = report(fake, release, BASE, "HEAD", false).expect("a report");
        String::from_utf8(out)
            .expect("a report is text")
            .contains("mixing ADR text")
    };
    assert!(!listed(&mut corrected(), CORRECTION));
    assert!(listed(&mut corrected(), Version(0, 14, 0)));
    type Change = fn(&mut Fake);
    let broken: [(&str, Change); 9] = [
        ("a project's tree", |f| f.objects.clear()),
        ("a path beside the budget", |f| {
            f.outside
                .get_mut(MID)
                .expect("the commit")
                .push("x.sh".to_owned());
        }),
        ("a new ADR", |f| {
            f.files.remove(&(format!("{MID}~1"), ADR.to_owned()));
        }),
        ("an ADR proposed after it", |f| {
            f.files.insert(
                (MID.to_owned(), ADR.to_owned()),
                "- **Status:** 🟡 proposed\n- **Status:** 🟢\n".to_owned(),
            );
        }),
        ("an ADR of the project", |f| {
            let patch = f.patches.get_mut(MID).expect("the patch");
            *patch = patch.replace("NUC-", "SEC-");
        }),
        ("the line of another item", |f| {
            let patch = f
                .patches
                .get_mut(&format!("{MID} scripts/budget.txt"))
                .expect("the patch");
            patch.push_str("+3 AGENTS.md\n");
        }),
        ("an ADR whose name the bash reads as a pattern", |f| {
            let odd = "docs/adr/NUC-a+b.md";
            for patch in f.patches.values_mut() {
                *patch = patch.replace(ADR, odd);
            }
            for rev in [format!("{MID}~1"), MID.to_owned()] {
                f.files.insert((rev, odd.to_owned()), ACCEPTED.to_owned());
            }
        }),
        ("a line without a count", |f| {
            let patch = f
                .patches
                .get_mut(&format!("{MID} scripts/budget.txt"))
                .expect("the patch");
            patch.push_str("+docs/adr/NUC-a.md\n");
        }),
        ("a line whose count is empty", |f| {
            let patch = f
                .patches
                .get_mut(&format!("{MID} scripts/budget.txt"))
                .expect("the patch");
            patch.push_str("+ docs/adr/NUC-a.md\n");
        }),
    ];
    for (what, change) in broken {
        let mut fake = corrected();
        change(&mut fake);
        assert!(listed(&mut fake, CORRECTION), "{what}");
    }
}

#[test]
fn a_ref_named_like_a_hash_binds_nothing() {
    // git resolves the word to the ref, which it prefers to an object the word begins; the commit
    // the ref names does not begin with the word, so the review saw no such commit.
    let mut fake = branch(Some("Reviewed at: abcdef0\n"));
    fake.refs.insert("abcdef0".to_owned(), HEAD.to_owned());
    let text = run(&mut fake, true);
    assert!(
        text.ends_with(
            "  - the hand-off: reviewed at 'abcdef0', which is no commit of the branch since the base\n"
        ),
        "{text}"
    );
}

/// The template of the tests of the readers of v0.13.0: a comment over three lines that hides a
/// heading and a field, a heading with trailing blanks and a carriage return, a field in bold, a
/// comment that opens on a field's line, a heading of blanks, and fields that read up to their
/// first colon.
const READ_TEMPLATE: &str = "<!-- c\n## Hidden\n- Hid: x -->\n## Sum  \r\n- Tests: x\n\
                             - **Bold:** y\n- Demo: <!-- a\n - Gone: -->\n## \nx - No: y\n\
                             -  Two:\n- a:b:\n";

fn texts(items: &[Vec<u8>]) -> Vec<String> {
    items
        .iter()
        .map(|item| String::from_utf8(item.clone()).expect("UTF-8"))
        .collect()
}

fn shown(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .map(|line| match line {
            Line::Heading(text) => format!("H {}", String::from_utf8_lossy(text)),
            Line::Field(text) => format!("F {}", String::from_utf8_lossy(text)),
        })
        .collect()
}

/// The template's headings and fields, and the fields a trailer may follow, as `read_template` and
/// `known_fields` of v0.13.0 print them for `READ_TEMPLATE`.
#[test]
fn the_template_is_read_outside_its_comments_as_the_bash_reads_it() {
    let fields = template_fields(READ_TEMPLATE.as_bytes());
    assert_eq!(
        texts(&fields),
        [
            "## Sum",
            "- Tests:",
            "- **Bold:**",
            "- Demo:",
            "##",
            "-  Two:",
            "- a:"
        ]
    );
    assert_eq!(
        texts(&known_fields(&fields)),
        [
            "Reviewed at:",
            "Folded from:",
            "Tests:",
            "**Bold:",
            "Demo:",
            " Two:",
            "a:"
        ]
    );
}

/// The lines of a hand-off as `hand_off_lines` of v0.13.0 prints them: a fence closed only by a
/// fence of its character at least as long, a fence inside a comment none, a comment cut out and
/// ended inside inline code, a `<!--` in inline code no comment, a heading of at most six hashes,
/// list items of each mark, and a line at the left margin only after a blank line, a heading, or a
/// field.
#[test]
fn the_hand_off_is_read_by_its_lines_of_their_own_as_the_bash_reads_it() {
    let known = known_fields(&template_fields(READ_TEMPLATE.as_bytes()));
    let text = "Intro\nReviewed at: abc\n\n## Sum\n- Tests: a\nDemo: b\n  - x\n";
    assert_eq!(
        shown(&hand_off_lines(text.as_bytes(), &known)),
        ["F Intro", "H ## Sum", "F Tests: a", "F x"]
    );
    let text = [
        "````",
        "- Reviewed at: in4",
        "```",
        "- still: in",
        "```` info",
        "- also: in",
        "````  ",
        "after",
        "- item",
        "~~~diff",
        "x",
        "~~~ ",
        "<!-- open",
        "```",
        "- Hidden: x",
        "--> - Shown: y",
        "####### seven",
        "###### six  ",
        "#x",
        "Tests: t",
        "Reviewed at: r",
        "continued",
        "\t* tab item",
        "+ plus",
        "-no",
        "Quote `<!--` here",
        "- After: code",
        "<!-- a --> - Mid: z <!-- b",
        "in `-->` code",
        "tail",
        "#",
        "\r",
        "Tests: v",
    ]
    .map(|line| format!("{line}\n"))
    .concat();
    assert_eq!(
        shown(&hand_off_lines(text.as_bytes(), &known)),
        [
            "F after",
            "F item",
            "F Shown: y",
            "H ###### six",
            "F #x",
            "F tab item",
            "F plus",
            "F After: code",
            "F Mid: z ",
            "H #",
            "F Tests: v"
        ]
    );
    // A line at the left margin after a field of its own, 'Reviewed at:' among them, is one too;
    // after another line, none. A fence of backticks is not closed by tildes.
    let text = "\nTests: t\nReviewed at: r\nmore\nIntro\nFolded from: f\nnext\n\nOther: o\nnot\n\
                ```\n~~~\n- In: fence\n```\n- **Bold: x**\n## Summary\n";
    let lines = hand_off_lines(text.as_bytes(), &known);
    assert_eq!(
        shown(&lines),
        [
            "F Tests: t",
            "F Reviewed at: r",
            "F more",
            "F Other: o",
            "F **Bold: x**",
            "H ## Summary"
        ]
    );
    // A field in bold is held without the '**' that ends it, and a heading whole.
    let template = template_fields(READ_TEMPLATE.as_bytes());
    assert_eq!(
        lacking(&template, &lines)
            .map(|f| String::from_utf8(f).expect("UTF-8"))
            .as_deref(),
        Some(
            "the hand-off lacks 5 headings and fields of .github/PULL_REQUEST_TEMPLATE.md:\n    \
             ## Sum\n    - Demo:\n    ##\n    -  Two:\n    - a:"
        )
    );
}

/// What the hand-off lacks of the template, as `lacking` of v0.13.0 lists it: a heading held to a
/// heading whole, a field to the start of a line of its own, one or several named.
#[test]
fn the_headings_and_fields_the_hand_off_lacks_are_listed() {
    let template = template_fields(READ_TEMPLATE.as_bytes());
    let known = known_fields(&template);
    let lacks = |text: &str| {
        lacking(&template, &hand_off_lines(text.as_bytes(), &known))
            .map(|f| String::from_utf8(f).expect("UTF-8"))
    };
    assert_eq!(
        lacks("Intro\nReviewed at: abc\n\n## Sum\n- Tests: a\nDemo: b\n  - x\n").as_deref(),
        Some(
            "the hand-off lacks 5 headings and fields of .github/PULL_REQUEST_TEMPLATE.md:\n    \
             - **Bold:**\n    - Demo:\n    ##\n    -  Two:\n    - a:"
        )
    );
    // A heading of blanks is held as a field, and a field of two blanks after its mark never
    // starts a line, whose mark and blanks are dropped.
    assert_eq!(
        lacks("## Sum \n- Tests:\n- **Bold:** b\n- Demo:\n## x\n-  Two:\n- a:\n").as_deref(),
        Some(
            "the hand-off lacks 2 headings and fields of .github/PULL_REQUEST_TEMPLATE.md:\n    \
             ##\n    -  Two:"
        )
    );
    let template = template_fields(b"## A\n- B:\n");
    let known = known_fields(&template);
    let lacks = |text: &str| {
        lacking(&template, &hand_off_lines(text.as_bytes(), &known))
            .map(|f| String::from_utf8(f).expect("UTF-8"))
    };
    for text in ["## A\n", "## A\n\n  B: x\n"] {
        assert_eq!(
            lacks(text).as_deref(),
            Some(
                "the hand-off lacks 1 heading or field of .github/PULL_REQUEST_TEMPLATE.md:\n    - B:"
            ),
            "{text}"
        );
    }
    assert_eq!(lacks("## A\nB: x\n"), None);
}

const TREE: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const OTHER_TREE: &str = "dddddddddddddddddddddddddddddddddddddddd";

/// The branch of `branch`, its head of the tree `TREE` on `BASE`, the hand-off reviewed at the
/// head and folded from `fffffff`, whose tree and base the test gives; with `found`, a clone that
/// holds the folded head, of the tree `TREE` on `BASE`.
fn folded(fold: &str, found: bool) -> Fake {
    let mut fake = branch(Some(&format!(
        "- Reviewed at: ccccccc\n- Folded from: {fold}\n"
    )));
    fake.trees.insert("HEAD^{tree}".to_owned(), TREE.to_owned());
    fake.merge_bases
        .insert(("HEAD".to_owned(), BASE.to_owned()), BASE.to_owned());
    if found {
        fake.objects.insert("fffffff^{commit}".to_owned());
        fake.trees
            .insert("fffffff^{tree}".to_owned(), TREE.to_owned());
        fake.merge_bases
            .insert(("fffffff".to_owned(), BASE.to_owned()), BASE.to_owned());
    }
    fake
}

/// The finding of a fold, as the last item of the report, or the headline where there is none.
fn fold_report(mut fake: Fake) -> String {
    run_at(&mut fake, FOLD, true)
}

/// A fold of the same tree on the same base binds the review at the head, in a clone that holds
/// the folded head and in one that does not, as `fold` of v0.13.0 reports it; the recorded tree and
/// base read as hex digits of any case, in backticks.
#[test]
fn a_fold_that_keeps_the_tree_and_the_base_keeps_the_review() {
    let kept = "Review binding sensor: the hand-off was reviewed at fffffff and binds at the head, \
                ccccccc, by a fold of the same tree on the same base, which covers the 2 commits \
                since aaaaaaa.\n";
    for found in [true, false] {
        assert_eq!(
            fold_report(folded("fffffff, tree eeeeeee, base aaaaaaa", found)),
            kept,
            "{found}"
        );
    }
    for fold in [
        "`FFFFFFF` ,tree  EEEEEEEEE ,  base AAAAAAA.",
        "fffffff, tree eeeeeee, base aaaaaaaz",
    ] {
        assert_eq!(fold_report(folded(fold, true)), kept, "{fold}");
    }
    // Before FOLD, the line is read as no fold.
    let mut fake = folded("fffffff, tree eeeeeee, base aaaaaaa", true);
    assert_eq!(
        run_at(&mut fake, BEFORE, true),
        "Review binding sensor: the hand-off was reviewed at the head, ccccccc, which covers the 2 \
         commits since aaaaaaa.\n"
    );
}

/// The questions of a fold, in the bash's order: the head's tree and merge base first, then the
/// folded head's where it resolves, then whether the recorded tree is in the clone.
#[test]
fn a_fold_asks_in_the_order_the_bash_asks() {
    let asked = |fake: Fake| {
        let asked = fake.asked_after_at(FOLD);
        asked
            .into_iter()
            .skip_while(|q| q != "hand-off")
            .filter(|q| !q.starts_with("commit ") && !q.starts_with("count "))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        asked(folded("fffffff, tree eeeeeee, base aaaaaaa", true)),
        [
            "hand-off",
            "full HEAD^{tree}",
            &format!("merge-base HEAD {BASE}"),
            "exists fffffff^{commit}",
            "full fffffff^{tree}",
            &format!("merge-base fffffff {BASE}"),
        ]
    );
    assert_eq!(
        asked(folded("fffffff, tree ddddddd, base aaaaaaa", false)),
        [
            "hand-off",
            "full HEAD^{tree}",
            &format!("merge-base HEAD {BASE}"),
            "exists fffffff^{commit}",
            "exists ddddddd^{tree}",
        ]
    );
    // The template is read before the hand-off, and both before the commits are known to be none.
    let mut fake = Fake {
        hand_off: Some(String::new()),
        counts: BTreeMap::from([(format!("--no-merges {BASE}..HEAD"), 0)]),
        ..Fake::default()
    };
    run_at(&mut fake, FOLD, true);
    assert_eq!(
        fake.asked,
        [
            format!("rev-list --no-merges --reverse {BASE}..HEAD"),
            format!("rev-list --merges --reverse {BASE}..HEAD"),
            format!("count --no-merges {BASE}..HEAD"),
            "template".to_owned(),
            "hand-off".to_owned(),
        ]
    );
}

impl Fake {
    fn asked_after_at(mut self, release: Version) -> Vec<String> {
        run_at(&mut self, release, true);
        self.asked
    }
}

/// Each way a fold binds nothing, as `fold` of v0.13.0 words it: no tree and base, the folded
/// head's own tree or base other than recorded, the head's base moved or none, and the head's tree
/// other than recorded, with its diff where the recorded tree is in the clone.
#[test]
fn a_fold_that_keeps_neither_binds_nothing() {
    let bound = "Review binding sensor: 2 commits since aaaaaaa, bound only by the hand-off; 1 \
                 finding below.\n  - the hand-off: ";
    let finds = |fake: Fake, finding: &str| {
        assert_eq!(fold_report(fake), format!("{bound}{finding}\n"));
    };
    finds(
        folded("fffffff", true),
        "its 'Folded from:' line names no '<commit>, tree <tree>, base <commit>' — the fold binds \
         nothing",
    );
    // A hash of more than 40 digits is none.
    finds(
        folded(
            &format!("fffffff, tree eeeeeee, base {}", "a".repeat(41)),
            true,
        ),
        "its 'Folded from:' line names no '<commit>, tree <tree>, base <commit>' — the fold binds \
         nothing",
    );
    finds(
        folded("fffffff, tree ddddddd, base aaaaaaa", true),
        "the fold from fffffff recorded the tree ddddddd, but the folded head has the tree \
         eeeeeee: the review binds nothing",
    );
    let mut fake = folded("fffffff, tree eeeeeee, base aaaaaaa", true);
    fake.merge_bases
        .insert(("fffffff".to_owned(), BASE.to_owned()), MID.to_owned());
    finds(
        fake,
        "the fold from fffffff recorded the base aaaaaaa, but the folded head stands on bbbbbbb: \
         the review binds nothing",
    );
    let mut fake = folded("fffffff, tree eeeeeee, base aaaaaaa", true);
    fake.merge_bases
        .remove(&("fffffff".to_owned(), BASE.to_owned()));
    finds(
        fake,
        "the fold from fffffff recorded the base aaaaaaa, but the folded head stands on : the \
         review binds nothing",
    );
    let mut fake = folded("fffffff, tree eeeeeee, base aaaaaaa", false);
    fake.merge_bases
        .insert(("HEAD".to_owned(), BASE.to_owned()), MID.to_owned());
    finds(
        fake,
        "the fold from fffffff recorded the base aaaaaaa, but the head stands on bbbbbbb: the base \
         moved, and the review binds nothing",
    );
    let mut fake = folded("fffffff, tree eeeeeee, base aaaaaaa", false);
    fake.merge_bases.clear();
    finds(
        fake,
        "the fold from fffffff recorded the base aaaaaaa, but the head stands on : the base moved, \
         and the review binds nothing",
    );
    let mut fake = folded("fffffff, tree ddddddd, base aaaaaaa", false);
    fake.objects.insert("ddddddd^{tree}".to_owned());
    finds(
        fake,
        "the fold from fffffff recorded the tree ddddddd, but the head has the tree eeeeeee: the \
         change is unreviewed:\n    stat ddddddd eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee | 1 +\n    \
         1 file changed, 1 insertion(+)",
    );
    finds(
        folded(&format!("fffffff, tree {OTHER_TREE}, base aaaaaaa"), false),
        "the fold from fffffff recorded the tree ddddddd, but the head has the tree eeeeeee: the \
         change is unreviewed; the recorded tree is not in this clone, so its diff is not shown",
    );
}

/// From v0.13.0, `Reviewed at:` binds only where it stands as a field: a line that continues prose
/// binds nothing, as it did before.
#[test]
fn a_reviewed_at_that_continues_prose_binds_only_before_v0_13_0() {
    let message = "A sentence that wraps\nReviewed at: ccccccc by accident.\n";
    let mut fake = branch(Some(message));
    assert!(run_at(&mut fake, BEFORE, true).contains("the hand-off was reviewed at the head"),);
    let mut fake = branch(Some(message));
    assert_eq!(
        run_at(&mut fake, FOLD, true),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by the hand-off; 1 finding \
         below.\n  - the hand-off: no 'Reviewed at:' commit in its message — the review is bound \
         to nothing\n"
    );
    // The first field that names a commit binds; one without a word after the colon is passed over.
    let lines = hand_off_lines(
        b"- Reviewed at:\n- Reviewed at: `x1`, y\n- Reviewed at: z\n",
        &[],
    );
    assert_eq!(reviewed_field(&lines), Some(b"x1".to_vec()));
}

/// From v0.13.0, a branch without commits reads the template and the hand-off, and lists what the
/// hand-off lacks under the headline.
#[test]
fn nothing_to_read_lists_what_the_hand_off_lacks_from_v0_13_0() {
    let mut fake = Fake {
        hand_off: Some("## A\n".to_owned()),
        template: Some("## A\n- B:\n".to_owned()),
        counts: BTreeMap::from([(format!("--no-merges {BASE}..HEAD"), 0)]),
        ..Fake::default()
    };
    assert_eq!(
        run_at(&mut fake, FOLD, true),
        "Review binding sensor: no commit since aaaaaaa — nothing to read; 1 finding below.\n  - \
         the hand-off lacks 1 heading or field of .github/PULL_REQUEST_TEMPLATE.md:\n    - B:\n"
    );
}

/// A NUL byte in the hand-off or the template, and a backslash in a field of the template, are not
/// decided from v0.13.0; a backslash in a heading, which grep holds as itself, is read.
#[test]
fn a_nul_byte_or_a_field_s_backslash_is_not_decided() {
    let refused = |hand_off: &str, template: &str| {
        let mut fake = Fake {
            hand_off: Some(hand_off.to_owned()),
            template: Some(template.to_owned()),
            counts: BTreeMap::from([(format!("--no-merges {BASE}..HEAD"), 0)]),
            ..Fake::default()
        };
        report(&mut fake, FOLD, BASE, "HEAD", true)
            .err()
            .map(|r| (r.reason, r.message))
    };
    assert_eq!(
        refused("a\0b\n", ""),
        Some((
            "file",
            "the hand-off holds a NUL byte, which the awks do not all read as the other bytes"
                .to_owned()
        ))
    );
    assert_eq!(refused("", "## A\0\n").map(|r| r.0), Some("file"));
    assert_eq!(
        refused("", "- A\\tB:\n"),
        Some((
            "file",
            ".github/PULL_REQUEST_TEMPLATE.md: the field '- A\\tB:' holds a backslash, which awk \
             reads as an escape"
                .to_owned()
        ))
    );
    assert_eq!(refused("", "## A\\tB\n"), None);
    // Before FOLD, a NUL byte of the hand-off is dropped, as `$(cat …)` drops it.
    let mut fake = branch(Some("Reviewed at: ccc\0cccc\n"));
    assert!(run_at(&mut fake, BEFORE, true).contains("reviewed at the head"));
}

/// Only a review at the head reads a fold: beside a review before the head, or at no commit of the
/// branch, the `Folded from:` line adds no finding and asks git nothing, as the bash of v0.13.0
/// reports it.
#[test]
fn a_fold_beside_a_review_not_at_the_head_is_not_read() {
    let cases = [
        (
            "- Reviewed at: bbbbbbb\n- Folded from: junk\n",
            "the hand-off: 1 commit after the review at bbbbbbb, unreviewed:\n    \
             log bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb..HEAD\n    stat bbbbbbb HEAD | 1 +\n    \
             1 file changed, 1 insertion(+)",
        ),
        (
            "- Reviewed at: aaaaaaaaa\n- Folded from: fffffff, tree eeeeeee, base aaaaaaa\n",
            "the hand-off: reviewed at 'aaaaaaaaa', which is no commit of the branch since the base",
        ),
    ];
    for (hand_off, finding) in cases {
        let mut fake = branch(Some(hand_off));
        assert_eq!(
            run_at(&mut fake, FOLD, true),
            format!(
                "Review binding sensor: 2 commits since aaaaaaa, bound only by the hand-off; 1 \
                 finding below.\n  - {finding}\n"
            ),
            "{hand_off}"
        );
        assert!(
            !fake
                .asked
                .iter()
                .any(|q| q.starts_with("exists ") || q.starts_with("merge-base ")),
            "{:?}",
            fake.asked
        );
    }
}

/// The branch of `branch` at [`HAND_OFF_COMMIT`], its head an empty hand-off commit whose trailers
/// name the head's tree and base.
fn committed() -> Fake {
    let mut fake = branch(None);
    fake.merge_bases
        .insert(("HEAD".to_owned(), BASE.to_owned()), BASE.to_owned());
    fake.lists.insert(
        format!("--no-merges {BASE}..HEAD"),
        vec![HEAD.to_owned(), MID.to_owned()],
    );
    for (format, value) in [
        (change::trailer_format("Reviewed-base"), format!("{BASE}\n")),
        (change::trailer_format("Reviewed-tree"), format!("{TREE}\n")),
        (
            "%(trailers:key=Reviewed-tree,valueonly)".to_owned(),
            format!("{TREE}\n\n"),
        ),
    ] {
        fake.logs.insert((HEAD.to_owned(), format), value);
    }
    fake.trees
        .insert(format!("{HEAD}^{{tree}}"), TREE.to_owned());
    fake.trees.insert("HEAD^{tree}".to_owned(), TREE.to_owned());
    fake.named
        .insert(format!("{HEAD}~1^{{tree}}"), TREE.to_owned());
    fake
}

/// From v0.13.1, the hand-off commit binds the review at the head and no file is read, the
/// template neither: git is asked as the bash asks it, the merge base and the commits of the range
/// for `find_handoff`, then the trailers and the trees of `git_bind`; the fake records no short
/// hash.
#[test]
fn the_hand_off_commit_reads_no_file_from_v0_13_1() {
    let mut fake = committed();
    assert_eq!(
        run_at(&mut fake, HAND_OFF_COMMIT, false),
        "Review binding sensor: the hand-off commit ccccccc binds the review at the head, \
         ccccccc, which covers the 2 commits since aaaaaaa.\n"
    );
    let asked: Vec<&str> = fake
        .asked
        .iter()
        .map(String::as_str)
        .skip_while(|q| !q.starts_with("merge-base"))
        .collect();
    let log = |format: &str| format!("log {HEAD} {format}");
    assert_eq!(
        asked,
        [
            format!("merge-base HEAD {BASE}"),
            format!("rev-list --no-merges {BASE}..HEAD"),
            log("%(trailers:key=Reviewed-base,valueonly,separator=%x0A)"),
            log("%(trailers:key=Reviewed-tree,valueonly)"),
            log("%(trailers:key=Reviewed-tree,valueonly,separator=%x0A)"),
            log("%(trailers:key=Reviewed-base,valueonly,separator=%x0A)"),
            format!("full {HEAD}^{{tree}}"),
            format!("object {HEAD}~1^{{tree}}"),
            "full HEAD^{tree}".to_owned(),
        ]
    );
    assert!(takes_hand_off(FOLD) && !takes_hand_off(HAND_OFF_COMMIT));
}

/// From v0.13.1, a hand-off commit whose parent has no tree, a root commit, changes files: its
/// tree differs from none, as the bash's `[[ ]]` holds the hash to what a failed `git rev-parse`
/// writes.
#[test]
fn a_hand_off_commit_without_a_parent_changes_files() {
    let mut fake = committed();
    fake.named.clear();
    assert_eq!(
        run_at(&mut fake, HAND_OFF_COMMIT, false),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by the hand-off commit \
         ccccccc; 1 finding below.\n  - the hand-off commit ccccccc changes files; a hand-off \
         commit has an empty diff — the review is bound to nothing\n"
    );
}
