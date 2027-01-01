use std::collections::{BTreeMap, BTreeSet};

use super::*;

const HEAD: &str = "cccccccccccccccccccccccccccccccccccccccc";
const MID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// A repository that answers what a test gives it, and fails the test on any other question.
#[derive(Default)]
struct Fake {
    lists: BTreeMap<String, Vec<String>>,
    counts: BTreeMap<String, u64>,
    subjects: BTreeMap<String, String>,
    patches: BTreeMap<String, String>,
    outside: BTreeMap<String, Vec<String>>,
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
            [budget @ (BUDGET | MOVED_BUDGET)] => format!("{commit} {budget}"),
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

/// A branch of two commits on a base, MID and HEAD.
fn branch() -> Fake {
    let mut fake = Fake::default();
    let range = format!("{BASE}..HEAD");
    fake.lists.insert(
        format!("--no-merges --reverse {range}"),
        vec![MID.to_owned(), HEAD.to_owned()],
    );
    fake.counts.insert(format!("--no-merges {range}"), 2);
    fake
}

fn run(fake: &mut Fake) -> String {
    let outcome = report(fake, BASE, "HEAD").expect("a report");
    String::from_utf8(outcome.report).expect("UTF-8")
}

/// Whether `--require` fails on the range of the fake: the review does not bind its head.
fn unbound(fake: &mut Fake) -> bool {
    report(fake, BASE, "HEAD").expect("a report").unbound
}

#[test]
fn the_arguments_read_as_the_bash_reads_them() {
    let args = |base, head| {
        Some(Args {
            require: false,
            base,
            head,
        })
    };
    assert_eq!(parse(&[]), args(None, None));
    assert_eq!(parse(&["main", "work"]), args(Some("main"), Some("work")));
    // `--hand-off` is an argument the bash does not read.
    assert_eq!(parse(&["--hand-off", "h.md", "main", "work"]), None);
    assert_eq!(parse(&["--hand-off"]), None);
    // `--root` anywhere, as API-sensors-revision-due-departs refuses it.
    assert_eq!(parse(&["--root"]), None);
    assert_eq!(parse(&["main", "work", "--root"]), None);
    // A third positional argument is refused.
    assert_eq!(parse(&["main", "work", "x"]), None);
    // An argument that reads as an option is refused, wherever it stands.
    assert_eq!(parse(&["main", "work", "--x"]), None);
}

/// `--require` stands before the base and the head, and is refused after the base.
/// Verifies: API-review-binding-fails-unbound
#[test]
fn require_stands_before_the_base_and_the_head() {
    let required = |base, head| {
        Some(Args {
            require: true,
            base,
            head,
        })
    };
    assert_eq!(parse(&["--require"]), required(None, None));
    assert_eq!(
        parse(&["--require", "main", "work"]),
        required(Some("main"), Some("work"))
    );
    assert_eq!(parse(&["main", "--require"]), None);
    assert_eq!(parse(&["main", "work", "--require"]), None);
    assert_eq!(parse(&["--require", "--require"]), None);
    assert_eq!(parse(&["--require", "--root"]), None);
}

#[test]
fn a_trailer_is_a_hash_where_it_reads_as_one() {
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
fn a_branch_without_a_hand_off_commit_is_bound_only_by_one() {
    let mut fake = branch();
    assert_eq!(
        run(&mut fake),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by a hand-off commit with the \
         trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5).\n"
    );
}

#[test]
fn nothing_to_read_reads_no_hand_off() {
    let mut fake = Fake {
        counts: BTreeMap::from([(format!("--no-merges {BASE}..HEAD"), 0)]),
        ..Fake::default()
    };
    assert_eq!(
        run(&mut fake),
        "Review binding sensor: no commit since aaaaaaa — nothing to read.\n"
    );
}

/// Each merge between the base and the head is listed, its message not read: the branch
/// integrates linearly, and its hand-off commit alone binds.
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
    let text = run(&mut fake);
    assert_eq!(
        text,
        "Review binding sensor: 3 commits since aaaaaaa, bound only by a hand-off commit with the \
         trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5); 1 finding below.\n  - \
         2 merges between the base and the head; a feat/ branch carries none \
         (NUC-main-only-via-pr §5), and no review is read from their messages:\n    \
         ddddddd dddddddddddddddddddddddddddddddddddddddd\n    \
         eeeeeee eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\n"
    );
    // One merge, and no commit besides: the merge alone is something to read.
    fake.lists.insert(
        format!("--merges --reverse {range}"),
        vec![merge.to_owned()],
    );
    fake.counts.insert(format!("--no-merges {range}"), 0);
    let text = run(&mut fake);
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
    let mut fake = branch();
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
    let text = run(&mut fake);
    assert!(
        text.ends_with(
            "(AGENTS.md, section 5); 1 finding below.\nReview binding sensor: 1 commit mixing \
             ADR text \
             with other paths, which NUC-decisions-are-proposed-then-accepted §4 keeps in commits \
             apart:\n  - bbbbbbb implement: changes the text of docs/adr/FIX-a.md together with \
             a.py b.py c.py and 2 more\n"
        ),
        "{text}"
    );
}

