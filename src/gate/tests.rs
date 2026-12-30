//! The unit tests of the decisions of `nuc gate`.

use super::*;
use crate::config::Version;
use crate::host::file_name;
use crate::sense;

/// The report of `runs` as a run that printed it at the end wrote it on the standard error, and
/// whether a check failed.
fn report(runs: &[Ran], took: u64, form: Form) -> (Vec<u8>, bool) {
    let labels = runs.iter().map(|run| run.label.clone()).collect();
    let mut report = Report::new(labels, form);
    let mut out = Vec::new();
    for (n, run) in runs.iter().enumerate() {
        for (_, line) in report.ended(n, Vec::new(), run.clone()) {
            out.extend(line);
        }
    }
    let (due, end, failed) = report.end(took);
    assert!(due.is_empty(), "each check ended");
    out.extend(end);
    (out, failed)
}

/// A check of the plan that never ended fails at the end of the run, shown in its place in
/// the list with the checks after it that ended, and named under the failed ones, so that a
/// run whose other checks all passed does not pass.
/// Verifies: API-gate-runs-lists-per-release
#[test]
fn a_check_that_never_ended_fails_the_run() {
    let passed = |label: &str| Ran {
        label: label.to_owned(),
        seconds: Some(0),
        verdict: Verdict::Passed(format!("{label}\n").into_bytes()),
        sensor: false,
    };
    let labels = ["A", "B", "C"].map(str::to_owned).to_vec();
    let mut report = Report::new(labels, Form::Default);
    assert_eq!(report.ended(0, Vec::new(), passed("A")).len(), 1);
    assert!(
        report
            .ended(2, b"finding\n".to_vec(), passed("C"))
            .is_empty()
    );
    let (due, end, failed) = report.end(0);
    assert!(failed);
    assert_eq!(
        due,
        [
            (Vec::new(), format!("\n==> B\n{NEVER_ENDED}").into_bytes()),
            (
                b"finding\n".to_vec(),
                b"ok: C (0 s) \xe2\x80\x94 C\n".to_vec()
            ),
        ]
    );
    assert_eq!(
        String::from_utf8(end).expect("UTF-8"),
        "\nSlowest: A, 0 s; the run took 0 s.\nFAILED:\n  - B\n"
    );
}

/// Each check's findings and line are due once it and every check before it in the list have
/// ended, in the order of the list, whatever order the checks end in; what is due, put
/// together, and the end are byte for byte the report of a run that printed it at the end.
/// Verifies: API-gate-runs-lists-per-release
#[test]
fn the_report_shows_each_check_once_every_check_before_it_has_ended() {
    let check = |label: &str, seconds: u64, verdict: Verdict| Ran {
        label: label.to_owned(),
        seconds: Some(seconds),
        verdict,
        sensor: false,
    };
    let runs = [
        check("A", 0, Verdict::Failed(b"why\n".to_vec())),
        check("B", 9, Verdict::Passed(b"b\n".to_vec())),
        check("C", 9, Verdict::Passed(b"c\n".to_vec())),
        check("D", 1, Verdict::Failed(b"d\n".to_vec())),
    ];
    let findings = |n: usize| format!("finding {n}\n").into_bytes();
    for form in [Form::Default, Form::Verbose, Form::Findings] {
        for order in [[0, 1, 2, 3], [3, 1, 0, 2], [2, 3, 1, 0], [1, 0, 3, 2]] {
            let labels = runs.iter().map(|run| run.label.clone()).collect();
            let mut printing = Report::new(labels, form);
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let mut shown = 0;
            for (i, &n) in order.iter().enumerate() {
                let due = printing.ended(n, findings(n), runs[n].clone());
                for (found, line_) in due {
                    assert_eq!(found, findings(shown), "{order:?}");
                    assert_eq!(line_, in_form(&runs[shown], form), "{order:?}");
                    out.extend(found);
                    err.extend(line_);
                    shown += 1;
                }
                // Shown are all checks up to the first that has not ended.
                let waiting = (0..runs.len()).find(|k| !order[..=i].contains(k));
                assert_eq!(shown, waiting.unwrap_or(runs.len()), "{order:?} after {n}");
            }
            let (due, end, failed) = printing.end(7);
            assert!(due.is_empty(), "{order:?}");
            err.extend(end);
            assert!(failed);
            assert_eq!(out, (0..runs.len()).flat_map(findings).collect::<Vec<u8>>());
            assert_eq!(err, report(&runs, 7, form).0, "{order:?}");
        }
    }
}

