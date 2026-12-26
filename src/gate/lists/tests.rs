//! The unit tests of the lists `nuc` carries: the list of v0.15.0, held to the last runner, the
//! template's at the commit the parity corpus pins, and the decisions of a run on it.

use super::*;
use crate::catalogue::TEMPLATE;
use crate::gate::{self, ported};
use crate::hook::{
    Answer, Commit, HookRule, Push, PushedRef, Runnerless, pre_commit, pre_merge_commit, pre_push,
    runnerless,
};
use crate::host::{file_name, is_self_test};
use crate::rules::{self, comments_width};
use crate::runner::{Line, read_runner};
use crate::sense;

/// The last runner, the template's `scripts/check-all.sh` at the commit the parity corpus pins for
/// v0.15.0, which the list of that release is cut from (TEST-parity-runs-as-declared-check).
const LAST_RUNNER: &str = include_str!("../../../tests/runners/check-all.v0-15-0");

/// The scripts the host loop of that runner finds: of the three under `scripts/host/github/` at
/// that commit, `sensor-repo-settings.sh` runs on instruction.
const LAST_HOSTS: [&str; 2] = [
    "scripts/host/github/check-github.sh",
    "scripts/host/github/sensor-action-refs.sh",
];

/// The release of the list the tests read, the one `nuc` carries.
const RELEASE: Version = Version(0, 15, 0);

/// The release of the lists the tests of the decisions build, later than any `nuc` knows.
const LATER: Version = Version(97, 1, 0);

/// The checks of the last runner that the list leaves out, but its self-tests, each with why.
const LEFT_OUT: [(&str, &str); 1] = [(
    "Shell lint",
    "a project declares ShellCheck in nuc.toml, and shell/mode has an entry of its own",
)];

/// The rules that report nothing at the release: the checks the template dropped.
const SILENT: [&str; 3] = [
    "docs/adr-numbering",
    "docs/inherited-adrs",
    "docs/no-draft-on-main",
];

/// The entries of the list of v0.15.0.
fn entries() -> Vec<Entry> {
    let list = LISTS.iter().find(|list| list.release == RELEASE);
    list.expect("nuc carries the list of v0.15.0")
        .entries
        .to_vec()
}

/// Every rule the entries name, which a `nuc.toml` that leaves none off turns on.
fn every_rule(entries: &[Entry]) -> Vec<String> {
    entries
        .iter()
        .flat_map(|entry| match entry.port {
            Port::Rules(rules) => rules.to_vec(),
            Port::Sensor { .. } | Port::Fixups => Vec::new(),
        })
        .map(str::to_owned)
        .collect()
}

/// The plan of the fixture list.
fn plan(turned_on: Option<&[String]>, range: Option<&Range<'_>>) -> Vec<Check> {
    let entries = entries();
    let list = List {
        release: RELEASE,
        entries: &entries,
    };
    list.plan(turned_on, range)
}

/// How the check of the plan under `label` runs.
fn how(plan: &[Check], label: &str) -> How {
    let check = plan.iter().find(|check| check.label == label);
    check.expect("a check of the plan").how.clone()
}

fn after(release: Version) -> Version {
    Version(release.0 + 1, 0, 0)
}

/// The newest release whose blobs `nuc` carries, the newest it knows to ship a runner.
fn newest_runner() -> Version {
    let carried = TEMPLATE.lines().map(|(release, ..)| release);
    carried.max().expect("nuc carries blobs")
}