/// The template's correction of its own accepted ADRs with their lines of the budget mixes
/// nothing; each condition that fails leaves the commit listed. On a project's tree, the same
/// commit changes the base alone, a take-up, and mixes nothing either.
/// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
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
        let mut fake = branch();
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
    let listed = |fake: &mut Fake| {
        let out = report(fake, BASE, "HEAD").expect("a report").report;
        String::from_utf8(out)
            .expect("a report is text")
            .contains("mixing ADR text")
    };
    assert!(!listed(&mut corrected()));
    type Change = fn(&mut Fake);
    let broken: [(&str, Change); 8] = [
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
        assert!(listed(&mut fake), "{what}");
    }
    // On a project's tree, the commit changes the base alone beside other paths: a take-up.
    let mut fake = corrected();
    fake.objects.clear();
    assert!(!listed(&mut fake), "a project's tree");
}

const TREE: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

/// The branch of `branch`, its head an empty hand-off commit whose trailers
/// name the head's tree and base.
fn committed() -> Fake {
    let mut fake = branch();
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

/// The hand-off commit binds the review at the head, and no file is read, the template neither:
/// git is asked as the bash asks it, the merge base and the commits of the range for
/// `find_handoff`, then the trailers and the trees of `git_bind`; the fake records no short hash.
#[test]
fn the_hand_off_commit_binds_and_reads_no_file() {
    let mut fake = committed();
    assert_eq!(
        run(&mut fake),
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
}

/// A hand-off commit whose parent has no tree, a root commit, changes files: its
/// tree differs from none, as the bash's `[[ ]]` holds the hash to what a failed `git rev-parse`
/// writes.
#[test]
fn a_hand_off_commit_without_a_parent_changes_files() {
    let mut fake = committed();
    fake.named.clear();
    assert_eq!(
        run(&mut fake),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by the hand-off commit \
         ccccccc; 1 finding below.\n  - the hand-off commit ccccccc changes files; a hand-off \
         commit has an empty diff — the review is bound to nothing\n"
    );
}

/// From v0.16.0 on, the template's correction changes its lines of the budget at
/// `docs/budget.txt`, in a commit held to the list `nuc` carries, and mixes nothing: its README
/// names `unreleased` or v0.19.0, and it has no runner. With the runner, or on v0.18.0 or v0.15.2,
/// that path is one beside the record, as before.
/// Verifies: API-check-lists-hold-all-gates
#[test]
fn a_correction_with_its_lines_of_the_moved_budget_is_not_listed() {
    const ADR: &str = "docs/adr/NUC-a.md";
    const ACCEPTED: &str = "# T\n\n- **Status:** 🟢 accepted\n";
    let mut fake = branch();
    fake.patches.insert(
        MID.to_owned(),
        format!("diff --git a/{ADR} b/{ADR}\n@@ -9 +9 @@\n-old\n+new\n"),
    );
    fake.patches.insert(
        format!("{MID} docs/budget.txt"),
        "diff --git a/x b/x\n@@ -1 +1 @@\n-1 docs/adr/NUC-a.md\n+22 docs/adr/NUC-a.md\n".to_owned(),
    );
    fake.outside
        .insert(MID.to_owned(), vec!["docs/budget.txt".to_owned()]);
    fake.objects.insert(format!("{MID}:TEMPLATE-SETUP.md"));
    for rev in [format!("{MID}~1"), MID.to_owned()] {
        fake.files
            .insert((rev, ADR.to_owned()), ACCEPTED.to_owned());
    }
    let listed = |fake: &mut Fake| {
        let out = report(fake, BASE, "HEAD").expect("a report").report;
        String::from_utf8(out)
            .expect("a report is text")
            .contains("mixing ADR text")
    };
    let readme = |fake: &mut Fake, release: &str| {
        fake.files.insert(
            (MID.to_owned(), "README.md".to_owned()),
            format!("# T\n\n- **Template release:** {release}\n"),
        );
    };
    assert!(listed(&mut fake), "without a README");
    for release in ["unreleased", "v0.19.0"] {
        readme(&mut fake, release);
        assert!(!listed(&mut fake), "{release}");
    }
    for release in ["v0.18.0", "v0.15.2"] {
        readme(&mut fake, release);
        assert!(listed(&mut fake), "{release}");
    }
    readme(&mut fake, "unreleased");
    fake.objects.insert(format!("{MID}:scripts/check-all.sh"));
    assert!(listed(&mut fake));
}

/// A branch whose first commit, MID, is the template's removal of its accepted `NUC-` ADR
/// `docs/adr/NUC-r.md` with the ADR's line of `scripts/budget.txt`: the file is gone from the
/// commit's tree, and its Status line at the parent holds 🟢.
fn removal() -> Fake {
    const GONE: &str = "docs/adr/NUC-r.md";
    let mut fake = branch();
    fake.patches.insert(
        MID.to_owned(),
        format!(
            "diff --git a/{GONE} b/{GONE}\ndeleted file mode 100644\nindex 1234567..0000000\n\
             --- a/{GONE}\n+++ /dev/null\n@@ -1,3 +0,0 @@\n-# T\n-\n-- **Status:** 🟢 accepted\n"
        ),
    );
    fake.patches.insert(
        format!("{MID} scripts/budget.txt"),
        format!("diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -3 +2,0 @@\n-7 {GONE}\n"),
    );
    fake.outside
        .insert(MID.to_owned(), vec!["scripts/budget.txt".to_owned()]);
    fake.objects.insert(format!("{MID}:TEMPLATE-SETUP.md"));
    fake.files.insert(
        (format!("{MID}~1"), GONE.to_owned()),
        "# T\n\n- **Status:** 🟢 accepted\n".to_owned(),
    );
    fake
}

/// The removal of `removal`, beside the correction of the accepted `NUC-` ADR
/// `docs/adr/NUC-a.md` and its line of the budget.
fn removal_beside_a_correction() -> Fake {
    const KEPT: &str = "docs/adr/NUC-a.md";
    let mut fake = removal();
    fake.patches
        .get_mut(MID)
        .expect("the patch")
        .push_str(&format!(
            "diff --git a/{KEPT} b/{KEPT}\n--- a/{KEPT}\n+++ b/{KEPT}\n@@ -9 +9 @@\n-old\n+new\n"
        ));
    fake.patches
        .get_mut(&format!("{MID} scripts/budget.txt"))
        .expect("the patch")
        .push_str(&format!("@@ -1 +1 @@\n-1 {KEPT}\n+22 {KEPT}\n"));
    for rev in [format!("{MID}~1"), MID.to_owned()] {
        fake.files.insert(
            (rev, KEPT.to_owned()),
            "# T\n\n- **Status:** 🟢 accepted\n".to_owned(),
        );
    }
    fake
}

/// The patch of `scripts/budget.txt` that the removal's commit makes.
fn budget(fake: &mut Fake) -> &mut String {
    fake.patches
        .get_mut(&format!("{MID} scripts/budget.txt"))
        .expect("the patch")
}

fn mixed_listed(fake: &mut Fake) -> bool {
    run(fake).contains("mixing ADR text")
}

/// The template's removal of an accepted `NUC-` ADR with its line of the budget is a correction,
/// alone or beside the correction of a kept `NUC-` ADR, and mixes nothing: its report is the one of
/// a branch without the commit.
/// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
#[test]
fn the_template_s_removal_of_an_accepted_nuc_adr_with_its_budget_line_is_not_listed() {
    assert_eq!(
        run(&mut removal()),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by a hand-off commit with the \
         trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5).\n"
    );
    assert!(!mixed_listed(&mut removal_beside_a_correction()));
    // From v0.16.0 on, the list moved to `docs/budget.txt`, on a tree held to it.
    let mut fake = removal();
    let patch = fake
        .patches
        .remove(&format!("{MID} scripts/budget.txt"))
        .expect("the patch");
    fake.patches.insert(format!("{MID} docs/budget.txt"), patch);
    fake.outside
        .insert(MID.to_owned(), vec!["docs/budget.txt".to_owned()]);
    fake.files.insert(
        (MID.to_owned(), "README.md".to_owned()),
        "# T\n\n- **Template release:** unreleased\n".to_owned(),
    );
    assert!(!mixed_listed(&mut fake));
}

/// A removal that is no correction stays listed, as before: each condition that fails leaves the
/// commit listed. On a project's tree, the removal changes the base alone, a take-up, and is not
/// listed.
/// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
#[test]
fn a_removal_that_is_no_correction_is_listed() {
    const GONE: &str = "docs/adr/NUC-r.md";
    type Change = fn(&mut Fake);
    let broken: [(&str, Change); 7] = [
        (
            "a budget patch that deletes no line of the removed ADR",
            |f| {
                let patch = budget(f);
                *patch = patch.replace(&format!("-7 {GONE}\n"), "");
            },
        ),
        ("a budget patch that deletes its line and adds one", |f| {
            budget(f).push_str(&format!("@@ -9,0 +9 @@\n+8 {GONE}\n"));
        }),
        ("an ADR proposed at the parent", |f| {
            f.files.insert(
                (format!("{MID}~1"), GONE.to_owned()),
                "# T\n\n- **Status:** 🟡 proposed\n".to_owned(),
            );
        }),
        ("an ADR without a file at the parent", |f| {
            f.files.remove(&(format!("{MID}~1"), GONE.to_owned()));
        }),
        ("a path beside the budget", |f| {
            f.outside
                .get_mut(MID)
                .expect("the commit")
                .push("x.sh".to_owned());
        }),
        ("a NUC- file the commit empties but keeps", |f| {
            f.files
                .insert((MID.to_owned(), GONE.to_owned()), String::new());
            f.objects.insert(format!("{MID}:{GONE}"));
        }),
        (
            "a NUC- path the commit turns into another kind of entry",
            |f| {
                f.objects.insert(format!("{MID}:{GONE}"));
            },
        ),
    ];
    for (what, change) in broken {
        let mut fake = removal();
        change(&mut fake);
        assert!(mixed_listed(&mut fake), "{what}");
    }
    // Beside a kept correction, the removal's own line is still asked for.
    let mut fake = removal_beside_a_correction();
    let patch = budget(&mut fake);
    *patch = patch.replace(&format!("-7 {GONE}\n"), "");
    assert!(
        mixed_listed(&mut fake),
        "beside a correction, without its line"
    );
    // An ADR of another category, such as `API-`, removed with its line.
    let mut fake = removal();
    for patch in fake.patches.values_mut() {
        *patch = patch.replace("NUC-r", "API-r");
    }
    let text = fake
        .files
        .remove(&(format!("{MID}~1"), GONE.to_owned()))
        .expect("the file");
    fake.files
        .insert((format!("{MID}~1"), "docs/adr/API-r.md".to_owned()), text);
    assert!(mixed_listed(&mut fake), "an API- ADR");
    // On a project's tree, the removal changes the base alone beside other paths: a take-up.
    let mut fake = removal();
    fake.objects.clear();
    assert!(!mixed_listed(&mut fake), "a project's tree");
}

/// Of two mixed commits, the one a removal that passes leaves the list: `<n>` falls by one, and
/// the first headline's `<k>` keeps its value, since a mixed commit is still listed. Where the
/// removal is the last, the headline of the mixed commits goes and `<k>` falls with it.
/// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
#[test]
fn a_passed_removal_lowers_the_count_of_mixed_commits_and_keeps_the_findings_below() {
    let mut fake = removal();
    fake.patches.insert(
        HEAD.to_owned(),
        "diff --git a/docs/adr/FIX-a.md b/docs/adr/FIX-a.md\n@@ -9 +9 @@\n-old\n+new\n".to_owned(),
    );
    fake.outside
        .insert(HEAD.to_owned(), vec!["x.py".to_owned()]);
    fake.subjects
        .insert(HEAD.to_owned(), "ccccccc implement".to_owned());
    assert_eq!(
        run(&mut fake),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by a hand-off commit with the \
         trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5); 1 finding below.\n\
         Review binding sensor: 1 commit mixing ADR text with other paths, which \
         NUC-decisions-are-proposed-then-accepted §4 keeps in commits apart:\n  - ccccccc \
         implement: changes the text of docs/adr/FIX-a.md together with x.py\n"
    );
}

