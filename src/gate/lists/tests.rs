//! The unit tests of the lists `nuc` carries: the list of v0.19.0, held to the last runner of
//! v0.15.0, the template's at the commit its copies are of, but for `docs/check-lists`, and the
//! decisions of a run on it.

use super::*;
use crate::gate::{self, PORTED};
use crate::hook::{Answer, Commit, HookRule, Push, pre_commit, pre_merge_commit, pre_push};
use crate::host::{file_name, is_self_test};
use crate::rules::{self, comments_width};
use crate::sense;

/// The last runner, the template's `scripts/check-all.sh` at the commit of the copies of v0.15.0,
/// which the list of v0.19.0 is cut from (TEST-copied-tables-record-the-bash).
const LAST_RUNNER: &str = include_str!("../../../tests/runners/check-all.v0-15-0");

/// The scripts the host loop of that runner finds: of the three under `scripts/host/github/` at
/// that commit, `sensor-repo-settings.sh` runs on instruction.
const LAST_HOSTS: [&str; 2] = [
    "scripts/host/github/check-github.sh",
    "scripts/host/github/sensor-action-refs.sh",
];

/// The release of the list the tests read, the one `nuc` carries.
const RELEASE: Version = Version(0, 19, 0);

/// The release of the lists the tests of the decisions build, later than any `nuc` knows.
const LATER: Version = Version(97, 1, 0);

/// The checks of the last runner that the list leaves out, but its self-tests, each with why.
const LEFT_OUT: [(&str, &str); 1] = [(
    "Shell lint",
    "a project declares ShellCheck in nuc.toml, and shell/mode has an entry of its own",
)];

/// The rules that report nothing at the release: the checks the template dropped, and
/// `docs/check-lists`, which reports nothing on a tree without the runner
/// (API-gate-runs-lists-at-floor §1, §8).
const SILENT: [&str; 4] = [
    "docs/adr-numbering",
    "docs/check-lists",
    "docs/inherited-adrs",
    "docs/no-draft-on-main",
];

/// The entries of the list of v0.19.0.
fn entries() -> Vec<Entry> {
    let list = LISTS.iter().find(|list| list.release == RELEASE);
    list.expect("nuc carries the list of v0.19.0")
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

/// A `run` line of the last runner: its label, its script, and its arguments, a range array
/// passing the words of `range`.
struct Line {
    label: String,
    script: String,
    args: Vec<String>,
}

/// The `run` lines of the last runner, in its order, each range array read as the runner fills it
/// for `range`: the list of v0.15.0 is cut from them.
fn run_lines(runner: &str, range: &Range<'_>) -> Vec<Line> {
    runner
        .lines()
        .filter_map(|line| line.strip_prefix("run \""))
        .map(|rest| {
            let (label, rest) = rest.split_once('"').expect("a quoted label");
            let mut words = rest.split_whitespace();
            let script = words.next().expect("a script").to_owned();
            let args = words
                .flat_map(|word| match word {
                    "\"${range_base[@]}\"" => range.of_word(Word::Base),
                    "\"${range_review[@]}\"" => range.of_word(Word::Review),
                    "\"${range_fixups[@]}\"" => range.of_word(Word::Fixups),
                    plain => vec![plain.to_owned()],
                })
                .collect();
            Line {
                label: label.to_owned(),
                script,
                args,
            }
        })
        .collect()
}

/// How `nuc gate` ports `script`, where it does.
fn ported(script: &str) -> Option<Port> {
    PORTED
        .iter()
        .find(|(ported, _)| *ported == script)
        .map(|(_, port)| *port)
}

/// The list holds each rule that reports at its release in one entry, but `checks/declared`,
/// which runs beside the list; the `hook/` rules are none of `rules::ALL`. The checks it is cut
/// from, [`RUNNER`], hold each label but those of `shell/mode` and the rules of the width as the
/// last runner's, in its order, with the port of its script and the words of its line, and each
/// check of the runner they lack is one of [`LEFT_OUT`] or a self-test. The two entries of the
/// GitHub adapter take the labels of what they run, as [`RELABELLED`] gives them, and no label
/// names a script.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn the_list_holds_each_rule_once_and_each_check_of_the_last_runner() {
    let mut listed = every_rule(&entries());
    let entries = RUNNER;
    listed.sort();
    let mut reporting: Vec<String> = rules::ALL
        .iter()
        .map(|rule| rule.id)
        .filter(|id| !SILENT.contains(id) && (!rules::OWN.contains(id) || WIDTH.contains(id)))
        .map(str::to_owned)
        .collect();
    reporting.sort();
    assert_eq!(listed, reporting);

    let range = Range {
        target: "main",
        base: "b",
        head: "h",
    };
    assert_eq!(LAST_RUNNER.matches("host_scripts \"$ROOT\"").count(), 1);
    let hosts = LAST_HOSTS.map(|script| Line {
        label: relabelled(&format!("github: {}", file_name(script))),
        script: script.to_owned(),
        args: Vec::new(),
    });
    let lines: Vec<Line> = run_lines(LAST_RUNNER, &range)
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
    for entry in entries {
        let sensor = matches!(entry.port, Port::Sensor { .. });
        assert!(sensor || entry.args.is_empty(), "{}", entry.label);
    }
    let labels: std::collections::BTreeSet<&str> =
        entries.iter().map(|entry| entry.label).collect();
    assert_eq!(labels.len(), entries.len(), "a label names one entry");
    for entry in entries {
        assert!(
            !entry.label.contains(".sh"),
            "{} names a script",
            entry.label
        );
    }
}

