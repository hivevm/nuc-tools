//! The change a sensor reads, as `resolve_change` of the template's `scripts/lib/git.sh` resolves
//! it from the base and the head it was given. The shell asks git; how the arguments read, what a
//! sensor reports where there is nothing to compare, and what it refuses, stand here. So do the
//! hand-off commit of a range and the name of a merge, as `find_handoff` and `merge_name` of that
//! library give them from v0.13.1 on: review-binding finds the hand-off commit, and work-measures
//! and release-notes find the one of each merge's branch and name the merge.

use super::Refusal;

/// The base given, none where it is empty or zeros, as a push event reports for a new branch.
pub fn given_base(base: Option<&str>) -> Option<&str> {
    base.filter(|base| !base.is_empty() && !base.bytes().all(|b| b == b'0'))
}

/// The head given, `HEAD` where none is.
pub fn given_head(head: Option<&str>) -> &str {
    head.filter(|head| !head.is_empty()).unwrap_or("HEAD")
}

/// The change as the arguments give it, before git is asked: the base, none where it is to be
/// main's merge base; the head; and whether the change ends in the working tree, `CHANGE_WORKTREE`,
/// which it does where no head is given, the head then `HEAD`.
#[derive(Debug, PartialEq, Eq)]
pub struct Given<'a> {
    pub base: Option<&'a str>,
    pub head: &'a str,
    pub worktree: bool,
}

/// The change as `resolve_change <name> <base> [head]` reads its arguments.
pub fn given<'a>(base: Option<&'a str>, head: Option<&'a str>) -> Given<'a> {
    Given {
        base: given_base(base),
        head: given_head(head),
        worktree: head.is_none_or(str::is_empty),
    }
}

/// The report where no base was given and there is no main to compare with.
pub fn nothing_to_compare(label: &str) -> Vec<u8> {
    format!("{label}: nothing to compare — no base given and no main to compare with.\n")
        .into_bytes()
}

/// The refusal of a base or head that does not resolve to a commit, where the bash exits 2.
pub fn unresolved(sensor: &'static str, reference: &str) -> Refusal {
    Refusal {
        sensor,
        reason: "ref",
        message: format!("'{reference}' does not resolve to a commit"),
    }
}

/// The format of `git log -1 --format=<format>` that prints the values of the trailer `key`, one a
/// line, as `find_handoff` and the sensors that read a hand-off commit ask it.
pub fn trailer_format(key: &str) -> String {
    format!("%(trailers:key={key},valueonly,separator=%x0A)")
}

/// The first value of a trailer as the bash reads it from git's output: its first line, as
/// `sed -n '1{s/[[:space:]`]//g;p;}'` cuts it, without its spaces and backticks, then as a command
/// substitution gives it, each NUL byte dropped.
pub fn first_value(output: &[u8]) -> Vec<u8> {
    let Some(line) = crate::bash::sed_lines(output).next() else {
        return Vec::new();
    };
    line.iter()
        .copied()
        .filter(|&b| !crate::bash::is_space(b) && b != b'`' && b != 0)
        .collect()
}

/// The hand-off commit of a range and the newest one passed over, as `find_handoff <base> <head>`
/// of the template's `scripts/lib/git.sh` finds them from v0.13.1 on.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HandOff {
    /// The newest commit with a `Reviewed-tree:` or `Reviewed-base:` trailer whose `Reviewed-base:`
    /// is the merge base, or no hash.
    pub commit: Option<String>,
    /// The newest such commit whose `Reviewed-base:` names another hash, newer than the hand-off.
    pub passed_over: Option<String>,
}

/// What the finder of the hand-off commit asks git, which only the shell answers
/// (API-sensors-ported-while-git-only). [`Merges`] extends it.
pub trait Log {
    /// `git log -1 --format=<format> <commit>`, as git writes it.
    fn log(&mut self, commit: &str, format: &str) -> Result<Vec<u8>, Refusal>;
}