#[test]
fn the_declared_checks_follow_the_list_and_a_label_of_the_list_is_not_decided() {
    let text = "minimum = \"0.3.0\"\nrules = []\n[[check]]\nlabel = \"Format\"\n\
                run = [\"cargo\", \"fmt\"]\n";
    let checks = crate::config::load(text, Version(0, 3, 0))
        .expect("read")
        .checks;
    let workflow = b"jobs:\n  build:\n    steps:\n      - run: cargo fmt\n";
    let planned = declared(Ok(&checks), Ok(Some(workflow)));
    assert_eq!(planned.len(), 1);
    assert_eq!(planned[0].label, "Format");
    assert_eq!(planned[0].how, How::Declared(checks[0].clone()));
    assert!(!planned[0].sensor);
    assert_eq!(
        declared(Ok(&checks), Ok(None))[0].how,
        How::Unmatched(checks_declared::finding(&checks[0]))
    );
    assert!(matches!(
        &declared(Ok(&checks), Err("unreadable"))[0].how,
        How::Failed(why) if why == "nuc: unreadable; the check cannot be held to a step of CI\n"
    ));
    let failed = declared(Err("why"), Ok(Some(workflow)));
    assert_eq!(failed[0].label, UNREAD);
    assert_eq!(failed[0].how, How::Failed("nuc: why\n".to_owned()));
    // Without `.github/`, each check runs held to nothing, and an unread nuc.toml fails alike.
    assert_eq!(unheld(Ok(&checks))[0].how, How::Declared(checks[0].clone()));
    assert_eq!(unheld(Err("why")), failed);
    let entries = lists::LISTS[0].entries;
    let format = text.replace("\"Format\"", "\"Budget check\"");
    let clashing = crate::config::load(&format, Version(0, 3, 0))
        .expect("read")
        .checks;
    assert_eq!(
        clash(entries, &clashing),
        Err(
            "nuc.toml:3: the check 'Budget check' carries the label of an entry of the list nuc \
             carries, and a label names one check — not decided"
                .to_owned()
        )
    );
    assert_eq!(clash(entries, &checks), Ok(()));
    // The label of the check a split adds names no declared check either.
    let split = text.replace("\"Format\"", &format!("\"{}\"", lists::SPLIT_CHECK_LISTS));
    let split = crate::config::load(&split, Version(0, 3, 0))
        .expect("read")
        .checks;
    assert!(
        clash(entries, &split).is_err_and(|why| why.contains("a run under --ci with --only adds")),
        "{:?}",
        clash(entries, &split)
    );
}

#[test]
fn the_job_count_is_a_number_from_one_up_or_the_processors() {
    assert_eq!(jobs(None, 8), Ok(8));
    assert_eq!(jobs(Some(""), 8), Ok(8));
    assert_eq!(jobs(None, 0), Ok(1));
    assert_eq!(jobs(Some("1"), 8), Ok(1));
    assert_eq!(jobs(Some("40"), 8), Ok(40));
    for refused in [
        "0",
        "01",
        "-1",
        "+2",
        " 2",
        "2 ",
        "four",
        "1.5",
        "99999999999999999999999",
    ] {
        assert_eq!(
            jobs(Some(refused), 8),
            Err(format!(
                "NUC_GATE_JOBS is '{refused}', not a number of checks from 1 up — not decided"
            )),
            "{refused}"
        );
    }
}

#[test]
fn the_report_words_each_check_as_the_runner_does() {
    let runs = [
        Ran {
            label: "Self-test".to_owned(),
            seconds: None,
            verdict: Verdict::Skipped(b"skipped \xe2\x80\x94 nuc.toml leaves off a/b\n".to_vec()),
            sensor: false,
        },
        Ran {
            label: "A".to_owned(),
            seconds: Some(2),
            verdict: Verdict::Passed(b"first\nlast\n\n".to_vec()),
            sensor: false,
        },
        Ran {
            label: "B".to_owned(),
            seconds: Some(1),
            verdict: Verdict::Failed(b"why".to_vec()),
            sensor: false,
        },
    ];
    let (text, failed) = report(&runs, 3, Form::Default);
    let text = String::from_utf8(text).expect("UTF-8");
    assert!(failed);
    assert_eq!(
        text,
        "ok: Self-test — skipped — nuc.toml leaves off a/b\n\
         ok: A (2 s) — last\n\n==> B (1 s)\nwhy\n\
         Slowest: A, 2 s; the run took 3 s.\nFAILED:\n  - B\n"
    );
    let (text, failed) = report(&runs[..2], 2, Form::Verbose);
    let text = String::from_utf8(text).expect("UTF-8");
    assert!(!failed);
    assert!(
        text.starts_with(
            "\n==> Self-test\nskipped — nuc.toml leaves off a/b\n\
             \n==> A (2 s)\nfirst\nlast\n\n\n"
        ),
        "{text}"
    );
    assert!(text.ends_with("All checks passed.\n"), "{text}");
}