/// The fixture list holds each rule that reports at its release in one entry, but
/// `checks/declared`, which runs beside the list; the `hook/` rules are none of `rules::ALL`. Each
/// label but those of `shell/mode` and `comments/width` is the last runner's, in its order, with
/// the port of its script and the words of its line, and each check of the runner the list lacks is
/// one of [`LEFT_OUT`] or a self-test.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn the_list_holds_each_rule_once_and_each_check_of_the_last_runner() {
    let entries = entries();
    let mut listed = every_rule(&entries);
    listed.sort();
    let mut reporting: Vec<String> = rules::ALL
        .iter()
        .map(|rule| rule.id)
        .filter(|id| {
            !SILENT.contains(id) && (!rules::OWN.contains(id) || *id == comments_width::RULE_ID)
        })
        .map(str::to_owned)
        .collect();
    reporting.sort();
    assert_eq!(listed, reporting);

    let range = Range {
        target: "main",
        base: "b",
        head: "h",
    };
    let runner = read_runner(LAST_RUNNER.as_bytes(), Some(&range)).expect("the runner is read");
    assert_eq!(runner.hosts.len(), 1);
    let hosts = LAST_HOSTS.map(|script| Line {
        number: 0,
        label: format!("github: {}", file_name(script)),
        script: script.to_owned(),
        args: Vec::new(),
        plain: false,
        text: String::new(),
    });
    let lines: Vec<Line> = runner
        .lines
        .into_iter()
        .filter(|line| !is_self_test(&line.script))
        .chain(hosts)
        .collect();
    let kept: Vec<&Line> = lines
        .iter()
        .filter(|line| !LEFT_OUT.iter().any(|(label, _)| *label == line.label))
        .collect();
    assert_eq!(lines.len() - kept.len(), LEFT_OUT.len());
    let ours: Vec<&Entry> = entries
        .iter()
        .filter(|entry| entry.label != MODES && entry.label != COMMENTS)
        .collect();
    assert_eq!(ours.len(), kept.len());
    for (entry, line) in ours.into_iter().zip(kept) {
        assert_eq!(entry.label, line.label);
        assert_eq!(Some(entry.port), ported(&line.script), "{}", line.label);
        assert_eq!(entry.args_in(Some(&range)), line.args, "{}", line.label);
    }
    for entry in &entries {
        let sensor = matches!(entry.port, Port::Sensor { .. });
        assert!(sensor || entry.args.is_empty(), "{}", entry.label);
    }
    let labels: std::collections::BTreeSet<&str> =
        entries.iter().map(|entry| entry.label).collect();
    assert_eq!(labels.len(), entries.len(), "a label names one entry");
}

/// Every entry runs in-process. Without a pull request, and with one into no branch, no entry gets
/// a range; with one, each sensor gets the words of its line after its own arguments, and the
/// fixups check all three, which it judges into `main` alone. `nuc sense` takes each.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn every_entry_is_planned_in_process_with_the_range_its_line_names() {
    let on = every_rule(&entries());
    let range = |target| Range {
        target,
        base: "b",
        head: "h",
    };
    let sense = |name: &'static str, args: &[&str]| {
        How::Sense(name, args.iter().map(|arg| (*arg).to_owned()).collect())
    };
    for ci in [None, Some(range(""))] {
        let unranged = plan(Some(&on), ci.as_ref());
        assert_eq!(
            how(&unranged, "Tests-kept sensor"),
            sense("tests-kept", &[])
        );
        assert_eq!(
            how(&unranged, "Plain rules check"),
            sense("plain-rules", &["--require"])
        );
        assert_eq!(
            how(&unranged, "Review binding sensor"),
            sense("review-binding", &[])
        );
        assert_eq!(how(&unranged, "Fixups check"), How::Pass(NO_PULL_REQUEST));
    }
    let into_main = plan(Some(&on), Some(&range("main")));
    for (label, want) in [
        ("Tests-kept sensor", sense("tests-kept", &["b"])),
        ("Binding ADRs sensor", sense("binding-adrs", &["b"])),
        (
            "Plain rules check",
            sense("plain-rules", &["--require", "b"]),
        ),
        (
            "Review binding sensor",
            sense("review-binding", &["b", "h"]),
        ),
        ("Backlog sensor", sense("backlog", &[])),
        (
            "Fixups check",
            How::Fixups {
                base: "b".to_owned(),
                head: "h".to_owned(),
            },
        ),
        ("Boundary check", How::InProcess(vec!["boundary/core"])),
    ] {
        assert_eq!(how(&into_main, label), want, "{label}");
    }
    let elsewhere = plan(Some(&on), Some(&range("feat/x")));
    assert_eq!(how(&elsewhere, "Fixups check"), How::Pass(NO_PULL_REQUEST));
    assert_eq!(
        how(&elsewhere, "Tests-kept sensor"),
        sense("tests-kept", &["b"])
    );
    for check in &into_main {
        match &check.how {
            How::InProcess(_) | How::Fixups { .. } => assert!(!check.sensor, "{}", check.label),
            How::Sense(name, args) => {
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                assert!(sense::takes(name, &args), "{}", check.label);
                assert_eq!(check.sensor, *name != "plain-rules", "{}", check.label);
            }
            how => panic!("{}: {how:?}", check.label),
        }
    }
}

