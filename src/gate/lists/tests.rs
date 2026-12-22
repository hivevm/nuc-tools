//! The unit tests of the lists `nuc` carries, on a fixture list, since no template release ships
//! without a runner yet: the checks of the runner of v0.14.3, as [`LAST_RUNNER`] holds them.

use super::*;
use crate::catalogue::TEMPLATE;
use crate::gate::{self, ported};
use crate::hook::{
    Answer, Commit, HookRule, Push, PushedRef, Runnerless, pre_commit, pre_merge_commit, pre_push,
    runnerless,
};
use crate::host::{file_name, is_self_test};
use crate::placement::newest;
use crate::rules;
use crate::runner::{Line, read_runner};
use crate::sense;

/// The template's runner of v0.14.3, whose lines the fixture list is cut from.
const LAST_RUNNER: &str = include_str!("../../../tests/runners/check-all.v0-14-3");

/// The scripts the host loop of that runner finds: of the three under `scripts/host/github/` at
/// v0.14.3, `sensor-repo-settings.sh` runs on instruction.
const LAST_HOSTS: [&str; 2] = [
    "scripts/host/github/check-github.sh",
    "scripts/host/github/sensor-action-refs.sh",
];

/// The release of the fixture list, later than any the catalogue names.
const RELEASE: Version = Version(97, 1, 0);

/// The label of the entry that runs `shell/mode`, which the last runner ran in its shell lint.
const MODES: &str = "Script modes";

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

/// An entry of `script` under `label`, by the table of the scripts `nuc gate` ports.
fn entry(label: &'static str, script: &str) -> Entry {
    Entry {
        label,
        port: ported(script).expect("a ported script"),
        args: &[],
        range: None,
    }
}

/// The fixture list.
fn entries() -> Vec<Entry> {
    let ranged = |entry: Entry, word| Entry {
        range: Some(word),
        ..entry
    };
    vec![
        entry("Documentation consistency", "scripts/check-docs.sh"),
        entry("Budget check", "scripts/check-budget.sh"),
        entry("Boundary check", "scripts/check-boundary.sh"),
        entry("Traceability", "scripts/check-traceability.sh"),
        entry("Dev Container", "scripts/check-devcontainer.sh"),
        ranged(
            entry("Tests-kept sensor", "scripts/sensor-tests-kept.sh"),
            Word::Base,
        ),
        ranged(
            entry("Binding ADRs sensor", "scripts/sensor-binding-adrs.sh"),
            Word::Base,
        ),
        Entry {
            args: &["--require"],
            ..ranged(
                entry("Plain rules check", "scripts/sensor-plain-rules.sh"),
                Word::Base,
            )
        },
        ranged(
            entry("Fixups check", "scripts/check-fixups.sh"),
            Word::Fixups,
        ),
        entry("Revision-due sensor", "scripts/sensor-revision-due.sh"),
        entry("Plan frontier sensor", "scripts/sensor-plan-frontier.sh"),
        entry("Backlog sensor", "scripts/sensor-backlog.sh"),
        ranged(
            entry("Review binding sensor", "scripts/sensor-review-binding.sh"),
            Word::Review,
        ),
        entry("Work measures sensor", "scripts/sensor-work-measures.sh"),
        entry("Release notes sensor", "scripts/sensor-release-notes.sh"),
        entry("Rule load sensor", "scripts/sensor-rule-load.sh"),
        entry("Hooks pin", "scripts/check-hooks.sh"),
        Entry {
            label: MODES,
            port: Port::Rules(&["shell/mode"]),
            args: &[],
            range: None,
        },
        entry(
            "github: check-github.sh",
            "scripts/host/github/check-github.sh",
        ),
        entry(
            "github: sensor-action-refs.sh",
            "scripts/host/github/sensor-action-refs.sh",
        ),
    ]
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

/// The fixture list holds each rule that reports at its release in one entry, but
/// `checks/declared`, which runs beside the list; the `hook/` rules are none of `rules::ALL`. Each
/// label but that of `shell/mode` is the last runner's, in its order, with the port of its script
/// and the words of its line, and each check of the runner the list lacks is one of [`LEFT_OUT`]
/// or a self-test.
/// Verifies: API-gate-runs-without-runner
#[test]
fn the_list_holds_each_rule_once_and_each_check_of_the_last_runner() {
    let entries = entries();
    let mut listed = every_rule(&entries);
    listed.sort();
    let mut reporting: Vec<String> = rules::ALL
        .iter()
        .map(|rule| rule.id)
        .filter(|id| !SILENT.contains(id) && !rules::OWN.contains(id))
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
        .filter(|entry| entry.label != MODES)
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
/// Verifies: API-gate-runs-without-runner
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
/// Verifies: API-gate-runs-without-runner, Q-1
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

/// The README's release decides which list a run takes, read as the latest `nuc` knows at or
/// before it, blobs and lists alike: the runner's where that release ships one, the one `nuc`
/// carries where it ships none. The runner missing from the one and lying in the other is not
/// decided. For `unreleased` a runner is read, and without one the newest release counts; a README
/// that names no release leaves the runner alone.
/// Verifies: API-gate-runs-without-runner, Q-1
#[test]
fn the_release_decides_which_list_a_run_takes() {
    let entries = entries();
    let list = List {
        release: RELEASE,
        entries: &entries,
    };
    let older = List {
        release: Version(RELEASE.0, 0, 0),
        entries: &entries[..1],
    };
    let lists = [older, list];
    let of = |placed: &Placed, runner: Option<()>| source(&TEMPLATE, &lists, placed, runner);
    let past = after(RELEASE);
    for (release, want) in [(older.release, older), (RELEASE, list), (past, list)] {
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
            refusal.contains(&format!("which nuc reads as v{RELEASE}")),
            release == past,
            "{refusal}"
        );
    }
    let between = after(newest());
    for placed in [
        Placed::Before(Version(0, 13, 2)),
        Placed::At(newest()),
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
    // The newest release `nuc` knows is no newer one, so the hint to update stands for none before
    // it either.
    let refusal = source(&TEMPLATE, LISTS, &Placed::At(newest()), None::<()>).expect_err("no list");
    assert!(!refusal.contains("update to a nuc"), "{refusal}");
    // The binary carries no list: a release past every one it knows, and `unreleased`, are read as
    // the newest, whose runner is missing.
    for (placed, newer) in [(Placed::At(RELEASE), true), (Placed::Unreleased, false)] {
        let refusal = source(&TEMPLATE, LISTS, &placed, None::<()>).expect_err("no list");
        assert!(
            refusal.contains(&format!("which nuc reads as v{}", newest())),
            "{refusal}"
        );
        assert_eq!(
            refusal.contains("update to a nuc that carries its list"),
            newer,
            "{refusal}"
        );
    }
}

/// `--only` finds an entry by its label, and a declared check that carries the label of one is not
/// decided.
/// Verifies: API-gate-runs-without-runner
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
        release: RELEASE,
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
    let (past, between) = (after(RELEASE), after(newest()));
    for (placed, lists, checks) in [
        (Placed::At(RELEASE), &lists[..], true),
        (Placed::At(past), &lists[..], true),
        (Placed::At(between), &lists[..], false),
        (Placed::At(newest()), &lists[..], false),
        (Placed::Before(Version(0, 13, 2)), &lists[..], false),
        (Placed::At(newest()), &[], false),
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
