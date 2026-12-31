use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::sense::change::Log;

/// A merge message and the lines the bash of v0.13.1 gives it with its own `field` and its own
/// lines of the report under `LC_ALL=C`, the merge named `N`, the source `S`, and `N: none` where
/// the message has no field.
const FIELDS: &[(&[u8], &[u8])] = &[
    (
        b"subject\n\n- A derived project acts on: none\n",
        b"  - N, S: none\n",
    ),
    (
        b"- A derived project acts on:\n  - take x\n\t- and y\n\nmore\n",
        b"  - N, S:\n      - take x\n      - and y\n",
    ),
    (
        b"- A derived project acts on: a\n  b\nc\n  d\n",
        b"  - N, S:\n      a\n      b\n",
    ),
    (b"subject\n\nno field here\n", b"  - N: none\n"),
    (b"- A derived project acts on:\n\n", b"  - N, S: empty\n"),
    (
        b"- A derived project acts on:   \t\n  \n",
        b"  - N, S: empty\n",
    ),
    (
        b"- A derived project acts on: x\r\n  y\r\n",
        b"  - N, S:\n      x\n      y\n",
    ),
    (b" - A derived project acts on: x\n", b"  - N: none\n"),
    (
        b"- A derived project acts on: a\n- A derived project acts on: b\n",
        b"  - N, S:\n      a\n",
    ),
    (
        b"- A derived project acts on: a\n  b\n   \t \n  c\n",
        b"  - N, S:\n      a\n      b\n",
    ),
    (
        b"- A derived project acts on: a\x00b\n  \x00\n  c\n",
        b"  - N, S:\n      ab\n      \n      c\n",
    ),
    (b"- A derived project acts on:x\n", b"  - N, S:\n      x\n"),
    (
        b"- A derived project acts on: None.\n",
        b"  - N, S: None.\n",
    ),
    (
        b"- A derived project acts on: a\n  b",
        b"  - N, S:\n      a\n      b\n",
    ),
    (
        b"- A derived project acts on: a\n  \x0b\n  c\n",
        b"  - N, S:\n      a\n      \x0b\n      c\n",
    ),
    (
        b"- A derived project acts on:\n  one\n",
        b"  - N, S:\n      one\n",
    ),
    (
        b"- A derived project acts on: NOTHING\n",
        b"  - N, S: NOTHING\n",
    ),
    (b"- A derived project acts on: -\n", b"  - N, S: -\n"),
    (b"- A derived project acts on: -.\n", b"  - N, S: -.\n"),
    (
        b"- A derived project acts on: none..\n",
        b"  - N, S:\n      none..\n",
    ),
    (
        b"- A derived project acts on: nothing.\n",
        b"  - N, S: nothing.\n",
    ),
    (
        b"- A derived project acts on: none of it\n",
        b"  - N, S:\n      none of it\n",
    ),
    (b"- A derived project acts on:  none\n", b"  - N, S: none\n"),
    (
        b"- A derived project acts on: none \n",
        b"  - N, S:\n      none \n",
    ),
    (b"- A derived project acts on: \x00\n", b"  - N, S: empty\n"),
    (
        b"- A derived project acts on: none\r\n",
        b"  - N, S: none\n",
    ),
    (
        b"- A derived project acts on: one\n\n  two\n",
        b"  - N, S:\n      one\n",
    ),
    (b"- a derived project acts on: x\n", b"  - N: none\n"),
    (
        b"- A derived project acts on: x\n  y\n  \n",
        b"  - N, S:\n      x\n      y\n",
    ),
    (
        b"- A derived project acts on: \\\\n x\n",
        b"  - N, S:\n      \\\\n x\n",
    ),
    (
        b"- A derived project acts on: N\xc3\xb6ne\n",
        b"  - N, S:\n      N\xc3\xb6ne\n",
    ),
];

