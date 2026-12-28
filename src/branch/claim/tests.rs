//! The core of `nuc branch claim` on a fake repository, a case for each of the claim script's
//! checks in the plan frontier's self-test and for each refusal of `nuc`'s own.
//! Verifies: ARCH-branch-cores-act-through-shell

use super::*;
use crate::branch::{GIT, TRANSPORT};

const TICKET: &str = "docs/plan/s/01-first.md";
const BRANCH: &str = "ticket/s/01-first";

/// The repository as the fake answers it, and the steps the core took, in order.
struct Fake {
    local: bool,
    main: bool,
    fetches: bool,
    on_main: bool,
    identified: bool,
    signer: Option<&'static str>,
    commits: bool,
    pushes: bool,
    remote_has: bool,
    steps: Vec<String>,
}

impl Default for Fake {
    /// A ticket on main, claimed by nobody yet.
    fn default() -> Self {
        Fake {
            local: false,
            main: true,
            fetches: true,
            on_main: true,
            identified: true,
            signer: None,
            commits: true,
            pushes: true,
            remote_has: false,
            steps: Vec::new(),
        }
    }
}

impl Repo for Fake {
    fn has_branch(&mut self, branch: &str) -> Result<bool, Refusal> {
        assert_eq!(branch, BRANCH);
        Ok(self.local)
    }
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        Ok(match rev {
            "main^{commit}" => self.main.then(|| "m".to_owned()),
            "FETCH_HEAD^{commit}" => Some("f".to_owned()),
            _ => panic!("no question of {rev}"),
        })
    }
    fn fetch_main(&mut self, remote: &str) -> Result<bool, Refusal> {
        self.steps.push(format!("fetch {remote} main"));
        Ok(self.fetches)
    }
    fn holds(&mut self, commit: &str, path: &str) -> Result<bool, Refusal> {
        assert_eq!(path, TICKET);
        assert!(commit == "m" || commit == "f", "{commit}");
        Ok(self.on_main)
    }
    fn unidentified(&mut self) -> Result<Option<String>, Refusal> {
        Ok((!self.identified).then(|| "set user.name and user.email".to_owned()))
    }
    fn signer(&mut self) -> Result<Option<String>, Refusal> {
        Ok(self.signer.map(str::to_owned))
    }
    fn nonce(&mut self) -> String {
        "0123456789abcdef".to_owned()
    }
    fn claim_commit(
        &mut self,
        base: &str,
        subject: &str,
        trailer: &str,
    ) -> Result<Option<String>, Refusal> {
        assert_eq!(
            (base, subject, trailer),
            (
                "f",
                "chore: claim docs/plan/s/01-first.md",
                "Claim-Id: 0123456789abcdef"
            )
        );
        self.steps.push("commit-tree".to_owned());
        Ok(self.commits.then(|| "c".to_owned()))
    }
    fn push_claim(&mut self, remote: &str, commit: &str, branch: &str) -> Result<bool, Refusal> {
        self.steps.push(format!("push {remote} {commit}:{branch}"));
        Ok(self.pushes)
    }
    fn remote_has(&mut self, remote: &str, branch: &str) -> Result<bool, Refusal> {
        self.steps.push(format!("has {remote} {branch}"));
        Ok(self.remote_has)
    }
    fn create(&mut self, branch: &str, commit: &str) -> Result<bool, Refusal> {
        self.steps.push(format!("branch {branch} {commit}"));
        Ok(true)
    }
}

fn claim(mut fake: Fake, ticket: &str, remote: Option<&str>) -> (Outcome, Vec<String>) {
    let outcome = run(&mut fake, ticket, remote);
    (outcome, fake.steps)
}

fn done() -> Outcome {
    Outcome {
        lines: vec![BRANCH.to_owned()],
        end: End::Done,
    }
}

#[test]
fn a_ticket_path_is_read_as_the_script_reads_it() {
    for path in [TICKET, "docs/plan/a.b_c-d/12-x.y.md", "docs/plan/s/00-a.md"] {
        assert!(is_ticket(path), "{path}");
    }
    for path in [
        "",
        "docs/plan/s/spec.md",
        "docs/plan/s/1-a.md",
        "docs/plan/s/01-.md",
        "docs/plan/s/01a.md",
        "docs/plan/s/t/01-a.md",
        "docs/plan//01-a.md",
        "docs/plan/x/01-a b.md",
        "docs/plan/s/01-a.md.txt",
        "plan/s/01-a.md",
    ] {
        assert!(!is_ticket(path), "{path}");
    }
    assert_eq!(ticket_branch(TICKET), BRANCH);
}