#[test]
fn a_sensor_shows_its_first_line_and_how_many_more_it_has() {
    let sensor = |printed: &str| Ran {
        label: "S".to_owned(),
        seconds: Some(0),
        verdict: Verdict::Passed(printed.as_bytes().to_vec()),
        sensor: true,
    };
    let runs = [
        sensor("head\n  - one\n\n  - two\n"),
        sensor("head\n  - one\n"),
        sensor("head\n"),
        sensor(""),
    ];
    let (text, _) = report(&runs, 0, Form::Default);
    let text = String::from_utf8(text).expect("UTF-8");
    assert_eq!(
        text,
        "sensor: S (0 s) — head (+2 lines; --verbose shows them)\n\
         sensor: S (0 s) — head (+1 line; --verbose shows them)\n\
         sensor: S (0 s) — head\nsensor: S (0 s)\n\n\
         Slowest: S, 0 s; the run took 0 s.\nAll checks passed.\n"
    );
    let check = Ran {
        label: "C".to_owned(),
        seconds: Some(0),
        verdict: Verdict::Passed(b"skipped x\nSKIP y\nlast\n".to_vec()),
        sensor: false,
    };
    let (text, _) = report(&[check], 0, Form::Default);
    let text = String::from_utf8(text).expect("UTF-8");
    assert!(
        text.starts_with("ok: C (0 s) — last\n    skipped x\n    SKIP y\n\n"),
        "{text}"
    );
}

/// With `--findings`, a check that failed shows all it printed, a check that skipped something
/// shows its default lines, whether it was skipped as an entry or printed a line that holds `skip`
/// in any case, last or not; a check that passed and skipped nothing, and a sensor that did not
/// fail, even one that printed `skip`, show nothing; the end stands as by default, and a green run
/// without a skipped check prints it alone; the slowest check is named though it shows nothing. A
/// sensor whose first line reports findings shows all it printed, and one reporting 0 nothing.
/// Verifies: API-gate-findings-shows-sensor-findings
#[test]
fn the_findings_form_shows_the_failed_and_skipped_checks_and_the_end() {
    let ran = |label: &str, verdict: Verdict, sensor: bool| Ran {
        label: label.to_owned(),
        seconds: Some(1),
        verdict,
        sensor,
    };
    let passed = |printed: &str| Verdict::Passed(printed.as_bytes().to_vec());
    let runs = [
        Ran {
            seconds: None,
            ..ran(
                "Off",
                Verdict::Skipped(b"skipped \xe2\x80\x94 x\n".to_vec()),
                false,
            )
        },
        ran("Quiet", passed("all good\n"), false),
        ran("Mid", passed("SKIP y\nlast\n"), false),
        ran("Last", passed("first\nSkipped: z\n"), false),
        ran("Red", Verdict::Failed(b"why\n".to_vec()), false),
        ran("Sense", passed("head\nskipped w\n"), true),
        ran(
            "Found",
            passed("S (a..b): 10 finding(s) for the reviewer \u{2014} x:\n  - y\n"),
            true,
        ),
        ran(
            "Zero",
            passed("S: 0 finding(s) for the reviewer\n  - z\n"),
            true,
        ),
        ran(
            "Held",
            Verdict::Skipped(b"S: 1 finding(s) for the reviewer\n  - h\n".to_vec()),
            true,
        ),
        ran("Sore", Verdict::Failed(b"bad\n".to_vec()), true),
    ];
    let (text, failed) = report(&runs, 3, Form::Findings);
    assert!(failed);
    assert_eq!(
        String::from_utf8(text).expect("UTF-8"),
        "ok: Off \u{2014} skipped \u{2014} x\n\
         ok: Mid (1 s) \u{2014} last\n    SKIP y\n\
         ok: Last (1 s) \u{2014} Skipped: z\n\
         \n==> Red (1 s)\nwhy\n\
         \n==> Found (1 s)\nS (a..b): 10 finding(s) for the reviewer \u{2014} x:\n  - y\n\
         \n==> Held (1 s)\nS: 1 finding(s) for the reviewer\n  - h\n\
         \n==> Sore (1 s)\nbad\n\
         \nSlowest: Quiet, 1 s; the run took 3 s.\nFAILED:\n  - Red\n  - Sore\n"
    );
    let green = [runs[1].clone(), runs[5].clone(), runs[7].clone()];
    let (text, failed) = report(&green, 1, Form::Findings);
    assert!(!failed);
    assert_eq!(
        String::from_utf8(text).expect("UTF-8"),
        "\nSlowest: Quiet, 1 s; the run took 1 s.\nAll checks passed.\n"
    );
}