/// The field reads as the bash's `tr` and `awk` read it, and its lines stand as the bash writes
/// them: empty, one line that says none, or each line indented.
/// Verifies: API-sensors-ported-settings-read-inside
#[test]
fn the_field_and_its_lines_read_as_the_bash_reads_them() {
    const SOURCE: &[u8] = b"from its merge message, since its branch has no hand-off commit";
    for (message, want) in FIELDS {
        let want = want
            .split(|&b| b == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| {
                if line == b"  - N: none" {
                    b"  - N: its branch has no hand-off commit, and its merge message has no field \
                      'A derived project acts on'."
                        .to_vec()
                } else if let Some(rest) = line.strip_prefix(b"  - N, S") {
                    [&b"  - N, "[..], SOURCE, rest].concat()
                } else {
                    line.to_vec()
                }
            })
            .collect::<Vec<_>>();
        let got = entry(b"N", Found::Message(field(message)));
        assert_eq!(got, want, "{:?}", String::from_utf8_lossy(message));
    }
    // From the hand-off commit, the source says so.
    assert_eq!(
        entry(b"N", Found::HandOff(None)),
        [b"  - N: its hand-off commit has no field 'A derived project acts on'.".to_vec()]
    );
    assert_eq!(
        entry(b"N", Found::HandOff(Some(b"a\nb".to_vec()))),
        [
            b"  - N, from its hand-off commit:".to_vec(),
            b"      a".to_vec(),
            b"      b".to_vec()
        ]
    );
}

/// `--since` takes a tag, and an empty one reads as none; anything else is not the sensor's.
/// Verifies: API-sensors-ported-settings-read-inside
#[test]
fn since_takes_a_tag_and_nothing_else_is_read() {
    assert_eq!(parse(&[]), Some(None));
    assert_eq!(parse(&["--since", "v1"]), Some(Some("v1")));
    assert_eq!(parse(&["--since", ""]), Some(None));
    for args in [&["--since"][..], &["v1"], &["--since", "v1", "x"], &["--x"]] {
        assert_eq!(parse(args), None, "{args:?}");
    }
}

/// A repository that answers what a test gives it, and fails the test on any other question.
#[derive(Default)]
struct Fake {
    tags: Vec<&'static str>,
    order: Vec<Vec<u8>>,
    peeled: BTreeMap<String, String>,
    parents: BTreeMap<String, Vec<String>>,
    held: BTreeSet<String>,
    lists: BTreeMap<String, Vec<u8>>,
    merges: BTreeMap<String, Vec<String>>,
    logs: BTreeMap<(String, String), String>,
    branches: BTreeMap<String, Vec<String>>,
    unborn: bool,
}

impl Log for Fake {
    fn log(&mut self, commit: &str, format: &str) -> Result<Vec<u8>, Refusal> {
        let key = (commit.to_owned(), format.to_owned());
        Ok(self
            .logs
            .get(&key)
            .unwrap_or_else(|| panic!("{key:?}"))
            .as_bytes()
            .to_vec())
    }
}

impl Merges for Fake {
    fn merge_base(&mut self, _: &str, _: &str) -> Result<Option<String>, Refusal> {
        Ok(Some("b".to_owned()))
    }

    fn no_merges(&mut self, range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        Ok(self
            .branches
            .get(range)
            .unwrap_or_else(|| panic!("{range}"))
            .iter()
            .map(|c| c.as_bytes().to_vec())
            .collect())
    }
}

impl History for Fake {
    fn is_tag(&mut self, name: &str) -> Result<bool, Refusal> {
        Ok(self.tags.contains(&name))
    }

    fn tags(&mut self) -> Result<Vec<Vec<u8>>, Refusal> {
        Ok(self.order.clone())
    }

    fn merged_tags(&mut self) -> Result<Vec<Vec<u8>>, Refusal> {
        Ok(self
            .order
            .iter()
            .filter(|tag| {
                let tag = String::from_utf8_lossy(tag);
                self.peeled
                    .get(tag.as_ref())
                    .is_some_and(|commit| self.held.contains(commit))
            })
            .cloned()
            .collect())
    }