/// An entry runs the rules `nuc.toml` turns on and names the others; with none on it is skipped,
/// for that. Where `nuc.toml` cannot be read, every entry of rules runs whole, so that it fails on
/// the file.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn an_entry_names_the_rules_nuc_toml_leaves_off() {
    let mut on = every_rule(&entries());
    on.retain(|id| {
        id != "hooks/toml" && !id.starts_with("budget/") && id != "traceability/coverage"
    });
    let partly = plan(Some(&on), None);
    assert_eq!(
        how(&partly, "Hooks pin"),
        How::Partly {
            rules: vec!["hooks/pin"],
            off: vec!["hooks/toml"],
        }
    );
    assert_eq!(
        how(&partly, "Budget check"),
        How::Off(vec!["budget/list", "budget/size"])
    );
    assert!(matches!(
        how(&partly, "Traceability"),
        How::Partly { rules, off } if rules.len() == 3 && off == ["traceability/coverage"]
    ));
    assert_eq!(
        skipped_off(&["budget/list", "budget/size"]),
        "skipped — nuc.toml leaves off budget/list, budget/size\n"
    );
    for (verdict, want) in [
        (
            Verdict::Passed(b"a\nb\n".to_vec()),
            Verdict::Passed("a\nb — nuc.toml leaves off x/y\n".into()),
        ),
        (
            Verdict::Failed(b"a".to_vec()),
            Verdict::Failed("a — nuc.toml leaves off x/y\n".into()),
        ),
        (
            Verdict::Skipped(Vec::new()),
            Verdict::Skipped(" — nuc.toml leaves off x/y\n".into()),
        ),
    ] {
        assert_eq!(naming_off(verdict, &["x/y"]), want);
    }
    for check in plan(None, None) {
        let entry = entries().into_iter().find(|e| e.label == check.label);
        if let Port::Rules(rules) = entry.expect("its entry").port {
            assert_eq!(check.how, How::InProcess(rules.to_vec()), "{}", check.label);
        }
    }
    let none_on = plan(Some(&[]), None);
    assert!(matches!(how(&none_on, "Dev Container"), How::Off(off) if off.len() == 7));
}

/// The entry of `comments/width` runs the rule where `nuc.toml` names it, and is skipped as off
/// where it does not.
/// Verifies: API-rule-comments-width
#[test]
fn the_entry_of_comment_width_is_off_until_nuc_toml_names_the_rule() {
    let mut on = every_rule(&entries());
    assert_eq!(
        how(&plan(Some(&on), None), COMMENTS),
        How::InProcess(vec![comments_width::RULE_ID])
    );
    on.retain(|id| id != comments_width::RULE_ID);
    assert_eq!(
        how(&plan(Some(&on), None), COMMENTS),
        How::Off(vec![comments_width::RULE_ID])
    );
}

