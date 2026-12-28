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