    fn peeled(&mut self, name: &str) -> Result<Option<String>, Refusal> {
        Ok(self.peeled.get(name).cloned())
    }

    fn parents(&mut self, commit: &str) -> Result<Vec<String>, Refusal> {
        Ok(self
            .parents
            .get(commit)
            .unwrap_or_else(|| panic!("the parents of {commit}"))
            .clone())
    }

    fn head_is_commit(&mut self) -> Result<bool, Refusal> {
        Ok(!self.unborn)
    }

    fn holds(&mut self, commit: &str) -> Result<bool, Refusal> {
        Ok(self.held.contains(commit))
    }

    fn list_at(&mut self, rev: &str) -> Result<Option<Vec<u8>>, Refusal> {
        Ok(self.lists.get(rev).cloned())
    }

    fn merges_since(&mut self, since: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        Ok(self
            .merges
            .get(since)
            .unwrap_or_else(|| panic!("{since}"))
            .iter()
            .map(|l| l.as_bytes().to_vec())
            .collect())
    }
}

impl Fake {
    /// The tag `name`, listed after those listed before it, on the commit `c-<name>`, which
    /// `HEAD` holds where `held` says so, of the parents given.
    fn tag(&mut self, name: &str, held: bool, parents: &[&str]) {
        let commit = format!("c-{name}");
        self.order.push(name.as_bytes().to_vec());
        self.peeled.insert(name.to_owned(), commit.clone());
        self.parents.insert(
            commit.clone(),
            parents.iter().map(|&p| p.to_owned()).collect(),
        );
        if held {
            self.held.insert(commit);
        }
    }

    /// The merge `m<n>` since the tag, of the subject and the message, whose branch's one commit
    /// `c<n>` is a hand-off commit with that message where one is given.
    fn merge(
        &mut self,
        since: &str,
        n: usize,
        subject: &str,
        message: &str,
        hand_off: Option<&str>,
    ) {
        let merge = format!("m{n}");
        let commit = format!("c{n}");
        self.merges
            .entry(since.to_owned())
            .or_default()
            .push(format!("{merge} {subject}"));
        self.logs
            .insert((merge.clone(), "%B".to_owned()), format!("{message}\n"));
        self.branches
            .insert(format!("{merge}^1..{merge}^2"), vec![commit.clone()]);
        let tree = if hand_off.is_some() { "abc\n" } else { "" };
        self.logs.insert(
            (commit.clone(), change::trailer_format("Reviewed-base")),
            String::new(),
        );
        self.logs.insert(
            (
                commit.clone(),
                "%(trailers:key=Reviewed-tree,valueonly)".to_owned(),
            ),
            tree.to_owned(),
        );
        if let Some(text) = hand_off {
            self.logs
                .insert((commit, "%B".to_owned()), format!("{text}\n"));
        }
    }
}