#[test]
fn a_local_claim_creates_the_branch_at_main_and_prints_it() {
    let (outcome, steps) = claim(Fake::default(), TICKET, None);
    assert_eq!(outcome, done());
    assert_eq!(steps, [format!("branch {BRANCH} m")]);
}

#[test]
fn a_remote_claim_pushes_a_commit_of_its_own_before_the_local_branch() {
    let (outcome, steps) = claim(Fake::default(), TICKET, Some("origin"));
    assert_eq!(outcome, done());
    assert_eq!(
        steps,
        [
            "fetch origin main".to_owned(),
            "commit-tree".to_owned(),
            format!("push origin c:{BRANCH}"),
            format!("branch {BRANCH} c"),
        ]
    );
}

#[test]
fn another_session_first_ends_with_exit_two_as_the_script_does() {
    let (outcome, steps) = claim(
        Fake {
            local: true,
            ..Fake::default()
        },
        TICKET,
        Some("origin"),
    );
    assert!(matches!(outcome.end, End::Taken(ref m) if m.contains("exists here")));
    assert!(steps.is_empty(), "{steps:?}");

    let (outcome, steps) = claim(
        Fake {
            pushes: false,
            remote_has: true,
            ..Fake::default()
        },
        TICKET,
        Some("origin"),
    );
    assert!(matches!(outcome.end, End::Taken(ref m) if m.contains("exists on origin")));
    assert_eq!(
        steps.last().map(String::as_str),
        Some("has origin ticket/s/01-first")
    );
}

#[test]
fn the_script_s_refusals_end_with_exit_one_and_nothing_written() {
    for (fake, ticket, remote, says) in [
        (
            Fake::default(),
            "docs/plan/s/spec.md",
            None,
            "is no ticket path",
        ),
        (
            Fake {
                main: false,
                ..Fake::default()
            },
            TICKET,
            None,
            "there is no main",
        ),
        (
            Fake {
                on_main: false,
                ..Fake::default()
            },
            TICKET,
            None,
            "is not on main — land the plan first",
        ),
        (
            Fake {
                on_main: false,
                ..Fake::default()
            },
            TICKET,
            Some("origin"),
            "is not on main of origin",
        ),
        (
            Fake {
                fetches: false,
                ..Fake::default()
            },
            TICKET,
            Some("origin"),
            "fetch",
        ),
        (
            Fake {
                pushes: false,
                ..Fake::default()
            },
            TICKET,
            Some("origin"),
            "the push of ticket/s/01-first to origin failed",
        ),
    ] {
        let (outcome, steps) = claim(fake, ticket, remote);
        match outcome.end {
            End::Refused(message) => assert!(message.contains(says), "{message}"),
            other => panic!("{says}: {other:?}"),
        }
        assert!(outcome.lines.is_empty());
        assert!(
            !steps.iter().any(|step| step.starts_with("branch ")),
            "{says}: {steps:?}"
        );
    }
}

#[test]
fn a_committer_or_a_signer_is_refused_before_the_commit() {
    for (fake, reason) in [
        (
            Fake {
                identified: false,
                ..Fake::default()
            },
            IDENTITY,
        ),
        (
            Fake {
                signer: Some("gpg.program"),
                ..Fake::default()
            },
            SIGN,
        ),
    ] {
        let (outcome, steps) = claim(fake, TICKET, Some("origin"));
        let End::NotDecided(refusal) = outcome.end else {
            panic!("{reason}: decided");
        };
        assert_eq!(refusal.reason, reason);
        assert!(
            refusal
                .to_string()
                .ends_with(&format!("[branch/claim:{reason}]"))
        );
        assert_eq!(steps, ["fetch origin main"]);
    }
}

#[test]
fn a_local_claim_asks_no_committer_or_signer() {
    let (outcome, _) = claim(
        Fake {
            identified: false,
            signer: Some("gpg.program"),
            ..Fake::default()
        },
        TICKET,
        None,
    );
    assert_eq!(outcome, done());
}

#[test]
fn the_reasons_name_those_of_the_shell_and_the_release() {
    for reason in [TRANSPORT, GIT, crate::branch::RELEASE, IDENTITY, SIGN] {
        assert!(COMMAND.reasons.contains(&reason), "{reason}");
    }
}