/// The README's release decides which list a run takes, read as the latest `nuc` knows at or
/// before it, blobs and lists alike: the runner's where that release ships one, the one `nuc`
/// carries where it ships none. The runner missing from the one and lying in the other is not
/// decided. For `unreleased` a runner is read, and without one the newest release counts; a README
/// that names no release leaves the runner alone.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn the_release_decides_which_list_a_run_takes() {
    let entries = entries();
    let list = List {
        release: LATER,
        entries: &entries,
    };
    let older = List {
        release: Version(LATER.0, 0, 0),
        entries: &entries[..1],
    };
    let lists = [older, list];
    let of = |placed: &Placed, runner: Option<()>| source(&TEMPLATE, &lists, placed, runner);
    let past = after(LATER);
    for (release, want) in [(older.release, older), (LATER, list), (past, list)] {
        let placed = Placed::At(release);
        assert_eq!(of(&placed, None), Ok(Source::Own(want)), "{release}");
        let refusal = of(&placed, Some(())).expect_err("a runner where none ships");
        assert!(
            refusal.starts_with(&format!(
                "scripts/check-all.sh: README.md names template release v{release}"
            )) && refusal.ends_with(" — not decided"),
            "{refusal}"
        );
        assert_eq!(
            refusal.contains(&format!("which nuc reads as v{LATER}")),
            release == past,
            "{refusal}"
        );
    }
    let between = after(newest_runner());
    for placed in [
        Placed::Before(Version(0, 13, 2)),
        Placed::At(newest_runner()),
        Placed::At(between),
    ] {
        assert_eq!(of(&placed, Some(())), Ok(Source::Runner(())), "{placed:?}");
        let refusal = of(&placed, None).expect_err("no runner");
        assert!(
            refusal.starts_with("scripts/check-all.sh: not found")
                && refusal.contains("a release that ships it")
                && refusal.contains("; restore it")
                && !refusal.contains("update to a nuc")
                && refusal.ends_with(" — not decided"),
            "{refusal}"
        );
    }
    assert_eq!(of(&Placed::Unreleased, Some(())), Ok(Source::Runner(())));
    assert_eq!(of(&Placed::Unreleased, None), Ok(Source::Own(list)));
    for (placed, named) in [
        (Placed::NoReadme, "README.md is missing"),
        (Placed::Unreadable, "README.md cannot be read"),
        (Placed::NoLine, "README.md names no template release"),
        (
            Placed::Unplaceable("v9x".to_owned()),
            "README.md names v9x, which nuc cannot place",
        ),
    ] {
        assert_eq!(of(&placed, Some(())), Ok(Source::Runner(())), "{placed:?}");
        let refusal = of(&placed, None).expect_err("no list");
        assert!(
            refusal.contains(named) && refusal.ends_with(" — not decided"),
            "{refusal}"
        );
    }
    // The binary carries the list of v0.15.0: a tree of that release, one past it, and
    // `unreleased` take it without a runner; the first two refuse one, which `unreleased` reads. A
    // tree of the newest release that ships a runner reads it, and is not decided without it, with
    // no hint to update.
    let carried = LISTS.iter().find(|list| list.release == RELEASE).copied();
    let carried = carried.expect("the list of v0.15.0");
    for placed in [
        Placed::At(RELEASE),
        Placed::At(after(RELEASE)),
        Placed::Unreleased,
    ] {
        let own = source(&TEMPLATE, LISTS, &placed, None::<()>);
        assert_eq!(own, Ok(Source::Own(carried)), "{placed:?}");
        let with = source(&TEMPLATE, LISTS, &placed, Some(()));
        match placed {
            Placed::Unreleased => assert_eq!(with, Ok(Source::Runner(()))),
            _ => assert!(
                with.is_err_and(|refusal| refusal.contains("a release that ships none")),
                "{placed:?}"
            ),
        }
    }
    let runner = Placed::At(newest_runner());
    assert_eq!(
        source(&TEMPLATE, LISTS, &runner, Some(())),
        Ok(Source::Runner(()))
    );
    let refusal = source(&TEMPLATE, LISTS, &runner, None::<()>).expect_err("no list");
    assert!(!refusal.contains("update to a nuc"), "{refusal}");
}