/// The report reads the merges since the tag given, else the newest tag `HEAD` holds, the field of
/// each from the hand-off commit of its branch, else from its merge message, and counts them; it
/// says so where there is no tag or no merge, and refuses a `--since` that names no tag.
/// Verifies: API-sensors-ported-settings-read-inside
#[test]
fn the_report_reads_each_merge_since_the_tag_from_its_hand_off_commit_or_its_message() {
    let mut fake = Fake {
        tags: vec!["v1", "v2"],
        ..Fake::default()
    };
    fake.tag("v2", true, &[]);
    fake.merge(
        "v2",
        1,
        "Merge pull request #1 from o/feat/a",
        "Merge\n\n- A derived project acts on: ignored",
        Some("docs: hand-off\n\n- A derived project acts on: none"),
    );
    fake.merge(
        "v2",
        2,
        "Merge branch 'b'",
        "Merge\n\n- A derived project acts on:\n  - run x",
        None,
    );
    fake.merge("v2", 3, "Merge c", "Merge c", None);
    fake.merge("v2", 4, "Merge d", "Merge d", Some("docs: hand-off"));
    let got = String::from_utf8(report(&mut fake, None).unwrap()).unwrap();
    assert_eq!(
        got,
        "Release notes sensor: what a derived project acts on, from the 4 merges listed since v2:\n\
         \x20 - #1 feat/a, from its hand-off commit: none\n\
         \x20 - Merge branch 'b', from its merge message, since its branch has no hand-off commit:\n\
         \x20     - run x\n\
         \x20 - Merge c: its branch has no hand-off commit, and its merge message has no field 'A \
         derived project acts on'.\n\
         \x20 - Merge d: its hand-off commit has no field 'A derived project acts on'.\n"
    );
    fake.merges.insert("v1".to_owned(), vec![]);
    assert_eq!(
        String::from_utf8(report(&mut fake, Some("v1")).unwrap()).unwrap(),
        "Release notes sensor: no merge since v1 — nothing to report.\n"
    );
    let refusal = report(&mut fake, Some("main")).unwrap_err();
    assert_eq!((refusal.sensor, refusal.reason), (SENSOR.name, "tag"));
    fake.order.clear();
    assert_eq!(
        String::from_utf8(report(&mut fake, None).unwrap()).unwrap(),
        "Release notes sensor: no tag v* is reachable from HEAD — nothing to report; --since \
         <tag> names one.\n"
    );
    let mut fake = Fake::default();
    fake.tag("v3", true, &[]);
    fake.merge("v3", 1, "one", "one", None);
    assert!(
        String::from_utf8(report(&mut fake, None).unwrap())
            .unwrap()
            .starts_with("Release notes sensor: what a derived project acts on, from the 1 merge listed since v3:\n"),
    );
}

/// The last release is the first tag of the order whose commit `HEAD` holds, or whose commit's one
/// parent it holds; a tag that peels to no commit is skipped, and a commit of no parent or of two
/// counts by itself alone; on an unborn `HEAD` none counts, and a tag whose name is no UTF-8 is
/// refused only where `HEAD` holds it. `--since` takes the tag given, and its commit for the sum.
/// Verifies: API-release-notes-sum-the-budget
#[test]
fn the_last_release_is_the_first_tag_held_or_whose_one_parent_is_held() {
    let mut fake = Fake {
        tags: vec!["v1"],
        ..Fake::default()
    };
    fake.order.push(b"v9".to_vec());
    fake.tag("v8", false, &["p", "q"]);
    fake.tag("v7", false, &[]);
    fake.tag("v6", false, &["gone"]);
    fake.tag("v5", false, &["p"]);
    fake.tag("v4", true, &["x"]);
    fake.held.insert("p".to_owned());
    for tag in ["v5", "v4"] {
        fake.merges.insert(tag.to_owned(), vec![]);
    }
    let since = |fake: &mut Fake| String::from_utf8(report(fake, None).unwrap()).unwrap();
    assert_eq!(
        since(&mut fake),
        "Release notes sensor: no merge since v5 — nothing to report.\n"
    );
    fake.order.retain(|tag| tag != b"v5");
    assert_eq!(
        since(&mut fake),
        "Release notes sensor: no merge since v4 — nothing to report.\n"
    );
    fake.lists.insert("HEAD".to_owned(), b"3 a\n".to_vec());
    fake.lists.insert("c-v4".to_owned(), b"1 a\n".to_vec());
    assert_eq!(
        since(&mut fake),
        "Release notes sensor: no merge since v4 — nothing to report.\n\
         Release notes sensor: the release sum of docs/budget.txt since v4 is +2 words, in 1 \
         line:\n  - a: +2, from 1 to 3\n"
    );
    fake.merges.insert("v1".to_owned(), vec![]);
    assert_eq!(
        String::from_utf8(report(&mut fake, Some("v1")).unwrap()).unwrap(),
        "Release notes sensor: no merge since v1 — nothing to report.\n",
        "a tag that peels to no commit has no sum"
    );
    fake.peeled.insert("v1".to_owned(), "c-v4".to_owned());
    assert!(
        String::from_utf8(report(&mut fake, Some("v1")).unwrap())
            .unwrap()
            .ends_with("since v1 is +2 words, in 1 line:\n  - a: +2, from 1 to 3\n")
    );
    fake.lists.remove("HEAD");
    assert_eq!(
        since(&mut fake),
        "Release notes sensor: no merge since v4 — nothing to report.\n",
        "no list at HEAD"
    );
    fake.order.retain(|tag| tag != b"v4");
    assert!(since(&mut fake).starts_with("Release notes sensor: no tag v* is reachable"));
    fake.order.insert(0, b"v1\xff".to_vec());
    assert!(
        since(&mut fake).starts_with("Release notes sensor: no tag v* is reachable"),
        "a tag of no UTF-8 that HEAD does not hold is skipped"
    );
    fake.peeled.insert(
        String::from_utf8_lossy(b"v1\xff").into_owned(),
        "p".to_owned(),
    );
    let refusal = report(&mut fake, None).unwrap_err();
    assert_eq!((refusal.sensor, refusal.reason), (SENSOR.name, "name"));
    fake.peeled
        .remove(String::from_utf8_lossy(b"v1\xff").as_ref());
    fake.order.push(b"v5".to_vec());
    fake.merges.insert("v5".to_owned(), vec![]);
    assert!(since(&mut fake).starts_with("Release notes sensor: no merge since v5"));
    fake.unborn = true;
    assert!(
        since(&mut fake).starts_with("Release notes sensor: no tag v* is reachable"),
        "no tag counts on an unborn HEAD"
    );
}

