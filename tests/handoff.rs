//! The measures of a hand-off end to end: the record `nuc gate` writes of a run that passed, and
//! the refusal of `tokens -` by `nuc branch ready` where the harness's transcripts hold requests
//! of the branch, on transcripts in a directory of the test's own. Verifies:
//! API-branch-handoff-fills-measures

mod support;

use std::fs;
use std::path::PathBuf;
use std::process::{self, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use support::gate::gate_fixture;
use support::{Fixture, stderr};

fn code(output: &Output) -> Option<i32> {
    output.status.code()
}

/// A directory of transcripts, outside every repository, removed with the test.
struct Transcripts {
    dir: PathBuf,
}

impl Transcripts {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir()
            .join("nuc-tests")
            .join(format!("{name}-handoff-{}-{n}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the transcripts' directory is created");
        Self { dir }
    }

    fn write(&self, name: &str, lines: &[String]) -> &Self {
        fs::write(self.dir.join(name), lines.join("\n") + "\n").expect("the transcript is written");
        self
    }

    fn path(&self) -> &str {
        self.dir.to_str().expect("a UTF-8 path")
    }
}

impl Drop for Transcripts {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// A line of a request on `branch`, as Claude Code writes one.
fn request(id: &str, branch: &str) -> String {
    format!(
        r#"{{"type":"assistant","requestId":"{id}","gitBranch":"{branch}","message":{{"model":"m","content":[],"usage":{{"input_tokens":10,"cache_read_input_tokens":200,"cache_creation_input_tokens":5,"output_tokens":3}}}}}}"#
    )
}

/// A hand-off commit at the head whose Measures line ends in `tokens -`.
fn hand_off(checkout: &Fixture) {
    let rev = |rev: &str| {
        String::from_utf8(checkout.git(&["rev-parse", rev]).stdout)
            .expect("UTF-8")
            .trim()
            .to_owned()
    };
    let message = format!(
        "docs(handoff): the work\n\n## Proof\n\n- Measures: checks 12 s | review rounds 2 | \
         repeats 1 | tokens -\n\nReviewed-tree: {}\nReviewed-base: {}",
        rev("HEAD^{tree}"),
        rev("HEAD~1")
    );
    checkout.git(&["commit", "-q", "--allow-empty", "-m", &message]);
}

fn ready(checkout: &Fixture, transcripts: &Transcripts) -> Output {
    checkout.nuc(&["branch", "ready", "--transcripts", transcripts.path()])
}

/// `tokens -` is refused with `[branch/ready:tokens]` where the transcripts hold a request of the
/// branch, and nothing moves (§6).
#[test]
fn ready_refuses_tokens_dash_where_the_branch_has_transcripts() {
    let diverged = support::branch::Diverged::new("ready-tokens", support::branch::RELEASE, false);
    hand_off(&diverged.checkout);
    let head = diverged.checkout.git(&["rev-parse", "HEAD"]).stdout;
    let transcripts = Transcripts::new("ready-tokens");
    transcripts.write("s.jsonl", &[request("r1", "feat/work")]);
    let output = ready(&diverged.checkout, &transcripts);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).ends_with(" [branch/ready:tokens]\n"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("'tokens -'"),
        "{}",
        stderr(&output)
    );
    assert_eq!(diverged.checkout.git(&["rev-parse", "HEAD"]).stdout, head);
}

/// Where the transcripts hold no request of the branch, or one cannot be read, or the directory is
/// not there, `tokens -` stands as before (§6).
#[test]
fn ready_accepts_tokens_dash_where_no_transcript_of_the_branch_can_be_read() {
    for case in ["other branch", "unreadable", "no directory"] {
        let diverged =
            support::branch::Diverged::new("ready-no-tokens", support::branch::RELEASE, false);
        hand_off(&diverged.checkout);
        let transcripts = Transcripts::new("ready-no-tokens");
        match case {
            "other branch" => {
                transcripts.write("s.jsonl", &[request("r1", "feat/other")]);
            }
            "unreadable" => {
                transcripts.write("s.jsonl", &[request("r1", "feat/work"), "{".to_owned()]);
            }
            _ => fs::remove_dir_all(&transcripts.dir).expect("the directory is removed"),
        }
        let output = ready(&diverged.checkout, &transcripts);
        assert_eq!(code(&output), Some(0), "{case}: {}", stderr(&output));
    }
}

/// The record of the last run under the worktree's git directory, none where there is none.
fn record(fixture: &Fixture) -> Option<String> {
    fs::read_to_string(fixture.root().join(".git/nuc/gate-last")).ok()
}

/// A run that passes on a clean tree records the head's tree and its seconds; one with `--only`,
/// one on a tree with a change, and one that fails record nothing (§1).
#[test]
fn a_gate_that_passes_on_a_clean_tree_records_its_tree_and_seconds() {
    let fixture = gate_fixture("gate-record", "");
    let output = fixture.nuc(&["gate", "--only", "Documentation consistency"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(record(&fixture), None);

    let output = fixture.nuc(&["gate"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let tree = String::from_utf8(fixture.git(&["rev-parse", "HEAD^{tree}"]).stdout)
        .expect("UTF-8")
        .trim()
        .to_owned();
    let line = record(&fixture).expect("a record");
    let (named, seconds) = line
        .strip_suffix('\n')
        .and_then(|line| line.split_once(' '))
        .expect("one line of a tree and seconds");
    assert_eq!(named, tree);
    assert!(seconds.bytes().all(|b| b.is_ascii_digit()), "{line:?}");

    fs::remove_file(fixture.root().join(".git/nuc/gate-last")).expect("the record is removed");
    fixture.write("untracked.md", "# Untracked\n");
    let output = fixture.nuc(&["gate"]);
    assert_eq!(record(&fixture), None, "{}", stderr(&output));
    fs::remove_file(fixture.root().join("untracked.md")).expect("the file is removed");

    fixture.write("AGENTS.md", "# Agent Guide\n\n## 9. Principles\n");
    fixture.commit("a broken guide");
    let output = fixture.nuc(&["gate"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(record(&fixture), None);
}

/// A draft in the form of the hand-off, without the checks, the tokens, and the trailers.
const DRAFT: &str = "docs(handoff): the work\n\n## Summary\n\nThe work.\n\n## Proof\n\n\
                     - Measures: review rounds 2 | repeats 1\n\n## Review\n\nA fresh session.\n";

/// The head's tree recorded as a run of `nuc gate` that passed, in seven seconds.
fn recorded_green(checkout: &Fixture) {
    let tree = String::from_utf8(checkout.git(&["rev-parse", "HEAD^{tree}"]).stdout)
        .expect("UTF-8")
        .trim()
        .to_owned();
    checkout.write(".git/nuc/gate-last", &format!("{tree} 7\n"));
}

fn handoff(checkout: &Fixture, draft: &str, transcripts: &Transcripts) -> Output {
    checkout.write("draft.md", draft);
    checkout.nuc(&[
        "branch",
        "handoff",
        "draft.md",
        "--transcripts",
        transcripts.path(),
    ])
}

fn head_message(checkout: &Fixture) -> String {
    String::from_utf8(checkout.git(&["log", "-1", "--format=%B"]).stdout).expect("UTF-8")
}

/// The base of the branch holds the template's ADR of the lanes accepted.
fn laned(name: &str) -> support::branch::Diverged {
    let adr = format!(
        "# {}: Lanes\n\n- **Status:** 🟢 accepted\n",
        support::cat_id("NUC", "changes-take-three-lanes")
    );
    let path = format!(
        "docs/adr/{}.md",
        support::cat_id("NUC", "changes-take-three-lanes")
    );
    support::branch::Diverged::with_base(name, support::branch::RELEASE, false, &[(&path, &adr)])
}

/// On a recorded head, the draft becomes one empty commit whose Measures line carries the gate's
/// seconds and the branch's tokens, with its lane and both trailers, which `ready` accepts (§2–§5).
#[test]
fn handoff_writes_the_commit_that_ready_accepts() {
    let diverged = laned("handoff-writes");
    recorded_green(&diverged.checkout);
    let tree = diverged.checkout.git(&["rev-parse", "HEAD^{tree}"]).stdout;
    let base = diverged
        .checkout
        .git(&["merge-base", "HEAD", "origin/main"])
        .stdout;
    let transcripts = Transcripts::new("handoff-writes");
    transcripts.write("s.jsonl", &[request("r1", "feat/work")]);
    let output = handoff(&diverged.checkout, DRAFT, &transcripts);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let message = head_message(&diverged.checkout);
    assert!(
        message.contains(
            "\n- Measures: checks 7 s | review rounds 2 | repeats 1 | tokens 18 + 200 cached\n"
        ),
        "{message}"
    );
    let trailers = format!(
        "\n\nLane: normal\nReviewed-tree: {}\nReviewed-base: {}\n",
        String::from_utf8_lossy(&tree).trim(),
        String::from_utf8_lossy(&base).trim()
    );
    assert!(
        message.trim_end().ends_with(trailers.trim_end()),
        "{message}"
    );
    assert_eq!(
        diverged.checkout.git(&["rev-parse", "HEAD^{tree}"]).stdout,
        tree
    );
    fs::remove_file(diverged.checkout.root().join("draft.md")).expect("the draft is removed");
    let output = ready(&diverged.checkout, &transcripts);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

/// A head with no record, a draft without its Measures line, and a draft's lane below the one the
/// paths call for each exit 2 with their key and write no commit (§2, §3, §5).
#[test]
fn handoff_refuses_before_the_commit() {
    let transcripts = Transcripts::new("handoff-refuses");
    let cases = [
        (DRAFT.to_owned(), false, " [branch/handoff:checks]\n"),
        (
            DRAFT.replace("- Measures: review rounds 2 | repeats 1\n", ""),
            true,
            " [branch/handoff:draft]\n",
        ),
        (
            format!("{DRAFT}\nLane: routine\n"),
            true,
            " [branch/ready:lane]\n",
        ),
    ];
    for (draft, record, key) in cases {
        let diverged = laned("handoff-refuses");
        if record {
            recorded_green(&diverged.checkout);
        }
        let head = diverged.checkout.git(&["rev-parse", "HEAD"]).stdout;
        let output = handoff(&diverged.checkout, &draft, &transcripts);
        assert_eq!(code(&output), Some(2), "{key}: {}", stderr(&output));
        assert!(stderr(&output).ends_with(key), "{}", stderr(&output));
        assert_eq!(diverged.checkout.git(&["rev-parse", "HEAD"]).stdout, head);
    }
}

/// Where the transcripts hold no request of the branch, the line ends in `tokens -` (§3).
#[test]
fn handoff_writes_tokens_dash_where_the_branch_has_no_transcript() {
    let diverged = laned("handoff-dash");
    recorded_green(&diverged.checkout);
    let transcripts = Transcripts::new("handoff-dash");
    let output = handoff(&diverged.checkout, DRAFT, &transcripts);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(head_message(&diverged.checkout).contains("| repeats 1 | tokens -\n"));
}

/// Transcripts that cannot be read stop the hand-off with exit 2 and write no commit (§7).
#[test]
fn handoff_refuses_transcripts_it_cannot_read() {
    let diverged = laned("handoff-unreadable");
    recorded_green(&diverged.checkout);
    let head = diverged.checkout.git(&["rev-parse", "HEAD"]).stdout;
    let transcripts = Transcripts::new("handoff-unreadable");
    transcripts.write("s.jsonl", &[request("r1", "feat/work"), "{".to_owned()]);
    let output = handoff(&diverged.checkout, DRAFT, &transcripts);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).ends_with(" [branch/handoff:transcripts]\n"),
        "{}",
        stderr(&output)
    );
    assert_eq!(diverged.checkout.git(&["rev-parse", "HEAD"]).stdout, head);
}
