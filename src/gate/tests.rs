//! The unit tests of the decisions of `nuc gate`.

use super::*;
use crate::catalogue::{BLOBS, HOST_BLOBS, TEMPLATE, host_blobs};
use crate::host::file_name;
use crate::rules::{HOOK_PINS, RELEASES};
use crate::runner::read_list;

/// The report of `runs` as a run that printed it at the end wrote it on the standard error, and
/// whether a check failed.
fn report(runs: &[Ran], took: u64, verbose: bool) -> (Vec<u8>, bool) {
    let labels = runs.iter().map(|run| run.label.clone()).collect();
    let mut report = Report::new(labels, verbose);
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
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn a_check_that_never_ended_fails_the_run() {
    let passed = |label: &str| Ran {
        label: label.to_owned(),
        seconds: Some(0),
        verdict: Verdict::Passed(format!("{label}\n").into_bytes()),
        sensor: false,
    };
    let labels = ["A", "B", "C"].map(str::to_owned).to_vec();
    let mut report = Report::new(labels, false);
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
/// Verifies: API-gate-reads-closed-runner-forms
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
    for verbose in [false, true] {
        for order in [[0, 1, 2, 3], [3, 1, 0, 2], [2, 3, 1, 0], [1, 0, 3, 2]] {
            let labels = runs.iter().map(|run| run.label.clone()).collect();
            let mut printing = Report::new(labels, verbose);
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let mut shown = 0;
            for (i, &n) in order.iter().enumerate() {
                let due = printing.ended(n, findings(n), runs[n].clone());
                for (found, line_) in due {
                    assert_eq!(found, findings(shown), "{order:?}");
                    assert_eq!(line_, line(&runs[shown], verbose), "{order:?}");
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
            assert_eq!(err, report(&runs, 7, verbose).0, "{order:?}");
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
    let list = read_list(b"run \"Docs\" scripts/check-docs.sh\nrun \"Format\" scripts/f.sh\n")
        .expect("read");
    assert_eq!(
        clash(&list, &checks),
        Err(
            "nuc.toml:3: the check 'Format' carries the label of line 2 of \
             scripts/check-all.sh, and a label names one check — not decided"
                .to_owned()
        )
    );
    assert_eq!(clash(&list[..1], &checks), Ok(()));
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

const LIST: &[u8] = b"#!/usr/bin/env bash\nrun() {\n  :\n}\n\
    run \"Documentation self-test\" scripts/test-check-docs.sh\n\
    \trun  \"Documentation consistency\"  scripts/check-docs.sh \n";

/// The rules the table names for a script at every release.
fn rules_of(script: &str) -> Vec<String> {
    let Some(Port::Rules(table)) = ported(script) else {
        panic!("{script} maps to rules");
    };
    table.iter().map(|id| (*id).to_owned()).collect()
}

/// The list of one line that runs `script`, which may lie under `scripts/host/`, where the
/// runner's host loop runs it.
fn line_of(script: &str) -> Vec<Line> {
    let mut list = read_list(b"run \"C\" scripts/c.sh\n").expect("readable");
    script.clone_into(&mut list[0].script);
    list
}

fn docs_on() -> Vec<String> {
    rules_of("scripts/check-docs.sh")
}

const NEWEST: Placed = Placed::At(HOOK_PINS);

/// The template's blob of every ported script at `release`, and of each library it sources,
/// as a tree that carries each unchanged; none for a script that release lacks.
fn kept(release: Version) -> Blobs {
    PORTED
        .iter()
        .filter_map(|(script, _)| TEMPLATE.files(release, script))
        .flatten()
        .map(|(file, blob)| (file, Ok(blob.to_owned())))
        .collect()
}

/// The plan of a tree that carries the template's scripts of the release it is placed at.
fn planned(
    list: &[Line],
    turned_on: Option<&[String]>,
    placed: Placed,
) -> Result<Vec<Check>, String> {
    let release = match placed {
        Placed::At(release) => release,
        _ => newest(),
    };
    plan_of(list, turned_on, placed.clone(), &kept(release))
}

/// The plan, or the label and why of its first line that runs as bash.
fn plan_of(
    list: &[Line],
    turned_on: Option<&[String]>,
    placed: Placed,
    blobs: &Blobs,
) -> Result<Vec<Check>, String> {
    let plan = super::plan(&TEMPLATE, list, turned_on, &placed, blobs);
    let first = plan.iter().find_map(|check| match &check.how {
        How::Bash { why, .. } => Some(format!("{}: {why}", check.label)),
        _ => None,
    });
    first.map_or(Ok(plan), Err)
}

#[test]
fn a_ported_check_runs_in_process_only_where_every_rule_is_on() {
    let list = read_list(LIST).expect("readable");
    let on = docs_on();
    let plan = planned(&list, Some(&on), NEWEST).expect("planned");
    assert_eq!(
        plan[0].how,
        How::Skipped("nuc gate runs scripts/check-docs.sh in-process".to_owned())
    );
    // Every rule the script of v0.12.0 has: docs/check-tables comes at v0.13.0.
    let of_release: Vec<&str> = on
        .iter()
        .map(String::as_str)
        .filter(|id| *id != "docs/check-tables")
        .collect();
    assert_eq!(on.len(), of_release.len() + 1);
    assert!(matches!(&plan[1].how, How::InProcess(rules) if *rules == of_release));
    // nuc.toml unreadable: in-process, where the check fails on it.
    assert!(planned(&list, None, NEWEST).is_ok());
    let off: Vec<String> = on.iter().skip(1).cloned().collect();
    let refusal = planned(&list, Some(&off), NEWEST).expect_err("as bash");
    assert!(
        refusal.starts_with("Documentation self-test: ") && refusal.contains(&on[0]),
        "{refusal}"
    );
}

#[test]
fn a_line_with_arguments_or_a_script_nuc_does_not_port_runs_as_bash() {
    let on = docs_on();
    for (text, why) in [
        (
            &b"run \"D\" scripts/check-docs.sh --x\n"[..],
            "in-process only without arguments",
        ),
        (b"run \"S\" scripts/check-shell.sh\n", "in-process nowhere"),
        (
            b"run \"T\" scripts/test-check-shell.sh\n",
            "in-process nowhere",
        ),
    ] {
        let list = read_list(text).expect("readable");
        let refusal = planned(&list, Some(&on), NEWEST).expect_err("as bash");
        assert!(refusal.contains(why), "{refusal}");
    }
}

#[test]
fn a_self_test_is_skipped_only_where_a_line_runs_its_script_in_process() {
    let on = docs_on();
    let alone = read_list(b"run \"T\" scripts/test-check-docs.sh\n").expect("readable");
    let refusal = planned(&alone, Some(&on), NEWEST).expect_err("as bash");
    assert!(
        refusal.contains("no line of the list runs scripts/check-docs.sh in-process"),
        "{refusal}"
    );
    let list = read_list(LIST).expect("readable");
    let refusal = planned(&list, Some(&on), Placed::NoReadme).expect_err("as bash");
    assert!(
        refusal.starts_with("Documentation self-test: ")
            && refusal.contains("cannot place the template release"),
        "{refusal}"
    );
}

#[test]
fn the_report_words_each_check_as_the_runner_does() {
    let runs = [
        Ran {
            label: "Self-test".to_owned(),
            seconds: None,
            verdict: Verdict::Skipped(skipped("nuc gate runs scripts/a.sh in-process").into()),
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
    let (text, failed) = report(&runs, 3, false);
    let text = String::from_utf8(text).expect("UTF-8");
    assert!(failed);
    assert_eq!(
        text,
        "ok: Self-test — skipped — nuc gate runs scripts/a.sh in-process; CI runs it\n\
         ok: A (2 s) — last\n\n==> B (1 s)\nwhy\n\
         Slowest: A, 2 s; the run took 3 s.\nFAILED:\n  - B\n"
    );
    let (text, failed) = report(&runs[..2], 2, true);
    let text = String::from_utf8(text).expect("UTF-8");
    assert!(!failed);
    assert!(
        text.starts_with(
            "\n==> Self-test\nskipped — nuc gate runs scripts/a.sh in-process; CI runs it\n\
             \n==> A (2 s)\nfirst\nlast\n\n\n"
        ),
        "{text}"
    );
    assert!(text.ends_with("All checks passed.\n"), "{text}");
}

/// The table holds: each mapped rule is a rule `nuc` knows, which `tests/parity/releases.tsv`
/// places in the same script, not gone before v0.11.0; each sensor is one `nuc sense` knows,
/// of its script under `scripts/` or a host's directory, its entries one after another; every
/// rule that table places in a script of the table, and every sensor, stands in it; and the
/// shell lint is none of them. The release a rule or a sensor reports from is its own, which
/// `tests/releases.rs` holds to its row.
/// Verifies: API-gate-reads-closed-runner-forms, ARCH-rules-git-gate-runs-bash
#[test]
fn the_table_names_rules_nuc_knows_and_sensors_nuc_sense_knows() {
    let rows: Vec<Vec<&str>> = include_str!("../../tests/parity/releases.tsv")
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
            Port::Pass(since, _) => {
                assert!(*since > EARLIEST, "{script}: a pass from v{since}");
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
                if let Err(why) = copied_since(PASS_BLOBS, &table, BLOBS, script) {
                    panic!("{why}");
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
        if let Err(why) = sensor_entries(PORTED, sensor.name, sensor.since) {
            panic!("{why}");
        }
    }
    assert_eq!(ported("scripts/check-shell.sh"), None);
}

/// Why the entries of the sensor `name` in `table` do not port it from `since` on, the release
/// `nuc sense` reports it from: one after another, each but the last up to the release that
/// moved it and the last without one, the first one's script carried by the blob list from
/// `since`, and each next one's from the release that moved the one before.
fn sensor_entries(table: &[(&str, Port)], name: &str, since: Version) -> Result<(), String> {
    let mut entries: Vec<(&str, Option<Version>)> = table
        .iter()
        .filter_map(|(script, port)| match *port {
            Port::Sensor { name: n, moved } if n == name => Some((*script, moved)),
            _ => None,
        })
        .collect();
    entries.sort_by_key(|(_, moved)| (moved.is_none(), *moved));
    let carried_from = |script: &str| {
        TEMPLATE
            .lines()
            .filter(|(_, _, file, _)| file == script)
            .map(|(release, ..)| release)
            .min()
    };
    let Some((first, _)) = entries.first() else {
        return Err(format!("{name}: no entry in the table"));
    };
    if carried_from(first) != Some(since) {
        return Err(format!(
            "{name}: the blob list carries {first} not from v{since}, the release nuc sense \
             reports it from"
        ));
    }
    for pair in entries.windows(2) {
        let ((_, moved), (next, _)) = (pair[0], pair[1]);
        if moved.is_none() || carried_from(next) != moved {
            return Err(format!(
                "{name}: the entry of {next} does not follow the one before it"
            ));
        }
    }
    match entries.last() {
        Some((_, Some(moved))) => Err(format!("{name}: its last entry ends before v{moved}")),
        _ => Ok(()),
    }
}

/// The copies under `tests/passes/` of the template's tables of the scripts the table maps
/// to a pass, each pinned in `tests/passes.blobs`, which `scripts/check-parity.sh` holds to
/// the template's tag.
const PASS_TABLES: [(&str, &str); 1] = [(
    "check-fixups.txt",
    include_str!("../../tests/passes/check-fixups.txt"),
)];

/// The pins of the copies under `tests/passes/`, `<release> <blob> <file>` a line.
const PASS_BLOBS: &str = include_str!("../../tests/passes.blobs");

/// Why the copy `table`, pinned in `pins`, is older than the newest release of the blob list
/// `carried` with a line of `script`: a pass whose script the gate accepts at a later release
/// would be held to the cases of an older table. None where no release has a line of it.
fn copied_since(
    pins: &str,
    table: &str,
    carried: &'static str,
    script: &str,
) -> Result<(), String> {
    let copied = pins
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .find_map(|line| {
            let mut fields = line.split(' ');
            let release = Version::parse(fields.next()?.strip_prefix('v')?)?;
            (fields.nth(1)? == table).then_some(release)
        })
        .ok_or_else(|| format!("tests/passes.blobs: no line of {table}"))?;
    let accepted = Catalogue::new(carried)
        .lines()
        .filter(|(_, _, file, _)| file == script)
        .map(|(release, ..)| release)
        .max();
    match accepted {
        Some(newest) if newest > copied => Err(format!(
            "tests/passes/{table} is the copy of v{copied}, older than v{newest}, the newest \
             release whose {script} nuc gate passes: copy it anew from that tag"
        )),
        _ => Ok(()),
    }
}

/// The copy of a pass's table is no older than the newest release whose script the gate
/// accepts: the pin of v0.13.2 holds over the lines of v0.13.0 to v0.13.2, and fails over a
/// line of v0.13.3; the pin `nuc` carries holds over its own list; a table without a pin fails.
#[test]
fn the_copy_of_a_pass_s_table_is_no_older_than_the_script_the_gate_accepts() {
    let pins = "# a comment\n\nv0.13.2 b3d588942203995ca8ca2e780c0375239b1cb797 check-fixups.txt\n";
    let table = "check-fixups.txt";
    assert_eq!(
        copied_since(pins, table, FIXUPS_CARRIED, FIXUPS_SCRIPT),
        Ok(())
    );
    assert_eq!(
        copied_since(PASS_BLOBS, table, BLOBS, FIXUPS_SCRIPT),
        Ok(())
    );
    let later: &'static str = Box::leak(
        format!(
            "{FIXUPS_CARRIED}v0.13.3 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh\n"
        )
        .into_boxed_str(),
    );
    assert!(
        copied_since(pins, table, later, FIXUPS_SCRIPT)
            .is_err_and(|why| why.contains("older than v0.13.3")),
    );
    assert!(copied_since(pins, "other.txt", FIXUPS_CARRIED, FIXUPS_SCRIPT).is_err());
}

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
/// Verifies: API-gate-reads-closed-runner-forms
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
            Port::Sensor { .. } | Port::Pass(..) => Vec::new(),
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
    let rows: Vec<Vec<&str>> = include_str!("../../tests/parity/releases.tsv")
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
                Port::Sensor { .. } | Port::Pass(..) => (script, port),
            })
            .collect();
        assert_eq!(unnamed(&rows, &table), [dropped]);
    }
}

/// The gate names a rule for a script of a release by the release the rule reports from, which
/// the rule names itself: the GitHub adapter's rules, of v0.13.1, for none of v0.13.0 and for
/// each of v0.13.1. An ID no rule has stays named at every release, and a plan whose
/// `nuc.toml` turns on every rule of `nuc` runs the script as bash, naming that ID.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn a_rule_is_named_from_the_release_the_rule_reports_from() {
    let (v0_13_0, v0_13_1) = (Version(0, 13, 0), Version(0, 13, 1));
    let Some(Port::Rules(github)) = ported("scripts/host/github/check-github.sh") else {
        panic!("the adapter's check maps to rules");
    };
    for id in github {
        assert_eq!(crate::rules::find(id).map(|rule| rule.since), Some(v0_13_1));
    }
    assert_eq!(rules_at(github, v0_13_0), Vec::<&str>::new());
    assert_eq!(rules_at(github, v0_13_1), github);
    let stale = ["docs/links", "docs/nothing"];
    assert_eq!(rules_at(&stale, EARLIEST), stale);
    let every: Vec<String> = crate::rules::ALL
        .iter()
        .map(|rule| rule.id.to_owned())
        .collect();
    let named = rules_at(&stale, v0_13_1);
    assert_eq!(first_off(&named, Some(&every)), Some("docs/nothing"));
}

#[test]
fn an_unread_list_names_a_newer_nuc_only_past_the_newest_release() {
    let Version(major, minor, patch) = newest();
    let why = || String::from("cannot read it — not decided");
    let newer = unread_list(why(), &Placed::At(Version(major, minor, patch + 1)));
    assert!(newer.starts_with("cannot read it — not decided; README.md names"));
    assert!(newer.ends_with(config::INSTALL), "{newer}");
    for placed in [
        Placed::At(newest()),
        Placed::At(EARLIEST),
        Placed::NoLine,
        Placed::NoReadme,
        Placed::Unplaceable(String::new()),
        Placed::Before(Version(0, 10, 0)),
    ] {
        assert_eq!(unread_list(why(), &placed), why(), "{placed:?}");
    }
}

#[test]
fn a_rule_the_script_of_the_carried_release_lacks_is_not_named() {
    let list = read_list(
        b"run \"Dev Container\" scripts/check-devcontainer.sh\nrun \"Hooks pin\" scripts/check-hooks.sh\n",
    )
    .expect("readable");
    let mut on = rules_of("scripts/check-devcontainer.sh");
    on.retain(|id| id != "devcontainer/nuc");
    on.extend(rules_of("scripts/check-hooks.sh"));
    let v0_11_1 = Placed::At(Version(0, 11, 1));
    let plan_dc = planned(&list[..1], Some(&on), v0_11_1.clone()).expect("in-process");
    assert!(
        matches!(&plan_dc[0].how, How::InProcess(rules) if rules.len() == 6 && !rules.contains(&"devcontainer/nuc"))
    );
    let refusal = planned(&list[..1], Some(&on), NEWEST).expect_err("as bash");
    assert!(refusal.contains("'devcontainer/nuc'"), "{refusal}");
    let refusal = planned(&list[1..], Some(&on), v0_11_1).expect_err("as bash");
    assert!(
        refusal.contains("scripts/check-hooks.sh of template release v0.11.1, which the tree carries, has no rule nuc ports"),
        "{refusal}"
    );
    assert!(planned(&list[1..], Some(&on), NEWEST).is_ok());
}

#[test]
fn a_sensor_runs_in_process_with_the_arguments_nuc_sense_takes() {
    let list = read_list(
        b"run \"A\" scripts/sensor-action-refs.sh --require sha\n\
          run \"B\" scripts/sensor-backlog.sh\n\
          run \"C\" scripts/test-check-all.sh\n\
          run \"D\" scripts/test-ready-for-main.sh\n\
          run \"E\" scripts/test-drop-merged-branch.sh\n",
    )
    .expect("readable");
    let plan = planned(&list, None, NEWEST).expect("planned");
    assert_eq!(
        plan[0].how,
        How::Sense(
            "action-refs",
            vec!["--require".to_owned(), "sha".to_owned()]
        )
    );
    assert!(!plan[0].sensor, "a --require shows as a check");
    assert_eq!(plan[1].how, How::Sense("backlog", vec![]));
    assert!(plan[1].sensor);
    assert_eq!(
        plan[2..].iter().map(|c| c.how.clone()).collect::<Vec<_>>(),
        [
            How::Skipped("nuc gate ports scripts/check-all.sh".to_owned()),
            How::Skipped("nuc branch ready ports scripts/ready-for-main.sh".to_owned()),
            How::Skipped("nuc branch drop ports scripts/drop-merged-branch.sh".to_owned()),
        ]
    );
    let list =
        read_list(b"run \"R\" scripts/sensor-review-binding.sh --root .\n").expect("readable");
    let refusal = planned(&list, None, NEWEST).expect_err("as bash");
    assert!(
        refusal.contains("nuc sense review-binding does not take the arguments '--root .'"),
        "{refusal}"
    );
    let list = read_list(b"run \"B\" scripts/sensor-backlog.sh\n").expect("readable");
    let refusal = planned(&list, None, Placed::Before(Version(0, 10, 0))).expect_err("as bash");
    assert!(
        refusal.contains("nuc sense cannot place the template release"),
        "{refusal}"
    );
    // Without a README, nuc sense reports as the newest release, where nuc check refuses.
    assert!(planned(&list, None, Placed::NoReadme).is_ok());
}

/// A sensor runs in-process only between the release `nuc sense` reports it from and the last
/// release of its entry: the work-measures sensor from v0.13.1, whose bash before asks the
/// host, and the action references sensor at `scripts/` up to v0.13.0. Elsewhere it runs as
/// bash, for that reason, even with a blob of the script given. In the GitHub adapter, the
/// action references sensor runs in-process from v0.13.1 on, and before as bash, since no
/// release before has the script, and `nuc` carries no blob of it.
/// Verifies: API-gate-reads-closed-runner-forms, API-sensors-ported-while-git-only
#[test]
fn a_sensor_runs_in_process_only_within_the_releases_of_its_entry() {
    let v0_12_3 = Version(0, 12, 3);
    let v0_13_0 = Version(0, 13, 0);
    let v0_13_1 = Version(0, 13, 1);
    // Each script's file as the template's of v0.13.1, given at the release asked too.
    let given = |release: Version, script: &str| {
        let mut blobs = kept(release);
        for (file, blob) in TEMPLATE
            .files(v0_13_1, script)
            .or_else(|| TEMPLATE.files(v0_13_0, script))
            .expect("carried")
        {
            blobs.insert(file, Ok(blob.to_owned()));
        }
        blobs
    };
    let how = |script: &str, release: Version| {
        plan(
            &TEMPLATE,
            &line_of(script),
            None,
            &Placed::At(release),
            &given(release, script),
        )
        .remove(0)
        .how
    };
    let bash = |script: &str, release: Version, why: &str| match how(script, release) {
        How::Bash { why: w, .. } => assert!(
            w == format!(
                "{script} of template release v{release}, which the tree carries, is no \
                 sensor nuc ports: {why}"
            ),
            "{w}"
        ),
        other => panic!("{script} v{release}: {other:?}"),
    };
    let measures = "scripts/sensor-work-measures.sh";
    bash(measures, v0_12_3, "nuc reports it from v0.13.1 on");
    bash(measures, v0_13_0, "nuc reports it from v0.13.1 on");
    assert_eq!(how(measures, v0_13_1), How::Sense("work-measures", vec![]));
    let moved = "scripts/sensor-action-refs.sh";
    assert_eq!(how(moved, v0_13_0), How::Sense("action-refs", vec![]));
    bash(moved, v0_13_1, "the template moved it at v0.13.1");
    let host = "scripts/host/github/sensor-action-refs.sh";
    match how(host, v0_13_0) {
        How::Bash { why, .. } => assert_eq!(
            why,
            format!("nuc carries no blob of {host} of template release v0.13.0")
        ),
        other => panic!("{host} v0.13.0: {other:?}"),
    }
    assert_eq!(how(host, v0_13_1), How::Sense("action-refs", vec![]));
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
    let (text, _) = report(&runs, 0, false);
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
    let (text, _) = report(&[check], 0, false);
    let text = String::from_utf8(text).expect("UTF-8");
    assert!(
        text.starts_with("ok: C (0 s) — last\n    skipped x\n    SKIP y\n\n"),
        "{text}"
    );
}

/// The blob list reads whole: each line a release, a blob of 40 hex digits, a script of the table
/// or a library under `scripts/lib/`, and the libraries it sources, then the scripts it runs by
/// bash, each with a line of its own at that release. Each entry of the table has a blob exactly at
/// the releases from its first up to the one that moved it, as [`entry_blobs`] holds it, and no
/// other script has one; a library has a line only where a file of that release sources it. The
/// newest is no older than the last release of `RELEASES`, as [`behind_the_rules`] holds it, and is
/// the newest release `placement` places a tree at.
///
/// The changes of ticket 21 of `nuc-v0-13`: the newest release is held to the last of
/// `RELEASES` again, since the list of releases ahead of the blob list is gone with their
/// lines; and a script of [`RUN_BY_BASH`] stands among the libraries of the file that runs it,
/// since the rule-load sensor runs the binding ADRs sensor by bash
/// (API-gate-reads-closed-runner-forms §4).
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn the_blob_list_names_each_ported_script_at_each_release_nuc_decides() {
    let lines: Vec<&str> = [BLOBS, HOST_BLOBS]
        .iter()
        .flat_map(|list| list.lines())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    assert_eq!(
        TEMPLATE.lines().count(),
        lines.len(),
        "a line does not read"
    );
    let mut releases: Vec<Version> = TEMPLATE.lines().map(|(release, ..)| release).collect();
    releases.dedup();
    assert_eq!(releases.first(), Some(&EARLIEST));
    assert_eq!(
        behind_the_rules(newest(), RELEASES),
        None,
        "a tree that names no release is placed at the newest release of the blob list, which \
         no rule may know a release past"
    );
    let library = |file: &str| {
        file.strip_prefix("scripts/lib/")
            .and_then(|name| name.strip_suffix(".sh"))
            .is_some_and(|name| {
                !name.is_empty()
                    && name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            })
    };
    for (release, blob, file, sources) in TEMPLATE.lines() {
        assert!(
            blob.len() == 40 && blob.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "{blob}"
        );
        assert!(
            ported(&file).is_some() || library(&file),
            "{file}: neither in the table nor a library"
        );
        let same = TEMPLATE
            .lines()
            .filter(|(r, _, f, _)| *r == release && *f == file);
        assert_eq!(same.count(), 1, "v{release} {file}: named twice");
        for source in &sources {
            assert!(
                library(source) || RUN_BY_BASH.contains(&(file.as_str(), source.as_str())),
                "v{release} {file}: {source} is no library"
            );
            assert!(
                TEMPLATE.blob(release, source).is_some(),
                "v{release} {file}: {source} has no line"
            );
        }
        if library(&file) {
            assert!(
                TEMPLATE
                    .lines()
                    .any(|(r, _, _, s)| r == release && s.contains(&file)),
                "v{release} {file}: no file sources it"
            );
        }
    }
    for (script, port) in PORTED {
        if let Err(why) = entry_blobs(BLOBS, &releases, script, *port) {
            panic!("{why}");
        }
    }
    for (file, ran) in RUN_BY_BASH {
        for (release, _, _, sources) in TEMPLATE.lines().filter(|(_, _, f, _)| f == file) {
            assert!(
                sources.iter().any(|source| source == ran),
                "v{release} {file}: {ran} not among its libraries"
            );
        }
    }
}

/// The scripts a script of the table runs by bash, which each of its blob lines names among its
/// libraries: the rule-load sensor runs the binding ADRs sensor.
const RUN_BY_BASH: &[(&str, &str)] = &[(
    "scripts/sensor-rule-load.sh",
    "scripts/sensor-binding-adrs.sh",
)];

/// The first template release whose `script` has what the entry `port` ports: the release its
/// earliest rule reports from; the one its sensor reports from, or, at the path the template
/// moved the sensor's file to, the release that moved it, as the table's entry of the sensor at
/// another path names it; and a pass's own.
fn first_release(script: &str, port: Port) -> Version {
    match port {
        Port::Rules(table) => table
            .iter()
            .map(|id| crate::rules::find(id).expect("a rule").since)
            .min()
            .expect("a rule"),
        Port::Sensor { name, .. } => {
            let since = sense::find(name).expect("a sensor").since;
            PORTED
                .iter()
                .filter_map(|(other, port)| match *port {
                    Port::Sensor { name: n, moved } if n == name && *other != script => moved,
                    _ => None,
                })
                .fold(since, Version::max)
        }
        Port::Pass(since, _) => since,
    }
}

/// The template release from which `nuc gate` ports no script at the entry's path: a sensor's,
/// where the template moved its file at it; none for every other entry.
fn moved_at(port: Port) -> Option<Version> {
    match port {
        Port::Sensor { moved, .. } => moved,
        Port::Rules(_) | Port::Pass(..) => None,
    }
}

/// Why the blob list `carried` fails the entry of `script`, ported as `port`, over `releases`:
/// a release from its first up to the one that moved it without a blob of it, or one before or
/// from that move on with a blob.
///
/// The change of ticket 13 of `nuc-v0-13`: this check stands for one entry, where the test of
/// the list asked a blob of every sensor at every release before, and of each check where a
/// rule had come. A pass has no file before the release that brought it, so its entry asks one
/// exactly from there on, and so does every other entry from its own first release. Ticket 21
/// adds the last release, after which the template moved a sensor's file, and the first of a
/// sensor whose bash before it asks the host: without it, the list could carry a blob of the
/// work-measures sensor of v0.12.3, and `nuc gate` would run `nuc sense work-measures` on a
/// tree where it refuses.
fn entry_blobs(
    carried: &'static str,
    releases: &[Version],
    script: &str,
    port: Port,
) -> Result<(), String> {
    let first = first_release(script, port);
    let moved = moved_at(port);
    for &release in releases {
        let has = Catalogue::new(carried)
            .lines()
            .any(|(at, _, file, _)| at == release && file == script);
        let after = moved.filter(|moved| release >= *moved);
        match (has, release >= first, after) {
            (false, true, None) => {
                return Err(format!(
                    "v{release} {script}: no blob, from v{first} on, where it has one"
                ));
            }
            (true, false, _) => {
                return Err(format!(
                    "v{release} {script}: a blob before v{first}, where it has none"
                ));
            }
            (true, _, Some(moved)) => {
                return Err(format!(
                    "v{release} {script}: a blob from v{moved} on, where it has none"
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// A blob list a test gives: the template's lines of `scripts/check-fixups.sh` of v0.13.0 to
/// v0.13.2, by the blobs of their tags, with the libraries it sources, and a line of the
/// documentation check of v0.12.3, which has no fixups check.
const FIXUPS_CARRIED: &str = "\
v0.12.3 f8c7f20e29c9e1331705bc7260a5e9aace66e982 check-docs.sh
v0.13.0 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh lib/bash.sh lib/check.sh lib/root.sh
v0.13.0 c7834017339d0138b8b8620e2fd4a5f9ee1cdb23 lib/bash.sh
v0.13.0 d1203872036d822675e09fa7facc2abda8524d62 lib/check.sh
v0.13.0 857a4e28307a4ddba180c5502f9b50d7792295a1 lib/root.sh
v0.13.1 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh lib/bash.sh lib/check.sh lib/root.sh
v0.13.1 c7834017339d0138b8b8620e2fd4a5f9ee1cdb23 lib/bash.sh
v0.13.1 cc633a89e1b6d4672a969378f757a64a87be298e lib/check.sh
v0.13.1 df65b92626be5b65398fe6b5d96da51898fb9066 lib/root.sh
v0.13.2 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh lib/bash.sh lib/check.sh lib/root.sh
v0.13.2 c7834017339d0138b8b8620e2fd4a5f9ee1cdb23 lib/bash.sh
v0.13.2 cc633a89e1b6d4672a969378f757a64a87be298e lib/check.sh
v0.13.2 df65b92626be5b65398fe6b5d96da51898fb9066 lib/root.sh
";

/// The catalogue of the list [`FIXUPS_CARRIED`].
const FIXUPS: Catalogue<'static> = Catalogue::new(FIXUPS_CARRIED);

const FIXUPS_SCRIPT: &str = "scripts/check-fixups.sh";

/// The releases a test gives the check of one entry: v0.12.3 to v0.13.2.
const AROUND_FIXUPS: [Version; 4] = [
    Version(0, 12, 3),
    Version(0, 13, 0),
    Version(0, 13, 1),
    Version(0, 13, 2),
];

/// The tree's blobs of the fixups check and its libraries at `release`, as the template's in
/// the list [`FIXUPS_CARRIED`] a test gives, with `file` changed where one is named.
fn fixups_blobs(release: Version, changed: Option<&str>) -> Blobs {
    FIXUPS
        .files(release, FIXUPS_SCRIPT)
        .expect("carried")
        .into_iter()
        .map(|(file, blob)| {
            let blob = if changed == Some(file.as_str()) {
                "0".repeat(40)
            } else {
                blob.to_owned()
            };
            (file, Ok(blob))
        })
        .collect()
}

/// The fixups check's line without arguments, the template's script and libraries by their
/// blobs of a list a test gives, passes in-process from v0.13.0 on, whatever `nuc.toml` turns
/// on, and its self-test is skipped with CI named. A changed script or library, a line with an
/// argument, a tree of v0.12.3, and a tree the README places at no release run it as bash with
/// its self-test. The blob list `nuc` carries passes it on a tree of v0.13.x alike.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn the_fixups_line_passes_in_process_only_bare_and_as_the_template_s_script() {
    let list = read_list(
        b"run \"Fixups check self-test\" scripts/test-check-fixups.sh\n\
          run \"Fixups check\" scripts/check-fixups.sh\n",
    )
    .expect("readable");
    let Some(Port::Pass(_, says)) = ported(FIXUPS_SCRIPT) else {
        panic!("a pass");
    };
    let skipped = How::Skipped(format!("nuc gate runs {FIXUPS_SCRIPT} in-process"));
    let none: Vec<String> = Vec::new();
    let docs = docs_on();
    let bash = |plan: &[Check], why: &str| {
        assert_eq!(plan.len(), 2, "{plan:?}");
        for check in plan {
            assert!(
                matches!(&check.how, How::Bash { why: w, .. } if w.contains(why)),
                "{why}: {:?}",
                check.how
            );
        }
    };
    for release in &AROUND_FIXUPS[1..] {
        let at = Placed::At(*release);
        let kept = fixups_blobs(*release, None);
        for turned_on in [Some(&none[..]), Some(&docs[..]), None] {
            let plan = super::plan(&FIXUPS, &list, turned_on, &at, &kept);
            let hows: Vec<&How> = plan.iter().map(|check| &check.how).collect();
            assert_eq!(hows, [&skipped, &How::Pass(says)], "v{release}");
            assert!(!plan[1].sensor);
        }
        for changed in [
            "scripts/check-fixups.sh",
            "scripts/lib/bash.sh",
            "scripts/lib/check.sh",
            "scripts/lib/root.sh",
        ] {
            let blobs = fixups_blobs(*release, Some(changed));
            let plan = super::plan(&FIXUPS, &list, Some(&none), &at, &blobs);
            bash(&plan, changed);
            bash(&plan, "is not the template's");
        }
        let mut missing = kept.clone();
        missing.insert(
            "scripts/lib/root.sh".to_owned(),
            Err("it is no file".to_owned()),
        );
        let plan = super::plan(&FIXUPS, &list, Some(&none), &at, &missing);
        bash(&plan, "has no blob to compare: it is no file");
        for argument in ["main", "feat/x", "--root"] {
            let line = format!(
                "run \"Fixups check self-test\" scripts/test-check-fixups.sh\n\
                 run \"Fixups check\" scripts/check-fixups.sh {argument}\n"
            );
            let argued = read_list(line.as_bytes()).expect("readable");
            let plan = super::plan(&FIXUPS, &argued, Some(&none), &at, &kept);
            bash(&plan, "in-process only without arguments");
        }
        // The list nuc carries holds the same blobs, and passes it alike.
        let plan = super::plan(&TEMPLATE, &list, Some(&none), &at, &kept);
        let hows: Vec<&How> = plan.iter().map(|check| &check.how).collect();
        assert_eq!(hows, [&skipped, &How::Pass(says)], "v{release}");
    }
    let before = Version(0, 12, 3);
    let plan = super::plan(
        &FIXUPS,
        &list,
        Some(&none),
        &Placed::At(before),
        &fixups_blobs(Version(0, 13, 0), None),
    );
    bash(
        &plan,
        "of template release v0.12.3, which the tree carries, has no pass",
    );
    for placed in [
        Placed::NoLine,
        Placed::NoReadme,
        Placed::Unplaceable(String::new()),
        Placed::Before(Version(0, 10, 0)),
    ] {
        let plan = super::plan(
            &FIXUPS,
            &list,
            Some(&none),
            &placed,
            &fixups_blobs(Version(0, 13, 2), None),
        );
        bash(&plan, "places the tree at no template release nuc decides");
    }
}

/// The check of one entry holds the fixups entry to its first release, v0.13.0: a list with a
/// line at each of v0.13.0 to v0.13.2 and none before passes; one without the line of v0.13.1
/// fails, and so does one with a line of v0.12.3.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn the_check_of_one_entry_asks_the_fixups_blob_exactly_from_v0_13_0_on() {
    let port = ported(FIXUPS_SCRIPT).expect("in the table");
    assert_eq!(first_release(FIXUPS_SCRIPT, port), Version(0, 13, 0));
    assert_eq!(
        entry_blobs(FIXUPS_CARRIED, &AROUND_FIXUPS, FIXUPS_SCRIPT, port),
        Ok(())
    );
    let lacking: &'static str = Box::leak(
        FIXUPS_CARRIED
            .lines()
            .filter(|line| !line.starts_with("v0.13.1 b95e306"))
            .map(|line| format!("{line}\n"))
            .collect::<String>()
            .into_boxed_str(),
    );
    assert_eq!(
        entry_blobs(lacking, &AROUND_FIXUPS, FIXUPS_SCRIPT, port),
        Err("v0.13.1 scripts/check-fixups.sh: no blob, from v0.13.0 on, where it has one".into())
    );
    let before: &'static str = Box::leak(
        format!(
            "{FIXUPS_CARRIED}v0.12.3 b95e306fc4e494f37eee84e7e0391d2ed66aa7f9 check-fixups.sh\n"
        )
        .into_boxed_str(),
    );
    assert_eq!(
        entry_blobs(before, &AROUND_FIXUPS, FIXUPS_SCRIPT, port),
        Err("v0.12.3 scripts/check-fixups.sh: a blob before v0.13.0, where it has none".into())
    );
}

/// The check of one entry holds a sensor's entry from its first release up to the one that moved
/// it: the blob list `nuc` carries passes for the work-measures sensor and both entries of the
/// action references sensor; a list with a work-measures line of v0.12.3, before its first
/// release, fails, and so does one with an action-refs line at `scripts/sensor-action-refs.sh` of
/// v0.13.1, the release that moved it, and one without the line of v0.13.2 of either.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn the_check_of_one_entry_holds_a_sensor_from_its_first_release_to_the_one_that_moved_it() {
    let releases: Vec<Version> = {
        let mut releases: Vec<Version> = TEMPLATE.lines().map(|(release, ..)| release).collect();
        releases.dedup();
        releases
    };
    let check = |script: &'static str, carried: &'static str| {
        entry_blobs(
            carried,
            &releases,
            script,
            ported(script).expect("in the table"),
        )
    };
    let with =
        |line: &str| -> &'static str { Box::leak(format!("{BLOBS}{line}\n").into_boxed_str()) };
    let without = |prefix: &str| -> &'static str {
        Box::leak(
            BLOBS
                .lines()
                .filter(|line| !line.starts_with(prefix))
                .map(|line| format!("{line}\n"))
                .collect::<String>()
                .into_boxed_str(),
        )
    };
    let measures = |carried| check("scripts/sensor-work-measures.sh", carried);
    let moved = |carried| check("scripts/sensor-action-refs.sh", carried);
    let host = |carried| check("scripts/host/github/sensor-action-refs.sh", carried);
    assert_eq!(measures(BLOBS), Ok(()));
    assert_eq!(moved(BLOBS), Ok(()));
    assert_eq!(host(BLOBS), Ok(()));
    assert_eq!(
        measures(with(
            "v0.12.3 f5b3a37ea08e48035aa72f31834b658e72aa5781 sensor-work-measures.sh \
             lib/bash.sh lib/root.sh"
        )),
        Err(
            "v0.12.3 scripts/sensor-work-measures.sh: a blob before v0.13.1, where it has none"
                .into()
        )
    );
    assert_eq!(
        moved(with(
            "v0.13.1 1c6cfa029e6f60f94b9e8240b97db128fd6ef6fb sensor-action-refs.sh \
             lib/bash.sh lib/root.sh"
        )),
        Err(
            "v0.13.1 scripts/sensor-action-refs.sh: a blob from v0.13.1 on, where it has none"
                .into()
        )
    );
    assert_eq!(
        measures(without("v0.13.2 4e53b10")),
        Err(
            "v0.13.2 scripts/sensor-work-measures.sh: no blob, from v0.13.1 on, where it has \
             one"
            .into()
        )
    );
    assert_eq!(
        host(without("v0.13.2 1b51b1e")),
        Err(
            "v0.13.2 scripts/host/github/sensor-action-refs.sh: no blob, from v0.13.1 on, \
             where it has one"
                .into()
        )
    );
}

/// The entries of a sensor follow each other from the release `nuc sense` reports it from:
/// the table's do; one without the entry of the GitHub adapter ends before v0.13.1, and one without
/// the entry at `scripts/` starts where the blob list carries the adapter's script, at v0.13.1;
/// an entry whose script the blob list carries only after the release the sensor reports from
/// fails, so does an entry that ends before the release the next one's script comes at, and so
/// does a sensor without an entry.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn the_entries_of_a_sensor_follow_each_other_from_its_first_release() {
    let since = |name| sense::find(name).expect("a sensor").since;
    assert_eq!(
        sensor_entries(PORTED, "action-refs", since("action-refs")),
        Ok(())
    );
    let moved_only: Vec<(&str, Port)> = PORTED
        .iter()
        .copied()
        .filter(|(script, _)| !script.starts_with("scripts/host/"))
        .collect();
    assert_eq!(
        sensor_entries(&moved_only, "action-refs", since("action-refs")),
        Err("action-refs: its last entry ends before v0.13.1".into())
    );
    let host_only: Vec<(&str, Port)> = PORTED
        .iter()
        .copied()
        .filter(|(script, _)| *script != "scripts/sensor-action-refs.sh")
        .collect();
    assert_eq!(
        sensor_entries(&host_only, "action-refs", since("action-refs")),
        Err(
            "action-refs: the blob list carries scripts/host/github/sensor-action-refs.sh not \
             from v0.11.0, the release nuc sense reports it from"
                .into()
        )
    );
    let measures = [("scripts/sensor-work-measures.sh", sensor("work-measures"))];
    assert_eq!(
        sensor_entries(&measures, "work-measures", since("work-measures")),
        Ok(())
    );
    assert!(sensor_entries(&measures, "work-measures", EARLIEST).is_err());
    assert!(sensor_entries(&measures, "backlog", since("backlog")).is_err());
    let gap = [
        (
            "scripts/sensor-action-refs.sh",
            Port::Sensor {
                name: "action-refs",
                moved: Some(Version(0, 13, 0)),
            },
        ),
        (
            "scripts/host/github/sensor-action-refs.sh",
            sensor("action-refs"),
        ),
    ];
    assert_eq!(
        sensor_entries(&gap, "action-refs", since("action-refs")),
        Err(
            "action-refs: the entry of scripts/host/github/sensor-action-refs.sh does not \
             follow the one before it"
                .into()
        )
    );
    let two_open = [
        ("scripts/sensor-action-refs.sh", sensor("action-refs")),
        (
            "scripts/host/github/sensor-action-refs.sh",
            sensor("action-refs"),
        ),
    ];
    assert!(sensor_entries(&two_open, "action-refs", since("action-refs")).is_err());
}

/// Why the blob list, whose newest release is `newest`, lags the rules that know `releases`:
/// it is older than the last of them; none where it is not.
fn behind_the_rules(newest: Version, releases: &[Version]) -> Option<String> {
    let last = releases.last().expect("a release the rules know");
    (newest < *last).then(|| {
        format!(
            "the newest release of the blob list, v{newest}, is older than v{last}, the last \
             release the rules know"
        )
    })
}

/// The blob list lags the rules where its newest release is older than the last release of
/// `RELEASES`, and only there: the list without the lines of v0.13.2 lags the rules this `nuc`
/// knows.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn a_blob_list_older_than_the_rules_fails() {
    let releases = [Version(0, 11, 0), Version(0, 12, 0), Version(0, 13, 0)];
    assert_eq!(behind_the_rules(Version(0, 13, 0), &releases), None);
    assert_eq!(behind_the_rules(Version(0, 13, 1), &releases), None);
    assert_eq!(
        behind_the_rules(Version(0, 12, 3), &releases).as_deref(),
        Some(
            "the newest release of the blob list, v0.12.3, is older than v0.13.0, the last \
             release the rules know"
        )
    );
    let before = TEMPLATE
        .lines()
        .map(|(release, ..)| release)
        .filter(|release| *release < *RELEASES.last().expect("a release"))
        .max()
        .expect("a release before the last");
    assert!(behind_the_rules(before, RELEASES).is_some());
}

/// The files of a script are the script and each library it sources, once, a library sourced
/// through another one included.
#[test]
fn a_script_s_files_are_it_and_each_library_it_sources() {
    let files: Vec<String> = TEMPLATE
        .files(HOOK_PINS, "scripts/check-docs.sh")
        .expect("carried")
        .into_iter()
        .map(|(file, _)| file)
        .collect();
    assert_eq!(
        files,
        [
            "scripts/check-docs.sh",
            "scripts/lib/bash.sh",
            "scripts/lib/adr.sh",
            "scripts/lib/check.sh",
            "scripts/lib/git.sh",
            "scripts/lib/pin.sh",
            "scripts/lib/root.sh",
        ]
    );
    assert_eq!(
        TEMPLATE.files(Version(9, 0, 0), "scripts/check-docs.sh"),
        None
    );
    let list = read_list(LIST).expect("readable");
    let hashed = |placed: &Placed| to_hash(&list, placed);
    // The libraries of the release the tree is placed at alone: check-docs.sh of v0.11.0
    // sources no lib/pin.sh, and no check-docs.sh sources lib/ticket.sh.
    assert_eq!(hashed(&NEWEST), files);
    let older = hashed(&Placed::At(Version(0, 11, 0)));
    assert!(
        older.starts_with(&["scripts/check-docs.sh".to_owned()])
            && older.contains(&"scripts/lib/check.sh".to_owned())
            && !older.contains(&"scripts/lib/pin.sh".to_owned()),
        "{older:?}"
    );
    // Placed nowhere, or at a release nuc carries no blob of: the scripts alone.
    for placed in [
        Placed::Before(Version(0, 10, 0)),
        Placed::At(Version(9, 0, 0)),
    ] {
        assert!(
            hashed(&placed)
                .iter()
                .all(|file| !file.starts_with("scripts/lib/")),
            "{placed:?}"
        );
    }
    assert_eq!(to_hash(&list[..0], &Placed::NoLine), Vec::<String>::new());
}

#[test]
fn a_script_that_is_not_the_template_s_runs_as_bash_with_its_self_test() {
    let list = read_list(LIST).expect("readable");
    let on = docs_on();
    let mut blobs = kept(Version(0, 12, 3));
    assert!(plan_of(&list, Some(&on), Placed::At(Version(0, 12, 3)), &blobs).is_ok());
    // The blob of v0.12.0 on a tree of v0.12.3: the script changed in between.
    let refusal = plan_of(
        &list,
        Some(&on),
        Placed::At(Version(0, 12, 3)),
        &kept(HOOK_PINS),
    )
    .expect_err("as bash");
    assert!(
        refusal.starts_with("Documentation self-test: ")
            && refusal.contains(
                "scripts/check-docs.sh is not the template's script of release v0.12.3, by \
                 its blob"
            ),
        "{refusal}"
    );
    // A library the project changed, and one it lacks: the script is the template's.
    for (library, why) in [
        (
            Ok("0".repeat(40)),
            "is not the template's library of release v0.12.3, by its blob",
        ),
        (
            Err("it is no file".to_owned()),
            "has no blob to compare: it is no file",
        ),
    ] {
        let mut changed = blobs.clone();
        changed.insert("scripts/lib/adr.sh".to_owned(), library);
        let refusal = plan_of(&list, Some(&on), Placed::At(Version(0, 12, 3)), &changed)
            .expect_err("as bash");
        assert!(
            refusal.contains(&format!(
                "scripts/lib/adr.sh, which scripts/check-docs.sh sources or runs, {why}"
            )),
            "{refusal}"
        );
    }
    let mut unhashed = blobs.clone();
    unhashed.remove("scripts/lib/root.sh");
    let refusal =
        plan_of(&list, Some(&on), Placed::At(Version(0, 12, 3)), &unhashed).expect_err("as bash");
    assert!(
        refusal.contains("has no blob to compare: it was not hashed"),
        "{refusal}"
    );
    blobs.insert(
        "scripts/check-docs.sh".to_owned(),
        Err("it is no file".to_owned()),
    );
    let refusal =
        plan_of(&list, Some(&on), Placed::At(Version(0, 12, 3)), &blobs).expect_err("bash");
    assert!(
        refusal.contains("has no blob to compare: it is no file"),
        "{refusal}"
    );
    let refusal =
        plan_of(&list, Some(&on), Placed::At(Version(9, 0, 0)), &blobs).expect_err("as bash");
    assert!(
        refusal.contains("nuc carries no blob of scripts/check-docs.sh of template release v9.0.0"),
        "{refusal}"
    );
}

/// A line the plan runs as bash carries its script, its arguments, and why.
#[test]
fn a_line_run_as_bash_carries_its_script_its_arguments_and_why() {
    let list = read_list(b"run \"S\" scripts/check-shell.sh --x a=b\n").expect("readable");
    let plan = super::plan(&TEMPLATE, &list, None, &NEWEST, &Blobs::new());
    assert_eq!(
        plan[0].how,
        How::Bash {
            script: "scripts/check-shell.sh".to_owned(),
            args: vec!["--x".to_owned(), "a=b".to_owned()],
            why: "nuc gate runs scripts/check-shell.sh in-process nowhere".to_owned(),
        }
    );
}

/// `needs_run` decides as the runner's: a check always runs; a self-test without its text,
/// with a NUL byte, without an `# Inputs:` line, with an empty one, one that is no UTF-8, or
/// naming a path that does not exist runs; otherwise it runs only where a changed path is the
/// self-test, a file it names, or lies under a directory it names with a trailing `/`, not
/// under a name it merely starts. The first `# Inputs:` line counts, its words split at spaces,
/// tabs, and nothing else.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn a_self_test_runs_in_changed_mode_as_the_runner_s_needs_run_decides() {
    let test = "scripts/test-x.sh";
    let exists = |path: &[u8]| path != b"gone/" && path != b"a\r";
    let changed = |paths: &[&str]| -> Vec<Vec<u8>> {
        paths.iter().map(|path| path.as_bytes().to_vec()).collect()
    };
    let runs = |script: &str, text: Option<&[u8]>, paths: &[&str]| {
        needs_run(script, text, exists, &changed(paths))
    };
    let inputs: &[u8] = b"#!/bin/sh\n# Inputs: src/a.sh\tlib/\n# Inputs: other.sh\n";
    assert!(runs("scripts/check-x.sh", Some(inputs), &[]));
    assert!(runs(test, None, &[]));
    assert!(runs(test, Some(b"#!/bin/sh\n"), &[]));
    assert!(runs(test, Some(b"# Inputs:  \n"), &[]));
    assert!(runs(test, Some(b"# Inputs: src/a.sh gone/\n"), &[]));
    assert!(runs(test, Some(b"# Inputs: a\r\n"), &[]));
    assert!(runs(test, Some(b"\0# Inputs: src/a.sh\n"), &[]));
    assert!(runs(test, Some(b"# Inputs: src/\xff.sh\n"), &[]));
    assert!(!runs(test, Some(inputs), &[]));
    assert!(!runs(
        test,
        Some(inputs),
        &["other.sh", "library.sh", "src/a.sh.bak"]
    ));
    assert!(runs(test, Some(inputs), &["src/a.sh"]));
    assert!(runs(test, Some(inputs), &["lib/deep/b.sh"]));
    assert!(runs(test, Some(inputs), &[test]));
    // The last line without its newline is read, as grep reads it.
    assert!(runs(test, Some(b"# Inputs: src/a.sh"), &["src/a.sh"]));
    assert!(!runs(test, Some(b"# Inputs: src/a.sh"), &[]));
}