/// A branch whose first commit, MID, is a take-up of a derived tree: it changes the text of the
/// base's `docs/adr/NUC-a.md`, adds `docs/adr/NUC-n.md`, and removes `docs/adr/NUC-r.md`, together
/// with `AGENTS.md` and a skill; the tree holds no `TEMPLATE-SETUP.md`.
fn take_up() -> Fake {
    let mut fake = branch();
    let mut patch = String::new();
    for (adr, hunk) in [
        ("docs/adr/NUC-a.md", "@@ -9 +9 @@\n-old\n+new\n"),
        (
            "docs/adr/NUC-n.md",
            "new file mode 100644\n@@ -0,0 +1 @@\n+# N\n",
        ),
        (
            "docs/adr/NUC-r.md",
            "deleted file mode 100644\n@@ -1 +0,0 @@\n-# R\n",
        ),
    ] {
        patch.push_str(&format!("diff --git a/{adr} b/{adr}\n{hunk}"));
    }
    fake.patches.insert(MID.to_owned(), patch);
    fake.outside.insert(
        MID.to_owned(),
        ["AGENTS.md", ".agents/skills/review/SKILL.md"]
            .map(str::to_owned)
            .to_vec(),
    );
    fake.subjects
        .insert(MID.to_owned(), "bbbbbbb take up".to_owned());
    fake
}