/// The labels the last runner gave the checks of the GitHub adapter, and the labels the list
/// gives them, by what they run (API-gate-runs-lists-at-floor §7).
const RELABELLED: [(&str, &str); 2] = [
    ("github: check-github.sh", "github: adapter check"),
    (
        "github: sensor-action-refs.sh",
        "github: action refs sensor",
    ),
];

/// The label of the list for a label of the last runner.
fn relabelled(label: &str) -> String {
    RELABELLED
        .iter()
        .find(|(old, _)| *old == label)
        .map_or(label, |(_, new)| new)
        .to_owned()
}

/// Every entry runs in-process. Without a pull request, and with one into no branch, no entry gets
/// a range; with one, each sensor gets the words of its line after its own arguments, and the
/// fixups check all three, which it judges into `main` alone. `nuc sense` takes each.
/// Verifies: API-gate-runs-lists-at-floor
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
/// Verifies: API-gate-runs-lists-at-floor, Q-1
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

/// The entry `Script modes` runs `shell/mode` where `nuc.toml` turns it on, the two rules of the
/// shell lint beside it each where it names them, and is skipped only where all three are off.
/// Verifies: ARCH-rules-ported-gh-for-settings
#[test]
fn the_entry_of_script_modes_runs_each_of_its_rules_that_nuc_toml_names() {
    let shell = ["shell/mode", "shell/sed-in-place", "shell/grep-q-pipefail"];
    let mut on = every_rule(&entries());
    assert_eq!(
        how(&plan(Some(&on), None), MODES),
        How::InProcess(shell.to_vec())
    );
    on.retain(|id| !shell[1..].contains(&id.as_str()));
    assert_eq!(
        how(&plan(Some(&on), None), MODES),
        How::Partly {
            rules: vec!["shell/mode"],
            off: shell[1..].to_vec()
        }
    );
    on.retain(|id| id != "shell/mode");
    assert_eq!(how(&plan(Some(&on), None), MODES), How::Off(shell.to_vec()));
}

/// The four rules of the width, which the entry `Comment line width` runs.
const WIDTH: [&str; 4] = [
    comments_width::RULE_ID,
    comments_width::PYTHON_ID,
    comments_width::PROTO_ID,
    comments_width::WORKFLOWS_ID,
];

/// The entry of the rules of the width runs each that `nuc.toml` names, and is skipped as off
/// only where it names none of them.
/// Verifies: API-comment-width-rules-per-kind
#[test]
fn the_entry_of_comment_width_is_off_until_nuc_toml_names_the_rule() {
    let mut on = every_rule(&entries());
    assert_eq!(
        how(&plan(Some(&on), None), COMMENTS),
        How::InProcess(WIDTH.to_vec())
    );
    on.retain(|id| !WIDTH[1..].contains(&id.as_str()));
    assert_eq!(
        how(&plan(Some(&on), None), COMMENTS),
        How::Partly {
            rules: vec![comments_width::RULE_ID],
            off: WIDTH[1..].to_vec()
        }
    );
    on.retain(|id| id != comments_width::RULE_ID);
    assert_eq!(
        how(&plan(Some(&on), None), COMMENTS),
        How::Off(WIDTH.to_vec())
    );
}