/// A self-test skipped in changed mode is worded as the runner of the tree's release words it:
/// the `echo` of the runners up to v0.13.1 adds that CI runs it, the `skipped_note` from v0.13.2 on
/// without `--ci` does not; a tree placed at no release as one of the newest, and one
/// before v0.11.0 as the earliest runners.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn the_skip_of_changed_mode_is_worded_as_the_runner_of_the_tree_s_release() {
    let up_to = "skipped — neither it nor its inputs changed against main; CI runs it\n";
    let from = "skipped — neither it nor its inputs changed against main\n";
    for release in [
        EARLIEST,
        Version(0, 12, 3),
        Version(0, 13, 0),
        Version(0, 13, 1),
    ] {
        assert_eq!(unchanged(&Placed::At(release)), up_to, "v{release}");
    }
    assert_eq!(unchanged(&Placed::Before(Version(0, 10, 0))), up_to);
    assert_eq!(unchanged(&Placed::At(Version(0, 13, 2))), from);
    for placed in [
        Placed::NoLine,
        Placed::NoReadme,
        Placed::Unplaceable(String::new()),
    ] {
        assert_eq!(unchanged(&placed), unchanged(&Placed::Unreleased));
        assert_eq!(unchanged(&placed), from, "{placed:?}");
    }
}