/// The rules, the sensors, and `nuc upgrade` hold a tree to the list `nuc gate` runs on it, by
/// one reading: wherever the gate takes a list `nuc` carries, `held_in` names that list, and
/// wherever it reads the runner or decides nothing, none. A tree of `unreleased` without the
/// runner is held to the newest list, and one of a release past it to the list of the release it
/// is read as, which `list_for` names too.
/// Verifies: API-rules-read-list-without-scripts, API-gate-runs-runner-lists
#[test]
fn the_gate_and_the_rules_read_a_tree_alike() {
    let entries = entries();
    let older = List {
        release: Version(LATER.0, 0, 0),
        entries: &entries[..1],
    };
    let list = List {
        release: LATER,
        entries: &entries,
    };
    let lists = [older, list];
    for placed in [
        Placed::At(older.release),
        Placed::At(LATER),
        Placed::At(after(LATER)),
        Placed::At(newest_runner()),
        Placed::At(after(newest_runner())),
        Placed::Before(Version(0, 13, 2)),
        Placed::Unreleased,
        Placed::NoLine,
        Placed::NoReadme,
        Placed::Unreadable,
        Placed::Unplaceable("v9x".to_owned()),
    ] {
        for runner in [false, true] {
            let gate = match source(&TEMPLATE, &lists, &placed, runner.then_some(())) {
                Ok(Source::Own(list)) => Some(list),
                Ok(Source::Runner(())) | Err(_) => None,
            };
            let held = held_in(&TEMPLATE, &lists, &placed, runner);
            assert_eq!(held, gate, "{placed:?}, runner {runner}");
        }
    }
    assert_eq!(
        held_in(&TEMPLATE, &lists, &Placed::Unreleased, false),
        Some(list)
    );
    let carried = LISTS.iter().find(|list| list.release == RELEASE).copied();
    let patch = Version(RELEASE.0, RELEASE.1, RELEASE.2 + 1);
    for placed in [
        Placed::Unreleased,
        Placed::At(patch),
        Placed::At(after(RELEASE)),
    ] {
        assert_eq!(held_to(&placed, false), carried, "{placed:?}");
        assert_eq!(held_to(&placed, true), None, "{placed:?}");
    }
    assert_eq!(list_for(patch), carried);
    assert_eq!(list_for(newest_runner()), None);
}

/// `--only` finds an entry by its label, and a declared check that carries the label of one is not
/// decided.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn a_label_names_an_entry_or_a_declared_check_and_never_both() {
    let entries = entries();
    let toml = "minimum = \"0.3.0\"\nrules = []\n\n[[check]]\nlabel = \"Budget check\"\nrun = \
                [\"cargo\", \"fmt\"]\n";
    let checks = config::read(toml, Version(0, 9, 0)).expect("read").checks;
    assert_eq!(gate::only(&entries, Ok(&[]), "Budget check"), Ok(()));
    assert!(gate::only(&entries, Ok(&[]), "budget check").is_err());
    assert_eq!(
        gate::clash(&entries, &checks),
        Err(
            "nuc.toml:4: the check 'Budget check' carries the label of an entry of the list nuc \
             carries, and a label names one check — not decided"
                .to_owned()
        )
    );
}