/// The README's release decides which list a run takes, read as the latest of the lists at or
/// before it, and for `unreleased` the newest; a README that names no release, a tag `nuc` cannot
/// place, or none at all is not decided, and so is a release before every list. The rules, the
/// sensors, and `nuc upgrade` hold a tree to the same list by `held_in`.
/// Verifies: API-gate-runs-lists-at-floor, API-check-lists-hold-all-gates, Q-1
/// Verifies: API-floor-at-v0-19-0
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
    let past = after(LATER);
    for (release, want) in [(older.release, older), (LATER, list), (past, list)] {
        let placed = Placed::At(release);
        assert_eq!(source(&lists, &placed), Ok(want), "{release}");
        assert_eq!(held_in(&lists, &placed), Some(want), "{release}");
    }
    assert_eq!(source(&lists, &Placed::Unreleased), Ok(list));
    for (placed, named) in [
        (Placed::NoReadme, "README.md is missing"),
        (Placed::Unreadable, "README.md cannot be read"),
        (Placed::NoLine, "README.md names no template release"),
        (
            Placed::Unplaceable("v9x".to_owned()),
            "README.md names v9x, which nuc cannot place",
        ),
        (
            Placed::At(Version(LATER.0 - 1, 0, 0)),
            "a newer nuc may carry one",
        ),
    ] {
        let refusal = source(&lists, &placed).expect_err("no list");
        assert!(
            refusal.contains(named) && refusal.ends_with(" — not decided"),
            "{refusal}"
        );
        assert_eq!(held_in(&lists, &placed), None, "{placed:?}");
    }
    // The binary carries the list of v0.19.0 alone: a tree of v0.19.0, of its patch, of v0.20.0,
    // which `nuc` knows and which changes no check, of one past all, and of `unreleased`, placed
    // at v0.20.0, takes it; one of v0.18.0, before the floor, takes none.
    let nineteen = LISTS
        .iter()
        .find(|list| list.release == RELEASE)
        .copied()
        .expect("the list of v0.19.0");
    let patch = |release: Version| Version(release.0, release.1, release.2 + 1);
    for (placed, want) in [
        (Placed::At(RELEASE), nineteen),
        (Placed::At(patch(RELEASE)), nineteen),
        (Placed::At(TWENTY), nineteen),
        (Placed::At(after(RELEASE)), nineteen),
        (Placed::Unreleased, nineteen),
    ] {
        assert_eq!(source(LISTS, &placed), Ok(want), "{placed:?}");
        assert_eq!(held_to(&placed), Some(want), "{placed:?}");
    }
    assert_eq!(list_for(patch(RELEASE)), Some(nineteen));
    assert_eq!(list_for(Version(0, 18, 0)), None);
    assert_eq!(crate::placement::newest(), TWENTY);
}

/// The release after the floor, which carries no list of its own, since its cut changes no check;
/// the test above holds it to `placement::newest`.
const TWENTY: Version = Version(0, 20, 0);

/// `nuc` carries the list of v0.19.0 and no list for a release before it.
/// Verifies: API-gate-runs-lists-at-floor §1
#[test]
fn nuc_carries_no_list_before_v0_19_0() {
    let releases: Vec<Version> = LISTS.iter().map(|list| list.release).collect();
    assert_eq!(releases, [RELEASE]);
}

/// The list of v0.19.0 is the checks of the last runner, [`RUNNER`], but for `docs/check-lists`:
/// the same entries in the same order, each with its label, its port, and its arguments, the entry
/// `Documentation consistency` without that rule and with every other of its rules; and it holds
/// every rule that reports at its release in one entry, but that one.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn the_list_of_v0_19_0_is_the_runner_s_without_docs_check_lists() {
    let dropped = rules::docs_check_lists::RULE_ID;
    let list = LISTS.iter().find(|list| list.release == RELEASE);
    let (runner, nineteen) = (RUNNER, list.expect("a list nuc carries").entries);
    assert_eq!(runner.len(), nineteen.len());
    let mut changed = Vec::new();
    for (old, new) in runner.iter().zip(nineteen) {
        assert_eq!(old.label, new.label);
        assert_eq!(
            (old.script, old.args, old.range),
            (new.script, new.args, new.range),
            "{}",
            new.label
        );
        if old.port == new.port {
            continue;
        }
        let (Port::Rules(old_rules), Port::Rules(new_rules)) = (old.port, new.port) else {
            panic!("{}: a port that is no entry of rules changed", new.label);
        };
        let kept: Vec<&str> = old_rules
            .iter()
            .copied()
            .filter(|id| *id != dropped)
            .collect();
        assert_eq!(new_rules, kept.as_slice(), "{}", new.label);
        assert_eq!(old_rules.len(), kept.len() + 1, "{}", new.label);
        changed.push(new.label);
    }
    assert_eq!(changed, ["Documentation consistency"]);
    let mut without = every_rule(runner);
    without.retain(|id| id != dropped);
    assert_eq!(every_rule(nineteen), without);
}