#[test]
fn a_readme_without_a_release_line_places_only_the_documentation_check() {
    let mut on: Vec<String> = Vec::new();
    for (script, port) in PORTED {
        if matches!(port, Port::Rules(_)) {
            on.extend(rules_of(script));
        }
    }
    // The tree is placed at the newest release the rules know.
    let docs = read_list(LIST).expect("readable");
    assert!(planned(&docs, Some(&on), Placed::NoLine).is_ok());
    for script in [
        "scripts/check-traceability.sh",
        "scripts/check-devcontainer.sh",
        "scripts/check-hooks.sh",
        "scripts/check-budget.sh",
        "scripts/check-boundary.sh",
        "scripts/host/github/check-github.sh",
    ] {
        let refusal = planned(&line_of(script), Some(&on), Placed::NoLine).expect_err("as bash");
        assert!(
            refusal.contains(&format!(
                "README.md names no template release, so nuc check places the tree only for \
                 docs/template-release, which {script} lacks"
            )),
            "{refusal}"
        );
    }
    let sensor = read_list(b"run \"B\" scripts/sensor-backlog.sh\n").expect("readable");
    assert!(planned(&sensor, None, Placed::NoLine).is_ok());
}

/// A tree without a release line, or without a README, or with a tag `nuc check` cannot place,
/// runs its sensors in-process as the newest release the rules know, at which `nuc sense`
/// reports for it, where its scripts are the template's of that release; one whose script is
/// of v0.12.3 runs as bash: a sensor of v0.13.x never runs in-process on a script of v0.12.x.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn a_sensor_of_a_tree_without_a_placeable_release_runs_as_the_newest_release() {
    let list = read_list(
        b"run \"B\" scripts/sensor-backlog.sh\nrun \"P\" scripts/sensor-plain-rules.sh --require\n",
    )
    .expect("readable");
    let mut older = kept(newest());
    older.insert(
        "scripts/sensor-plain-rules.sh".to_owned(),
        Ok(TEMPLATE
            .blob(Version(0, 12, 3), "scripts/sensor-plain-rules.sh")
            .expect("carried")
            .to_owned()),
    );
    for placed in [
        Placed::NoLine,
        Placed::NoReadme,
        Placed::Unplaceable(String::new()),
    ] {
        let hows: Vec<How> = plan(&TEMPLATE, &list, None, &placed, &kept(newest()))
            .into_iter()
            .map(|check| check.how)
            .collect();
        assert_eq!(
            hows,
            [
                How::Sense("backlog", vec![]),
                How::Sense("plain-rules", vec!["--require".to_owned()])
            ],
            "{placed:?}"
        );
        let plan = super::plan(&TEMPLATE, &list, None, &placed, &older);
        assert_eq!(plan[0].how, How::Sense("backlog", vec![]), "{placed:?}");
        assert!(
            matches!(&plan[1].how, How::Bash { why, .. } if why == &format!(
                "scripts/sensor-plain-rules.sh is not the template's script of release v{}, \
                 by its blob",
                newest()
            )),
            "{placed:?}: {:?}",
            plan[1].how
        );
    }
}