/// The release sum of two lists given as values: an item counts by its first entry at either
/// commit, a malformed line at the tag names no item, a line with a NUL byte or a count beyond a
/// `u64` is malformed, its NUL bytes dropped in the print, a fall subtracts nothing, and the sum
/// holds what no `u64` holds.
/// Verifies: API-release-notes-sum-the-budget
#[test]
fn the_release_sum_counts_each_rise_by_the_first_entry_of_its_item() {
    let sum = |old: Option<&[u8]>, new: &[u8]| String::from_utf8(sum("v1", old, new)).unwrap();
    let old: &[u8] = b"# c\n\n10 a\n4 a\n10 b\n10 c\n  2 d\n99999999999999999999 e\n3 f\x00\n5 g\n";
    let new: &[u8] = b"12 a\n20 a\n7 b\n10 c\n5 d\n1 e\n9 f\x00\n6 f\n007 g\n0 h\n\
                       18446744073709551616 i\nx\x00y z\n";
    assert_eq!(
        sum(Some(old), new),
        "Release notes sensor: the release sum of docs/budget.txt since v1 is +16 words, in 6 \
         lines:\n  - a: +2, from 10 to 12\n  - d: +5, entered\n  - e: +1, entered\n  - f: +6, \
         entered\n  - g: +2, from 5 to 7\n  - h: +0, entered\n\
         \x20 - line 7 of docs/budget.txt is malformed and not counted: 9 f\n\
         \x20 - line 11 of docs/budget.txt is malformed and not counted: 18446744073709551616 i\n\
         \x20 - line 12 of docs/budget.txt is malformed and not counted: xy z\n"
    );
    assert_eq!(
        sum(Some(b"5 a\n5 b\n"), b"4 a\n5 b\n"),
        "Release notes sensor: no line of docs/budget.txt rose or entered since v1.\n"
    );
    assert_eq!(
        sum(None, b"1 a\n"),
        "Release notes sensor: the release sum of docs/budget.txt since v1 is +1 word, in 1 \
         line:\n  - a: +1, entered\n"
    );
    let max = u64::MAX;
    assert_eq!(
        sum(None, format!("{max} a\n{max} b\n").as_bytes()),
        format!(
            "Release notes sensor: the release sum of docs/budget.txt since v1 is +{} words, in 2 \
             lines:\n  - a: +{max}, entered\n  - b: +{max}, entered\n",
            2 * u128::from(max)
        )
    );
}