/// The table names no release by a literal: every entry ports its script from the earliest
/// release `nuc` decides on.
/// Verifies: API-gate-runs-lists-per-release
#[test]
fn the_table_names_no_release_by_a_literal() {
    let source = include_str!("../gate.rs");
    let table = source
        .split_once("pub const PORTED")
        .and_then(|(_, rest)| rest.split_once("\n];\n"))
        .map(|(table, _)| table)
        .expect("the table");
    assert!(!table.contains("Version("), "{table}");
}

/// The table holds: each mapped rule is a rule `nuc` knows, which `tests/releases.tsv`
/// places in the same script, not gone before v0.11.0; each sensor is one `nuc sense` knows,
/// of its script under `scripts/` or a host's directory, its entries one after another; every
/// rule that table places in a script of the table, and every sensor, stands in it; and the
/// shell lint is none of them.
/// Verifies: API-gate-runs-lists-per-release, ARCH-rules-ported-gh-for-settings
#[test]
fn the_table_names_rules_nuc_knows_and_sensors_nuc_sense_knows() {
    let rows: Vec<Vec<&str>> = include_str!("../../tests/releases.tsv")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').collect())
        .collect();
    let mut named = Vec::new();
    for (script, port) in PORTED {
        match port {
            Port::Rules(table) => {
                for id in *table {
                    assert!(crate::rules::find(id).is_some(), "{id}: no rule nuc knows");
                    let row = rows
                        .iter()
                        .find(|row| row[0] == *id)
                        .unwrap_or_else(|| panic!("{id}: no row of releases.tsv"));
                    assert_eq!(row[1], *script, "{id}");
                    assert_ne!(row[3], "gone", "{id}");
                    named.push(*id);
                }
            }
            Port::Sensor { name, .. } => {
                assert!(
                    sense::find(name).is_some(),
                    "{name}: no sensor nuc sense knows"
                );
                let in_host = script
                    .strip_prefix("scripts/host/")
                    .and_then(|rest| rest.split_once('/'))
                    .is_some_and(|(host, file)| {
                        !host.is_empty() && file == format!("sensor-{name}.sh")
                    });
                assert!(
                    *script == format!("scripts/sensor-{name}.sh") || in_host,
                    "{script}: not the script of {name}"
                );
            }
            Port::Fixups => {
                let table = format!(
                    "{}.txt",
                    file_name(script).strip_suffix(".sh").expect("a script")
                );
                let (_, text) = PASS_TABLES
                    .iter()
                    .find(|(name, _)| *name == table)
                    .unwrap_or_else(|| panic!("{script}: no copy tests/passes/{table}"));
                if let Err(why) = passes_without_a_pull_request(text) {
                    panic!("{script}: {why}");
                }
            }
        }
    }
    assert_eq!(
        unnamed(&rows, PORTED),
        Vec::<&str>::new(),
        "not in the table"
    );
    for sensor in sense::ALL {
        // A sensor of nuc's own has no script, and no list runs the repository settings sensor,
        // which starts gh on instruction alone (ARCH-rules-ported-gh-for-settings §12).
        let on_instruction = sensor.name == sense::repo_settings::SENSOR.name;
        let own = usize::from(!sense::OWN.contains(&sensor.name) && !on_instruction);
        let entries = PORTED
            .iter()
            .filter(|(_, port)| *port == Port::Sensor { name: sensor.name })
            .count();
        assert_eq!(entries, own, "{}: entries in the table", sensor.name);
    }
    assert!(
        PORTED
            .iter()
            .all(|(script, _)| *script != "scripts/check-shell.sh")
    );
}

/// The copies under `tests/passes/` of the template's tables of the scripts the table maps
/// to a pass, each pinned in `tests/passes.blobs`.
const PASS_TABLES: [(&str, &str); 1] = [(
    "check-fixups.txt",
    include_str!("../../tests/passes/check-fixups.txt"),
)];