/// A README whose tag `nuc check` cannot place runs every check as bash, the documentation
/// check among them; a sensor reports as the newest release, as `nuc sense` does.
#[test]
fn a_tag_nuc_cannot_place_runs_every_check_as_bash() {
    let mut on: Vec<String> = Vec::new();
    for (script, port) in PORTED {
        if matches!(port, Port::Rules(_)) {
            on.extend(rules_of(script));
        }
    }
    for (script, port) in PORTED {
        if !matches!(port, Port::Rules(_)) {
            continue;
        }
        let refusal = planned(
            &line_of(script),
            Some(&on),
            Placed::Unplaceable(String::new()),
        )
        .expect_err("as bash");
        assert!(
            refusal.contains(&format!(
                "nuc check cannot place the template release the tree carries, which {script} \
                 checks as"
            )),
            "{refusal}"
        );
    }
    let sensor = read_list(b"run \"B\" scripts/sensor-backlog.sh\n").expect("readable");
    assert!(planned(&sensor, None, Placed::Unplaceable(String::new())).is_ok());
}

// A host's sensor is planned as a sensor, told by the name of its file as `src/host.rs` tells it.
#[test]
fn a_host_s_sensor_is_planned_as_a_sensor() {
    let mut host = read_list(b"run \"S\" scripts/sensor-x.sh\n").expect("readable");
    host[0].script = "scripts/host/github/sensor-action-refs.sh".to_owned();
    let plan = super::plan(&TEMPLATE, &host, None, &Placed::At(newest()), &Blobs::new());
    assert!(plan[0].sensor);
}