/// A branch whose first commit, MID, changes the text of the project's own ADR `docs/adr/API-o.md`
/// together with a source file, its message `message`.
fn own_adr_with_code(message: &str) -> Fake {
    let mut fake = branch();
    fake.patches.insert(
        MID.to_owned(),
        "diff --git a/docs/adr/API-o.md b/docs/adr/API-o.md\n@@ -9 +9 @@\n-old\n+new\n".to_owned(),
    );
    fake.outside
        .insert(MID.to_owned(), vec!["src/lib.rs".to_owned()]);
    fake.logs
        .insert((MID.to_owned(), "%B".to_owned()), message.to_owned());
    fake
}

/// A take-up of a derived tree, which changes only the base's ADRs beside other paths, mixes
/// nothing: its report is the one of a branch without the commit. On the template's tree, the
/// same commit is listed, since clauses 1 to 3 do not pass it; so is one that changes an own ADR
/// beside the base.
/// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
#[test]
fn a_take_up_that_changes_only_the_base_is_not_listed() {
    assert_eq!(
        run(&mut take_up()),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by a hand-off commit with the \
         trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5).\n"
    );
    let mut fake = take_up();
    fake.objects.insert(format!("{MID}:TEMPLATE-SETUP.md"));
    assert!(mixed_listed(&mut fake), "on the template's tree");
    let mut fake = take_up();
    fake.patches
        .get_mut(MID)
        .expect("the patch")
        .push_str("diff --git a/docs/adr/API-o.md b/docs/adr/API-o.md\n@@ -9 +9 @@\n-old\n+new\n");
    assert!(mixed_listed(&mut fake), "an own ADR beside the base");
    let mut fake = take_up();
    let patch = fake.patches.get_mut(MID).expect("the patch");
    *patch = patch.replace("NUC-a.md", "NUC-a+b.md");
    assert!(mixed_listed(&mut fake), "a name of another byte");
}