/// The hand-off commit among `commits`, the lines of `git rev-list --no-merges <base>..<head>`,
/// newest first, held to `merge`, what `git merge-base <head> <base>` writes, empty where it finds
/// none, as `find_handoff` finds it. It asks `repo` for each commit in turn, as `find_handoff` asks
/// `git log -1 --format=<format> <commit>`, and stops at the hand-off: through a trait, since each
/// question waits on the answer before it (API-sensors-ported-while-git-only).
pub fn find_handoff(
    merge: &str,
    commits: &[Vec<u8>],
    repo: &mut dyn Log,
) -> Result<HandOff, Refusal> {
    let mut found = HandOff::default();
    for commit in commits {
        let commit = String::from_utf8_lossy(commit).into_owned();
        let at = first_value(&repo.log(&commit, &trailer_format("Reviewed-base"))?);
        let tree = repo.log(&commit, "%(trailers:key=Reviewed-tree,valueonly)")?;
        // A command substitution drops NUL bytes and the newlines that end it.
        if at.is_empty() && tree.iter().all(|&b| b == b'\n' || b == 0) {
            continue;
        }
        let at = at.to_ascii_lowercase();
        let hash =
            (7..=40).contains(&at.len()) && at.iter().all(|b| b"0123456789abcdef".contains(b));
        if hash && !merge.as_bytes().starts_with(&at) {
            found.passed_over.get_or_insert(commit);
            continue;
        }
        found.commit = Some(commit);
        return Ok(found);
    }
    Ok(found)
}

/// What the finder of the hand-off commit of a range asks git beside [`Log`], which only the shell
/// answers (API-sensors-ported-while-git-only). `review_binding::Repo`, `work_measures::History`,
/// and `release_notes::History` extend it.
pub trait Merges: Log {
    /// The commit `git merge-base <one> <other>` writes, none where it exits 1, finding none.
    fn merge_base(&mut self, one: &str, other: &str) -> Result<Option<String>, Refusal>;
    /// The lines of `git rev-list --no-merges <range>`.
    fn no_merges(&mut self, range: &str) -> Result<Vec<Vec<u8>>, Refusal>;
}

/// The hand-off commit of `<base>..<head>` and the merge base it is held to, empty where git finds
/// none, as `find_handoff <base> <head>` asks git: `git merge-base <head> <base>`, then
/// `git rev-list --no-merges <base>..<head>`, then each commit's trailers.
pub fn handoff(
    repo: &mut dyn Merges,
    base: &str,
    head: &str,
) -> Result<(String, HandOff), Refusal> {
    let merge = repo.merge_base(head, base)?.unwrap_or_default();
    let commits = repo.no_merges(&format!("{base}..{head}"))?;
    let found = find_handoff(&merge, &commits, repo)?;
    Ok((merge, found))
}

/// The hand-off commit of the branch the merge merged, as `find_handoff "$merge^1" "$merge^2"`
/// finds it: none where it finds none, whatever it passed over.
pub fn merged_handoff(repo: &mut dyn Merges, merge: &str) -> Result<Option<String>, Refusal> {
    let (_, found) = handoff(repo, &format!("{merge}^1"), &format!("{merge}^2"))?;
    Ok(found.commit)
}

/// A line of `git log --format='%H %s'` as the sensors that read the merges split it: the hash,
/// `${entry%% *}`, and the subject, `${entry#* }`. A line with a NUL byte, which bash would cut
/// there, is not decided.
pub fn merge_entry(sensor: &'static str, line: &[u8]) -> Result<(String, Vec<u8>), Refusal> {
    let refused = || Refusal {
        sensor,
        reason: "git",
        message: format!(
            "git log wrote the merge '{}', which nuc does not read as the bash does",
            String::from_utf8_lossy(line)
        ),
    };
    if line.contains(&0) {
        return Err(refused());
    }
    let at = line.iter().position(|&b| b == b' ').ok_or_else(refused)?;
    let hash = std::str::from_utf8(&line[..at]).map_err(|_| refused())?;
    Ok((hash.to_owned(), line[at + 1..].to_vec()))
}