/// The table names no release by a literal: a pass's first release and the release that moved a
/// sensor's file stand once, in the module whose decision they are, and the table names them.
///
/// The change of ticket 12 of the revision of 2026-12-17: `Version(0, 13, 0)` stood twice in the
/// table, as the fixups check's first release beside `hook::FIXUPS_SINCE`, and as the last
/// release of the action references sensor at `scripts/`, the release before
/// `rules::HOST_ADAPTERS`.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn the_table_names_no_release_by_a_literal() {
    let source = include_str!("../gate.rs");
    let table = source
        .split_once("pub const PORTED")
        .and_then(|(_, rest)| rest.split_once("\n];\n"))
        .map(|(table, _)| table)
        .expect("the table");
    assert!(!table.contains("Version("), "{table}");
    assert_eq!(
        ported("scripts/sensor-action-refs.sh"),
        Some(Port::Sensor {
            name: "action-refs",
            moved: Some(rules::HOST_ADAPTERS),
        })
    );
}

/// On a tree of the release the fixups check came at, `nuc gate` passes the fixups line and `nuc
/// hook pre-push` judges `hook/push-fixups`, and on a tree of the release before, neither does:
/// both read `hook::FIXUPS_SINCE`.
/// Verifies: API-gate-reads-closed-runner-forms, API-hook-refuses-fixups-for-main
#[test]
fn the_fixups_pass_and_the_fixups_hook_read_one_release() {
    let list = read_list(b"run \"Fixups check\" scripts/check-fixups.sh\n").expect("readable");
    let Some(Port::Pass(since, says)) = ported(FIXUPS_SCRIPT) else {
        panic!("a pass");
    };
    assert_eq!(since, hook::FIXUPS_SINCE);
    let none: Vec<String> = Vec::new();
    for release in [Version(0, 12, 3), Version(0, 13, 0)] {
        let plan = super::plan(
            &FIXUPS,
            &list,
            Some(&none),
            &Placed::At(release),
            &fixups_blobs(Version(0, 13, 0), None),
        );
        let passes = plan[0].how == How::Pass(says);
        assert_eq!(
            passes,
            hook::judges_fixups(release, &|_| true),
            "v{release}"
        );
        assert_eq!(passes, release == Version(0, 13, 0), "v{release}");
    }
}