/// A commit that carries the line `ADR map:` alone in its message mixes nothing, whatever ADRs it
/// changes; without that line, or with the line in another form, it is listed as before.
/// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
#[test]
fn a_commit_whose_message_holds_the_line_adr_map_is_not_listed() {
    let listed = format!(
        "Review binding sensor: 2 commits since aaaaaaa, bound only by a hand-off commit with the \
         trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5); 1 finding below.\n\
         Review binding sensor: 1 commit mixing ADR text with other paths, which \
         NUC-decisions-are-proposed-then-accepted §4 keeps in commits apart:\n  - bbbbbbb {MID}: \
         changes the text of docs/adr/API-o.md together with src/lib.rs\n"
    );
    let listed = listed.as_str();
    let passed = "Review binding sensor: 2 commits since aaaaaaa, bound only by a hand-off commit \
                  with the trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5).\n";
    for (message, want) in [
        ("docs: take up v0.20.0\n\nADR map:\nNUC-a API-o\n", passed),
        ("ADR map:\n", passed),
        ("docs: take up v0.20.0\n\nNUC-a API-o\n", listed),
        ("docs: take up\n\nADR map: x\n", listed),
        ("docs: take up\n\n  ADR map:\n", listed),
        ("docs: take up\n\nADR map:\r\n", listed),
        ("", listed),
    ] {
        assert_eq!(run(&mut own_adr_with_code(message)), want, "{message:?}");
    }
    // A commit that changes a `NUC-` ADR and an own ADR together, without the line, is listed.
    let mut fake = take_up();
    fake.patches
        .get_mut(MID)
        .expect("the patch")
        .push_str("diff --git a/docs/adr/API-o.md b/docs/adr/API-o.md\n@@ -9 +9 @@\n-old\n+new\n");
    assert!(mixed_listed(&mut fake), "the base and an own ADR");
    fake.logs.insert(
        (MID.to_owned(), "%B".to_owned()),
        "x\n\nADR map:\n".to_owned(),
    );
    assert!(!mixed_listed(&mut fake), "the same, with the line");
}