/// How a sensor names a merge by its subject, as `$(merge_name <subject>)` of the template's
/// `scripts/lib/git.sh` gives it from v0.13.1 on: `#<n> <branch>` where the subject is GitHub's,
/// `Merge pull request #<n> from <owner>/<branch>`, else the subject itself, which bash's `echo`
/// prints as nothing where it reads as its options alone, such as `-n`.
pub fn merge_name(subject: &[u8]) -> Vec<u8> {
    static GITHUB: std::sync::OnceLock<regex::bytes::Regex> = std::sync::OnceLock::new();
    let github = GITHUB.get_or_init(|| {
        regex::bytes::Regex::new(r"(?s-u)^Merge pull request #([0-9]+) from [^/]+/(.+)$")
            .expect("a valid pattern")
    });
    if let Some(caps) = github.captures(subject) {
        let mut out = b"#".to_vec();
        out.extend_from_slice(&caps[1]);
        out.push(b' ');
        out.extend_from_slice(&caps[2]);
        return crate::bash::substituted(&out).to_vec();
    }
    let options =
        subject.len() > 1 && subject[0] == b'-' && subject[1..].iter().all(|b| b"neE".contains(b));
    if options {
        return Vec::new();
    }
    crate::bash::substituted(subject).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A case of the finder: its name; the merge base; each commit of the range, newest first, with
    /// what git writes for its `Reviewed-base:` and its `Reviewed-tree:` trailers in the formats
    /// `find_handoff` asks; and the hand-off and the commit passed over that `find_handoff` finds.
    type Case<'a> = (
        &'a str,
        &'a str,
        &'a [(&'a str, &'a str, &'a str)],
        Option<&'a str>,
        Option<&'a str>,
    );

    /// The commits of a case, which answer the finder in the formats `find_handoff` asks, and
    /// the commits asked, in order.
    struct Fake<'a> {
        commits: &'a [(&'a str, &'a str, &'a str)],
        asked: Vec<String>,
    }

    impl Log for Fake<'_> {
        fn log(&mut self, commit: &str, format: &str) -> Result<Vec<u8>, Refusal> {
            self.asked.push(commit.to_owned());
            let (_, base, tree) = self
                .commits
                .iter()
                .find(|c| c.0 == commit)
                .expect("a commit of the range");
            Ok(match format {
                "%(trailers:key=Reviewed-base,valueonly,separator=%x0A)" => base,
                "%(trailers:key=Reviewed-tree,valueonly)" => tree,
                other => panic!("the format {other}"),
            }
            .as_bytes()
            .to_vec())
        }
    }

    /// The finder on a case, its answers checked against the formats `find_handoff` asks.
    fn found(merge: &str, commits: &[(&str, &str, &str)]) -> (HandOff, Vec<String>) {
        let list: Vec<Vec<u8>> = commits.iter().map(|c| c.0.as_bytes().to_vec()).collect();
        let mut fake = Fake {
            commits,
            asked: Vec::new(),
        };
        let found = find_handoff(merge, &list, &mut fake).expect("found");
        (found, fake.asked)
    }

    fn check(cases: &[Case]) {
        for (name, merge, commits, commit, passed_over) in cases {
            let (found, _) = found(merge, commits);
            assert_eq!(
                found,
                HandOff {
                    commit: commit.map(str::to_owned),
                    passed_over: passed_over.map(str::to_owned),
                },
                "{name}"
            );
        }
    }

    /// The cases of the sensor's self-test of v0.13.1, as git wrote what `find_handoff` reads there
    /// and as it found the hand-off, its hashes replaced and the cases alike kept once.
    const SELF_TEST: &[Case] = &[
        (
            "a branch without commits has nothing to read",
            "1111111111111111111111111111111111111111",
            &[],
            None,
            None,
        ),
        (
            "commits without a hand-off are bound only by one, and the option is named",
            "1111111111111111111111111111111111111111",
            &[("c0", "\n", "\n"), ("c1", "\n", "\n")],
            None,
            None,
        ),
        (
            "one commit is counted as one",
            "1111111111111111111111111111111111111111",
            &[("c0", "\n", "\n")],
            None,
            None,
        ),
        (
            "the pull request's head is read, not the synthetic merge",
            "1111111111111111111111111111111111111111",
            &[
                (
                    "c0",
                    "1111111111111111111111111111111111111111\n",
                    "2222222222222222222222222222222222222222\n\n",
                ),
                ("c1", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a hand-off commit at the head binds the review without a description",
            "3333333333333333333333333333333333333333",
            &[
                (
                    "c0",
                    "3333333333333333333333333333333333333333\n",
                    "4444444444444444444444444444444444444444\n\n",
                ),
                ("c1", "\n", "\n"),
                ("c2", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a fold that keeps the tree and the base keeps the review",
            "3333333333333333333333333333333333333333",
            &[
                (
                    "c0",
                    "3333333333333333333333333333333333333333\n",
                    "4444444444444444444444444444444444444444\n\n",
                ),
                ("c1", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "fixes between the review and the hand-off commit are listed",
            "3333333333333333333333333333333333333333",
            &[
                (
                    "c0",
                    "3333333333333333333333333333333333333333\n",
                    "2222222222222222222222222222222222222222\n\n",
                ),
                ("c1", "\n", "\n"),
                ("c2", "\n", "\n"),
                ("c3", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a commit after the hand-off commit is listed",
            "3333333333333333333333333333333333333333",
            &[
                ("c0", "\n", "\n"),
                (
                    "c1",
                    "3333333333333333333333333333333333333333\n",
                    "2222222222222222222222222222222222222222\n\n",
                ),
                ("c2", "\n", "\n"),
            ],
            Some("c1"),
            None,
        ),
        (
            "a rebase onto a newer main needs a review of the whole branch",
            "5555555555555555555555555555555555555555",
            &[
                (
                    "c0",
                    "3333333333333333333333333333333333333333\n",
                    "2222222222222222222222222222222222222222\n\n",
                ),
                ("c1", "\n", "\n"),
            ],
            None,
            Some("c0"),
        ),
        (
            "a hand-off commit without its Reviewed-tree trailer names it",
            "3333333333333333333333333333333333333333",
            &[
                ("c0", "3333333333333333333333333333333333333333\n", "\n"),
                ("c1", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a hand-off commit without its Reviewed-base trailer names it",
            "6666666666666666666666666666666666666666",
            &[
                ("c0", "\n", "2222222222222222222222222222222222222222\n\n"),
                ("c1", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a hand-off commit that changes files binds nothing",
            "6666666666666666666666666666666666666666",
            &[
                (
                    "c0",
                    "6666666666666666666666666666666666666666\n",
                    "2222222222222222222222222222222222222222\n\n",
                ),
                ("c1", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "on a feat/ branch the newest hand-off commit is read",
            "6666666666666666666666666666666666666666",
            &[
                (
                    "c0",
                    "6666666666666666666666666666666666666666\n",
                    "4444444444444444444444444444444444444444\n\n",
                ),
                ("c1", "\n", "\n"),
                (
                    "c2",
                    "6666666666666666666666666666666666666666\n",
                    "2222222222222222222222222222222222222222\n\n",
                ),
                ("c3", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a ticket's hand-off is no hand-off of the feat/ branch",
            "6666666666666666666666666666666666666666",
            &[
                (
                    "c0",
                    "7777777777777777777777777777777777777777\n",
                    "8888888888888888888888888888888888888888\n\n",
                ),
                ("c1", "\n", "\n"),
                ("c2", "\n", "\n"),
            ],
            None,
            Some("c0"),
        ),
        (
            "a ticket's hand-off binds its pull request into the feat/ branch",
            "7777777777777777777777777777777777777777",
            &[
                (
                    "c0",
                    "7777777777777777777777777777777777777777\n",
                    "8888888888888888888888888888888888888888\n\n",
                ),
                ("c1", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "the feat/ branch's own hand-off binds it into main",
            "6666666666666666666666666666666666666666",
            &[
                (
                    "c0",
                    "6666666666666666666666666666666666666666\n",
                    "8888888888888888888888888888888888888888\n\n",
                ),
                (
                    "c1",
                    "7777777777777777777777777777777777777777\n",
                    "8888888888888888888888888888888888888888\n\n",
                ),
                ("c2", "\n", "\n"),
                ("c3", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a trailer naming a tree the branch lacks binds nothing",
            "9999999999999999999999999999999999999999",
            &[
                (
                    "c0",
                    "9999999999999999999999999999999999999999\n",
                    "0123456789abcdef0123456789abcdef01234567\n\n",
                ),
                ("c1", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a trailer value in backticks binds",
            "9999999999999999999999999999999999999999",
            &[
                (
                    "c0",
                    "9999999999999999999999999999999999999999\n",
                    "`2222222222222222222222222222222222222222`\n\n",
                ),
                ("c1", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a merge on the branch is a finding",
            "9999999999999999999999999999999999999999",
            &[("c0", "\n", "\n"), ("c1", "\n", "\n")],
            None,
            None,
        ),
        (
            "a hand-off commit at the head leaves the merge listed",
            "9999999999999999999999999999999999999999",
            &[
                (
                    "c0",
                    "9999999999999999999999999999999999999999\n",
                    "4444444444444444444444444444444444444444\n\n",
                ),
                ("c1", "\n", "\n"),
                ("c2", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
        (
            "a commit changing ADR text and code is listed",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            &[("c0", "\n", "\n")],
            None,
            None,
        ),
        (
            "ADRs and their implementation in commits apart are not listed",
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            &[("c0", "\n", "\n"), ("c1", "\n", "\n")],
            None,
            None,
        ),
        (
            "the flip to accepted, its date, and the index row landing with the implementation are not listed",
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            &[("c0", "\n", "\n")],
            None,
            None,
        ),
        (
            "a hand-off commit at the head still lists the mixed commit",
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            &[
                (
                    "c0",
                    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n",
                    "cccccccccccccccccccccccccccccccccccccccc\n\n",
                ),
                ("c1", "\n", "\n"),
            ],
            Some("c0"),
            None,
        ),
    ];

    /// The commit `find_handoff` of v0.13.1 finds in each case of the sensor's self-test of
    /// v0.13.1, on what git wrote there, its hashes replaced and the cases alike kept once.
    /// Verifies: API-sensors-ported-while-git-only
    #[test]
    fn the_finder_finds_the_commit_find_handoff_finds_in_each_case_of_the_self_test() {
        check(SELF_TEST);
    }

    /// The merge base of the cases of [`EDGES`].
    const MERGE: &str = "abcdef1234567890abcdef1234567890abcdef12";

    /// The cases the self-test never makes git write, with the hand-off `find_handoff` of v0.13.1
    /// finds, run on what each case answers.
    const EDGES: &[Case] = &[
        (
            "upper case base",
            MERGE,
            &[("c0", "ABCDEF1234567890ABCDEF1234567890ABCDEF12\n", "")],
            Some("c0"),
            None,
        ),
        (
            "backticks and spaces",
            MERGE,
            &[("c0", "` abcdef 1 `\n", "")],
            Some("c0"),
            None,
        ),
        (
            "base on the second line only",
            MERGE,
            &[("c0", "\nabcdef1\n", ""), ("c1", "\n1111111\n", "t\n\n")],
            Some("c1"),
            None,
        ),
        (
            "six digits",
            MERGE,
            &[("c0", "111111\n", "")],
            Some("c0"),
            None,
        ),
        (
            "forty-one digits",
            MERGE,
            &[("c0", "abcdef1234567890abcdef1234567890abcdef123\n", "")],
            Some("c0"),
            None,
        ),
        (
            "passed over twice",
            MERGE,
            &[("c0", "1111111\n", ""), ("c1", "2222222\n", "")],
            None,
            Some("c0"),
        ),
        (
            "the newest passed over is named",
            MERGE,
            &[
                ("c0", "1111111\n", ""),
                ("c1", "2222222\n", ""),
                ("c2", "abcdef1\n", ""),
            ],
            Some("c2"),
            Some("c0"),
        ),
        (
            "empty values",
            MERGE,
            &[("c0", "\n", "\n\n"), ("c1", " \t\n", "")],
            None,
            None,
        ),
        (
            "nul bytes",
            MERGE,
            &[("c0", "", "\0\n"), ("c1", "abc\0def1\n", "")],
            Some("c1"),
            None,
        ),
        (
            "carriage return",
            MERGE,
            &[("c0", "abcdef1\r\n", "")],
            Some("c0"),
            None,
        ),
        (
            "no merge base, a hash",
            "",
            &[("c0", "abcdef1\n", "")],
            None,
            Some("c0"),
        ),
        (
            "no merge base, no hash",
            "",
            &[("c0", "none\n", "")],
            Some("c0"),
            None,
        ),
        (
            "not hex",
            MERGE,
            &[("c0", "gbcdef1\n", "")],
            Some("c0"),
            None,
        ),
        (
            "tree alone",
            MERGE,
            &[("c0", "", "1111111\n\n")],
            Some("c0"),
            None,
        ),
        (
            "a base not at the start of the merge",
            MERGE,
            &[("c0", "bcdef12\n", "")],
            None,
            Some("c0"),
        ),
    ];

    /// The commit `find_handoff` of v0.13.1 finds where git writes what the self-test never makes
    /// it write: a base in any case, cut to its first line without spaces, backticks, and NUL
    /// bytes; a base of fewer or more digits than a hash, or of no hex digits, as no hash; values
    /// that are blanks alone as none; and no merge base, which every hash misses.
    /// Verifies: API-sensors-ported-while-git-only
    #[test]
    fn the_finder_reads_each_trailer_as_find_handoff_reads_it() {
        check(EDGES);
    }

    /// The finder asks no commit after the hand-off, as `find_handoff` returns there.
    #[test]
    fn the_finder_stops_at_the_hand_off() {
        let (_, asked) = found(
            "abcdef1",
            &[
                ("c0", "\n", "\n"),
                ("c1", "abcdef1\n", ""),
                ("c2", "abcdef1\n", ""),
            ],
        );
        assert_eq!(asked, ["c0", "c0", "c1", "c1"]);
    }

    /// The branch of a merge: the merge base `find_handoff "$merge^1" "$merge^2"` asks of the two
    /// parents, the newest first, and the commits of the range, as [`Fake`] answers their trailers.
    struct Branch<'a> {
        fake: Fake<'a>,
        base: Option<&'a str>,
        asked: Vec<String>,
    }

    impl Log for Branch<'_> {
        fn log(&mut self, commit: &str, format: &str) -> Result<Vec<u8>, Refusal> {
            self.fake.log(commit, format)
        }
    }

    impl Merges for Branch<'_> {
        fn merge_base(&mut self, one: &str, other: &str) -> Result<Option<String>, Refusal> {
            self.asked.push(format!("merge-base {one} {other}"));
            Ok(self.base.map(str::to_owned))
        }

        fn no_merges(&mut self, range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
            self.asked.push(format!("rev-list {range}"));
            Ok(self
                .fake
                .commits
                .iter()
                .map(|c| c.0.as_bytes().to_vec())
                .collect())
        }
    }

    /// The hand-off commit of a merge's branch is the one `find_handoff` finds in
    /// `<merge>^1..<merge>^2`, held to the merge base of the parents; one it passes over is none,
    /// and where the parents have no merge base, as for a merge of an unrelated history, every
    /// hand-off that names a hash is passed over and one that names none binds.
    /// Verifies: API-sensors-ported-while-git-only
    #[test]
    fn a_merge_s_hand_off_is_found_in_its_branch_and_one_passed_over_is_none() {
        type Case<'a> = (
            Option<&'a str>,
            &'a [(&'a str, &'a str, &'a str)],
            Option<&'a str>,
        );
        let cases: [Case; 5] = [
            (
                Some("abcdef1"),
                &[("c0", "1234567\n", "t\n"), ("c1", "abcdef1\n", "")],
                Some("c1"),
            ),
            (Some("abcdef1"), &[("c0", "1234567\n", "t\n")], None),
            (Some("abcdef1"), &[("c0", "", "")], None),
            (None, &[("c0", "abcdef1\n", "t\n")], None),
            (
                None,
                &[("c0", "abcdef1\n", ""), ("c1", "main\n", "")],
                Some("c1"),
            ),
        ];
        for (base, commits, want) in cases {
            let mut branch = Branch {
                fake: Fake {
                    commits,
                    asked: Vec::new(),
                },
                base,
                asked: Vec::new(),
            };
            let found = merged_handoff(&mut branch, "m").expect("found");
            assert_eq!(found.as_deref(), want, "{base:?} {commits:?}");
            assert_eq!(branch.asked, ["merge-base m^2 m^1", "rev-list m^1..m^2"]);
        }
    }

    /// A line of the merges splits at its first space, as `${entry%% *}` and `${entry#* }` split
    /// it; one with a NUL byte, which bash would cut there, or with no space, which git's
    /// `%H %s` never writes, is not decided.
    /// Verifies: API-sensors-ported-while-git-only
    #[test]
    fn a_merge_s_line_splits_at_its_first_space_and_an_odd_one_is_not_decided() {
        assert_eq!(
            merge_entry("s", b"abc Merge a b").unwrap(),
            ("abc".to_owned(), b"Merge a b".to_vec())
        );
        assert_eq!(
            merge_entry("s", b"abc ").unwrap(),
            ("abc".to_owned(), Vec::new())
        );
        for line in [&b"abc Merge\0 x"[..], b"abc", b"\xff\xfe x"] {
            let refusal = merge_entry("s", line).unwrap_err();
            assert_eq!((refusal.sensor, refusal.reason), ("s", "git"), "{line:?}");
        }
    }

    /// A merge's name as `$(merge_name <subject>)` of v0.13.1 gives it.
    /// Verifies: API-sensors-ported-while-git-only
    #[test]
    fn a_merge_is_named_as_merge_name_names_it() {
        for (subject, name) in [
            ("Merge pull request #12 from owner/feat/x", "#12 feat/x"),
            ("Merge pull request #012 from o/b", "#012 b"),
            ("Merge pull request #7 from a b/c d", "#7 c d"),
            (
                "Merge pull request #12 from /b",
                "Merge pull request #12 from /b",
            ),
            (
                "Merge pull request #12 from o/",
                "Merge pull request #12 from o/",
            ),
            (
                "Merge pull request # from o/b",
                "Merge pull request # from o/b",
            ),
            (
                "merge pull request #7 from o/b",
                "merge pull request #7 from o/b",
            ),
            ("Merge branch 'main'", "Merge branch 'main'"),
            ("-n", ""),
            ("-e", ""),
            ("-E", ""),
            ("-neE", ""),
            ("-", "-"),
            ("--", "--"),
            ("-nx", "-nx"),
            ("-n ", "-n "),
            ("Merge topic\n", "Merge topic"),
            ("Merge pull request #3 from o/b\n\n", "#3 b"),
            ("\n", ""),
        ] {
            assert_eq!(merge_name(subject.as_bytes()), name.as_bytes(), "{subject}");
        }
    }

    /// A trailer's first value as the bash's sed and command substitution give it.
    #[test]
    fn a_trailer_s_first_value_is_its_first_line_without_blanks_and_backticks() {
        assert_eq!(first_value(b""), b"");
        assert_eq!(first_value(b"\n"), b"");
        assert_eq!(first_value(b" `a b`\t\r\x0b\x0c\nc\n"), b"ab");
        assert_eq!(first_value(b"a\0b"), b"ab");
        assert_eq!(
            trailer_format("Reviewed-tree"),
            "%(trailers:key=Reviewed-tree,valueonly,separator=%x0A)"
        );
    }

    #[test]
    fn zeros_and_nothing_are_no_base_and_the_head_defaults_to_head() {
        assert_eq!(given_base(Some("0000000")), None);
        assert_eq!(given_base(Some("")), None);
        assert_eq!(given_base(None), None);
        assert_eq!(given_base(Some("0a")), Some("0a"));
        assert_eq!(given_head(None), "HEAD");
        assert_eq!(given_head(Some("x")), "x");
    }

    #[test]
    fn each_form_of_the_arguments_reads_as_resolve_change_reads_it() {
        let given = |base, head, want_base, want_head, worktree| {
            assert_eq!(
                super::given(base, head),
                Given {
                    base: want_base,
                    head: want_head,
                    worktree
                },
                "{base:?} {head:?}"
            );
        };
        // No argument: main's merge base with HEAD, up to the working tree.
        given(None, None, None, "HEAD", true);
        // An empty base and head count as none, as `[[ -n ]]` reads them.
        given(Some(""), Some(""), None, "HEAD", true);
        // A base alone: from the base up to the working tree.
        given(Some("main"), None, Some("main"), "HEAD", true);
        // A base of zeros, as a push event names a new branch: main's merge base with the head.
        given(Some("000"), Some("feature"), None, "feature", false);
        // A base and a head: the commits, the working tree left out, even where the head is HEAD.
        given(Some("main"), Some("HEAD"), Some("main"), "HEAD", false);
        given(Some("a"), Some("b"), Some("a"), "b", false);
    }
}