/// The blob of `scripts/lib/host.sh` stands in `src/gate.host.blobs` alone: `src/gate.blobs`
/// names the library only among the libraries of a script, and the catalogue `nuc` carries reads
/// its blob from the host list at each release the host loop has, so that a script that sources
/// it compares with the blob the loop is held to. That `host_blobs` reads the host list by the
/// parser of every list, `Catalogue::lines`, no test decides: both parsers read the list alike.
///
/// The change of ticket 12 of the revision of 2026-12-17: the blob stood in both lists, read by
/// two parsers.
/// Verifies: API-gate-reads-closed-runner-forms
#[test]
fn the_blob_of_the_host_library_stands_once() {
    let library = "scripts/lib/host.sh";
    assert!(
        Catalogue::new(BLOBS)
            .lines()
            .all(|(_, _, file, _)| file != library),
        "src/gate.blobs names a blob of {library}"
    );
    let hosts: Vec<(Version, &str)> = host_blobs().collect();
    assert_eq!(
        hosts
            .iter()
            .map(|(release, _)| *release)
            .collect::<Vec<_>>(),
        [
            Version(0, 13, 1),
            Version(0, 13, 2),
            Version(0, 13, 3),
            Version(0, 14, 0),
            Version(0, 14, 1),
            Version(0, 14, 2)
        ]
    );
    for (release, blob) in hosts {
        assert_eq!(TEMPLATE.blob(release, library), Some(blob), "v{release}");
        let docs = TEMPLATE
            .files(release, "scripts/check-docs.sh")
            .expect("carried");
        assert!(docs.contains(&(library.to_owned(), blob)), "v{release}");
    }
}