/// The message is read only of a commit that would be listed as mixed.
/// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
#[test]
fn the_message_is_read_only_of_a_commit_that_would_be_listed() {
    let mut fake = removal();
    run(&mut fake);
    assert!(
        !fake.asked.iter().any(|q| q.ends_with(" %B")),
        "{:?}",
        fake.asked
    );
    let mut fake = own_adr_with_code("x\n");
    run(&mut fake);
    assert!(
        fake.asked.contains(&format!("log {MID} %B")),
        "{:?}",
        fake.asked
    );
}

/// Of two mixed commits, the one a take-up leaves the list: `<n>` falls by one, and the first
/// headline's `<k>` keeps its value, since a mixed commit is still listed.
/// Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs
#[test]
fn a_passed_take_up_lowers_the_count_of_mixed_commits() {
    let mut fake = take_up();
    fake.patches.insert(
        HEAD.to_owned(),
        "diff --git a/docs/adr/FIX-a.md b/docs/adr/FIX-a.md\n@@ -9 +9 @@\n-old\n+new\n".to_owned(),
    );
    fake.outside
        .insert(HEAD.to_owned(), vec!["x.py".to_owned()]);
    fake.subjects
        .insert(HEAD.to_owned(), "ccccccc implement".to_owned());
    assert_eq!(
        run(&mut fake),
        "Review binding sensor: 2 commits since aaaaaaa, bound only by a hand-off commit with the \
         trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5); 1 finding below.\n\
         Review binding sensor: 1 commit mixing ADR text with other paths, which \
         NUC-decisions-are-proposed-then-accepted §4 keeps in commits apart:\n  - ccccccc \
         implement: changes the text of docs/adr/FIX-a.md together with x.py\n"
    );
}