/// The list of every release `nuc` knows, and of a tree that says `unreleased`, labels the two
/// entries of the GitHub adapter by what they run, in the order the host loop ran them, and no
/// label of it names a file ending in `.sh` (API-gate-runs-lists-at-floor §7).
/// Verifies: API-gate-runs-lists-at-floor §7
#[test]
fn every_known_list_labels_the_adapter_by_what_it_runs() {
    let placed = crate::placement::KNOWN
        .iter()
        .map(|release| Placed::At(*release))
        .chain([Placed::Unreleased]);
    for placed in placed {
        let list = held_to(&placed).unwrap_or_else(|| panic!("{placed:?}: no list"));
        let adapter: Vec<&str> = list
            .entries
            .iter()
            .map(|entry| entry.label)
            .filter(|label| label.starts_with("github: "))
            .collect();
        assert_eq!(
            adapter,
            ["github: adapter check", "github: action refs sensor"],
            "{placed:?}"
        );
        for entry in list.entries {
            assert!(
                !entry.label.contains(".sh"),
                "{placed:?}: {} names a script",
                entry.label
            );
        }
    }
}

/// Each entry of each list that names a script of [`PORTED`] runs that script's port, or a part of
/// its rules and no other rule; an entry that names none runs no port of that table whole. So the
/// scripts a list ports are those its entries name, which `github/check-lists` reads.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn each_entry_names_the_script_it_ports() {
    for list in LISTS {
        for entry in list.entries {
            let port = entry.script.map(|script| (script, ported(script)));
            match (port, entry.port) {
                (Some((script, Some(Port::Rules(all)))), Port::Rules(runs)) => {
                    assert!(!runs.is_empty(), "{}", entry.label);
                    for id in runs {
                        assert!(
                            all.contains(id),
                            "{}: {id} is no rule of {script}",
                            entry.label
                        );
                    }
                }
                (Some((script, port)), _) => {
                    assert_eq!(port, Some(entry.port), "{}: {script}", entry.label);
                }
                (None, port) => {
                    assert!(
                        PORTED.iter().all(|(_, ported)| *ported != port),
                        "{}: names no script, though it runs one whole",
                        entry.label
                    );
                }
            }
        }
    }
}

/// `--only` finds an entry by its label, and a declared check that carries the label of one is not
/// decided.
/// Verifies: API-gate-runs-lists-at-floor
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

/// On a tree with `nuc.toml`, each hook answers its check: `pre-commit` 4, or 3 on the end of a
/// conflicted merge, and the others 3; without one, each passes, and a refusal stands either way.
/// Verifies: API-pre-push-names-uncommitted-paths, Q-1
#[test]
fn with_nuc_toml_each_hook_answers_its_check() {
    let all = |_: &HookRule| true;
    let state = |merging, checks| Commit {
        branch: Some("topic".to_owned()),
        merging,
        checks,
    };
    for checks in [true, false] {
        let push = Push {
            checks,
            ..Push::default()
        };
        let answers = [
            pre_commit(&state(false, checks), &all),
            pre_commit(&state(true, checks), &all),
            pre_merge_commit(&state(true, checks), &all),
            pre_push(&push, &all).answer,
        ];
        let want = if checks {
            [
                Answer::RunDocs,
                Answer::RunCheck,
                Answer::RunCheck,
                Answer::RunCheck,
            ]
        } else {
            [Answer::Pass, Answer::Pass, Answer::Pass, Answer::Pass]
        };
        assert_eq!(answers, want, "nuc.toml: {checks}");
        let on_main = Commit {
            branch: Some("main".to_owned()),
            checks,
            ..Commit::default()
        };
        assert!(matches!(pre_commit(&on_main, &all), Answer::Refuse(_)));
    }
}

/// Each list `nuc` carries names the first `nuc` that carries it, and a release past a list is
/// held to that list's. The list of v0.19.0 comes with 0.16.2, as the list of v0.17.0 did; a
/// release before the floor is held to none.
/// Verifies: API-gate-runs-lists-at-floor, API-upgrade-takes-up-from-floor
#[test]
fn each_list_names_the_first_nuc_that_carries_it() {
    for list in LISTS {
        assert!(carried_since(list.release).is_some(), "{}", list.release);
    }
    for (release, since) in [
        (RELEASE, Some(Version(0, 16, 2))),
        (Version(0, 19, 3), Some(Version(0, 16, 2))),
        (TWENTY, Some(Version(0, 16, 2))),
        (Version(0, 18, 0), None),
        (Version(0, 15, 5), None),
    ] {
        assert_eq!(carried_since(release), since, "{release}");
    }
}