/// On a tree that names a release without a runner, here one with a fixture list, each hook
/// answers its check: `pre-commit` 4, or 3 on the end of a conflicted merge, and the others 3.
/// A release `nuc` knows to ship a runner passes each, before the list's release, after it, and
/// between; any other README answers it, and no refusal is ever changed.
/// Verifies: API-hook-checks-without-runner, Q-1
#[test]
fn without_a_runner_the_release_decides_whether_a_check_is_answered() {
    let all = |_: &HookRule| true;
    let lists = [List {
        release: LATER,
        entries: &[],
    }];
    let bare = |merging| Commit {
        branch: Some("topic".to_owned()),
        merging,
        ..Commit::default()
    };
    // Each hook passes the bare state, so it is decided again with every check: one path for all.
    fn checks<D: std::fmt::Debug>(decided: Runnerless<D>) -> D {
        match decided {
            Runnerless::Checks(decided) => decided,
            Runnerless::Stands(decided) => panic!("a pass stands: {decided:?}"),
        }
    }
    let answers = [
        checks(runnerless(&bare(false), |state| pre_commit(state, &all))),
        checks(runnerless(&bare(true), |state| pre_commit(state, &all))),
        checks(runnerless(&bare(true), |state| {
            pre_merge_commit(state, &all)
        })),
        checks(runnerless(&Push::default(), |state| pre_push(state, &all))).answer,
    ];
    // A refusal stands as with a runner, and is not decided again.
    let on_main = Commit {
        branch: Some("main".to_owned()),
        ..Commit::default()
    };
    assert!(matches!(
        runnerless(&on_main, |state| pre_commit(state, &all)),
        Runnerless::Stands(Answer::Refuse(_))
    ));
    let to_main = Push {
        refs: vec![PushedRef {
            local_object: Some("a".repeat(40)),
            remote_ref: "refs/heads/main".to_owned(),
        }],
        ..Push::default()
    };
    assert!(matches!(
        runnerless(&to_main, |state| pre_push(state, &all)),
        Runnerless::Stands(decided) if matches!(decided.answer, Answer::Refuse(_))
    ));
    assert_eq!(
        answers,
        [
            Answer::RunDocs,
            Answer::RunCheck,
            Answer::RunCheck,
            Answer::RunCheck
        ]
    );
    let (past, between) = (after(LATER), after(newest_runner()));
    for (placed, lists, checks) in [
        (Placed::At(LATER), &lists[..], true),
        (Placed::At(past), &lists[..], true),
        (Placed::At(between), &lists[..], false),
        (Placed::At(newest_runner()), &lists[..], false),
        (Placed::Before(Version(0, 13, 2)), &lists[..], false),
        (Placed::At(newest_runner()), &[], false),
        (Placed::Before(Version(0, 13, 2)), &[], false),
        (Placed::At(between), &[], true),
        (Placed::Unreleased, &[], true),
        (Placed::NoLine, &[], true),
        (Placed::NoReadme, &[], true),
        (Placed::Unplaceable("v9x".to_owned()), &[], true),
    ] {
        for answer in &answers {
            let want = if checks { answer.clone() } else { Answer::Pass };
            let given = answer.clone().without_runner(&TEMPLATE, lists, &placed);
            assert_eq!(given, want, "{placed:?}");
        }
        let on_main = Commit {
            branch: Some("main".to_owned()),
            ..Commit::default()
        };
        let refused = pre_commit(&on_main, &all);
        assert!(matches!(refused, Answer::Refuse(_)));
        assert_eq!(
            refused.clone().without_runner(&TEMPLATE, lists, &placed),
            refused
        );
    }
}

/// Each list `nuc` carries names the first `nuc` that carries it, which `nuc upgrade` raises a
/// `minimum` to, and a release past a list is held to that list's.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn each_list_names_the_first_nuc_that_carries_it() {
    for list in LISTS {
        let since = carried_since(list.release).expect("a list nuc carries");
        assert!(since <= crate::config::Version(0, 14, 0), "{since}");
    }
    assert_eq!(
        carried_since(crate::config::Version(0, 15, 0)),
        Some(crate::config::Version(0, 12, 0))
    );
    assert_eq!(
        carried_since(crate::config::Version(0, 15, 3)),
        Some(crate::config::Version(0, 12, 0))
    );
    assert_eq!(carried_since(crate::config::Version(0, 14, 5)), None);
}