/// Why a table of the template's fixtures does not hold its script to a pass without
/// arguments: a case without a pull request into `main`, which passes no arguments, or names
/// another branch to go into, that does not pass by the key `history/check:none`, or no case
/// without arguments at all. A case is a line whose first field is `pass` or `fail`, of the
/// fields `<want> | <key> | <name> | <arguments> | <history>`, `-` for no arguments.
fn passes_without_a_pull_request(table: &str) -> Result<usize, String> {
    let mut bare = 0;
    for line in table.lines() {
        let fields: Vec<&str> = line.split(" | ").collect();
        let [want @ ("pass" | "fail"), key, name, args, ..] = fields[..] else {
            continue;
        };
        let into = args.split(' ').next().unwrap_or_default();
        if args != "-" && into == "main" {
            continue;
        }
        if (want, key) != ("pass", "history/check:none") {
            return Err(format!(
                "the case '{name}', without a pull request into main, is '{want} | {key}'"
            ));
        }
        bare += usize::from(args == "-");
    }
    if bare == 0 {
        return Err("no case without arguments".to_owned());
    }
    Ok(bare)
}

/// The table of the fixups check holds it to a pass: its one case without arguments passes by
/// the key `history/check:none`, as do its cases into another branch. A copy whose case
/// without arguments fails, or that has none, does not.
/// Verifies: API-gate-runs-lists-per-release
#[test]
fn a_pass_is_held_to_the_cases_of_its_table_without_a_pull_request() {
    let (_, text) = PASS_TABLES[0];
    assert_eq!(passes_without_a_pull_request(text), Ok(1));
    let bare = "pass | history/check:none | without a pull request, a fixup is not judged | - |";
    assert!(text.contains(bare), "{text}");
    let failing = text.replace(bare, &bare.replacen("pass", "fail", 1));
    assert!(passes_without_a_pull_request(&failing).is_err());
    let judged = text.replace(
        bare,
        &bare.replace("history/check:none", "history/check:passed"),
    );
    assert!(passes_without_a_pull_request(&judged).is_err());
    let none = text.replace(bare, "");
    assert_eq!(
        passes_without_a_pull_request(&none),
        Err("no case without arguments".to_owned())
    );
    for into in [
        "pass | history/check:none | a pull request into a feat/ branch carries a fixup |",
        "pass | history/check:none | a branch whose name starts with main is not main |",
    ] {
        assert!(text.contains(into), "{into}");
        let failing = text.replace(into, &into.replacen("pass", "fail", 1));
        assert!(passes_without_a_pull_request(&failing).is_err(), "{into}");
    }
}

/// The rules that `releases.tsv` places in a script whose rules the table maps, not gone, that
/// `table` does not name.
fn unnamed<'a>(rows: &[Vec<&'a str>], table: &[(&str, Port)]) -> Vec<&'a str> {
    let named: Vec<&str> = table
        .iter()
        .flat_map(|(_, port)| match port {
            Port::Rules(rules) => rules.to_vec(),
            Port::Sensor { .. } | Port::Fixups => Vec::new(),
        })
        .collect();
    rows.iter()
        .filter(|row| {
            table
                .iter()
                .any(|(script, port)| *script == row[1] && matches!(port, Port::Rules(_)))
                && row[3] != "gone"
                && !named.contains(&row[0])
        })
        .map(|row| row[0])
        .collect()
}

/// A rule the table named stays held, whatever release its bash changed at: the table without
/// `docs/adr-refs`, `docs/prose-width`, or `budget/size` fails.
#[test]
fn the_table_without_a_rule_it_named_fails() {
    let rows: Vec<Vec<&str>> = include_str!("../../tests/releases.tsv")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').collect())
        .collect();
    for dropped in ["docs/adr-refs", "docs/prose-width", "budget/size"] {
        let table: Vec<(&str, Port)> = PORTED
            .iter()
            .map(|&(script, port)| match port {
                Port::Rules(rules) => {
                    let kept: Vec<&'static str> =
                        rules.iter().copied().filter(|id| *id != dropped).collect();
                    (script, Port::Rules(Box::leak(kept.into_boxed_slice())))
                }
                Port::Sensor { .. } | Port::Fixups => (script, port),
            })
            .collect();
        assert_eq!(unnamed(&rows, &table), [dropped]);
    }
}

/// Verifies: API-branch-handoff-fills-measures
/// The record names the tree and the seconds on one line, and reads back; anything else is no
/// record (§1).
#[test]
fn a_record_names_the_tree_and_the_seconds() {
    let line = record("4b825dc642cb6eb9a060e54bf8d69288fbee4904", 42);
    assert_eq!(line, "4b825dc642cb6eb9a060e54bf8d69288fbee4904 42\n");
    assert_eq!(
        recorded(line.as_bytes()),
        Some(("4b825dc642cb6eb9a060e54bf8d69288fbee4904".to_owned(), 42))
    );
    for broken in [
        "",
        "abc 1",
        "abc 1\nmore\n",
        "XYZ 1\n",
        "abc x\n",
        " 1\n",
        "abc \n",
    ] {
        assert_eq!(recorded(broken.as_bytes()), None, "{broken:?}");
    }
}