/// `--require` fails where the range holds a commit, a merge among them, and the review does not
/// bind its head: no hand-off commit, a trailer that names no hash, a hand-off commit that changes
/// files, no commit with the reviewed tree, or a commit that changes the tree after it.
/// Verifies: API-review-binding-fails-unbound
#[test]
fn require_fails_where_the_review_does_not_bind_the_head() {
    assert!(unbound(&mut branch()), "no hand-off commit");
    let mut merge_alone = Fake::default();
    merge_alone.lists.insert(
        format!("--merges --reverse {BASE}..HEAD"),
        vec![MID.to_owned()],
    );
    merge_alone
        .counts
        .insert(format!("--no-merges {BASE}..HEAD"), 0);
    assert!(unbound(&mut merge_alone), "a merge alone, no hand-off");
    let mut no_hash = committed();
    no_hash.logs.insert(
        (HEAD.to_owned(), change::trailer_format("Reviewed-base")),
        "none\n".to_owned(),
    );
    assert!(unbound(&mut no_hash), "a trailer that names no hash");
    let mut other_base = committed();
    other_base.logs.insert(
        (HEAD.to_owned(), change::trailer_format("Reviewed-base")),
        format!("{MID}\n"),
    );
    let text = run(&mut other_base);
    assert!(
        text.contains("with no hand-off commit of their own"),
        "{text}"
    );
    assert!(
        unbound(&mut other_base),
        "a hand-off reviewed against another base"
    );
    let mut changes_files = committed();
    changes_files.named.clear();
    assert!(
        unbound(&mut changes_files),
        "a hand-off commit that changes files"
    );
    let mut moved = committed();
    moved.trees.insert("HEAD^{tree}".to_owned(), MID.to_owned());
    assert!(unbound(&mut moved), "no commit with the reviewed tree");
    moved
        .lists
        .insert(format!(" {BASE}..HEAD"), vec![MID.to_owned()]);
    moved
        .trees
        .insert(format!("{MID}^{{tree}}"), TREE.to_owned());
    let text = run(&mut moved);
    assert!(
        text.contains("change the tree after it, unreviewed"),
        "{text}"
    );
    assert!(unbound(&mut moved), "a commit after the reviewed one");
}

/// `--require` passes where the review binds the head, whatever merges and mixed commits the
/// report lists beside it, and where the range holds no commit.
/// Verifies: API-review-binding-fails-unbound
#[test]
fn require_passes_a_binding_review_and_an_empty_range() {
    assert!(!unbound(&mut committed()), "a binding review");
    let mut with_merge = committed();
    with_merge.lists.insert(
        format!("--merges --reverse {BASE}..HEAD"),
        vec!["dddddddddddddddddddddddddddddddddddddddd".to_owned()],
    );
    let text = run(&mut with_merge);
    assert!(text.contains("binds the review at the head"), "{text}");
    assert!(
        text.contains("1 merge between the base and the head"),
        "{text}"
    );
    assert!(!unbound(&mut with_merge), "a merge beside a binding review");
    let mut with_mixed = committed();
    with_mixed.patches.insert(
        MID.to_owned(),
        "diff --git a/docs/adr/FIX-a.md b/docs/adr/FIX-a.md\n@@ -9 +9 @@\n-old\n+new\n".to_owned(),
    );
    with_mixed
        .outside
        .insert(MID.to_owned(), vec!["a.py".to_owned()]);
    let text = run(&mut with_mixed);
    assert!(text.contains("binds the review at the head"), "{text}");
    assert!(text.contains("mixing ADR text"), "{text}");
    assert!(
        !unbound(&mut with_mixed),
        "a mixed commit beside a binding review"
    );
    let mut empty = Fake {
        counts: BTreeMap::from([(format!("--no-merges {BASE}..HEAD"), 0)]),
        ..Fake::default()
    };
    assert!(!unbound(&mut empty), "no commit");
}
