//! The command-line contract of `nuc`, clause by clause, on fixture repositories, and `nuc sense`:
//! the names it knows and refuses, `nuc.toml` judged first, `--repo` in place of the bash's
//! `--root`, the release a sensor reports as, and the exits and keys of its refusals. The reports
//! themselves are those the bash sensors printed on twins of the fixtures.
//! Verifies: API-command-line-explains-clauses, API-sensors-join-by-own-adrs, G-9

mod support;

/// `nuc sense repo-settings` against a stand-in of `gh` (API-sensors-join-by-own-adrs).
#[path = "contract/repo_settings.rs"]
mod repo_settings;

/// `nuc sense adr-text` on fixture repositories (API-adr-text-holds-accepted-text).
#[path = "contract/adr_text.rs"]
mod adr_text;

/// `nuc setup` on fixture repositories (API-setup-close-removes-budget-list).
#[path = "contract/setup.rs"]
mod setup;

/// `nuc upgrade` on the check tables a release drops (API-upgrade-takes-up-from-floor).
#[path = "contract/upgrade_tables.rs"]
mod upgrade_tables;

/// `nuc upgrade` on what a take-up leaves to the hand (API-upgrade-takes-up-from-floor).
#[path = "contract/upgrade_leaves.rs"]
mod upgrade_leaves;

use support::gate::{docs_rules, gate_fixture, listed_docs_rules, stub};
use support::upgrade::{UPGRADE_TOML, derived, fetch_release, two_releases};
use support::{CONFIG, Fixture, README, cat_id, sensor_of, stderr, stdout};

fn code(output: &std::process::Output) -> Option<i32> {
    output.status.code()
}

#[test]
fn a_newer_nuc_toml_with_an_unknown_key_refuses_as_too_old() {
    let config = "minimum = \"99.0.0\"\nrules = [\"docs/template-release\"]\nlevel = \"strict\"\n";
    let fixture = Fixture::project("contract-newer", config, README);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert!(
        stderr(&output).contains("requires nuc 99.0.0 or later"),
        "{}",
        stderr(&output)
    );
    assert!(
        !stderr(&output).contains("unreadable"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn what_this_nuc_cannot_read_refuses_with_the_install_hint() {
    for (name, config) in [
        (
            "contract-key",
            "minimum = \"0.0.0\"\nrules = []\nlevel = \"strict\"\n",
        ),
        (
            "contract-twice",
            "minimum = \"0.0.0\"\nrules = []\nrules = []\n",
        ),
        ("contract-table", "minimum = \"0.0.0\"\n[rules]\n"),
        ("contract-number", "minimum = 1\nrules = []\n"),
    ] {
        let fixture = Fixture::project(name, config, README);
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{name}");
        assert!(
            stderr(&output).contains("unreadable"),
            "{name}: {}",
            stderr(&output)
        );
        assert!(stderr(&output).contains("install or update nuc"), "{name}");
        assert_eq!(
            stdout(&output),
            "",
            "{name}: a refusal writes nothing on the standard output"
        );
    }
}

/// Verifies: API-toml-minimum-rules-workflows, G-5
#[test]
fn every_refusal_of_nuc_toml_ends_in_its_key() {
    let missing = Fixture::new("config-key-missing");
    missing.write("README.md", README);
    for (fixture, reason) in [
        (missing, "missing"),
        (
            Fixture::project(
                "config-key-unreadable",
                "minimum = \"0.0.0\"\n[rules]\n",
                README,
            ),
            "unreadable",
        ),
        (
            Fixture::project(
                "config-key-old",
                "minimum = \"99.0.0\"\nrules = []\n",
                README,
            ),
            "old",
        ),
        (
            Fixture::project(
                "config-key-unknown",
                "minimum = \"0.0.0\"\nrules = [\"docs/no-such-rule\"]\n",
                README,
            ),
            "unknown",
        ),
    ] {
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{reason}");
        let err = stderr(&output);
        let line = err
            .lines()
            .find(|line| line.contains("nuc.toml"))
            .unwrap_or("");
        assert!(
            line.ends_with(&format!(" [config/toml:{reason}]"))
                && line.matches("[config/toml:").count() == 1,
            "{reason}: the refusal ends in its key, once: {err}"
        );
        assert_eq!(
            stdout(&output),
            "",
            "{reason}: a refusal writes nothing on the standard output"
        );
    }
}

/// `nuc sense` and `nuc branch` read `nuc.toml` as `nuc check` does, and each of the four
/// refusals ends in its key there too, with exit 2 and nothing on the standard output.
/// Verifies: API-toml-minimum-rules-workflows
#[test]
fn the_sensors_and_the_branch_scripts_refuse_nuc_toml_in_its_key() {
    let fixtures = |command: &str| {
        let missing = Fixture::new(&format!("config-key-{command}-missing"));
        missing.write("README.md", README);
        let project = |reason: &str, toml: &str| {
            let name = format!("config-key-{command}-{reason}");
            Fixture::project(&name, toml, README)
        };
        [
            (missing, "missing"),
            (
                project("unreadable", "minimum = \"0.0.0\"\n[rules]\n"),
                "unreadable",
            ),
            (project("old", "minimum = \"99.0.0\"\nrules = []\n"), "old"),
            (
                project(
                    "unknown",
                    "minimum = \"0.0.0\"\nrules = [\"docs/no-such-rule\"]\n",
                ),
                "unknown",
            ),
        ]
    };
    for args in [["sense", "revision-due"], ["branch", "ready"]] {
        for (fixture, reason) in fixtures(args[0]) {
            let output = fixture.nuc(&args);
            let err = stderr(&output);
            assert_eq!(code(&output), Some(2), "{args:?} {reason}: {err}");
            assert!(
                err.lines()
                    .any(|line| line.ends_with(&format!(" [config/toml:{reason}]"))),
                "{args:?} {reason}: the refusal ends in its key: {err}"
            );
            assert_eq!(
                stdout(&output),
                "",
                "{args:?} {reason}: nothing on the standard output"
            );
        }
    }
}

/// Verifies: API-toml-minimum-rules-workflows
#[test]
fn a_nuc_toml_that_cannot_be_read_at_all_refuses_as_unreadable_in_its_key() {
    let text = Fixture::project("config-key-bytes", CONFIG, README);
    std::fs::write(text.root().join("nuc.toml"), [0xff, 0xfe, b'\n']).expect("bytes are written");
    let dir = Fixture::project("config-key-dir", CONFIG, README);
    std::fs::remove_file(dir.root().join("nuc.toml")).expect("the file is removed");
    std::fs::create_dir(dir.root().join("nuc.toml")).expect("a directory takes its place");
    for (name, fixture) in [("no UTF-8", text), ("a directory", dir)] {
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{name}");
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with(" [config/toml:unreadable]"),
            "{name}: {}",
            stderr(&output)
        );
    }
}

/// Verifies: G-6
#[test]
fn a_finding_is_one_line_on_the_standard_output_and_the_summary_is_on_the_standard_error() {
    let fixture = Fixture::project(
        "contract-line",
        CONFIG,
        "# X\n\n- **Template release:** latest\n",
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 1, "{out}");
    let (location, rest) = lines[0].split_once(": ").expect("<file>[:<line>]: …");
    assert_eq!(location, "README.md:3");
    assert!(rest.starts_with("docs/template-release: "), "{rest}");
    assert!(
        rest.ends_with(" [docs/template-release:version]"),
        "the line ends in its key: {rest}"
    );
    assert!(
        stderr(&output).contains("1 finding(s)"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_finding_without_a_line_omits_it() {
    let fixture = Fixture::project("contract-no-line", CONFIG, "# X\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1));
    assert!(
        stdout(&output).starts_with("README.md: docs/template-release: "),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).ends_with(" [docs/template-release:line]\n"),
        "{}",
        stdout(&output)
    );
}

/// Verifies: Q-1
#[test]
fn the_exit_codes_are_zero_one_and_two() {
    let clean = Fixture::project("contract-clean", CONFIG, README);
    let finding = Fixture::project("contract-finding", CONFIG, "# X\n");
    let refusal = Fixture::project("contract-refusal", "nonsense\n", README);
    assert_eq!(code(&clean.nuc(&["check"])), Some(0));
    assert_eq!(code(&finding.nuc(&["check"])), Some(1));
    assert_eq!(code(&refusal.nuc(&["check"])), Some(2));
    assert_eq!(code(&clean.nuc(&["no-such-command"])), Some(2));
}

/// Only `nuc hook` exits 4, and only `nuc hook` and a lost claim of `nuc branch claim` exit 3,
/// where a shim runs a check or another session claimed first; no other command exits 3 or 4, on a
/// clean tree, a finding, a refusal, an unknown command, or an explanation.
#[test]
fn no_command_but_hook_and_a_lost_claim_exits_three_or_four() {
    let clean = Fixture::project("contract-no-three-clean", CONFIG, README);
    let finding = Fixture::project("contract-no-three-finding", CONFIG, "# X\n");
    let refusal = Fixture::project("contract-no-three-refusal", "nonsense\n", README);
    let runs: [(&Fixture, &[&str]); 11] = [
        (&clean, &["measure", "--transcripts", "no-such-directory"]),
        (&clean, &["measure", "--no-such-option", "x"]),
        (&clean, &["check"]),
        (&finding, &["check"]),
        (&refusal, &["check"]),
        (&clean, &["check", "--format", "json"]),
        (&finding, &["check", "--format", "sarif"]),
        (&clean, &["explain", "docs/links"]),
        (&clean, &["explain", "docs/no-such-rule"]),
        (&clean, &["no-such-command"]),
        (&clean, &[]),
    ];
    for (fixture, args) in runs {
        let exit = code(&fixture.nuc(args));
        assert!(
            exit != Some(3) && exit != Some(4),
            "nuc {args:?} exits {exit:?}"
        );
    }
}

#[test]
fn a_command_a_newer_nuc_may_know_refuses_with_the_install_hint() {
    let fixture = Fixture::project("contract-command", CONFIG, README);
    for (args, why) in [
        (&["hook", "post-checkout"][..], "no hook 'post-checkout'"),
        (&["check", "--format", "yaml"], "usage: nuc check"),
    ] {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(2), "{args:?}");
        assert!(stderr(&output).contains(why), "{args:?}");
        assert!(
            stderr(&output).contains("install or update nuc"),
            "{args:?}: {}",
            stderr(&output)
        );
    }
}

/// The usage of `nuc` names `nuc gate` with every option `nuc gate` names in its own usage.
/// Verifies: API-pre-push-names-uncommitted-paths, API-gate-runs-lists-at-floor
#[test]
fn the_usage_names_gate_as_gate_names_itself() {
    let fixture = Fixture::project("contract-usage-gate", CONFIG, README);
    let gate = stderr(&fixture.nuc(&["gate", "--bogus"]));
    let synopsis = gate
        .strip_prefix("nuc: usage: ")
        .and_then(|rest| rest.split(" — ").next())
        .unwrap_or_else(|| panic!("no usage of nuc gate: {gate}"));
    assert!(synopsis.contains("--only <label>"), "{synopsis}");
    assert!(
        synopsis.contains("--ci <target> <base> <head>"),
        "{synopsis}"
    );
    let usage = stderr(&fixture.nuc(&["no-such-command"]));
    assert!(usage.contains(&format!("| {synopsis} |")), "{usage}");
}

/// `nuc measure` writes its measures on the standard output, ending in the line to paste,
/// `tokens <fresh> + <cache reads> cached`, and exits 0; `--split` ends in their sum instead; where
/// it cannot read a transcript it exits 2, with nothing on the standard output.
#[test]
fn measure_ends_in_its_tokens_and_exits_zero_or_two() {
    let fixture = Fixture::project("contract-measure", CONFIG, README);
    let dir = fixture
        .root()
        .join(".git")
        .join("contract-measure-transcripts");
    std::fs::create_dir_all(&dir).expect("the directory is made");
    let line = r#"{"type":"assistant","requestId":"r","gitBranch":"main","message":{"usage":{"input_tokens":1,"cache_read_input_tokens":2,"cache_creation_input_tokens":3,"output_tokens":4}}}"#;
    std::fs::write(dir.join("s.jsonl"), format!("{line}\n")).expect("written");
    let path = dir.to_str().expect("UTF-8");
    let output = fixture.nuc(&["measure", "--transcripts", path]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "tokens 8 + 2 cached\n");
    let output = fixture.nuc(&["measure", "--transcripts", path, "--split"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "tokens 8 + 2 cached\ntokens 10\n");

    let output = fixture.nuc(&["measure", "--transcripts", path, "--breakdown"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.starts_with("session s: input 1 cache read 2 cache written 3 output 4\n"),
        "{text}"
    );
    assert!(
        text.ends_with("tokens 8 + 2 cached\n"),
        "the breakdown stands before the line: {text}"
    );
    let output = fixture.nuc(&["measure", "--transcripts", path, "--finding"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.starts_with("## Template release\n"), "{text}");
    assert!(
        text.ends_with("tokens 8 + 2 cached\n"),
        "the draft stands before the line: {text}"
    );

    std::fs::write(dir.join("s.jsonl"), "{\n").expect("written");
    let output = fixture.nuc(&["measure", "--transcripts", path]);
    assert_eq!(code(&output), Some(2));
    assert_eq!(stdout(&output), "");
}

/// Every rule ID `nuc` has had, kept beside this test.
const RULE_IDS: &str = include_str!("contract.rule-ids");

/// Verifies: G-6
#[test]
fn every_rule_keeps_its_id_and_is_explained() {
    let listed: Vec<&str> = RULE_IDS
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let known: Vec<&str> = nuc::rules::ALL
        .iter()
        .map(|rule| rule.id)
        .chain(nuc::hook::ALL.iter().map(|rule| rule.id))
        .chain(nuc::upgrade::ALL.iter().map(|rule| rule.id))
        .chain([nuc::gate::FIXUPS])
        .collect();
    for id in &listed {
        assert!(
            known.contains(id),
            "the rule ID '{id}' is gone: an ID is stable once listed, since nuc.toml files name it"
        );
    }
    let fixture = Fixture::new("contract-explain");
    for id in &known {
        assert!(
            listed.contains(id),
            "the rule '{id}' is not in contract.rule-ids: list it, and it stays from then on"
        );
        let output = fixture.nuc(&["explain", id]);
        assert_eq!(code(&output), Some(0), "{id}");
        let out = stdout(&output);
        let reason = out.strip_prefix(&format!("{id}: ")).unwrap_or_default();
        assert!(
            !reason.trim().is_empty(),
            "nuc explain {id} gives no reason: {out}"
        );
    }
}

/// Each sensor `nuc sense` ports answers `nuc explain` under the name `nuc sense` takes: what it
/// reads and what it reports, and what `--require` fails on where the sensor takes the option. A
/// name that is neither a rule nor a sensor is refused as before.
/// Verifies: API-command-line-explains-clauses, G-6
#[test]
fn every_sensor_is_explained_under_the_name_nuc_sense_takes() {
    let fixture = Fixture::new("contract-explain-sensors");
    for sensor in nuc::sense::ALL {
        let name = sensor.name;
        let output = fixture.nuc(&["explain", name]);
        assert_eq!(code(&output), Some(0), "{name}: {}", stderr(&output));
        let out = stdout(&output);
        let reason = out.strip_prefix(&format!("{name}: ")).unwrap_or_default();
        assert!(
            reason.contains("It reads ") && reason.contains("It reports "),
            "nuc explain {name} says what it reads and reports: {out}"
        );
        let requires = nuc::sense::takes(name, &["--require"])
            || nuc::sense::takes(name, &["--require", "sha"]);
        assert_eq!(
            reason.contains("With `--require"),
            requires,
            "nuc explain {name} says what --require fails on exactly where it takes it: {out}"
        );
    }
    for name in ["no-such-sensor", "sense/unknown:name"] {
        let output = fixture.nuc(&["explain", name]);
        assert_eq!(code(&output), Some(2), "{name}");
        assert_eq!(stdout(&output), "", "{name}");
    }
}

/// Every text `nuc explain` gives, by its rule ID or its sensor's name.
fn explained() -> Vec<(&'static str, &'static str)> {
    nuc::rules::ALL
        .iter()
        .map(|rule| (rule.id, rule.explain))
        .chain(nuc::hook::ALL.iter().map(|rule| (rule.id, rule.explain)))
        .chain(nuc::upgrade::ALL.iter().map(|rule| (rule.id, rule.explain)))
        .chain([(nuc::gate::FIXUPS, nuc::gate::FIXUPS_EXPLAIN)])
        .chain([(nuc::branch::ready::ID, nuc::branch::ready::EXPLAIN)])
        .chain(
            nuc::sense::ALL
                .iter()
                .map(|sensor| (sensor.name, sensor.explain)),
        )
        .collect()
}

/// No `nuc explain` text leads with a path of `scripts/`, which no template release from v0.16.0
/// ships: its first sentence names what holds on a tree without the runner (#229, point 7). No text
/// and no shim cites the ADR the ADR on the checks superseded, since every tree `nuc` decides has
/// the successor in force (API-floor-at-v0-19-0).
/// Verifies: G-6
#[test]
fn no_explain_text_leads_with_a_script_and_none_cites_the_old_adr() {
    let old = support::cat_id("NUC", "checks-are-bash");
    for (id, text) in explained() {
        let first = text.split(". ").next().unwrap_or(text);
        let words = first.split(|c: char| c.is_whitespace() || "(,:'\"".contains(c));
        assert!(
            !words
                .into_iter()
                .any(|word| word.starts_with("scripts/") || word.starts_with("<dir>/")),
            "nuc explain {id} leads with a path of scripts/: {first}"
        );
        assert!(!text.contains(&old), "nuc explain {id} cites {old}: {text}");
    }
    let dir = support::sources::root().join("shims");
    for entry in std::fs::read_dir(&dir).expect("shims/ is listed") {
        let path = entry.expect("an entry").path();
        let text = std::fs::read_to_string(&path).expect("a shim is read");
        assert!(!text.contains(&old), "{} cites {old}", path.display());
    }
}

/// Every key `nuc` has printed, kept beside this test.
const RULE_KEYS: &str = include_str!("contract.rule-keys");

/// The keys the shims under `shims/` write (API-pre-push-names-uncommitted-paths):
/// `[shim/<hook>:<reason>]` for a refusal or a warning of a shim's own, its hook the shim's own
/// name, and `[hook/<rule>:red]` for a red check, its rule one of `hook::ALL`.
fn shim_keys() -> Vec<(String, String)> {
    let dir = support::sources::root().join("shims");
    let mut keys = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("shims/ is listed") {
        let path = entry.expect("an entry").path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a name")
            .to_owned();
        let text = std::fs::read_to_string(&path).expect("a shim is read");
        let shim = text.split("[shim/").skip(1).map(|part| ("shim", part));
        let hook = text.split("[hook/").skip(1).map(|part| ("hook", part));
        for (area, part) in shim.chain(hook) {
            let key = part.split(']').next().expect("a key");
            let (id, reason) = key.split_once(':').expect("a key has a reason");
            if area == "shim" {
                assert_eq!(
                    id, name,
                    "shims/{name} writes the key of another shim, shim/{id}"
                );
            } else {
                assert!(
                    nuc::hook::ALL
                        .iter()
                        .any(|rule| rule.id == format!("hook/{id}")),
                    "shims/{name} writes hook/{id}, which is no hook rule"
                );
            }
            keys.push((format!("{area}/{id}"), reason.to_owned()));
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

/// The keys of the refusals of the commands that write, `[upgrade/run:<reason>]`,
/// `[blobs/run:<reason>]` (API-blob-lists-pinned-at-floor), `[budget/run:<reason>]`
/// (API-budget-silent-on-derived-trees), and `[setup/<mode>:<reason>]`
/// (API-setup-close-removes-budget-list).
fn run_keys() -> Vec<(String, String)> {
    let keyed = |run: &str, reasons: &[&str]| -> Vec<(String, String)> {
        reasons
            .iter()
            .map(|reason| (run.to_owned(), (*reason).to_owned()))
            .collect()
    };
    let mut keys = keyed(nuc::upgrade::RUN, nuc::upgrade::RUN_REASONS);
    keys.extend(keyed(nuc::blobs::RUN, nuc::blobs::RUN_REASONS));
    keys.extend(keyed(nuc::budget::RUN, nuc::budget::RUN_REASONS));
    for mode in [nuc::setup::Mode::Open, nuc::setup::Mode::Close] {
        keys.extend(keyed(&mode.key(), mode.reasons()));
    }
    keys
}

/// The keys of the refusals of `nuc branch ready` and `nuc branch handoff` that judge a hand-off.
fn branch_keys() -> Vec<(String, String)> {
    let ready = [
        nuc::branch::ready::SECTIONS,
        nuc::branch::ready::LANE,
        nuc::branch::ready::TOKENS,
    ]
    .map(|reason| (nuc::branch::ready::COMMAND.name, reason));
    let handoff = [
        nuc::branch::handoff::DRAFT,
        nuc::branch::handoff::CHECKS,
        nuc::branch::handoff::TRANSCRIPTS,
    ]
    .map(|reason| (nuc::branch::handoff::COMMAND.name, reason));
    ready
        .into_iter()
        .chain(handoff)
        .map(|(name, reason)| (format!("branch/{name}"), reason.to_owned()))
        .collect()
}

/// Verifies: API-command-line-explains-clauses, API-pre-push-names-uncommitted-paths, G-6
/// Verifies: API-toml-minimum-rules-workflows, API-sensors-join-by-own-adrs
/// Verifies: API-upgrade-takes-up-from-floor, API-floor-at-v0-19-0
/// Verifies: API-setup-close-removes-budget-list
#[test]
fn every_key_stays_once_listed_and_each_reason_is_in_lower_case() {
    assert!(
        nuc::hook::ALL
            .iter()
            .all(|rule| rule.id != nuc::placement::HOOK_KEY),
        "a hook rule takes the key of the refusals of every hook"
    );
    let listed: Vec<&str> = RULE_KEYS
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let declared: Vec<String> = nuc::rules::ALL
        .iter()
        .flat_map(|rule| rule.reasons.iter().map(move |reason| (rule.id, *reason)))
        .chain(
            nuc::hook::ALL
                .iter()
                .flat_map(|rule| rule.reasons.iter().map(move |reason| (rule.id, *reason))),
        )
        .map(|(id, reason)| (id.to_owned(), reason.to_owned()))
        .chain(shim_keys())
        .chain(nuc::sense::ALL.iter().flat_map(|sensor| {
            sensor
                .reasons
                .iter()
                .map(move |reason| (format!("sense/{}", sensor.name), (*reason).to_owned()))
        }))
        .chain(std::iter::once((
            "sense/unknown".to_owned(),
            nuc::sense::UNKNOWN
                .rsplit(':')
                .next()
                .expect("a reason")
                .to_owned(),
        )))
        .chain(
            nuc::config::Refusal::REASONS
                .iter()
                .map(|reason| (nuc::config::KEY.to_owned(), (*reason).to_owned())),
        )
        .chain(nuc::upgrade::ALL.iter().flat_map(|rule| {
            rule.reasons
                .iter()
                .map(move |reason| (rule.id.to_owned(), (*reason).to_owned()))
        }))
        .chain(run_keys())
        .chain([(nuc::gate::FIXUPS.to_owned(), nuc::gate::FIXUP.to_owned())])
        .chain(branch_keys())
        .chain(
            [
                nuc::placement::CHECK_KEY,
                nuc::placement::GATE_KEY,
                nuc::placement::HOOK_KEY,
            ]
            .map(|key| (key.to_owned(), nuc::placement::FLOOR.to_owned())),
        )
        .map(|(id, reason)| {
            assert!(
                reason.split('-').all(|word| {
                    !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase())
                }) && (id.starts_with("shim/") || !reason.contains('-')),
                "{id}: the reason '{reason}' is not one word of lower-case letters, or such words \
                 joined by hyphens under shim/"
            );
            format!("{id}:{reason}")
        })
        .collect();
    for key in &listed {
        assert!(
            declared.iter().any(|d| d == key),
            "the key '{key}' is gone: a key is stable once listed, since readers branch on it"
        );
    }
    for key in &declared {
        assert!(
            listed.contains(&key.as_str()),
            "the key '{key}' is not in contract.rule-keys: list it, and it stays from then on"
        );
    }
    let mut unique = declared.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(
        unique.len(),
        declared.len(),
        "a rule declares a reason twice"
    );
}

/// The keys no run of the suite can show, each with its reason, kept beside this test.
const UNSHOWN: &str = include_str!("contract.unshown");

/// The entries of a list kept beside a test: its lines but comments and blank ones, trimmed.
fn entries(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

/// Whether `text` names `key`: the key whole, with no letter, digit, hyphen, or slash before it
/// and no lower-case letter or hyphen after it, so that `a/b:mode` is not named by `a/b:modes`,
/// `a/b:mode-of`, or `xa/b:mode`.
fn names_key(text: &str, key: &str) -> bool {
    text.match_indices(key).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + key.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '/')
            && !after.is_some_and(|c| c.is_ascii_lowercase() || c == '-')
    })
}

/// The keys a table under `tests/tables/` or `tests/passes/` names by its columns: the field its
/// header calls `<what the output holds ...>`, up to its first subject, of each case but those
/// `cases` lists as not agreeing, `(table, case name)`, and those whose field opens with `!`,
/// which holds where no line ends in the key.
fn table_keys(table: &str, text: &str, cases: &[(&str, &str)]) -> Vec<String> {
    let header: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix('#'))
        .find(|line| line.contains("<what the output holds"))
        .unwrap_or_else(|| panic!("{table}: no header names the field of the output"))
        .trim()
        .split(" | ")
        .collect();
    let field = |name: &str| {
        header
            .iter()
            .position(|column| column.starts_with(name))
            .unwrap_or_else(|| panic!("{table}: the header names no field {name}"))
    };
    let (holds, name) = (field("<what the output holds"), field("<name>"));
    entries(text)
        .filter(|line| !line.starts_with('='))
        .filter_map(|line| {
            let fields: Vec<&str> = line.split(" | ").map(str::trim).collect();
            let disagrees = cases.contains(&(table, *fields.get(name)?));
            let key = fields.get(holds)?.split(" @ ").next()?;
            (!disagrees && !key.starts_with('!')).then(|| key.to_owned())
        })
        .collect()
}

/// The findings on the keys of `keys` against the places a key is shown in: each key that no
/// text of `texts` names, no table key of `tables` is, and no rule of `rules` fires with as its
/// one key, and that `unshown` does not list; each line of `unshown` without a reason, of a key
/// `keys` does not hold, or of a key shown after all.
fn unshown_findings(
    keys: &[&str],
    texts: &[String],
    tables: &[String],
    rules: &[String],
    unshown: &str,
) -> Vec<String> {
    let shown = |key: &str| {
        let (rule, _) = key.split_once(':').expect("a key has a reason");
        let one = keys
            .iter()
            .filter(|k| k.split(':').next() == Some(rule))
            .count()
            == 1;
        texts.iter().any(|text| names_key(text, key))
            || tables.iter().any(|k| k == key)
            || (one && rules.iter().any(|r| r == rule))
    };
    let mut findings = Vec::new();
    let mut listed = Vec::new();
    for line in entries(unshown) {
        let (key, reason) = line.split_once('|').unwrap_or((line, ""));
        let key = key.trim();
        listed.push(key);
        if reason.trim().is_empty() {
            findings.push(format!("contract.unshown lists '{key}' without a reason"));
        } else if !keys.contains(&key) {
            findings.push(format!(
                "contract.unshown lists '{key}', which contract.rule-keys does not"
            ));
        } else if shown(key) {
            findings.push(format!(
                "contract.unshown lists '{key}', which a test or a table shows: drop its line"
            ));
        }
    }
    for key in keys {
        if !shown(key) && !listed.contains(key) {
            findings.push(format!(
                "the key '{key}' is shown by no test or table: add a test that reaches it, or \
                 list it in contract.unshown with its reason"
            ));
        }
    }
    findings
}

/// The code of a Rust source without its `//` comments: a line that opens with `//` after any
/// blanks is dropped, and a line is cut where ` //` starts a trailing comment. A comment is no
/// run, so a key named only there is shown by no test. A `//` inside a string after a blank cuts
/// the line too, which may hide a key but never shows one. A block comment stays, so a key named
/// in one counts as shown; no test of this tree names a key there.
fn without_comments(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(|line| line.find(" //").map_or(line, |at| &line[..at]))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The texts a key is shown in, without their comments: every `.rs` file under `tests/`, and of
/// each under `src/` its unit tests, a file `tests.rs` whole and the rest of any other from its
/// `mod tests`.
fn test_texts() -> Vec<String> {
    let root = support::sources::root();
    let read = |path: &std::path::PathBuf| std::fs::read_to_string(path).expect("a source is read");
    let tests = support::sources::rust_files(&root.join("tests"), None)
        .iter()
        .map(read)
        .collect::<Vec<_>>();
    let units = support::sources::rust_files(&root.join("src"), None)
        .iter()
        .filter_map(|path| {
            let text = read(path);
            if path.file_name().is_some_and(|name| name == "tests.rs") {
                return Some(text);
            }
            let at = text.find("#[cfg(test)]\nmod tests {")?;
            Some(text[at..].to_owned())
        })
        .collect::<Vec<_>>();
    tests
        .into_iter()
        .chain(units)
        .map(|text| without_comments(&text))
        .collect()
}

/// Verifies: API-command-line-explains-clauses, NUC-decisions-cite-tests
#[test]
fn every_key_is_shown_by_a_test_or_listed_with_its_reason() {
    let root = support::sources::root();
    let keys: Vec<&str> = entries(RULE_KEYS).collect();
    let cases_text = std::fs::read_to_string(root.join("tests/tables.cases")).expect("the cases");
    let cases: Vec<(&str, &str)> = entries(&cases_text)
        .filter_map(|line| {
            let mut fields = line.split(" | ").map(str::trim);
            Some((fields.next()?, fields.next()?))
        })
        .collect();
    let mut tables = Vec::new();
    for dir in ["tests/tables", "tests/passes"] {
        for entry in std::fs::read_dir(root.join(dir)).expect("the tables are listed") {
            let path = entry.expect("an entry").path();
            let name = path.file_stem().and_then(|n| n.to_str()).expect("a name");
            let text = std::fs::read_to_string(&path).expect("a table is read");
            tables.extend(table_keys(name, &text, &cases));
        }
    }
    // No harness compares a rule on a tree of its own since the floor at v0.16.0: no key is
    // shown by a rule a comparison fires.
    let findings = unshown_findings(&keys, &test_texts(), &tables, &[], UNSHOWN);
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

/// Verifies: API-command-line-explains-clauses
#[test]
fn a_key_no_test_or_table_shows_is_named_and_one_a_table_shows_is_not() {
    let keys = ["a/b:shown", "a/b:tabled", "a/b:untested", "c/d:one"];
    let texts = ["assert!(out.ends_with(\"[a/b:shown]\"));".to_owned()];
    let table = "# <pass or fail> | <what the output holds, or -> | <name> | <tree>\n\
                 fail | a/b:tabled @ x | a case | -\n\
                 fail | a/b:untested @ x | a case that does not agree | -\n\
                 fail | !a/b:untested @ x | a case of no such line | -\n";
    let tables = table_keys("t", table, &[("t", "a case that does not agree")]);
    assert_eq!(tables, ["a/b:tabled"]);
    let rules = ["c/d".to_owned()];
    assert_eq!(
        unshown_findings(&keys, &texts, &tables, &rules, ""),
        [
            "the key 'a/b:untested' is shown by no test or table: add a test that reaches it, or \
             list it in contract.unshown with its reason"
        ]
    );
    assert!(
        unshown_findings(&keys, &texts, &tables, &rules, "a/b:untested | the bash's").is_empty()
    );
    let rules = ["a/b".to_owned()];
    let findings = unshown_findings(&keys, &texts, &tables, &rules, "");
    assert!(
        findings.len() == 2 && findings[0].contains("'a/b:untested'"),
        "a rule of several keys shows none of them by a row of a comparison: {findings:?}"
    );
}

/// Verifies: API-command-line-explains-clauses
#[test]
fn a_key_named_only_in_a_comment_is_not_shown() {
    let text = "/// Shows [a/b:doc].\n    // a/b:line\nlet _ = keys; // a/b:trailing\n\
                let url = \"https://x\"; assert!(out.ends_with(\"[a/b:code]\"));\n";
    let code = without_comments(text);
    for key in ["a/b:doc", "a/b:line", "a/b:trailing"] {
        assert!(!names_key(&code, key), "{key}: {code}");
    }
    assert!(names_key(&code, "a/b:code"), "{code}");
    // This line is a comment of a file `test_texts` reads, and no text it gives holds one.
    for text in test_texts() {
        let comment = text.lines().find(|l| l.trim_start().starts_with("//"));
        assert_eq!(comment, None);
    }
}

/// Verifies: API-command-line-explains-clauses
#[test]
fn a_listed_key_without_a_reason_or_shown_after_all_fails() {
    let keys = ["a/b:shown", "a/b:gone"];
    let texts = ["\"[a/b:shown]\" \"[a/b:goner]\" \"xa/b:gone\" \"a/b:gone-by\"".to_owned()];
    assert_eq!(
        unshown_findings(
            &keys,
            &texts,
            &[],
            &[],
            "a/b:gone |  \na/b:shown | a reason\nz/z:z | r"
        ),
        [
            "contract.unshown lists 'a/b:gone' without a reason",
            "contract.unshown lists 'a/b:shown', which a test or a table shows: drop its line",
            "contract.unshown lists 'z/z:z', which contract.rule-keys does not",
        ]
    );
    // A longer reason, or a key inside another rule's, names no key.
    assert_eq!(
        unshown_findings(&keys, &texts, &[], &[], "a/b:gone | a reason"),
        Vec::<String>::new()
    );
}

/// Verifies: ARCH-rules-hooks-plans-with-findings, G-6
#[test]
fn no_rule_id_is_held_twice_by_the_rules_the_hooks_and_the_take_up() {
    let mut seen = std::collections::BTreeSet::new();
    for id in nuc::rules::ALL
        .iter()
        .map(|rule| rule.id)
        .chain(nuc::hook::ALL.iter().map(|rule| rule.id))
        .chain(nuc::upgrade::ALL.iter().map(|rule| rule.id))
    {
        assert!(seen.insert(id), "the rule ID '{id}' is held twice");
    }
}

/// Verifies: ARCH-rules-ported-gh-for-settings
#[test]
fn a_rule_left_to_the_bash_is_refused_as_one_this_nuc_does_not_know() {
    for rule in ["shell/bash-floor", "shell/root"] {
        let config = format!("minimum = \"0.0.0\"\nrules = [\"{rule}\"]\n");
        let fixture =
            Fixture::project(&format!("left-{}", rule.replace('/', "-")), &config, README);
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(2), "{rule}: {}", stdout(&output));
        assert!(
            stderr(&output).contains(&format!(
                "turns on the rule '{rule}', which this nuc does not know"
            )),
            "{rule}: {}",
            stderr(&output)
        );
    }
}

const LINE: &str = "**Last design revision:** none yet, due after 2 changes.";

/// A project whose overview carries the line, with one commit.
fn project(name: &str, readme: &str, overview: &str) -> Fixture {
    let fixture = Fixture::project(name, CONFIG, readme);
    fixture.write("docs/ARCHITECTURE.md", &format!("# A\n\n{overview}\n"));
    fixture.commit("start");
    fixture
}

#[test]
fn the_sensor_left_to_the_bash_and_an_unknown_name_exit_two_with_their_key() {
    let fixture = project("sense-unknown", README, LINE);
    for name in ["red-commits", "no-such-sensor"] {
        let output = fixture.nuc(&["sense", name]);
        assert_eq!(code(&output), Some(2), "{name}");
        assert_eq!(stdout(&output), "", "{name}");
        assert!(
            stderr(&output).trim_end().ends_with("[sense/unknown:name]"),
            "{name}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn a_nuc_toml_above_this_nuc_refuses_before_the_name_is_judged() {
    let fixture = Fixture::project("sense-newer", "minimum = \"99.0.0\"\nrules = []\n", README);
    for name in ["revision-due", "no-such-sensor"] {
        let output = fixture.nuc(&["sense", name]);
        assert_eq!(code(&output), Some(2), "{name}");
        assert!(
            stderr(&output).contains("requires nuc 99.0.0 or later"),
            "{name}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn repo_names_the_repository_and_root_is_refused() {
    let fixture = project("sense-repo", README, LINE);
    let root = fixture.root().to_str().expect("UTF-8");
    let output = fixture.nuc_in("docs", &["sense", "revision-due", "--repo", root]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "Design revision sensor: 1 of 2 changes outside docs/ since the first commit — not yet due.\n"
    );
    let output = fixture.nuc(&["sense", "revision-due", "--root", root]);
    assert_eq!(code(&output), Some(2));
    assert!(stderr(&output).contains("usage:"), "{}", stderr(&output));
}

/// A README of the earliest release `nuc` decides.
const RELEASE_LINE: &str = "# Fixture\n\n- **Template release:** v0.19.0\n";
const BINDING_SCRIPT: &str = "scripts/sensor-binding-adrs.sh";

/// A repository for `rule-load` on v0.16.0: a `nuc.toml`, `AGENTS.md`, and an ADR in force whose
/// *Applies to* is prose.
/// The expected reports come from the template's `scripts/sensor-rule-load.sh` under
/// `LC_ALL=C`, run on a copy of each fixture.
fn rule_load_fixture(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    fixture.write("README.md", RELEASE_LINE);
    fixture.write("nuc.toml", "minimum = \"0.0.0\"\nrules = []\n");
    fixture.write("AGENTS.md", "# Agents\n\nRead — and then work.\n");
    fixture.write(
        "docs/adr/OPS-p.md",
        "# OPS-p: A\n\n- **Status:** 🟢 accepted\n- **Applies to:** every answer in prose\n\n\
         ## Decision\n\nX.\n",
    );
    fixture
}

/// The report of `nuc sense rule-load` on the fixture, or what it printed on the standard error
/// where it exits 2, with nothing on the standard output.
fn rule_load(fixture: &Fixture) -> Result<String, String> {
    let output = fixture.nuc(&["sense", "rule-load"]);
    match code(&output) {
        Some(0) => Ok(stdout(&output)),
        Some(2) => {
            assert_eq!(stdout(&output), "", "{}", stderr(&output));
            Err(stderr(&output))
        }
        other => panic!("exit {other:?}: {}", stderr(&output)),
    }
}

/// The refusal of `rule-load` that ends in the key, as shown.
fn rule_load_refused(result: Result<String, String>, key: &str) -> String {
    let refusal = result.expect_err("refused");
    assert!(refusal.trim_end().ends_with(key), "{refusal}");
    refusal
}

/// The start counts `AGENTS.md` and what `nuc`'s port of the binding ADRs sensor prints, the
/// drops of a proposed successor and the prose of an ADR in force among it; the skills follow,
/// largest first, a hidden one, one without `SKILL.md`, and one whose `SKILL.md` is a directory
/// left out.
/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn rule_load_reports_as_the_bash_where_the_binding_adrs_sensor_is_the_template_s() {
    let fixture = rule_load_fixture("rule-load-report");
    fixture
        .write(
            "docs/adr/README.md",
            "# ADRs\n\n| ADR | Title |\n| --- | --- |\n",
        )
        .write(
            "docs/adr/OPS-old.md",
            "# OPS-old: B\n\n- **Status:** 🟢 accepted\n- **Applies to:** `src/a/`, \
             `docs/x.md`, and the way a fixture is read\n",
        )
        .write(
            "docs/adr/OPS-new.md",
            "# OPS-new: C\n\n- **Status:** 🟡 proposed\n- **Applies to:** `src/a/`\n\
             - **Supersedes:** [OPS-old](OPS-old.md)\n",
        )
        .write(
            "docs/adr/OPS-gone.md",
            "# OPS-gone: D\n\n- **Status:** 🔴 rejected\n- **Applies to:** all words here\n",
        )
        .write(
            ".agents/skills/plan/SKILL.md",
            "---\nname: plan\n---\n\n# Plan\n\nCut the work.\n",
        )
        .write(
            ".agents/skills/review/SKILL.md",
            "Review it, word by word.\n",
        )
        .write(".agents/skills/.hidden/SKILL.md", "Not counted at all.\n")
        .write(".agents/skills/empty/SKILL.md", "")
        .write(".agents/skills/notes/README.md", "No skill file.\n");
    std::fs::create_dir_all(fixture.root().join(".agents/skills/odd/SKILL.md"))
        .expect("a directory");
    assert_eq!(
        rule_load(&fixture).unwrap(),
        "Rule load sensor: a session starts from 67 words: AGENTS.md 7, the binding ADRs sensor \
         60.\n  - a skill adds: plan 9, review 5, empty 0\n"
    );
}

/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn rule_load_reports_the_start_alone_without_skills_or_agents_md() {
    let fixture = rule_load_fixture("rule-load-bare");
    std::fs::remove_file(fixture.root().join("AGENTS.md")).expect("removed");
    std::fs::create_dir_all(fixture.root().join(".agents/skills")).expect("an empty directory");
    assert_eq!(
        rule_load(&fixture).unwrap(),
        "Rule load sensor: a session starts from 49 words: AGENTS.md 0, the binding ADRs sensor \
         49.\n"
    );
}

/// On a tree of v0.19.0 or later, or of `unreleased`, the sensor compares no blob and runs no
/// script of the tree: it reports with `nuc`'s port, whether the binding ADRs sensor is another
/// file or none. A tree with the runner is refused at the floor, and runs nothing either.
/// Verifies: API-sensors-join-by-own-adrs, API-floor-at-v0-19-0, Q-7
#[test]
fn rule_load_compares_no_blob_on_a_tree_whose_list_nuc_carries() {
    let fixture = rule_load_fixture("rule-load-list");
    let known = rule_load(&fixture).expect("a report");
    let canary = fixture.root().join("canary-ran");
    fixture.write(
        BINDING_SCRIPT,
        &format!("#!/usr/bin/env bash\ntouch '{}'\n", canary.display()),
    );
    for readme in ["v0.19.0", "v99.0.0", "unreleased"] {
        fixture.write(
            "README.md",
            &format!("# Fixture\n\n- **Template release:** {readme}\n"),
        );
        assert_eq!(
            rule_load(&fixture).as_deref(),
            Ok(known.as_str()),
            "{readme}"
        );
    }
    std::fs::remove_dir_all(fixture.root().join("scripts")).expect("removed");
    assert_eq!(
        rule_load(&fixture).as_deref(),
        Ok(known.as_str()),
        "without scripts/"
    );
    assert!(!canary.exists(), "the canary ran");
    fixture.write(
        BINDING_SCRIPT,
        &format!("#!/usr/bin/env bash\ntouch '{}'\n", canary.display()),
    );
    fixture.write("scripts/check-all.sh", "");
    rule_load_refused(rule_load(&fixture), "[sense/rule-load:floor]");
    assert!(!canary.exists(), "the canary ran");
}

/// The bash reports 56 words on both trees, its binding ADRs sensor 53; `nuc`'s port refuses each,
/// and the sensor exits 2 with its own key, the port's in its message.
/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn rule_load_refuses_a_tree_the_binding_adrs_port_refuses() {
    for (name, file, text, key) in [
        (
            "rule-load-space",
            "docs/adr/OPS-a b.md",
            "# OPS-q: A\n\n- **Status:** 🟡 proposed\n- **Applies to:** x\n",
            "[sense/binding-adrs:name]",
        ),
        (
            "rule-load-nul",
            "docs/adr/OPS-q.md",
            "# OPS-q: A\n\n- **Status:** 🟢 accepted\n- **Applies to:** some\0 prose\n",
            "[sense/binding-adrs:file]",
        ),
    ] {
        let fixture = rule_load_fixture(name);
        fixture
            .write("AGENTS.md", "one two three\n")
            .write(file, text);
        let shown = rule_load_refused(rule_load(&fixture), "[sense/rule-load:binding]");
        assert!(shown.contains(key), "{name}: {shown}");
        assert!(
            shown.trim_end().ends_with("[sense/rule-load:binding]"),
            "{name}: {shown}"
        );
    }
}

/// The bash's awk prints `a` of a skill named `a b`.
/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn rule_load_refuses_a_skill_whose_name_awk_splits() {
    let fixture = rule_load_fixture("rule-load-skill-name");
    fixture.write(".agents/skills/a b/SKILL.md", "one\n");
    rule_load_refused(rule_load(&fixture), "[sense/rule-load:name]");
}

/// What the bash reads through a link outside the repository, or as 0 words since it cannot read
/// it, is not decided.
/// Verifies: API-sensors-join-by-own-adrs
#[cfg(unix)]
#[test]
fn rule_load_refuses_a_file_outside_the_repository_or_one_it_cannot_read() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let outside = Fixture::new("rule-load-outside");
    outside
        .write("AGENTS.md", "far away\n")
        .write("skills/far/SKILL.md", "far away\n");
    for (name, link, target) in [
        ("rule-load-agents-out", "AGENTS.md", "AGENTS.md"),
        (
            "rule-load-skill-out",
            ".agents/skills/far/SKILL.md",
            "skills/far/SKILL.md",
        ),
        ("rule-load-skills-out", ".agents/skills", "skills"),
    ] {
        let fixture = rule_load_fixture(name);
        let at = fixture.root().join(link);
        let _ = std::fs::remove_file(&at);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("made");
        symlink(outside.root().join(target), &at).expect("linked");
        let shown = rule_load_refused(rule_load(&fixture), "[sense/rule-load:file]");
        assert!(shown.contains("outside"), "{name}: {shown}");
    }
    for (name, file) in [
        ("rule-load-agents-locked", "AGENTS.md"),
        ("rule-load-skill-locked", ".agents/skills/x/SKILL.md"),
    ] {
        let fixture = rule_load_fixture(name);
        fixture.write(file, "one\n");
        let path = fixture.root().join(file);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).expect("chmod");
        // Where the user reads it all the same, as root does, the case decides nothing.
        if std::fs::read(&path).is_err() {
            let shown = rule_load_refused(rule_load(&fixture), "[sense/rule-load:file]");
            assert!(shown.contains("unreadable"), "{name}: {shown}");
        }
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).expect("chmod");
    }
}

/// A skill's name that is no UTF-8 is not decided. On Linux alone, whose file systems take such a
/// name, where APFS refuses it.
/// Verifies: API-sensors-join-by-own-adrs
#[cfg(target_os = "linux")]
#[test]
fn rule_load_refuses_a_skill_whose_name_is_no_utf_8() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = rule_load_fixture("rule-load-skill-utf-8");
    let skill = fixture
        .root()
        .join(".agents/skills")
        .join(std::ffi::OsStr::from_bytes(b"x\xff"));
    std::fs::create_dir_all(&skill).expect("made");
    std::fs::write(skill.join("SKILL.md"), "one\n").expect("written");
    let shown = rule_load_refused(rule_load(&fixture), "[sense/rule-load:file]");
    assert!(shown.contains("no UTF-8"), "{shown}");
}

/// The sensor's run on the fixture exits 2, writes nothing on the standard output, and ends its
/// refusal in the key; the refusal, as shown.
fn sensor_refused(fixture: &Fixture, key: &str, args: &[&str]) -> String {
    let output = fixture.nuc(&[&["sense", sensor_of(key)][..], args].concat());
    assert_eq!(code(&output), Some(2), "{key}: {}", stdout(&output));
    assert_eq!(stdout(&output), "", "{key}");
    let err = stderr(&output);
    assert!(err.trim_end().ends_with(key), "{key}: {err}");
    err
}

/// A base that resolves to no commit is not decided by a sensor that reads a change, where the
/// bash exits 2.
/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn a_base_that_resolves_to_no_commit_is_not_decided() {
    let fixture = project("sense-ref", RELEASE_LINE, LINE);
    for key in [
        "[sense/binding-adrs:ref]",
        "[sense/plain-rules:ref]",
        "[sense/review-binding:ref]",
        "[sense/tests-kept:ref]",
    ] {
        let shown = sensor_refused(&fixture, key, &["nosuch", "HEAD"]);
        assert!(
            shown.contains("'nosuch' does not resolve"),
            "{key}: {shown}"
        );
    }
}

/// A file a sensor reads that holds a NUL byte, which the bash's awk and grep do not read as they
/// read the other bytes, is not decided: the overview of `revision-due`, a ticket of
/// `plan-frontier`, and a file of rules of `plain-rules` that the working tree adds.
/// Verifies: API-sensors-join-by-own-adrs, Q-1
#[test]
fn a_file_a_sensor_reads_with_a_nul_byte_is_not_decided() {
    let fixture = project("sense-nul-overview", RELEASE_LINE, "\0");
    sensor_refused(&fixture, "[sense/revision-due:file]", &[]);
    let fixture = project("sense-nul-ticket", RELEASE_LINE, LINE);
    fixture.write("docs/plan/s/01-a.md", "# A\n\0\n");
    sensor_refused(&fixture, "[sense/plan-frontier:file]", &[]);
    // A file of rules the working tree adds, which the sensor reads whole.
    let fixture = project("sense-nul-rules", RELEASE_LINE, LINE);
    fixture.write("AGENTS.md", "# Agent Guide\n\0\n");
    sensor_refused(&fixture, "[sense/plain-rules:file]", &["HEAD"]);
}

/// The directory of the workflows that resolves outside the repository is not listed, and
/// `action-refs` is not decided.
/// Verifies: API-sensors-join-by-own-adrs
#[cfg(unix)]
#[test]
fn action_refs_refuses_workflows_outside_the_repository() {
    let outside = Fixture::new("sense-action-refs-outside");
    outside.write("checks.yml", "jobs: {}\n");
    let fixture = project("sense-action-refs-file", RELEASE_LINE, LINE);
    std::fs::create_dir_all(fixture.root().join(".github")).expect("made");
    std::os::unix::fs::symlink(outside.root(), fixture.root().join(".github/workflows"))
        .expect("linked");
    sensor_refused(&fixture, "[sense/action-refs:file]", &[]);
}

/// A name git gives that is no UTF-8, which `nuc` cannot hand back to git, is not decided where
/// the sensor would read by it: a branch `backlog` reads the entries of, and a file of rules. On
/// Linux alone, whose file systems take such a name.
/// Verifies: API-sensors-join-by-own-adrs
#[cfg(target_os = "linux")]
#[test]
fn a_path_git_names_that_is_no_utf_8_is_not_decided() {
    use std::os::unix::ffi::OsStrExt;
    let name = |fixture: &Fixture, path: &[u8], text: &str| {
        let at = fixture.root().join(std::ffi::OsStr::from_bytes(path));
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("made");
        std::fs::write(at, text).expect("written");
    };
    let fixture = project("sense-backlog-name", RELEASE_LINE, LINE);
    fixture.write("docs/backlog/a.md", "# An entry\n");
    fixture.commit("entry");
    // The branch stands in packed-refs alone, as a loose ref of that name might not.
    let head = stdout(&fixture.git(&["rev-parse", "HEAD"]));
    let packed = [head.trim_end().as_bytes(), b" refs/heads/b\xff\n"].concat();
    std::fs::write(fixture.root().join(".git/packed-refs"), packed).expect("written");
    sensor_refused(&fixture, "[sense/backlog:name]", &[]);
    let fixture = project("sense-plain-name", RELEASE_LINE, LINE);
    name(
        &fixture,
        b"docs/adr/FIX-r\xffle.md",
        "# FIX: X\n\nThe human decides.\n",
    );
    fixture.commit("rule");
    sensor_refused(&fixture, "[sense/plain-rules:name]", &["HEAD~1", "HEAD"]);
}

/// git on the fixture, its author and committer dates those given.
fn git_at(fixture: &Fixture, authored: &str, committed: &str, args: &[&str]) {
    let output = support::cleared(&mut std::process::Command::new("git"))
        .env("GIT_AUTHOR_DATE", authored)
        .env("GIT_COMMITTER_DATE", committed)
        .arg("-C")
        .arg(fixture.root())
        .args(["-c", &format!("core.hooksPath={}", support::NULL_DEVICE)])
        .args(args)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git {args:?}: {}", stderr(&output));
}

/// A merge into main of a branch with one commit, authored and committed at the first two dates;
/// then where `hand_off` is given, a hand-off commit with it as its body and a `Reviewed-tree:`
/// trailer, at the merge's date; merged with the subject and, where given, the body.
fn merged(
    fixture: &Fixture,
    branch: &str,
    (authored, committed, merged): (&str, &str, &str),
    subject: &str,
    body: Option<&str>,
    hand_off: Option<&str>,
) {
    fixture.git(&["switch", "-q", "-c", branch, "main"]);
    fixture.write(&format!("{branch}.txt"), "work\n");
    fixture.git(&["add", "-A"]);
    git_at(
        fixture,
        authored,
        committed,
        &["commit", "-q", "-m", "work"],
    );
    if let Some(hand_off) = hand_off {
        let message = format!("docs(handoff): {branch}\n\n{hand_off}\n\nReviewed-tree: abc1234\n");
        git_at(
            fixture,
            merged,
            merged,
            &["commit", "-q", "--allow-empty", "-m", &message],
        );
    }
    fixture.git(&["switch", "-q", "main"]);
    git_at(
        fixture,
        merged,
        merged,
        &["merge", "-q", "--no-ff", "--no-commit", branch],
    );
    let mut commit = vec!["commit", "-q", "-m", subject];
    if let Some(body) = body {
        commit.extend(["-m", body]);
    }
    git_at(fixture, merged, merged, &commit);
}

/// A history of six merges since the tag v0.1.0 on main: their branches' dates differ by author
/// and committer and by time zone, one first commit is authored after its merge, one branch has a
/// merge of its own with a hand-off's trailer, and the hand-off commits carry Measures lines with
/// repeats, twice or as many as the rounds among them, and the field `A derived project acts on`,
/// as does one merge message.
/// A twin of it built in bash, run with the template's sensors under `LC_ALL=C`, gave the reports
/// these tests expect.
fn merges_fixture(name: &str, release: &str) -> Fixture {
    let fixture = Fixture::project(
        name,
        CONFIG,
        &format!("# Fixture\n\n- **Template release:** {release}\n"),
    );
    fixture.git(&["tag", "v0.1.0"]);
    merged(
        &fixture,
        "ticket/a",
        (
            "2026-11-02T08:00:00+05:00",
            "2026-11-02T20:00:00-08:00",
            "2026-11-03T10:00:00Z",
        ),
        "Merge pull request #1 from owner/ticket/a",
        None,
        Some(
            "- Measures: checks 24 s | review rounds 2 | repeats 1 | tokens 120 + 3400 cached\n\n## Doubts\n\n- A derived \
             project acts on: none",
        ),
    );
    merged(
        &fixture,
        "b",
        (
            "2026-11-04T09:00:00Z",
            "2026-11-04T09:00:00Z",
            "2026-11-04T08:00:00Z",
        ),
        "Merge branch 'b'",
        Some("- A derived project acts on:\n  - run x\n  - then y"),
        None,
    );
    merged(
        &fixture,
        "c",
        (
            "2026-11-05T08:00:00Z",
            "2026-11-05T08:00:00Z",
            "2026-11-06T09:30:00+02:00",
        ),
        "Merge pull request #3 from owner/c",
        Some("- A derived project acts on: ignored"),
        Some("- Measures: tokens - | review rounds 2 | repeats 1 | repeats 1"),
    );
    merged(
        &fixture,
        "d",
        (
            "2026-11-07T08:00:00Z",
            "2026-11-07T08:00:00Z",
            "2026-11-07T18:59:59Z",
        ),
        "Merge pull request #4 from owner/d",
        None,
        Some("- Measures: review rounds 2 | repeats 2\n- A derived project acts on: Nothing."),
    );
    merged(
        &fixture,
        "e",
        (
            "2026-11-08T08:00:00Z",
            "2026-11-08T08:00:00Z",
            "2026-11-08T09:00:00Z",
        ),
        "Merge pull request #5 from owner/e",
        Some("no field"),
        None,
    );
    merged_with_a_merge(&fixture);
    fixture
}

/// The merge into main of a branch `f` with a merge of its own, which is no merge on the
/// first-parent line of main and carries a hand-off's trailer and Measures line, which the finder
/// leaves out.
fn merged_with_a_merge(fixture: &Fixture) {
    fixture.git(&["switch", "-q", "-c", "f", "main"]);
    fixture.write("f.txt", "f\n").git(&["add", "-A"]);
    let at = "2026-11-09T08:00:00Z";
    git_at(fixture, at, at, &["commit", "-q", "-m", "f"]);
    fixture.git(&["switch", "-q", "-c", "f-side", "main"]);
    fixture.write("f-side.txt", "s\n").git(&["add", "-A"]);
    let side = ["2026-11-09T07:00:00Z", "2026-11-09T09:00:00Z"];
    git_at(fixture, side[0], side[1], &["commit", "-q", "-m", "f side"]);
    fixture.git(&["switch", "-q", "f"]);
    let at = "2026-11-09T10:00:00Z";
    git_at(
        fixture,
        at,
        at,
        // The merge carries a hand-off's trailer and Measures line, which the finder leaves out.
        &[
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "Merge f-side",
            "-m",
            "- Measures: review rounds 5\n\nReviewed-tree: abc1234",
            "f-side",
        ],
    );
    fixture.git(&["switch", "-q", "main"]);
    let at = "2026-11-09T12:00:00Z";
    let subject = "Merge pull request #6 from owner/f";
    git_at(
        fixture,
        at,
        at,
        &["merge", "-q", "--no-ff", "-m", subject, "f"],
    );
}

/// The report of the bash of v0.15.0 on the twin of the history.
const MEASURES: &str =
    "Work measures sensor: 6 merges on main, the newest 6 read; 5 of them carry \
no tokens.
  - #6 f: 4 h from its first commit to its merge, rounds of review unknown, tokens unknown
  - #5 e: 1 h from its first commit to its merge, rounds of review unknown, tokens unknown
  - #4 d: 10 h from its first commit to its merge, 2 rounds of review, repeats unknown, tokens \
unknown
  - #3 c: 23 h from its first commit to its merge, 2 rounds of review, repeats unknown, tokens \
unknown
  - Merge branch 'b': -1 h from its first commit to its merge, rounds of review unknown, tokens \
unknown
  - #1 ticket/a: 31 h from its first commit to its merge, 2 rounds of review, 1 of them repeats, \
tokens 120 + 3400 cached
";

/// `nuc sense work-measures` on a history of merges whose branches carry hand-off commits reports
/// as the bash of v0.15.0, the repeats and the tokens of each merge, and alike where the README
/// says `unreleased`; twice or as many repeats as rounds read as unknown. The hours are the same
/// under two time zones, since git gives the times in seconds since the epoch.
/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn work_measures_reports_the_merges_as_the_bash() {
    for release in ["v0.19.0", "unreleased"] {
        let fixture = merges_fixture(&format!("sense-measures-{release}"), release);
        for tz in ["UTC", "Asia/Kathmandu"] {
            let output = fixture.nuc_with(&[("TZ", tz)], &["sense", "work-measures"]);
            assert_eq!(
                code(&output),
                Some(0),
                "{release} {tz}: {}",
                stderr(&output)
            );
            assert_eq!(stdout(&output), MEASURES, "{release} {tz}");
        }
    }
}

/// `nuc sense release-notes` on v0.16.0 reads the field of each merge since the tag from the
/// hand-off commit of its branch, else from the merge message, and says where neither has it; the
/// tag is the one `--since` names, else the tag `v*` of the highest version, not the newest;
/// `--since` a name that is no tag exits 2. With every tag on `main`, the last release is the tag
/// 0.16.9 named.
/// Verifies: API-sensors-join-by-own-adrs, API-release-notes-sum-the-budget
#[test]
fn release_notes_reads_the_field_of_each_merge_as_the_bash() {
    let fixture = merges_fixture("sense-notes", "v0.19.0");
    fixture.git(&["branch", "side", "main"]);
    fixture.git(&["tag", "v0.10.0", "HEAD~2"]);
    fixture.git(&["tag", "v0.9.0", "HEAD"]);
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "after"]);
    let output = fixture.nuc(&["sense", "release-notes"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "Release notes sensor: what a derived project acts on, from the 2 merges listed since v0.10.0:
  - #5 e: its branch has no hand-off commit, and its merge message has no field 'A derived project acts on'.
  - #6 f: its branch has no hand-off commit, and its merge message has no field 'A derived project acts on'.
"
    );
    let output = fixture.nuc(&["sense", "release-notes", "--since", "v0.1.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "Release notes sensor: what a derived project acts on, from the 6 merges listed since v0.1.0:
  - #1 ticket/a, from its hand-off commit: none
  - Merge branch 'b', from its merge message, since its branch has no hand-off commit:
      - run x
      - then y
  - #3 c: its hand-off commit has no field 'A derived project acts on'.
  - #4 d, from its hand-off commit: Nothing.
  - #5 e: its branch has no hand-off commit, and its merge message has no field 'A derived project acts on'.
  - #6 f: its branch has no hand-off commit, and its merge message has no field 'A derived project acts on'.
"
    );
    for since in ["side", "v9.9.9"] {
        let output = fixture.nuc(&["sense", "release-notes", "--since", since]);
        assert_eq!(code(&output), Some(2), "{since}");
        assert_eq!(stdout(&output), "", "{since}");
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with("[sense/release-notes:tag]"),
            "{since}: {}",
            stderr(&output)
        );
    }
}

/// A tag whose name is no UTF-8, which `nuc` cannot hand back to git, is not decided where
/// release-notes would read the merges since it: exit 2 with `[sense/release-notes:name]`, where
/// the bash reports.
/// Verifies: API-sensors-join-by-own-adrs
#[cfg(unix)]
#[test]
fn release_notes_refuses_a_tag_whose_name_is_no_utf_8() {
    use std::io::Write;
    let fixture = merges_fixture("sense-notes-name", "v0.19.0");
    // The tag stands in packed-refs alone: a file system that holds only UTF-8 names, as APFS on
    // macOS, cannot hold it as a loose ref.
    let head = stdout(&fixture.git(&["rev-parse", "HEAD"]));
    let mut packed = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(fixture.root().join(".git/packed-refs"))
        .expect("packed-refs opens");
    packed
        .write_all(&[head.trim_end().as_bytes(), b" refs/tags/v1\xff\n"].concat())
        .expect("packed-refs is written");
    drop(packed);
    let tags = fixture.git(&["tag", "--list", "v1*"]);
    assert_eq!(tags.stdout, b"v1\xff\n");
    let loose: Vec<_> = std::fs::read_dir(fixture.root().join(".git/refs/tags"))
        .expect("the loose tags are readable")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert!(
        loose.iter().all(|name| name.to_str().is_some()),
        "a loose tag of no UTF-8: {loose:?}"
    );
    let output = fixture.nuc(&["sense", "release-notes"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/release-notes:name]"),
        "{}",
        stderr(&output)
    );
}

/// The hand-off commit of review-binding is no merge: a merge with a
/// `Reviewed-tree:` trailer between the base and the head binds nothing, as the bash's
/// `git rev-list --no-merges` leaves it out.
/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn review_binding_reads_no_merge_as_the_hand_off_commit() {
    let fixture = Fixture::project("sense-rb-merge", CONFIG, RELEASE_LINE);
    fixture.git(&["switch", "-q", "-c", "work"]);
    fixture.write("a.txt", "a\n").commit("a");
    fixture.git(&["switch", "-q", "-c", "side", "main"]);
    fixture.write("s.txt", "s\n").commit("s");
    fixture.git(&["switch", "-q", "work"]);
    fixture.git(&[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "Merge side",
        "-m",
        "Reviewed-tree: abc1234",
        "side",
    ]);
    let output = fixture.nuc(&["sense", "review-binding", "main", "work"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.contains(
            ", bound only by a hand-off commit with the trailers Reviewed-tree and Reviewed-base \
             (AGENTS.md, section 5); 1 finding below.\n"
        ),
        "{text}"
    );
}

/// Without main, `nuc sense work-measures` reads no merge, and without a tag `v*` that `HEAD`
/// holds, `nuc sense release-notes` reads none, as their bash says.
/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn work_measures_and_release_notes_say_when_there_is_nothing_to_read() {
    let fixture = merges_fixture("sense-nothing", "v0.19.0");
    fixture.git(&["branch", "-q", "-m", "main", "trunk"]);
    fixture.git(&["tag", "-d", "v0.1.0"]);
    for (name, want) in [
        (
            "work-measures",
            "Work measures sensor: no merge on main — nothing to report.\n",
        ),
        (
            "release-notes",
            "Release notes sensor: no tag v* is reachable from HEAD — nothing to report; --since \
             <tag> names one.\n",
        ),
    ] {
        let output = fixture.nuc(&["sense", name]);
        assert_eq!(code(&output), Some(0), "{name}: {}", stderr(&output));
        assert_eq!(stdout(&output), want, "{name}");
    }
}

/// A merge into main, of the subject `Merge pull request #<n> from o/b<n>`, of a branch `b<n>`
/// whose one commit writes `b<n>.txt` and what `edit` does to the tree, staged as a whole.
fn notes_merge(fixture: &Fixture, n: usize, edit: impl Fn(&Fixture)) {
    let branch = format!("b{n}");
    fixture.git(&["switch", "-q", "-c", &branch, "main"]);
    fixture.write(&format!("{branch}.txt"), "work\n");
    edit(fixture);
    fixture.git(&["add", "-A"]);
    fixture.git(&["commit", "-q", "-m", "work"]);
    fixture.git(&["switch", "-q", "main"]);
    let subject = format!("Merge pull request #{n} from o/{branch}");
    fixture.git(&["merge", "-q", "--no-ff", "-m", &subject, &branch]);
}

/// The line of the report for the merge `#<n> b<n>` of [`notes_merge`].
fn notes_line(n: usize) -> String {
    format!(
        "  - #{n} b{n}: its branch has no hand-off commit, and its merge message has no field 'A \
         derived project acts on'.\n"
    )
}

/// `nuc sense release-notes` in the fixture, which must exit 0, and its report.
fn notes(fixture: &Fixture, args: &[&str]) -> String {
    let output = fixture.nuc(&[&["sense", "release-notes"][..], args].concat());
    assert_eq!(code(&output), Some(0), "{args:?}: {}", stderr(&output));
    stdout(&output)
}

/// Without `--since`, the last release is the tag `v*` of the highest version whose commit `HEAD`
/// holds, or whose one parent it holds: a tag on a release commit beside `main`, lightweight or
/// annotated, is the last release over an older tag on `main`. A tag on a commit of two parents
/// whose first parent `HEAD` holds is none, nor is a tag that peels to no commit.
/// Verifies: API-release-notes-sum-the-budget
#[test]
fn release_notes_take_the_last_release_beside_main() {
    for annotated in [false, true] {
        let fixture = Fixture::project(&format!("notes-beside-{annotated}"), CONFIG, RELEASE_LINE);
        fixture.git(&["tag", "v0.1.0"]);
        notes_merge(&fixture, 1, |_| {});
        fixture.git(&["switch", "-q", "-c", "release", "main"]);
        fixture
            .write("version.txt", "0.2.0\n")
            .commit("chore(release): 0.2.0");
        if annotated {
            fixture.git(&["tag", "-a", "-m", "release 0.2.0", "v0.2.0"]);
        } else {
            fixture.git(&["tag", "v0.2.0"]);
        }
        fixture.git(&["switch", "-q", "-c", "side", "main"]);
        fixture.write("side.txt", "side\n").commit("side");
        fixture.git(&["switch", "-q", "-c", "two", "main"]);
        fixture.git(&["merge", "-q", "--no-ff", "-m", "two parents", "side"]);
        fixture.git(&["tag", "v0.3.0"]);
        fixture.git(&["tag", "v0.9.0", "main^{tree}"]);
        fixture.git(&["switch", "-q", "main"]);
        notes_merge(&fixture, 2, |_| {});
        assert_eq!(
            notes(&fixture, &[]),
            format!(
                "Release notes sensor: what a derived project acts on, from the 1 merge listed \
                 since v0.2.0:\n{}",
                notes_line(2)
            ),
            "annotated {annotated}"
        );
    }
}

/// The release sum of `docs/budget.txt`: each line at `HEAD` that rose or entered since the last
/// release, with its rise, after the report of the merges, and the sum; a malformed line at the
/// tag names no item, and a list absent at the tag, as `--since` an older tag finds it, makes each
/// entry at `HEAD` one that entered.
/// Verifies: API-release-notes-sum-the-budget
#[test]
fn release_notes_print_the_release_sum_of_the_budget_list() {
    let fixture = Fixture::project("notes-sum", CONFIG, RELEASE_LINE);
    fixture.git(&["tag", "v0.1.0"]);
    notes_merge(&fixture, 1, |fixture| {
        fixture.write(
            "docs/budget.txt",
            "# The counts.\n100 AGENTS.md\n50 docs/adr/NUC-a.md\n  3 docs/adr/NUC-b.md\n9 x\n",
        );
    });
    fixture.git(&["tag", "v0.2.0"]);
    notes_merge(&fixture, 2, |fixture| {
        fixture.write(
            "docs/budget.txt",
            "120 AGENTS.md\n50 docs/adr/NUC-a.md\n8 docs/adr/NUC-b.md\n",
        );
    });
    assert_eq!(
        notes(&fixture, &[]),
        format!(
            "Release notes sensor: what a derived project acts on, from the 1 merge listed since \
             v0.2.0:\n{}\
             Release notes sensor: the release sum of docs/budget.txt since v0.2.0 is +28 words, \
             in 2 lines:\n  - AGENTS.md: +20, from 100 to 120\n  - docs/adr/NUC-b.md: +8, \
             entered\n",
            notes_line(2)
        )
    );
    assert_eq!(
        notes(&fixture, &["--since", "v0.1.0"]),
        format!(
            "Release notes sensor: what a derived project acts on, from the 2 merges listed since \
             v0.1.0:\n{}{}\
             Release notes sensor: the release sum of docs/budget.txt since v0.1.0 is +178 words, \
             in 3 lines:\n  - AGENTS.md: +120, entered\n  - docs/adr/NUC-a.md: +50, entered\n  - \
             docs/adr/NUC-b.md: +8, entered\n",
            notes_line(1),
            notes_line(2)
        )
    );
}

/// A list whose lines only fell or kept their counts prints the line of no rise, and a malformed
/// line at `HEAD` is named in its line, after the lines of the rises, and stops nothing; one rise
/// of one word is named in the singular; a list of mode 100755 is a list, and the line of no merge
/// is followed by the lines on the budget.
/// Verifies: API-release-notes-sum-the-budget
#[test]
fn release_notes_name_no_rise_and_each_malformed_line() {
    let fixture = Fixture::project("notes-no-rise", CONFIG, RELEASE_LINE);
    fixture
        .write("docs/budget.txt", "10 AGENTS.md\n5 docs/adr/NUC-a.md\n")
        .commit("budget");
    fixture.git(&["tag", "v0.1.0"]);
    notes_merge(&fixture, 1, |fixture| {
        fixture.write(
            "docs/budget.txt",
            "9 AGENTS.md\n5 docs/adr/NUC-a.md\nfive docs/adr/NUC-b.md\n",
        );
    });
    let malformed = "  - line 3 of docs/budget.txt is malformed and not counted: five \
                     docs/adr/NUC-b.md\n";
    assert_eq!(
        notes(&fixture, &[]),
        format!(
            "Release notes sensor: what a derived project acts on, from the 1 merge listed since \
             v0.1.0:\n{}\
             Release notes sensor: no line of docs/budget.txt rose or entered since v0.1.0.\n\
             {malformed}",
            notes_line(1)
        )
    );
    notes_merge(&fixture, 2, |fixture| {
        fixture.write(
            "docs/budget.txt",
            "9 AGENTS.md\n5 docs/adr/NUC-a.md\nfive docs/adr/NUC-b.md\n1 docs/adr/NUC-c.md\n",
        );
        fixture.git(&["add", "-A"]);
        fixture.git(&["update-index", "--chmod=+x", "docs/budget.txt"]);
    });
    fixture.git(&["tag", "v0.2.0", "HEAD^1"]);
    assert_eq!(
        notes(&fixture, &[]),
        format!(
            "Release notes sensor: what a derived project acts on, from the 1 merge listed since \
             v0.2.0:\n{}\
             Release notes sensor: the release sum of docs/budget.txt since v0.2.0 is +1 word, in \
             1 line:\n  - docs/adr/NUC-c.md: +1, entered\n{malformed}",
            notes_line(2)
        )
    );
    fixture.git(&["tag", "v0.3.0"]);
    assert_eq!(
        notes(&fixture, &["--since", "v0.3.0"]),
        format!(
            "Release notes sensor: no merge since v0.3.0 — nothing to report.\n\
             Release notes sensor: no line of docs/budget.txt rose or entered since v0.3.0.\n\
             {malformed}"
        )
    );
}

/// On an unborn `HEAD`, which holds no commit, no tag counts, a tag on a commit of one parent
/// neither: the sensor prints its line of no tag `v*` and exits 0, as 0.16.9 did.
/// Verifies: API-release-notes-sum-the-budget
#[test]
fn release_notes_find_no_release_on_an_unborn_head() {
    let fixture = Fixture::project("notes-unborn", CONFIG, RELEASE_LINE);
    fixture
        .write("docs/budget.txt", "1 AGENTS.md\n")
        .commit("budget");
    fixture.git(&["tag", "v0.1.0"]);
    fixture.git(&["checkout", "-q", "--orphan", "fresh"]);
    assert_eq!(
        notes(&fixture, &[]),
        "Release notes sensor: no tag v* is reachable from HEAD — nothing to report; --since \
         <tag> names one.\n"
    );
}

/// A tree whose `HEAD` holds no list prints no line on the budget, byte for byte as 0.16.9: the
/// list left at `HEAD`, a list in the working tree alone, and a symbolic link at its path.
/// Verifies: API-release-notes-sum-the-budget
#[test]
fn release_notes_print_no_budget_line_where_head_holds_no_list() {
    let fixture = Fixture::project("notes-no-list", CONFIG, RELEASE_LINE);
    fixture
        .write(
            "docs/budget.txt",
            "10 AGENTS.md
",
        )
        .commit("budget");
    fixture.git(&["tag", "v0.1.0"]);
    notes_merge(&fixture, 1, |fixture| {
        fixture.git(&["rm", "-q", "docs/budget.txt"]);
    });
    let want = format!(
        "Release notes sensor: what a derived project acts on, from the 1 merge listed since \
         v0.1.0:\n{}",
        notes_line(1)
    );
    assert_eq!(notes(&fixture, &[]), want);
    fixture.write("docs/budget.txt", "20 AGENTS.md\n");
    assert_eq!(
        notes(&fixture, &[]),
        want,
        "a list in the working tree alone"
    );
    fixture.write("real.txt", "20 AGENTS.md\n");
    fixture.git(&["add", "real.txt"]);
    fixture.git(&["commit", "-q", "-m", "the list's target"]);
    let blob = fixture.git_with_input(&["hash-object", "-w", "--stdin"], b"real.txt");
    let blob = stdout(&blob);
    fixture.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("120000,{},docs/budget.txt", blob.trim_end()),
    ]);
    fixture.git(&["commit", "-q", "-m", "a link"]);
    assert_eq!(notes(&fixture, &[]), want, "a symbolic link");
}

#[test]
fn a_sensor_that_cannot_read_its_input_exits_two_with_its_key() {
    for (name, overview, key) in [
        ("sense-no-line", "No line.", "[sense/revision-due:line]"),
        (
            "sense-unreadable",
            "**Last design revision:** soon, due after some changes.",
            "[sense/revision-due:unreadable]",
        ),
    ] {
        let fixture = project(name, README, overview);
        let output = fixture.nuc(&["sense", "revision-due"]);
        assert_eq!(code(&output), Some(2), "{name}");
        assert_eq!(stdout(&output), "", "{name}");
        assert!(
            stderr(&output).trim_end().ends_with(key),
            "{name}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn a_due_revision_names_the_entries_its_changes_touched() {
    let fixture = project("sense-due", RELEASE_LINE, LINE);
    fixture.write("src/a.rs", "a\n");
    fixture.commit("a");
    fixture.write("src/b.rs", "b\n");
    fixture.commit("b");
    let output = fixture.nuc(&["sense", "revision-due"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.starts_with(
            "Design revision sensor: 3 changes outside docs/ since the first commit, due after 2 — DUE:"
        ),
        "{text}"
    );
    // The ties stand in the order `sort -rn` gives them in the C locale: by the line, descending.
    assert!(
        text.ends_with(
            "(NUC-design-is-revised §5).\n  - src/ (2 changes)\n  - nuc.toml (1 change)\n  - README.md (1 change)\n"
        ),
        "{text}"
    );
}

/// A project whose overview carries a revision dated 2026-01-01, due after the number of changes,
/// committed with the plan of each spec: its `spec.md` and two tickets.
fn planned(name: &str, due_after: u32, specs: &[&str]) -> Fixture {
    let fixture = Fixture::project(name, CONFIG, README);
    fixture.write(
        "docs/ARCHITECTURE.md",
        &format!("# A\n\n**Last design revision:** 2026-01-01, due after {due_after} changes.\n"),
    );
    for spec in specs {
        for file in ["spec.md", "01-a.md", "02-b.md"] {
            fixture.write(&format!("docs/plan/{spec}/{file}"), "x\n");
        }
    }
    fixture.commit("plan");
    fixture
}

/// One commit on the fixture's branch that appends to each path, or removes it where it starts with
/// `-`, with the message.
fn change(fixture: &Fixture, message: &str, paths: &[&str]) {
    for path in paths {
        match path.strip_prefix('-') {
            Some(gone) => {
                fixture.git(&["rm", "-q", gone]);
            }
            None => {
                let file = fixture.root().join(path);
                let mut text = std::fs::read_to_string(&file).unwrap_or_default();
                text.push_str("change\n");
                fixture.write(path, &text);
            }
        }
    }
    fixture.commit(message);
}

/// Merge the branch into main without a fast-forward, with the message.
fn merge(fixture: &Fixture, branch: &str, message: &str) {
    fixture.git(&["switch", "-q", "main"]);
    let output = fixture.git(&["merge", "-q", "--no-ff", "-m", message, branch]);
    assert!(output.status.success(), "{}", stderr(&output));
}

/// `revision-due` on the fixture as the README's release names it: its exit and its report.
fn revision_due_at(fixture: &Fixture, release: &str) -> (Option<i32>, String) {
    fixture.write(
        "README.md",
        &format!("# Fixture\n\n- **Template release:** {release}\n"),
    );
    let output = fixture.nuc(&["sense", "revision-due"]);
    (code(&output), stdout(&output))
}

/// The first line of a report that is not due.
fn not_due(count: u32, of: u32) -> String {
    format!(
        "Design revision sensor: {count} of {of} changes outside docs/ since 2026-01-01 — not yet due.\n"
    )
}

/// The count leaves out the changes of a spec closed after two ticket branches' merges, a pull
/// request's and git's, and names the spec, as the bash reports it, the directories only what it
/// counts.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn revision_due_leaves_out_the_changes_of_a_closed_spec() {
    let fixture = planned("sense-revision-closed", 2, &["s1"]);
    fixture.git(&["switch", "-q", "-c", "ticket/s1/01-a"]);
    change(&fixture, "work", &["src/a.rs", "-docs/plan/s1/01-a.md"]);
    merge(
        &fixture,
        "ticket/s1/01-a",
        "Merge pull request #1 from o/ticket/s1/01-a",
    );
    fixture.git(&["switch", "-q", "-c", "ticket/s1/02-b"]);
    change(&fixture, "work", &["lib/b.rs"]);
    merge(&fixture, "ticket/s1/02-b", "Merge branch 'ticket/s1/02-b'");
    change(&fixture, "other", &["tools/t"]);
    change(&fixture, "close", &["src/c.rs", "-docs/plan/s1/spec.md"]);
    change(&fixture, "after", &["src/d.rs"]);
    let due = "Design revision sensor: {n} changes outside docs/ since 2026-01-01, due after 2 — DUE: \
               run the design-revision skill over the directories they touched, then move the line \
               (NUC-design-is-revised §5).\n";
    let left = "  3 changes of the closed spec s1 are left out: the spec's revision surveyed them \
                (NUC-design-is-revised §4).\n";
    for release in ["v0.19.0", "unreleased"] {
        assert_eq!(
            revision_due_at(&fixture, release),
            (
                Some(0),
                format!(
                    "{}{left}  - tools/ (1 change)\n  - src/ (1 change)\n",
                    due.replace("{n}", "2")
                )
            ),
            "{release}"
        );
    }
}

/// Of four closed specs, the report names the three it met first, newest first, and the number of
/// the rest, as the bash does.
/// Verifies: API-floor-at-v0-19-0
#[test]
fn revision_due_names_three_closed_specs_and_the_number_of_the_rest() {
    let fixture = planned("sense-revision-many", 9, &["s1", "s2", "s3", "s4"]);
    for spec in ["s1", "s2", "s3", "s4"] {
        change(
            &fixture,
            &format!("ticket 01 of {spec}"),
            &[&format!("src/{spec}.rs")],
        );
        change(
            &fixture,
            &format!("close {spec}"),
            &[&format!("-docs/plan/{spec}/spec.md")],
        );
    }
    change(&fixture, "other", &["tools/t"]);
    assert_eq!(
        revision_due_at(&fixture, "v0.19.0"),
        (
            Some(0),
            format!(
                "{}  4 changes of the closed specs s4, s3, s2 and 1 more are left out: each spec's \
                 revision surveyed them (NUC-design-is-revised §4).\n",
                not_due(1, 9)
            )
        )
    );
}

/// A closing merge whose range also carries a change whose message names a ticket of the open spec
/// s2: s1 leaves out only its own change, as the bash does.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn revision_due_gives_a_closing_merge_its_own_spec_s_changes_alone() {
    let fixture = planned("sense-revision-gathered", 9, &["s1", "s2"]);
    fixture.git(&["switch", "-q", "-c", "revise"]);
    change(&fixture, "close", &["-docs/plan/s1/spec.md"]);
    change(&fixture, "ticket 01 of s2", &["src/a.rs"]);
    change(&fixture, "survey", &["src/b.rs"]);
    merge(
        &fixture,
        "revise",
        "Merge pull request #5 from o/docs/revise",
    );
    change(&fixture, "other", &["tools/t"]);
    assert_eq!(
        revision_due_at(&fixture, "v0.19.0"),
        (
            Some(0),
            format!(
                "{}  1 change of the closed spec s1 is left out: the spec's revision surveyed it \
                 (NUC-design-is-revised §4).\n",
                not_due(2, 9)
            )
        )
    );
}

/// A change whose message names a ticket of a closed spec, or the spec, as a word of its own,
/// across a wrapped line too, is left out as the bash leaves it out; one that names it inside
/// another word, on either side, counts.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn revision_due_leaves_out_a_change_whose_message_names_a_closed_spec() {
    let fixture = planned("sense-revision-named", 9, &["s1"]);
    change(&fixture, "ticket 03 of s1", &["src/a.rs"]);
    change(&fixture, "Tickets 01, 02, and 03 of s1.", &["src/b.rs"]);
    change(&fixture, "the revision of spec s1", &["src/c.rs"]);
    change(
        &fixture,
        "land a\n\nLands ticket 01 of\ns1, wrapped.",
        &["src/d.rs"],
    );
    change(&fixture, "cites NUC-s1", &["src/e.rs"]);
    change(&fixture, "spec s1x and tickets 01 of s1-two", &["src/f.rs"]);
    change(&fixture, "NUC-spec s1", &["src/g.rs"]);
    change(&fixture, "xticket 01 of s1", &["src/h.rs"]);
    change(&fixture, "close", &["-docs/plan/s1/spec.md"]);
    for release in ["v0.19.0", "unreleased"] {
        assert_eq!(
            revision_due_at(&fixture, release),
            (
                Some(0),
                format!(
                    "{}  4 changes of the closed spec s1 are left out: the spec's revision surveyed \
                     them (NUC-design-is-revised §4).\n",
                    not_due(4, 9)
                )
            ),
            "{release}"
        );
    }
}

/// The line that the closed spec of a report leaves its changes out, one change or several.
fn left_line(n: u32, spec: &str) -> String {
    let (s, is, them) = if n == 1 {
        ("", "is", "it")
    } else {
        ("s", "are", "them")
    };
    format!(
        "  {n} change{s} of the closed spec {spec} {is} left out: the spec's revision surveyed \
         {them} (NUC-design-is-revised §4).\n"
    )
}

/// A spec closed on a side branch before the date was set there covers no change of the count,
/// though the merge of that branch holds it: a change on main that names the spec counts, as the
/// bash's skip of a spec closed before the line has it.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn revision_due_skips_a_spec_closed_before_the_line() {
    let fixture = Fixture::project("sense-revision-before", CONFIG, README);
    fixture.write("docs/plan/s1/spec.md", "x\n");
    fixture.commit("plan");
    fixture.git(&["switch", "-q", "-c", "side"]);
    change(&fixture, "close", &["-docs/plan/s1/spec.md"]);
    fixture.write(
        "docs/ARCHITECTURE.md",
        "# A\n\n**Last design revision:** 2026-01-01, due after 9 changes.\n",
    );
    fixture.commit("revision");
    fixture.git(&["switch", "-q", "main"]);
    change(&fixture, "ticket 01 of s1", &["src/a.rs"]);
    merge(&fixture, "side", "Merge branch 'side'");
    change(&fixture, "other", &["src/b.rs"]);
    for release in ["v0.19.0", "unreleased"] {
        assert_eq!(
            revision_due_at(&fixture, release),
            (Some(0), not_due(2, 9)),
            "{release}"
        );
    }
}

/// The closing merge is the innermost merge whose range holds the closing commit, and a merge of a
/// `feat/` branch gives its spec none of its range: the bash's readings of the closing merge.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn revision_due_reads_the_innermost_closing_merge_and_no_feat_merge() {
    // A branch that closes s1 merged into another, which a pull request merges into main: the
    // other branch's own change counts.
    let nested = planned("sense-revision-innermost", 9, &["s1"]);
    nested.git(&["switch", "-q", "-c", "revise"]);
    change(&nested, "survey", &["src/a.rs"]);
    change(&nested, "close", &["-docs/plan/s1/spec.md"]);
    nested.git(&["switch", "-q", "main"]);
    nested.git(&["switch", "-q", "-c", "outer"]);
    change(&nested, "outer work", &["src/b.rs"]);
    let output = nested.git(&[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "Merge branch 'revise' into outer",
        "revise",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    merge(&nested, "outer", "Merge pull request #2 from o/outer");
    change(&nested, "other", &["tools/t"]);
    // A feat/ branch that closes s1: its change that no other reading gives to s1 counts.
    let feat = planned("sense-revision-feat", 9, &["s1"]);
    feat.git(&["switch", "-q", "-c", "feat/x"]);
    change(&feat, "survey", &["src/a.rs"]);
    change(&feat, "close", &["-docs/plan/s1/spec.md"]);
    merge(&feat, "feat/x", "Merge pull request #3 from o/feat/x");
    change(&feat, "other", &["tools/t"]);
    for release in ["v0.19.0", "unreleased"] {
        assert_eq!(
            revision_due_at(&nested, release),
            (Some(0), format!("{}{}", not_due(2, 9), left_line(1, "s1"))),
            "{release}"
        );
        assert_eq!(
            revision_due_at(&feat, release),
            (Some(0), not_due(2, 9)),
            "{release}"
        );
    }
}

/// A spec covers changes up to the oldest commit of HEAD's first-parent line that holds its closing
/// commit, so a later change that names it counts; and a change two closed specs cover stays with
/// the spec that took it first, the one closed last, which alone is named.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn revision_due_bounds_a_spec_at_its_closing_and_the_first_spec_keeps_a_change() {
    let bound = planned("sense-revision-bound", 9, &["s1"]);
    change(&bound, "ticket 01 of s1", &["src/a.rs"]);
    change(&bound, "close", &["-docs/plan/s1/spec.md"]);
    change(&bound, "a fix to ticket 01 of s1", &["src/b.rs"]);
    let shared = planned("sense-revision-shared", 9, &["s1", "s2"]);
    change(
        &shared,
        "ticket 01 of s1 and ticket 01 of s2",
        &["src/a.rs"],
    );
    change(&shared, "close s1", &["-docs/plan/s1/spec.md"]);
    change(&shared, "close s2", &["-docs/plan/s2/spec.md"]);
    change(&shared, "other", &["tools/t"]);
    for release in ["v0.19.0", "unreleased"] {
        assert_eq!(
            revision_due_at(&bound, release),
            (Some(0), format!("{}{}", not_due(1, 9), left_line(1, "s1"))),
            "{release}"
        );
        assert_eq!(
            revision_due_at(&shared, release),
            (Some(0), format!("{}{}", not_due(1, 9), left_line(1, "s2"))),
            "{release}"
        );
    }
}

/// A plan of the specs, whose branch `revise` changes `src/x.rs` and deletes the file of the
/// plan directory `other` given, then closes `spec`, merged into main by a pull request.
fn gathered(name: &str, specs: &[&str], spec: &str, other_file: &str) -> Fixture {
    let fixture = planned(name, 9, specs);
    fixture.git(&["switch", "-q", "-c", "revise"]);
    change(&fixture, "work", &["src/x.rs", &format!("-{other_file}")]);
    change(&fixture, "close", &[&format!("-docs/plan/{spec}/spec.md")]);
    merge(&fixture, "revise", "Merge pull request #2 from o/revise");
    change(&fixture, "other", &["tools/t"]);
    fixture
}

/// A commit the closing merge of s1 brings in that deletes a file of the spec s2 is s2's, and
/// counts while s2 is open. awk compares the two names as
/// numbers where both are, so `01` is the spec `1` itself and its deletion stays with `1`.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn revision_due_leaves_a_deletion_of_another_spec_to_it() {
    let named = gathered(
        "sense-revision-elsewhere",
        &["s1", "s2"],
        "s1",
        "docs/plan/s2/01-a.md",
    );
    assert_eq!(revision_due_at(&named, "v0.19.0"), (Some(0), not_due(2, 9)));
    let numbered = gathered(
        "sense-revision-numbered",
        &["1", "01"],
        "1",
        "docs/plan/01/01-a.md",
    );
    for release in ["v0.19.0", "unreleased"] {
        assert_eq!(
            revision_due_at(&numbered, release),
            (Some(0), format!("{}{}", not_due(1, 9), left_line(1, "1"))),
            "{release}"
        );
    }
}

/// Two spec names that awks compare otherwise, a decimal form past the range of a
/// double, which mawk reads as text, are not decided; a name that only starts like a number, such
/// as `infra`, compares as text, as every awk has it; and a plan directory that never held a
/// `spec.md` is no spec, whatever its name.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn revision_due_compares_spec_names_as_awk_does_or_is_not_decided() {
    let huge = gathered(
        "sense-revision-huge",
        &["1e999", "2e999"],
        "1e999",
        "docs/plan/2e999/01-a.md",
    );
    huge.write("README.md", RELEASE_LINE);
    let output = huge.nuc(&["sense", "revision-due"]);
    assert_eq!(code(&output), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/revision-due:git]"),
        "{}",
        stderr(&output)
    );
    let word = gathered(
        "sense-revision-infra",
        &["01", "infra"],
        "01",
        "docs/plan/infra/01-a.md",
    );
    assert_eq!(revision_due_at(&word, "v0.19.0"), (Some(0), not_due(2, 9)));
    let notes = planned("sense-revision-notes", 9, &["1"]);
    notes.write("docs/plan/0x1/notes.md", "x\n");
    notes.commit("notes");
    notes.git(&["switch", "-q", "-c", "revise"]);
    change(&notes, "work", &["src/x.rs", "-docs/plan/0x1/notes.md"]);
    change(&notes, "close", &["-docs/plan/1/spec.md"]);
    merge(&notes, "revise", "Merge pull request #2 from o/revise");
    change(&notes, "other", &["tools/t"]);
    assert_eq!(
        revision_due_at(&notes, "v0.19.0"),
        (Some(0), format!("{}{}", not_due(1, 9), left_line(1, "1")))
    );
}

/// The commits the merge of a ticket branch of the open spec s2 brings in are s2's, though the
/// same merge closes s1, so they count.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn revision_due_leaves_a_ticket_merge_of_another_spec_to_it() {
    let fixture = planned("sense-revision-ticket-elsewhere", 9, &["s1", "s2"]);
    fixture.git(&["switch", "-q", "-c", "ticket/s2/01-a"]);
    change(&fixture, "survey", &["src/survey.rs"]);
    change(&fixture, "close", &["-docs/plan/s1/spec.md"]);
    change(&fixture, "work", &["src/a.rs"]);
    change(&fixture, "land", &["-docs/plan/s2/01-a.md"]);
    change(&fixture, "more, ticket 02 of s2", &["src/b.rs"]);
    merge(
        &fixture,
        "ticket/s2/01-a",
        "Merge pull request #4 from o/ticket/s2/01-a",
    );
    change(&fixture, "other", &["tools/t"]);
    assert_eq!(
        revision_due_at(&fixture, "v0.19.0"),
        (Some(0), not_due(4, 9))
    );
}

/// The diffs `git log -G` reads to find the commit that set the date run no textconv driver the
/// repository names (Q-7). A canary: the driver sits on a path the `log -G` of the overview does
/// not read, so the test fails on no flag of nuc's taken away, which the stand-in test of
/// `tests/git_cli.rs` checks; it fails where a change of nuc's calls would read the path through
/// it. A shell script is the driver, so the test runs where one can run.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn the_anchor_runs_no_textconv_driver_of_the_repository() {
    let fixture = Fixture::project("sense-textconv", CONFIG, README);
    fixture.write(".gitattributes", "*.txt diff=conv\n");
    fixture.write("notes.txt", "n\n");
    let marker = fixture.root().join(".git").join("textconv-ran");
    let script = fixture.root().join(".git").join("conv.sh");
    support::write_script(
        &script,
        &format!("#!/bin/sh\ntouch '{}'\ncat \"$1\"\n", marker.display()),
    );
    fixture.git(&[
        "config",
        "diff.conv.textconv",
        script.to_str().expect("UTF-8"),
    ]);
    fixture.write(
        "docs/ARCHITECTURE.md",
        "# A\n\n**Last design revision:** 2026-01-01, due after 9 changes.\n",
    );
    fixture.commit("start");
    let output = fixture.nuc(&["sense", "revision-due"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(!marker.exists(), "nuc sense ran the textconv driver");
}

/// A textconv driver on the overview has the bash's `git log -G` search what the driver prints, so
/// the commit that set the date is not decided; a diff command and an external diff, which `log -G`
/// never runs, leave the report as it is without them.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn the_anchor_under_a_textconv_driver_is_not_decided() {
    let fixture = Fixture::project("sense-textconv-overview", CONFIG, README);
    fixture.write(".gitattributes", "docs/ARCHITECTURE.md diff=bait\n");
    fixture.write(
        "docs/ARCHITECTURE.md",
        "# A\n\n**Last design revision:** 2026-01-01, due after 9 changes.\n",
    );
    fixture.commit("start");
    let without = fixture.nuc(&["sense", "revision-due"]);
    assert_eq!(code(&without), Some(0), "{}", stderr(&without));
    let marker = fixture.root().join(".git").join("driver-ran");
    let script = bait(&fixture, "bait.sh", &marker);
    fixture.git(&["config", "diff.bait.textconv", &script]);
    let output = fixture.nuc(&["sense", "revision-due"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("docs/ARCHITECTURE.md: ")
            && stderr(&output)
                .trim_end()
                .ends_with("[sense/revision-due:driver]"),
        "{}",
        stderr(&output)
    );
    fixture.git(&["config", "--unset", "diff.bait.textconv"]);
    fixture.git(&["config", "diff.bait.command", &script]);
    fixture.git(&["config", "diff.external", &script]);
    let output = fixture.nuc(&["sense", "revision-due"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), stdout(&without));
    assert!(!marker.exists(), "nuc sense revision-due ran a driver");
}

/// A `--require` that fails exits 1, its references on the standard error where the bash writes
/// them and nothing on the standard output; one that holds exits 0 with its line.
/// Verifies: SEC-action-shas-declared-in-toml
#[test]
fn a_failed_require_exits_one_and_one_that_holds_exits_zero() {
    let fixture = Fixture::project("sense-require", CONFIG, README);
    fixture.write(
        ".github/workflows/ci.yml",
        "jobs:\n  x:\n    steps:\n      - uses: actions/checkout@v4\n",
    );
    fixture.commit("workflow");
    let output = fixture.nuc(&["sense", "action-refs", "--require", "sha"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("is on a major tag, not on a commit SHA"),
        "{}",
        stderr(&output)
    );
    fixture.write(
        ".github/dependabot.yml",
        "updates:\n  - package-ecosystem: github-actions\n",
    );
    let output = fixture.nuc(&["sense", "action-refs", "--require", "major-tag"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).ends_with("every reference is in the decided form.\n"),
        "{}",
        stdout(&output)
    );
    let output = fixture.nuc(&["sense", "action-refs", "--require", "tag"]);
    assert_eq!(code(&output), Some(2));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/action-refs:require]"),
        "{}",
        stderr(&output)
    );
}

/// A SHA of an action, forty hexadecimal digits.
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

/// A project whose release workflow stands on SHAs and whose other workflow on major tags, with a
/// `github-actions` entry, committed so that git lists the workflows.
fn two_forms(name: &str) -> Fixture {
    let fixture = Fixture::project(name, CONFIG, README);
    fixture
        .write(
            ".github/workflows/release.yml",
            &format!("jobs:\n  x:\n    steps:\n      - uses: actions/checkout@{SHA} # v4.2.2\n"),
        )
        .write(
            ".github/workflows/ci.yml",
            "jobs:\n  x:\n    steps:\n      - uses: actions/checkout@v4\n",
        )
        .write(
            ".github/dependabot.yml",
            "updates:\n  - package-ecosystem: github-actions\n",
        )
        .commit("workflows");
    fixture
}

/// The run of `nuc sense action-refs` with `args`: its exit, standard output, and standard error.
fn action_refs(fixture: &Fixture, args: &[&str]) -> (Option<i32>, String, String) {
    let output = fixture.nuc(&[&["sense", "action-refs"][..], args].concat());
    (code(&output), stdout(&output), stderr(&output))
}

/// `--files` reads only the workflows its pathspecs list, so a form per workflow is two declared
/// checks, one with the pathspec of the workflow and one with its exclusion `:!`; without it, one
/// form for every workflow fails.
/// Verifies: API-action-refs-forms-and-owners, API-sensors-join-by-own-adrs
#[test]
fn a_form_per_workflow_is_two_runs_split_by_files() {
    let fixture = two_forms("sense-action-refs-files");
    let release = ".github/workflows/release.yml";
    let rest = format!(":!{release}");
    let (exit, out, err) = action_refs(&fixture, &["--require", "sha", "--files", release]);
    assert_eq!(exit, Some(0), "{err}");
    assert_eq!(
        out,
        "Action references check (sha): 0 on a major tag, 0 on a full version tag, 1 on a commit \
         SHA — every reference is in the decided form.\n"
    );
    let (exit, out, err) = action_refs(&fixture, &["--files", &rest, "--require", "major-tag"]);
    assert_eq!(exit, Some(0), "{err}");
    assert_eq!(
        out,
        "Action references check (major-tag): 1 on a major tag, 0 on a full version tag, 0 on a \
         commit SHA — every reference is in the decided form.\n"
    );
    let (exit, _, err) = action_refs(&fixture, &["--require", "sha"]);
    assert_eq!(exit, Some(1), "{err}");
    assert!(
        err.contains("ci.yml:4: 'actions/checkout@v4' is on a major tag"),
        "{err}"
    );
    // A pathspec that lists no workflow leaves the tree without one, and a repeated `--files`
    // reads what each lists.
    let (exit, out, _) = action_refs(&fixture, &["--require", "sha", "--files", "docs"]);
    assert_eq!(exit, Some(0));
    assert_eq!(
        out,
        "Action references sensor: no workflow under .github/workflows — nothing to report.\n"
    );
    let (exit, _, err) = action_refs(
        &fixture,
        &[
            "--require",
            "sha",
            "--files",
            "docs",
            "--files",
            ".github/workflows/ci.yml",
        ],
    );
    assert_eq!(exit, Some(1), "{err}");
    assert!(err.contains("(sha): 1 reference(s) outside"), "{err}");
    // A pathspec git cannot read ends the run not decided, with git's reason.
    let (exit, out, err) = action_refs(&fixture, &["--files", ":(nomagic)x"]);
    assert_eq!(exit, Some(2), "{out}");
    assert!(err.trim_end().ends_with("[sense/action-refs:git]"), "{err}");
}

/// `--owners` fails a reference of an owner it does not name, under either form, naming the
/// reference; a local action and an image name no owner.
/// Verifies: API-action-refs-forms-and-owners, API-sensors-join-by-own-adrs
#[test]
fn an_owner_outside_the_list_fails() {
    let fixture = Fixture::project("sense-action-refs-owners", CONFIG, README);
    fixture
        .write(
            ".github/workflows/ci.yml",
            "jobs:\n  x:\n    steps:\n      - uses: actions/checkout@v4\n      - uses: \
             hivevm/setup@v1\n      - uses: ./local\n      - uses: docker://alpine:3\n",
        )
        .write(
            ".github/dependabot.yml",
            "updates:\n  - package-ecosystem: github-actions\n",
        )
        .commit("workflow");
    let (exit, out, err) = action_refs(
        &fixture,
        &["--require", "major-tag", "--owners", "actions,hivevm"],
    );
    assert_eq!(exit, Some(0), "{err}");
    assert!(
        out.ends_with("every reference is in the decided form.\n"),
        "{out}"
    );
    let (exit, out, err) =
        action_refs(&fixture, &["--require", "major-tag", "--owners", "actions"]);
    assert_eq!(exit, Some(1), "{out}");
    assert_eq!(out, "");
    assert_eq!(
        err,
        "Action references check (major-tag): 1 reference(s) outside the decided form:\n  - \
         .github/workflows/ci.yml:5: 'hivevm/setup@v1' is of the owner 'hivevm', which --owners \
         does not name\n"
    );
    let (exit, _, err) = action_refs(&fixture, &["--owners", "actions", "--require", "sha"]);
    assert_eq!(exit, Some(1));
    assert!(
        err.contains("'hivevm/setup@v1' is of the owner 'hivevm'"),
        "{err}"
    );
    assert!(err.contains("(sha): 3 reference(s)"), "{err}");
}

/// `--first-party` holds its owners' actions on a major tag under `--require sha`, and every other
/// owner on a SHA.
/// Verifies: API-action-refs-forms-and-owners, API-sensors-join-by-own-adrs
#[test]
fn a_first_party_stands_on_a_major_tag_and_the_rest_on_a_sha() {
    let fixture = Fixture::project("sense-action-refs-first-party", CONFIG, README);
    let workflow = |third: &str| {
        format!(
            "jobs:\n  x:\n    steps:\n      - uses: actions/checkout@v4\n      - uses: \
             other/tool@{third}\n"
        )
    };
    fixture
        .write(".github/workflows/ci.yml", &workflow(SHA))
        .commit("on a SHA");
    let args = ["--require", "sha", "--first-party", "actions"];
    let (exit, out, err) = action_refs(&fixture, &args);
    assert_eq!(exit, Some(0), "{err}");
    assert_eq!(
        out,
        "Action references check (sha): 1 on a major tag, 0 on a full version tag, 1 on a commit \
         SHA — every reference is in the decided form.\n"
    );
    fixture
        .write(".github/workflows/ci.yml", &workflow("v2"))
        .commit("on a tag");
    let (exit, _, err) = action_refs(&fixture, &args);
    assert_eq!(exit, Some(1));
    assert!(
        err.contains("ci.yml:5: 'other/tool@v2' is on a major tag, not on a commit SHA"),
        "{err}"
    );
    fixture
        .write(
            ".github/workflows/ci.yml",
            &format!("jobs:\n  x:\n    steps:\n      - uses: actions/checkout@{SHA}\n"),
        )
        .commit("first party on a SHA");
    let (exit, _, err) = action_refs(&fixture, &args);
    assert_eq!(exit, Some(1));
    assert!(err.contains("--first-party"), "{err}");
}

/// `--version-comment` fails a SHA without a comment that names a version.
/// Verifies: API-action-refs-forms-and-owners, API-sensors-join-by-own-adrs
#[test]
fn a_sha_without_a_version_comment_fails() {
    let fixture = Fixture::project("sense-action-refs-comment", CONFIG, README);
    fixture
        .write(
            ".github/workflows/ci.yml",
            &format!(
                "jobs:\n  x:\n    steps:\n      - uses: a/b@{SHA} # v4.2.2\n      - uses: \
                 c/d@{SHA}\n"
            ),
        )
        .commit("workflow");
    let (exit, out, err) = action_refs(&fixture, &["--require", "sha", "--version-comment"]);
    assert_eq!(exit, Some(1), "{out}");
    assert_eq!(
        err,
        format!(
            "Action references check (sha): 1 reference(s) outside the decided form:\n  - \
             .github/workflows/ci.yml:5: 'c/d@{SHA}' is on a commit SHA without a comment \
             '# v<version>', which --version-comment asks for\n"
        )
    );
    let (exit, _, err) = action_refs(&fixture, &["--require", "sha"]);
    assert_eq!(exit, Some(0), "{err}");
}

/// `--dependabot` fails a tree without a `github-actions` entry under `--require sha`.
/// Verifies: API-action-refs-forms-and-owners, API-sensors-join-by-own-adrs
#[test]
fn a_sha_without_the_dependabot_entry_fails_under_the_option() {
    let fixture = Fixture::project("sense-action-refs-dependabot", CONFIG, README);
    fixture
        .write(
            ".github/workflows/ci.yml",
            &format!("jobs:\n  x:\n    steps:\n      - uses: a/b@{SHA}\n"),
        )
        .commit("workflow");
    let (exit, _, err) = action_refs(&fixture, &["--require", "sha"]);
    assert_eq!(exit, Some(0), "{err}");
    let (exit, out, err) = action_refs(&fixture, &["--require", "sha", "--dependabot"]);
    assert_eq!(exit, Some(1), "{out}");
    assert_eq!(
        err,
        "Action references check (sha): 1 reference(s) outside the decided form:\n  - \
         .github/dependabot.yml: no 'github-actions' entry, which --dependabot asks for\n"
    );
    fixture
        .write(
            ".github/dependabot.yml",
            "updates:\n  - package-ecosystem: github-actions\n",
        )
        .commit("entry");
    let (exit, _, err) = action_refs(&fixture, &["--require", "sha", "--dependabot"]);
    assert_eq!(exit, Some(0), "{err}");
}

/// Each usage error of the options exits 2: an option without the `--require` it needs or with
/// the other form, one given twice, an empty list or owner, and `--files` without a value.
/// Verifies: API-action-refs-forms-and-owners
#[test]
fn the_options_of_action_refs_refuse_their_usage_errors() {
    let fixture = two_forms("sense-action-refs-usage");
    for args in [
        &["--owners", "actions"][..],
        &["--first-party", "actions"],
        &["--require", "major-tag", "--first-party", "actions"],
        &["--version-comment"],
        &["--require", "major-tag", "--version-comment"],
        &["--dependabot"],
        &["--require", "major-tag", "--dependabot"],
        &["--require", "sha", "--owners", "a", "--owners", "b"],
        &[
            "--require",
            "sha",
            "--first-party",
            "a",
            "--first-party",
            "a",
        ],
        &["--require", "sha", "--version-comment", "--version-comment"],
        &["--require", "sha", "--dependabot", "--dependabot"],
        &["--require", "sha", "--owners", ""],
        &["--require", "sha", "--owners", "a,,b"],
        &["--require", "sha", "--first-party", "a,"],
        &["--files"],
        &["--files", ""],
        &["--require", "sha", "--require", "sha"],
        &["--root", "."],
    ] {
        let (exit, out, err) = action_refs(&fixture, args);
        assert_eq!(exit, Some(2), "{args:?}: {out}");
        assert!(err.contains("usage:"), "{args:?}: {err}");
    }
    // A usage error is refused before the repository is read, as an option was before the
    // options of `nuc`'s own.
    let outside = Fixture::new("sense-action-refs-usage-outside");
    let repo = outside.root().join("none");
    std::fs::create_dir_all(&repo).unwrap();
    let repo = repo.to_str().unwrap();
    for args in [&["-x"][..], &["--dependabot"]] {
        let output = fixture.nuc(&[&["sense", "action-refs", "--repo", repo][..], args].concat());
        assert_eq!(code(&output), Some(2), "{args:?}");
        assert!(
            stderr(&output).contains("usage:"),
            "{args:?}: {}",
            stderr(&output)
        );
    }
}

/// `nuc explain action-refs` names each option of `nuc`'s own, and `nuc explain` with the ADR
/// lists the sensor.
/// Verifies: API-action-refs-forms-and-owners
#[test]
fn nuc_explain_names_the_options_of_action_refs() {
    let fixture = Fixture::new("contract-explain-action-refs");
    let output = fixture.nuc(&["explain", "action-refs"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    for option in [
        "--files",
        "--owners",
        "--first-party",
        "--version-comment",
        "--dependabot",
    ] {
        assert!(stdout(&output).contains(option), "{option}");
    }
    let output = fixture.nuc(&["explain", "API-action-refs-forms-and-owners"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).lines().any(|line| line == "action-refs"),
        "{}",
        stdout(&output)
    );
}

/// A sensor's argument that reads as an option is refused, as the bash refuses it.
#[test]
fn a_sensor_argument_that_reads_as_an_option_is_refused() {
    let fixture = Fixture::project("sense-option", CONFIG, RELEASE_LINE);
    for args in [
        &["sense", "tests-kept", "", "-x"][..],
        &["sense", "tests-kept", "a", "b", "c"],
        &["sense", "backlog", "x"],
    ] {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(2), "{args:?}");
        assert!(stderr(&output).contains("usage:"), "{args:?}");
    }
}

/// The four sensors that take a base and a head read their positional arguments by one rule: an
/// argument past the base and the head is refused, as the bash refuses it, and so is an argument
/// that reads as an option, wherever it stands, on v0.19.0 and on a tree that says `unreleased`.
#[test]
fn a_sensor_reads_its_positional_arguments_by_one_rule() {
    let sensors = [
        "tests-kept",
        "plain-rules",
        "binding-adrs",
        "review-binding",
    ];
    for release in ["v0.19.0", "unreleased"] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project(&format!("sense-positional-{release}"), CONFIG, &readme);
        fixture
            .write("docs/GLOSSARY.md", "# Glossary\n")
            .commit("A glossary");
        for sensor in sensors {
            for args in [
                ["HEAD", "HEAD", "extra"],
                ["HEAD", "HEAD", "--x"],
                ["HEAD", "-x", "HEAD"],
            ] {
                let output = fixture.nuc(&[&["sense", sensor][..], &args].concat());
                assert_eq!(code(&output), Some(2), "{sensor} {release} {args:?}");
                assert!(
                    stderr(&output).contains("usage:"),
                    "{sensor} {release} {args:?}"
                );
            }
        }
    }
}

/// A script that writes the marker where it runs, for the drivers and commands a repository's
/// configuration names.
#[cfg(unix)]
fn bait(fixture: &Fixture, name: &str, marker: &std::path::Path) -> String {
    let script = fixture.root().join(".git").join(name);
    support::write_script(
        &script,
        &format!(
            "#!/bin/sh\ntouch '{}'\ncat \"$1\" 2>/dev/null\nexit 0\n",
            marker.display()
        ),
    );
    script.to_str().expect("UTF-8").to_owned()
}

/// `tests-kept` names a path of bytes past ASCII as it stands, as the bash's git writes it under
/// `core.quotePath=false`, not in the quotes and octal escapes of git's default.
#[test]
fn tests_kept_names_a_path_past_ascii_unquoted() {
    let fixture = Fixture::project("sense-tests-kept-utf8", CONFIG, RELEASE_LINE);
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write("tests/\u{fc}.rs", "#[ignore]\nfn a() {}\n");
    fixture.commit("ignore");
    let output = fixture.nuc(&["sense", "tests-kept", "main", "feature"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("skip or focus marker added: tests/\u{fc}.rs:1: #[ignore]\n"),
        "{}",
        stdout(&output)
    );
}

/// On a tree held to the list `nuc` carries, `tests-kept` reports a Rust test skipped with a
/// reason.
/// Verifies: API-tests-kept-reads-every-ignore
#[test]
fn tests_kept_reads_every_ignore_on_a_tree_held_to_the_list() {
    for (release, reported) in [("v0.19.0", true), ("unreleased", true)] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let fixture = Fixture::project("sense-tests-kept-forms", CONFIG, &readme);
        fixture.git(&["switch", "-q", "-c", "feature"]);
        fixture.write("tests/a.rs", "#[ignore = \"timed\"]\nfn a() {}\n");
        fixture.commit("ignore");
        let output = fixture.nuc(&["sense", "tests-kept", "main", "feature"]);
        assert_eq!(code(&output), Some(0), "{release}: {}", stderr(&output));
        let line = "skip or focus marker added: tests/a.rs:1: #[ignore = \"timed\"]\n";
        assert_eq!(
            stdout(&output).contains(line),
            reported,
            "{release}: {}",
            stdout(&output)
        );
    }
}

/// `tests-kept` reads no path under `docs/plan/` or `docs/backlog/` as a test's: a spec, a ticket,
/// and a backlog entry the change deletes give no finding. A test file deleted elsewhere gives one,
/// and so does one moved into the plan.
/// Verifies: API-tests-kept-skips-the-plan
#[test]
fn tests_kept_reads_no_path_of_the_plan_or_the_backlog_as_a_test() {
    let fixture = Fixture::project("sense-tests-kept-plan", CONFIG, RELEASE_LINE);
    let planned = [
        "docs/plan/s/spec.md",
        "docs/plan/s/03-a-test-ticket.md",
        "docs/backlog/an-unspecified-case.md",
    ];
    let tests = ["tests/a.rs", "docs/adr/test-x.md", "tests/b.rs"];
    for path in planned.iter().chain(&tests) {
        fixture.write(path, "a\n");
    }
    fixture.commit("the plan and the tests");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.git(&["mv", "tests/b.rs", "docs/plan/b.rs"]);
    for path in planned.iter().chain(&tests[..2]) {
        fixture.git(&["rm", "-q", path]);
    }
    fixture.commit("the change");
    let output = fixture.nuc(&["sense", "tests-kept", "main", "feature"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    for path in planned {
        assert!(!out.contains(path), "{path}: {out}");
    }
    for line in [
        "deleted test file: tests/a.rs\n",
        "deleted test file: docs/adr/test-x.md\n",
        "test file moved out of the tests: tests/b.rs -> docs/plan/b.rs\n",
    ] {
        assert!(out.contains(line), "{line}: {out}");
    }
}

/// `tests-kept` reads the deletions and renames under `core.quotePath=false` too: a ticket of the
/// plan whose name holds bytes past ASCII is left out, and a deleted test file of such a name is
/// named as it stands.
/// Verifies: API-tests-kept-skips-the-plan
#[test]
fn tests_kept_reads_a_deleted_path_past_ascii_unquoted() {
    let fixture = Fixture::project("sense-tests-kept-utf8-plan", CONFIG, RELEASE_LINE);
    let ticket = "docs/plan/s/03-gr\u{f6}\u{df}e-test.md";
    let test = "tests/\u{fc}.rs";
    fixture.write(ticket, "a\n");
    fixture.write(test, "a\n");
    fixture.commit("a ticket and a test");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.git(&["rm", "-q", ticket, test]);
    fixture.commit("the change");
    let output = fixture.nuc(&["sense", "tests-kept", "main", "feature"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(!out.contains("docs/plan"), "{out}");
    assert!(
        out.contains("deleted test file: tests/\u{fc}.rs\n"),
        "{out}"
    );
}

/// The diffs of `tests-kept` run no textconv driver and no diff command the repository names on a
/// path the change leaves out (Q-7). The hunks of every other path decide, since the bash's awk
/// takes an added line that starts with `++ ` for the head of a file, so one under a driver is not
/// decided, on every release. A submodule the change moves under `diff.submodule=diff`, whose own
/// hunks the bash's git prints, is not decided; under git's default it is read as it is.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn tests_kept_runs_no_driver_of_the_repository() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-tests-kept-bait", CONFIG, readme);
    fixture.write(
        ".gitattributes",
        "scripts/sensor-tests-kept.sh diff=bait\n*.txt diff=bait\n",
    );
    fixture.write("tests/a_test.rs", "fn a() {}\n");
    fixture.write("scripts/sensor-tests-kept.sh", "a\n");
    fixture.commit("tests");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write("tests/a_test.rs", "#[ignore]\nfn a() {}\n");
    fixture.write("scripts/sensor-tests-kept.sh", "a\nb\n");
    fixture.commit("ignore");
    let marker = fixture.root().join(".git").join("driver-ran");
    let textconv = bait(&fixture, "textconv.sh", &marker);
    let command = bait(&fixture, "command.sh", &marker);
    fixture.git(&["config", "diff.bait.textconv", &textconv]);
    fixture.git(&["config", "diff.bait.command", &command]);
    let output = fixture.nuc(&["sense", "tests-kept"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("skip or focus marker added: tests/a_test.rs:1: #[ignore]"),
        "{}",
        stdout(&output)
    );
    assert!(!marker.exists(), "nuc sense tests-kept ran a driver");
    // A path without markers of its own, under a driver, is not decided either.
    fixture.write("tests/notes.txt", "n\n");
    fixture.commit("notes");
    for readme in [readme, README] {
        fixture.write("README.md", readme);
        let output = fixture.nuc(&["sense", "tests-kept", "main", "feature"]);
        assert_eq!(code(&output), Some(2), "{readme}: {}", stdout(&output));
        assert!(
            stderr(&output).contains("tests/notes.txt: ")
                && stderr(&output)
                    .trim_end()
                    .ends_with("[sense/tests-kept:driver]"),
            "{readme}: {}",
            stderr(&output)
        );
    }
    assert!(!marker.exists(), "nuc sense tests-kept ran a driver");

    // The diff of a change that moves a submodule starts no diff in the submodule.
    let (main, marker) = moved_submodule("sense-tests-kept-bait", "`sm`");
    let output = main.nuc(&["sense", "tests-kept", "main", "feature"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("sm: ")
            && stderr(&output)
                .trim_end()
                .ends_with("[sense/tests-kept:driver]"),
        "{}",
        stderr(&output)
    );
    main.git(&["config", "--unset", "diff.submodule"]);
    let output = main.nuc(&["sense", "tests-kept", "main", "feature"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        !marker.exists(),
        "a diff in the submodule ran its external diff"
    );
}

/// The file's modification time set to `at`.
#[cfg(unix)]
fn set_mtime(path: &std::path::Path, at: std::time::SystemTime) {
    std::fs::File::options()
        .write(true)
        .open(path)
        .and_then(|f| f.set_modified(at))
        .expect("the mtime is set");
}

/// The file's modification time a minute ahead, its content as it was: git must read it again to
/// tell whether it changed, as it does for a file the working tree touched.
#[cfg(unix)]
fn stat_changed(path: &std::path::Path) {
    set_mtime(
        path,
        std::time::SystemTime::now() + std::time::Duration::from_secs(60),
    );
}

/// The diffs of `plain-rules` run no textconv driver and no diff command the repository names on a
/// path whose hunks decide nothing (Q-7).
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn plain_rules_runs_no_driver_of_the_repository() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-plain-rules-bait", CONFIG, readme);
    fixture.write(".gitattributes", "*.txt diff=bait\n");
    fixture.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    fixture.write("notes.txt", "n\n");
    fixture.commit("rules");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- The session should read it.\n",
    );
    fixture.write("notes.txt", "n\nm\n");
    fixture.commit("modal");
    let marker = fixture.root().join(".git").join("driver-ran");
    let textconv = bait(&fixture, "textconv.sh", &marker);
    let command = bait(&fixture, "command.sh", &marker);
    fixture.git(&["config", "diff.bait.textconv", &textconv]);
    fixture.git(&["config", "diff.bait.command", &command]);
    let output = fixture.nuc(&["sense", "plain-rules", "main", "feature"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output)
            .contains("  - AGENTS.md:4: the soft modal verb \"should\" [rules/soft-modal:verb]\n"),
        "{}",
        stdout(&output)
    );
    assert!(!marker.exists(), "nuc sense plain-rules ran a driver");
}

/// A change that ends in the working tree runs no filter the repository names (Q-7): a file of
/// rules under a filter is not decided, since the bash's git reads it through the filter; and the
/// diffs leave out a submodule, whose own filter git would run to tell whether it is dirty.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn plain_rules_in_the_working_tree_runs_no_filter() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-plain-rules-filter", CONFIG, readme);
    fixture.write(".gitattributes", "*.md filter=bait\n");
    fixture.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    fixture.commit("rules");
    let marker = fixture.root().join(".git").join("filter-ran");
    let clean = bait(&fixture, "clean.sh", &marker);
    fixture.git(&["config", "filter.bait.clean", &clean]);
    fixture.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- The session should read it.\n",
    );
    let output = fixture.nuc(&["sense", "plain-rules", "HEAD"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/plain-rules:filter]"),
        "{}",
        stderr(&output)
    );
    assert!(
        !marker.exists(),
        "nuc sense plain-rules ran the clean filter"
    );

    // A submodule whose own configuration names a filter for a file whose stat changed.
    let sub = Fixture::project("sense-plain-rules-sub", CONFIG, readme);
    sub.write(".gitattributes", "*.txt filter=bait\n");
    sub.write("f.txt", "a\n");
    sub.commit("sub");
    let main = Fixture::project("sense-plain-rules-super", CONFIG, readme);
    let url = sub.root().to_str().expect("UTF-8");
    let added = main.git(&[
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "-q",
        "add",
        url,
        "sm",
    ]);
    assert!(added.status.success(), "{}", stderr(&added));
    main.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    main.commit("submodule");
    let marker = main.root().join(".git").join("sub-filter-ran");
    let clean = bait(&main, "clean.sh", &marker);
    support::git_in(
        &main.root().join("sm"),
        &["config", "filter.bait.clean", &clean],
    );
    stat_changed(&main.root().join("sm/f.txt"));
    main.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- It might run.\n",
    );
    let output = main.nuc(&["sense", "plain-rules", "HEAD"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("AGENTS.md:4: the soft modal verb \"might\""),
        "{}",
        stdout(&output)
    );
    assert!(
        !marker.exists(),
        "nuc sense plain-rules ran a submodule's filter"
    );
}

/// A filter on a file outside the rules, as Git LFS names one, whose file's stat changed, runs
/// neither its clean nor its process command, even where it is required, and the sensor reports on
/// the rules (Q-7). The report is the one the bash printed on a twin of the tree.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn plain_rules_neutralizes_a_filter_outside_the_rules() {
    // A filter on a file outside the rules, as Git LFS names one, whose file's stat changed.
    let readme = RELEASE_LINE;
    let other = Fixture::project("sense-plain-rules-lfs", CONFIG, readme);
    other.write(".gitattributes", "*.png filter=bait\n");
    other.write("a.png", "image\n");
    other.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    other.commit("rules");
    let marker = other.root().join(".git").join("lfs-filter-ran");
    let clean = bait(&other, "clean.sh", &marker);
    other.git(&["config", "filter.bait.clean", &clean]);
    other.git(&["config", "filter.bait.process", &clean]);
    other.git(&["config", "filter.bait.required", "true"]);
    stat_changed(&other.root().join("a.png"));
    other.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- The session should read it.\n",
    );
    let output = other.nuc(&["sense", "plain-rules", "HEAD"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).ends_with(
            "..working tree): 1 to read on the lines the change adds to the rules (AGENTS.md section 4):\n  - AGENTS.md:4: the soft modal verb \"should\" [rules/soft-modal:verb]\n"
        ),
        "{}",
        stdout(&output)
    );
    assert!(
        !marker.exists(),
        "nuc sense plain-rules ran the filter of a.png"
    );
}

/// The value of the filter attribute read as git reads it: a driver whose name holds `=`, which
/// `-c` would split there and so neutralize another key, is not decided and does not run; a bare
/// `filter` on a file of rules names no driver, and the sensor reads the file's bytes as git does.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn plain_rules_reads_the_filter_attribute_as_git_does() {
    let readme = RELEASE_LINE;
    // A driver whose name holds `=`, which `-c` would split there: not decided, and not run.
    let odd = Fixture::project("sense-plain-rules-odd-driver", CONFIG, readme);
    odd.write(".gitattributes", "*.png filter=a=b\n");
    odd.write("a.png", "image\n");
    odd.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    odd.commit("rules");
    let marker = odd.root().join(".git").join("odd-filter-ran");
    let clean = bait(&odd, "clean.sh", &marker);
    odd.git(&["config", "filter.a=b.clean", &clean]);
    stat_changed(&odd.root().join("a.png"));
    let output = odd.nuc(&["sense", "plain-rules", "HEAD"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/plain-rules:filter]"),
        "{}",
        stderr(&output)
    );
    assert!(!marker.exists(), "nuc sense plain-rules ran the driver a=b");

    // A bare `filter` on a file of rules names no driver: git reads its bytes, and so does nuc.
    let bare = Fixture::project("sense-plain-rules-bare-filter", CONFIG, readme);
    bare.write(".gitattributes", "*.md filter\n");
    bare.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    bare.commit("rules");
    bare.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- It might run.\n",
    );
    let output = bare.nuc(&["sense", "plain-rules", "HEAD"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("AGENTS.md:4: the soft modal verb \"might\""),
        "{}",
        stdout(&output)
    );
}

/// A path the working tree adds under a filter, beside a renamed file of rules, is not decided:
/// git would find renames through its raw bytes where the bash's git reads the bytes the filter
/// cleans, and pair the file of rules otherwise (Q-1, Q-7). Here the bash's git pairs the old ADR
/// with `z.bin`, so the renamed ADR reads with every line added and `--require` fails on its
/// "should"; read raw, the ADR pairs with its old self and the gate would pass.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn plain_rules_refuses_a_rename_a_filter_could_pair_otherwise() {
    // A name git quotes in its listing, as it quotes one with a `"`, is read unquoted.
    for (n, name) in ["z.bin", "z\"q.bin"].into_iter().enumerate() {
        let readme = RELEASE_LINE;
        let fixture = Fixture::project(
            &format!("sense-plain-rules-rename-filter-{n}"),
            CONFIG,
            readme,
        );
        let adr = "# FIX-rule-x: X\n\n## Decision\n\nIt should run.\nLine two of the rule.\n\
                   Line three of the rule.\nLine four of the rule.\nLine five of the rule.\n\
                   Line six of the rule.\n";
        fixture.write(".gitattributes", "*.bin filter=strip\n");
        fixture.write("docs/adr/FIX-rule-x.md", adr);
        fixture.commit("rule");
        let strip = fixture.root().join(".git").join("strip.sh");
        support::write_script(&strip, "#!/bin/sh\ngrep -v '^JUNK'\n");
        fixture.git(&[
            "config",
            "filter.strip.clean",
            strip.to_str().expect("UTF-8"),
        ]);
        fixture.git(&["mv", "docs/adr/FIX-rule-x.md", "docs/adr/FIX-rule-y.md"]);
        fixture.write(
            "docs/adr/FIX-rule-y.md",
            &adr.replace("Line six of the rule.", "Line six, edited."),
        );
        fixture.write(name, &format!("{}{adr}", "JUNK line\n".repeat(30)));
        fixture.git(&["add", name]);
        stat_changed(&fixture.root().join(name));
        let output = fixture.nuc(&["sense", "plain-rules", "--require", "HEAD"]);
        assert_eq!(code(&output), Some(2), "{name}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{name}");
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with("[sense/plain-rules:filter]"),
            "{name}: {}",
            stderr(&output)
        );
    }
}

/// An ADR the change adds beside a file under a filter, as a new ADR comes with its diagram under
/// Git LFS, is no refusal where nothing is deleted, so that no rename can pair otherwise: on a
/// clean checkout, as CI runs the gate, with the driver configured and without one. The report
/// is the one the bash printed on a twin of the tree.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn plain_rules_runs_on_an_adr_added_beside_a_filtered_file() {
    let readme = RELEASE_LINE;
    for configured in [true, false] {
        let fixture = Fixture::project(
            &format!("sense-plain-rules-adr-image-{configured}"),
            CONFIG,
            readme,
        );
        fixture.write(".gitattributes", "*.png filter=bait\n");
        fixture.commit("attributes");
        fixture.write(
            "docs/adr/FIX-rule-x.md",
            "# FIX-rule-x: X\n\n## Decision\n\nIt should run.\n",
        );
        fixture.write("img/d.png", "image\n");
        fixture.commit("adr and diagram");
        let marker = fixture.root().join(".git").join("added-filter-ran");
        if configured {
            let clean = bait(&fixture, "clean.sh", &marker);
            fixture.git(&["config", "filter.bait.clean", &clean]);
        }
        let output = fixture.nuc(&["sense", "plain-rules", "--require", "HEAD~1"]);
        assert_eq!(code(&output), Some(1), "{configured}: {}", stderr(&output));
        assert!(
            stdout(&output).contains(
                "  - docs/adr/FIX-rule-x.md:5: the soft modal verb \"should\" (fails) [rules/soft-modal:verb]\n"
            ),
            "{configured}: {}",
            stdout(&output)
        );
        assert!(!marker.exists(), "nuc sense plain-rules ran the filter");
    }
}

/// `check-attr` prints `set` for a bare `filter` and for a driver named `set` alike: where a driver
/// of that name is configured, a file of rules under the value is not decided, and the driver does
/// not run (Q-1, Q-7).
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn plain_rules_refuses_a_rule_file_under_a_driver_named_set() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-plain-rules-driver-set", CONFIG, readme);
    fixture.write(".gitattributes", "docs/adr/*.md filter=set\n");
    fixture.write(
        "docs/adr/FIX-rule-x.md",
        "# FIX-rule-x: X\n\n## Decision\n\nIt runs.\n",
    );
    fixture.commit("rule");
    let marker = fixture.root().join(".git").join("set-filter-ran");
    let clean = bait(&fixture, "clean.sh", &marker);
    fixture.git(&["config", "filter.set.clean", &clean]);
    stat_changed(&fixture.root().join("docs/adr/FIX-rule-x.md"));
    let output = fixture.nuc(&["sense", "plain-rules", "--require", "HEAD"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/plain-rules:filter]"),
        "{}",
        stderr(&output)
    );
    assert!(!marker.exists(), "nuc sense plain-rules ran the driver set");
}

/// A driver that no entry gives a command runs nothing and is left as git reads it: one that is
/// only `required`, on a file whose stat changed, makes nuc's git die as the bash's does, and the
/// run is not decided, where the bash exits 2 as well.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn plain_rules_leaves_a_driver_without_a_command_to_git() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-plain-rules-required-only", CONFIG, readme);
    fixture.write(".gitattributes", "*.png filter=req\n");
    fixture.write("a.png", "image\n");
    fixture.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    fixture.commit("rules");
    fixture.git(&["config", "filter.req.required", "true"]);
    stat_changed(&fixture.root().join("a.png"));
    fixture.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- It might run.\n",
    );
    let output = fixture.nuc(&["sense", "plain-rules", "HEAD"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/plain-rules:git]"),
        "{}",
        stderr(&output)
    );
}

/// A file of rules the change only deletes from is not read, as the bash does not read it: one
/// that holds a NUL byte is no refusal there, with a head and in the working tree.
#[test]
fn plain_rules_reads_no_file_the_change_adds_no_line_to() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-plain-rules-nul", CONFIG, readme);
    let text = "# FIX-rule-n: N\n\n## Decision\n\nA \0 byte.\nThe human decides.\n";
    fixture.write("docs/adr/FIX-rule-n.md", text);
    fixture.commit("nul");
    fixture.git(&["switch", "-q", "-c", "work"]);
    fixture.write(
        "docs/adr/FIX-rule-n.md",
        &text.replace("The human decides.\n", ""),
    );
    fixture.commit("deleted");
    for args in [
        &["sense", "plain-rules", "main", "work"][..],
        &["sense", "plain-rules", "main"],
    ] {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(0), "{args:?}: {}", stderr(&output));
        assert!(
            stdout(&output).contains("no long sentence, no soft modal verb"),
            "{args:?}: {}",
            stdout(&output)
        );
    }
}

/// `plain-rules --require` fails on a soft modal verb in a project ADR, its report on the standard
/// output as the bash writes it, and exits 1; without the flag it reports and exits 0. Without a
/// head, the change ends in the working tree, its untracked files included. A release before the
/// earliest `nuc` decides is refused.
#[test]
fn plain_rules_require_fails_on_a_project_adr_and_reads_the_working_tree() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-plain-rules", CONFIG, readme);
    fixture.write(
        "docs/adr/FIX-rule-x.md",
        "# FIX-rule-x: X\n\n## Decision\n\nThe human decides.\n",
    );
    fixture.commit("rules");
    fixture.git(&["switch", "-q", "-c", "work"]);
    fixture.write(
        "docs/adr/FIX-rule-y.md",
        "# FIX-rule-y: Y\n\n## Decision\n\nWe might do it.\n",
    );
    let output = fixture.nuc(&["sense", "plain-rules", "--require"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("..working tree): 1 to read"), "{text}");
    assert!(
        text.contains(
            "  - docs/adr/FIX-rule-y.md:5: the soft modal verb \"might\" (fails) [rules/soft-modal:verb]\n"
        ),
        "{text}"
    );
    assert!(
        text.ends_with(
            "1 of them fail: a soft modal verb or an avoided word in a project ADR, or a long \
             sentence in a proposed one (NUC-documents-are-fixed §5).\n"
        ),
        "{text}"
    );
    let output = fixture.nuc(&["sense", "plain-rules", "main"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("\"might\" [rules/soft-modal:verb]\n"),
        "{}",
        stdout(&output)
    );
    for (release, reason) in [("v0.15.1", "floor"), ("v0.7.0", "floor")] {
        fixture.write(
            "README.md",
            &format!("# Fixture\n\n- **Template release:** {release}\n"),
        );
        let output = fixture.nuc(&["sense", "plain-rules", "--require", "main"]);
        assert_eq!(code(&output), Some(2), "{release}");
        assert_eq!(stdout(&output), "", "{release}");
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with(&format!("[sense/plain-rules:{reason}]")),
            "{release}: {}",
            stderr(&output)
        );
    }
}

/// A project ADR whose header holds the status, and whose Decision the paragraph.
fn status_adr(status: &str, paragraph: &str) -> String {
    format!("# FIX-rule-x: X\n\n- **Status:** {status}\n\n## Decision\n\n{paragraph}\n")
}

/// `plain-rules` on `main..work` of the fixture, as the README's release names it: its exit, and
/// its report without the range, which names the commits.
fn plain_rules_at(fixture: &Fixture, release: &str) -> (Option<i32>, String) {
    fixture.write(
        "README.md",
        &format!("# Fixture\n\n- **Template release:** {release}\n"),
    );
    let output = fixture.nuc(&["sense", "plain-rules", "--require", "main", "work"]);
    let report = stdout(&output);
    let (_, rest) = report.split_once("): ").expect("a range");
    (code(&output), rest.to_owned())
}

/// `plain-rules --require` fails on a sentence of 26 words in a project ADR that is proposed at
/// the change, at its base, or at one commit of the range only, as the bash reports it. An ADR
/// accepted throughout is reported only.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn plain_rules_require_fails_on_a_long_sentence_in_a_proposed_adr() {
    let long = "The session that reads this rule before it starts work must find every word of it \
                in the glossary and must also know who acts here.";
    assert_eq!(long.split_whitespace().count(), 26);
    let found = "1 to read on the lines the change adds to the rules (AGENTS.md section 4):\n  \
                 - docs/adr/FIX-rule-x.md:7: a sentence of 26 words";
    let fails = format!(
        "{found} (fails) [rules/long-sentence:words]\nPlain rules sensor: 1 of them fail: a soft \
         modal verb or an avoided word in a project ADR, or a long sentence in a proposed one \
         (NUC-documents-are-fixed §5).\n"
    );
    let reported = format!("{found} [rules/long-sentence:words]\n");
    // Each history: the status at the base, then the status of each commit of the branch, every
    // commit adding the sentence, and whether --require fails.
    let histories: [(&str, &str, &[&str], bool); 4] = [
        (
            "proposed at the change",
            "🟢 accepted",
            &["🟡 proposed"],
            true,
        ),
        (
            "proposed at the base",
            "🟡 proposed",
            &["🟢 accepted"],
            true,
        ),
        (
            "proposed at one commit",
            "🟢 accepted",
            &["🟡 proposed", "🟢 accepted"],
            true,
        ),
        (
            "accepted throughout",
            "🟢 accepted",
            &["🟢 accepted"],
            false,
        ),
    ];
    for (name, at_base, commits, proposed) in histories {
        let fixture = Fixture::project("sense-plain-rules-proposed", CONFIG, README);
        fixture.write(
            "docs/adr/FIX-rule-x.md",
            &status_adr(at_base, "The human decides."),
        );
        fixture.commit("base");
        fixture.git(&["switch", "-q", "-c", "work"]);
        for status in commits {
            fixture.write("docs/adr/FIX-rule-x.md", &status_adr(status, long));
            fixture.commit(status);
        }
        let (exit, report) = plain_rules_at(&fixture, "v0.19.0");
        if proposed {
            assert_eq!((exit, report), (Some(1), fails.clone()), "{name}");
        } else {
            assert_eq!((exit, report), (Some(0), reported.clone()), "{name}");
        }
    }
}

/// `binding-adrs` lists, whatever paths the run asks about, each path of a predecessor's *Applies
/// to* that a proposed successor drops, as the bash reports it, the *Supersedes* field read with
/// its continuation line, and a symbolic link at a commit no successor.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn binding_adrs_lists_the_paths_a_proposed_successor_drops() {
    let fixture = Fixture::project("sense-binding-adrs-drops", CONFIG, README);
    fixture.write(
        "docs/adr/README.md",
        "# ADRs\n\n## Categories\n\n- **FIX** — fixtures.\n",
    );
    fixture.write(
        "docs/adr/FIX-a-rule.md",
        "# FIX-a-rule: A\n\n- **Status:** 🟢 accepted\n- **Applies to:** `src/a.rs`, `src/b.rs`, \
         `tools/`, and `docs/x/y.md`\n\n## Decision\n\nD.\n",
    );
    fixture.write(
        "docs/adr/FIX-b-rule.md",
        "# FIX-b-rule: B\n\n- **Status:** 🟢 accepted\n- **Applies to:** `a` or `b c`\n\n\
         ## Decision\n\nD.\n",
    );
    fixture.write(
        "docs/adr/FIX-c-rule.md",
        "# FIX-c-rule: C\n\n- **Status:** 🟡 proposed\n- **Applies to:** `src/a.rs` and \
         `docs/x/`\n- **Supersedes:** [FIX-a-rule](FIX-a-rule.md), and\n  FIX-b-rule\n\n\
         ## Decision\n\nD.\n",
    );
    fixture.commit("record");
    fixture.git(&["switch", "-q", "-c", "work"]);
    fixture.write("zzz", "x\n");
    fixture.git(&["add", "-A"]);
    // A symbolic link whose target text is a proposed successor: `git grep` reads no link at a
    // commit, so it drops nothing.
    let target = "# L\n\n- **Status:** 🟡 proposed\n- **Applies to:** `x`\n\
                  - **Supersedes:** FIX-a-rule\n";
    let blob = fixture.git_with_input(&["hash-object", "-w", "--stdin"], target.as_bytes());
    let blob = stdout(&blob);
    let entry = format!("120000,{},docs/adr/FIX-l-link.md", blob.trim_end());
    fixture.git(&["update-index", "--add", "--cacheinfo", &entry]);
    fixture.git(&["commit", "-q", "-m", "work"]);
    let drops = "\nPaths a proposed ADR drops from the Applies to of an ADR it supersedes; judge \
                 each drop:\n  \
                 - src/b.rs — in the Applies to of FIX-a-rule, not of its successor FIX-c-rule\n  \
                 - tools/ — in the Applies to of FIX-a-rule, not of its successor FIX-c-rule\n  \
                 - a — in the Applies to of FIX-b-rule, not of its successor FIX-c-rule\n";
    let found = "no ADR in force names one of them. Read the index for the ADRs whose Applies to \
                 is prose.\n";
    for (release, args) in [
        ("v0.19.0", &["--path", "zzz"][..]),
        ("v0.19.0", &["main", "work"][..]),
        ("unreleased", &["--path", "zzz"][..]),
    ] {
        fixture.write(
            "README.md",
            &format!("# Fixture\n\n- **Template release:** {release}\n"),
        );
        let output = fixture.nuc(&[&["sense", "binding-adrs"][..], args].concat());
        assert_eq!(code(&output), Some(0), "{release}: {}", stderr(&output));
        let report = stdout(&output);
        let (_, rest) = report.split_once("; ").expect("a count of paths");
        assert_eq!(rest, format!("{found}{drops}"), "{release} {args:?}");
    }
    // A head that names no commit leaves nothing to compare, and the bash's git reads nothing
    // at it.
    let zero = "0".repeat(40);
    let output = fixture.nuc(&["sense", "binding-adrs", &zero, "nosuch"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "Binding ADRs sensor: nothing to compare — no base given and no main to compare with.\n"
    );
}

/// `binding-adrs --sections` prints the *Applies to* of an ADR in force where a word stands
/// outside its code spans and the commas, `and`, and `or` of a list, as the bash reads it: one
/// wrapped over several lines, whose first line holds paths alone, and a list joined by `or` are
/// not printed; prose on the first line is, whole.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn binding_adrs_sections_print_prose_by_its_words() {
    let fixture = Fixture::project("sense-binding-adrs-prose", CONFIG, README);
    let adr = |id: &str, applies: &str| {
        fixture.write(
            &format!("docs/adr/{id}.md"),
            &format!(
                "# {id}: X\n\n- **Status:** 🟢 accepted\n- **Applies to:** {applies}\n\n\
                 ## Decision\n\nD.\n\n## Enforcement\n\nE.\n"
            ),
        );
    };
    adr(
        "FIX-a-rule",
        "`src/a.rs`, `src/b.rs`, and\n  the `plan-feature` skill",
    );
    adr("FIX-b-rule", "`a.sh` or `b.sh`");
    adr("FIX-c-rule", "the code under `src/`, and `README.md`");
    fixture.commit("record");
    let rows = |release: &str| {
        fixture.write(
            "README.md",
            &format!("# Fixture\n\n- **Template release:** {release}\n"),
        );
        let output = fixture.nuc(&["sense", "binding-adrs", "--sections", "--path", "zzz"]);
        assert_eq!(code(&output), Some(0), "{release}: {}", stderr(&output));
        stdout(&output)
            .lines()
            .filter(|line| line.starts_with("  - "))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        rows("v0.19.0"),
        ["  - FIX-c-rule: the code under `src/`, and `README.md`"]
    );
}

/// `binding-adrs --compact` prints the ADRs that name a path of the change as their decision and
/// the headings of their clauses, and ten ADRs of prose one line each, in at most a quarter of the
/// lines of `--sections`; `--adr` twice prints both ADRs' sections in the order named; an unknown
/// ID, `--compact` with `--sections`, and `--adr` beside `--path` or `--compact` exit 2.
/// Verifies: API-binding-adrs-prints-compact
#[test]
fn binding_adrs_compact_prints_the_headings_and_adr_the_sections() {
    let fixture = Fixture::project("sense-binding-adrs-compact", CONFIG, README);
    let clauses: String = (1..=8)
        .map(|n| format!("{n}. **Clause {n}.** It holds\n   over\n   five\n   lines\n   here.\n\n"))
        .collect();
    let adr = |id: &str, applies: &str| {
        fixture.write(
            &format!("docs/adr/{id}.md"),
            &format!(
                "# {id}: the title of {id}\n\n- **Status:** 🟢 accepted\n- **Date:** 2026-12-28\n\
                 - **Applies to:** {applies}\n\n## Context\n\nWhy.\n\n## Decision\n\n\
                 We will do `a.b` for\n{id}. Then more.\n\n{clauses}\n## Enforcement\n\n\
                 A test.\n\n- one\n- two\n- three\n- four\n- five\n- six\n"
            ),
        );
    };
    adr("FIX-a-rule", "`src/a.rs`");
    adr("FIX-b-rule", "`src/b.rs`");
    for n in 0..10 {
        adr(
            &format!("FIX-p{n}-rule"),
            "the whole of the work, whatever it touches",
        );
    }
    fixture.commit("record");
    let run = |args: &[&str]| fixture.nuc(&[&["sense", "binding-adrs"][..], args].concat());
    let paths = ["--path", "src/a.rs", "--path", "src/b.rs"];
    let sections = run(&[&["--sections"][..], &paths].concat());
    let compact = run(&[&["--compact"][..], &paths].concat());
    assert_eq!(code(&compact), Some(0), "{}", stderr(&compact));
    let compact = stdout(&compact);
    let first = stdout(&sections).lines().next().unwrap().to_owned();
    assert!(compact.starts_with(&format!("{first}\n")), "{compact}");
    assert!(
        compact.contains(
            "\n=== FIX-a-rule ===\nWe will do `a.b` for FIX-a-rule.\n  §1 Clause 1\n  §2 Clause 2\n"
        ),
        "{compact}"
    );
    assert!(compact.contains("\n=== FIX-b-rule ===\n"), "{compact}");
    assert!(
        compact.contains("\n  - FIX-p9-rule: the title of FIX-p9-rule\n"),
        "{compact}"
    );
    assert!(compact.ends_with("--adr <ID>\n"), "{compact}");
    let lines = compact.lines().count();
    let full = stdout(&sections).lines().count();
    assert!(4 * lines <= full, "{lines} of {full} lines");
    let both = run(&["--adr", "FIX-p3-rule", "--adr", "FIX-a-rule"]);
    assert_eq!(code(&both), Some(0), "{}", stderr(&both));
    let both = stdout(&both);
    let p3 = both
        .find("=== FIX-p3-rule (docs/adr/FIX-p3-rule.md): the header")
        .unwrap();
    let a = both
        .find("=== FIX-a-rule (docs/adr/FIX-a-rule.md): the header")
        .unwrap();
    assert!(p3 < a, "{both}");
    assert!(both.contains("## Enforcement\n\nA test.\n"), "{both}");
    for refused in [
        &["--adr", "FIX-a-rule", "--adr", "FIX-zz-rule"][..],
        &["--adr", "../README"],
        &["--compact", "--sections", "--path", "src/a.rs"],
        &["--adr", "FIX-a-rule", "--path", "src/a.rs"],
        &["--adr", "FIX-a-rule", "--compact"],
    ] {
        let output = run(refused);
        assert_eq!(code(&output), Some(2), "{refused:?}");
        assert!(stdout(&output).is_empty(), "{refused:?}");
    }
}

/// A partial clone's lazy fetch of an object it lacks starts no transport, so that no command the
/// repository's configuration names for one runs, not even where it turns the transport back on
/// (Q-7, Q-11); and an entry whose object the clone lacks is not decided, where reading it as an
/// absent file would name the entry by its file name (Q-1).
/// Verifies: SEC-git-transport-on-users-route
#[cfg(unix)]
#[test]
fn a_lazy_fetch_of_a_partial_clone_runs_no_command_of_the_repository() {
    let source = Fixture::project("sense-promisor-source", CONFIG, README);
    source.write("docs/backlog/one.md", "# One\n");
    source.commit("entry");
    source.git(&["config", "uploadpack.allowFilter", "true"]);
    let holder = Fixture::new("sense-promisor-clone");
    let url = format!("file://{}", source.root().display());
    let cloned = holder.git(&[
        "clone",
        "-q",
        "--filter=blob:none",
        "--no-checkout",
        &url,
        "pc",
    ]);
    assert!(
        cloned.status.success(),
        "{}",
        String::from_utf8_lossy(&cloned.stderr)
    );
    let clone = holder.root().join("pc");
    let git = |args: &[&str]| support::git_in(&clone, args);
    git(&["config", "remote.origin.url", "ssh://example.invalid/x"]);
    let marker = holder.root().join(".git").join("transport-ran");
    let ssh = bait(&holder, "ssh.sh", &marker);
    git(&["config", "core.sshCommand", &ssh]);
    git(&["config", "protocol.ssh.allow", "always"]);
    // The files nuc reads before the sensor, in the work tree that the clone left unchecked out.
    std::fs::write(clone.join("nuc.toml"), CONFIG).expect("written");
    std::fs::write(clone.join("README.md"), RELEASE_LINE).expect("written");
    let repo = clone.to_str().expect("UTF-8");
    let output = holder.nuc(&["sense", "backlog", "--repo", repo]);
    assert!(!marker.exists(), "nuc sense backlog started a transport");
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("as in a partial clone"),
        "{}",
        stderr(&output)
    );
}

/// `nuc check` reads the README at the merge base with main for `docs/template-release`: where a
/// partial clone lacks its object, the run is not decided, rather than read as a README the base
/// does not have (Q-1).
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn the_readme_at_the_base_that_a_partial_clone_lacks_is_not_decided() {
    let readme = RELEASE_LINE;
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/template-release\"]\n";
    let source = Fixture::project("base-promisor-source", config, readme);
    let base = support::stdout(&source.git(&["rev-parse", "HEAD"]));
    source.write("README.md", &format!("{readme}\nMore.\n"));
    source.commit("more");
    source.git(&["config", "uploadpack.allowFilter", "true"]);
    let holder = Fixture::new("base-promisor-clone");
    let url = format!("file://{}", source.root().display());
    let cloned = holder.git(&["clone", "-q", "--filter=blob:none", &url, "pc"]);
    assert!(
        cloned.status.success(),
        "{}",
        String::from_utf8_lossy(&cloned.stderr)
    );
    let clone = holder.root().join("pc");
    support::git_in(
        &clone,
        &["update-ref", "refs/remotes/origin/main", base.trim()],
    );
    let repo = clone.to_str().expect("UTF-8");
    let output = holder.nuc(&["check", "--repo", repo]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("as in a partial clone"),
        "{}",
        stderr(&output)
    );
}

/// An ADR of `binding-adrs` that names the rule of a check of `c.sh`, and `c.sh` with two checks.
#[cfg(unix)]
fn binding_checks(fixture: &Fixture, b: &str) {
    for (name, key) in [("FIX-a-rule", "t/a"), ("FIX-b-rule", "t/b")] {
        fixture.write(
            &format!("docs/adr/{name}.md"),
            &format!(
                "# {name}: X\n\n- **Status:** 🟢 accepted\n- **Applies to:** the rule `{key}` of \
                 `c.sh`\n"
            ),
        );
    }
    fixture.write(
        "c.sh",
        &format!("set -u\ncheck_a() {{  # t/a\n  :\n}}\n\ncheck_b() {{  # t/b\n  {b}\n}}\n"),
    );
}

/// The diff `binding-adrs` reads the hunks of a file named with checks from runs no colour the
/// repository names (Q-7), which would hide the hunks, so that the change inside one check would
/// bind the ADR of the other; and no textconv driver or diff command, which sit on a path whose
/// hunks decide nothing. A submodule named with checks that the change moves under
/// `diff.submodule=diff`, whose own hunks the bash's git prints, is not decided.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn binding_adrs_runs_no_driver_of_the_repository() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-binding-bait", CONFIG, readme);
    fixture.write(".gitattributes", "*.txt diff=bait\n");
    binding_checks(&fixture, ":");
    fixture.write("notes.txt", "n\n");
    fixture.commit("checks");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    binding_checks(&fixture, "true");
    fixture.write("notes.txt", "n\nm\n");
    fixture.commit("inside b");
    let marker = fixture.root().join(".git").join("driver-ran");
    let textconv = bait(&fixture, "textconv.sh", &marker);
    let command = bait(&fixture, "command.sh", &marker);
    fixture.git(&["config", "diff.bait.textconv", &textconv]);
    fixture.git(&["config", "diff.bait.command", &command]);
    fixture.git(&["config", "color.diff", "always"]);
    let output = fixture.nuc(&["sense", "binding-adrs", "main", "feature"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).ends_with(
            "2 path(s) changed; 1 ADR(s) in force name one of them. Read these, and the index for \
             the ADRs whose Applies to is prose:\n  - FIX-b-rule (docs/adr/FIX-b-rule.md) — c.sh\n"
        ),
        "{}",
        stdout(&output)
    );
    assert!(!marker.exists(), "nuc sense binding-adrs ran a driver");

    // A submodule named with checks of its own, whose commit the change moves.
    let (main, marker) = moved_submodule("sense-binding-bait", "the rule `t/a` of `sm`");
    let output = main.nuc(&["sense", "binding-adrs", "main", "feature"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("sm: ")
            && stderr(&output)
                .trim_end()
                .ends_with("[sense/binding-adrs:driver]"),
        "{}",
        stderr(&output)
    );
    assert!(
        !marker.exists(),
        "a diff in the submodule ran its external diff"
    );
}

/// A path under a filter whose stat matches the index but is no older than it, a racily clean
/// entry, is not decided, since git then compares its content through the filter: nuc compares the
/// times in whole seconds, so one in the index's second counts, below it by a fraction as well,
/// where a git that compares finer would read the entry as clean. Where the times are equal to the
/// nanosecond, git hashes the entry, and runs no filter where nuc neutralized it.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn binding_adrs_counts_a_racily_clean_path_under_a_filter() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-binding-racy", CONFIG, readme);
    fixture.write(".gitattributes", "*.png filter=bait\n");
    fixture.write("a.png", "image\n");
    binding_checks(&fixture, ":");
    // A whole second, two hours back, and a tenth of a second into it.
    let second = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("after the epoch")
        .as_secs()
        - 7200;
    let file = std::time::UNIX_EPOCH + std::time::Duration::from_millis(second * 1000 + 100);
    set_mtime(&fixture.root().join("a.png"), file);
    fixture.commit("image");
    let marker = fixture.root().join(".git").join("filter-ran");
    let clean = bait(&fixture, "clean.sh", &marker);
    fixture.git(&["config", "filter.bait.clean", &clean]);
    fixture.git(&["config", "filter.bait.process", &clean]);
    fixture.git(&["config", "filter.bait.required", "true"]);
    binding_checks(&fixture, "true");
    let index = fixture.root().join(".git").join("index");
    for at in [file + std::time::Duration::from_millis(500), file] {
        set_mtime(&index, at);
        let output = fixture.nuc(&["sense", "binding-adrs", "HEAD"]);
        assert_eq!(code(&output), Some(2), "{}", stdout(&output));
        assert!(
            stderr(&output).contains("a.png: racily clean")
                && stderr(&output)
                    .trim_end()
                    .ends_with("[sense/binding-adrs:filter]"),
            "{}",
            stderr(&output)
        );
        assert!(
            !marker.exists(),
            "nuc sense binding-adrs ran the filter of a.png"
        );
    }
    // A second later, the entry is clean to git and to nuc.
    set_mtime(&index, file + std::time::Duration::from_secs(1));
    let output = fixture.nuc(&["sense", "binding-adrs", "HEAD"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        !marker.exists(),
        "nuc sense binding-adrs ran the filter of a.png"
    );
}

/// A repository on `main` with drivers of its own, a filter `bait` with a clean command, which
/// `data.bin` is under, a filter `proc` with a process command, a diff driver `conv` with a
/// textconv, and a macro `bm` that names `bait`; its working tree adds a soft modal verb to a file
/// of rules. For the tests of a driver the caller's environment configures.
fn environment_fixture(name: &str) -> Fixture {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project(name, CONFIG, readme);
    fixture.write(
        ".gitattributes",
        "[attr]bm filter=bait\ndata.bin filter=bait\n",
    );
    fixture.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    fixture.write("data.bin", "data\n");
    fixture.write("notes.txt", "notes\n");
    fixture.commit("rules");
    fixture.git(&["config", "filter.bait.clean", "cat"]);
    fixture.git(&["config", "filter.proc.process", "cat"]);
    fixture.git(&["config", "diff.conv.textconv", "cat"]);
    fixture.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- The session should read it.\n",
    );
    fixture
}

/// The run is not decided, ending in the key of `:environment`, nothing on the standard output,
/// and names what configures the driver.
fn refused_by_environment(output: &std::process::Output, key: &str, names: &str) {
    assert_eq!(code(output), Some(2), "{key} {names}: {}", stdout(output));
    assert_eq!(stdout(output), "", "{key} {names}");
    assert!(
        stderr(output).contains(names) && stderr(output).trim_end().ends_with(key),
        "{key} {names}: {}",
        stderr(output)
    );
}

/// A command the caller's environment configures, which the bash's git runs and `nuc`'s, under
/// the cleared environment, does not see, has every sensor not decide, `:environment`, and names
/// what configures it: a key of `GIT_CONFIG_PARAMETERS` or of `GIT_CONFIG_COUNT`, and
/// `GIT_EXTERNAL_DIFF`. A value git cannot read counts as well.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[test]
fn a_driver_of_the_caller_s_environment_is_not_decided() {
    let fixture = environment_fixture("sense-environment");
    let plain = |vars: &[(&str, &str)]| fixture.nuc_with(vars, &["sense", "plain-rules", "HEAD"]);
    let output = plain(&[("GIT_CONFIG_PARAMETERS", "'filter.lfs.clean'='cat'")]);
    refused_by_environment(
        &output,
        "[sense/plain-rules:environment]",
        "filter.lfs.clean",
    );
    refused_by_environment(
        &plain(&[("GIT_CONFIG_PARAMETERS", "'unclosed")]),
        "[sense/plain-rules:environment]",
        "cannot read",
    );
    for key in ["diff.conv.textconv", "diff.conv.command", "diff.submodule"] {
        let output = plain(&[("GIT_CONFIG_PARAMETERS", &format!("'{key}'='cat'"))]);
        refused_by_environment(&output, "[sense/plain-rules:environment]", key);
    }
    // Every sensor, for an external diff by `GIT_CONFIG_COUNT` and by `GIT_EXTERNAL_DIFF`.
    let count = [
        ("GIT_CONFIG_COUNT", "1"),
        ("GIT_CONFIG_KEY_0", "diff.external"),
        ("GIT_CONFIG_VALUE_0", "cat"),
    ];
    // The three that report from a later release, on a tree of that release.
    let late = Fixture::project("sense-environment-late", CONFIG, RELEASE_LINE);
    for (fixture, key) in [
        (&fixture, "[sense/action-refs:environment]"),
        (&fixture, "[sense/adr-text:environment]"),
        (&fixture, "[sense/backlog:environment]"),
        (&fixture, "[sense/binding-adrs:environment]"),
        (&fixture, "[sense/citations:environment]"),
        (&fixture, "[sense/plain-rules:environment]"),
        (&fixture, "[sense/plan-frontier:environment]"),
        (&late, "[sense/release-notes:environment]"),
        (&fixture, "[sense/review-binding:environment]"),
        (&fixture, "[sense/revision-due:environment]"),
        (&late, "[sense/rule-load:environment]"),
        (&fixture, "[sense/tests-kept:environment]"),
        (&late, "[sense/work-measures:environment]"),
    ] {
        let sensor = sensor_of(key);
        let output = fixture.nuc_with(&count, &["sense", sensor]);
        refused_by_environment(&output, key, "diff.external");
        let output = fixture.nuc_with(&[("GIT_EXTERNAL_DIFF", "cat")], &["sense", sensor]);
        refused_by_environment(&output, key, "GIT_EXTERNAL_DIFF");
    }
}

/// A file outside the repository the caller's environment has git read names a driver too: an
/// attributes file `GIT_CONFIG_PARAMETERS` or `XDG_CONFIG_HOME` names, whose attribute names a
/// driver with a command, itself or through a macro of the repository; a global configuration that
/// `XDG_CONFIG_HOME` or `GIT_CONFIG_GLOBAL` moves, itself or through an include; and the tree
/// `GIT_ATTR_SOURCE` names.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[test]
fn a_file_the_caller_s_environment_has_git_read_is_not_decided() {
    let fixture = environment_fixture("sense-environment-file");
    let plain = |vars: &[(&str, &str)]| fixture.nuc_with(vars, &["sense", "plain-rules", "HEAD"]);
    let outside = Fixture::new("sense-environment-files");
    let file = |name: &str, text: &str| {
        let path = outside.root().join(name);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("directories");
        std::fs::write(&path, text).expect("written");
        // A path git reads in a configuration file, as on Windows too.
        path.to_str().expect("UTF-8").replace('\\', "/")
    };
    for (name, line) in [
        ("attributes", "AGENTS.md filter=bait\n"),
        ("macro", "AGENTS.md bm\n"),
        ("process", "AGENTS.md filter=proc\n"),
        ("diff", "AGENTS.md diff=conv\n"),
    ] {
        let attributes = file(name, line);
        let parameters = format!("'core.attributesfile'='{attributes}'");
        let output = plain(&[("GIT_CONFIG_PARAMETERS", &parameters)]);
        refused_by_environment(&output, "[sense/plain-rules:environment]", "AGENTS.md: ");
    }
    let driver = "[filter \"lfs\"]\n\tclean = cat\n";
    file("xdg/git/config", driver);
    let xdg = outside.root().join("xdg");
    let output = plain(&[("XDG_CONFIG_HOME", xdg.to_str().expect("UTF-8"))]);
    refused_by_environment(
        &output,
        "[sense/plain-rules:environment]",
        "filter.lfs.clean",
    );
    file("xdg-attributes/git/attributes", "*.md filter=bait\n");
    let xdg = outside.root().join("xdg-attributes");
    let output = plain(&[("XDG_CONFIG_HOME", xdg.to_str().expect("UTF-8"))]);
    refused_by_environment(&output, "[sense/plain-rules:environment]", "AGENTS.md: ");
    let global = file("global", driver);
    let output = plain(&[("GIT_CONFIG_GLOBAL", &global)]);
    refused_by_environment(
        &output,
        "[sense/plain-rules:environment]",
        "filter.lfs.clean",
    );
    let included = file("included", driver);
    let including = file("including", &format!("[include]\n\tpath = {included}\n"));
    let output = plain(&[("GIT_CONFIG_GLOBAL", &including)]);
    refused_by_environment(
        &output,
        "[sense/plain-rules:environment]",
        "filter.lfs.clean",
    );
    let output = plain(&[("GIT_ATTR_SOURCE", "HEAD")]);
    refused_by_environment(
        &output,
        "[sense/plain-rules:environment]",
        "GIT_ATTR_SOURCE",
    );

    // A path a range of commits reads that the index lacks, under a driver of the repository by an
    // attribute of the environment: the diff that reads it refuses.
    fixture.git(&["stash", "-q"]);
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write(
        "docs/adr/FIX-rule-x.md",
        "# FIX-rule-x: X\n\nIt must run.\n",
    );
    fixture.commit("an ADR");
    fixture.git(&["switch", "-q", "main"]);
    let attributes = file("range", "docs/adr/*.md diff=conv\n");
    let parameters = format!("'core.attributesfile'='{attributes}'");
    let output = fixture.nuc_with(
        &[("GIT_CONFIG_PARAMETERS", &parameters)],
        &["sense", "plain-rules", "main", "feature"],
    );
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("docs/adr/FIX-rule-x.md: ")
            && stderr(&output)
                .trim_end()
                .ends_with("[sense/plain-rules:driver]"),
        "{}",
        stderr(&output)
    );
}

/// The variables of the caller's git configuration naming only other keys, an attribute that names
/// no driver with a command, an empty `XDG_CONFIG_HOME`, or the files `nuc`'s git reads anyway,
/// leave the report as without them.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[test]
fn an_environment_naming_no_driver_leaves_the_report_alone() {
    let fixture = environment_fixture("sense-environment-none");
    let plain = |vars: &[(&str, &str)]| fixture.nuc_with(vars, &["sense", "plain-rules", "HEAD"]);
    let without = plain(&[]);
    assert_eq!(code(&without), Some(0), "{}", stderr(&without));
    let home_config = support::home().join(".config");
    for vars in [
        &[("GIT_CONFIG_PARAMETERS", "'user.name'='x'")][..],
        &[
            ("GIT_CONFIG_COUNT", "1"),
            ("GIT_CONFIG_KEY_0", "user.name"),
            ("GIT_CONFIG_VALUE_0", "x"),
        ],
        &[("XDG_CONFIG_HOME", home_config.to_str().expect("UTF-8"))],
        &[("XDG_CONFIG_HOME", "")],
    ] {
        let output = plain(vars);
        assert_eq!(code(&output), Some(0), "{vars:?}: {}", stderr(&output));
        assert_eq!(stdout(&output), stdout(&without), "{vars:?}");
    }
    // A home whose configuration names a driver and an attribute for it, which `nuc`'s git reads
    // through `HOME` as the bash's does through `XDG_CONFIG_HOME`; and an attribute that names no
    // driver with a command.
    let home = Fixture::new("sense-environment-home");
    let config = home.root().join(".config").join("git");
    std::fs::create_dir_all(&config).expect("directories");
    std::fs::write(config.join("config"), "[filter \"lfs\"]\n\tclean = cat\n").expect("written");
    std::fs::write(config.join("attributes"), "*.txt filter=lfs\n").expect("written");
    let home_dir = home.root().to_str().expect("UTF-8");
    let xdg = home.root().join(".config");
    let binary = home.root().join("binary");
    std::fs::write(&binary, "*.md binary\n").expect("written");
    let parameters = format!(
        "'core.attributesfile'='{}'",
        binary.to_str().expect("UTF-8").replace('\\', "/")
    );
    for vars in [
        &[
            ("HOME", home_dir),
            ("XDG_CONFIG_HOME", xdg.to_str().expect("UTF-8")),
        ][..],
        &[("GIT_CONFIG_PARAMETERS", &parameters)],
    ] {
        let output = plain(vars);
        assert_eq!(code(&output), Some(0), "{vars:?}: {}", stderr(&output));
        assert_eq!(stdout(&output), stdout(&without), "{vars:?}");
    }
}

/// An external diff in the repository's configuration has the bash's git print what it writes for
/// every path, so `tests-kept`, `plain-rules`, and `binding-adrs` are not decided on a change whose
/// hunks decide their report, and run no driver.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn an_external_diff_is_not_decided_where_hunks_decide() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-external-diff", CONFIG, readme);
    binding_checks(&fixture, ":");
    fixture.write("tests/a_test.rs", "fn a() {}\n");
    fixture.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    fixture.commit("start");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    binding_checks(&fixture, "true");
    fixture.write("tests/a_test.rs", "#[ignore]\nfn a() {}\n");
    fixture.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- The session should read it.\n",
    );
    fixture.commit("change");
    let marker = fixture.root().join(".git").join("driver-ran");
    let command = bait(&fixture, "command.sh", &marker);
    fixture.git(&["config", "diff.external", &command]);
    for sensor in ["tests-kept", "plain-rules", "binding-adrs"] {
        let output = fixture.nuc(&["sense", sensor, "main", "feature"]);
        assert_eq!(code(&output), Some(2), "{sensor}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{sensor}");
        assert!(
            stderr(&output).contains("diff.external")
                && stderr(&output)
                    .trim_end()
                    .ends_with(&format!("[sense/{sensor}:driver]")),
            "{sensor}: {}",
            stderr(&output)
        );
    }
    assert!(!marker.exists(), "nuc sense ran the external diff");
}

/// A hunk head whose new side runs past 2^53, which the bash's awk reads inexactly, has
/// `tests-kept`, `plain-rules`, and `binding-adrs` not decide, each with the key `hunk`. A git
/// stand-in, first on the `PATH`, writes that head into each diff of hunks the real git prints.
/// Verifies: G-9
#[cfg(unix)]
#[test]
fn a_hunk_head_awk_reads_inexactly_is_not_decided() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-hunk-past-awk", CONFIG, readme);
    binding_checks(&fixture, ":");
    fixture.write("tests/a_test.rs", "fn a() {}\n");
    fixture.write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n");
    fixture.commit("start");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    binding_checks(&fixture, "true");
    fixture.write("tests/a_test.rs", "#[ignore]\nfn a() {}\n");
    fixture.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- The session should read it.\n",
    );
    fixture.commit("change");
    let real = std::process::Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .expect("sh runs");
    let real = String::from_utf8(real.stdout).expect("UTF-8");
    let bin = Fixture::new("sense-hunk-past-awk-bin");
    let git = bin.root().join("git");
    support::write_script(
        &git,
        &format!(
            "#!/bin/sh\nfor arg in \"$@\"; do\n  [ \"$arg\" = -U0 ] || continue\n  \
             '{0}' \"$@\" | sed 's/^@@ -\\([^ ]*\\) +[0-9]*/@@ -\\1 +9007199254740993/'\n  \
             exit 0\ndone\nexec '{0}' \"$@\"\n",
            real.trim()
        ),
    );
    let path = format!(
        "{}:{}",
        bin.root().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    for sensor in ["tests-kept", "plain-rules", "binding-adrs"] {
        let output = fixture.nuc_with(
            &[("PATH", path.as_str())],
            &["sense", sensor, "main", "feature"],
        );
        assert_eq!(code(&output), Some(2), "{sensor}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{sensor}");
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with(&format!("[sense/{sensor}:hunk]")),
            "{sensor}: {}",
            stderr(&output)
        );
    }
}

/// A textconv driver on a project ADR has the bash's git read the ADR's hunks through what the
/// driver prints: a line the change inserts above an old "should" can turn that line into an added
/// one, which `--require` fails where `nuc`, reading the raw bytes, would pass. The ADR is not
/// decided, and named, as is one renamed from a path under such a driver.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn plain_rules_refuses_an_adr_under_a_textconv_driver() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-plain-rules-textconv", CONFIG, readme);
    fixture.write(".gitattributes", "docs/adr/*.md diff=bait\n");
    fixture.write(
        "docs/adr/FIX-rule-x.md",
        "# FIX-rule-x: X\n\n## Decision\n\nIt should run.\n",
    );
    fixture.commit("rule");
    fixture.write(
        "docs/adr/FIX-rule-x.md",
        "# FIX-rule-x: X\n\n## Decision\n\nThe human decides.\nIt should run.\n",
    );
    let marker = fixture.root().join(".git").join("driver-ran");
    let textconv = bait(&fixture, "textconv.sh", &marker);
    fixture.git(&["config", "diff.bait.textconv", &textconv]);
    let output = fixture.nuc(&["sense", "plain-rules", "--require", "HEAD"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("docs/adr/FIX-rule-x.md: ")
            && stderr(&output)
                .trim_end()
                .ends_with("[sense/plain-rules:driver]"),
        "{}",
        stderr(&output)
    );
    assert!(
        !marker.exists(),
        "nuc sense plain-rules ran the textconv driver"
    );

    // The old side of a rename is diffed through its driver too.
    let fixture = Fixture::project("sense-plain-rules-textconv-rename", CONFIG, readme);
    fixture.write(".gitattributes", "docs/adr/FIX-rule-x.md diff=bait\n");
    let adr = "# FIX-rule-x: X\n\n## Decision\n\nIt should run.\nLine two of the rule.\n\
               Line three of the rule.\nLine four of the rule.\nLine five of the rule.\n";
    fixture.write("docs/adr/FIX-rule-x.md", adr);
    fixture.commit("rule");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.git(&["mv", "docs/adr/FIX-rule-x.md", "docs/adr/FIX-rule-y.md"]);
    fixture.write(
        "docs/adr/FIX-rule-y.md",
        &adr.replace("Line five of the rule.", "Line five, edited."),
    );
    fixture.commit("rename");
    let marker = fixture.root().join(".git").join("driver-ran");
    let textconv = bait(&fixture, "textconv.sh", &marker);
    fixture.git(&["config", "diff.bait.textconv", &textconv]);
    let output = fixture.nuc(&["sense", "plain-rules", "--require", "main", "feature"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("docs/adr/FIX-rule-x.md: ")
            && stderr(&output)
                .trim_end()
                .ends_with("[sense/plain-rules:driver]"),
        "{}",
        stderr(&output)
    );
    assert!(
        !marker.exists(),
        "nuc sense plain-rules ran the textconv driver"
    );
}

/// A repository whose branch `feature` moves the commit of the submodule `sm`, an ADR naming what
/// the *Applies to* says, `diff.submodule=diff` set, and an external diff in the submodule's
/// configuration that touches the marker returned: git would start a diff in the submodule that
/// reads none of nuc's flags and runs it, but where `diff.submodule=short` is neutralized.
#[cfg(unix)]
fn moved_submodule(name: &str, applies: &str) -> (Fixture, std::path::PathBuf) {
    let readme = RELEASE_LINE;
    let sub = Fixture::project(&format!("{name}-sub"), CONFIG, readme);
    let main = Fixture::project(&format!("{name}-super"), CONFIG, readme);
    let url = sub.root().to_str().expect("UTF-8");
    main.git(&[
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "-q",
        "add",
        url,
        "sm",
    ]);
    main.write(
        "docs/adr/FIX-s-rule.md",
        &format!("# FIX-s-rule: X\n\n- **Status:** 🟢 accepted\n- **Applies to:** {applies}\n"),
    );
    main.commit("submodule");
    main.git(&["switch", "-q", "-c", "feature"]);
    let sm = main.root().join("sm");
    std::fs::write(sm.join("more.txt"), "more\n").expect("written");
    support::git_in(&sm, &["add", "-A"]);
    support::git_in(&sm, &["commit", "-q", "-m", "more"]);
    main.commit("move the submodule");
    let marker = main.root().join(".git").join("submodule-diff-ran");
    let command = bait(&main, "command.sh", &marker);
    main.git(&["config", "diff.submodule", "diff"]);
    support::git_in(&sm, &["config", "diff.external", &command]);
    (main, marker)
}

/// A change that ends in the working tree runs no filter the repository names (Q-7). A path under
/// a filter whose stat is unchanged and older than the index reads alike to the bash and to nuc.
/// One whose stat changed is not decided, whatever its bytes, since the bash's git hashes it
/// through the filter, as a file committed before its filter was set and then touched. A
/// submodule checked out is read through its own status, every filter of its configuration
/// neutralized, and a path under one of them whose stat changed is not decided alike.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn binding_adrs_in_the_working_tree_runs_no_filter() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-binding-filter", CONFIG, readme);
    fixture.write(".gitattributes", "*.png filter=bait\n");
    fixture.write("a.png", "image\n");
    set_mtime(
        &fixture.root().join("a.png"),
        std::time::SystemTime::now() - std::time::Duration::from_secs(60),
    );
    binding_checks(&fixture, ":");
    fixture.commit("image");
    let marker = fixture.root().join(".git").join("filter-ran");
    let clean = bait(&fixture, "clean.sh", &marker);
    fixture.git(&["config", "filter.bait.clean", &clean]);
    fixture.git(&["config", "filter.bait.process", &clean]);
    fixture.git(&["config", "filter.bait.required", "true"]);
    binding_checks(&fixture, "true");
    let output = fixture.nuc(&["sense", "binding-adrs", "HEAD"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).ends_with("  - FIX-b-rule (docs/adr/FIX-b-rule.md) — c.sh\n"),
        "{}",
        stdout(&output)
    );
    // Touched, its bytes as committed; then changed.
    stat_changed(&fixture.root().join("a.png"));
    for _ in 0..2 {
        let output = fixture.nuc(&["sense", "binding-adrs", "HEAD"]);
        assert_eq!(code(&output), Some(2), "{}", stdout(&output));
        assert_eq!(stdout(&output), "");
        assert!(
            stderr(&output).contains("a.png: changed in the working tree under a filter")
                && stderr(&output)
                    .trim_end()
                    .ends_with("[sense/binding-adrs:filter]"),
            "{}",
            stderr(&output)
        );
        fixture.write("a.png", "another image\n");
    }
    assert!(
        !marker.exists(),
        "nuc sense binding-adrs ran the filter of a.png"
    );

    // A submodule checked out whose own configuration names a filter: clean, then with an untracked
    // file and a file of its own changed, the diff asks the submodule's status, which runs no
    // filter; under a filter, a file whose stat changed is not decided.
    let sub = Fixture::project("sense-binding-sub", CONFIG, readme);
    sub.write(".gitattributes", "*.txt filter=bait\n");
    sub.write("f.txt", "a\n");
    sub.write("g.md", "g\n");
    sub.commit("sub");
    let main = Fixture::project("sense-binding-super", CONFIG, readme);
    let url = sub.root().to_str().expect("UTF-8");
    let added = main.git(&[
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "-q",
        "add",
        url,
        "sm",
    ]);
    assert!(added.status.success(), "{}", stderr(&added));
    main.commit("submodule");
    let marker = main.root().join(".git").join("sub-filter-ran");
    let clean = bait(&main, "clean.sh", &marker);
    let in_sub = main.root().join("sm");
    // Older than the submodule's index, which takes its stat before any filter is set.
    set_mtime(
        &in_sub.join("f.txt"),
        std::time::SystemTime::now() - std::time::Duration::from_secs(60),
    );
    support::git_in(&in_sub, &["update-index", "-q", "--refresh"]);
    for key in ["clean", "process"] {
        support::git_in(&in_sub, &["config", &format!("filter.bait.{key}"), &clean]);
    }
    support::git_in(&in_sub, &["config", "filter.bait.required", "true"]);
    main.write("README.md", &format!("{readme}\nMore.\n"));
    for step in ["clean", "untracked", "changed"] {
        match step {
            "untracked" => std::fs::write(in_sub.join("new.md"), "new\n").expect("write"),
            "changed" => std::fs::write(in_sub.join("g.md"), "changed\n").expect("write"),
            _ => {}
        }
        let output = main.nuc(&["sense", "binding-adrs", "HEAD"]);
        assert_eq!(code(&output), Some(0), "{step}: {}", stderr(&output));
        assert!(!marker.exists(), "{step}: nuc ran a submodule's filter");
    }
    stat_changed(&in_sub.join("f.txt"));
    let output = main.nuc(&["sense", "binding-adrs", "HEAD"]);
    assert!(
        !marker.exists(),
        "nuc sense binding-adrs ran a submodule's filter"
    );
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("sm/f.txt: changed in the working tree under a filter")
            && stderr(&output)
                .trim_end()
                .ends_with("[sense/binding-adrs:filter]"),
        "{}",
        stderr(&output)
    );
}

/// `binding-adrs` refuses what its bash reads otherwise or not at all (Q-1): `--path` without a
/// path and `--root`, as the value of `--path` too, exit 2 as a usage error, an ADR with a NUL
/// byte, which the bash's command substitution drops, is not decided, and so is a path that is no
/// UTF-8 where the sensor has to hand it to git.
#[test]
fn binding_adrs_refuses_what_it_cannot_read_as_the_bash_does() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-binding-refusals", CONFIG, readme);
    for args in [
        &["sense", "binding-adrs", "--path"][..],
        &["sense", "binding-adrs", "--sections", "--path", ""],
        &["sense", "binding-adrs", "--root", "."],
        &["sense", "binding-adrs", "--path", "--root"],
        &["sense", "binding-adrs", "--path", "x", "HEAD"],
    ] {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(2), "{args:?}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{args:?}");
    }
    fixture.write(
        "docs/adr/FIX-a-rule.md",
        "# FIX-a-rule: X\n\n- **Status:** 🟢 accepted\n- **Applies to:** `README.md`\n\0\n",
    );
    let output = fixture.nuc(&["sense", "binding-adrs", "--path", "README.md"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/binding-adrs:file]"),
        "{}",
        stderr(&output)
    );
}

/// A changed path that is no UTF-8 and named with checks of its own is not decided: nuc would have
/// to hand it to git for its hunks.
#[cfg(unix)]
#[test]
fn binding_adrs_refuses_a_path_it_cannot_hand_to_git() {
    use std::os::unix::ffi::OsStrExt;
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-binding-name", CONFIG, readme);
    let mut adr = b"# FIX-a-rule: X\n\n- **Status:** \xf0\x9f\x9f\xa2 accepted\n- **Applies to:** \
                    the rule `t/a` of `\xff.sh`\n"
        .to_vec();
    adr.push(b'\n');
    std::fs::create_dir_all(fixture.root().join("docs/adr")).expect("a directory");
    std::fs::write(fixture.root().join("docs/adr/FIX-a-rule.md"), adr).expect("written");
    let odd = fixture.root().join(std::ffi::OsStr::from_bytes(b"\xff.sh"));
    // A file system that holds only UTF-8 names, as APFS on macOS, cannot have the path at all.
    if std::fs::write(&odd, "check_a() {  # t/a\n  :\n}\n").is_err() {
        return;
    }
    let output = fixture.nuc(&["sense", "binding-adrs", "HEAD"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/binding-adrs:name]"),
        "{}",
        stderr(&output)
    );
}

/// The twelve sensors API-sensors-join-by-own-adrs ports, and `citations`, its sensor of
/// `nuc`'s own, are known to `nuc sense`: none is refused as unknown, and the one it leaves to the
/// bash is refused as unknown by
/// `the_sensor_left_to_the_bash_and_an_unknown_name_exit_two_with_their_key`.
#[test]
fn every_sensor_the_adr_ports_is_known() {
    let ported = [
        "action-refs",
        "adr-text",
        "backlog",
        "binding-adrs",
        "citations",
        "plain-rules",
        "plan-frontier",
        "release-notes",
        "repo-settings",
        "review-binding",
        "revision-due",
        "rule-load",
        "tests-kept",
        "work-measures",
    ];
    let known: Vec<&str> = nuc::sense::ALL.iter().map(|sensor| sensor.name).collect();
    assert_eq!(known, ported);
    let fixture = project("sense-known", RELEASE_LINE, LINE);
    for name in ported {
        let output = fixture.nuc(&["sense", name]);
        assert!(
            !stderr(&output).contains("[sense/unknown:name]"),
            "{name}: {}",
            stderr(&output)
        );
        // The repository settings sensor reports nothing on a tree without `.github/`, as this
        // one is, and says so (API-sensors-join-by-own-adrs).
        if name == "repo-settings" {
            assert!(
                stderr(&output).contains("the tree has no .github/"),
                "{name}"
            );
            continue;
        }
        assert_ne!(stdout(&output), "", "{name}: {}", stderr(&output));
    }
}

/// A branch off main for `review-binding`: an ADR's text with code, then more code, and the
/// hand-off commit, which names the tree of the first of them as reviewed. Returns the head.
#[cfg(unix)]
fn review_branch(fixture: &Fixture) -> String {
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write("docs/adr/FIX-a-rule.md", "# FIX-a-rule: X\n\nText.\n");
    fixture.write("src/a.py", "a\n");
    fixture.commit("narrow and implement");
    let trailers = reviewed(fixture, "HEAD");
    fixture.write("src/a.py", "a\nb\n");
    fixture.commit("fix");
    hand_off_commit(fixture, "docs(handoff): reviewed", &trailers);
    full(fixture, "HEAD")
}

/// The diffstat, the patches of the record, and the logs of `review-binding` run no textconv
/// driver, no diff command, no external diff, and no pager the repository names, and start no
/// diff in a submodule (Q-7). A canary: git 2.56 runs none of them for `diff --stat`, the plumbing
/// `diff-tree`, or `log --format` into a pipe whatever the configuration, so the test fails on no
/// flag of nuc's taken away; it fails where a git or a change of nuc's calls would start one.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[cfg(unix)]
#[test]
fn review_binding_runs_no_driver_of_the_repository() {
    let readme = RELEASE_LINE;
    let fixture = Fixture::project("sense-review-bait", CONFIG, readme);
    fixture.write(".gitattributes", "*.md diff=bait\n*.py diff=bait\n");
    fixture.commit("attributes");
    review_branch(&fixture);
    let marker = fixture.root().join(".git").join("driver-ran");
    let command = bait(&fixture, "command.sh", &marker);
    for key in [
        "diff.bait.textconv",
        "diff.bait.command",
        "diff.external",
        "core.pager",
        "pager.log",
        "pager.diff",
    ] {
        fixture.git(&["config", key, &command]);
    }
    let output = fixture.nuc(&["sense", "review-binding"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.contains("these commits change the tree after it"),
        "{text}"
    );
    assert!(text.contains(" src/a.py | 1 +\n"), "{text}");
    assert!(
        text.contains(": changes the text of docs/adr/FIX-a-rule.md together with src/a.py\n"),
        "{text}"
    );
    assert!(!marker.exists(), "nuc sense review-binding ran a driver");

    // The diffstat over a move of a submodule starts no diff in the submodule.
    let (main, marker) = moved_submodule("sense-review-bait", "`sm`");
    let trailers = vec![
        format!("Reviewed-tree: {}", full(&main, "main^{tree}")),
        format!("Reviewed-base: {}", full(&main, "main~1")),
    ];
    hand_off_commit(&main, "docs(handoff): reviewed", &trailers);
    let output = main.nuc(&["sense", "review-binding", "main~1", "feature"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(" sm | 2 +-\n"),
        "{}",
        stdout(&output)
    );
    assert!(
        !marker.exists(),
        "a diff in the submodule ran its external diff"
    );
}

/// The short hash git gives the revision in the fixture.
fn short(fixture: &Fixture, rev: &str) -> String {
    support::stdout(&fixture.git(&["rev-parse", "--short", rev]))
        .trim_end()
        .to_owned()
}

/// The full hash git gives the revision in the fixture.
fn full(fixture: &Fixture, rev: &str) -> String {
    support::stdout(&fixture.git(&["rev-parse", rev]))
        .trim_end()
        .to_owned()
}

/// A project of v0.16.0 on main, and the branch feature checked out.
fn review_project(name: &str) -> Fixture {
    let fixture = Fixture::project(name, CONFIG, RELEASE_LINE);
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture
}

/// `review-binding` with the arguments: its exit and its report.
fn review_binding_with(fixture: &Fixture, args: &[&str]) -> (Option<i32>, String) {
    let mut all = vec!["sense", "review-binding"];
    all.extend(args);
    let output = fixture.nuc(&all);
    (code(&output), stdout(&output))
}

/// An empty hand-off commit at the head with the trailers.
fn hand_off_commit(fixture: &Fixture, message: &str, trailers: &[String]) {
    let mut args = vec!["commit", "-q", "--allow-empty", "-m", message];
    for trailer in trailers {
        args.extend(["--trailer", trailer]);
    }
    fixture.git(&args);
}

/// The trailers of a hand-off commit that reviewed the revision: its tree and its merge base with
/// main.
fn reviewed(fixture: &Fixture, rev: &str) -> Vec<String> {
    let base = support::stdout(&fixture.git(&["merge-base", rev, "main"]))
        .trim_end()
        .to_owned();
    vec![
        format!(
            "Reviewed-tree: {}",
            full(fixture, &format!("{rev}^{{tree}}"))
        ),
        format!("Reviewed-base: {base}"),
    ]
}

/// The hand-off is a commit: without one, only one binds the commits; the newest commit with the
/// trailers `Reviewed-tree:` and `Reviewed-base:` that name the head's tree and base binds the
/// review, its values read in any case, in backticks, and as a prefix of the hash, as the bash
/// reports it.
/// Verifies: API-floor-at-v0-19-0
#[test]
fn review_binding_binds_by_the_hand_off_commit() {
    let fixture = review_project("sense-review-commit");
    let base = short(&fixture, "main");
    assert_eq!(
        review_binding_with(&fixture, &[]),
        (
            Some(0),
            format!("Review binding sensor: no commit since {base} — nothing to read.\n")
        )
    );
    fixture.write("src/a.py", "a\n");
    fixture.commit("first");
    fixture.write("src/b.py", "b\n");
    fixture.commit("second");
    assert_eq!(
        review_binding_with(&fixture, &[]),
        (
            Some(0),
            format!(
                "Review binding sensor: 2 commits since {base}, bound only by a hand-off commit \
                 with the trailers Reviewed-tree and Reviewed-base (AGENTS.md, section 5).\n"
            )
        )
    );
    hand_off_commit(
        &fixture,
        "docs(handoff): the hand-off",
        &reviewed(&fixture, "HEAD"),
    );
    let binds = |fixture: &Fixture| {
        let head = short(fixture, "HEAD");
        format!(
            "Review binding sensor: the hand-off commit {head} binds the review at the head, \
             {head}, which covers the 3 commits since {base}.\n"
        )
    };
    assert_eq!(
        review_binding_with(&fixture, &[]),
        (Some(0), binds(&fixture))
    );
    let tree = full(&fixture, "HEAD^{tree}").to_ascii_uppercase();
    let at = full(&fixture, "main").to_ascii_uppercase();
    fixture.git(&["reset", "-q", "--hard", "HEAD~1"]);
    hand_off_commit(
        &fixture,
        "docs(handoff): cased",
        &[
            format!("Reviewed-tree: `{}`", &tree[..9]),
            format!("Reviewed-base: ` {at} `"),
        ],
    );
    assert_eq!(
        review_binding_with(&fixture, &[]),
        (Some(0), binds(&fixture))
    );
}

/// The commits that change the tree after the newest one with the reviewed tree are listed, before
/// the hand-off commit and after it, with their diff; a fold that keeps the tree and the base keeps
/// the review, as the bash reports it.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn review_binding_lists_the_commits_after_the_review_and_keeps_it_through_a_fold() {
    let fixture = review_project("sense-review-commit-after");
    let base = short(&fixture, "main");
    fixture.write("src/a.py", "a\n");
    fixture.commit("reviewed");
    let seen = short(&fixture, "HEAD");
    let trailers = reviewed(&fixture, "HEAD");
    fixture.write("src/b.py", "b\n");
    fixture.commit("fix one");
    let fix = short(&fixture, "HEAD");
    hand_off_commit(&fixture, "docs(handoff): the hand-off", &trailers);
    let hand_off = short(&fixture, "HEAD");
    fixture.write("src/c.py", "c\n");
    fixture.commit("after the hand-off");
    let after = short(&fixture, "HEAD");
    let mut stat = String::new();
    for line in support::stdout(&fixture.git(&["diff", "--stat", &seen, "HEAD"])).lines() {
        stat.push_str(&format!("\n   {line}"));
    }
    assert_eq!(
        review_binding_with(&fixture, &[]),
        (
            Some(0),
            format!(
                "Review binding sensor: 4 commits since {base}, bound only by the hand-off commit \
                 {hand_off}; 1 finding below.\n  - the hand-off commit {hand_off}: the review saw \
                 {seen}; these commits change the tree after it, unreviewed:\n    {fix} fix one\n    \
                 {after} after the hand-off{stat}\n"
            )
        )
    );
    // The fold: the commits of the review joined into one of the same tree on the same base, and
    // the hand-off commit picked onto it.
    fixture.git(&["reset", "-q", "--hard", &seen]);
    fixture.git(&["reset", "-q", "--soft", "main"]);
    fixture.commit("feat: one topic");
    hand_off_commit(&fixture, "docs(handoff): the hand-off", &trailers);
    let head = short(&fixture, "HEAD");
    assert_eq!(
        review_binding_with(&fixture, &[]),
        (
            Some(0),
            format!(
                "Review binding sensor: the hand-off commit {head} binds the review at the head, \
                 {head}, which covers the 2 commits since {base}.\n"
            )
        )
    );
}

/// A hand-off commit binds nothing where it changes a file, where a trailer names no hash, or
/// where no commit since the base has the tree it names, as the bash reports it.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn review_binding_binds_nothing_by_a_hand_off_commit_that_changes_files_or_names_no_hash() {
    let fixture = review_project("sense-review-commit-nothing");
    let base = short(&fixture, "main");
    fixture.write("src/a.py", "a\n");
    fixture.commit("reviewed");
    let trailers = reviewed(&fixture, "HEAD");
    let nothing = |finding: &str| {
        let head = short(&fixture, "HEAD");
        (
            Some(0),
            format!(
                "Review binding sensor: 2 commits since {base}, bound only by the hand-off commit \
                 {head}; 1 finding below.\n  - the hand-off commit {head}{finding}\n"
            ),
        )
    };
    fixture.write("src/b.py", "b\n");
    fixture.git(&["add", "-A"]);
    hand_off_commit(&fixture, "docs(handoff): with a change", &trailers);
    assert_eq!(
        review_binding_with(&fixture, &[]),
        nothing(
            " changes files; a hand-off commit has an empty diff — the review is bound to nothing"
        )
    );
    fixture.git(&["reset", "-q", "--hard", "HEAD~1"]);
    hand_off_commit(
        &fixture,
        "docs(handoff): no base",
        &[trailers[0].clone(), "Reviewed-base: none".to_owned()],
    );
    assert_eq!(
        review_binding_with(&fixture, &[]),
        nothing(": its 'Reviewed-base:' trailer names no hash — the review is bound to nothing")
    );
    fixture.git(&["reset", "-q", "--hard", "HEAD~1"]);
    hand_off_commit(
        &fixture,
        "docs(handoff): neither",
        &[
            "Reviewed-tree: x".to_owned(),
            "Reviewed-base: none".to_owned(),
        ],
    );
    assert_eq!(
        review_binding_with(&fixture, &[]),
        nothing(": its 'Reviewed-tree:' trailer names no hash — the review is bound to nothing")
    );
    fixture.git(&["reset", "-q", "--hard", "HEAD~1"]);
    hand_off_commit(&fixture, "docs(handoff): no tree", &trailers[1..]);
    assert_eq!(
        review_binding_with(&fixture, &[]),
        nothing(": its 'Reviewed-tree:' trailer names no hash — the review is bound to nothing")
    );
    fixture.git(&["reset", "-q", "--hard", "HEAD~1"]);
    hand_off_commit(
        &fixture,
        "docs(handoff): a tree the branch lacks",
        &[
            "Reviewed-tree: 0123456789ABCDEF0123456789abcdef01234567".to_owned(),
            trailers[1].clone(),
        ],
    );
    assert_eq!(
        review_binding_with(&fixture, &[]),
        nothing(
            ": no commit since the base has the reviewed tree 0123456 — only a review of the \
             whole branch binds"
        )
    );
}

/// A ticket's hand-off on a `feat/` branch names the branch it was reviewed against as its base: a
/// pull request into main passes over it and names it, its base as written without its blanks and
/// backticks, and one into the `feat/` branch is bound by it; a history apart from main stands on
/// no merge base, as the bash reports it.
/// Verifies: API-floor-at-v0-19-0 API-toml-minimum-rules-workflows
#[test]
fn review_binding_passes_over_a_ticket_s_hand_off_on_a_feat_branch() {
    let fixture = review_project("sense-review-commit-ticket");
    let base = short(&fixture, "main");
    fixture.write("docs/notes.md", "the feat/ branch starts\n");
    fixture.commit("the feat/ branch starts");
    let tip = full(&fixture, "HEAD");
    fixture.write("src/a.py", "a\n");
    fixture.commit("ticket one");
    hand_off_commit(
        &fixture,
        "docs(handoff): the ticket",
        &[
            format!("Reviewed-tree: {}", full(&fixture, "HEAD^{tree}")),
            format!(
                "Reviewed-base: ` {} {} `",
                &tip[..4],
                tip[4..].to_ascii_uppercase()
            ),
        ],
    );
    let hand_off = short(&fixture, "HEAD");
    let passed_over = |since: &str, stands: &str| {
        format!(
            "Review binding sensor: 3 commits since {since}, with no hand-off commit of their own; \
             1 finding below.\n  - the hand-off commit {hand_off}: the review saw the base {}{}, but \
             the head stands on {stands} — a rebase since the review, or a ticket's hand-off on a \
             feat/ branch; only a review of the whole branch binds\n",
            &tip[..4],
            tip[4..7].to_ascii_uppercase()
        )
    };
    assert_eq!(
        review_binding_with(&fixture, &[]),
        (Some(0), passed_over(&base, &base))
    );
    assert_eq!(
        review_binding_with(&fixture, &[&tip, "HEAD"]),
        (
            Some(0),
            format!(
                "Review binding sensor: the hand-off commit {hand_off} binds the review at the \
                 head, {hand_off}, which covers the 2 commits since {}.\n",
                &tip[..7]
            )
        )
    );
    // The same branch read against a history apart from main, which shares no merge base with it.
    fixture.git(&["switch", "-q", "--orphan", "apart"]);
    fixture.write("apart.md", "apart\n");
    fixture.git(&["add", "apart.md"]);
    fixture.git(&["commit", "-q", "-m", "apart"]);
    let apart = short(&fixture, "apart");
    fixture.git(&["switch", "-qf", "feature"]);
    let (exit, report) = review_binding_with(&fixture, &["apart", "feature"]);
    assert_eq!(exit, Some(0));
    assert_eq!(
        report,
        passed_over(&apart, "").replace("3 commits", "4 commits"),
    );
}

/// `review-binding --require` on the fixture: its exit, and whether its report equals the one
/// without `--require`, byte for byte, with nothing on the standard error.
fn required_review_binding(fixture: &Fixture) -> Option<i32> {
    let (exit, report) = review_binding_with(fixture, &[]);
    assert_eq!(exit, Some(0), "{report}");
    let output = fixture.nuc(&["sense", "review-binding", "--require"]);
    assert_eq!(stdout(&output), report, "the report keeps its bytes");
    assert_eq!(stderr(&output), "", "nothing on the standard error");
    code(&output)
}

/// `--require` exits 1 where the range holds a commit and the review does not bind its head, and
/// 0 where it binds or the range holds none; a merge or a mixed commit beside a binding review
/// fails nothing. The report is the one without `--require`, and `--require` after the base is a
/// usage error. `nuc explain` with the ADR lists the sensor.
/// Verifies: API-review-binding-fails-unbound
#[test]
fn review_binding_require_fails_where_the_review_does_not_bind_the_head() {
    let fixture = review_project("sense-review-require");
    assert_eq!(required_review_binding(&fixture), Some(0), "no commit");
    fixture.write("src/a.py", "a\n");
    fixture.commit("reviewed");
    assert_eq!(required_review_binding(&fixture), Some(1), "no hand-off");
    let trailers = reviewed(&fixture, "HEAD");
    hand_off_commit(&fixture, "docs(handoff): the hand-off", &trailers);
    assert_eq!(required_review_binding(&fixture), Some(0), "bound");
    fixture.write("src/b.py", "b\n");
    fixture.commit("after the hand-off");
    assert_eq!(required_review_binding(&fixture), Some(1), "a commit after");
    fixture.git(&["reset", "-q", "--hard", "HEAD~2"]);
    hand_off_commit(
        &fixture,
        "docs(handoff): no base",
        &[trailers[0].clone(), "Reviewed-base: none".to_owned()],
    );
    assert_eq!(required_review_binding(&fixture), Some(1), "no hash");
    fixture.git(&["reset", "-q", "--hard", "HEAD~1"]);
    fixture.write("src/b.py", "b\n");
    fixture.git(&["add", "-A"]);
    hand_off_commit(&fixture, "docs(handoff): with a change", &trailers);
    assert_eq!(required_review_binding(&fixture), Some(1), "changes files");
    let output = fixture.nuc(&["sense", "review-binding", "main", "--require"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    let explained = stdout(&fixture.nuc(&["explain", "review-binding"]));
    assert!(
        explained.contains(
            "With `--require`, which stands before the base and the head, it \
             exits 1 where the range holds a commit and no hand-off commit binds the review at \
             the head"
        ),
        "{explained}"
    );
    let output = fixture.nuc(&["explain", "API-review-binding-fails-unbound"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let listed = stdout(&output);
    assert!(
        listed.lines().any(|line| line == "review-binding"),
        "{listed}"
    );

    // A merge and a mixed commit beside a binding review.
    fixture.git(&["reset", "-q", "--hard", "HEAD~1"]);
    fixture.git(&["switch", "-q", "-c", "side", "main"]);
    fixture.write("src/side.py", "side\n");
    fixture.commit("side");
    fixture.git(&["switch", "-q", "feature"]);
    fixture.git(&["merge", "-q", "--no-ff", "--no-edit", "side"]);
    fixture.write("docs/adr/FIX-a-rule.md", "# FIX-a-rule: X\n\nText.\n");
    fixture.write("src/c.py", "c\n");
    fixture.commit("narrow and implement");
    hand_off_commit(
        &fixture,
        "docs(handoff): reviewed",
        &reviewed(&fixture, "HEAD"),
    );
    let (_, report) = review_binding_with(&fixture, &[]);
    assert!(report.contains("binds the review at the head"), "{report}");
    assert!(
        report.contains("1 merge between the base and the head"),
        "{report}"
    );
    assert!(
        report.contains("mixing ADR text with other paths"),
        "{report}"
    );
    assert_eq!(
        required_review_binding(&fixture),
        Some(0),
        "merge and mixed"
    );

    // Without main, nothing is compared, and `--require` cannot tell that the review binds.
    fixture.git(&["branch", "-q", "-m", "main", "trunk"]);
    let (_, report) = review_binding_with(&fixture, &[]);
    assert!(report.contains("nothing to compare"), "{report}");
    assert_eq!(
        required_review_binding(&fixture),
        Some(1),
        "nothing to compare"
    );
}

/// A commit the review did not see is listed where its parent is none, as the root of a history
/// merged in: its tree differs from no tree, as the bash reports it.
/// Verifies: API-toml-minimum-rules-workflows
#[test]
fn review_binding_lists_a_root_commit_merged_after_the_review() {
    let fixture = review_project("sense-review-commit-root");
    let base = short(&fixture, "main");
    fixture.write("src/a.py", "a\n");
    fixture.commit("reviewed");
    hand_off_commit(
        &fixture,
        "docs(handoff): the hand-off",
        &reviewed(&fixture, "HEAD"),
    );
    let hand_off = short(&fixture, "HEAD");
    fixture.git(&["switch", "-q", "--orphan", "apart"]);
    fixture.write("apart.md", "apart\n");
    fixture.git(&["add", "apart.md"]);
    fixture.git(&["commit", "-q", "-m", "apart"]);
    let root = short(&fixture, "HEAD");
    fixture.git(&["switch", "-qf", "feature"]);
    fixture.git(&[
        "merge",
        "-q",
        "--no-ff",
        "--allow-unrelated-histories",
        "-m",
        "Merge apart",
        "apart",
    ]);
    let merge = short(&fixture, "HEAD");
    let mut stat = String::new();
    for line in support::stdout(&fixture.git(&["diff", "--stat", &hand_off, "HEAD"])).lines() {
        stat.push_str(&format!("\n   {line}"));
    }
    assert_eq!(
        review_binding_with(&fixture, &[]),
        (
            Some(0),
            format!(
                "Review binding sensor: 3 commits since {base}, bound only by the hand-off commit \
                 {hand_off}; 2 findings below.\n  - 1 merge between the base and the head; a feat/ \
                 branch carries none (NUC-main-only-via-pr §5), and no review is read from its \
                 message:\n    {merge} Merge apart\n  - the hand-off commit {hand_off}: the review \
                 saw {hand_off}; these commits change the tree after it, unreviewed:\n    {root} \
                 apart{stat}\n"
            )
        )
    );
}

/// The review saw the newest commit with the reviewed tree, a merge among them, whose own commits
/// keep the tree, as the bash reports it.
/// Verifies: API-floor-at-v0-19-0
#[test]
fn review_binding_reads_a_merge_as_the_newest_commit_with_the_reviewed_tree() {
    let fixture = review_project("sense-review-commit-merge");
    let base = short(&fixture, "main");
    fixture.write("src/a.py", "a\n");
    fixture.commit("reviewed");
    fixture.git(&["switch", "-q", "-c", "side"]);
    fixture.git(&["commit", "-q", "--allow-empty", "-m", "empty on the side"]);
    fixture.git(&["switch", "-q", "feature"]);
    hand_off_commit(
        &fixture,
        "docs(handoff): the hand-off",
        &reviewed(&fixture, "HEAD"),
    );
    let hand_off = short(&fixture, "HEAD");
    fixture.git(&["merge", "-q", "--no-ff", "-m", "Merge side", "side"]);
    let merge = short(&fixture, "HEAD");
    fixture.write("src/b.py", "b\n");
    fixture.commit("after the merge");
    let after = short(&fixture, "HEAD");
    let mut stat = String::new();
    for line in support::stdout(&fixture.git(&["diff", "--stat", &merge, "HEAD"])).lines() {
        stat.push_str(&format!("\n   {line}"));
    }
    assert_eq!(
        review_binding_with(&fixture, &[]),
        (
            Some(0),
            format!(
                "Review binding sensor: 4 commits since {base}, bound only by the hand-off commit \
                 {hand_off}; 2 findings below.\n  - 1 merge between the base and the head; a feat/ \
                 branch carries none (NUC-main-only-via-pr §5), and no review is read from its \
                 message:\n    {merge} Merge side\n  - the hand-off commit {hand_off}: the review \
                 saw {merge}; these commits change the tree after it, unreviewed:\n    {after} \
                 after the merge{stat}\n"
            )
        )
    );
}

/// The review saw the newest commit whose tree starts with an abbreviated reviewed tree, and the
/// diff of what came after it reaches the head given, not the branch checked out, as the bash
/// reports it.
/// Verifies: API-floor-at-v0-19-0
#[test]
fn review_binding_finds_an_abbreviated_tree_and_diffs_to_the_head_given() {
    let fixture = review_project("sense-review-commit-prefix");
    let base = short(&fixture, "main");
    fixture.write("src/a.py", "a\n");
    fixture.commit("reviewed");
    let tree = full(&fixture, "HEAD^{tree}");
    let at = full(&fixture, "main");
    hand_off_commit(
        &fixture,
        "docs(handoff): an abbreviated tree",
        &[
            format!("Reviewed-tree: {}", &tree[..9]),
            format!("Reviewed-base: {at}"),
        ],
    );
    let hand_off = short(&fixture, "HEAD");
    fixture.write("src/b.py", "b\n");
    fixture.commit("after the hand-off");
    let after = short(&fixture, "HEAD");
    let mut stat = String::new();
    for line in support::stdout(&fixture.git(&["diff", "--stat", &hand_off, "feature"])).lines() {
        stat.push_str(&format!("\n   {line}"));
    }
    fixture.git(&["switch", "-q", "-c", "elsewhere", "main"]);
    fixture.write("src/c.py", "c\n");
    fixture.commit("elsewhere");
    assert_eq!(
        review_binding_with(&fixture, &["main", "feature"]),
        (
            Some(0),
            format!(
                "Review binding sensor: 3 commits since {base}, bound only by the hand-off commit \
                 {hand_off}; 1 finding below.\n  - the hand-off commit {hand_off}: the review saw \
                 {hand_off}; these commits change the tree after it, unreviewed:\n    {after} \
                 after the hand-off{stat}\n"
            )
        )
    );
}

/// `--hand-off <file>` is an argument the sensor does not read, and `nuc sense` exits 2 before it
/// tests the file, as the bash does.
/// Verifies: API-sensors-join-by-own-adrs, Q-12
#[test]
fn review_binding_refuses_a_hand_off_file() {
    let fixture = review_project("sense-review-commit-file");
    fixture.write("src/a.py", "a\n");
    fixture.commit("work");
    let head = short(&fixture, "HEAD");
    for args in [
        &["--hand-off", "h.md"][..],
        &["--hand-off", "missing.md"],
        &["--hand-off", "h.md", "main", "HEAD"],
    ] {
        fixture.write("h.md", &format!("- Reviewed at: {head}\n"));
        let (exit, report) = review_binding_with(&fixture, args);
        assert_eq!((exit, report.as_str()), (Some(2), ""), "{args:?}");
        let output = fixture.nuc(&[&["sense", "review-binding"][..], args].concat());
        assert!(stderr(&output).contains("usage"), "{}", stderr(&output));
    }
}

/// The working tree's files outside `.git`, to compare before and after a run.
fn work_tree(fixture: &Fixture) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let git = fixture.root().join(".git");
    support::snapshot(fixture.root())
        .into_iter()
        .filter(|(path, _)| !path.starts_with(&git))
        .collect()
}

fn read(fixture: &Fixture, path: &str) -> String {
    std::fs::read_to_string(fixture.root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Verifies: API-upgrade-takes-up-from-floor, G-4
#[test]
fn upgrade_replaces_the_base_and_moves_the_release_line() {
    let template = two_releases();
    let project = derived(&template);
    // The project edited a file of its base, which it must not: the new release's replaces it.
    project
        .write("AGENTS.md", "# Agents, edited\n")
        .commit("Edit");
    // A byte of no UTF-8 elsewhere in the README stays as it is.
    let mut readme = std::fs::read(project.root().join("README.md")).expect("read");
    readme.extend_from_slice(b"\nCaf\xe9.\n");
    std::fs::write(project.root().join("README.md"), &readme).expect("written");
    project.commit("Latin-1");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("nuc upgrade v0.19.0 -> v0.20.0: 6 written, 1 deleted, 0 listed"),
        "{}",
        stderr(&output)
    );
    assert_eq!(read(&project, "AGENTS.md"), "# Agents v0.20.0\n");
    assert_eq!(read(&project, "docs/adr/NUC.blobs"), "blobs v0.20.0\n");
    assert_eq!(
        read(&project, "docs/adr/NUC-changed.md"),
        "# NUC-changed v0.20.0\n"
    );
    assert_eq!(read(&project, "docs/adr/NUC-new.md"), "# NUC-new\n");
    assert!(!project.root().join("docs/adr/NUC-gone.md").exists());
    let mut expected =
        "# Project\n\nIt took up v0.19.0 once.\n\n- **Template release:** v0.20.0 — \
                        the release of NUC this project carries.\n"
            .as_bytes()
            .to_vec();
    expected.extend_from_slice(b"\nCaf\xe9.\n");
    assert_eq!(
        std::fs::read(project.root().join("README.md")).expect("read"),
        expected
    );
    // The script the project left as v0.19.0 had it is taken up; nuc writes no index and no commit.
    assert_eq!(read(&project, "scripts/check-docs.sh"), "echo v0.20.0\n");
    let status = stdout(&project.git(&["status", "--porcelain"]));
    assert_eq!(
        status,
        " M AGENTS.md\n M README.md\n M docs/adr/NUC-changed.md\n D docs/adr/NUC-gone.md\n M \
         docs/adr/NUC.blobs\n M scripts/check-docs.sh\n?? docs/adr/NUC-new.md\n"
    );
}

/// Verifies: API-upgrade-takes-up-from-floor, G-4
#[test]
fn upgrade_takes_up_every_path_the_project_left_and_lists_the_rest() {
    use support::upgrade::{three_way_project, three_way_releases};
    let template = three_way_releases();
    let project = three_way_project(&template);
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let keys: Vec<String> = stdout(&output)
        .lines()
        .map(|line| {
            let (file, rest) = line
                .split_once(": upgrade/file: ")
                .expect("a finding of upgrade/file");
            let key = rest
                .rsplit_once(" [")
                .expect("a key")
                .1
                .trim_end_matches(']');
            format!("{file} {key}")
        })
        .collect();
    assert_eq!(
        keys,
        [
            "README.md upgrade/file:both",
            "scripts/both.sh upgrade/file:both",
            "scripts/kept.sh upgrade/file:kept",
            "scripts/lost.sh upgrade/file:deleted",
            "scripts/own.sh upgrade/file:added",
        ]
    );
    // Each judged path keeps the project's bytes, or stays missing.
    assert_eq!(read(&project, "scripts/both.sh"), "both, edited\n");
    assert_eq!(read(&project, "scripts/kept.sh"), "kept, edited\n");
    assert_eq!(read(&project, "scripts/own.sh"), "own of the project\n");
    assert!(!project.root().join("scripts/lost.sh").exists());
    // What the project left is taken up, the file and the directory trading places included.
    assert_eq!(read(&project, "scripts/same.sh"), "same, edited\n");
    assert_eq!(read(&project, "scripts/taken.sh"), "taken v0.20.0\n");
    assert_eq!(read(&project, "scripts/new.sh"), "new\n");
    assert!(!project.root().join("scripts/gone.sh").exists());
    assert_eq!(read(&project, "swap-a/inner.md"), "now inner\n");
    assert_eq!(read(&project, "swap-b"), "now a file\n");
    // The README both changed keeps the project's bytes, its release line moved.
    assert_eq!(
        read(&project, "README.md"),
        "# Project\n\n- **Template release:** v0.20.0\n"
    );
    assert!(
        stderr(&output).contains("5 written, 3 deleted, 5 listed"),
        "{}",
        stderr(&output)
    );
}

/// A file the plan would delete that an own script sources stays, in each of the three forms a
/// word resolves in, and each line that sources it is a judgment. A deleted library kept so is
/// read in turn, and a file only it sources stays too. A word of another form sources
/// nothing, nor does a file without `.sh` or a script the new release has, and a file the new
/// release keeps is no judgment. The file without `.sh` that names the deleted library is a named
/// path (API-upgrade-takes-up-from-floor).
/// Verifies: API-upgrade-takes-up-from-floor, G-4
#[test]
fn upgrade_keeps_a_file_an_own_script_sources_and_lists_each_line() {
    let project = support::upgrade::sourced_project();
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let listed = stdout(&output);
    let (named, listed): (Vec<&str>, Vec<&str>) = listed
        .lines()
        .partition(|line| line.ends_with(" [upgrade/path:named]"));
    assert_eq!(
        named,
        [
            "notes.txt:1: upgrade/path: names .agents/lib/gone.sh, which v0.20.0 deletes; rewrite \
          the mention by hand [upgrade/path:named]"
        ]
    );
    let keys: Vec<&str> = listed
        .into_iter()
        .map(|line| {
            let (at, rest) = line.split_once(": upgrade/file: ").expect("upgrade/file");
            assert!(rest.ends_with(" [upgrade/file:sourced]"), "{line}");
            at
        })
        .collect();
    assert_eq!(
        keys,
        [
            ".agents/lib/selftest.sh:2",
            "scripts/own-plain.sh:2",
            "scripts/own-root.sh:2",
            "scripts/own-root.sh:3",
            "tests/test-own.sh:2",
        ],
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains(
            "scripts/own-root.sh:3: upgrade/file: sources scripts/lib/check.sh, which v0.20.0 \
             deletes; nuc upgrade keeps it"
        ),
        "{}",
        stdout(&output)
    );
    for kept in [
        ".agents/lib/bash.sh",
        ".agents/lib/root.sh",
        ".agents/lib/selftest.sh",
        ".agents/lib/table.sh",
        ".agents/lib/kept.sh",
        "scripts/lib/check.sh",
    ] {
        assert!(project.root().join(kept).is_file(), "{kept} is gone");
    }
    assert!(!project.root().join(".agents/lib/gone.sh").exists());
    assert!(
        stderr(&output).contains("1 written, 1 deleted, 5 listed"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_lists_a_directory_the_plan_s_deletions_leave_standing() {
    use support::upgrade::{three_way_project, three_way_releases};
    // An ignored file, an empty directory below, and an empty directory where the release adds a
    // file: each keeps its directory, and nothing fails half written.
    let setups: [fn(&Fixture); 3] = [
        |p| {
            p.write(".gitignore", "*.log\n").commit("Ignore logs");
            p.write("swap-b/build.log", "ignored\n");
        },
        |p| std::fs::create_dir(p.root().join("swap-b/cache")).expect("made"),
        |p| std::fs::create_dir(p.root().join("scripts/new.sh")).expect("made"),
    ];
    for (n, setup) in setups.iter().enumerate() {
        let template = three_way_releases();
        let project = three_way_project(&template);
        setup(&project);
        let output = project.nuc(&["upgrade", "v0.20.0"]);
        assert_eq!(code(&output), Some(1), "{n}: {}", stderr(&output));
        let path = if n == 2 { "scripts/new.sh" } else { "swap-b" };
        assert!(
            stdout(&output)
                .lines()
                .any(|line| line.starts_with(&format!("{path}: upgrade/file: "))
                    && line.ends_with("[upgrade/file:added]")),
            "{n}: {}",
            stdout(&output)
        );
        assert!(project.root().join(path).is_dir(), "{n}");
    }
}

/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_takes_up_a_readme_the_project_left_and_keeps_its_release_line() {
    use support::upgrade::{three_way_project, three_way_releases};
    let template = three_way_releases();
    let project = three_way_project(&template);
    project
        .write(
            "README.md",
            "# NUC\n\n- **Template release:** v0.19.0 — this release.\n",
        )
        .commit("The template's README");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        !stdout(&output).contains("README.md"),
        "{}",
        stdout(&output)
    );
    assert_eq!(
        read(&project, "README.md"),
        "# NUC\n\n- **Template release:** v0.20.0 — this release.\n"
    );
    assert!(
        stderr(&output).contains("5 written, 3 deleted, 4 listed"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: API-upgrade-takes-up-from-floor
#[cfg(unix)]
#[test]
fn upgrade_writes_the_mode_of_the_new_release() {
    use std::os::unix::fs::PermissionsExt;
    let template = two_releases();
    template.git(&["update-index", "--chmod=+x", "docs/adr/NUC-kept.md"]);
    template.git(&["commit", "-q", "-m", "v0.20.1"]);
    template.git(&["tag", "-a", "-m", "NUC v0.20.1", "v0.20.1"]);
    let project = derived(&template);
    fetch_release(&project, &template, "v0.20.1");
    // The release before, taken up first, so that no release is skipped.
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    project.commit("Take up v0.20.0");
    let output = project.nuc(&["upgrade", "v0.20.1"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let mode = std::fs::metadata(project.root().join("docs/adr/NUC-kept.md"))
        .expect("the file is there")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o755);
    assert_eq!(
        stdout(&project.git(&["diff", "--summary", "docs/adr/NUC-kept.md"])),
        " mode change 100644 => 100755 docs/adr/NUC-kept.md\n"
    );
}

/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_lists_a_mode_the_working_tree_cannot_carry() {
    let template = two_releases();
    template.git(&["update-index", "--chmod=+x", "docs/adr/NUC-kept.md"]);
    template.git(&["commit", "-q", "-m", "v0.20.1"]);
    template.git(&["tag", "-a", "-m", "NUC v0.20.1", "v0.20.1"]);
    let project = derived(&template);
    fetch_release(&project, &template, "v0.20.1");
    project.git(&["config", "core.fileMode", "false"]);
    let output = project.nuc(&["upgrade", "v0.20.1"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    // The jump past v0.20.0 lists its notes; the mode stands beside the rest of the plan, written.
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(lines[0].ends_with(" [upgrade/notes:skipped]"), "{out}");
    assert!(
        lines[1].starts_with("docs/adr/NUC-kept.md: upgrade/file: ")
            && lines[1].contains("git update-index --chmod=+x docs/adr/NUC-kept.md")
            && lines[1].ends_with(" [upgrade/file:mode]"),
        "{out}"
    );
    assert_eq!(read(&project, "AGENTS.md"), "# Agents v0.20.0\n");
}

/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_leaves_the_template_s_own_plan_and_backlog_out() {
    use support::upgrade::template;
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let gone = "docs/plan/v0-16-0-checks-run-by-nuc/spec.md";
    let template = template(&[
        (
            "v0.19.0",
            &[
                ("README.md", Some(readme)),
                ("AGENTS.md", Some("# Agents\n")),
                (gone, Some("# The plan of v0.20.0\n")),
                ("docs/backlog/changed.md", Some("a finding\n")),
            ],
        ),
        (
            "v0.20.0",
            &[
                ("docs/adr/API-new.md", Some("# API-new\n")),
                ("docs/plan/next/spec.md", Some("# The next plan\n")),
                ("docs/backlog/new.md", Some("a new finding\n")),
                ("docs/backlog/changed.md", Some("a finding, changed\n")),
                (gone, None),
            ],
        ),
    ]);
    let project = support::Fixture::project(
        "upgrade-own-work",
        UPGRADE_TOML,
        "# Project\n\n- **Template release:** v0.19.0\n",
    );
    project
        .write("AGENTS.md", "# Agents\n")
        .write(gone, "# The plan of v0.20.0\n")
        .write("docs/backlog/changed.md", "a finding\n")
        .commit("Take up v0.19.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.19.0");
    fetch_release(&project, &template, "v0.20.0");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let keys: Vec<String> = stdout(&output)
        .lines()
        .map(|line| {
            let (file, rest) = line.split_once(": ").expect("a finding");
            let key = rest
                .rsplit_once(" [")
                .expect("a key")
                .1
                .trim_end_matches(']');
            format!("{file} {key}")
        })
        .collect();
    assert_eq!(
        keys,
        [
            "docs/backlog/changed.md upgrade/file:template",
            "docs/backlog/new.md upgrade/file:template",
            "docs/plan/next/spec.md upgrade/file:template",
            "docs/plan/v0-16-0-checks-run-by-nuc/spec.md upgrade/file:template",
        ]
    );
    // The ADR is written; nothing of the plan or the backlog is written or deleted.
    assert_eq!(read(&project, "docs/adr/API-new.md"), "# API-new\n");
    assert!(!project.root().join("docs/plan/next").exists());
    assert!(!project.root().join("docs/backlog/new.md").exists());
    assert_eq!(read(&project, gone), "# The plan of v0.20.0\n");
    assert_eq!(read(&project, "docs/backlog/changed.md"), "a finding\n");
    let status = stdout(&project.git(&["status", "--porcelain"]));
    assert_eq!(status, " M README.md\n?? docs/adr/\n", "{status}");
    assert!(
        stderr(&output).contains("2 written, 0 deleted, 4 listed"),
        "{}",
        stderr(&output)
    );
}

/// The setup of a case of a refusal: the project and the template.
type Setup = fn(&Fixture, &Fixture);

/// Each refusal of `nuc upgrade`: its key, the arguments, and what makes the project refuse.
fn upgrade_refusals() -> Vec<(&'static str, &'static [&'static str], Setup)> {
    vec![
        ("[upgrade/run:usage]", &[], |_, _| {}),
        ("[upgrade/run:usage]", &["v0.20.0", "v0.21.0"], |_, _| {}),
        ("[upgrade/run:usage]", &["0.15.0"], |_, _| {}),
        ("[upgrade/run:main]", &["v0.20.0"], |p, _| {
            p.git(&["switch", "-q", "main"]);
        }),
        ("[upgrade/run:changed]", &["v0.20.0"], |p, _| {
            p.write("AGENTS.md", "# Agents, unstaged\n");
        }),
        ("[upgrade/run:changed]", &["v0.20.0"], |p, _| {
            p.write("notes.txt", "untracked\n");
        }),
        ("[upgrade/run:changed]", &["v0.20.0"], |p, _| {
            p.write("AGENTS.md", "# Agents, staged\n");
            p.git(&["add", "AGENTS.md"]);
            p.write("AGENTS.md", "# Agents v0.19.0\n");
        }),
        ("[upgrade/run:release]", &["v0.20.0"], |p, _| {
            p.write("README.md", "- **Template release:** banana\n")
                .commit("Unreadable");
        }),
        ("[upgrade/run:release]", &["v0.20.0"], |p, _| {
            p.git(&["rm", "-q", "README.md"]);
            p.commit("No README");
        }),
        ("[upgrade/run:release]", &["v0.20.0"], |p, _| {
            // The first release line is no UTF-8; a later example line is not written in its
            // place.
            let readme =
                b"- **Template release:** v0.19.0 caf\xe9\n\n**Template release:** v0.19.0\n";
            std::fs::write(p.root().join("README.md"), readme).expect("written");
            p.commit("Latin-1 line");
        }),
        ("[upgrade/run:release]", &["v0.20.0"], |p, _| {
            p.write("README.md", "- **Template release:** unreleased\n")
                .commit("Unreleased");
        }),
        ("[upgrade/run:release]", &["v0.20.0"], |p, _| {
            p.write("README.md", "- **Template release:** v0.19.0, forked\n")
                .commit("Fork");
        }),
        ("[upgrade/run:old]", &["v0.20.0"], |p, _| {
            p.write("README.md", "- **Template release:** v0.15.5\n")
                .commit("Old");
        }),
        ("[upgrade/run:order]", &["v0.19.0"], |_, _| {}),
        ("[upgrade/run:ref]", &["v0.21.0"], |_, _| {}),
        ("[upgrade/run:ref]", &["v0.21.1"], |p, t| {
            let source = t.root().to_str().expect("a UTF-8 path").to_owned();
            p.git(&[
                "fetch",
                "-q",
                "--no-tags",
                &source,
                "refs/tags/v0.21.1:refs/template/v0.21.1",
            ]);
        }),
        ("[upgrade/run:ref]", &["v0.20.0"], |p, t| {
            // The annotated tag v0.21.0 where v0.20.0 is asked for.
            let source = t.root().to_str().expect("a UTF-8 path").to_owned();
            let refspec = "refs/tags/v0.21.0:refs/template/v0.20.0";
            p.git(&["fetch", "-q", "--no-tags", "--force", &source, refspec]);
        }),
        ("[upgrade/run:version]", &["v0.21.0"], |p, t| {
            fetch_release(p, t, "v0.21.0")
        }),
        ("[upgrade/run:version]", &["v0.22.0"], |p, t| {
            fetch_release(p, t, "v0.22.0")
        }),
    ]
}

/// A write of the plan that fails once the run has written refuses it, `write`, and names what
/// it wrote before: here a directory the user may not write to, which `scripts/check-docs.sh`
/// of the new release stands in.
/// Verifies: API-upgrade-takes-up-from-floor
#[cfg(unix)]
#[test]
fn a_write_that_fails_refuses_the_upgrade_and_names_what_was_written() {
    use std::os::unix::fs::PermissionsExt;
    let template = two_releases();
    let project = derived(&template);
    let scripts = project.root().join("scripts");
    let mode = std::fs::metadata(&scripts)
        .expect("a directory")
        .permissions();
    std::fs::set_permissions(&scripts, std::fs::Permissions::from_mode(0o555)).expect("chmod");
    // Where the user writes the directory all the same, as root does, the case decides nothing.
    let probe = scripts.join("probe");
    if std::fs::write(&probe, "").is_ok() {
        std::fs::remove_file(&probe).expect("the probe is removed");
        std::fs::set_permissions(&scripts, mode).expect("chmod");
        return;
    }
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    std::fs::set_permissions(&scripts, mode).expect("chmod");
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    let err = stderr(&output);
    assert!(
        err.contains("scripts/check-docs.sh: ")
            && err.contains("written before it: docs/adr/NUC-gone.md")
            && err.trim_end().ends_with("[upgrade/run:write]"),
        "{err}"
    );
}

/// Verifies: API-upgrade-takes-up-from-floor, G-5
/// Verifies: ARCH-rules-hooks-plans-with-findings
#[test]
fn every_refusal_of_upgrade_writes_nothing_and_ends_in_its_key() {
    let template = two_releases();
    // v0.21.0, the first release that ships a nuc.toml, asks for a nuc newer than this one; v0.21.1
    // is a tag that is not annotated, on the same commit, refused before its nuc.toml is read.
    template
        .write("nuc.toml", "minimum = \"99.0.0\"\nrules = []\n")
        .commit("v0.21.0");
    template.git(&["tag", "-a", "-m", "NUC v0.21.0", "v0.21.0"]);
    template.git(&["tag", "v0.21.1"]);
    // v0.22.0 ships a nuc.toml this nuc cannot read.
    template
        .write("nuc.toml", "unknown = 1\n")
        .commit("v0.22.0");
    template.git(&["tag", "-a", "-m", "NUC v0.22.0", "v0.22.0"]);
    for (key, args, setup) in upgrade_refusals() {
        let project = derived(&template);
        setup(&project, &template);
        let status = stdout(&project.git(&["status", "--porcelain"]));
        let before = work_tree(&project);
        let mut argv = vec!["upgrade"];
        argv.extend(args.iter());
        let output = project.nuc(&argv);
        assert_eq!(
            code(&output),
            Some(2),
            "{key} {args:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).trim_end().ends_with(key),
            "{key} {args:?}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), "", "{key} {args:?}");
        assert_eq!(
            stdout(&project.git(&["status", "--porcelain"])),
            status,
            "{key} {args:?}"
        );
        assert!(
            support::changed(&before, &work_tree(&project)).is_empty(),
            "{key} {args:?}"
        );
    }
}

/// A project of v0.18.0 or v0.15.5, before v0.19.0, the earliest release `nuc` takes up from, is
/// refused with the reason `old`, exit 2, and `nuc` 0.16.15 named as the release that takes it up
/// to v0.19.0, whatever release it asks for; so is a project of v0.19.0 or of `unreleased` with
/// the runner, with the reason `floor`. Nothing is written.
/// Verifies: API-upgrade-takes-up-from-floor, API-floor-at-v0-19-0
#[test]
fn upgrade_refuses_a_project_below_the_floor() {
    let template = two_releases();
    for old in ["v0.18.0", "v0.15.5"] {
        let project = derived(&template);
        project
            .write(
                "README.md",
                &format!("# Project\n\n- **Template release:** {old}\n"),
            )
            .commit("Old");
        let before = work_tree(&project);
        for tag in ["v0.19.0", "v0.20.0"] {
            let output = project.nuc(&["upgrade", tag]);
            assert_eq!(code(&output), Some(2), "{tag}: {}", stderr(&output));
            assert_eq!(stdout(&output), "", "{tag}");
            let err = stderr(&output);
            assert_eq!(
                err,
                format!(
                    "nuc: the project carries {old}, before v0.19.0, the earliest nuc takes up \
                     from: nuc 0.16.15 takes it up to v0.19.0 first — not decided \
                     [upgrade/run:old]\n"
                ),
                "{old} {tag}"
            );
            assert_eq!(work_tree(&project), before, "{old} {tag}");
        }
    }
    for (release, _, why) in &BELOW_FLOOR[2..] {
        let project = derived(&template);
        if *release == "unreleased" {
            project.write("README.md", &readme_of(release));
        }
        project
            .write("scripts/check-all.sh", "#!/usr/bin/env bash\n")
            .commit("The runner");
        let before = work_tree(&project);
        let output = project.nuc(&["upgrade", "v0.20.0"]);
        if *release == "unreleased" {
            // A README of `unreleased` names no release to take up from, which is judged first.
            assert!(
                stderr(&output)
                    .trim_end()
                    .ends_with("[upgrade/run:release]"),
                "{release}: {}",
                stderr(&output)
            );
        } else {
            assert_eq!(code(&output), Some(2), "{release}: {}", stderr(&output));
            assert_eq!(stdout(&output), "", "{release}");
            assert_eq!(
                stderr(&output),
                format!("nuc: {why} [upgrade/run:floor]\n"),
                "{release}"
            );
        }
        assert_eq!(work_tree(&project), before, "{release}");
    }
}

/// Verifies: API-upgrade-takes-up-from-floor, G-5
#[test]
fn upgrade_judges_nuc_toml_before_anything_else() {
    let template = two_releases();
    let project = derived(&template);
    project
        .write("nuc.toml", "minimum = \"99.0.0\"\nrules = []\n")
        .commit("Newer");
    project.write("notes.txt", "untracked\n");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(2));
    assert!(
        stderr(&output).contains("[config/toml:old]"),
        "{}",
        stderr(&output)
    );
}

/// The base ADR the re-cut of `recut` removes, and the one it keeps, assembled so that this
/// repository's gate reads them as no reference of its own.
fn recut_ids() -> (String, String) {
    (
        support::cat_id("NUC", "gone-away"),
        support::cat_id("NUC", "kept-here"),
    )
}

/// v0.19.0 to v0.21.0 of a template whose v0.20.0 removes the first ADR of `recut_ids` from its
/// base, and a project derived from v0.19.0 that cites it, with the three tags fetched.
fn recut() -> (Fixture, Fixture) {
    use support::upgrade::template;
    let (gone, kept) = recut_ids();
    let (gone_file, kept_file) = (format!("docs/adr/{gone}.md"), format!("docs/adr/{kept}.md"));
    let (gone_text, kept_text) = (format!("# {gone}\n"), format!("# {kept}\n"));
    let (cites_gone, cites_kept) = (
        format!("# As {gone} says.\n"),
        format!("# As {kept} says.\n"),
    );
    let kept_later = format!("# {kept}, v0.21.0\n");
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let template = template(&[
        (
            "v0.19.0",
            &[
                ("README.md", Some(readme)),
                (&gone_file, Some(&gone_text)),
                (&kept_file, Some(&kept_text)),
                ("scripts/cites.sh", Some(&cites_gone)),
            ],
        ),
        (
            "v0.20.0",
            &[(&gone_file, None), ("scripts/cites.sh", Some(&cites_kept))],
        ),
        ("v0.21.0", &[(&kept_file, Some(&kept_later))]),
    ]);
    let project = Fixture::project(
        "upgrade-recut",
        UPGRADE_TOML,
        "# Project\n\n- **Template release:** v0.19.0\n",
    );
    project
        .write(&gone_file, &gone_text)
        .write(&kept_file, &kept_text)
        .write("scripts/cites.sh", &cites_gone)
        // A copy of another record, which TEST-copies-keep-foreign-identifiers has left as it is.
        .write(
            "tests/parity/copied.sh",
            &format!("# The bash of v0.15.0 cites {gone}.\n"),
        )
        .write(
            "docs/adr/own.md",
            &format!(
                "# Own\n\nIt narrows {gone} §2 and {kept} §1.\n\nNot `{gone}`, a code span.\n"
            ),
        )
        .commit("Take up v0.19.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    for tag in ["v0.19.0", "v0.20.0", "v0.21.0"] {
        fetch_release(&project, &template, tag);
    }
    (template, project)
}

/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_lists_each_citation_of_a_nuc_adr_the_new_release_lacks() {
    let (gone, kept) = recut_ids();
    let (_template, project) = recut();
    let own = read(&project, "docs/adr/own.md");
    let copied = read(&project, "tests/parity/copied.sh");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    for (line, at) in lines
        .iter()
        .zip(["docs/adr/own.md:3", "tests/parity/copied.sh:1"])
    {
        assert!(
            line.starts_with(&format!("{at}: upgrade/citation: names {gone}, "))
                && line.ends_with(" [upgrade/citation:removed]"),
            "{line}"
        );
    }
    // Each citation stays, the copy's too, and the script the plan takes up cites no more.
    assert_eq!(read(&project, "docs/adr/own.md"), own);
    assert_eq!(read(&project, "tests/parity/copied.sh"), copied);
    assert_eq!(
        read(&project, "scripts/cites.sh"),
        format!("# As {kept} says.\n")
    );
    assert!(!project.root().join(format!("docs/adr/{gone}.md")).exists());
}

/// v0.19.0 and v0.20.0 of a template whose v0.20.0 removes the first ADR of `recut_ids` and
/// writes a hook its blob list pins that cites it, and a project derived from v0.19.0 with a script
/// of its own that cites it as well, its blob list of the hooks replaced by `own_pin` where given.
fn pinned_recut(own_pin: Option<&str>) -> (Fixture, Fixture) {
    use support::upgrade::template;
    let (gone, _) = recut_ids();
    let gone_file = format!("docs/adr/{gone}.md");
    let gone_text = format!(
        "# {gone}
"
    );
    let cites = format!(
        "# As {gone} §6.
"
    );
    let (old_pin, new_pin) = (
        format!("{} pre-push\n", "a".repeat(40)),
        format!(
            "{} pre-push\n{} pre-commit\n",
            "a".repeat(40),
            "b".repeat(40)
        ),
    );
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let template = template(&[
        (
            "v0.19.0",
            &[
                ("README.md", Some(readme)),
                (&gone_file, Some(&gone_text)),
                (".githooks/pre-commit", Some("# the hook of v0.19.0\n")),
                (".githooks/nuc.blobs", Some(&old_pin)),
            ],
        ),
        (
            "v0.20.0",
            &[
                (&gone_file, None),
                (".githooks/pre-commit", Some(&cites)),
                (".githooks/nuc.blobs", Some(&new_pin)),
            ],
        ),
    ]);
    let project = Fixture::project(
        "upgrade-pinned-recut",
        UPGRADE_TOML,
        "# Project\n\n- **Template release:** v0.19.0\n",
    );
    project
        .write(&gone_file, &gone_text)
        .write(".githooks/pre-commit", "# the hook of v0.19.0\n")
        .write(".githooks/nuc.blobs", own_pin.unwrap_or(&old_pin))
        .write("scripts/own.sh", &cites)
        .commit("Take up v0.19.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    for tag in ["v0.19.0", "v0.20.0"] {
        fetch_release(&project, &template, tag);
    }
    (template, project)
}

/// A hook the new release's blob list pins is another repository's, which `docs/adr-refs` does
/// not read, so its citation of a removed ADR is none; a script of the project's with the same
/// line is one.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_lists_no_citation_in_a_hook_the_blob_list_pins() {
    let (gone, _) = recut_ids();
    let (_template, project) = pinned_recut(None);
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [format!(
            "scripts/own.sh:1: upgrade/citation: names {gone}, which v0.20.0 lacks; move the \
             citation by the map in its notes [upgrade/citation:removed]"
        )],
        "{out}"
    );
    assert_eq!(
        read(&project, ".githooks/pre-commit"),
        format!("# As {gone} §6.\n")
    );
}

/// A file marked `linguist-generated` is still read for `upgrade/citation`, since `docs/adr-refs`
/// reads it for an identifier that matches no ADR, which a removed ADR becomes.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_lists_a_citation_in_a_file_marked_generated() {
    let (gone, _) = recut_ids();
    let (_template, project) = pinned_recut(None);
    project
        .write(".gitattributes", "scripts/own.sh linguist-generated\n")
        .commit("Mark the script generated");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [format!(
            "scripts/own.sh:1: upgrade/citation: names {gone}, which v0.20.0 lacks; move the \
             citation by the map in its notes [upgrade/citation:removed]"
        )],
        "{out}"
    );
}

/// The blob list of the hooks both sides changed is judged with its key, and its message names the
/// hooks it pins the plan writes, whose lines it has to take up. A hook the new release's list
/// pins is read for no citation, though the list as the plan leaves it does not pin it.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_names_the_hooks_it_writes_beside_a_blob_list_judged() {
    let (gone, _) = recut_ids();
    let own_pin = format!("{} pre-push\nrelease v0.13.0\n", "c".repeat(40));
    let (_template, project) = pinned_recut(Some(&own_pin));
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    // The list as the plan leaves it is the project's, which pins pre-push alone; the hook the
    // plan writes is pinned by the new release's list, so its citation is not listed, and the
    // project's own is.
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [
            ".githooks/nuc.blobs: upgrade/file: v0.20.0 changed it since v0.19.0, and so did the \
             project; merge it by hand: git diff refs/template/v0.19.0 refs/template/v0.20.0 -- \
             .githooks/nuc.blobs; or merge it three ways, v0.19.0 as its base, with git 2.43.0 or \
             later: git merge-file -p --object-id HEAD:.githooks/nuc.blobs \
             refs/template/v0.19.0:.githooks/nuc.blobs refs/template/v0.20.0:.githooks/nuc.blobs > \
             .githooks/nuc.blobs; it exits with the count of conflicts, at most 127, each marked in \
             the file, and 255 where git fails; the plan writes the hooks it pins \
             (.githooks/pre-commit), so take up their lines too, or hooks/pin fails \
             [upgrade/file:both]"
                .to_owned(),
            format!(
                "scripts/own.sh:1: upgrade/citation: names {gone}, which v0.20.0 lacks; move the \
                 citation by the map in its notes [upgrade/citation:removed]"
            ),
        ],
        "{out}"
    );
    assert_eq!(read(&project, ".githooks/nuc.blobs"), own_pin);
}

/// v0.19.0 and v0.20.0 of a template whose v0.20.0 hooks are the shims, with a blob list whose
/// blobs are stale, and a project derived from v0.19.0 that runs `hooks/pin`. v0.19.0 lacks the
/// hooks of `added` and, without `old_list`, the list; the project keeps a file of its own at each
/// path of `own`, which it ignores.
fn shims_take_up(name: &str, added: &[&str], old_list: bool, own: &[&str]) -> Fixture {
    use support::upgrade::template;
    let release = support::SHIMS_RELEASE;
    let zero = "0".repeat(40);
    let old_hooks: Vec<(String, String)> = support::SHIMS
        .iter()
        .filter(|(hook, _)| !added.contains(hook))
        .map(|(hook, _)| {
            (
                format!(".githooks/{hook}"),
                format!("# {hook} of v0.19.0\n"),
            )
        })
        .collect();
    let mut list = "release v0.14.0\n".to_owned();
    for (path, _) in &old_hooks {
        let hook = path.trim_start_matches(".githooks/");
        list.push_str(&format!("{} {hook}\n", "a".repeat(40)));
    }
    let mut new_list = format!("# The pin\nrelease v{release}\n");
    for (hook, _) in support::SHIMS {
        new_list.push_str(&format!("{zero} {hook}\n"));
    }
    for rule in nuc::pin::shims(release).expect("a row").rules {
        new_list.push_str(&format!("rule {rule}\n"));
    }
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let mut first: Vec<(&str, Option<&str>)> = vec![("README.md", Some(readme))];
    if old_list {
        first.push((".githooks/nuc.blobs", Some(&list)));
    }
    first.extend(
        old_hooks
            .iter()
            .map(|(p, t)| (p.as_str(), Some(t.as_str()))),
    );
    let new_hooks: Vec<(String, &str)> = support::SHIMS
        .iter()
        .map(|(hook, shim)| (format!(".githooks/{hook}"), *shim))
        .collect();
    let mut second: Vec<(&str, Option<&str>)> = vec![(".githooks/nuc.blobs", Some(&new_list))];
    second.extend(new_hooks.iter().map(|(p, t)| (p.as_str(), Some(*t))));
    let template = template(&[("v0.19.0", &first), ("v0.20.0", &second)]);
    let config = format!("minimum = \"{release}\"\nrules = [\"hooks/pin\"]\n");
    let project = Fixture::project(
        name,
        &config,
        "# Project\n\n- **Template release:** v0.19.0\n",
    );
    for (path, text) in &old_hooks {
        project.write(path, text);
    }
    if old_list {
        project.write(".githooks/nuc.blobs", &list);
    }
    let ignored: String = own.iter().map(|path| format!("/{path}\n")).collect();
    project
        .write(".gitignore", &ignored)
        .commit("Take up v0.19.0");
    for path in own {
        project.write(path, "MINE\n");
    }
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    for tag in ["v0.19.0", "v0.20.0"] {
        fetch_release(&project, &template, tag);
    }
    project
}

/// A project on v0.19.0 with the template's hooks takes up v0.20.0, whose hooks are the shims: the
/// hooks' blob list is written by the writer of `nuc blobs` from the new release's list, each hook
/// line with the blob of the hook written, though that list's blobs are stale, so that it names the
/// release of the hooks and `hooks/pin` passes; it is no judgment.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_writes_the_hooks_blob_list_with_the_hooks_it_writes() {
    let release = support::SHIMS_RELEASE;
    let project = shims_take_up("upgrade-hooks-pin", &[], true, &[]);
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    let written = read(&project, ".githooks/nuc.blobs");
    assert!(
        written.starts_with(&format!("# The pin\nrelease v{release}\n")),
        "{written}"
    );
    assert!(!written.contains(&"0".repeat(40)), "{written}");
    let output = project.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
}

/// Where the working tree settles a hook the list names into a judgment, the list is not written by
/// its hooks; where it settles the list itself into one, its own file stays as it was.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_writes_no_hooks_list_over_a_hook_or_a_list_the_working_tree_keeps() {
    let hook = ".githooks/reference-transaction";
    let project = shims_take_up(
        "upgrade-hooks-pin-own-hook",
        &["reference-transaction"],
        true,
        &[hook],
    );
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.contains(&format!("{hook}: upgrade/file:")) && out.contains("[upgrade/file:added]"),
        "{out}"
    );
    assert_eq!(read(&project, hook), "MINE\n");
    let shim = stdout(&project.git(&["hash-object", "--", ".githooks/pre-push"]));
    assert!(
        !read(&project, ".githooks/nuc.blobs").contains(shim.trim()),
        "the list was written by its hooks"
    );

    let list = ".githooks/nuc.blobs";
    let project = shims_take_up("upgrade-hooks-pin-own-list", &[], false, &[list]);
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.lines()
            .any(|l| l.starts_with(&format!("{list}: upgrade/file:"))
                && l.ends_with("[upgrade/file:added]")),
        "{out}"
    );
    assert_eq!(read(&project, list), "MINE\n");
}

/// The head of the `nuc.toml` of `checks_project`, at a minimum that reads `files`.
const CHECKS_TOML: &str = "minimum = \"0.16.0\"\nrules = []\n";

/// v0.19.0 and v0.20.0 of a template whose v0.20.0 deletes `x.sh`, `a.sh`, and `scripts/old.sh`,
/// and a project derived from v0.19.0 whose `nuc.toml` declares `checks`.
fn checks_project(name: &str, checks: &str) -> Fixture {
    use support::upgrade::template;
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let files = [
        ("x.sh", "echo x\n"),
        ("a.sh", "echo a\n"),
        ("b.sh", "echo b\n"),
        ("scripts/old.sh", "echo old\n"),
    ];
    let mut first: Vec<(&str, Option<&str>)> = vec![("README.md", Some(readme))];
    first.extend(files.iter().map(|(p, t)| (*p, Some(*t))));
    let template = template(&[
        ("v0.19.0", &first),
        (
            "v0.20.0",
            &[("x.sh", None), ("a.sh", None), ("scripts/old.sh", None)],
        ),
    ]);
    let config = format!("{CHECKS_TOML}{checks}");
    let project = Fixture::project(
        name,
        &config,
        "# Project\n\n- **Template release:** v0.19.0\n",
    );
    for (path, text) in files {
        project.write(path, text);
    }
    project.commit("Take up v0.19.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    for tag in ["v0.19.0", "v0.20.0"] {
        fetch_release(&project, &template, tag);
    }
    // The template must outlive the fetch only.
    drop(template);
    project
}

/// A check an interpreter runs on a deleted file is left as it was and listed at its `[[check]]`
/// line, past `env` too; one whose program the release deletes is dropped whole with its comment
/// and listed on `nuc.toml`; one that names a deleted file otherwise loses it from its run; and one
/// `nuc upgrade` cannot edit is listed (API-upgrade-takes-up-from-floor).
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_edits_or_lists_the_declared_checks_of_deleted_files() {
    let checks = "\n[[check]]\nlabel = \"Bash\"\nrun = [\"bash\", \"x.sh\", \"docs/a.md\"]\n\
                  \n[[check]]\nlabel = \"Env\"\nrun = [\"env\", \"/usr/bin/bash\", \"x.sh\"]\n\
                  \n[[check]]\nlabel = \"Lint\"\nrun = [\"shellcheck\", \"-x\", \"a.sh\", \"b.sh\"]\n\
                  \n# The old check.\n[[check]]\nlabel = \"Old\"\nrun = [\"env\", \"scripts/old.sh\"]\n\
                  \n[[check]]\nlabel = \"Files\"\nrun = [\"make\"]\nfiles = [\"a.sh\"]\n\
                  \n[[check]]\nlabel = \"Noted\"\nrun = [\n  \"make\",\n  \"a.sh\", # why\n]\n";
    let project = checks_project("upgrade-checks", checks);
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 5, "{out}");
    assert!(
        lines[0].starts_with("nuc.toml: upgrade/file: the check 'Old' runs scripts/old.sh")
            && lines[0].ends_with("[upgrade/file:check]"),
        "{out}"
    );
    for (line, label, at) in [
        (1, "Bash", 4),
        (2, "Env", 8),
        (3, "Files", 21),
        (4, "Noted", 26),
    ] {
        assert!(
            lines[line].starts_with(&format!("nuc.toml:{at}: upgrade/file: the check '{label}'"))
                && lines[line].ends_with("[upgrade/file:check]"),
            "{label}: {out}"
        );
    }
    let toml = read(&project, "nuc.toml");
    assert_eq!(
        toml,
        format!(
            "{CHECKS_TOML}\n[[check]]\nlabel = \"Bash\"\nrun = [\"bash\", \"x.sh\", \"docs/a.md\"]\n\
             \n[[check]]\nlabel = \"Env\"\nrun = [\"env\", \"/usr/bin/bash\", \"x.sh\"]\n\
             \n[[check]]\nlabel = \"Lint\"\nrun = [\"shellcheck\", \"-x\", \"b.sh\"]\n\
             \n\n[[check]]\nlabel = \"Files\"\nrun = [\"make\"]\nfiles = [\"a.sh\"]\n\
             \n[[check]]\nlabel = \"Noted\"\nrun = [\n  \"make\",\n  \"a.sh\", # why\n]\n"
        )
    );
    // The file it leaves reads as nuc reads it.
    let output = project.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

/// Each form of `source` the ADR reads keeps the library the release deletes and lists the line
/// that holds the word, past a separator, a keyword, a continuation, in a heredoc, in a string,
/// and after a separator in a comment; each form it leaves sources nothing, and the library goes.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_reads_each_form_of_source_the_adr_names_and_leaves_the_others() {
    use support::upgrade::template;
    let lib = ".agents/lib/root.sh";
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let template = template(&[
        (
            "v0.19.0",
            &[("README.md", Some(readme)), (lib, Some("ROOT=.\n"))],
        ),
        ("v0.20.0", &[(lib, None)]),
    ]);
    let take_up = |n: usize, script: &str| {
        let project = Fixture::project(
            &format!("upgrade-source-{n}"),
            UPGRADE_TOML,
            "# Project\n\n- **Template release:** v0.19.0\n",
        );
        project
            .write(lib, "ROOT=.\n")
            .write("own.sh", script)
            .commit("Take up v0.19.0");
        project.git(&["switch", "-q", "-c", "feat/take-up"]);
        for tag in ["v0.19.0", "v0.20.0"] {
            fetch_release(&project, &template, tag);
        }
        let output = project.nuc(&["upgrade", "v0.20.0"]);
        (project, output)
    };
    let read_forms: [(&str, usize); 14] = [
        ("source @\n", 1),
        ("cd \"$ROOT\" && source @\n", 1),
        ("[[ -n \"$X\" ]] || . @\n", 1),
        ("set -e; source @\n", 1),
        ("if [[ -f @ ]]; then source @; fi\n", 1),
        ("for x in a; do . @; done\n", 1),
        ("if [[ -n \"$X\" ]]; then :; else source @; fi\n", 1),
        ("{ source @; }\n", 1),
        ("source \\\n  @\n", 1),
        ("true && \\\nsource @\n", 2),
        ("cat <<EOF\nsource @\nEOF\n", 2),
        ("echo \"a; source @\"\n", 1),
        ("echo \"a\nsource @\nb\"\n", 2),
        (": # a; source @\n", 1),
    ];
    for (n, (form, line)) in read_forms.iter().enumerate() {
        let (project, output) = take_up(n, &form.replace('@', lib));
        assert_eq!(code(&output), Some(1), "{form:?}: {}", stderr(&output));
        assert_eq!(
            stdout(&output).lines().collect::<Vec<_>>(),
            [format!(
                "own.sh:{line}: upgrade/file: sources {lib}, which v0.20.0 deletes; nuc upgrade \
                 keeps it: keep it as the project's own, or change the script [upgrade/file:sourced]"
            )],
            "{form:?}"
        );
        assert!(
            project.root().join(lib).exists(),
            "{form:?} lost the library"
        );
    }
    let left_forms = [
        "x | source @\n",
        "x & source @\n",
        "( source @ )\n",
        "v=$(source @)\n",
        "if source @; then :; fi\n",
        "builtin source @\n",
        "eval \"source @\"\n",
        "source \"$LIB/root.sh\"\n",
        "# source @\n",
    ];
    // A form left keeps no file, and the line that names the deleted library from the root is
    // listed as a named path alone (API-upgrade-takes-up-from-floor).
    for (n, form) in left_forms.iter().enumerate() {
        let (project, output) = take_up(100 + n, &form.replace('@', lib));
        let named = form.contains('@');
        assert_eq!(
            code(&output),
            Some(u8::from(named).into()),
            "{form:?}: {}{}",
            stdout(&output),
            stderr(&output)
        );
        assert_eq!(
            stdout(&output),
            if named {
                format!(
                    "own.sh:1: upgrade/path: names {lib}, which v0.20.0 deletes; rewrite the \
                     mention by hand [upgrade/path:named]\n"
                )
            } else {
                String::new()
            },
            "{form:?}"
        );
        assert!(
            !project.root().join(lib).exists(),
            "{form:?} kept the library"
        );
    }
}

/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_lists_a_take_up_that_skips_a_release() {
    let (_template, project) = recut();
    let output = project.nuc(&["upgrade", "v0.21.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let notes: Vec<&str> = out
        .lines()
        .filter(|line| line.contains("upgrade/notes"))
        .collect();
    assert_eq!(notes.len(), 1, "{out}");
    assert!(
        notes[0]
            .starts_with("README.md: upgrade/notes: the take-up from v0.19.0 to v0.21.0 skips ")
            && notes[0].ends_with(" [upgrade/notes:skipped]"),
        "{}",
        notes[0]
    );
}

/// Verifies: API-upgrade-takes-up-from-floor, G-6
#[test]
fn every_rule_of_upgrade_is_explained_and_turned_on_by_no_nuc_toml() {
    let fixture = Fixture::project("upgrade-explain", UPGRADE_TOML, README);
    for rule in nuc::upgrade::ALL {
        let output = fixture.nuc(&["explain", rule.id]);
        assert_eq!(code(&output), Some(0), "{}", rule.id);
        assert!(stdout(&output).starts_with(&format!("{}: ", rule.id)));
    }
    let listed = format!(
        "minimum = \"0.0.0\"\nrules = [\"{}\"]\n",
        nuc::upgrade::FILE.id
    );
    fixture.write("nuc.toml", &listed).commit("List");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert!(
        stderr(&output).contains("[config/toml:unknown]"),
        "{}",
        stderr(&output)
    );
}

/// The lines `nuc branch drop` prints for a branch dropped, its remote branch named for deletion.
const DROPPED: &str = "drop-merged-branch: main took up origin/main.\n\
                       drop-merged-branch: deleted the local feat/work.\n\
                       drop-merged-branch: done. Next, on instruction: git push origin --delete \
                       feat/work.\n";

/// A canary script outside the checkout, which appends its arguments to the canary file when
/// anything runs it, and the canary's path.
fn branch_canary(merged: &support::branch::Merged) -> (String, std::path::PathBuf) {
    let canary = merged.remote.root().join("canary-ran");
    let script = merged.remote.root().join("canary.sh");
    std::fs::write(
        &script,
        format!("#!/bin/sh\necho \"$0 $*\" >> '{}'\n", canary.display()),
    )
    .expect("the canary script is written");
    (format!("sh '{}'", script.display()), canary)
}

/// `nuc branch drop` fetches the local bare remote over `file`, takes up `origin/main` by a
/// fast-forward, deletes the merged branch, and names the deletion of the remote's.
/// Verifies: API-command-line-explains-clauses SEC-git-transport-on-users-route
#[test]
fn branch_drop_takes_up_main_and_deletes_the_merged_branch() {
    let merged = support::branch::Merged::new("branch-drop", support::branch::RELEASE);
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), DROPPED);
    assert_eq!(merged.head(), "main");
    assert_eq!(merged.rev("main"), merged.rev("origin/main"));
    assert_eq!(merged.rev("refs/heads/feat/work"), None);
    assert!(merged.rev("refs/remotes/origin/feat/work").is_some());
}

/// `--repo` names the repository; the script's `--root` and any other argument exit 2.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_drop_takes_repo_and_refuses_root() {
    let merged = support::branch::Merged::new("branch-root", support::branch::RELEASE);
    let root = merged.checkout.root().to_str().expect("UTF-8").to_owned();
    for args in [
        &["branch", "drop", "--root", root.as_str()][..],
        &["branch", "drop", "--bogus"],
        &["branch", "drop", "extra"],
        &["branch", "claim", "--root", root.as_str()],
        &["branch", "no-such-command"],
    ] {
        let output = merged.checkout.nuc(args);
        assert_eq!(code(&output), Some(2), "{args:?}");
        assert!(stderr(&output).contains("usage:"), "{}", stderr(&output));
        assert_eq!(merged.head(), "feat/work", "{args:?}");
    }
    let other = support::Fixture::new("branch-elsewhere");
    let output = other.nuc(&["branch", "drop", "--repo", &root]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), DROPPED);
}

/// A hook in the repository's hooks directory that a switch, a merge, or a ref's change would run
/// is not run.
/// Verifies: API-command-line-explains-clauses G-10
#[cfg(unix)]
#[test]
fn branch_drop_runs_no_hook() {
    let merged = support::branch::Merged::new("branch-hooks", support::branch::RELEASE);
    let (run, canary) = branch_canary(&merged);
    for hook in [
        "post-checkout",
        "post-merge",
        "reference-transaction",
        "post-index-change",
        "pre-auto-gc",
    ] {
        let path = merged.checkout.root().join(".git/hooks").join(hook);
        support::write_script(&path, &format!("#!/bin/sh\n{run} {hook}\n"));
    }
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(merged.head(), "main");
    assert!(
        !canary.exists(),
        "a hook ran: {}",
        std::fs::read_to_string(&canary).unwrap_or_default()
    );
}

/// An active filter on a path the switch to `main` or the fast-forward would write is refused
/// after the fetch and before the switch, and one on a tracked path before any step; `HEAD` and
/// the working tree stay as they were, and the filter's driver does not run. The fast-forward
/// writes a path the switch removed, the branch's own, by the attributes `origin/main` brings.
/// Verifies: G-10 API-command-line-explains-clauses §8 API-command-line-explains-clauses §11
#[test]
fn branch_drop_refuses_an_active_filter_before_it_writes() {
    for (case, path) in [
        ("tracked", "data.bin"),
        ("brought", "data.bin"),
        ("rewritten", "work.md"),
    ] {
        let merged = support::branch::Merged::new("branch-filter", support::branch::RELEASE);
        let (run, canary) = branch_canary(&merged);
        let (attributes, files): (&str, &[(&str, &str)]) = match case {
            "rewritten" => ("work.md filter=canary\n", &[]),
            _ => ("*.bin filter=canary\n", &[("data.bin", "data\n")]),
        };
        if case == "tracked" {
            merged.checkout.write(".gitattributes", attributes);
            for (file, text) in files {
                merged.checkout.write(file, text);
            }
            merged.checkout.commit("data");
        } else {
            let other = merged.other_dir();
            std::fs::write(other.join(".gitattributes"), attributes).expect("written");
            for (file, text) in files {
                std::fs::write(other.join(file), text).expect("written");
            }
            merged.other(&["add", "-A"]);
            merged.other(&["commit", "-q", "-m", "data"]);
            merged.other(&["push", "-q", "origin", "main"]);
        }
        for key in ["clean", "smudge", "process"] {
            merged
                .checkout
                .git(&["config", &format!("filter.canary.{key}"), &run]);
        }
        let before = support::snapshot(merged.checkout.root());
        let head = merged.rev("HEAD");
        let output = merged.checkout.nuc(&["branch", "drop"]);
        assert_eq!(code(&output), Some(2), "{}", stderr(&output));
        assert_eq!(stdout(&output), "");
        assert!(
            stderr(&output).trim_end().ends_with("[branch/drop:filter]"),
            "{}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(path),
            "{case}: {}",
            stderr(&output)
        );
        assert_eq!(merged.head(), "feat/work");
        assert_eq!(merged.rev("HEAD"), head);
        let after = support::snapshot(merged.checkout.root());
        let changed: Vec<_> = support::changed(&before, &after)
            .into_iter()
            .filter(|path| !path.starts_with(merged.checkout.root().join(".git")))
            .collect();
        assert!(changed.is_empty(), "the working tree changed: {changed:?}");
        assert!(!canary.exists(), "{case}: the filter ran");
    }
}

/// git reads an attributes file the index lacks for a directory whose index has none. `nuc branch
/// drop` has the switch and the fast-forward read every attribute from `origin/main` alone, so the
/// file names no filter there. `origin/main` brings a macro that names a filter and the directory,
/// and the file applies the macro to the path the fast-forward writes. The file is ignored, lies in
/// an ignored nested repository, or, on Unix, in a directory an ignored symbolic link leads to.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_drop_reads_no_attributes_file_the_index_lacks() {
    let cases: &[&str] = if cfg!(unix) {
        &["ignored", "nested", "linked"]
    } else {
        &["ignored", "nested"]
    };
    for &case in cases {
        let merged =
            support::branch::Merged::new(&format!("branch-stray-{case}"), support::branch::RELEASE);
        let (run, canary) = branch_canary(&merged);
        let other = merged.other_dir();
        std::fs::write(other.join(".gitattributes"), "[attr]m filter=canary\n").expect("written");
        std::fs::create_dir_all(other.join("sub")).expect("created");
        std::fs::write(other.join("sub/x"), "x\n").expect("written");
        merged.other(&["add", "-A"]);
        merged.other(&["commit", "-q", "-m", "a macro"]);
        merged.other(&["push", "-q", "origin", "main"]);
        let (written, ignored) = match case {
            "linked" => ("held/.gitattributes", "sub\nheld/\n"),
            "nested" => ("sub/.gitattributes", "sub/\n"),
            _ => ("sub/.gitattributes", "sub/.gitattributes\n"),
        };
        merged.checkout.write(written, "x m\n");
        match case {
            "nested" => {
                support::git_in(&merged.checkout.root().join("sub"), &["init", "-q"]);
            }
            #[cfg(unix)]
            "linked" => std::os::unix::fs::symlink("held", merged.checkout.root().join("sub"))
                .expect("linked"),
            _ => {}
        }
        let exclude = merged.checkout.root().join(".git/info/exclude");
        let mut excluded = std::fs::read_to_string(&exclude).unwrap_or_default();
        excluded.push_str(ignored);
        std::fs::write(&exclude, excluded).expect("written");
        for key in ["clean", "smudge"] {
            merged
                .checkout
                .git(&["config", &format!("filter.canary.{key}"), &run]);
        }
        let output = merged.checkout.nuc(&["branch", "drop"]);
        assert_eq!(code(&output), Some(0), "{case}: {}", stderr(&output));
        assert_eq!(merged.head(), "main", "{case}");
        assert!(!canary.exists(), "{case}: the filter ran");
    }
}

/// The four trees below the floor: two whose README names v0.18.0, the last release before
/// v0.19.0, or v0.15.2, and two with the runner, whose README names v0.19.0 or `unreleased`; each
/// with what its refusal says before the key.
const BELOW_FLOOR: [(&str, bool, &str); 4] = [
    (
        "v0.18.0",
        false,
        "README.md: template release v0.18.0 is before v0.19.0; nuc 0.16.15 takes the tree up to \
         v0.19.0, the earliest release this nuc decides — not decided",
    ),
    (
        "v0.15.2",
        false,
        "README.md: template release v0.15.2 is before v0.19.0; nuc 0.16.15 takes the tree up to \
         v0.19.0, the earliest release this nuc decides — not decided",
    ),
    (
        "v0.19.0",
        true,
        "scripts/check-all.sh: the tree has the runner, which no release from v0.19.0 on ships; \
         nuc 0.16.15 takes the tree up to v0.19.0, the earliest release this nuc decides — not \
         decided",
    ),
    (
        "unreleased",
        true,
        "scripts/check-all.sh: the tree has the runner, which no release from v0.19.0 on ships; \
         nuc 0.16.15 takes the tree up to v0.19.0, the earliest release this nuc decides — not \
         decided",
    ),
];

/// The README of a tree that names `release`.
fn readme_of(release: &str) -> String {
    format!("# Fixture\n\n- **Template release:** {release}\n")
}

/// Asserts that `output` refuses at the floor: exit 2, nothing on the standard output, and the
/// refusal `why` with the key `key` on the standard error.
fn floor_refused(output: &std::process::Output, why: &str, key: &str, case: &str) {
    let err = stderr(output);
    assert_eq!(code(output), Some(2), "{case}: {err}");
    assert_eq!(stdout(output), "", "{case}");
    assert_eq!(err, format!("nuc: {why} [{key}:floor]\n"), "{case}");
}

/// Every command that decides a tree refuses one below the floor, whichever rules `nuc.toml`
/// turns on, and names `nuc` 0.16.15, which takes it up to v0.19.0: `nuc check`, `nuc gate`, every
/// sensor, and `nuc branch drop`, `ready`, and `claim` exit 2 with the key of their command and
/// the reason `floor`, and write nothing on the standard output. `nuc check`, `nuc gate`, and
/// `nuc sense` ask the floor before `nuc.toml`: a tree whose `nuc.toml` is missing, or names a
/// `nuc` newer than this one, gets the same refusal. So does each subcommand of `nuc branch`, one
/// whose `nuc.toml` cannot be read included (API-command-line-explains-clauses §8). The hooks have
/// their test in `tests/hooks.rs`, `nuc upgrade` one of its own below.
/// Verifies: API-floor-at-v0-19-0, Q-1, API-command-line-explains-clauses §8
#[test]
fn every_command_refuses_a_tree_below_the_floor() {
    for (release, runner, why) in BELOW_FLOOR {
        let case = format!("{release}, runner {runner}");
        let readme = readme_of(release);
        let fixture = project(&format!("floor-{release}-{runner}"), &readme, LINE);
        if runner {
            fixture.write("scripts/check-all.sh", "#!/usr/bin/env bash\n");
        }
        floor_refused(&fixture.nuc(&["check"]), why, "check/run", &case);
        floor_refused(&fixture.nuc(&["gate"]), why, "gate/run", &case);
        assert!(stderr(&fixture.nuc(&["gate"])).ends_with(" [gate/run:floor]\n"));
        // Without `nuc.toml`, as a tree before v0.12 has none, and with one this nuc cannot read.
        for (toml, form) in [
            (None, "missing"),
            (Some("minimum = \"99.0.0\"\nrules = []\n"), "newer"),
        ] {
            let other = Fixture::new(&format!("floor-toml-{form}-{release}-{runner}"));
            other.write("README.md", &readme);
            if let Some(toml) = toml {
                other.write("nuc.toml", toml);
            }
            if runner {
                other.write("scripts/check-all.sh", "#!/usr/bin/env bash\n");
            }
            other.commit("tree");
            let case = format!("{case}, nuc.toml {form}");
            floor_refused(&other.nuc(&["check"]), why, "check/run", &case);
            floor_refused(&other.nuc(&["gate"]), why, "gate/run", &case);
            floor_refused(
                &other.nuc(&["sense", "backlog"]),
                why,
                "sense/backlog",
                &case,
            );
        }
        let keys = [
            "[sense/action-refs:floor]",
            "[sense/adr-text:floor]",
            "[sense/backlog:floor]",
            "[sense/binding-adrs:floor]",
            "[sense/citations:floor]",
            "[sense/plain-rules:floor]",
            "[sense/plan-frontier:floor]",
            "[sense/release-notes:floor]",
            "[sense/repo-settings:floor]",
            "[sense/review-binding:floor]",
            "[sense/revision-due:floor]",
            "[sense/rule-load:floor]",
            "[sense/tests-kept:floor]",
            "[sense/work-measures:floor]",
        ];
        assert_eq!(keys.len(), nuc::sense::ALL.len());
        for key in keys {
            let name = sensor_of(key);
            floor_refused(
                &fixture.nuc(&["sense", name]),
                why,
                &format!("sense/{name}"),
                &case,
            );
        }
        for (command, args) in [
            ("drop", &[][..]),
            ("ready", &[][..]),
            ("claim", &["docs/plan/x/01-y.md"][..]),
        ] {
            let merged = support::branch::Merged::new(
                &format!("branch-floor-{command}-{release}-{runner}"),
                &readme,
            );
            if runner {
                merged
                    .checkout
                    .write("scripts/check-all.sh", "#!/usr/bin/env bash\n");
            }
            let mut argv = vec!["branch", command];
            argv.extend(args);
            let output = merged.checkout.nuc(&argv);
            floor_refused(&output, why, &format!("branch/{command}"), &case);
            assert_eq!(merged.head(), "feat/work", "{command}");
            // The floor is asked before `nuc.toml`: one this nuc cannot read, one that names a
            // newer nuc, and none at all get the same refusal.
            let toml = merged.checkout.root().join("nuc.toml");
            for (text, form) in [
                (Some("minimum = \"0.1.0\"\nrules = [\n"), "unreadable"),
                (Some("minimum = \"99.0.0\"\nrules = []\n"), "newer"),
                (None, "missing"),
            ] {
                match text {
                    Some(text) => std::fs::write(&toml, text).expect("nuc.toml is written"),
                    None => std::fs::remove_file(&toml).expect("nuc.toml is removed"),
                }
                let output = merged.checkout.nuc(&argv);
                let case = format!("{case}, {command}, nuc.toml {form}");
                floor_refused(&output, why, &format!("branch/{command}"), &case);
            }
        }
    }
}

/// `nuc check` decides a tree of each release of `placement::KNOWN`, from the floor to the newest,
/// without the runner, alike: the release rule passes on each, and no command refuses any at the
/// floor.
/// Verifies: API-floor-at-v0-19-0
#[test]
fn check_decides_a_tree_of_each_release_it_knows() {
    for known in nuc::placement::KNOWN {
        let release = format!("v{known}");
        let fixture = Fixture::project(
            &format!("floor-kept-{release}"),
            CONFIG,
            &readme_of(&release),
        );
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(0), "{release}: {}", stderr(&output));
        assert!(!stderr(&output).contains(":floor]"), "{release}");
    }
}

/// A remote whose URL names a transport other than `https`, `ssh`, and `file` is not decided, and
/// its command does not run.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_drop_refuses_a_transport_it_does_not_allow() {
    let merged = support::branch::Merged::new("branch-ext", support::branch::RELEASE);
    let (run, canary) = branch_canary(&merged);
    let url = format!("ext::{}", run.replace(' ', "% "));
    merged.checkout.git(&["remote", "set-url", "origin", &url]);
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[branch/drop:transport]"),
        "{}",
        stderr(&output)
    );
    assert_eq!(merged.head(), "feat/work");
    assert!(!canary.exists(), "the transport's command ran");
}

/// The repository's own configuration names a command of the transport, rewrites the remote's
/// URL, or sets the transport's route or trust: the fetch is not decided, and nothing runs or
/// moves.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_drop_refuses_a_transport_the_repository_directs() {
    for key in [
        "remote.origin.uploadpack",
        "credential.helper",
        "core.sshCommand",
        "ssh.variant",
        "remote.origin.vcs",
        "url.rewritten.insteadOf",
        "http.proxy",
        "http.https://example.invalid/.proxy",
        "remote.origin.proxy",
        "http.curloptResolve",
        "http.sslVerify",
        "http.sslCAInfo",
    ] {
        let merged = support::branch::Merged::new("branch-directed", support::branch::RELEASE);
        let (run, canary) = branch_canary(&merged);
        let value = match key {
            "credential.helper" => format!("!{run}"),
            "url.rewritten.insteadOf" => merged
                .remote
                .root()
                .join("origin.git")
                .to_str()
                .expect("UTF-8")
                .to_owned(),
            "remote.origin.vcs" => "canary".to_owned(),
            "ssh.variant" => "simple".to_owned(),
            "http.curloptResolve" => "example.invalid:443:127.0.0.1".to_owned(),
            "http.sslVerify" => "false".to_owned(),
            "http.sslCAInfo" => "ca.pem".to_owned(),
            key if key.ends_with("proxy") => "http://127.0.0.1:9".to_owned(),
            _ => run.clone(),
        };
        merged.checkout.git(&["config", key, &value]);
        let origin_main = merged.rev("refs/remotes/origin/main");
        let output = merged.checkout.nuc(&["branch", "drop"]);
        assert_eq!(code(&output), Some(2), "{key}: {}", stderr(&output));
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with("[branch/drop:transport]"),
            "{key}: {}",
            stderr(&output)
        );
        assert_eq!(merged.head(), "feat/work", "{key}");
        assert_eq!(
            merged.rev("refs/remotes/origin/main"),
            origin_main,
            "{key}: fetched"
        );
        assert!(!canary.exists(), "{key}: the transport's command ran");
    }
}

/// The refusal of a key of the transport that the repository's own configuration sets names the
/// key in full, a space in its subsection included.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_drop_names_a_transport_key_with_a_space_in_full() {
    let merged = support::branch::Merged::new("branch-spaced", support::branch::RELEASE);
    merged
        .checkout
        .git(&["config", "url.a b.insteadOf", "elsewhere"]);
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains(
            "url.a b.insteadof: the local configuration names a command, a rewrite, or a route \
             of the transport"
        ),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[branch/drop:transport]"),
        "{}",
        stderr(&output)
    );
    assert_eq!(merged.head(), "feat/work");
}

/// A submodule checked out is refused before any step: a status would ask its own git.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_drop_refuses_a_submodule_checked_out() {
    let merged = support::branch::Merged::new("branch-submodule", support::branch::RELEASE);
    let sub =
        support::Fixture::project("branch-submodule-sub", support::branch::NO_RULES, "# Sub\n");
    let sub_path = sub.root().to_str().expect("UTF-8");
    support::git_in(
        merged.checkout.root(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "-q",
            sub_path,
            "vendor/sub",
        ],
    );
    merged.checkout.commit("sub");
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[branch/drop:submodule]"),
        "{}",
        stderr(&output)
    );
    assert_eq!(merged.head(), "feat/work");
}

/// A remote with two URLs fetches from its first, as git does, and is no rewrite.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_drop_fetches_from_the_first_of_two_urls() {
    let merged = support::branch::Merged::new("branch-two-urls", support::branch::RELEASE);
    let second = merged.remote.root().join("second.git");
    merged.checkout.git(&[
        "config",
        "--add",
        "remote.origin.url",
        second.to_str().expect("UTF-8"),
    ]);
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), DROPPED);
}

/// A filter driver that only smudges runs as the switch writes a file, so `nuc branch drop`
/// refuses it as it refuses one that cleans.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_drop_refuses_a_filter_that_only_smudges() {
    let merged = support::branch::Merged::new("branch-smudge", support::branch::RELEASE);
    let (run, canary) = branch_canary(&merged);
    let other = merged.other_dir();
    std::fs::write(other.join(".gitattributes"), "*.bin filter=canary\n").expect("written");
    std::fs::write(other.join("data.bin"), "data\n").expect("written");
    merged.other(&["add", "-A"]);
    merged.other(&["commit", "-q", "-m", "data"]);
    merged.other(&["push", "-q", "origin", "main"]);
    merged
        .checkout
        .git(&["config", "filter.canary.smudge", &run]);
    let head = merged.rev("HEAD");
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).trim_end().ends_with("[branch/drop:filter]"),
        "{}",
        stderr(&output)
    );
    assert_eq!(merged.rev("HEAD"), head);
    assert!(!canary.exists(), "the filter ran");
}

/// A filter driver that only smudges is emptied for a step of `nuc branch`, which writes, and
/// left alone by a status and a hash, which only read: `git::quiet_filters` names it, while
/// `git::filters` and `git::refuse_filtered_hash` do not count it.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[test]
fn a_filter_that_only_smudges_is_quieted_for_a_step_and_left_to_a_status_and_a_hash() {
    use nuc::shell::git;
    let repo = Fixture::new("smudge-only-readings");
    repo.write(".gitattributes", "*.bin filter=s\n")
        .write("data.bin", "data\n");
    repo.git(&["add", "-A"]);
    repo.git(&["config", "filter.s.smudge", "cat"]);
    let quiet = git::quiet_filters(repo.root()).expect("read");
    assert!(quiet.contains(&"filter.s.smudge=".to_owned()), "{quiet:?}");
    // The runner's own configuration may name drivers of its own, such as git-lfs's; only the
    // driver of this repository is decided here.
    let filters = git::filters(repo.root()).expect("read").expect("decided");
    assert!(
        !filters.keys.iter().any(|key| key.starts_with("filter.s."))
            && !filters.paths.contains(b"data.bin".as_slice()),
        "{filters:?}"
    );
    git::refuse_filtered_hash(repo.root(), &["data.bin"]).expect("not refused");
}

/// A filter driver that only smudges runs as git writes a file, never as the status hashes one. A
/// branch that contains `origin/main` already has `nuc branch ready` write nothing, so a tracked
/// path under such a driver passes, as it passes the script.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_ready_passes_a_filter_that_only_smudges_where_it_writes_nothing() {
    let checkout = Fixture::project(
        "branch-ready-smudge-only",
        support::branch::NO_RULES,
        support::branch::RELEASE,
    );
    checkout
        .write(".gitattributes", "*.bin filter=canary\n")
        .write("data.bin", "data\n")
        .commit("main");
    let remote = Fixture::new("branch-ready-smudge-only-remote");
    let origin = remote.root().join("origin.git");
    let origin = origin.to_str().expect("a UTF-8 path");
    support::git_in(
        remote.root(),
        &["init", "-q", "--bare", "-b", "main", origin],
    );
    checkout.git(&["remote", "add", "origin", origin]);
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "-c", "feat/work"]);
    checkout.write("note.md", "note\n").commit("a note");
    let canary = remote.root().join("canary-ran");
    let run = format!("sh -c 'echo ran >> \"{}\"; cat'", canary.display());
    checkout.git(&["config", "filter.canary.smudge", &run]);
    hand_off(&checkout);
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("feat/work already contains origin/main"),
        "{}",
        stdout(&output)
    );
    assert!(!canary.exists(), "the filter ran");
}

/// The switch of `nuc branch drop` reads its attributes from `origin/main` too, not from an
/// ignored `.gitattributes`: a file only the switch writes keeps the line endings of its blob.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_drop_switches_by_the_attributes_of_origin_main() {
    let merged = support::branch::Merged::new("branch-switch-attrs", support::branch::RELEASE);
    let other = merged.other_dir();
    std::fs::write(other.join("m.txt"), "a\nb\n").expect("written");
    merged.other(&["add", "-A"]);
    merged.other(&["commit", "-q", "-m", "m"]);
    merged.other(&["push", "-q", "origin", "main"]);
    support::git_in(merged.checkout.root(), &["fetch", "-q", "origin"]);
    merged
        .checkout
        .git(&["branch", "-q", "-f", "main", "origin/main"]);
    merged
        .checkout
        .write(".gitattributes", "m.txt text eol=crlf\n");
    let exclude = merged.checkout.root().join(".git/info/exclude");
    let mut excluded = std::fs::read_to_string(&exclude).unwrap_or_default();
    excluded.push_str(".gitattributes\n");
    std::fs::write(&exclude, excluded).expect("written");
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let written = std::fs::read(merged.checkout.root().join("m.txt")).expect("m.txt is written");
    assert_eq!(
        written, b"a\nb\n",
        "the switch applied the ignored attributes"
    );
}

/// A git before 2.43.0 cannot have a step read its attributes from one commit, so `nuc branch
/// ready` and `nuc branch drop` refuse before they write, with the key of their own: a git that
/// says it is 2.42.0, and one that says it is 2.39.5 and lacks `check-attr --source` as that
/// release does.
/// Verifies: SEC-branch-driver-and-identity
#[cfg(unix)]
#[test]
fn branch_commands_refuse_a_git_without_attr_source() {
    let real = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join("git"))
        .find(|path| path.is_file())
        .expect("git is on the PATH");
    for (version, lacks_source) in [("2.42.0", false), ("2.39.5", true)] {
        let bin = support::Fixture::new(&format!("branch-old-git-{version}-bin"));
        let wrapper = bin.root().join("git");
        support::write_script(
            &wrapper,
            &format!(
                "#!/bin/sh\n\
                 if [ \"$1\" = --version ]; then echo 'git version {version}'; exit 0; fi\n\
                 for arg in \"$@\"; do\n\
                 if [ {lacks_source} = true ] && [ \"$arg\" = --source ]; then\n\
                 echo \"error: unknown option 'source'\" >&2; exit 129; fi\n\
                 done\n\
                 exec '{}' \"$@\"\n",
                real.display()
            ),
        );
        let path = std::env::join_paths(std::iter::once(bin.root().to_path_buf()).chain(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
        ))
        .expect("a PATH");
        let path = path.to_str().expect("a UTF-8 PATH");

        let diverged = support::branch::Diverged::new(
            &format!("branch-old-git-{version}-ready"),
            support::branch::RELEASE,
            false,
        );
        hand_off(&diverged.checkout);
        let head = diverged.checkout.git(&["rev-parse", "HEAD"]).stdout;
        let output = diverged
            .checkout
            .nuc_with(&[("PATH", path)], &["branch", "ready"]);
        assert_eq!(code(&output), Some(2), "{version}: {}", stderr(&output));
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with("[branch/ready:driver]"),
            "{version}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(&format!("git {version}")),
            "{version}: {}",
            stderr(&output)
        );
        assert_eq!(diverged.checkout.git(&["rev-parse", "HEAD"]).stdout, head);

        let merged = support::branch::Merged::new(
            &format!("branch-old-git-{version}-drop"),
            support::branch::RELEASE,
        );
        let head = merged.rev("HEAD");
        let output = merged
            .checkout
            .nuc_with(&[("PATH", path)], &["branch", "drop"]);
        assert_eq!(code(&output), Some(2), "{version}: {}", stderr(&output));
        assert!(
            stderr(&output).trim_end().ends_with("[branch/drop:filter]"),
            "{version}: {}",
            stderr(&output)
        );
        assert_eq!(merged.head(), "feat/work");
        assert_eq!(merged.rev("HEAD"), head);
    }
}

/// A repository with a ticket on `main`, pushed to a local bare remote, and an identity of its own,
/// as the plan frontier's self-test builds it for the claim script; the remote's fixture, which
/// holds the bare repository, and the remote's path.
fn claim_fixture(name: &str) -> (Fixture, Fixture, String) {
    let checkout = Fixture::project(name, support::branch::NO_RULES, support::branch::RELEASE);
    checkout
        .write("docs/plan/s/spec.md", "# Spec\n")
        .write("docs/plan/s/01-first.md", "# Ticket: first\n")
        .commit("plan");
    checkout.git(&["config", "user.name", "Fixture"]);
    checkout.git(&["config", "user.email", "fixture@example.invalid"]);
    let remote = Fixture::new(&format!("{name}-remote"));
    let origin = remote.root().join("origin.git");
    let origin = origin.to_str().expect("a UTF-8 path").to_owned();
    support::git_in(
        remote.root(),
        &["init", "-q", "--bare", "-b", "main", &origin],
    );
    checkout.git(&["remote", "add", "origin", &origin]);
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    (checkout, remote, origin)
}

/// `text` as a quoted value or subsection of a git configuration file reads it: each backslash and
/// double quote escaped, since git refuses a file with a backslash it knows no escape of, as in a
/// Windows path.
fn config_quoted(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// The commit a branch of the remote at `origin` points at, none where it has no such branch.
fn remote_branch(origin: &str, branch: &str) -> Option<String> {
    let output = support::cleared(&mut std::process::Command::new("git"))
        .arg("-C")
        .arg(origin)
        .args([
            "rev-parse",
            "-q",
            "--verify",
            &format!("refs/heads/{branch}"),
        ])
        .output()
        .expect("git runs");
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// `nuc branch claim` creates the ticket's branch at `main` and prints it; with a remote, it pushes
/// a commit of its own on top of the remote's `main` first, which the local branch then points at.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_claim_claims_a_ticket_locally_and_on_a_remote() {
    let (checkout, _remote, origin) = claim_fixture("branch-claim");
    let main = checkout.git(&["rev-parse", "main"]).stdout;
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "ticket/s/01-first\n");
    assert_eq!(
        checkout.git(&["rev-parse", "ticket/s/01-first"]).stdout,
        main
    );
    assert_eq!(remote_branch(&origin, "ticket/s/01-first"), None);

    checkout.git(&["branch", "-q", "-D", "ticket/s/01-first"]);
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "ticket/s/01-first\n");
    let local = String::from_utf8_lossy(&checkout.git(&["rev-parse", "ticket/s/01-first"]).stdout)
        .trim()
        .to_owned();
    assert_eq!(
        remote_branch(&origin, "ticket/s/01-first"),
        Some(local.clone())
    );
    let message = checkout
        .git(&["log", "-1", "--format=%s%n%b", &local])
        .stdout;
    let message = String::from_utf8_lossy(&message);
    assert!(
        message.starts_with("chore: claim docs/plan/s/01-first.md\n"),
        "{message}"
    );
    assert!(message.contains("Claim-Id: "), "{message}");
    assert_eq!(
        checkout.git(&["rev-parse", &format!("{local}^")]).stdout,
        main,
        "the claim's commit is on the remote's main"
    );
}

/// Two clones claim the same ticket on one remote: one claims it, the other exits 3, where the
/// script exits 2, and the remote holds the one branch the first pushed.
/// Verifies: API-command-line-explains-clauses §7 G-10 API-command-line-explains-clauses §8
#[test]
fn branch_claim_lets_one_of_two_clones_claim_a_ticket() {
    let (first, remote, origin) = claim_fixture("branch-claim-race");
    let second = remote.root().join("second");
    support::git_in(
        remote.root(),
        &[
            "clone",
            "-q",
            &origin,
            second.to_str().expect("a UTF-8 path"),
        ],
    );
    support::git_in(&second, &["config", "user.name", "Second"]);
    support::git_in(&second, &["config", "user.email", "second@example.invalid"]);
    let output = first.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let claimed = remote_branch(&origin, "ticket/s/01-first").expect("the claim is on the remote");
    let output = support::nuc_with_parent_env()
        .current_dir(&second)
        .args(["branch", "claim", "docs/plan/s/01-first.md", "origin"])
        .output()
        .expect("nuc runs");
    assert_eq!(code(&output), Some(3), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("another session was first"),
        "{}",
        stderr(&output)
    );
    assert_eq!(remote_branch(&origin, "ticket/s/01-first"), Some(claimed));
    let heads = support::git_in(
        std::path::Path::new(&origin),
        &["for-each-ref", "--format=%(refname)", "refs/heads/"],
    );
    assert_eq!(
        String::from_utf8_lossy(&heads.stdout),
        "refs/heads/main\nrefs/heads/ticket/s/01-first\n"
    );
}

/// `nuc branch claim` keeps exit 2 for each refusal of its own: no committer, with the key
/// `[branch/claim:identity]`, no `nuc.toml`, with `[config/toml:missing]`, and a usage error, with
/// no key. Only a lost claim exits 3.
/// Verifies: API-command-line-explains-clauses §7, API-command-line-explains-clauses §8
#[test]
fn branch_claim_exits_2_on_its_own_refusals() {
    let (checkout, _remote, _origin) = claim_fixture("branch-claim-refusals");
    checkout.git(&["config", "--unset", "user.name"]);
    checkout.git(&["config", "--unset", "user.email"]);
    checkout.git(&["config", "user.useConfigOnly", "true"]);
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).starts_with("nuc: "), "{}", stderr(&output));
    assert!(
        stderr(&output).ends_with(" [branch/claim:identity]\n"),
        "{}",
        stderr(&output)
    );

    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "--bogus"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).starts_with("nuc: "), "{}", stderr(&output));
    assert!(!stderr(&output).contains("[branch/"), "{}", stderr(&output));

    std::fs::remove_file(checkout.root().join("nuc.toml")).expect("nuc.toml is removed");
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).ends_with(" [config/toml:missing]\n"),
        "{}",
        stderr(&output)
    );
}

/// The ends of `nuc branch` that carry no key: a refusal of the script's, exit 1, and a lost claim,
/// exit 3, whose line opens with the script's label. A refusal before the subcommand runs exits 2
/// with a line that opens with `nuc:` and no `branch/` key, but a claim outside a git working
/// tree, which exits 1 with its script's line.
/// `branch_drop_refuses_an_active_filter_before_it_writes` holds a refusal with a key.
/// Verifies: API-command-line-explains-clauses §8
#[test]
fn branch_ends_without_a_key_where_the_script_refuses_or_a_claim_is_lost() {
    let (checkout, _remote, _origin) = claim_fixture("branch-no-key");
    let output = checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).starts_with("drop-merged-branch: refused — the checkout is on main"),
        "{}",
        stderr(&output)
    );
    assert!(!stderr(&output).contains("[branch/"), "{}", stderr(&output));

    checkout.git(&["branch", "ticket/s/01-first"]);
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md"]);
    assert_eq!(code(&output), Some(3), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        "claim: ticket/s/01-first exists here — another session was first\n"
    );

    // Without a ticket, claim refuses the empty path with exit 1, as its script, and no other
    // subcommand runs.
    let output = checkout.nuc(&["branch", "claim"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("is no ticket path"),
        "{}",
        stderr(&output)
    );

    let output = checkout.nuc(&["branch", "claim", "--bogus"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).starts_with("nuc: "), "{}", stderr(&output));
    assert!(!stderr(&output).contains("[branch/"), "{}", stderr(&output));

    // Outside a git working tree, claim refuses with exit 1 and its script's line, which asks git
    // for the working tree before it reads its arguments; the other subcommands, whose scripts
    // read the repository they stand in, leave it undecided.
    let dir = std::env::temp_dir().join(format!("nuc-branch-no-repo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the directory is created");
    let outside = |args: &[&str]| {
        support::cleared(&mut std::process::Command::new(support::NUC))
            .current_dir(&dir)
            .args(args)
            .output()
            .expect("nuc runs")
    };
    let claimed = outside(&["branch", "claim", "docs/plan/s/01-first.md"]);
    let unnamed = outside(&["branch", "claim"]);
    let ready = outside(&["branch", "ready"]);
    let _ = std::fs::remove_dir_all(&dir);
    for output in [&claimed, &unnamed] {
        assert_eq!(code(output), Some(1), "{}", stderr(output));
        assert_eq!(stdout(output), "");
        assert_eq!(stderr(output), "claim: not inside a git repository\n");
    }
    assert_eq!(code(&ready), Some(2), "{}", stderr(&ready));
    assert!(stderr(&ready).starts_with("nuc: "), "{}", stderr(&ready));
    assert!(!stderr(&ready).contains("[branch/"), "{}", stderr(&ready));
}

/// The claim's push runs no pre-push hook, neither the one of the hooks directory nor one the
/// configuration defines, as the script's `--no-verify` skips it.
/// Verifies: API-command-line-explains-clauses G-10
#[cfg(unix)]
#[test]
fn branch_claim_runs_no_pre_push_hook() {
    let (checkout, remote, _origin) = claim_fixture("branch-claim-hook");
    let canary = remote.root().join("canary-ran");
    support::write_script(
        &checkout.root().join(".git/hooks/pre-push"),
        &format!("#!/bin/sh\necho hook >> '{}'\n", canary.display()),
    );
    checkout.git(&["config", "hook.canary.event", "pre-push"]);
    checkout.git(&[
        "config",
        "hook.canary.command",
        &format!("echo config >> '{}'", canary.display()),
    ]);
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        !canary.exists(),
        "a hook ran: {}",
        std::fs::read_to_string(&canary).unwrap_or_default()
    );
}

/// A claim on a remote writes a commit and pushes it. Without a committer git knows it is not
/// decided before the commit. Where `push.gpgSign` asks git to sign the push and the remote offers
/// a certificate, the push would run the program the repository's own configuration names: that is
/// not decided either. In both, nothing is pushed and the program does not run.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_claim_refuses_without_a_committer_or_with_a_signer() {
    for (case, reason) in [
        ("identity", "identity"),
        ("signer", "sign"),
        ("bare-key", "sign"),
    ] {
        let (checkout, remote, origin) = claim_fixture(&format!("branch-claim-{case}"));
        let canary = remote.root().join("canary-ran");
        if case == "identity" {
            checkout.git(&["config", "--unset", "user.name"]);
            checkout.git(&["config", "--unset", "user.email"]);
            checkout.git(&["config", "user.useConfigOnly", "true"]);
        } else {
            support::git_in(
                std::path::Path::new(&origin),
                &["config", "receive.certNonceSeed", "seed"],
            );
            if case == "bare-key" {
                // A key without a value is true, as git reads it.
                let config = checkout.root().join(".git/config");
                let mut text = std::fs::read_to_string(&config).expect("the configuration");
                text.push_str("[push]\n\tgpgSign\n");
                std::fs::write(&config, text).expect("the configuration is written");
            } else {
                checkout.git(&["config", "push.gpgSign", "true"]);
            }
            checkout.git(&[
                "config",
                "gpg.program",
                &format!("sh -c 'echo ran > \"{}\"'", canary.display()),
            ]);
        }
        let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
        assert_eq!(code(&output), Some(2), "{case}: {}", stderr(&output));
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with(&format!("[branch/claim:{reason}]")),
            "{case}: {}",
            stderr(&output)
        );
        assert_eq!(remote_branch(&origin, "ticket/s/01-first"), None, "{case}");
        assert!(!canary.exists(), "{case}: the signer ran");
    }
}

/// A signing program the repository's own configuration names, where nothing asks git to sign the
/// push, runs for no step of the claim, `commit.gpgSign` set or not, and the claim goes through as
/// the script's does.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_claim_passes_a_signer_nothing_asks_for() {
    let (checkout, remote, origin) = claim_fixture("branch-claim-idle-signer");
    let canary = remote.root().join("canary-ran");
    // commit-tree signs nothing by the configuration, so commit.gpgSign asks for no signature.
    checkout.git(&["config", "commit.gpgSign", "true"]);
    checkout.git(&[
        "config",
        "gpg.program",
        &format!("sh -c 'echo ran > \"{}\"'", canary.display()),
    ]);
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(remote_branch(&origin, "ticket/s/01-first").is_some());
    assert!(!canary.exists(), "the signer ran");
}

/// The script reads an empty remote as none, and no argument past the remote; so does `nuc branch
/// claim`.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_claim_reads_its_arguments_as_the_script_does() {
    let (checkout, _remote, origin) = claim_fixture("branch-claim-arguments");
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", ""]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(remote_branch(&origin, "ticket/s/01-first"), None);
    checkout.git(&["branch", "-q", "-D", "ticket/s/01-first"]);
    let output = checkout.nuc(&[
        "branch",
        "claim",
        "docs/plan/s/01-first.md",
        "origin",
        "extra",
    ]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(remote_branch(&origin, "ticket/s/01-first").is_some());
}

/// A fetch of a repository that borrows objects from an alternate would run the
/// `core.alternateRefsCommand` the repository's own configuration names to list the alternate's
/// refs; `nuc branch claim` and `nuc branch drop` fetch without running it.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_fetches_run_no_alternate_refs_command() {
    let (checkout, remote, _origin) = claim_fixture("branch-claim-alternates");
    let merged = support::branch::Merged::new("branch-drop-alternates", support::branch::RELEASE);
    let canary = remote.root().join("canary-ran");
    let borrowed = remote.root().join("borrowed.git");
    let borrowed = borrowed.to_str().expect("a UTF-8 path");
    support::git_in(remote.root(), &["init", "-q", "--bare", borrowed]);
    for fixture in [&checkout, &merged.checkout] {
        std::fs::write(
            fixture.root().join(".git/objects/info/alternates"),
            format!("{borrowed}/objects\n"),
        )
        .expect("the alternate is written");
        fixture.git(&[
            "config",
            "core.alternateRefsCommand",
            &format!("echo ran >> '{}'; true", canary.display()),
        ]);
    }
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
    assert_eq!(code(&output), Some(0), "claim: {}", stderr(&output));
    // A value that ran as a command of its own, such as an empty one, would fail and say so.
    assert!(
        !stderr(&output).contains("cannot run"),
        "{}",
        stderr(&output)
    );
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(0), "drop: {}", stderr(&output));
    assert!(
        !stderr(&output).contains("cannot run"),
        "{}",
        stderr(&output)
    );
    assert!(!canary.exists(), "the alternate refs command ran");
}

/// The claim's push goes to every `pushurl` of the remote, or else to every `url`, which the check
/// of the first URL does not see, also for a remote git knows by a pushurl alone or by a file under
/// `.git/remotes/`: a remote that would push elsewhere is not decided, and nothing is pushed. A
/// protocol the repository's own configuration allows, such as `ext::`, whose URL runs a command,
/// is refused too.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_claim_refuses_a_push_that_goes_elsewhere() {
    for case in [
        "pushurl",
        "second-url",
        "protocol",
        "pushurl-only",
        "remotes-file",
    ] {
        let (checkout, remote, origin) = claim_fixture(&format!("branch-claim-{case}"));
        let elsewhere = remote.root().join("elsewhere.git");
        let elsewhere = elsewhere.to_str().expect("a UTF-8 path");
        support::git_in(
            remote.root(),
            &["init", "-q", "--bare", "-b", "main", elsewhere],
        );
        match case {
            "pushurl" => {
                checkout.git(&["config", "remote.origin.pushurl", elsewhere]);
            }
            "second-url" => {
                checkout.git(&["config", "--add", "remote.origin.url", elsewhere]);
            }
            "protocol" => {
                // Allowed alone, `ext::` would let a URL the configuration names later run a
                // command; the push and the fetch take no protocol from the repository.
                checkout.git(&["config", "protocol.ext.allow", "always"]);
            }
            _ => {
                // A remote git knows by no url: by a pushurl alone, or by a file under
                // `.git/remotes/`, whose name the fetch reads as a path, a clone of origin.
                support::git_in(checkout.root(), &["clone", "-q", "--bare", &origin, "foo"]);
                if case == "pushurl-only" {
                    checkout.git(&["config", "remote.foo.pushurl", elsewhere]);
                } else {
                    let remotes = checkout.root().join(".git/remotes");
                    std::fs::create_dir_all(&remotes).expect("the directory is created");
                    std::fs::write(remotes.join("foo"), format!("URL: foo\nURL: {elsewhere}\n"))
                        .expect("the remote is written");
                }
            }
        }
        let target = if case.ends_with("-only") || case == "remotes-file" {
            "foo"
        } else {
            "origin"
        };
        let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", target]);
        assert_eq!(code(&output), Some(2), "{case}: {}", stderr(&output));
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with("[branch/claim:transport]"),
            "{case}: {}",
            stderr(&output)
        );
        assert_eq!(remote_branch(&origin, "ticket/s/01-first"), None, "{case}");
        assert_eq!(
            remote_branch(elsewhere, "ticket/s/01-first"),
            None,
            "{case}"
        );
    }
}

/// A `pushInsteadOf` of the user's global configuration sends the claim's push elsewhere than the
/// fetch went: for a remote of the configuration, and for a URL in place of one, whose prefix may
/// be empty, which git matches with every URL, or hold a space. Each is not decided, and nothing
/// is pushed.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_claim_refuses_a_push_a_global_rewrite_redirects() {
    for case in ["named", "prefix", "empty", "spaced"] {
        let (checkout, remote, origin) = claim_fixture(&format!("branch-claim-push-{case}"));
        let elsewhere = remote.root().join(if case == "spaced" {
            "else where"
        } else {
            "elsewhere"
        });
        std::fs::create_dir_all(&elsewhere).expect("the directory is created");
        let home = remote.root().join("home");
        std::fs::create_dir_all(&home).expect("the home is created");
        let elsewhere = config_quoted(elsewhere.to_str().expect("a UTF-8 path"));
        let quoted = config_quoted(&origin);
        let config = match case {
            "named" | "prefix" => {
                format!("[url \"{elsewhere}/\"]\n\tpushInsteadOf = \"{quoted}\"\n")
            }
            "empty" => format!("[url \"{elsewhere}\"]\n\tpushInsteadOf =\n"),
            _ => format!("[url \"{elsewhere}/x\"]\n\tpushInsteadOf = \"{quoted}\"\n"),
        };
        std::fs::write(home.join(".gitconfig"), config).expect("the configuration is written");
        let target = if case == "named" {
            "origin"
        } else {
            origin.as_str()
        };
        let output = checkout.nuc_with(
            &[("HOME", home.to_str().expect("a UTF-8 path"))],
            &["branch", "claim", "docs/plan/s/01-first.md", target],
        );
        assert_eq!(code(&output), Some(2), "{case}: {}", stderr(&output));
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with("[branch/claim:transport]"),
            "{case}: {}",
            stderr(&output)
        );
        assert_eq!(remote_branch(&origin, "ticket/s/01-first"), None, "{case}");
    }
}

/// The claim pushes the ticket's branch and nothing else: no tag `push.followTags` would add.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_claim_pushes_the_branch_alone() {
    let (checkout, _remote, origin) = claim_fixture("branch-claim-follow-tags");
    checkout.git(&["tag", "-a", "-m", "a tag", "v9", "main"]);
    checkout.git(&["config", "push.followTags", "true"]);
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let refs = support::git_in(
        std::path::Path::new(&origin),
        &["for-each-ref", "--format=%(refname)"],
    );
    assert_eq!(
        String::from_utf8_lossy(&refs.stdout),
        "refs/heads/main\nrefs/heads/ticket/s/01-first\n"
    );
}

/// A fetch would first fetch the bundles a `fetch.bundleURI` of the repository's own configuration
/// names, from a URL the remote's check never saw; `nuc branch claim` fetches none.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_claim_fetches_no_bundle() {
    let (checkout, remote, _origin) = claim_fixture("branch-claim-bundle");
    let bundle = remote.root().join("main.bundle");
    let bundle = bundle.to_str().expect("a UTF-8 path");
    checkout.git(&["bundle", "create", "-q", bundle, "main"]);
    checkout.git(&["config", "fetch.bundleURI", bundle]);
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let bundles = checkout.git(&["for-each-ref", "refs/bundles/"]);
    assert_eq!(
        String::from_utf8_lossy(&bundles.stdout),
        "",
        "a bundle was fetched"
    );
}

/// The claim script takes a URL in place of a remote's name, and so does `nuc branch claim`: it
/// fetches the remote's `main` from it and pushes the claim there.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_claim_claims_on_a_remote_named_by_its_url() {
    let (checkout, _remote, origin) = claim_fixture("branch-claim-url");
    let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", &origin]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "ticket/s/01-first\n");
    assert!(remote_branch(&origin, "ticket/s/01-first").is_some());
}

/// A remote named by its URL, which a `url.<base>.insteadOf` of the user's global configuration
/// rewrites to another, is refused before the fetch: the transport would go where no check looked.
/// The repository's own configuration names none, which the refusal of its own keys would catch.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_claim_refuses_a_url_a_global_rewrite_redirects() {
    let (checkout, remote, origin) = claim_fixture("branch-claim-rewrite");
    let decoy = remote.root().join("decoy.git");
    let decoy = decoy.to_str().expect("a UTF-8 path");
    support::git_in(
        remote.root(),
        &["init", "-q", "--bare", "-b", "main", decoy],
    );
    let home = remote.root().join("home");
    std::fs::create_dir_all(&home).expect("the home is created");
    std::fs::write(
        home.join(".gitconfig"),
        format!(
            "[url \"{}\"]\n\tinsteadOf = \"{}\"\n",
            config_quoted(&origin),
            config_quoted(decoy)
        ),
    )
    .expect("the global configuration is written");
    let home = home.to_str().expect("a UTF-8 path");
    let output = checkout.nuc_with(
        &[("HOME", home)],
        &["branch", "claim", "docs/plan/s/01-first.md", decoy],
    );
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[branch/claim:transport]"),
        "{}",
        stderr(&output)
    );
    assert!(stderr(&output).contains("insteadOf"), "{}", stderr(&output));
    assert_eq!(remote_branch(&origin, "ticket/s/01-first"), None);
}

/// A fetch and a merge would start `git maintenance run --auto`, which runs each task the
/// configuration enables; a commit-graph task forced to run on every maintenance shows whether one
/// started. No subcommand of `nuc branch` starts one.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_commands_start_no_maintenance() {
    let merged = support::branch::Merged::new("branch-maintenance-drop", support::branch::RELEASE);
    let diverged =
        support::branch::Diverged::new("branch-maintenance-ready", support::branch::RELEASE, false);
    hand_off(&diverged.checkout);
    let (claimable, _remote, _origin) = claim_fixture("branch-maintenance-claim");
    for (fixture, args) in [
        (&merged.checkout, &["branch", "drop"][..]),
        (&diverged.checkout, &["branch", "ready"]),
        (
            &claimable,
            &["branch", "claim", "docs/plan/s/01-first.md", "origin"],
        ),
    ] {
        // The fixture turns maintenance off in each repository; the test turns it back on.
        for (key, value) in [
            ("maintenance.auto", "true"),
            ("maintenance.commit-graph.enabled", "true"),
            ("maintenance.commit-graph.auto", "-1"),
            ("maintenance.autoDetach", "false"),
        ] {
            fixture.git(&["config", key, value]);
        }
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(0), "{args:?}: {}", stderr(&output));
        let info = fixture.root().join(".git/objects/info");
        for graph in ["commit-graph", "commit-graphs"] {
            assert!(
                !info.join(graph).exists(),
                "{args:?}: a maintenance wrote {graph}"
            );
        }
    }
}

/// The clone's own configuration names a command of the push's transport, or sets its route or
/// trust: the claim is not decided, names the key, and runs nothing; no branch reaches the remote.
/// A receive pack runs on the push alone, so its canary shows that the refusal holds before the
/// push too; an SSH command and a credential helper do not run over `file`, so the exit and the key
/// decide those.
/// Verifies: SEC-git-transport-on-users-route
#[test]
fn branch_claim_refuses_a_push_the_repository_directs() {
    for key in [
        "core.sshCommand",
        "credential.helper",
        "remote.origin.receivepack",
        "remote.origin.proxy",
        "http.sslVerify",
    ] {
        let (checkout, remote, origin) = claim_fixture("branch-claim-directed");
        let canary = remote.root().join("canary-ran");
        let script = remote.root().join("canary.sh");
        std::fs::write(
            &script,
            format!("#!/bin/sh\necho \"$0 $*\" >> '{}'\n", canary.display()),
        )
        .expect("the canary script is written");
        let run = format!("sh '{}'", script.display());
        let value = match key {
            "credential.helper" => format!("!{run}"),
            "remote.origin.proxy" => "http://127.0.0.1:9".to_owned(),
            "http.sslVerify" => "false".to_owned(),
            _ => run,
        };
        checkout.git(&["config", key, &value]);
        let output = checkout.nuc(&["branch", "claim", "docs/plan/s/01-first.md", "origin"]);
        assert_eq!(code(&output), Some(2), "{key}: {}", stderr(&output));
        let message = stderr(&output);
        assert!(
            message.trim_end().ends_with("[branch/claim:transport]"),
            "{key}: {message}"
        );
        assert!(
            message.contains(&key.to_ascii_lowercase()),
            "{key}: {message}"
        );
        assert_eq!(
            remote_branch(&origin, "ticket/s/01-first"),
            None,
            "{key}: pushed"
        );
        assert!(!canary.exists(), "{key}: the transport's command ran");
    }
}

/// A canary script outside the checkout of a diverged fixture, and the canary's path.
fn ready_canary(diverged: &support::branch::Diverged) -> (String, std::path::PathBuf) {
    let canary = diverged.remote.root().join("canary-ran");
    let script = diverged.remote.root().join("canary.sh");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\necho \"$0 $*\" >> '{}'\nexit 1\n",
            canary.display()
        ),
    )
    .expect("the canary script is written");
    (format!("sh '{}'", script.display()), canary)
}

/// `nuc branch ready` rebases the branch onto `origin/main` and names the push. The ADR index both
/// sides added a row to merges through `nuc`'s own driver: the driver's file under `.githooks/`,
/// which the configuration names, writes a canary and is not run.
/// Verifies: API-command-line-explains-clauses SEC-branch-driver-and-identity
#[test]
fn branch_ready_rebases_and_merges_the_index_through_nuc() {
    let diverged = support::branch::Diverged::new("branch-ready", support::branch::RELEASE, false);
    let (run, canary) = ready_canary(&diverged);
    diverged.checkout.write(
        ".githooks/merge-adr-index",
        &format!("#!/bin/sh\n{run} \"$@\"\n"),
    );
    #[cfg(unix)]
    support::write_script(
        &diverged.checkout.root().join(".githooks/merge-adr-index"),
        &format!("#!/bin/sh\n{run} \"$@\"\n"),
    );
    diverged.checkout.commit("the driver");
    hand_off(&diverged.checkout);
    let output = diverged.checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "ready-for-main: feat/work is rebased onto origin/main.\n\
         ready-for-main: ready. Next, on instruction: review the rebased branch at its head \
         (CONTRIBUTING.md, Integration branches, step 5), then git push -u origin feat/work, then \
         mark the pull request ready for review on the host.\n"
    );
    let index = std::fs::read_to_string(diverged.checkout.root().join("docs/adr/README.md"))
        .expect("the index is readable");
    for row in ["first", "second", "work"] {
        assert!(index.contains(&format!("| [{row}]({row}.md) |")), "{index}");
    }
    assert!(!canary.exists(), "the driver of the configuration ran");
    let merges = diverged
        .checkout
        .git(&["rev-list", "--merges", "origin/main..HEAD"])
        .stdout;
    assert!(merges.is_empty(), "the take-up is a rebase");
}

/// Where the configuration names the command of `nuc` as the ADR index's driver, as the template
/// sets it once it ships no shim, `nuc branch ready` rebases the branch through its own driver
/// with every row kept: a `nuc` on the `PATH`, which writes a canary, does not run.
/// Verifies: SEC-branch-driver-and-identity API-index-driver-is-nuc
#[cfg(unix)]
#[test]
fn branch_ready_merges_the_index_through_nuc_where_the_configuration_names_nuc() {
    let diverged =
        support::branch::Diverged::new("branch-ready-nuc-driver", support::branch::RELEASE, false);
    let (run, canary) = ready_canary(&diverged);
    let bin = diverged.remote.root().join("bin");
    std::fs::create_dir_all(&bin).expect("created");
    support::write_script(&bin.join("nuc"), &format!("#!/bin/sh\n{run} \"$@\"\n"));
    diverged.checkout.git(&[
        "config",
        "merge.adr-index.driver",
        support::branch::NUC_DRIVER,
    ]);
    hand_off(&diverged.checkout);
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output = diverged
        .checkout
        .nuc_with(&[("PATH", &path)], &["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let index = std::fs::read_to_string(diverged.checkout.root().join("docs/adr/README.md"))
        .expect("the index is readable");
    for row in ["first", "second", "work"] {
        assert!(index.contains(&format!("| [{row}]({row}.md) |")), "{index}");
    }
    assert!(!canary.exists(), "the nuc on the PATH ran");
}

/// A path both sides changed under another merge driver is refused before the rebase; nothing
/// moves and the driver does not run.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_ready_refuses_another_merge_driver() {
    let diverged =
        support::branch::Diverged::new("branch-ready-driver", support::branch::RELEASE, true);
    let (run, canary) = ready_canary(&diverged);
    // The attribute stands in the working tree's info file, read on every side.
    diverged
        .checkout
        .write(".git/info/attributes", "note.md merge=custom\n");
    diverged
        .checkout
        .git(&["config", "merge.custom.driver", &format!("{run} %O %A %B")]);
    hand_off(&diverged.checkout);
    let head = diverged.checkout.git(&["rev-parse", "HEAD"]).stdout;
    let output = diverged.checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[branch/ready:driver]"),
        "{}",
        stderr(&output)
    );
    assert!(stderr(&output).contains("note.md"), "{}", stderr(&output));
    assert_eq!(diverged.checkout.git(&["rev-parse", "HEAD"]).stdout, head);
    assert_eq!(diverged.head().as_deref(), Some("feat/work"));
    assert!(!canary.exists(), "the driver ran");
}

/// A rebase that conflicts stops as the script's does: exit 1, the rebase in progress.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_ready_stops_on_a_conflict_with_the_rebase_in_progress() {
    let diverged =
        support::branch::Diverged::new("branch-ready-conflict", support::branch::RELEASE, true);
    hand_off(&diverged.checkout);
    let output = diverged.checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("ready-for-main: refused — the rebase onto origin/main stopped"),
        "{}",
        stderr(&output)
    );
    assert!(
        diverged.checkout.root().join(".git/rebase-merge").is_dir(),
        "the rebase is not in progress"
    );
    let output = diverged.checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(1));
    assert!(
        stderr(&output).contains("a rebase is in progress"),
        "{}",
        stderr(&output)
    );
}

/// A hook a rebase would run is not run.
/// Verifies: API-command-line-explains-clauses G-10
#[cfg(unix)]
#[test]
fn branch_ready_runs_no_hook() {
    let diverged =
        support::branch::Diverged::new("branch-ready-hooks", support::branch::RELEASE, false);
    let (run, canary) = ready_canary(&diverged);
    for hook in [
        "pre-rebase",
        "post-rewrite",
        "post-checkout",
        "reference-transaction",
        "prepare-commit-msg",
        "commit-msg",
        "post-commit",
    ] {
        let path = diverged.checkout.root().join(".git/hooks").join(hook);
        support::write_script(&path, &format!("#!/bin/sh\n{run} {hook}\n"));
    }
    hand_off(&diverged.checkout);
    let output = diverged.checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        !canary.exists(),
        "a hook ran: {}",
        std::fs::read_to_string(&canary).unwrap_or_default()
    );
}

/// An active filter on a path the rebase writes, a signer of the repository's own configuration,
/// and a release before the floor are each refused before the rebase.
/// Verifies: API-command-line-explains-clauses SEC-branch-driver-and-identity
#[test]
fn branch_ready_refuses_a_filter_a_signer_and_an_earlier_release() {
    for case in ["filter", "sign", "release"] {
        let readme = if case == "release" {
            "# Fixture\n\n- **Template release:** v0.15.1\n"
        } else {
            support::branch::RELEASE
        };
        let diverged =
            support::branch::Diverged::new(&format!("branch-ready-{case}"), readme, false);
        hand_off(&diverged.checkout);
        let (run, canary) = ready_canary(&diverged);
        match case {
            "filter" => {
                diverged
                    .checkout
                    .write(".git/info/attributes", "docs/adr/README.md filter=canary\n");
                for key in ["clean", "smudge", "process"] {
                    diverged
                        .checkout
                        .git(&["config", &format!("filter.canary.{key}"), &run]);
                }
            }
            "sign" => {
                diverged.checkout.git(&["config", "gpg.program", &run]);
                diverged.checkout.git(&["config", "commit.gpgSign", "true"]);
            }
            _ => {}
        }
        let head = diverged.checkout.git(&["rev-parse", "HEAD"]).stdout;
        let output = diverged.checkout.nuc(&["branch", "ready"]);
        assert_eq!(code(&output), Some(2), "{case}: {}", stderr(&output));
        let reason = if case == "release" { "floor" } else { case };
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with(&format!("[branch/ready:{reason}]")),
            "{case}: {}",
            stderr(&output)
        );
        assert_eq!(
            diverged.checkout.git(&["rev-parse", "HEAD"]).stdout,
            head,
            "{case}"
        );
        assert!(!canary.exists(), "{case}: the canary ran");
    }
}

/// A hook the configuration defines, `hook.<name>.command` on the events a switch, a merge, a
/// rebase, or a ref's change would run it on, which git runs whatever `core.hooksPath` says, is
/// not run by `nuc branch drop` or `nuc branch ready`.
/// Verifies: API-command-line-explains-clauses G-10
#[test]
fn branch_commands_run_no_hook_the_configuration_defines() {
    let events = [
        "post-checkout",
        "post-merge",
        "reference-transaction",
        "pre-rebase",
        "post-rewrite",
        "post-index-change",
        "post-commit",
    ];
    let configure = |fixture: &support::Fixture, run: &str| {
        fixture.git(&["config", "hook.canary.command", run]);
        for event in events {
            fixture.git(&["config", "--add", "hook.canary.event", event]);
        }
    };
    let merged = support::branch::Merged::new("branch-config-hook", support::branch::RELEASE);
    let (run, canary) = branch_canary(&merged);
    configure(&merged.checkout, &run);
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(!canary.exists(), "drop ran a hook of the configuration");
    let diverged =
        support::branch::Diverged::new("branch-ready-config-hook", support::branch::RELEASE, false);
    let (run, canary) = ready_canary(&diverged);
    hand_off(&diverged.checkout);
    configure(&diverged.checkout, &run);
    let output = diverged.checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(!canary.exists(), "ready ran a hook of the configuration");
}

/// A merge driver `merge.default` names for every path without a `merge` attribute, and one the
/// attributes name for a path `origin/main` renamed, are refused before the rebase.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_ready_refuses_a_default_driver_and_one_on_a_renamed_path() {
    for case in ["default", "renamed"] {
        // The note both sides change carries no merge attribute, which `merge.default` covers.
        let diverged = support::branch::Diverged::new(
            &format!("branch-ready-{case}"),
            support::branch::RELEASE,
            case == "default",
        );
        let (run, canary) = ready_canary(&diverged);
        let checkout = &diverged.checkout;
        if case == "renamed" {
            // origin/main renames the note and changes it; the branch changes the note.
            checkout.git(&["switch", "-q", "main"]);
            checkout.git(&["mv", "note.md", "moved.md"]);
            checkout.write("moved.md", "note\nmoved\n");
            checkout.write(
                ".gitattributes",
                "docs/adr/README.md merge=adr-index\nmoved.md merge=evil\n",
            );
            checkout.commit("rename");
            support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
            checkout.git(&["switch", "-q", "feat/work"]);
            checkout.write("note.md", "branch note\n");
            checkout.commit("note");
        } else {
            checkout.git(&["config", "merge.default", "evil"]);
        }
        checkout.git(&["config", "merge.evil.driver", &format!("{run} %O %A %B")]);
        hand_off(checkout);
        let output = checkout.nuc(&["branch", "ready"]);
        assert_eq!(code(&output), Some(2), "{case}: {}", stderr(&output));
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with("[branch/ready:driver]"),
            "{case}: {}",
            stderr(&output)
        );
        assert_eq!(diverged.head().as_deref(), Some("feat/work"), "{case}");
        assert!(!canary.exists(), "{case}: the driver ran");
    }
}

/// Where the branch and `origin/main` both change attributes, the rebase merges by those of
/// `origin/main` alone, never by a mix of both sides. Here `origin/main` names a driver for a path
/// a deeper `.gitattributes` overrides, and the branch deletes that file: only a mix of both would
/// name the driver.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_ready_merges_by_the_attributes_of_origin_main_alone() {
    let checkout = Fixture::project(
        "branch-ready-mixed",
        support::branch::NO_RULES,
        support::branch::RELEASE,
    );
    checkout
        .write(".gitattributes", "# root\n")
        .write("sub/.gitattributes", "x merge=text\n")
        .write("sub/x", "x\n")
        .commit("main");
    let remote = Fixture::new("branch-ready-mixed-remote");
    let origin = remote.root().join("origin.git");
    let origin = origin.to_str().expect("a UTF-8 path");
    support::git_in(
        remote.root(),
        &["init", "-q", "--bare", "-b", "main", origin],
    );
    checkout.git(&["remote", "add", "origin", origin]);
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "-c", "feat/work"]);
    checkout.git(&["rm", "-q", "sub/.gitattributes"]);
    checkout.git(&["commit", "-q", "-m", "drop the override"]);
    checkout.write("sub/x", "x\nbranch\n").commit("change x");
    checkout.git(&["switch", "-q", "main"]);
    checkout
        .write(".gitattributes", "sub/x merge=evil\n")
        .write("sub/x", "main\nx\n")
        .commit("name a driver");
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "feat/work"]);
    let canary = remote.root().join("canary-ran");
    checkout.git(&[
        "config",
        "merge.evil.driver",
        &format!("echo ran > '{}'; false", canary.display()),
    ]);
    checkout.git(&["config", "user.name", "Fixture"]);
    checkout.git(&["config", "user.email", "fixture@example.invalid"]);
    hand_off(&checkout);
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(!canary.exists(), "the driver ran");
}

/// git reads an attributes file the index does not carry as it stands where the index has none,
/// or in its place. `nuc branch ready` has the rebase read every attribute from `origin/main`
/// alone, so the file names no driver there. Only `origin/main` changes attributes, a macro that
/// names a driver, and the file applies it to a path both sides change. The file is ignored where
/// the index has none, marked unchanged or outside the sparse checkout where it has one, or
/// tracked under another spelling, which a file system that ignores case reads as
/// `.gitattributes`.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_ready_reads_no_attributes_file_the_index_lacks() {
    for case in ["ignored", "unchanged", "sparse", "spelled"] {
        let checkout = Fixture::project(
            &format!("branch-ready-stray-{case}"),
            support::branch::NO_RULES,
            support::branch::RELEASE,
        );
        checkout.write("sub/x", "x\n");
        let (stray, tracked) = match case {
            "unchanged" | "sparse" => ("sub/.gitattributes", true),
            "spelled" => ("sub/.GitAttributes", true),
            _ => ("sub/.gitattributes", false),
        };
        if tracked {
            checkout.write(
                stray,
                if case == "spelled" {
                    "x m\n"
                } else {
                    "# none\n"
                },
            );
        }
        checkout.commit("main");
        let remote = Fixture::new(&format!("branch-ready-stray-{case}-remote"));
        let origin = remote.root().join("origin.git");
        let origin = origin.to_str().expect("a UTF-8 path");
        support::git_in(
            remote.root(),
            &["init", "-q", "--bare", "-b", "main", origin],
        );
        checkout.git(&["remote", "add", "origin", origin]);
        support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
        checkout.git(&["switch", "-q", "-c", "feat/work"]);
        checkout.write("sub/x", "x\nbranch\n").commit("change x");
        checkout.git(&["switch", "-q", "main"]);
        checkout
            .write(".gitattributes", "[attr]m merge=evil\n")
            .write("sub/x", "main\nx\n")
            .commit("a macro");
        support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
        checkout.git(&["switch", "-q", "feat/work"]);
        match case {
            "unchanged" => {
                checkout.git(&["update-index", "--assume-unchanged", stray]);
            }
            "sparse" => {
                checkout.git(&["update-index", "--skip-worktree", stray]);
            }
            _ => {}
        }
        if case != "spelled" {
            checkout.write(stray, "x m\n");
        }
        if case == "ignored" {
            let exclude = checkout.root().join(".git/info/exclude");
            let mut excluded = std::fs::read_to_string(&exclude).unwrap_or_default();
            excluded.push_str("sub/.gitattributes\n");
            std::fs::write(&exclude, excluded).expect("written");
        }
        let canary = remote.root().join("canary-ran");
        checkout.git(&[
            "config",
            "merge.evil.driver",
            &format!("echo ran > '{}'; false", canary.display()),
        ]);
        checkout.git(&["config", "user.name", "Fixture"]);
        checkout.git(&["config", "user.email", "fixture@example.invalid"]);
        hand_off(&checkout);
        let output = checkout.nuc(&["branch", "ready"]);
        assert_eq!(code(&output), Some(0), "{case}: {}", stderr(&output));
        assert!(
            stdout(&output).contains("feat/work is rebased onto origin/main"),
            "{case}: {}",
            stdout(&output)
        );
        assert!(!canary.exists(), "{case}: the driver ran");
    }
}

/// A file the branch adds in a directory `origin/main` renamed stays where the branch put it: the
/// rebase follows no directory rename, which would write it at a path no check asks. Here the
/// attributes of `origin/main` name a filter for the path the rename would move it to.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_ready_follows_no_directory_rename() {
    let checkout = Fixture::project(
        "branch-ready-renamed-dir",
        support::branch::NO_RULES,
        support::branch::RELEASE,
    );
    checkout
        .write("a/f", "f\n")
        .write("a/sub/f", "f\n")
        .commit("main");
    let remote = Fixture::new("branch-ready-renamed-dir-remote");
    let origin = remote.root().join("origin.git");
    let origin = origin.to_str().expect("a UTF-8 path");
    support::git_in(
        remote.root(),
        &["init", "-q", "--bare", "-b", "main", origin],
    );
    checkout.git(&["remote", "add", "origin", origin]);
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "-c", "feat/work"]);
    checkout.write("a/sub/new", "new\n").commit("add new");
    checkout.git(&["switch", "-q", "main"]);
    checkout.git(&["mv", "a", "c"]);
    checkout
        .write(".gitattributes", "c/sub/new filter=canary\n")
        .commit("rename a");
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "feat/work"]);
    let canary = remote.root().join("canary-ran");
    let run = format!("sh -c 'echo ran >> \"{}\"; cat'", canary.display());
    for key in ["clean", "smudge"] {
        checkout.git(&["config", &format!("filter.canary.{key}"), &run]);
    }
    checkout.git(&["config", "user.name", "Fixture"]);
    checkout.git(&["config", "user.email", "fixture@example.invalid"]);
    hand_off(&checkout);
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        checkout.root().join("a/sub/new").is_file(),
        "the file moved"
    );
    assert!(!canary.exists(), "the filter ran");
}

/// A conflict between a file and a directory has merge-ort move a side to a path of its own
/// making, which no tree holds and no check asks. The attributes of `origin/main` name a filter for
/// it, and the rebase stops on the conflict without running the filter: every filter driver is
/// emptied for the step.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_ready_runs_no_filter_on_a_path_of_a_conflict() {
    let checkout = Fixture::project(
        "branch-ready-conflict-path",
        support::branch::NO_RULES,
        support::branch::RELEASE,
    );
    checkout.write("f", "f\n").commit("main");
    let remote = Fixture::new("branch-ready-conflict-path-remote");
    let origin = remote.root().join("origin.git");
    let origin = origin.to_str().expect("a UTF-8 path");
    support::git_in(
        remote.root(),
        &["init", "-q", "--bare", "-b", "main", origin],
    );
    checkout.git(&["remote", "add", "origin", origin]);
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "-c", "feat/work"]);
    checkout.write("d", "d\n").commit("add d");
    checkout.git(&["switch", "-q", "main"]);
    checkout
        .write(".gitattributes", "d~* filter=canary\n")
        .write("d/x", "x\n")
        .commit("add d/x");
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "feat/work"]);
    let canary = remote.root().join("canary-ran");
    let run = format!("sh -c 'echo ran >> \"{}\"; cat'", canary.display());
    for key in ["clean", "smudge"] {
        checkout.git(&["config", &format!("filter.canary.{key}"), &run]);
    }
    checkout.git(&["config", "user.name", "Fixture"]);
    checkout.git(&["config", "user.email", "fixture@example.invalid"]);
    hand_off(&checkout);
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("the rebase onto origin/main stopped"),
        "{}",
        stderr(&output)
    );
    assert!(!canary.exists(), "the filter ran");
}

/// An active filter on a path only the rebase writes is refused before it: one whose attribute
/// only `origin/main` brings, also where its driver only smudges, and one a commit of the branch
/// adds and a later one deletes.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_ready_refuses_a_filter_on_a_path_only_the_rebase_writes() {
    for case in ["brought", "smudged", "between"] {
        let diverged = support::branch::Diverged::new(
            &format!("branch-ready-{case}"),
            support::branch::RELEASE,
            false,
        );
        let (run, canary) = ready_canary(&diverged);
        let checkout = &diverged.checkout;
        if case != "between" {
            checkout.git(&["switch", "-q", "main"]);
            checkout.write(
                ".gitattributes",
                "docs/adr/README.md merge=adr-index\n*.bin filter=canary\n",
            );
            checkout.write("data.bin", "data\n");
            checkout.commit("data");
            support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
            checkout.git(&["switch", "-q", "feat/work"]);
        } else {
            checkout.write(".git/info/attributes", "*.bin filter=canary\n");
            checkout.write("data.bin", "data\n");
            checkout.commit("add data");
            checkout.git(&["rm", "-q", "data.bin"]);
            checkout.git(&["commit", "-q", "-m", "drop data"]);
        }
        let keys: &[&str] = if case == "smudged" {
            &["smudge"]
        } else {
            &["clean", "smudge", "process"]
        };
        hand_off(checkout);
        for key in keys {
            checkout.git(&["config", &format!("filter.canary.{key}"), &run]);
        }
        let head = checkout.git(&["rev-parse", "HEAD"]).stdout;
        let output = checkout.nuc(&["branch", "ready"]);
        assert_eq!(code(&output), Some(2), "{case}: {}", stderr(&output));
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with("[branch/ready:filter]"),
            "{case}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("data.bin"),
            "{case}: {}",
            stderr(&output)
        );
        assert_eq!(checkout.git(&["rev-parse", "HEAD"]).stdout, head, "{case}");
        assert!(!canary.exists(), "{case}: the filter ran");
    }
}

/// Without a committer git knows under the caller's configuration, the rebase is refused before
/// it starts, rather than stopping in its middle. The message names the variables of the caller git
/// read under, and says that `nuc` takes no identity variable of the environment.
/// Verifies: API-command-line-explains-clauses
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_ready_refuses_without_a_committer() {
    let diverged =
        support::branch::Diverged::new("branch-ready-ident", support::branch::RELEASE, false);
    let checkout = &diverged.checkout;
    checkout.git(&["config", "--unset", "user.email"]);
    checkout.git(&["config", "user.useConfigOnly", "true"]);
    let head = diverged.head();
    hand_off(checkout);
    let empty = checkout.root().join(".git/system-empty");
    std::fs::write(&empty, system_include()).expect("the system file is written");
    let output = checkout.nuc_with(
        &[
            ("GIT_CONFIG_SYSTEM", empty.to_str().expect("a UTF-8 path")),
            ("GIT_COMMITTER_EMAIL", "env@example.invalid"),
        ],
        &["branch", "ready"],
    );
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("under GIT_CONFIG_SYSTEM of the environment")
            && stderr(&output).contains("no GIT_AUTHOR_* or GIT_COMMITTER_*"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[branch/ready:identity]"),
        "{}",
        stderr(&output)
    );
    assert!(
        !checkout.root().join(".git/rebase-merge").exists(),
        "a rebase started"
    );
    assert_eq!(diverged.head(), head, "HEAD moved");
}

/// A system file under `.git/` that gives the identity, with the repository's own configuration
/// naming none and setting `user.useConfigOnly`: the variable that names it, for `nuc`.
fn identity_by_system_file(checkout: &Fixture) -> String {
    for key in ["user.name", "user.email"] {
        // The key may be set or not; the fixture's git fails on an unset one it lacks.
        let _ = support::cleared(&mut std::process::Command::new("git"))
            .arg("-C")
            .arg(checkout.root())
            .args(["config", "--unset", key])
            .output();
    }
    checkout.git(&["config", "user.useConfigOnly", "true"]);
    let system = checkout.root().join(".git/system-identity");
    std::fs::write(
        &system,
        format!(
            "{}[user]\n\tname = System Person\n\temail = system@example.invalid\n",
            system_include()
        ),
    )
    .expect("the system file is written");
    system.to_str().expect("a UTF-8 path").to_owned()
}

/// An include of the host's own system configuration, where it has one, so that a file
/// `GIT_CONFIG_SYSTEM` names takes away none of its drivers, such as the `filter.lfs` of a CI
/// runner, which `nuc branch ready` would refuse as `[branch/ready:environment]`.
fn system_include() -> String {
    let output = support::cleared(&mut std::process::Command::new("git"))
        .args(["config", "--system", "--show-origin", "--list", "-z"])
        .output()
        .expect("git runs");
    let text = String::from_utf8_lossy(&output.stdout);
    text.split('\0')
        .find_map(|field| field.strip_prefix("file:"))
        .map(|path| format!("[include]\n\tpath = \"{}\"\n", config_quoted(path)))
        .unwrap_or_default()
}

/// Where the identity comes only from the file `GIT_CONFIG_SYSTEM` names, the claim writes its
/// commit with that author and committer, and the rebase of `nuc branch ready` takes that committer
/// and keeps each commit's author.
/// Verifies: SEC-branch-driver-and-identity
#[test]
fn branch_claim_and_ready_take_the_identity_of_the_caller_s_configuration() {
    let (checkout, _remote, origin) = claim_fixture("branch-claim-system-identity");
    let system = identity_by_system_file(&checkout);
    let output = checkout.nuc_with(
        &[("GIT_CONFIG_SYSTEM", &system)],
        &["branch", "claim", "docs/plan/s/01-first.md", "origin"],
    );
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let claim = remote_branch(&origin, "ticket/s/01-first").expect("the claim is pushed");
    let who = support::git_in(
        std::path::Path::new(&origin),
        &["log", "-1", "--format=%an <%ae>|%cn <%ce>", &claim],
    );
    assert_eq!(
        String::from_utf8_lossy(&who.stdout).trim(),
        "System Person <system@example.invalid>|System Person <system@example.invalid>"
    );

    let diverged = support::branch::Diverged::new(
        "branch-ready-system-identity",
        support::branch::RELEASE,
        false,
    );
    let checkout = &diverged.checkout;
    let author = |rev: &str| {
        String::from_utf8_lossy(
            &checkout
                .git(&["log", "-1", "--format=%an <%ae>", rev])
                .stdout,
        )
        .trim()
        .to_owned()
    };
    let before = author("HEAD");
    let system = identity_by_system_file(checkout);
    hand_off(checkout);
    let output = checkout.nuc_with(&[("GIT_CONFIG_SYSTEM", &system)], &["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(author("HEAD~1"), before);
    let committer = checkout.git(&["log", "-1", "--format=%cn <%ce>", "HEAD~1"]);
    assert_eq!(
        String::from_utf8_lossy(&committer.stdout).trim(),
        "System Person <system@example.invalid>"
    );
}

/// The last line names the host's step that marks the pull request ready, as the readiness script
/// words it, on v0.16.0 and on a tree that says `unreleased`. Each line is the one the template's
/// `scripts/ready-for-main.sh` of the last runner prints on the same fixture.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_ready_names_the_host_s_step() {
    for release in ["v0.19.0", "unreleased"] {
        let readme = format!("# Fixture\n\n- **Template release:** {release}\n");
        let diverged =
            support::branch::Diverged::new(&format!("branch-ready-step-{release}"), &readme, false);
        hand_off(&diverged.checkout);
        let output = diverged.checkout.nuc(&["branch", "ready"]);
        assert_eq!(code(&output), Some(0), "{release}: {}", stderr(&output));
        assert_eq!(
            stdout(&output),
            "ready-for-main: feat/work is rebased onto origin/main.\n\
             ready-for-main: ready. Next, on instruction: review the rebased branch at its head \
             (CONTRIBUTING.md, Integration branches, step 5), then git push -u origin feat/work, \
             then mark the pull request ready for review on the host.\n",
            "{release}"
        );
    }
}

/// The empty hand-off commit at the head of the checkout, its Measures line in the form of
/// review/handoff.md, which the readiness script asks for.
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

/// On a tree that says `unreleased`, a branch whose head is no hand-off commit is
/// refused and stays where it was; with the hand-off, the rebase keeps it at the head even where
/// the clone sets `rebase.backend=apply`, whose rebase stops at an empty commit.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_ready_from_v0_14_4_asks_for_the_hand_off_and_keeps_it_on_any_backend() {
    let readme = "# Fixture\n\n- **Template release:** unreleased\n";
    let diverged = support::branch::Diverged::new("branch-ready-hand-off-v0-14-4", readme, false);
    let checkout = &diverged.checkout;
    let head = diverged.head();
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains(
            "ready-for-main: refused — the head of the branch is no hand-off commit; append it as \
             review/after-review.md says (NUC-main-only-via-pr §8)"
        ),
        "{}",
        stderr(&output)
    );
    assert_eq!(diverged.head(), head, "HEAD moved");
    hand_off(checkout);
    checkout.git(&["config", "rebase.backend", "apply"]);
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let subject = checkout.git(&["log", "-1", "--format=%s", "HEAD"]).stdout;
    assert_eq!(subject, b"docs(handoff): the work\n");
    let origin = checkout.git(&["rev-parse", "origin/main"]).stdout;
    assert_eq!(checkout.git(&["rev-parse", "HEAD~2"]).stdout, origin);
}

/// The text of the template's ADR on the hand-off's five sections, with the status given.
fn sections_adr(status: &str) -> String {
    format!(
        "# A hand-off has five sections\n\n- **Status:** {status}\n- **Date:** 2026-12-27\n\n## Context\n"
    )
}

/// The template's ADR on the hand-off's five sections, with the status given, committed at the
/// branch's head before its hand-off.
fn commit_sections_adr(checkout: &Fixture, status: &str) {
    checkout
        .write(nuc::branch::ready::SECTIONS_ADR, &sections_adr(status))
        .commit("the ADR on the sections");
}

/// A diverged checkout whose merge base holds the template's ADR on the five sections with the
/// status given, none for none.
fn sectioned(name: &str, status: Option<&str>) -> support::branch::Diverged {
    let adr = status.map(sections_adr);
    let base: Vec<(&str, &str)> = adr
        .iter()
        .map(|text| (nuc::branch::ready::SECTIONS_ADR, text.as_str()))
        .collect();
    support::branch::Diverged::with_base(name, support::branch::RELEASE, false, &base)
}

/// A hand-off commit at the head whose body holds the headings given, its Measures line under
/// the first.
fn hand_off_with(checkout: &Fixture, headings: &[&str]) {
    let rev = |rev: &str| {
        support::stdout(&checkout.git(&["rev-parse", rev]))
            .trim()
            .to_owned()
    };
    let mut message = "docs(handoff): the work\n\n".to_owned();
    for heading in headings {
        message.push_str(&format!("{heading}\n\nText.\n\n"));
    }
    message.push_str("- Measures: checks 12 s | review rounds 2 | repeats 1 | tokens -\n\n");
    message.push_str(&format!(
        "Reviewed-tree: {}\nReviewed-base: {}",
        rev("HEAD^{tree}"),
        rev("HEAD~1")
    ));
    checkout.git(&["commit", "-q", "--allow-empty", "-m", &message]);
}

/// On a tree whose merge base holds the template's ADR on the five sections accepted, `nuc branch
/// ready` passes a hand-off with the five in their order and a sixth after Review, and refuses one
/// without a section, with two swapped, or with Review twice: exit 2, nothing on the standard
/// output, a line that opens with `nuc:`, names the heading, and ends in the key, `HEAD` unmoved.
/// Verifies: API-ready-judges-base-and-main API-command-line-explains-clauses
#[test]
fn branch_ready_refuses_a_hand_off_without_its_five_sections_in_order() {
    let five = [
        "## Summary",
        "## Related",
        "## Tests",
        "## Doubts",
        "## Review",
    ];
    let cases: [(&str, &[&str], Option<&str>); 5] = [
        ("five", &five, None),
        (
            "sixth",
            &[
                "## Summary",
                "## Related",
                "## Tests",
                "## Doubts",
                "## Review",
                "## Proof",
            ],
            None,
        ),
        (
            "missing",
            &["## Summary", "## Related", "## Tests", "## Review"],
            Some("## Doubts"),
        ),
        (
            "swapped",
            &[
                "## Summary",
                "## Related",
                "## Doubts",
                "## Tests",
                "## Review",
            ],
            Some("## Tests"),
        ),
        (
            "twice",
            &[
                "## Summary",
                "## Related",
                "## Tests",
                "## Doubts",
                "## Review",
                "## Review",
            ],
            Some("## Review"),
        ),
    ];
    for (case, headings, named) in cases {
        let diverged = sectioned(
            &format!("branch-ready-sections-{case}"),
            Some("🟢 accepted"),
        );
        let checkout = &diverged.checkout;
        hand_off_with(checkout, headings);
        let head = checkout.git(&["rev-parse", "HEAD"]).stdout;
        let output = checkout.nuc(&["branch", "ready"]);
        let Some(named) = named else {
            assert_eq!(code(&output), Some(0), "{case}: {}", stderr(&output));
            continue;
        };
        assert_eq!(code(&output), Some(2), "{case}: {}", stderr(&output));
        assert_eq!(stdout(&output), "", "{case}");
        let err = stderr(&output);
        assert!(err.starts_with("nuc:"), "{case}: {err}");
        assert!(err.contains(named), "{case}: {err}");
        assert!(
            err.trim_end().ends_with("[branch/ready:sections]"),
            "{case}: {err}"
        );
        assert_eq!(checkout.git(&["rev-parse", "HEAD"]).stdout, head, "{case}");
        assert_eq!(diverged.head().as_deref(), Some("feat/work"), "{case}");
    }
}

/// Where the merge base holds no ADR on the five sections, or holds it proposed or superseded,
/// `nuc branch ready` decides a hand-off without them as before, and so where only the branch
/// adds the ADR accepted.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn branch_ready_passes_a_hand_off_without_sections_where_the_adr_is_not_accepted() {
    for (case, status, added) in [
        ("absent", None, false),
        ("proposed", Some("🟡 proposed"), false),
        (
            "superseded",
            Some("⚪ superseded by [NUC-x](NUC-x.md)"),
            false,
        ),
        ("added", None, true),
    ] {
        let diverged = sectioned(&format!("branch-ready-sections-off-{case}"), status);
        if added {
            commit_sections_adr(&diverged.checkout, "🟢 accepted");
        }
        hand_off(&diverged.checkout);
        let output = diverged.checkout.nuc(&["branch", "ready"]);
        assert_eq!(code(&output), Some(0), "{case}: {}", stderr(&output));
    }
}

/// A branch cannot turn the check of the sections off by its own change: where the merge base
/// holds the ADR accepted, a branch that flips it to proposed, or deletes it, and hands off in
/// the old form is refused for its sections.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn branch_ready_reads_the_adr_of_the_sections_at_the_merge_base() {
    for case in ["proposed", "deleted"] {
        let diverged = sectioned(
            &format!("branch-ready-sections-base-{case}"),
            Some("🟢 accepted"),
        );
        let checkout = &diverged.checkout;
        if case == "deleted" {
            checkout.git(&["rm", "-q", nuc::branch::ready::SECTIONS_ADR]);
            checkout.git(&["commit", "-q", "-m", "drop the ADR on the sections"]);
        } else {
            commit_sections_adr(checkout, "🟡 proposed");
        }
        hand_off(checkout);
        let output = checkout.nuc(&["branch", "ready"]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{case}: {err}");
        assert!(
            err.trim_end().ends_with("[branch/ready:sections]"),
            "{case}: {err}"
        );
    }
}

/// `nuc explain branch/ready` gives a reason that names the refusal of the sections, while
/// `nuc.toml` knows no such rule.
/// Verifies: API-ready-judges-base-and-main G-6
#[test]
fn branch_ready_is_explained_with_its_sections() {
    let fixture = Fixture::new("contract-explain-branch-ready");
    let output = fixture.nuc(&["explain", "branch/ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.starts_with("branch/ready: "), "{out}");
    assert!(out.contains("sections"), "{out}");
}

/// The `nuc.toml` of the fixtures of the lane: no rule, and `[lanes]` with routine and risky
/// paths.
fn laned_toml() -> String {
    format!(
        "minimum = \"{}\"\nrules = []\n\n[lanes] # the paths of the lanes\nroutine = [\n  \
         \"docs/\",\n]\nrisky = [\".github/\", \"src/core/**\"]\n",
        nuc::config::LANES_SINCE
    )
}

/// A checkout on `feat/work` and its bare remote: `main` holds the `nuc.toml` of the lane, the
/// README of the release, `.github/ci.yml`, `docs/a.md`, `src/x.rs`, and the template's ADR of
/// the lanes with the status given, none for none, pushed to `origin`. The branch's work is made by
/// `work` and committed, then its hand-off with the trailers `Lane:` given.
fn laned(
    name: &str,
    status: Option<&str>,
    work: impl FnOnce(&Fixture),
    lanes: &[&str],
) -> (Fixture, Fixture) {
    laned_with(name, &laned_toml(), status, work, lanes)
}

/// As [`laned`], with the `nuc.toml` given on `main`.
fn laned_with(
    name: &str,
    toml: &str,
    status: Option<&str>,
    work: impl FnOnce(&Fixture),
    lanes: &[&str],
) -> (Fixture, Fixture) {
    laned_on(
        name,
        |c| {
            c.write("nuc.toml", toml);
        },
        status,
        work,
        lanes,
    )
}

/// As [`laned`], with the `nuc.toml` of `main` written by `base`, or none.
fn laned_on(
    name: &str,
    base: impl FnOnce(&Fixture),
    status: Option<&str>,
    work: impl FnOnce(&Fixture),
    lanes: &[&str],
) -> (Fixture, Fixture) {
    let checkout = Fixture::new(name);
    base(&checkout);
    checkout
        .write("README.md", support::branch::RELEASE)
        .write(".github/ci.yml", "ci\n")
        .write("docs/a.md", "a\n")
        .write("src/x.rs", "x\n");
    if let Some(status) = status {
        checkout.write(
            nuc::branch::ready::LANES_ADR,
            &format!(
                "# Changes take three lanes\n\n- **Status:** {status}\n- **Date:** 2026-12-27\n\n\
                 ## Context\n"
            ),
        );
    }
    checkout.commit("main");
    let remote = Fixture::new(&format!("{name}-remote"));
    let origin = remote.root().join("origin.git");
    let origin_path = origin.to_str().expect("a UTF-8 path");
    support::git_in(
        remote.root(),
        &["init", "-q", "--bare", "-b", "main", origin_path],
    );
    checkout.git(&["remote", "add", "origin", origin_path]);
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "-c", "feat/work"]);
    work(&checkout);
    checkout.git(&["add", "-A"]);
    checkout.git(&["commit", "-q", "--allow-empty", "-m", "the work"]);
    let rev = |rev: &str| {
        support::stdout(&checkout.git(&["rev-parse", rev]))
            .trim()
            .to_owned()
    };
    let mut message = format!(
        "docs(handoff): the work\n\n## Proof\n\n- Measures: checks 12 s | review rounds 2 | \
         repeats 1 | tokens -\n\nReviewed-tree: {}\nReviewed-base: {}",
        rev("HEAD^{tree}"),
        rev("HEAD~1")
    );
    for lane in lanes {
        message.push_str(&format!("\nLane: {lane}"));
    }
    checkout.git(&["commit", "-q", "--allow-empty", "-m", &message]);
    (checkout, remote)
}

/// The refusal of the lane: exit 2, nothing on the standard output, a line that opens with
/// `nuc:`, names each word given, and ends in the key, `HEAD` unmoved.
fn assert_lane_refused(checkout: &Fixture, case: &str, words: &[&str]) {
    let head = checkout.git(&["rev-parse", "HEAD"]).stdout;
    let output = checkout.nuc(&["branch", "ready"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{case}: {err}");
    assert_eq!(stdout(&output), "", "{case}");
    assert!(err.starts_with("nuc:"), "{case}: {err}");
    for word in words {
        assert!(err.contains(word), "{case}: {err}");
    }
    assert!(
        err.trim_end().ends_with("[branch/ready:lane]"),
        "{case}: {err}"
    );
    assert_eq!(checkout.git(&["rev-parse", "HEAD"]).stdout, head, "{case}");
}

/// On a tree whose merge base holds the template's ADR of the lanes accepted, a change of a risky
/// path passes with `Lane: risky` and is refused with routine or normal; so are a rename out of a
/// risky path and its deletion with routine, a rename from a normal path into a routine one with
/// routine, and a path outside the routine ones with routine.
/// Verifies: API-ready-judges-base-and-main API-command-line-explains-clauses
#[test]
fn branch_ready_refuses_a_lane_below_its_paths() {
    let accepted = Some("🟢 accepted");
    let (checkout, _remote) = laned(
        "branch-ready-lane-risky",
        accepted,
        |c| {
            c.write(".github/ci.yml", "changed\n");
        },
        &["risky"],
    );
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    type Work = fn(&Fixture);
    let cases: [(&str, Work, &str, &[&str]); 6] = [
        (
            "routine",
            |c| {
                c.write(".github/ci.yml", "changed\n");
            },
            "routine",
            &["routine", "risky", ".github/ci.yml"],
        ),
        (
            "normal",
            |c| {
                c.write("src/core/y.rs", "y\n");
            },
            "normal",
            &["normal", "risky", "src/core/y.rs"],
        ),
        (
            "rename",
            |c| {
                c.git(&["mv", ".github/ci.yml", "docs/ci.yml"]);
            },
            "routine",
            &["risky", ".github/ci.yml"],
        ),
        (
            "rename-out",
            |c| {
                c.git(&["mv", "src/x.rs", "docs/x.rs"]);
            },
            "routine",
            &["routine", "normal", "src/x.rs"],
        ),
        (
            "deletion",
            |c| {
                c.git(&["rm", "-q", ".github/ci.yml"]);
            },
            "routine",
            &["risky", ".github/ci.yml"],
        ),
        (
            "outside",
            |c| {
                c.write("docs/b.md", "b\n").write("src/x.rs", "changed\n");
            },
            "routine",
            &["routine", "normal", "src/x.rs"],
        ),
    ];
    for (case, work, lane, words) in cases {
        let (checkout, _remote) = laned(
            &format!("branch-ready-lane-{case}"),
            accepted,
            work,
            &[lane],
        );
        assert_lane_refused(&checkout, case, words);
    }
}

/// A hand-off without the trailer `Lane:`, with two, or with a value that names no lane is
/// refused where the ADR of the lanes is accepted, and passes where the merge base holds it
/// proposed or not at all.
/// Verifies: API-ready-judges-base-and-main API-command-line-explains-clauses
#[test]
fn branch_ready_asks_for_one_lane_where_the_adr_is_accepted() {
    let docs = |c: &Fixture| {
        c.write("docs/b.md", "b\n");
    };
    let cases: [(&str, &[&str], &str); 3] = [
        ("none", &[], "Lane:"),
        ("two", &["routine", "normal"], "2 Lane: trailers"),
        ("fast", &["fast"], "Lane: fast"),
    ];
    for (case, lanes, words) in cases {
        let (checkout, _remote) = laned(
            &format!("branch-ready-lane-trailer-{case}"),
            Some("🟢 accepted"),
            docs,
            lanes,
        );
        assert_lane_refused(&checkout, case, &[words]);
    }
    for (case, status) in [("absent", None), ("proposed", Some("🟡 proposed"))] {
        let (checkout, _remote) = laned(
            &format!("branch-ready-lane-off-{case}"),
            status,
            |c| {
                c.write(".github/ci.yml", "changed\n");
            },
            &[],
        );
        let output = checkout.nuc(&["branch", "ready"]);
        assert_eq!(code(&output), Some(0), "{case}: {}", stderr(&output));
    }
}

/// A branch cannot lower its own lane: where the merge base holds the ADR of the lanes accepted
/// and its table names `.github/` risky, a branch that changes `.github/ci.yml` with `Lane:
/// routine` is refused though it also drops the path from `risky`, moves it to `routine`, flips
/// the ADR to proposed, or deletes it.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn branch_ready_reads_the_adr_and_the_table_of_the_lanes_at_the_merge_base() {
    let lowered = format!(
        "minimum = \"{}\"\nrules = []\n\n[lanes]\nroutine = [\"docs/\", \".github/\"]\n",
        nuc::config::LANES_SINCE
    );
    type Work = Box<dyn Fn(&Fixture)>;
    let cases: [(&str, Work); 3] = [
        (
            "table",
            Box::new(move |c: &Fixture| {
                c.write(".github/ci.yml", "changed\n")
                    .write("nuc.toml", &lowered);
            }),
        ),
        (
            "proposed",
            Box::new(|c: &Fixture| {
                c.write(".github/ci.yml", "changed\n").write(
                    nuc::branch::ready::LANES_ADR,
                    "# Changes take three lanes\n\n- **Status:** 🟡 proposed\n\n## Context\n",
                );
            }),
        ),
        (
            "deleted",
            Box::new(|c: &Fixture| {
                c.write(".github/ci.yml", "changed\n");
                c.git(&["rm", "-q", nuc::branch::ready::LANES_ADR]);
            }),
        ),
    ];
    for (case, work) in cases {
        let (checkout, _remote) = laned(
            &format!("branch-ready-lane-base-{case}"),
            Some("🟢 accepted"),
            |c| work(c),
            &["routine"],
        );
        assert_lane_refused(&checkout, case, &["risky", ".github/ci.yml"]);
    }
}

/// The table `[lanes]` is the merge base's: where it has none, a branch that adds one passes
/// with normal by the empty table of the base; where the `nuc.toml` there cannot be read, as for
/// an empty string among its paths, the lane is refused naming the merge base, though the
/// branch's own file reads.
/// Verifies: API-ready-judges-base-and-main API-command-line-explains-clauses
#[test]
fn branch_ready_takes_the_table_of_the_merge_base() {
    let plain = format!("minimum = \"{}\"\nrules = []\n", nuc::config::LANES_SINCE);
    let (checkout, _remote) = laned_with(
        "branch-ready-lane-base-added",
        &plain,
        Some("🟢 accepted"),
        |c| {
            c.write("src/core/y.rs", "y\n")
                .write("nuc.toml", &laned_toml());
        },
        &["normal"],
    );
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let empty = format!("{plain}\n[lanes]\nrisky = [\"\"]\n");
    let (checkout, _remote) = laned_with(
        "branch-ready-lane-base-unreadable",
        &empty,
        Some("🟢 accepted"),
        |c| {
            c.write("nuc.toml", &laned_toml());
        },
        &["risky"],
    );
    assert_lane_refused(&checkout, "unreadable", &["merge base", "empty string"]);
    // A merge base without nuc.toml names no paths, so a risky path of the branch's own table
    // passes with normal.
    let (checkout, _remote) = laned_on(
        "branch-ready-lane-base-none",
        |_| {},
        Some("🟢 accepted"),
        |c| {
            c.write("nuc.toml", &laned_toml())
                .write(".github/ci.yml", "changed\n");
        },
        &["normal"],
    );
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "none: {}", stderr(&output));
    // A nuc.toml at the merge base that is no UTF-8 cannot be read.
    let (checkout, _remote) = laned_on(
        "branch-ready-lane-base-bytes",
        |c| {
            std::fs::write(c.root().join("nuc.toml"), b"minimum = \"0.16.0\"\n\xff\n")
                .expect("the bytes are written");
        },
        Some("🟢 accepted"),
        |c| {
            c.write("nuc.toml", &laned_toml());
        },
        &["risky"],
    );
    assert_lane_refused(&checkout, "bytes", &["merge base", "not UTF-8"]);
}

/// The table at the merge base is read for its paths alone: a rule there that this `nuc` does
/// not know, which the branch drops, refuses no lane.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn branch_ready_reads_the_base_table_without_its_rules() {
    let retired = laned_toml().replace("rules = []", "rules = [\"old/retired-rule\"]");
    let (checkout, _remote) = laned_with(
        "branch-ready-lane-base-retired",
        &retired,
        Some("🟢 accepted"),
        |c| {
            c.write("nuc.toml", &laned_toml())
                .write(".github/ci.yml", "changed\n");
        },
        &["risky"],
    );
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

/// What the merge base holds still counts beside `origin/main`: where `main` moves on past the
/// merge base and takes the ADR of the lanes back to proposed, a lane below its paths is still
/// refused.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn branch_ready_reads_the_merge_base_not_origin_main() {
    let (checkout, _remote) = laned(
        "branch-ready-lane-base-moved",
        Some("🟢 accepted"),
        |c| {
            c.write(".github/ci.yml", "changed\n");
        },
        &["routine"],
    );
    checkout.git(&["switch", "-q", "main"]);
    checkout.write(
        nuc::branch::ready::LANES_ADR,
        "# Changes take three lanes\n\n- **Status:** 🟡 proposed\n- **Date:** 2026-12-27\n\n\
         ## Context\n",
    );
    checkout.commit("main moves on");
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "feat/work"]);
    assert_lane_refused(&checkout, "moved", &["routine", "risky", ".github/ci.yml"]);
}

/// `main` moves on past the branch's merge base with the files given, pushed to `origin`, and the
/// checkout is back on `feat/work`.
fn main_moves_on(checkout: &Fixture, files: &[(&str, &str)]) {
    checkout.git(&["switch", "-q", "main"]);
    for (path, text) in files {
        checkout.write(path, text);
    }
    checkout.commit("main moves on");
    support::git_in(checkout.root(), &["push", "-q", "origin", "main"]);
    checkout.git(&["switch", "-q", "feat/work"]);
}

/// A branch forked before `main` took up the ADR of the lanes and its table is refused in one
/// run, before the rebase, for a risky path without its lane; one forked before `main` took up the
/// ADR of the sections is refused for its sections in the old form. Each is left as it was.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn branch_ready_judges_a_branch_forked_before_main_took_up_an_adr_by_origin_main() {
    let plain = format!("minimum = \"{}\"\nrules = []\n", nuc::config::LANES_SINCE);
    let (checkout, _remote) = laned_with(
        "branch-ready-main-lanes",
        &plain,
        None,
        |c| {
            c.write(".github/ci.yml", "changed\n");
        },
        &[],
    );
    let adr = "# Changes take three lanes\n\n- **Status:** 🟢 accepted\n- **Date:** 2026-12-27\n\n\
               ## Context\n";
    let toml = laned_toml();
    main_moves_on(
        &checkout,
        &[(nuc::branch::ready::LANES_ADR, adr), ("nuc.toml", &toml)],
    );
    assert_lane_refused(&checkout, "lanes", &["Lane:"]);

    let diverged = sectioned("branch-ready-main-sections", None);
    let checkout = &diverged.checkout;
    hand_off(checkout);
    let head = checkout.git(&["rev-parse", "HEAD"]).stdout;
    main_moves_on(
        checkout,
        &[(
            nuc::branch::ready::SECTIONS_ADR,
            &sections_adr("🟢 accepted"),
        )],
    );
    let output = checkout.nuc(&["branch", "ready"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(err.trim_end().ends_with("[branch/ready:sections]"), "{err}");
    assert_eq!(checkout.git(&["rev-parse", "HEAD"]).stdout, head);
}

/// The lane called for is the higher of the merge base's table and `origin/main`'s: a path that
/// `main` named risky after the branch left it calls for risky, and a `nuc.toml` at `origin/main`
/// that cannot be read refuses the lane naming `origin/main`.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn branch_ready_takes_the_higher_lane_of_the_base_and_origin_main() {
    let loose = laned_toml().replace("risky = [\".github/\", ", "risky = [");
    let (checkout, _remote) = laned_with(
        "branch-ready-main-stricter",
        &loose,
        Some("🟢 accepted"),
        |c| {
            c.write(".github/ci.yml", "changed\n");
        },
        &["normal"],
    );
    let toml = laned_toml();
    main_moves_on(&checkout, &[("nuc.toml", &toml)]);
    assert_lane_refused(
        &checkout,
        "stricter",
        &["normal", "risky", ".github/ci.yml"],
    );

    let (checkout, _remote) = laned(
        "branch-ready-main-unreadable",
        Some("🟢 accepted"),
        |c| {
            c.write("docs/b.md", "b\n");
        },
        &["routine"],
    );
    let broken = laned_toml().replace("risky = [", "risky = [\"\", ");
    main_moves_on(&checkout, &[("nuc.toml", &broken)]);
    assert_lane_refused(&checkout, "unreadable", &["origin/main", "empty string"]);
}

/// Routine paths alone pass with routine, and so does a change of the README that adds and
/// removes only its line `- **Template release:** `; another line of the README with routine is
/// refused.
/// Verifies: API-ready-judges-base-and-main
#[test]
fn branch_ready_passes_routine_paths_and_the_release_line_with_routine() {
    let release = support::branch::RELEASE.replace("v0.19.0", "v0.20.0");
    let passes: [(&str, &[(&str, &str)]); 2] = [
        ("docs", &[("docs/a.md", "changed\n"), ("docs/b.md", "b\n")]),
        ("release", &[("README.md", &release)]),
    ];
    for (case, files) in passes {
        let (checkout, _remote) = laned(
            &format!("branch-ready-lane-pass-{case}"),
            Some("🟢 accepted"),
            |c| {
                for (path, text) in files {
                    c.write(path, text);
                }
            },
            &["routine"],
        );
        let output = checkout.nuc(&["branch", "ready"]);
        assert_eq!(code(&output), Some(0), "{case}: {}", stderr(&output));
    }
    let (checkout, _remote) = laned(
        "branch-ready-lane-readme",
        Some("🟢 accepted"),
        |c| {
            c.write(
                "README.md",
                &format!("{}\nMore.\n", support::branch::RELEASE),
            );
        },
        &["routine"],
    );
    assert_lane_refused(&checkout, "readme", &["normal", "README.md"]);
}

/// `nuc explain branch/ready` names the refusal of the lane.
/// Verifies: API-ready-judges-base-and-main G-6
#[test]
fn branch_ready_is_explained_with_its_lane() {
    let fixture = Fixture::new("contract-explain-branch-ready-lane");
    let output = fixture.nuc(&["explain", "branch/ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("Lane:") && out.contains("lane"), "{out}");
}

/// A `nuc.toml` with `[lanes]` reads for `nuc check`; a malformed one is refused as unreadable,
/// naming the table and the key, and exits 2.
/// Verifies: API-command-line-explains-clauses API-toml-minimum-rules-workflows
#[test]
fn check_reads_lanes_and_refuses_a_malformed_one() {
    let fixture = Fixture::project("check-lanes", &laned_toml(), support::branch::RELEASE);
    let output = fixture.nuc(&["check"]);
    assert_ne!(code(&output), Some(2), "{}", stderr(&output));
    let minimum = nuc::config::LANES_SINCE;
    for (tail, words) in [
        ("[lanes]\nfast = []\n", &["[lanes]", "'fast'"][..]),
        ("[lanes]\nrisky = []\nrisky = []\n", &["[lanes]", "'risky'"]),
        ("[lanes]\nroutine = \"docs/\"\n", &["'routine' of [lanes]"]),
        ("[lanes]\n[lanes]\n", &["a second [lanes]"]),
    ] {
        fixture.write(
            "nuc.toml",
            &format!("minimum = \"{minimum}\"\nrules = []\n{tail}"),
        );
        let output = fixture.nuc(&["check"]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{tail:?}: {err}");
        for word in words {
            assert!(err.contains(word), "{tail:?}: {err}");
        }
        assert!(
            err.trim_end().ends_with("[config/toml:unreadable]"),
            "{tail:?}: {err}"
        );
    }
}

/// A hand-off commit that changes a path is no hand-off, as the script's
/// `git diff --quiet HEAD~1 HEAD` says, even where the repository names a textconv driver and an
/// external diff trusted for its exit, either of which would answer that nothing differs: `nuc`
/// runs neither, and the branch stays where it was.
/// Verifies: SEC-repository-commands-neutralized-in-submodules
#[test]
fn branch_ready_from_v0_14_4_refuses_a_hand_off_with_a_diff_and_runs_no_diff_driver() {
    let readme = "# Fixture\n\n- **Template release:** unreleased\n";
    let diverged = support::branch::Diverged::new("branch-ready-hand-off-diff", readme, false);
    let checkout = &diverged.checkout;
    let tree = support::stdout(&checkout.git(&["rev-parse", "HEAD^{tree}"]));
    checkout.write("notes.txt", "a change in the hand-off\n");
    checkout.git(&["add", "notes.txt"]);
    let message = format!(
        "docs(handoff): the work\n\n- Measures: checks 12 s | review rounds 1 | repeats 0 | \
         tokens -\n\nReviewed-tree: {}",
        tree.trim()
    );
    checkout.git(&["commit", "-q", "-m", &message]);
    checkout.write(".git/info/attributes", "* diff=x\n");
    for (key, value) in [
        ("diff.x.textconv", "touch textconv-ran; true"),
        ("diff.external", "touch external-ran; true"),
        ("diff.trustExitCode", "true"),
    ] {
        checkout.git(&["config", key, value]);
    }
    let head = diverged.head();
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("the head of the branch is no hand-off commit"),
        "{}",
        stderr(&output)
    );
    assert_eq!(diverged.head(), head, "HEAD moved");
    for canary in ["textconv-ran", "external-ran"] {
        assert!(
            !checkout.root().join(canary).exists(),
            "the repository's diff driver ran: {canary}"
        );
    }
}

/// A branch whose head is the empty hand-off commit keeps it at its head through the
/// rebase onto a moved `origin/main`, as the readiness script's `git rebase` keeps a commit that
/// starts empty: its message and its trailers stay, and it changes no path.
/// Verifies: API-command-line-explains-clauses
#[test]
fn branch_ready_keeps_the_empty_hand_off_commit_at_the_head() {
    let diverged = support::branch::Diverged::new("branch-ready-hand-off", RELEASE_LINE, false);
    let checkout = &diverged.checkout;
    let rev = |rev: &str| {
        String::from_utf8(checkout.git(&["rev-parse", rev]).stdout)
            .expect("UTF-8")
            .trim()
            .to_owned()
    };
    let message = format!(
        "chore: hand-off\n\n- Measures: checks 1 s | review rounds 1 | repeats 0 | tokens -\n\n\
         Reviewed-tree: {}\nReviewed-base: {}",
        rev("HEAD^{tree}"),
        rev("HEAD~1")
    );
    checkout.git(&["commit", "-q", "--allow-empty", "-m", &message]);
    let body = |rev: &str| checkout.git(&["log", "-1", "--format=%B", rev]).stdout;
    let before = body("HEAD");
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("feat/work is rebased onto origin/main."),
        "{}",
        stdout(&output)
    );
    assert_eq!(body("HEAD"), before, "the head is not the hand-off commit");
    assert_eq!(
        rev("HEAD^{tree}"),
        rev("HEAD~1^{tree}"),
        "the hand-off changes a path"
    );
    assert_eq!(
        rev("HEAD~2"),
        rev("origin/main"),
        "the branch is not on origin/main"
    );
}

/// Each copy under `tests/passes/` is the blob its line of `tests/passes.blobs` names, and each
/// line has its copy, so that a copy edited by hand fails here.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn each_copy_of_a_table_of_a_pass_is_the_blob_its_line_names() {
    let root = support::sources::root();
    let dir = root.join("tests/passes");
    let list = std::fs::read_to_string(root.join("tests/passes.blobs")).expect("the list is read");
    let mut listed = Vec::new();
    for line in list
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let fields: Vec<&str> = line.split(' ').collect();
        let [release, blob, name] = fields[..] else {
            panic!("tests/passes.blobs: '{line}' is not '<release> <blob> <file>'");
        };
        assert!(release.starts_with('v') && blob.len() == 40, "{line}");
        let output = support::git_in(&dir, &["hash-object", "--", name]);
        assert_eq!(
            stdout(&output).trim(),
            blob,
            "tests/passes/{name} is not the blob tests/passes.blobs names: copy it anew from the \
             template's tag {release}, never edit it"
        );
        listed.push(name.to_owned());
    }
    let mut copies: Vec<String> = std::fs::read_dir(&dir)
        .expect("tests/passes/ is read")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    copies.sort();
    listed.sort();
    assert!(!listed.is_empty());
    assert_eq!(
        copies, listed,
        "a copy without its line, or a line without its copy"
    );
}

/// The output with each count of whole seconds, `<n> s`, written `N s`, since no test decides
/// how long a check runs.
fn untimed(text: &str) -> String {
    regex::Regex::new(r"[0-9]+ s([;).])")
        .expect("a valid pattern")
        .replace_all(text, "N s$1")
        .into_owned()
}

/// The stubs of the fixture's runner that ran: each canary `canary-<name>` that stands at the
/// root.
fn ran(fixture: &Fixture) -> Vec<String> {
    let mut ran: Vec<String> = std::fs::read_dir(fixture.root())
        .expect("the root is readable")
        .filter_map(|entry| {
            let name = entry.expect("an entry").file_name();
            let name = name.to_string_lossy();
            name.strip_prefix("canary-").map(str::to_owned)
        })
        .collect();
    ran.sort();
    ran
}

/// The name `nuc gate` finds bash by on the `PATH`.
const BASH: &str = if cfg!(windows) { "bash.exe" } else { "bash" };

/// The directory of the bash the tests have: the first absolute entry of their `PATH` that holds
/// it, as `nuc gate` finds it.
fn bash_dir() -> std::path::PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .filter(|dir| dir.is_absolute())
        .find(|dir| dir.join(BASH).is_file())
        .expect("bash is on the PATH of the tests")
}

/// `nuc gate` with `args` on the fixture, under a `PATH` of git alone, and of the directory of
/// bash after it where `bash` says so: the tests of the bash path put bash on the `PATH` of `nuc
/// gate`, and every other keeps none (Q-4).
fn gate(fixture: &Fixture, bash: bool, args: &[&str]) -> std::process::Output {
    let mut dirs = vec![support::git_alone(fixture)];
    if bash {
        dirs.push(bash_dir());
    }
    let path = std::env::join_paths(dirs).expect("a PATH");
    let mut command = vec!["gate"];
    command.extend_from_slice(args);
    fixture.nuc_with(&[("PATH", path.to_str().expect("UTF-8"))], &command)
}

/// `nuc gate` runs the list `nuc` carries: the documentation check in-process, where `nuc.toml`
/// turns on every `docs/` rule; each check's line and the summary on the standard error, nothing
/// on the standard output of a green tree, the checks in the order of the list.
/// Verifies: API-gate-runs-lists-at-floor, API-floor-at-v0-19-0
#[test]
fn gate_runs_the_documentation_check_in_process() {
    let fixture = gate_fixture("gate-green", "");
    let output = fixture.nuc(&["gate"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert_eq!(stdout(&output), "", "{err}");
    let rules = listed_docs_rules().len();
    assert!(
        err.starts_with(&format!(
            "ok: Documentation consistency (N s) — nuc check passed ({rules} rules).\n"
        )),
        "{err}"
    );
    assert!(err.contains("\nSlowest: "), "{err}");
    assert!(err.ends_with("All checks passed.\n"), "{err}");
    assert!(
        err.find("Documentation consistency") < err.find("Budget check"),
        "the order of the list: {err}"
    );
}

/// A check of the list whose rules `nuc.toml` leaves off is skipped and named so, and the gate
/// stays green: a check the project has not turned on turns no green tree red.
/// Verifies: API-gate-runs-lists-at-floor, Q-6
#[test]
fn gate_skips_a_check_of_the_list_whose_rules_are_all_left_off() {
    let fixture = gate_fixture("gate-off", "");
    let output = fixture.nuc(&["gate"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    let budget = err
        .lines()
        .find(|line| line.contains("Budget check"))
        .unwrap_or_else(|| panic!("no Budget check line: {err}"));
    assert!(
        budget.contains("skipped — nuc.toml leaves off budget/"),
        "{budget}"
    );
}

/// On a tree of v0.19.0 the list `nuc` carries leaves `docs/check-lists` out: `nuc check` and
/// `nuc gate` pass whether `nuc.toml` names the rule or not, no line names it as left off, and
/// `github/check-lists` reports nothing.
/// Verifies: API-gate-runs-lists-at-floor, Q-6
#[test]
fn gate_on_v0_19_0_runs_the_list_without_docs_check_lists() {
    let check_lists = "docs/check-lists";
    for (name, off, release) in [
        ("gate-v19-named", "", "v0.19.0"),
        ("gate-v19-unnamed", check_lists, "v0.19.0"),
        ("gate-v20-unnamed", check_lists, "v0.20.0"),
    ] {
        let fixture = gate_fixture(name, off);
        let toml = std::fs::read_to_string(fixture.root().join("nuc.toml")).expect("nuc.toml");
        fixture
            .write(
                "README.md",
                &format!("# Fixture\n\n## Template\n\n- **Template release:** {release}\n"),
            )
            .write(
                "nuc.toml",
                &toml.replace("rules = [", "rules = [\"github/check-lists\", "),
            );
        fixture.commit("The release and the adapter rule");
        let check = fixture.nuc(&["check"]);
        assert_eq!(code(&check), Some(0), "{name}: {}", stderr(&check));
        assert_eq!(stdout(&check), "", "{name}");
        let output = fixture.nuc(&["gate"]);
        let err = untimed(&stderr(&output));
        assert_eq!(code(&output), Some(0), "{name}: {err}");
        assert_eq!(stdout(&output), "", "{name}: {err}");
        let docs = err
            .lines()
            .find(|line| line.contains("Documentation consistency"))
            .unwrap_or_else(|| panic!("{name}: no Documentation consistency line: {err}"));
        assert!(!docs.contains(check_lists), "{name}: {docs}");
    }
}

/// A finding of an in-process check stands on the standard output in the line form of `nuc
/// check`, and the check stands under the failed ones on the standard error.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_prints_the_findings_of_a_failed_check_and_names_it_as_failed() {
    let fixture = gate_fixture("gate-broken", "");
    fixture.write(
        "AGENTS.md",
        "# Agent Guide\n\n## 1. Principles\n\nBe simple, [gone](gone.md).\n\n## 2. Rules\n\nFollow them.\n",
    );
    fixture.commit("A broken link");
    let output = fixture.nuc(&["gate"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert_eq!(
        stdout(&output),
        "AGENTS.md:5: docs/links: broken relative link -> 'gone.md' [docs/links:broken]\n",
        "{err}"
    );
    assert!(
        err.contains("\n==> Documentation consistency (N s)\nnuc check: 1 finding(s).\n"),
        "{err}"
    );
    assert!(
        err.ends_with("FAILED:\n  - Documentation consistency\n"),
        "{err}"
    );
}

/// `--verbose` shows all each check printed; an unknown argument exits 2 with the usage.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_verbose_shows_each_check_whole_and_an_unknown_argument_exits_two() {
    let fixture = gate_fixture("gate-verbose", "");
    let output = fixture.nuc(&["gate", "--verbose"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    let rules = listed_docs_rules().len();
    assert!(
        err.starts_with(&format!(
            "\n==> Documentation consistency (N s)\nnuc check passed ({rules} rules).\n"
        )),
        "{err}"
    );
    assert!(!err.contains("ok:"), "{err}");
    for args in [&["gate", "--bogus"][..], &["gate", "--verbose", "x"]] {
        let output = fixture.nuc(args);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{args:?}: {err}");
        assert!(
            err.starts_with("nuc: usage: nuc gate [--changed] [--verbose]"),
            "{err}"
        );
        assert_eq!(stdout(&output), "");
    }
}

/// `nuc gate --findings` on a green tree prints the end of the report alone where nothing is
/// skipped, as under `--only` one check that passes, and exits 0; on a full run whose entries
/// `nuc.toml` leaves off it shows those, each line saying it skipped, and nothing of a check that
/// passed or a sensor, the end standing as by default. Beside `--ci` and `--only` it runs as the
/// default does.
/// Verifies: API-gate-findings-shows-sensor-findings
#[test]
fn gate_findings_prints_the_end_alone_on_a_green_tree() {
    let fixture = gate_fixture("gate-findings-green", "");
    let docs = "Documentation consistency";
    let output = fixture.nuc(&["gate", "--findings", "--only", docs]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert_eq!(stdout(&output), "", "{err}");
    assert_eq!(
        err,
        format!("\nSlowest: {docs}, N s; the run took N s.\nAll checks passed.\n")
    );
    let default = untimed(&stderr(&fixture.nuc(&["gate"])));
    let output = fixture.nuc(&["gate", "--findings"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert_eq!(stdout(&output), "", "{err}");
    let (shown, end) = err.split_at(err.find("\nSlowest: ").expect("the end"));
    assert!(default.ends_with(end), "{default}\n{err}");
    assert!(
        shown.contains("skipped — nuc.toml leaves off budget/"),
        "{err}"
    );
    for line in shown.lines() {
        assert!(line.to_ascii_lowercase().contains("skip"), "{line}: {err}");
        assert!(default.contains(line), "{line}: {default}");
    }
    assert!(
        !shown.contains(docs) && !shown.contains("sensor: "),
        "{err}"
    );
    let output = fixture.nuc(&["gate", "--findings", "--ci", "", "", "", "--only", docs]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(!err.contains("ok: ") && !err.contains("sensor: "), "{err}");
    assert!(err.ends_with("\nAll checks passed.\n"), "{err}");
}

/// On a run with a check that fails, one that passes printing `Skipped`, one that passes quietly,
/// the entries `nuc.toml` leaves off, and the sensors, `nuc gate --findings` exits 1 as the default
/// does, with the same findings on the standard output; on the standard error it shows the failed
/// check in full, the line that skipped, and the end as by default, and nothing of the quiet check
/// or a sensor. `--findings` beside `--verbose`, in either order, or twice, exits 2 with the usage.
/// Verifies: API-gate-findings-shows-sensor-findings
#[test]
fn gate_findings_shows_the_failed_and_skipped_checks_alone() {
    let fixture = bash_tree(
        "gate-findings-red",
        &[
            ("Quiet", "quiet", "echo all good\n"),
            ("Notes", "notes", "echo first\necho 'Skipped: z'\n"),
            ("Red", "red", "echo why\nexit 1\n"),
        ],
    );
    let default = gate(&fixture, true, &[]);
    let output = gate(&fixture, true, &["--findings"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&default), Some(1), "{}", stderr(&default));
    assert_eq!(code(&output), Some(1), "{err}");
    assert_eq!(stdout(&output), stdout(&default));
    let default = untimed(&stderr(&default));
    assert!(
        default.contains("ok: Quiet (N s) — all good\n"),
        "{default}"
    );
    assert!(default.contains("sensor: "), "{default}");
    let end = &default[default.find("\nSlowest: ").expect("the end")..];
    assert!(err.ends_with(end), "{default}\n{err}");
    assert!(end.ends_with("FAILED:\n  - Red\n"), "{end}");
    for shown in [
        "ok: Notes (N s) — Skipped: z\n",
        "\n==> Red (N s)\nwhy\n",
        "— skipped — nuc.toml leaves off ",
    ] {
        assert!(err.contains(shown), "{shown}: {err}");
    }
    assert!(!err.contains("Quiet") && !err.contains("sensor: "), "{err}");
    for args in [
        &["--findings", "--verbose"][..],
        &["--verbose", "--findings"],
        &["--findings", "--findings"],
        &["--findings", "--verbose", "--ci", "", "", ""],
    ] {
        let output = gate(&fixture, true, args);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{args:?}: {err}");
        assert!(err.contains(nuc::gate::USAGE), "{args:?}: {err}");
        assert_eq!(stdout(&output), "", "{args:?}");
    }
}

/// A sensor that reports findings shows all it printed under `nuc gate --findings`, as `--verbose`
/// shows it: where the branch deletes a test file, the tests-kept sensor's report; where it keeps
/// every test, nothing of it.
/// Verifies: API-gate-findings-shows-sensor-findings
#[test]
fn gate_findings_shows_a_sensor_that_reports_findings() {
    let fixture = bash_tree(
        "gate-findings-sensor",
        &[("Quiet", "quiet", "echo all good\n")],
    );
    fixture.write("tests/kept_test.sh", "true\n");
    fixture.commit("A test");
    let rev = || {
        stdout(&fixture.git(&["rev-parse", "HEAD"]))
            .trim()
            .to_owned()
    };
    let base = rev();
    let kept = gate(
        &fixture,
        true,
        &["--findings", "--ci", "main", &base, &base],
    );
    let kept = untimed(&stderr(&kept));
    assert!(!kept.contains("Tests kept sensor"), "{kept}");
    fixture.git(&["rm", "-q", "tests/kept_test.sh"]);
    fixture.commit("The test goes");
    let head = rev();
    let verbose = gate(&fixture, true, &["--verbose", "--ci", "main", &base, &head]);
    let output = gate(
        &fixture,
        true,
        &["--findings", "--ci", "main", &base, &head],
    );
    let err = untimed(&stderr(&output));
    let verbose = untimed(&stderr(&verbose));
    let block = verbose
        .split("\n==> ")
        .find(|block| block.contains("finding(s) for the reviewer"))
        .expect("the sensor's report under --verbose");
    assert!(err.contains(&format!("\n==> {block}")), "{err}");
}

/// Where `nuc.toml` is missing, cannot be read, or asks for a newer `nuc`, each check of rules runs
/// in-process and fails on the file, and none is skipped: the fate of an entry of a list `nuc`
/// carries, planned the same way.
/// Verifies: API-gate-runs-lists-at-floor, Q-1
#[test]
fn gate_fails_each_check_in_process_on_a_nuc_toml_it_cannot_read() {
    let fixture = gate_fixture("gate-toml-unread", "");
    for toml in [
        None,
        Some("rules = [\n"),
        Some("minimum = \"99.0.0\"\nrules = []\n"),
    ] {
        match toml {
            Some(text) => {
                fixture.write("nuc.toml", text);
            }
            None => std::fs::remove_file(fixture.root().join("nuc.toml")).expect("removed"),
        }
        let output = fixture.nuc(&["gate"]);
        let err = untimed(&stderr(&output));
        assert_eq!(code(&output), Some(1), "{toml:?}: {err}");
        assert!(
            err.contains("\n==> Documentation consistency (N s)\nnuc: "),
            "{toml:?}: {err}"
        );
    }
}

/// The line of `docs/ARCHITECTURE.md` the revision-due sensor reads, so that a full run of the
/// list passes on a fixture of few commits.
const OVERVIEW: &str =
    "# Architecture\n\n**Last design revision:** none yet, due after 50 changes.\n";

/// A tree without the runner, held to the list `nuc` carries, whose `nuc.toml` turns on `rules`
/// and whose README carries `release`, with the overview the revision-due sensor reads and one
/// step `nuc gate --ci` in `checks.yml`, committed.
fn list_tree(name: &str, release: &str, rules: &[&str]) -> Fixture {
    let quoted: Vec<String> = rules.iter().map(|id| format!("\"{id}\"")).collect();
    let fixture = Fixture::project(
        name,
        &format!("minimum = \"0.0.0\"\nrules = [{}]\n", quoted.join(", ")),
        &format!("# Fixture\n\n## Template\n\n- **Template release:** {release}\n"),
    );
    fixture
        .write("docs/ARCHITECTURE.md", OVERVIEW)
        .write(".github/workflows/checks.yml", GATE_STEP);
    fixture.commit("The list");
    fixture
}

/// A `checks.yml` whose one job runs the list on its step `nuc gate --ci`.
const GATE_STEP: &str =
    "jobs:\n  build:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n";

/// One tree of a release newer than any `nuc` knows, through each lookup by release, against the
/// same tree at the newest. `nuc check` reports alike and decides, `nuc hook pre-commit` answers
/// its check on both, and `nuc gate` runs the list `nuc` carries for v0.16.0 on both alike. `nuc
/// check` names no release in its findings, so the equality with the tree at the newest decides
/// for it. The sensor rule-load has a test of its
/// own, on a tree of its own.
/// Verifies: API-floor-at-v0-19-0, API-gate-runs-lists-at-floor
/// Verifies: API-pre-push-names-uncommitted-paths
#[test]
fn a_tree_of_a_newer_release_goes_through_every_lookup_by_release() {
    let newest = format!("v{}", nuc::placement::newest());
    let mut rules = docs_rules();
    rules.push("hook/commit-docs");
    let tree = |name: &str, release: &str| {
        let fixture = list_tree(name, release, &rules);
        fixture.write("docs/broken.md", "A [link](missing.md).\n");
        fixture.commit("a link to no file");
        fixture.git(&["switch", "-q", "-c", "feature"]);
        fixture
    };
    let at_newest = tree("lookups-newest", &newest);
    let newer = tree("lookups-newer", "v99.0.0");
    let check = |fixture: &Fixture| {
        let output = fixture.nuc(&["check"]);
        (code(&output), stdout(&output))
    };
    let (decided, findings) = check(&newer);
    assert_eq!(decided, Some(1), "{findings}");
    assert!(findings.contains("docs/broken.md"), "{findings}");
    assert_eq!((decided, findings), check(&at_newest));
    // Each tree has commits of its own, which the sensors name by their short hash.
    let unhashed = |text: &str| {
        let words = text.split_inclusive(|c: char| !c.is_ascii_alphanumeric());
        let hash = |word: &str| {
            let word = word.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
            word.len() == 7 && word.bytes().all(|b| b.is_ascii_hexdigit())
        };
        let masked = words.map(|word| {
            if hash(word) {
                word.replacen(&word[..7], "<sha>", 1)
            } else {
                word.to_owned()
            }
        });
        masked.collect::<String>()
    };
    let gated = |fixture: &Fixture| {
        let output = gate(fixture, false, &[]);
        let err = untimed(&stderr(&output)).replace("v99.0.0, which nuc reads as ", "");
        (code(&output), unhashed(&err))
    };
    let answer = |fixture: &Fixture| code(&fixture.nuc(&["hook", "pre-commit"]));
    assert_eq!(answer(&newer), Some(4));
    assert_eq!(answer(&at_newest), Some(4));
    let (listed, err) = gated(&newer);
    assert!(err.contains("==> Documentation consistency"), "{err}");
    assert!(err.contains("Script modes"), "{err}");
    assert_eq!((listed, err), gated(&at_newest));
}

/// A `nuc.toml` naming a rule no `nuc` knows fails each check and sensor of the list with the
/// refusal of `nuc.toml`, and the run exits 1.
/// Verifies: API-gate-runs-lists-at-floor, API-toml-minimum-rules-workflows
#[test]
fn gate_fails_each_check_on_a_nuc_toml_naming_an_unknown_rule() {
    let mut rules = docs_rules();
    rules.push("docs/no-such-rule");
    let fixture = list_tree("gate-unknown-rule", "v0.19.0", &rules);
    let output = fixture.nuc(&["gate"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(!err.contains("runs as bash"), "{err}");
    for label in ["Documentation consistency", "Backlog sensor"] {
        let block = format!("\n==> {label} (N s)\nnuc: ");
        let at = err.find(&block).unwrap_or_else(|| panic!("{label}: {err}"));
        let refusal = err[at + block.len()..].lines().next().expect("a refusal");
        assert!(refusal.ends_with("[config/toml:unknown]"), "{label}: {err}");
    }
    let failed = &err[err.find("FAILED:\n").expect("failed checks")..];
    for label in ["Documentation consistency", "Backlog sensor"] {
        assert!(
            failed.contains(&format!("\n  - {label}\n")),
            "{label}: {err}"
        );
    }
}

/// `sense::takes`, which decides whether `nuc gate` runs a sensor's line in-process, accepts
/// exactly the arguments `nuc sense` takes: for each sensor and each shape of arguments,
/// `nuc sense` exits 2 where `takes` refuses them, and otherwise decides. `--repo`, which
/// `nuc sense` takes for every command and no runner's line passes, is left out.
/// Verifies: API-gate-runs-lists-at-floor, API-sensors-join-by-own-adrs
#[test]
fn sense_takes_exactly_the_arguments_nuc_sense_takes() {
    let fixture = project("sense-takes", README, LINE);
    fixture
        .write("hand-off.md", "# Hand-off\n")
        .commit("A hand-off");
    // The values of --require name commits as well, so that a sensor that reads one as a base
    // decides it rather than refusing a revision.
    for tag in ["sha", "major-tag", "tag"] {
        fixture.git(&["tag", tag]);
    }
    let shapes: &[&[&str]] = &[
        &[],
        &["--root", "."],
        &["--unknown"],
        &["-x"],
        &["HEAD"],
        &["HEAD", "HEAD"],
        &["HEAD", "HEAD", "HEAD"],
        &["HEAD", "--require"],
        &["--require"],
        &["--require", "sha"],
        &["--require", "major-tag"],
        &["--require", "tag"],
        &["--require", "-x"],
        &["--require", "HEAD", "HEAD"],
        &["--require", "sha", "HEAD"],
        &["--sections"],
        &["--sections", "HEAD", "HEAD"],
        &["--path", "README.md"],
        &["--path", "README.md", "HEAD"],
        &["--path"],
        &["--path", ""],
        &["--sections", "--root", "."],
        &["--hand-off", "hand-off.md"],
        &["--hand-off", "hand-off.md", "HEAD", "HEAD"],
        &["--hand-off"],
        &["--since", "sha"],
        &["--since"],
        &["--since", "sha", "HEAD"],
    ];
    for sensor in nuc::sense::ALL {
        // A sensor that reports from a later release runs on a README of that release.
        fixture.write(
            "README.md",
            &format!("# Fixture\n\n- **Template release:** v{}\n", sensor.since),
        );
        for args in shapes {
            let takes = nuc::sense::takes(sensor.name, args);
            let mut command = vec!["sense", sensor.name];
            command.extend_from_slice(args);
            let output = fixture.nuc(&command);
            assert_eq!(
                code(&output) != Some(2),
                takes,
                "nuc sense {} {args:?}: takes {takes}, exit {:?}: {}",
                sensor.name,
                code(&output),
                stderr(&output)
            );
        }
    }
}

/// A script `scripts/<name>.sh` of the fixture that the shell runs as `text`, after its first
/// line; executable where the platform has the bit.
fn script(fixture: &Fixture, name: &str, text: &str) {
    let text = format!("#!/bin/sh\n{text}");
    let path = format!("scripts/{name}.sh");
    #[cfg(unix)]
    {
        std::fs::create_dir_all(fixture.root().join("scripts")).expect("scripts/");
        support::write_script(&fixture.root().join(&path), &text);
    }
    #[cfg(not(unix))]
    fixture.write(&path, &text);
}

/// The report of `nuc gate` without the lines of the entries of the list `nuc` carries, which a
/// tree of [`bash_tree`] runs before its declared checks and passes or skips, and without the line
/// of the slowest check, which a check of the list may take on a tie: what the declared checks
/// show alone. Applied to the expected text as well, so that a test words the line as before.
fn own(report: &str) -> String {
    let labels: Vec<&str> = nuc::gate::lists::LISTS
        .iter()
        .flat_map(|list| list.entries.iter().map(|entry| entry.label))
        .collect();
    let listed = |line: &str| {
        labels.iter().any(|label| {
            ["ok: ", "sensor: "].iter().any(|kind| {
                line.strip_prefix(kind)
                    .and_then(|rest| rest.strip_prefix(label))
                    .is_some_and(|rest| rest.starts_with(" (") || rest.starts_with(" —"))
            })
        })
    };
    report
        .split_inclusive('\n')
        .filter(|line| !listed(line) && !line.starts_with("Slowest: "))
        .collect()
}

/// A tree of v0.16.0 held to the list `nuc` carries, which turns on no rule, whose `nuc.toml`
/// declares `lines`, each a label, a script it runs by bash, and the script's text, after the
/// list, committed on `main`.
fn bash_tree(name: &str, lines: &[(&str, &str, &str)]) -> Fixture {
    let fixture = Fixture::new(name);
    bash_lines(&fixture, lines);
    fixture
}

/// Writes the README, the overview, the `checks.yml` of [`list_tree`], a `nuc.toml` that declares
/// `lines` as checks run by bash, and each script of them by [`script`], and commits them.
fn bash_lines(fixture: &Fixture, lines: &[(&str, &str, &str)]) {
    let mut tables = String::new();
    for (label, name, text) in lines {
        tables.push_str(&table(label, &["bash", &format!("scripts/{name}.sh")]));
        script(fixture, name, text);
    }
    fixture
        .write("README.md", README)
        .write("docs/ARCHITECTURE.md", OVERVIEW)
        .write(".github/workflows/checks.yml", GATE_STEP)
        .write("nuc.toml", &declaring("", &tables));
    fixture.commit("The declared checks");
}

/// What a script run as bash prints reaches the standard error byte for byte, bytes that are no
/// UTF-8 among them. All of a failing one's output follows, as the runner's `cat` passes it on. Of
/// a passing one, the last line that is not blank follows, its carriage return kept. That is the
/// line the runner's `grep -v` and `tail` pick in the C locale. Its command substitution strips
/// line feeds alone.
/// Verifies: API-gate-runs-lists-at-floor, Q-10
#[test]
fn gate_passes_on_what_a_script_prints_unchanged_bytes_that_are_no_utf8_among_them() {
    let fixture = bash_tree(
        "gate-bytes",
        &[
            (
                "Passes",
                "passes",
                "printf 'first\\n\\377 last \\351\\r\\n'\n",
            ),
            ("Fails", "fails", "printf 'out \\376\\r\\n' >&2\nexit 1\n"),
        ],
    );
    let output = gate(&fixture, true, &[]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let err = &output.stderr;
    for bytes in [
        &b" \xe2\x80\x94 \xff last \xe9\r\n"[..],
        &b"\nout \xfe\r\n\nSlowest"[..],
    ] {
        assert!(
            err.windows(bytes.len()).any(|w| w == bytes),
            "{:?} not in {:?}",
            bytes,
            err
        );
    }
}

/// A script `nuc gate` runs as bash gets the environment `nuc gate` got, without git's local
/// variables: `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_CONFIG_PARAMETERS`, and
/// `GIT_CONFIG_COUNT` set to a decoy reach it unset, while another variable reaches it as set.
/// `GIT_CONFIG_KEY_0` and `GIT_CONFIG_VALUE_0`, which `git rev-parse --local-env-vars` does not
/// name, stay, and are inert without the count: the git the script runs sees neither decoy's
/// configuration. It runs from the root, with the arguments of its line.
/// Verifies: SEC-checks-and-gh-spawned-directly, Q-9
#[test]
fn gate_runs_a_script_without_git_s_local_variables_from_the_root() {
    let fixture = bash_tree(
        "gate-env",
        &[(
            "Environment",
            "env",
            "echo \"GIT_DIR=${GIT_DIR-unset} GIT_WORK_TREE=${GIT_WORK_TREE-unset} \
             GIT_INDEX_FILE=${GIT_INDEX_FILE-unset} KEPT=${NUC_TEST_KEPT-unset}\"\n\
             echo \"GIT_CONFIG_PARAMETERS=${GIT_CONFIG_PARAMETERS-unset} \
             GIT_CONFIG_COUNT=${GIT_CONFIG_COUNT-unset}\"\n\
             echo \"by parameters: $(git config --get nuc.parameters || echo none)\"\n\
             echo \"by count: $(git config --get nuc.counted || echo none)\"\n\
             test -f nuc.toml && echo 'at the root'\necho \"args: $*\"\n",
        )],
    );
    fixture.write(
        "nuc.toml",
        &declaring(
            "",
            &table("Environment", &["bash", "scripts/env.sh", "--x", "a=b"]),
        ),
    );
    let decoy = Fixture::new("gate-env-decoy");
    let decoy_git = decoy.root().join(".git");
    let mut dirs = vec![support::git_alone(&fixture), bash_dir()];
    dirs.dedup();
    let path = std::env::join_paths(dirs).expect("a PATH");
    let output = fixture.nuc_with(
        &[
            ("PATH", path.to_str().expect("UTF-8")),
            ("GIT_DIR", decoy_git.to_str().expect("UTF-8")),
            ("GIT_WORK_TREE", decoy.root().to_str().expect("UTF-8")),
            (
                "GIT_INDEX_FILE",
                decoy_git.join("index").to_str().expect("UTF-8"),
            ),
            ("GIT_CONFIG_PARAMETERS", "'nuc.parameters'='decoy'"),
            ("GIT_CONFIG_COUNT", "1"),
            ("GIT_CONFIG_KEY_0", "nuc.counted"),
            ("GIT_CONFIG_VALUE_0", "decoy"),
            ("NUC_TEST_KEPT", "kept"),
        ],
        &["gate", "--verbose"],
    );
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.contains(
            "GIT_DIR=unset GIT_WORK_TREE=unset GIT_INDEX_FILE=unset KEPT=kept\n\
             GIT_CONFIG_PARAMETERS=unset GIT_CONFIG_COUNT=unset\n\
             by parameters: none\nby count: none\nat the root\nargs: --x a=b\n"
        ),
        "{err}"
    );
}

/// `nuc gate` on the fixture with bash on its `PATH`, as [`gate`] runs it, and the variables
/// given.
fn gate_env(fixture: &Fixture, vars: &[(&str, &str)], args: &[&str]) -> std::process::Output {
    let mut command = vec!["gate"];
    command.extend_from_slice(args);
    let mut all = vec![("PATH", gate_path(fixture))];
    all.extend(vars.iter().map(|(k, v)| (*k, (*v).to_owned())));
    let all: Vec<(&str, &str)> = all.iter().map(|(k, v)| (*k, v.as_str())).collect();
    fixture.nuc_with(&all, &command)
}

/// The `PATH` of [`gate`] with bash: git alone, then the directory of bash.
fn gate_path(fixture: &Fixture) -> String {
    std::env::join_paths([support::git_alone(fixture), bash_dir()])
        .expect("a PATH")
        .into_string()
        .expect("UTF-8")
}

/// The lock's directory `nuc gate` takes by default: `nuc-gate.lock` in the common git directory,
/// as git spells it.
fn default_lock(fixture: &Fixture) -> std::path::PathBuf {
    let common = stdout(&fixture.git(&["rev-parse", "--path-format=absolute", "--git-common-dir"]));
    std::path::PathBuf::from(common.trim_end()).join("nuc-gate.lock")
}

/// A lock held as a run of `nuc gate` holds it: the platform's lock on `lock` in the directory,
/// and `pid` naming the holder. Dropped, it is released as a run releases it.
struct HeldLock {
    dir: std::path::PathBuf,
    _file: std::fs::File,
}

impl HeldLock {
    fn new(dir: &std::path::Path, pid: u32) -> Self {
        std::fs::create_dir_all(dir).expect("the lock's directory");
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("lock"))
            .expect("the lock's file");
        file.lock().expect("the lock is taken");
        std::fs::write(dir.join("pid"), format!("{pid}\n")).expect("the holder");
        Self {
            dir: dir.to_path_buf(),
            _file: file,
        }
    }
}

impl Drop for HeldLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.dir.join("pid"));
    }
}

/// `nuc gate` started on the fixture with bash on its `PATH` and the variables given, its standard
/// output piped, read once it ends, and its standard error piped and read line by line on a
/// thread: the child and the lines as they come.
fn gate_started(
    fixture: &Fixture,
    vars: &[(&str, &str)],
) -> (std::process::Child, std::sync::mpsc::Receiver<String>) {
    use std::io::BufRead;
    let mut child = support::cleared(&mut std::process::Command::new(support::NUC))
        .current_dir(fixture.root())
        .env("PATH", gate_path(fixture))
        .envs(vars.iter().copied())
        .arg("gate")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("nuc runs");
    let err = child.stderr.take().expect("piped");
    let (send, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(err).lines() {
            let Ok(line) = line else { break };
            if send.send(line).is_err() {
                break;
            }
        }
    });
    (child, lines)
}

/// The lines of the standard error up to and with the first that holds `wanted`, waiting at
/// most a minute for it; the lines read where it never came.
fn until(
    lines: &std::sync::mpsc::Receiver<String>,
    wanted: &str,
) -> Result<Vec<String>, Vec<String>> {
    let mut seen = Vec::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) {
        match lines.recv_timeout(left) {
            Ok(line) => {
                let found = line.contains(wanted);
                seen.push(line);
                if found {
                    return Ok(seen);
                }
            }
            Err(_) => break,
        }
    }
    Err(seen)
}

/// `nuc gate` runs its checks side by side, as many at once as `NUC_GATE_JOBS` says, and shows
/// them in the order of the list: a first check that waits for the second to have run sees it
/// with 4 at once, and not with 1, which runs them one after another; the output is the same,
/// in the order of the list, though the first ends last with 4.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_shows_its_checks_in_the_order_of_the_list_whatever_the_job_count() {
    let fixture = bash_tree(
        "gate-jobs",
        &[
            (
                "First",
                "first",
                "while ((SECONDS < 3)); do\n  [[ -e marker-second ]] && { : > overlap; break; }\n\
                 done\necho first\n",
            ),
            ("Second", "second", ": > marker-second\necho second\n"),
            ("Third", "third", "echo third\n"),
        ],
    );
    let mut shown = Vec::new();
    for jobs in ["4", "1"] {
        for file in ["overlap", "marker-second"] {
            let _ = std::fs::remove_file(fixture.root().join(file));
        }
        let output = gate_env(&fixture, &[("NUC_GATE_JOBS", jobs)], &[]);
        let err = untimed(&stderr(&output));
        assert_eq!(code(&output), Some(0), "{jobs}: {err}");
        assert_eq!(
            fixture.root().join("overlap").exists(),
            jobs == "4",
            "{jobs}: the first saw the second run beside it"
        );
        shown.push(err);
    }
    assert_eq!(
        own(&shown[0]),
        own(
            "ok: First (N s) — first\nok: Second (N s) — second\nok: Third (N s) — third\n\n\
             Slowest: First, N s; the run took N s.\nAll checks passed.\n"
        )
    );
    assert_eq!(own(&shown[0]), own(&shown[1]));
}

/// A check's script that waits until the file `go` appears at the root, and writes `gave-up` and
/// fails where it has not after two minutes, longer than [`until`] waits.
const WAITS_FOR_GO: &str = "until [[ -e go ]]; do\n  ((SECONDS < 120)) || { : > gave-up; exit 3; }\n\
                            done\necho waited\n";

/// `nuc gate` started as [`gate_started`] does, once the run ends: its whole standard error, the
/// lines read before, then the rest, each ended by a line feed; its exit code; and its standard
/// output.
fn gate_ended(
    child: std::process::Child,
    lines: &std::sync::mpsc::Receiver<String>,
    seen: Vec<String>,
) -> (String, Option<i32>, String) {
    let output = child.wait_with_output().expect("nuc ends");
    let mut err = String::new();
    for line in seen.into_iter().chain(lines.iter()) {
        err.push_str(&line);
        err.push('\n');
    }
    (untimed(&err), code(&output), stdout(&output))
}

/// A check that fails at once is shown while a later one still runs: its line stands on the
/// standard error while the last check waits for a file, and once the test writes it, the whole
/// output and the exit code are those of a run that printed it all at the end. Which of the two
/// is the slowest depends on the clock, so either may be named.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_shows_a_failed_check_while_a_later_one_still_runs() {
    let fixture = bash_tree(
        "gate-early",
        &[
            ("Fails", "fails", "echo why\nexit 1\n"),
            ("Waits", "waits", WAITS_FOR_GO),
        ],
    );
    let (mut child, lines) = gate_started(&fixture, &[]);
    let seen = until(&lines, "why");
    let still_runs = child.try_wait().expect("nuc is asked").is_none();
    std::fs::write(fixture.root().join("go"), "").expect("the last check may end");
    let shown = seen.clone().unwrap_or_else(|seen| seen);
    let (err, code, out) = gate_ended(child, &lines, shown);
    assert!(
        seen.is_ok(),
        "the failed check was not shown before the run ended: {err}"
    );
    assert!(still_runs, "nuc gate had ended: {err}");
    assert!(
        !fixture.root().join("gave-up").exists(),
        "the last check stopped waiting: {err}"
    );
    assert_eq!(code, Some(1), "{err}");
    assert_eq!(out, "", "a check run as bash has no findings");
    assert_eq!(
        own(&err),
        own("\n==> Fails (N s)\nwhy\nok: Waits (N s) — waited\n\n\
             Slowest: Fails, N s; the run took N s.\nFAILED:\n  - Fails\n")
    );
}

/// A check that ends before one above it in the list is not shown before it: with two checks at
/// once, the second fails at once while the first waits for a file, and the third and the fourth
/// run in its place one after another, so that the run has taken the end of the second in by the
/// time the fourth starts. Nothing of the second stands on the standard error before the test
/// writes the file, and then each line stands in the order of the list.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_shows_no_check_before_one_above_it_has_ended() {
    let fixture = bash_tree(
        "gate-early-order",
        &[
            ("Waits", "waits", WAITS_FOR_GO),
            ("Fails", "fails", "echo why\nexit 1\n"),
            ("After", "after", "echo after\n"),
            ("Last", "last", ": > last-ran\necho last\n"),
        ],
    );
    let (child, lines) = gate_started(&fixture, &[("NUC_GATE_JOBS", "2")]);
    let last = fixture.root().join("last-ran");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !last.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let ran_last = last.exists();
    let before: Vec<String> = lines.try_iter().collect();
    std::fs::write(fixture.root().join("go"), "").expect("the first check may end");
    let (err, code, out) = gate_ended(child, &lines, before.clone());
    assert!(ran_last, "the last check never ran: {err}");
    let declared: Vec<String> = before
        .iter()
        .filter(|line| !own(&format!("{line}\n")).is_empty())
        .cloned()
        .collect();
    assert_eq!(declared, Vec::<String>::new(), "{err}");
    assert_eq!(code, Some(1), "{err}");
    assert_eq!(out, "", "a check run as bash has no findings");
    assert_eq!(
        own(&err),
        own(
            "ok: Waits (N s) — waited\n\n==> Fails (N s)\nwhy\nok: After (N s) — after\n\
             ok: Last (N s) — last\n\nSlowest: Waits, N s; the run took N s.\nFAILED:\n  - Fails\n"
        )
    );
}

/// A job count of 0, or one that is no number, is not decided: `nuc gate` exits 2 before it
/// runs a check or takes the lock. The runner's `CHECK_ALL_JOBS` is none of its variables.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_does_not_decide_a_job_count_that_is_no_number_from_one_up() {
    let fixture = bash_tree(
        "gate-jobs-refused",
        &[("Stub", "stub", "echo ran > canary-stub\n")],
    );
    for jobs in ["0", "four", "-1", "01"] {
        let output = gate_env(&fixture, &[("NUC_GATE_JOBS", jobs)], &[]);
        assert_eq!(code(&output), Some(2), "{jobs}");
        assert_eq!(
            stderr(&output),
            format!(
                "nuc: NUC_GATE_JOBS is '{jobs}', not a number of checks from 1 up — not decided\n"
            )
        );
    }
    assert_eq!(ran(&fixture), Vec::<String>::new());
    assert!(!default_lock(&fixture).exists(), "the lock was taken");
    let output = gate_env(&fixture, &[("CHECK_ALL_JOBS", "0")], &[]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(ran(&fixture), ["stub"]);
}

/// A run waits while another holds the lock, names it and the lock once, runs none of its checks
/// meanwhile, and runs them once the lock is released, without taking it over; it hands each check
/// its own process id as `NUC_GATE_LOCK_HOLDER` and removes it from the lock when it ends. A lock
/// whose run ended without releasing it, here one `NUC_GATE_LOCK` names, is taken over, and the
/// run says so: a `pid` file beside a lock no process holds. `nuc` asks the platform's lock, not
/// whether that process lives, so any number stands for the run that ended.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_waits_for_the_run_that_holds_the_lock_and_takes_over_one_that_ended() {
    let fixture = bash_tree(
        "gate-lock",
        &[(
            "Stub",
            "stub",
            "echo \"${NUC_GATE_LOCK_HOLDER-none}\" > canary-stub\n",
        )],
    );
    let lock = default_lock(&fixture);
    let held = HeldLock::new(&lock, std::process::id());
    let (child, lines) = gate_started(&fixture, &[]);
    let nuc = child.id();
    let waits = format!(
        "nuc gate: waits for run {} to end, which holds the lock {}",
        std::process::id(),
        lock.display()
    );
    let seen = until(&lines, "waits for run");
    assert_eq!(
        seen.as_ref().map(|seen| seen.last()),
        Ok(Some(&waits)),
        "{seen:?}"
    );
    assert_eq!(
        ran(&fixture),
        Vec::<String>::new(),
        "a check ran while it waited"
    );
    drop(held);
    let output = child.wait_with_output().expect("nuc ends");
    let rest: Vec<String> = lines.iter().collect();
    assert_eq!(code(&output), Some(0), "{rest:?}");
    assert!(
        !rest
            .iter()
            .any(|line| line.contains("takes over") || line.contains("waits")),
        "{rest:?}"
    );
    let holder = std::fs::read_to_string(fixture.root().join("canary-stub")).expect("it ran");
    assert_eq!(holder, format!("{nuc}\n"));
    assert!(lock.join("lock").is_file() && !lock.join("pid").exists());

    let elsewhere = fixture.beside("lock");
    let ended = 4_000_000_000_u32;
    std::fs::create_dir_all(&elsewhere).expect("the lock named");
    std::fs::write(elsewhere.join("pid"), format!("{ended}\n")).expect("the ended holder");
    let named = elsewhere.to_str().expect("UTF-8");
    let output = gate_env(&fixture, &[("NUC_GATE_LOCK", named)], &[]);
    let err = stderr(&output);
    let _ = std::fs::remove_dir_all(&elsewhere);
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.starts_with(&format!(
            "nuc gate: takes over the lock {named} of run {ended}, which has ended\n"
        )),
        "{err}"
    );
    assert!(!err.contains("waits"), "{err}");
}

/// A run started beneath the holder, with `NUC_GATE_LOCK_HOLDER` inherited, takes no lock: it
/// neither waits for the held lock nor touches it, and its checks see the holder it inherited.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_beneath_the_holder_takes_no_lock() {
    let fixture = bash_tree(
        "gate-beneath",
        &[(
            "Stub",
            "stub",
            "echo \"${NUC_GATE_LOCK_HOLDER-none}\" > canary-stub\n",
        )],
    );
    let lock = default_lock(&fixture);
    let pid = std::process::id();
    // Released once the run ends, or after a while, so that a run that waits wrongly ends and
    // says so.
    let held = HeldLock::new(&lock, pid);
    let (done, end) = std::sync::mpsc::channel::<()>();
    let releaser = std::thread::spawn(move || {
        let _ = end.recv_timeout(std::time::Duration::from_secs(20));
        drop(held);
    });
    let output = gate_env(&fixture, &[("NUC_GATE_LOCK_HOLDER", &pid.to_string())], &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        !err.contains("waits") && !err.contains("takes over"),
        "{err}"
    );
    let kept = std::fs::read_to_string(lock.join("pid"));
    let _ = done.send(());
    releaser.join().expect("released");
    assert_eq!(kept.expect("the holder's pid stays"), format!("{pid}\n"));
    assert_eq!(
        std::fs::read_to_string(fixture.root().join("canary-stub")).expect("it ran"),
        format!("{pid}\n")
    );
}

/// `nuc gate` installs no signal handler. Killed mid-run, it leaves its `pid` file, and the
/// operating system releases its lock: the next run takes the lock over at once, names the killed
/// run, and passes. The check writes its process id first, under a temporary name it then moves, so
/// the test kills `nuc` while it runs, not by the clock, and reads a whole id. Linux and macOS: the
/// check's `mv` and `sleep` come from `/bin`.
/// Verifies: API-gate-runs-lists-at-floor
#[cfg(unix)]
#[test]
fn gate_killed_mid_run_leaves_a_lock_the_next_run_takes_over() {
    let check = "[[ -e hold ]] || exit 0\necho $$ > started.tmp\nmv started.tmp started\n\
                 exec sleep 30\n";
    let fixture = bash_tree("gate-killed", &[("Hold", "hold", check)]);
    std::fs::write(fixture.root().join("hold"), "").expect("the check holds");
    let path = format!("{}:/bin:/usr/bin", gate_path(&fixture));
    let (mut child, _lines) = gate_started(&fixture, &[("PATH", &path)]);
    let nuc = child.id();
    let started = fixture.root().join("started");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !started.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let script = std::fs::read_to_string(&started).expect("the check runs");
    let lock = default_lock(&fixture);
    child.kill().expect("nuc is killed");
    child.wait().expect("nuc ends");
    // The check outlives nuc, the gap of a run ended by a signal to nuc alone; it is silent, so no
    // SIGPIPE ends it.
    let _ = std::process::Command::new("kill")
        .args(["-KILL", script.trim_end()])
        .status();
    assert_eq!(
        std::fs::read_to_string(lock.join("pid")).expect("the killed run's pid stays"),
        format!("{nuc}\n")
    );
    std::fs::remove_file(fixture.root().join("hold")).expect("the check passes");
    let output = gate_env(&fixture, &[("PATH", &path)], &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.starts_with(&format!(
            "nuc gate: takes over the lock {} of run {nuc}, which has ended\n",
            lock.display()
        )),
        "{err}"
    );
    assert!(!err.contains("waits"), "{err}");
    assert!(!lock.join("pid").exists(), "the lock is released");
}

/// A script that leaves a process behind which holds its output ends with the script: `nuc gate`
/// awaits the rest of its output for a moment, not until that process ends, and the check passes
/// with what it printed. The process sleeps 20 s, and the run must end well before. Linux and
/// macOS: the `sleep` comes from `/bin`.
/// Verifies: API-gate-runs-lists-at-floor
#[cfg(unix)]
#[test]
fn gate_does_not_wait_for_a_process_a_script_left_holding_its_output() {
    let check = "echo before\nsleep 20 &\necho $! > left\n";
    let fixture = bash_tree("gate-left", &[("Left", "left", check)]);
    let path = format!("{}:/bin:/usr/bin", gate_path(&fixture));
    let started = std::time::Instant::now();
    let output = gate_env(&fixture, &[("PATH", &path)], &[]);
    let took = started.elapsed();
    if let Ok(pid) = std::fs::read_to_string(fixture.root().join("left")) {
        let _ = std::process::Command::new("kill")
            .arg(pid.trim_end())
            .status();
    }
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(own(&err).starts_with("ok: Left (N s) — before\n"), "{err}");
    assert!(took < std::time::Duration::from_secs(15), "{took:?}");
}

/// An empty `NUC_GATE_LOCK` names no place: the run takes the lock in the common git directory, as
/// the runner's `${CHECK_ALL_LOCK:-}` falls back on an empty value.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_with_an_empty_lock_variable_takes_the_default_lock() {
    let fixture = bash_tree("gate-lock-empty", &[("Stub", "stub", "exit 0\n")]);
    let output = gate_env(&fixture, &[("NUC_GATE_LOCK", "")], &[]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(default_lock(&fixture).join("lock").is_file());
    assert!(
        !fixture.root().join("lock").exists(),
        "a lock in the working directory"
    );
}

/// Without `NUC_GATE_LOCK`, a run of `nuc gate` writes no file outside the repository and its git
/// directory: its lock lies in the common git directory, and the home and the temporary directory
/// it gets stay empty (Q-8). The usage line names `NUC_GATE_LOCK` as the user's own choice.
/// Verifies: SEC-checks-and-gh-spawned-directly, API-gate-runs-lists-at-floor, Q-8
#[test]
fn gate_writes_nothing_outside_the_repository_without_a_lock_named() {
    let fixture = bash_tree("gate-q8", &[("Stub", "stub", "exit 0\n")]);
    let outside = fixture.beside("outside");
    let (home, temp) = (outside.join("home"), outside.join("temp"));
    for dir in [&home, &temp] {
        std::fs::create_dir_all(dir).expect("an empty directory");
    }
    let (home_s, temp_s) = (home.to_str().expect("UTF-8"), temp.to_str().expect("UTF-8"));
    let vars = [
        ("HOME", home_s),
        ("TMPDIR", temp_s),
        ("TMP", temp_s),
        ("TEMP", temp_s),
        ("USERPROFILE", home_s),
    ];
    let before = support::snapshot(fixture.root());
    let output = gate_env(&fixture, &vars, &[]);
    let after = support::snapshot(fixture.root());
    let lock = default_lock(&fixture);
    let written = support::changed(&before, &after);
    let empty = |dir: &std::path::Path| std::fs::read_dir(dir).expect("readable").next().is_none();
    let (home_empty, temp_empty) = (empty(&home), empty(&temp));
    let _ = std::fs::remove_dir_all(&outside);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        home_empty && temp_empty,
        "written in the home or the temporary directory"
    );
    let git_dir = fixture.root().join(".git");
    for path in &written {
        assert!(
            path.starts_with(&git_dir) || path.starts_with(&lock),
            "written outside the git directory: {}",
            path.display()
        );
    }
    assert!(lock.join("lock").is_file());
    let usage = stderr(&fixture.nuc(&["gate", "--unknown"]));
    assert!(
        usage.contains("NUC_GATE_LOCK=<dir> names another place, the user's own choice")
            && !usage.contains("check-all.sh"),
        "{usage}"
    );
}

/// The `nuc.toml` of a fixture with the `[[check]]` tables given, under the first `minimum` that
/// may carry them, and the rules given.
fn declaring(rules: &str, tables: &str) -> String {
    format!(
        "minimum = \"{}\"\nrules = [{rules}]\n{tables}",
        nuc::config::TABLES_SINCE
    )
}

/// One `[[check]]` table with the label and the words of its `run`.
fn table(label: &str, run: &[&str]) -> String {
    let run: Vec<String> = run.iter().map(|word| format!("\"{word}\"")).collect();
    format!(
        "\n[[check]]\nlabel = \"{label}\"\nrun = [{}]\n",
        run.join(", ")
    )
}

/// A tree whose `nuc.toml` declares `tables` and after them the stub script `Stub`, run by bash,
/// which writes `canary-stub`, each with its step in `checks.yml`, committed.
fn declared_tree(name: &str, tables: &str) -> Fixture {
    let fixture = bash_tree(name, &[("Stub", "stub", "echo ran > canary-stub\n")]);
    let tables = format!("{tables}{}", table("Stub", &["bash", "scripts/stub.sh"]));
    fixture
        .write("nuc.toml", &declaring("", &tables))
        .write(".github/workflows/checks.yml", &steps_of(&tables));
    fixture.commit("The declared checks");
    fixture
}

/// A `checks.yml` with one step per `run` of the tables, its words in one line.
fn steps_of(tables: &str) -> String {
    let mut yml = String::from("jobs:\n  build:\n    steps:\n");
    for line in tables.lines() {
        if let Some(run) = line.strip_prefix("run = [") {
            let words: Vec<&str> = run
                .trim_end_matches(']')
                .split(", ")
                .map(|word| word.trim_matches('"'))
                .collect();
            yml.push_str(&format!("      - run: {}\n", words.join(" ")));
        }
    }
    yml
}

/// The directory `bin/` of the fixture, created, which a test puts first on the `PATH` of `nuc
/// gate` with the programs of its declared checks.
fn programs(fixture: &Fixture) -> std::path::PathBuf {
    let dir = fixture.root().join("bin");
    std::fs::create_dir_all(&dir).expect("bin/");
    dir
}

/// A copy of the `nuc` under test as the program `name` in `dir`, `.exe` appended on Windows: a
/// program of every platform, which prints `nuc <version>` for `--version` and exits 2 for a
/// command it does not know. On Unix `cp` writes it, so that no thread of the test binary holds it
/// open for writing while another test forks ([`support::write_script`]).
fn nuc_as(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let path = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    #[cfg(unix)]
    {
        let status = std::process::Command::new("cp")
            .arg(support::NUC)
            .arg(&path)
            .status()
            .expect("cp runs");
        assert!(status.success(), "nuc is copied");
    }
    #[cfg(not(unix))]
    std::fs::copy(support::NUC, &path).expect("nuc is copied");
    path
}

/// `nuc gate` with `args` on the fixture, under a `PATH` of the `dirs` given, then git alone, then
/// the directory of bash.
fn gate_with_programs(
    fixture: &Fixture,
    dirs: &[std::path::PathBuf],
    args: &[&str],
) -> std::process::Output {
    let mut all = dirs.to_vec();
    all.extend([support::git_alone(fixture), bash_dir()]);
    let path = std::env::join_paths(all).expect("a PATH");
    let mut command = vec!["gate"];
    command.extend_from_slice(args);
    fixture.nuc_with(&[("PATH", path.to_str().expect("UTF-8"))], &command)
}

/// A declared argument with a space, `$HOME`, `;`, or `*` makes `nuc.toml` unreadable: `nuc gate`
/// refuses it naming the check and the character, and exits 2 before anything runs, the runner's
/// script and the declared program alike.
/// Verifies: SEC-checks-and-gh-spawned-directly, API-command-line-explains-clauses, Q-1
#[test]
fn gate_refuses_a_declared_argument_a_shell_reads_otherwise_before_anything_runs() {
    for (arg, named) in [
        ("a b", "a space"),
        ("$HOME", "'$'"),
        (";", "';'"),
        ("*", "'*'"),
    ] {
        let fixture = declared_tree("gate-declared-odd", &table("Odd", &["record", arg]));
        #[cfg(unix)]
        support::write_script(
            &programs(&fixture).join("record"),
            "#!/bin/sh\necho ran > canary-record\n",
        );
        let output = gate_with_programs(&fixture, &[programs(&fixture)], &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{arg}: {err}");
        assert!(
            err.contains("nuc.toml:4: unreadable — the check 'Odd' passes the argument")
                && err.contains(&format!("which holds {named}"))
                && err.trim_end().ends_with("[config/toml:unreadable]"),
            "{arg}: {err}"
        );
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{arg}");
    }
}

/// A declared check with plain arguments runs after the runner's list, from the root: its program
/// receives each argument as declared. A `sh` first on the `PATH` writes a canary where anything
/// runs it, so a gate that started a shell by that name would trip; that no shell runs between is
/// decided by the structural test `the_processes_src_starts_are_git_and_the_one_nuc_gate_resolves`
/// in `tests/functional_core.rs`, since every plain argument reads alike through `sh -c`.
/// Verifies: SEC-checks-and-gh-spawned-directly, API-gate-runs-lists-at-floor
#[cfg(unix)]
#[test]
fn gate_runs_a_declared_check_with_its_arguments_as_declared_and_no_shell() {
    let args = ["--all", "a=b", "x:y,z", "%HOME%", "p/q.r", "-c"];
    let mut run = vec!["record"];
    run.extend(args);
    let fixture = declared_tree("gate-declared-args", &table("Record", &run));
    let bin = programs(&fixture);
    support::write_script(
        &bin.join("record"),
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > canary-record\necho recorded\n",
    );
    support::write_script(&bin.join("sh"), "#!/bin/sh\necho ran > canary-sh\n");
    let output = gate_with_programs(&fixture, &[bin], &[]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        own(&err).starts_with("ok: Record (N s) — recorded\nok: Stub (N s)\n"),
        "{err}"
    );
    let received = std::fs::read_to_string(fixture.root().join("canary-record")).expect("ran");
    assert_eq!(received, format!("{}\n", args.join("\n")));
    assert_eq!(ran(&fixture), ["record", "stub"]);
}

/// A declared check with `files` gets the paths git lists for its pathspecs after the words of
/// its `run`: tracked and untracked, ignored ones left out, `:!` magic read, each path one
/// argument as git wrote it, a space or a leading `-` included, and no shell between; a path the
/// work tree lacks or holds as a directory is left out, and a symlink, to a directory or dangling,
/// is kept. A pathspec
/// that matches nothing runs the check with `run` alone. A table of `label` and `run` alone runs as
/// before (a pin).
/// Verifies: SEC-checks-and-gh-spawned-directly, API-command-line-explains-clauses, Q-7
#[cfg(unix)]
#[test]
fn gate_appends_the_files_git_lists_to_a_declared_check_each_as_one_argument() {
    let tables = "\n[[check]]\nlabel = \"Lint\"\nrun = [\"record\", \"--\"]\n\
                  files = [\"*.lint\", \":!tests/\"]\n\n[[check]]\nlabel = \"None\"\n\
                  run = [\"count\", \"x\"]\nfiles = [\"*.none\"]\n\n[[check]]\n\
                  label = \"Plain\"\nrun = [\"plain\", \"y\"]\n";
    let fixture = bash_tree(
        "gate-declared-files",
        &[("Stub", "stub", "echo ran > canary-stub\n")],
    );
    fixture
        .write(
            "nuc.toml",
            &format!(
                "minimum = \"{}\"\nrules = []\n{tables}{}",
                nuc::config::KEYS_SINCE,
                table("Stub", &["bash", "scripts/stub.sh"])
            ),
        )
        .write(
            ".github/workflows/checks.yml",
            "jobs:\n  build:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n",
        )
        .write(".gitignore", "c.lint\ncanary-*\nbin/\n")
        .write("a.lint", "a\n")
        .write("tests/b.lint", "b\n")
        .write("c.lint", "c\n")
        .write("with space.lint", "s\n")
        .write("-lead.lint", "l\n");
    fixture
        .write("gone.lint", "g\n")
        .write("dir.lint", "d\n")
        .write("somedir/x.txt", "x\n");
    // A tracked symlink to a directory and a dangling one: the work tree has each as a file, since
    // a symlink is not followed (clause 9).
    std::os::unix::fs::symlink("somedir", fixture.root().join("ln.lint")).expect("a symlink");
    std::os::unix::fs::symlink("missing", fixture.root().join("dead.lint")).expect("a symlink");
    fixture.commit("The declared checks with files");
    fixture.write("new.lint", "n\n");
    // A tracked file removed from the work tree but not from the index, and one replaced by a
    // directory: git lists both, and the work tree has neither as a file (clause 9).
    std::fs::remove_file(fixture.root().join("gone.lint")).expect("removed");
    std::fs::remove_file(fixture.root().join("dir.lint")).expect("removed");
    std::fs::create_dir(fixture.root().join("dir.lint")).expect("a directory");
    let bin = programs(&fixture);
    support::write_script(
        &bin.join("record"),
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > canary-record\necho recorded\n",
    );
    support::write_script(
        &bin.join("count"),
        "#!/bin/sh\necho \"$#\" > canary-count\necho counted\n",
    );
    support::write_script(
        &bin.join("plain"),
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > canary-plain\necho plain\n",
    );
    support::write_script(&bin.join("sh"), "#!/bin/sh\necho ran > canary-sh\n");
    let output = gate_with_programs(&fixture, &[bin], &[]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    let received = std::fs::read_to_string(fixture.root().join("canary-record")).expect("ran");
    let mut lines: Vec<&str> = received.lines().collect();
    assert_eq!(lines.remove(0), "--", "{received}");
    lines.sort_unstable();
    assert_eq!(
        lines,
        [
            "-lead.lint",
            "a.lint",
            "dead.lint",
            "ln.lint",
            "new.lint",
            "with space.lint"
        ]
    );
    let count = std::fs::read_to_string(fixture.root().join("canary-count")).expect("ran");
    assert_eq!(count, "1\n");
    let plain = std::fs::read_to_string(fixture.root().join("canary-plain")).expect("ran");
    assert_eq!(plain, "y\n");
    assert_eq!(ran(&fixture), ["count", "plain", "record", "stub"]);
}

/// A tree whose `nuc.toml` declares the stub `Stub`, of the first `minimum` that
/// reads the optional keys, declares `tables`, every check held by one step `nuc gate --ci`,
/// committed.
fn keyed_tree(name: &str, tables: &str) -> Fixture {
    let fixture = bash_tree(name, &[("Stub", "stub", "echo ran > canary-stub\n")]);
    fixture
        .write(
            "nuc.toml",
            &format!(
                "minimum = \"{}\"\nrules = []\n{tables}",
                nuc::config::KEYS_SINCE
            ),
        )
        .write(
            ".github/workflows/checks.yml",
            "jobs:\n  build:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"\n",
        )
        .write(".gitignore", "canary-*\nbin/\nlog\n");
    fixture.commit("The declared checks with their keys");
    fixture
}

/// A declared check with `sensor = true` is shown as the runner shows a sensor, its first line and
/// how many follow, and its exit decides as any other check's does: exit 1 fails the gate. A
/// table of `label` and `run` alone is shown as a check (a pin).
/// Verifies: API-command-line-explains-clauses
#[cfg(unix)]
#[test]
fn gate_shows_a_declared_sensor_as_a_sensor_and_its_exit_decides() {
    let tables = "\n[[check]]\nlabel = \"Look\"\nrun = [\"look\"]\nsensor = true\n\n[[check]]\n\
                  label = \"Plain\"\nrun = [\"look\"]\n";
    let fixture = keyed_tree("gate-declared-sensor", tables);
    let bin = programs(&fixture);
    let look = |code: u8| format!("#!/bin/sh\nprintf 'one\\ntwo\\nthree\\n'\nexit {code}\n");
    support::write_script(&bin.join("look"), &look(0));
    let output = gate_with_programs(&fixture, std::slice::from_ref(&bin), &[]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.contains(
            "sensor: Look (N s) — one (+2 lines; --verbose shows them)\nok: Plain (N s) — three\n"
        ),
        "{err}"
    );
    support::write_script(&bin.join("look"), &look(1));
    let output = gate_with_programs(&fixture, &[bin], &["--only", "Look"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(err.contains("FAILED:\n  - Look\n"), "{err}");
}

/// A declared check with `alone = true` starts once every other check has ended, and nothing runs
/// beside it; two such checks run one after the other, in the order of the file, after the rest.
/// The others still run side by side.
/// Verifies: API-command-line-explains-clauses
#[cfg(unix)]
#[test]
fn gate_runs_a_declared_check_alone_after_every_other_has_ended() {
    let table = |label: &str, alone: bool| {
        let key = if alone { "alone = true\n" } else { "" };
        format!("\n[[check]]\nlabel = \"{label}\"\nrun = [\"span\", \"{label}\"]\n{key}")
    };
    let tables = [
        table("A1", true),
        table("B", false),
        table("A2", true),
        table("C", false),
    ]
    .concat();
    let fixture = keyed_tree("gate-declared-alone", &tables);
    let bin = programs(&fixture);
    let log = fixture.root().join("log");
    support::write_script(
        &bin.join("span"),
        &format!(
            "#!/bin/sh\necho \"start $1\" >> '{0}'\nsleep 1\necho \"end $1\" >> '{0}'\n",
            log.display()
        ),
    );
    let path =
        std::env::join_paths([bin, support::git_alone(&fixture), bash_dir()]).expect("a PATH");
    let output = fixture.nuc_with(
        &[
            ("PATH", path.to_str().expect("UTF-8")),
            ("NUC_GATE_JOBS", "4"),
        ],
        &["gate"],
    );
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let log = std::fs::read_to_string(&log).expect("the checks ran");
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 8, "{log}");
    // B and C side by side first, then A1 and A2, each alone, in the order of the file.
    let mut first: Vec<&str> = lines[..4].to_vec();
    first.sort_unstable();
    assert_eq!(first, ["end B", "end C", "start B", "start C"], "{log}");
    assert_eq!(
        lines[..2].iter().filter(|l| l.starts_with("start")).count(),
        2,
        "{log}"
    );
    assert_eq!(
        lines[4..],
        ["start A1", "end A1", "start A2", "end A2"],
        "{log}"
    );
}

/// `alone` or `sensor` of another value than `true` or `false` makes `nuc.toml` unreadable for
/// every command, and exits 2 before anything runs.
/// Verifies: API-command-line-explains-clauses, API-toml-minimum-rules-workflows, Q-1
#[test]
fn a_sensor_or_alone_of_another_value_is_refused_before_anything_runs() {
    for (key, cause) in [
        ("alone = \"yes\"", "'alone' is not true or false"),
        ("sensor = 1", "'sensor' is not true or false"),
    ] {
        let fixture = keyed_tree(
            "gate-declared-flag-odd",
            &format!("\n[[check]]\nlabel = \"L\"\nrun = [\"lint\"]\n{key}\n"),
        );
        for command in [&["gate"][..], &["check"]] {
            let output = fixture.nuc(command);
            let err = stderr(&output);
            assert_eq!(code(&output), Some(2), "{key} {command:?}: {err}");
            assert!(
                err.contains(cause) && err.trim_end().ends_with("[config/toml:unreadable]"),
                "{key} {command:?}: {err}"
            );
        }
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{key}");
    }
}

/// A `files` that is a string, or an empty array, makes `nuc.toml` unreadable for every command,
/// naming the check and the cause, and exits 2 before anything runs.
/// Verifies: API-command-line-explains-clauses, API-toml-minimum-rules-workflows, Q-1
#[test]
fn a_files_of_another_type_or_an_empty_one_is_refused_before_anything_runs() {
    for (files, cause) in [
        (
            "files = \"*.sh\"",
            "the check 'Lint': 'files' is not an array",
        ),
        ("files = []", "the check 'Lint' has an empty 'files'"),
    ] {
        let fixture = bash_tree(
            "gate-declared-files-odd",
            &[("Stub", "stub", "echo ran > canary-stub\n")],
        );
        fixture.write(
            "nuc.toml",
            &format!(
                "minimum = \"{}\"\nrules = []\n\n[[check]]\nlabel = \"Lint\"\n\
                 run = [\"lint\"]\n{files}\n",
                nuc::config::KEYS_SINCE
            ),
        );
        for command in [&["gate"][..], &["check"]] {
            let output = fixture.nuc(command);
            let err = stderr(&output);
            assert_eq!(code(&output), Some(2), "{files} {command:?}: {err}");
            assert!(
                err.contains(cause) && err.trim_end().ends_with("[config/toml:unreadable]"),
                "{files} {command:?}: {err}"
            );
        }
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{files}");
    }
}

/// `nuc gate` spawns the program of a declared check from the first absolute entry of the `PATH`
/// that holds it, `cargo.exe` for `cargo` on Windows: an empty entry, which names the root it runs
/// in, and a relative one each hold a `cargo` that would write a canary, or on Windows a
/// `cargo.exe` that is no program. On Windows `nuc` refuses a program `tool.cmd` before anything
/// runs.
/// Verifies: SEC-checks-and-gh-spawned-directly, Q-7
#[test]
fn gate_spawns_a_declared_program_from_an_absolute_entry_of_the_path_alone() {
    let fixture = declared_tree(
        "gate-declared-path",
        &table("Cargo", &["cargo", "--version"]),
    );
    let canary = fixture.root().join("canary-decoy");
    let decoy = format!("cargo{}", std::env::consts::EXE_SUFFIX);
    for dir in ["", "relative"] {
        let path = fixture.root().join(dir).join(&decoy);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the directory");
        #[cfg(unix)]
        support::write_script(
            &path,
            &format!("#!/bin/sh\necho ran > '{}'\n", canary.display()),
        );
        #[cfg(not(unix))]
        std::fs::write(&path, "no program").expect("written");
    }
    let bin = programs(&fixture);
    nuc_as(&bin, "cargo");
    let dirs = [
        std::path::PathBuf::new(),
        std::path::PathBuf::from("relative"),
        bin,
    ];
    let output = gate_with_programs(&fixture, &dirs, &["--verbose"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.contains(&format!(
            "\n==> Cargo (N s)\nnuc {}\n",
            env!("CARGO_PKG_VERSION")
        )),
        "{err}"
    );
    assert!(
        !canary.exists(),
        "a cargo of an empty or relative entry ran"
    );
    assert_eq!(ran(&fixture), ["stub"]);
    #[cfg(windows)]
    {
        let fixture = declared_tree("gate-declared-cmd", &table("Tool", &["tool.cmd"]));
        let output = gate_with_programs(&fixture, &[programs(&fixture)], &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{err}");
        assert!(
            err.contains("names the program 'tool.cmd', whose ending is no '.exe'"),
            "{err}"
        );
        assert_eq!(ran(&fixture), Vec::<String>::new());
    }
}

/// A declared program that names a path, a script of the repository or one in the current
/// directory, makes `nuc.toml` unreadable, and `nuc gate` exits 2 before anything runs.
/// Verifies: SEC-checks-and-gh-spawned-directly, API-command-line-explains-clauses
#[test]
fn gate_refuses_a_declared_program_named_by_a_path_before_anything_runs() {
    for program in ["scripts/x.sh", "./tool", "C:tool.exe"] {
        let fixture = declared_tree("gate-declared-path-program", &table("Path", &[program]));
        stub(&fixture, "x");
        let output = gate_with_programs(&fixture, &[], &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{program}: {err}");
        assert!(
            err.contains(&format!(
                "nuc.toml:4: unreadable — the check 'Path' names the program '{program}' by a path"
            )),
            "{program}: {err}"
        );
        assert!(
            err.trim_end().ends_with("[config/toml:unreadable]"),
            "{err}"
        );
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{program}");
    }
}

/// A declared check that fails fails the run: `nuc gate` exits 1 and names its label among the
/// failed, with what it printed; one whose program no absolute entry of the `PATH` holds fails
/// as a check that cannot run.
/// Verifies: SEC-checks-and-gh-spawned-directly, API-gate-runs-lists-at-floor, Q-1
#[test]
fn gate_fails_a_declared_check_that_fails_and_names_its_label() {
    let tables = format!(
        "{}{}",
        table("Fails", &["failing", "no-such-command"]),
        table("Missing", &["no-such-program"])
    );
    let fixture = declared_tree("gate-declared-fails", &tables);
    let bin = programs(&fixture);
    nuc_as(&bin, "failing");
    let output = gate_with_programs(&fixture, &[bin], &[]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert_eq!(stdout(&output), "", "{err}");
    assert!(err.contains("\n==> Fails (N s)\n"), "{err}");
    assert!(
        err.contains(
            "\n==> Missing (N s)\nnuc: no absolute entry of the PATH holds the program \
             'no-such-program' of the check 'Missing'\n"
        ),
        "{err}"
    );
    assert!(err.ends_with("FAILED:\n  - Fails\n  - Missing\n"), "{err}");
    assert_eq!(ran(&fixture), ["stub"]);
}

/// A declared check whose label is that of an entry of the list `nuc` carries is not decided: `nuc
/// gate` exits 2 before any check runs.
/// Verifies: API-command-line-explains-clauses
#[test]
fn gate_does_not_decide_a_declared_label_of_the_list() {
    let fixture = declared_tree("gate-declared-clash", &table("Budget check", &["record"]));
    let output = gate_with_programs(&fixture, &[], &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.contains(
            "nuc.toml:4: the check 'Budget check' carries the label of an entry of the list nuc \
             carries"
        ),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// The lines of the runner of the `--only` cases: three checks, each writing its canary, one a
/// label of two words, one red.
fn only_tree(name: &str) -> Fixture {
    bash_tree(
        name,
        &[
            ("One", "one", "echo ran > canary-one\necho first\n"),
            ("Two words", "two", "echo ran > canary-two\necho second\n"),
            (
                "Three",
                "three",
                "echo ran > canary-three\necho third\nexit 1\n",
            ),
        ],
    )
}

/// `nuc gate --only <label>` runs exactly the check of its label, a line of the runner's list or a
/// check `nuc.toml` declares: it shows that one check, the slowest, and the summary, exits as that
/// check does, and takes the lock as a full run does, with the option before or after another.
/// Verifies: API-pre-push-names-uncommitted-paths, API-gate-runs-lists-at-floor
#[test]
fn gate_only_runs_exactly_the_check_of_its_label() {
    let fixture = only_tree("gate-only");
    for (args, name, out) in [
        (&["--only", "One"][..], "one", "ok: One (N s) — first\n"),
        (
            &["--verbose", "--only", "Two words"],
            "two",
            "\n==> Two words (N s)\nsecond\n",
        ),
        (
            &["--only", "Three", "--changed"],
            "three",
            "\n==> Three (N s)\nthird\n",
        ),
    ] {
        let lock = default_lock(&fixture);
        let _ = std::fs::remove_dir_all(&lock);
        let output = gate(&fixture, true, args);
        let err = untimed(&stderr(&output));
        let red = name == "three";
        assert_eq!(
            code(&output),
            Some(if red { 1 } else { 0 }),
            "{args:?}: {err}"
        );
        assert_eq!(ran(&fixture), [name], "{args:?}: {err}");
        assert_eq!(stdout(&output), "", "{args:?}");
        let label = &args[args.iter().position(|a| *a == "--only").expect("--only") + 1];
        let summary = if red {
            format!("\nSlowest: {label}, N s; the run took N s.\nFAILED:\n  - {label}\n")
        } else {
            format!("\nSlowest: {label}, N s; the run took N s.\nAll checks passed.\n")
        };
        assert_eq!(err, format!("{out}{summary}"), "{args:?}");
        assert!(lock.join("lock").is_file(), "{args:?}: no lock taken");
        std::fs::remove_file(fixture.root().join(format!("canary-{name}"))).expect("removed");
    }
    #[cfg(unix)]
    {
        let fixture = declared_tree("gate-only-declared", &table("Record", &["record"]));
        support::write_script(
            &programs(&fixture).join("record"),
            "#!/bin/sh\necho ran > canary-record\necho recorded\n",
        );
        let output = gate_with_programs(&fixture, &[programs(&fixture)], &["--only", "Record"]);
        let err = untimed(&stderr(&output));
        assert_eq!(code(&output), Some(0), "{err}");
        assert!(err.starts_with("ok: Record (N s) — recorded\n\n"), "{err}");
        assert_eq!(ran(&fixture), ["record"]);
        std::fs::remove_file(fixture.root().join("canary-record")).expect("removed");
        let output = gate_with_programs(&fixture, &[programs(&fixture)], &["--only", "Stub"]);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        assert_eq!(ran(&fixture), ["stub"]);
    }
}

/// `--only` with a label no check carries, byte for byte, exits 2 before any check runs and before
/// the lock is taken, and names the label. So do `--only` without a label, given twice, or as
/// `--only=<label>`, with the usage, and a `nuc.toml` that cannot be read, which hides the labels
/// it declares. Two checks cannot carry one label: `nuc.toml` refuses a second.
/// Verifies: API-pre-push-names-uncommitted-paths, API-gate-runs-lists-at-floor, Q-1
#[test]
fn gate_only_does_not_decide_a_label_no_check_carries() {
    let fixture = bash_tree(
        "gate-only-undecided",
        &[
            ("One", "one", "echo ran > canary-one\n"),
            ("Three", "three", "echo ran > canary-three\n"),
        ],
    );
    let undecided = |args: &[&str], named: &str| {
        let output = gate(&fixture, true, args);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{args:?}: {err}");
        assert!(err.contains(named), "{args:?}: {err}");
        assert!(
            err.trim_end().ends_with("not decided") || named.starts_with("usage"),
            "{args:?}: {err}"
        );
        assert_eq!(stdout(&output), "", "{args:?}");
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{args:?}");
        assert!(
            !default_lock(&fixture).exists(),
            "{args:?}: the lock was taken"
        );
    };
    for label in ["Missing", "Thre", "three", "Three ", " Three", ""] {
        undecided(
            &["--only", label],
            &format!("no check carries the label '{label}'"),
        );
    }
    for args in [
        &["--only"][..],
        &["--only=Three"],
        &["--only", "Three", "--only", "Three"],
        &["--changed", "--only"],
    ] {
        undecided(
            args,
            "usage: nuc gate [--changed] [--verbose] [--findings] [--only <label>]",
        );
    }
    fixture.write("nuc.toml", "minimum = \"99.0.0\"\nrules = []\n");
    undecided(&["--only", "Three"], "the label 'Three'");
}

/// Every command reads the `[[check]]` tables, not `nuc gate` alone (Q-1): an empty `run`, a key
/// a table does not know, a table without `label`, two tables of one label, and a table under a
/// `minimum` below the first `nuc` that reads tables make `nuc.toml` unreadable to `nuc check`,
/// `nuc hook`, `nuc sense`, `nuc upgrade`, and `nuc gate`, each exiting 2 with the key
/// `[config/toml:unreadable]`; the key unknown to this `nuc` names a newer one. Under a `minimum`
/// above the running `nuc`, the same file is refused as too old.
/// Verifies: API-command-line-explains-clauses, API-toml-minimum-rules-workflows, Q-1
#[test]
fn every_command_refuses_a_check_table_no_nuc_reads() {
    let tables = [
        (
            declaring("", "\n[[check]]\nlabel = \"Empty\"\nrun = []\n"),
            "has an empty 'run'",
        ),
        (
            declaring(
                "",
                "\n[[check]]\nlabel = \"L\"\nrun = [\"x\"]\nshell = \"sh\"\n",
            ),
            "a key other than 'label', 'run', 'files', 'sensor', and 'alone' in a [[check]] table; a newer nuc may read it",
        ),
        (
            declaring("", "\n[[check]]\nrun = [\"x\"]\n"),
            "a [[check]] table without 'label'",
        ),
        (
            declaring(
                "",
                &format!("{}{}", table("Twice", &["x"]), table("Twice", &["y"])),
            ),
            "carries the label of the check on line 4",
        ),
        (
            format!("minimum = \"0.2.2\"\nrules = []\n{}", table("Old", &["x"])),
            "needs 'minimum' at 0.3.0 at least",
        ),
    ];
    let fixture = Fixture::project("declared-unreadable", CONFIG, README);
    for (toml, cause) in &tables {
        fixture.write("nuc.toml", toml);
        for args in [
            &["check"][..],
            &["hook", "pre-commit"],
            &["sense", "backlog"],
            &["upgrade", "v0.12.0"],
            &["gate"],
        ] {
            let output = fixture.nuc(args);
            let err = stderr(&output);
            assert_eq!(code(&output), Some(2), "{args:?} on {toml}: {err}");
            assert!(err.contains(cause), "{args:?} on {toml}: {err}");
            assert!(
                err.trim_end().ends_with("[config/toml:unreadable]"),
                "{args:?} on {toml}: {err}"
            );
        }
    }
    fixture.write(
        "nuc.toml",
        &format!(
            "minimum = \"99.0.0\"\nrules = []\n{}",
            table("Newer", &["x"])
        ),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(2));
    assert_eq!(ran(&fixture), Vec::<String>::new());
    assert!(
        stderr(&output).trim_end().ends_with("[config/toml:old]"),
        "{}",
        stderr(&output)
    );
}

/// The rule of the fourth list: a declared check whose program and arguments no step of
/// `checks.yml` runs is a finding naming its label, at the line of its table; a step whose `run`
/// is one line of those words, split at spaces, matches it, plain, in YAML quotes, or as a block
/// of one line; a `run` whose words hold a quote, a backslash, or a `$` matches no declared
/// check, and neither does one over more lines, one of a step with its own `shell:` or
/// `working-directory:`, nor a workflow other than `checks.yml`.
/// Verifies: SEC-checks-and-gh-spawned-directly, API-command-line-explains-clauses
#[test]
fn checks_declared_holds_each_declared_check_to_a_step_of_the_checks_workflow() {
    let toml = declaring(
        "\"checks/declared\"",
        &table("Rust formatting", &["cargo", "fmt", "--all", "--check"]),
    );
    let fixture = Fixture::project("checks-declared", &toml, README);
    let unmatched = "nuc.toml:4: checks/declared: the check 'Rust formatting' stands as no step \
                     of .github/workflows/checks.yml whose run is 'cargo fmt --all --check'";
    let steps = |run: &str| {
        format!("jobs:\n  build:\n    steps:\n      - name: Format\n        run: {run}\n")
    };
    // The adapter without its CI file: a tree without `.github/` holds no check to a step.
    fixture.write(".github/CODEOWNERS", "* @owner\n");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).starts_with(unmatched)
            && stdout(&output).ends_with("[checks/declared:unmatched]\n"),
        "{}",
        stdout(&output)
    );
    for run in [
        "cargo fmt --all --check",
        "cargo  fmt --all --check  ",
        "'cargo fmt --all --check'",
        "|\n          cargo fmt --all --check",
    ] {
        fixture.write(".github/workflows/checks.yml", &steps(run));
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(0), "{run}: {}", stdout(&output));
    }
    for run in [
        "\"cargo\" fmt --all --check",
        "cargo fmt --all '--check'",
        "cargo fmt --all --check \\",
        "cargo fmt $ALL --check",
        "cargo fmt --all",
        "|\n          cargo fmt --all\n          --check",
        "cargo fmt --all --check\n          --verbose",
        "cargo fmt --all --check\n        shell: pwsh",
        "cargo fmt --all --check\n        working-directory: sub",
    ] {
        fixture.write(".github/workflows/checks.yml", &steps(run));
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(1), "{run}: {}", stdout(&output));
        assert!(
            stdout(&output).starts_with(unmatched),
            "{run}: {}",
            stdout(&output)
        );
    }
    std::fs::remove_file(fixture.root().join(".github/workflows/checks.yml")).expect("removed");
    fixture.write(
        ".github/workflows/other.yml",
        &steps("cargo fmt --all --check"),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stdout(&output));
}

/// Only `nuc gate` executes a declared check (Q-7): on a tree that declares one whose program
/// writes a canary, `nuc check`, `nuc hook`, `nuc sense`, and `nuc upgrade` each run with the
/// program on the `PATH`, and the canary is not created; `nuc gate` then creates it.
/// Verifies: SEC-checks-and-gh-spawned-directly, Q-7
#[cfg(unix)]
#[test]
fn no_command_but_gate_runs_a_declared_check() {
    let fixture = declared_tree("declared-canary", &table("Canary", &["canary"]));
    let bin = programs(&fixture);
    support::write_script(
        &bin.join("canary"),
        "#!/bin/sh\necho ran > canary-declared\n",
    );
    let path =
        std::env::join_paths([bin, support::git_alone(&fixture), bash_dir()]).expect("a PATH");
    let path = path.to_str().expect("UTF-8");
    for args in [
        &["check"][..],
        &["hook", "pre-commit"],
        &[
            "hook",
            "pre-push",
            "origin",
            "https://example.invalid/x.git",
        ],
        &["sense", "backlog"],
        &["upgrade", "v0.12.0"],
    ] {
        let output = fixture.nuc_with(&[("PATH", path)], args);
        // Each command read the table: none refused nuc.toml, all but upgrade decided, and upgrade
        // refused only for a cause it judges after the read.
        assert!(
            !stderr(&output).contains("[config/toml:"),
            "{args:?}: {}",
            stderr(&output)
        );
        if args[0] == "upgrade" {
            // It reads nuc.toml before it asks which branch is checked out, and refuses main.
            assert_eq!(code(&output), Some(2), "{}", stderr(&output));
            assert!(
                stderr(&output).trim_end().ends_with("[upgrade/run:main]"),
                "{}",
                stderr(&output)
            );
        } else {
            assert_ne!(code(&output), Some(2), "{args:?}: {}", stderr(&output));
        }
        assert!(
            ran(&fixture).is_empty(),
            "{args:?} ran content: {}",
            stderr(&output)
        );
    }
    let output = fixture.nuc_with(&[("PATH", path)], &["gate"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(ran(&fixture), ["declared", "stub"]);
}

/// A `nuc.toml` that `nuc gate` cannot read, here one that asks for a newer `nuc`, hides the checks
/// it declares: one check under their name fails in their place with the refusal, and the run
/// exits 1, the list `nuc` carries run as before, and none of the declared checks (Q-1).
/// Verifies: API-gate-runs-lists-at-floor, API-command-line-explains-clauses, Q-1
#[test]
fn gate_fails_the_declared_checks_of_a_nuc_toml_it_cannot_read() {
    let fixture = declared_tree("gate-declared-unread", "");
    fixture.write(
        "nuc.toml",
        &format!(
            "minimum = \"99.0.0\"\nrules = []\n{}",
            table("Newer", &["x"])
        ),
    );
    let output = gate_with_programs(&fixture, &[], &[]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(
        err.contains("\n==> The checks nuc.toml declares\nnuc: nuc.toml: requires nuc 99.0.0"),
        "{err}"
    );
    assert!(
        err.trim_end()
            .ends_with("\n  - The checks nuc.toml declares"),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// `nuc gate` holds each declared check to `checks.yml` as the rule `checks/declared` does,
/// whatever `nuc.toml` turns on: a declared check no step runs as one line of its words fails with
/// the rule's finding, on the standard output and in its block, and does not run; one with its
/// step runs. A gate that ran it first would let the local gate pass what CI never runs
/// (SEC-checks-and-gh-spawned-directly §8).
/// Verifies: SEC-checks-and-gh-spawned-directly, Q-1
#[cfg(unix)]
#[test]
fn gate_fails_a_declared_check_no_step_of_ci_runs_instead_of_running_it() {
    let tables = format!(
        "{}{}",
        table("Unstepped", &["record", "a"]),
        table("Stepped", &["record", "b"])
    );
    let fixture = declared_tree("gate-declared-unstepped", &tables);
    fixture.write(
        ".github/workflows/checks.yml",
        "jobs:\n  build:\n    steps:\n      - run: record b\n      - run: bash scripts/stub.sh\n      \
         - uses: x/y@v1\n        with:\n          run: record a\n",
    );
    fixture.commit("Only one step");
    let bin = programs(&fixture);
    support::write_script(
        &bin.join("record"),
        "#!/bin/sh\necho \"$1\" >> canary-record\n",
    );
    let output = gate_with_programs(&fixture, &[bin], &[]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    let finding = "nuc.toml:4: checks/declared: the check 'Unstepped' stands as no step of \
                   .github/workflows/checks.yml whose run is 'record a'";
    assert!(
        stdout(&output).starts_with(finding)
            && stdout(&output).ends_with("[checks/declared:unmatched]\n")
            && stdout(&output).lines().count() == 1,
        "{}",
        stdout(&output)
    );
    assert!(
        err.contains(&format!("\n==> Unstepped\nnuc: {finding}")),
        "{err}"
    );
    assert!(err.ends_with("FAILED:\n  - Unstepped\n"), "{err}");
    let recorded = std::fs::read_to_string(fixture.root().join("canary-record")).expect("ran");
    assert_eq!(recorded, "b\n");
}

/// A `defaults:` of the workflow that only sets the shell to bash leaves the step `nuc gate --ci`
/// standing for the declared check, and `nuc gate` runs it; one that also sets a directory keeps
/// the step from counting, and the check fails unrun.
/// Verifies: SEC-bash-defaults-keep-the-step
#[cfg(unix)]
#[test]
fn a_defaults_of_bash_alone_leaves_the_gate_step_standing() {
    let tables = table("Recorded", &["record", "a"]);
    let fixture = declared_tree("gate-ci-bash-defaults", &tables);
    fixture.write("README.md", README);
    let bin = programs(&fixture);
    support::write_script(
        &bin.join("record"),
        "#!/bin/sh\necho \"$1\" >> canary-record\n",
    );
    let record = fixture.root().join("canary-record");
    for (defaults, counts) in [
        ("defaults:\n  run:\n    shell: bash\n", true),
        (
            "defaults:\n  run:\n    shell: bash\n    working-directory: sub\n",
            false,
        ),
    ] {
        let _ = std::fs::remove_file(&record);
        fixture.write(
            ".github/workflows/checks.yml",
            &format!(
                "{defaults}jobs:\n  gate:\n    steps:\n      \
                 - run: nuc gate --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\"\n"
            ),
        );
        fixture.write("nuc.toml", &declaring("\"checks/declared\"", &tables));
        let output = gate_with_programs(&fixture, std::slice::from_ref(&bin), &[]);
        assert_eq!(
            code(&output),
            Some(i32::from(!counts)),
            "{}",
            stderr(&output)
        );
        assert_eq!(
            stdout(&output).ends_with("[checks/declared:unmatched]\n"),
            !counts,
            "{}",
            stdout(&output)
        );
        assert_eq!(record.exists(), counts, "{defaults}");
    }
}

/// One step `nuc gate --ci` of `checks.yml` runs every declared check: `nuc check` reports none of
/// the two, and `nuc gate` runs both. With an `if:` on the step, or as `nuc gate` alone, it counts
/// for neither, and none runs.
/// Verifies: SEC-checks-and-gh-spawned-directly, API-gate-runs-lists-at-floor
#[cfg(unix)]
#[test]
fn one_step_of_nuc_gate_ci_counts_for_every_declared_check() {
    let tables = format!(
        "{}{}",
        table("First", &["record", "a"]),
        table("Second", &["record", "b"])
    );
    let fixture = declared_tree("gate-ci-step", &tables);
    fixture.write("README.md", README);
    let bin = programs(&fixture);
    support::write_script(
        &bin.join("record"),
        "#!/bin/sh\necho \"$1\" >> canary-record\n",
    );
    let ci = "nuc gate --ci \"$INTO\" \"$BASE\" \"$HEAD_SHA\"";
    let record = fixture.root().join("canary-record");
    for (run, counts) in [
        (
            format!("nuc gate\n      - run: {ci}\n        if: always()"),
            false,
        ),
        (ci.to_owned(), true),
    ] {
        fixture.write(
            ".github/workflows/checks.yml",
            &format!("jobs:\n  gate:\n    steps:\n      - run: {run}\n"),
        );
        fixture.write("nuc.toml", &declaring("\"checks/declared\"", &tables));
        let findings = if counts { 0 } else { 2 };
        let output = fixture.nuc(&["check"]);
        assert_eq!(
            code(&output),
            Some(i32::from(!counts)),
            "{}",
            stderr(&output)
        );
        assert_eq!(
            stdout(&output).lines().count(),
            findings,
            "{}",
            stdout(&output)
        );
        let output = gate_with_programs(&fixture, std::slice::from_ref(&bin), &[]);
        assert_eq!(
            code(&output),
            Some(i32::from(!counts)),
            "{}",
            stderr(&output)
        );
        assert_eq!(
            stdout(&output).lines().count(),
            findings,
            "{}",
            stdout(&output)
        );
        assert_eq!(record.exists(), counts, "{run}");
    }
    let mut recorded: Vec<String> = std::fs::read_to_string(&record)
        .expect("ran")
        .lines()
        .map(str::to_owned)
        .collect();
    recorded.sort();
    assert_eq!(recorded, ["a", "b"]);
}

/// A tree of v0.16.0 held to the list `nuc` carries, which turns on no rule, committed on `main`;
/// `nuc gate` without `--ci` finds nothing to report on `main`, whose merge base with itself is
/// its head.
fn ranged_tree(name: &str) -> Fixture {
    list_tree(name, "v0.19.0", &[])
}

/// `nuc gate --ci` hands a sensor of the list the base of the range: the tests-kept
/// sensor reports a test file deleted since `<base>` as `nuc sense tests-kept <base>` does, where a
/// run without a range reports none. No bash is on the `PATH`.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_ci_hands_a_sensor_in_process_the_base() {
    let fixture = ranged_tree("gate-ci-tests-kept");
    fixture.write(
        "tests/gone.rs",
        "#[test]\nfn gone() {\n    assert!(true);\n}\n",
    );
    fixture.commit("A test");
    let base = full(&fixture, "HEAD");
    fixture.git(&["rm", "-q", "tests/gone.rs"]);
    fixture.git(&["commit", "-q", "-m", "No test"]);
    let head = full(&fixture, "HEAD");
    let sensed = stdout(&fixture.nuc(&["sense", "tests-kept", &base]));
    assert!(sensed.contains("tests/gone.rs"), "{sensed}");
    let output = gate(
        &fixture,
        false,
        &["--ci", "main", &base, &head, "--verbose"],
    );
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.contains(&format!("\n==> Tests-kept sensor (N s)\n{sensed}")),
        "{err}"
    );
    for args in [&["--verbose"][..], &["--verbose", "--ci", "", &base, &head]] {
        let err = stderr(&gate(&fixture, false, args));
        assert!(!err.contains("tests/gone.rs"), "{args:?}: {err}");
    }
}

/// A required sensor that fails on the range alone fails `nuc gate --ci`, and passes without it.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_ci_fails_a_required_sensor_that_fails_on_the_range_alone() {
    let fixture = ranged_tree("gate-ci-required");
    let base = full(&fixture, "HEAD");
    fixture.write(
        "docs/adr/FIX-rule-y.md",
        "# FIX-rule-y: Y\n\n## Decision\n\nWe might do it.\n",
    );
    fixture.commit("A soft modal verb");
    let head = full(&fixture, "HEAD");
    let output = gate(&fixture, false, &["--ci", "main", &base, &head]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(
        err.contains("the soft modal verb \"might\" (fails)"),
        "{err}"
    );
    assert!(err.ends_with("FAILED:\n  - Plain rules check\n"), "{err}");
    let output = gate(&fixture, false, &[]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
}

/// A tree of v0.16.0 held to the list, whose fixups check takes the range of a pull request.
fn fixups_tree(name: &str) -> Fixture {
    ranged_tree(name)
}

/// An empty commit with the message `message`, given as bytes, on the branch checked out.
fn commit_bytes(fixture: &Fixture, message: &[u8]) {
    fixture.git_with_input(&["commit", "-q", "--allow-empty", "-F", "-"], message);
}

/// The template's cases of the fixups check hold for `nuc gate --ci` in-process: it exits 1 where
/// the bash does, and names each fixup by a finding on the standard output, the short hash of its
/// commit the location. No bash is on the `PATH`. An empty target and one that is not `main`, which
/// the table holds as well, pass.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_ci_judges_the_fixups_of_the_template_s_cases_in_process() {
    let mut run_ = 0;
    for line in entries(include_str!("passes/check-fixups.txt")) {
        let fields: Vec<&str> = line.split(" | ").collect();
        let [outcome, expected, name, args, history] = fields[..] else {
            panic!("a case of five fields: {line}");
        };
        run_ += 1;
        let fixture = fixups_tree(&format!("gate-ci-fixups-case-{run_}"));
        support::replay_history(&fixture, name, history);
        // A tag by its full name, since a file system that ignores case finds `HEAD` for `head`.
        let args: Vec<String> = args
            .split(' ')
            .map(|arg| match arg {
                "\"\"" => String::new(),
                "base" | "head" => format!("refs/tags/{arg}"),
                _ => arg.to_owned(),
            })
            .collect();
        let mut command = vec!["--ci"];
        command.extend(args.iter().map(String::as_str));
        let command = if args == ["-"] { &[][..] } else { &command[..] };
        let output = gate(&fixture, false, command);
        let (out, err) = (stdout(&output), stderr(&output));
        if outcome == "pass" {
            assert_eq!(code(&output), Some(0), "{name}: {err}");
            assert_eq!(out, "", "{name}");
            for datum in expected.split(" @ ").skip(1) {
                assert!(
                    err.contains(&format!("commits judged: {datum},")),
                    "{name}: {err}"
                );
            }
            continue;
        }
        assert_eq!(code(&output), Some(1), "{name}: {err}");
        assert!(
            err.ends_with("FAILED:\n  - Fixups check\n"),
            "{name}: {err}"
        );
        for subject in expected.split(" @ ").skip(1) {
            let log = stdout(&fixture.git(&["log", "--format=%h %s", "HEAD"]));
            let hash = log
                .lines()
                .find(|line| line.ends_with(&format!("! {subject}")))
                .and_then(|line| line.split(' ').next())
                .expect("the fixup's commit");
            assert!(
                out.lines().any(
                    |line| line.starts_with(&format!("{hash}: history/fixups: '"))
                        && line.contains(&format!("! {subject}': "))
                        && line.ends_with(" [history/fixups:fixup]")
                ),
                "{name}: {subject} is not named: {out}"
            );
        }
    }
    assert!(run_ > 14, "the cases of the table: {run_}");
}

/// Each prefix with its blank at the start of a subject is one finding, and a subject that names
/// one otherwise is none. The same range passes into any branch but `main`.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_ci_finds_each_prefix_with_its_blank_at_the_start_alone() {
    let fixture = fixups_tree("gate-ci-fixups-prefixes");
    let base = full(&fixture, "HEAD");
    for subject in [
        "fixup! x",
        "squash! x",
        "amend! x",
        "fixup!x",
        "a fixup! x",
        "Fixup! x",
    ] {
        commit_bytes(&fixture, subject.as_bytes());
    }
    let output = gate(&fixture, false, &["--ci", "main", &base, "HEAD"]);
    let out = stdout(&output);
    assert_eq!(code(&output), Some(1), "{out}");
    let subjects: Vec<&str> = out
        .lines()
        .map(|line| line.split('\'').nth(1).expect("a subject"))
        .collect();
    assert_eq!(subjects, ["amend! x", "squash! x", "fixup! x"]);
    for target in ["feat/x", ""] {
        let output = gate(&fixture, false, &["--ci", target, &base, "HEAD"]);
        assert_eq!(code(&output), Some(0), "{target}: {}", stderr(&output));
        assert_eq!(stdout(&output), "", "{target}");
    }
}

/// A base or a head that names no commit, a blob among them, fails the check with the target
/// `main`, and the check names it; into another branch it passes.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_ci_fails_the_fixups_check_on_a_ref_that_names_no_commit() {
    let fixture = fixups_tree("gate-ci-fixups-refs");
    for (base, head, named) in [
        ("nowhere", "HEAD", "'nowhere'"),
        ("HEAD", "nowhere", "'nowhere'"),
        ("", "HEAD", "''"),
        ("-x", "HEAD", "'-x'"),
        ("HEAD:README.md", "HEAD", "'HEAD:README.md'"),
    ] {
        let output = gate(&fixture, false, &["--ci", "main", base, head]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(1), "{named}: {err}");
        assert!(
            err.contains(&format!("nuc: {named} names no commit")),
            "{named}: {err}"
        );
        assert_eq!(stdout(&output), "", "{named}");
        // Into another branch the fixups check passes; the sensors of the list that read the base
        // fail on it by their own refusal.
        let output = gate(&fixture, false, &["--ci", "feat/x", base, head]);
        let err = stderr(&output);
        assert!(err.contains("ok: Fixups check ("), "{named}: {err}");
        assert!(!err.contains("  - Fixups check\n"), "{named}: {err}");
    }
}

/// A subject that is no UTF-8, and a repository whose configuration asks for another log encoding,
/// change no verdict: `nuc gate --ci` exits as the template's script does on the same range. But
/// where the encoding leaves an incomplete UTF-8 sequence before the line feed, bash in a UTF-8
/// locale loses the commit, and `nuc` still finds it, as bash does in the C locale.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_ci_judges_a_subject_in_any_encoding_as_the_bash_does() {
    for (n, (message, found)) in [
        (&b"fixup! caf\xe9 au lait"[..], true),
        (b"caf\xe9 fixup! x", false),
    ]
    .into_iter()
    .enumerate()
    {
        for encoding in ["", "ISO-8859-1", "UTF-16"] {
            let fixture = fixups_tree(&format!("gate-ci-fixups-bytes-{n}-{encoding}"));
            let base = full(&fixture, "HEAD");
            commit_bytes(&fixture, message);
            if !encoding.is_empty() {
                fixture.git(&["config", "i18n.logOutputEncoding", encoding]);
            }
            let output = gate(&fixture, false, &["--ci", "main", &base, "HEAD"]);
            let exit = i32::from(found);
            assert_eq!(code(&output), Some(exit), "{encoding}: {}", stderr(&output));
            assert_eq!(stdout(&output).lines().count(), usize::from(found));
        }
    }
    let fixture = fixups_tree("gate-ci-fixups-bytes-end");
    let base = full(&fixture, "HEAD");
    commit_bytes(&fixture, b"fixup! caf\xe9");
    fixture.git(&["config", "i18n.logOutputEncoding", "ISO-8859-1"]);
    let output = gate(&fixture, false, &["--ci", "main", &base, "HEAD"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
}

/// `nuc explain history/fixups` gives its reason, while a `nuc.toml` that lists it names an unknown
/// rule, since it is no rule of `nuc check`.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn history_fixups_is_explained_and_is_no_rule_of_nuc_toml() {
    let fixture = Fixture::project(
        "contract-history-fixups",
        "minimum = \"0.0.0\"\nrules = [\"history/fixups\"]\n",
        README,
    );
    let output = fixture.nuc(&["explain", "history/fixups"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).starts_with("history/fixups: "));
    let output = fixture.nuc(&["check"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.contains("history/fixups") && err.contains("[config/toml:unknown]"),
        "{err}"
    );
}

/// `--ci` without its three values, given twice, or beside `--changed`, in either order, is not
/// decided: the usage stands on the standard error, and nothing runs. `--only` beside it is
/// decided ([`gate_ci_only_runs_its_subset_and_names_what_it_leaves`]).
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn gate_does_not_decide_ci_without_its_values_twice_or_beside_changed() {
    let fixture = list_tree("gate-ci-refused", "v0.19.0", &[]);
    for args in [
        &["--ci"][..],
        &["--ci", "main"],
        &["--ci", "main", "b"],
        &["--verbose", "--ci", "main", "b"],
        &["--ci", "main", "b", "h", "x"],
        &["--ci", "main", "b", "h", "--ci", "main", "b", "h"],
        &["--ci", "", "", "", "--ci", "", "", ""],
        &["--ci", "main", "b", "h", "--changed"],
        &["--changed", "--ci", "main", "b", "h"],
        &["--changed", "--ci", "", "", ""],
    ] {
        let output = gate(&fixture, true, args);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{args:?}: {err}");
        assert!(err.contains(nuc::gate::USAGE), "{args:?}: {err}");
        assert_eq!(stdout(&output), "", "{args:?}");
    }
    assert!(nuc::gate::USAGE.contains("--ci <target> <base> <head>"));
}

/// `nuc gate --ci` with `--only`, once or more, in either order with `--ci`, runs exactly the
/// checks of its labels and names on the standard error the checks it leaves to other jobs. A
/// label given twice is not decided, and so is `--only` given twice without `--ci`.
/// Verifies: SEC-checks-and-gh-spawned-directly, API-gate-runs-lists-at-floor
#[test]
fn gate_ci_only_runs_its_subset_and_names_what_it_leaves() {
    let fixture = only_tree("gate-ci-only");
    for args in [
        &["--ci", "", "", "", "--only", "One", "--only", "Two words"][..],
        &["--only", "One", "--ci", "", "", "", "--only", "Two words"],
    ] {
        let output = gate(&fixture, true, args);
        let err = untimed(&stderr(&output));
        assert_eq!(code(&output), Some(0), "{args:?}: {err}");
        assert_eq!(ran(&fixture), ["one", "two"], "{args:?}: {err}");
        assert!(
            err.starts_with("nuc gate: --only leaves "),
            "{args:?}: {err}"
        );
        let left = err.lines().next().expect("a line");
        assert!(left.ends_with(" Three"), "{left}");
        assert!(!left.contains("Documentation consistency"), "{left}");
        assert!(
            !left.contains("One") && !left.contains("Two words"),
            "{left}"
        );
        for name in ["one", "two"] {
            std::fs::remove_file(fixture.root().join(format!("canary-{name}"))).expect("removed");
        }
    }
    for (args, named) in [
        (
            &["--ci", "", "", "", "--only", "One", "--only", "One"][..],
            "the label 'One' is given twice",
        ),
        (&["--only", "One", "--only", "Three"], "usage: nuc gate"),
        (
            &["--ci", "", "", "", "--only", "One", "--only", "Nowhere"],
            "no check carries the label 'Nowhere'",
        ),
    ] {
        let output = gate(&fixture, true, args);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{args:?}: {err}");
        assert!(err.contains(named), "{args:?}: {err}");
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{args:?}");
    }
}

/// Under `--ci` with `--only`, a declared check the run leaves out is still held to
/// `checks.yml`: where no job runs it, by its words or its label, the run fails it with the
/// finding of `checks/declared`, and runs it not. A split whose jobs together name every declared
/// check passes.
/// Verifies: SEC-checks-and-gh-spawned-directly
#[test]
fn gate_ci_only_holds_every_declared_check_to_some_job() {
    let fixture = only_tree("gate-ci-only-held");
    let split = |labels: &[&[&str]]| {
        let mut yml = String::from("jobs:\n");
        for (n, labels) in labels.iter().enumerate() {
            let only: Vec<String> = labels.iter().map(|l| format!(" --only '{l}'")).collect();
            yml.push_str(&format!(
                "  j{n}:\n    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"{}\n",
                only.concat()
            ));
        }
        yml
    };
    fixture.write(
        ".github/workflows/checks.yml",
        &split(&[&["One"], &["Two words"]]),
    );
    let output = gate(&fixture, true, &["--ci", "", "", "", "--only", "One"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert_eq!(ran(&fixture), ["one"], "{err}");
    assert!(
        stdout(&output).contains("[checks/declared:unmatched]"),
        "{}",
        stdout(&output)
    );
    assert!(err.contains("FAILED:\n  - Three\n"), "{err}");
    std::fs::remove_file(fixture.root().join("canary-one")).expect("removed");
    fixture.write(
        ".github/workflows/checks.yml",
        &split(&[&["One"], &["Two words", "Three"]]),
    );
    let output = gate(&fixture, true, &["--ci", "", "", "", "--only", "One"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert_eq!(ran(&fixture), ["one"], "{err}");
}

/// The copy of the last runner under `tests/runners/`, restored, is the blob
/// `support::gate::LAST_RUNNER` names, and it is the only copy there.
/// Verifies: API-gate-runs-lists-at-floor
#[test]
fn each_copy_of_a_template_runner_file_is_the_blob_of_its_release() {
    let dir = support::sources::root().join("tests/runners");
    let mut copies: Vec<String> = std::fs::read_dir(&dir)
        .expect("tests/runners/ is read")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    copies.sort();
    let (copy, path, blob) = support::gate::LAST_RUNNER;
    assert_eq!(copies, [copy]);
    let fixture = Fixture::new("runner-copies");
    let text = support::gate::runner_copy(copy);
    let output = fixture.git_with_input(&["hash-object", "--stdin"], text.as_bytes());
    assert_eq!(
        stdout(&output).trim(),
        blob,
        "tests/runners/{copy} is not {path}"
    );
}

/// A project on another host deletes `.github/`: with the rules of the adapter and
/// `checks/declared` on, `nuc gate` and `nuc gate --ci` pass, run each declared check, and say
/// once on the standard error that no CI file is read; `nuc check` says so once too. With
/// `.github/` and without `checks.yml`, the gate fails each declared check, as before.
/// Verifies: API-tree-without-adapter-reports-nothing
#[test]
fn gate_on_a_tree_without_the_adapter_runs_every_declared_check_and_notes_it_once() {
    const NOTE: &str = "the tree has no .github/";
    let fixture = Fixture::new("gate-without-adapter");
    script(&fixture, "one", "echo ran > canary-one\necho first\n");
    let rules = "\"checks/declared\", \"github/check-lists\", \"github/opens-no-issue\", \
                 \"github/template-identity\"";
    fixture
        .write("README.md", README)
        .write("docs/ARCHITECTURE.md", OVERVIEW)
        .write(
            "nuc.toml",
            &declaring(rules, &table("One", &["bash", "scripts/one.sh"])),
        );
    fixture.commit("Another host");
    for args in [&[][..], &["--ci", "", "", ""]] {
        let output = gate(&fixture, true, args);
        let err = untimed(&stderr(&output));
        assert_eq!(code(&output), Some(0), "{args:?}: {err}");
        assert_eq!(ran(&fixture), ["one"], "{args:?}: {err}");
        assert_eq!(err.matches(NOTE).count(), 1, "{args:?}: {err}");
        std::fs::remove_file(fixture.root().join("canary-one")).expect("removed");
    }
    let output = fixture.nuc(&["check"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}{}", stdout(&output));
    assert_eq!(err.matches(NOTE).count(), 1, "{err}");
    fixture.write(".github/CODEOWNERS", "* @owner\n");
    fixture.commit("The adapter without its CI file");
    let output = gate(&fixture, true, &[]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(ran(&fixture).is_empty(), "{err}");
    assert_eq!(err.matches(NOTE).count(), 0, "{err}");
}

/// Under `--ci` with `--only` and `github/check-lists` on, a split of `checks.yml` whose jobs miss
/// an entry of the list fails the run with `[github/check-lists:missed]`, and a label of `--only`
/// in `checks.yml` that names no check fails it with `[github/check-lists:label]`, once though two
/// jobs name it. `nuc check` on the same tree reports both rules, `checks/declared` among them.
/// Verifies: API-check-lists-hold-all-gates, SEC-checks-and-gh-spawned-directly
#[test]
fn gate_ci_only_fails_an_entry_of_the_list_no_job_runs() {
    let fixture = only_tree("gate-ci-only-missed");
    let rules = "\"github/check-lists\", \"checks/declared\"";
    let tables: String = [("One", "one"), ("Two words", "two"), ("Three", "three")]
        .iter()
        .map(|(label, name)| table(label, &["bash", &format!("scripts/{name}.sh")]))
        .collect();
    let guide =
        "# Contributing\n\n<!-- required-checks -->\n- `a`\n- `b`\n<!-- /required-checks -->\n";
    let step = |labels: &[&str]| {
        let only: Vec<String> = labels.iter().map(|l| format!(" --only '{l}'")).collect();
        format!(
            "    steps:\n      - run: nuc gate --ci \"$A\" \"$B\" \"$C\"{}\n",
            only.concat()
        )
    };
    fixture
        .write("nuc.toml", &declaring(rules, &tables))
        .write("CONTRIBUTING.md", guide)
        .write(
            ".github/workflows/checks.yml",
            &format!(
                "jobs:\n  a:\n{}  b:\n{}",
                step(&["One", "Two words", "Nowhere"]),
                step(&["Three", "Nowhere"])
            ),
        );
    fixture.commit("A split that misses an entry");
    let output = gate(&fixture, true, &["--ci", "", "", "", "--only", "One"]);
    let err = untimed(&stderr(&output));
    let out = stdout(&output);
    assert_eq!(code(&output), Some(1), "{err}");
    assert_eq!(ran(&fixture), ["one"], "{err}");
    assert!(out.contains("[github/check-lists:missed]"), "{out}");
    assert_eq!(
        out.matches("[github/check-lists:label]").count(),
        1,
        "{out}"
    );
    let output = fixture.nuc(&["check"]);
    let out = stdout(&output);
    assert_eq!(code(&output), Some(1), "{out}");
    assert!(out.contains("[github/check-lists:missed]"), "{out}");
    assert!(!out.contains("[checks/declared:"), "{out}");
}

/// A template tree whose base holds one `NUC-` ADR and `AGENTS.md`, its blob list written right
/// by `nuc blobs`, and `docs/base-blobs` on.
fn base_tree(name: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/base-blobs\"]\n";
    let fixture = Fixture::project(name, config, README);
    let (a, b) = (cat_id("NUC", "a-rule"), cat_id("NUC", "b-rule"));
    fixture
        .write(&format!("docs/adr/{b}.md"), &format!("# {b}: B\n"))
        .write(&format!("docs/adr/{a}.md"), &format!("# {a}: A\n"))
        .write("AGENTS.md", "# Agents\n")
        .write("docs/adr/NUC.blobs", "stale\n");
    fixture
}

/// After a change of a `NUC-` ADR, `nuc blobs docs/adr/NUC.blobs` writes the list `docs/base-blobs`
/// holds, one line a file in the byte order of the names and `AGENTS.md` last, says so on the
/// standard error alone, and says the list is right when it runs again; the fix of the rule names
/// the command.
/// Verifies: API-blob-lists-pinned-at-floor
#[test]
fn nuc_blobs_writes_the_base_list_that_base_blobs_holds() {
    let fixture = base_tree("blobs-base");
    let (a, b) = (cat_id("NUC", "a-rule"), cat_id("NUC", "b-rule"));
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stdout(&output));
    assert!(
        stdout(&output).contains("the template rewrites the list: nuc blobs docs/adr/NUC.blobs"),
        "{}",
        stdout(&output)
    );
    let output = fixture.nuc(&["blobs", "docs/adr/NUC.blobs"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("docs/adr/NUC.blobs written"),
        "{}",
        stderr(&output)
    );
    let hash = |path: &str| {
        stdout(&fixture.git(&["hash-object", "--", path]))
            .trim()
            .to_owned()
    };
    let list = std::fs::read_to_string(fixture.root().join("docs/adr/NUC.blobs")).expect("read");
    assert_eq!(
        list,
        format!(
            "{} {a}.md\n{} {b}.md\n{} AGENTS.md\n",
            hash(&format!("docs/adr/{a}.md")),
            hash(&format!("docs/adr/{b}.md")),
            hash("AGENTS.md")
        )
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));

    fixture.write(&format!("docs/adr/{a}.md"), &format!("# {a}: A, changed\n"));
    assert_eq!(code(&fixture.nuc(&["check"])), Some(1));
    let output = fixture.nuc(&["blobs", "docs/adr/NUC.blobs"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(code(&fixture.nuc(&["check"])), Some(0));
    let output = fixture.nuc(&["blobs", "docs/adr/NUC.blobs"]);
    assert!(
        stderr(&output).contains("is already right"),
        "{}",
        stderr(&output)
    );
}

/// `nuc blobs .githooks/nuc.blobs` rewrites only the blob lines, so that `hooks/pin` passes where
/// the hooks are the shims of the list's release and fails where a hook was edited.
/// Verifies: API-blob-lists-pinned-at-floor
#[test]
fn nuc_blobs_rewrites_only_the_blob_lines_of_the_hooks_pin() {
    let release = support::SHIMS_RELEASE;
    let config = format!("minimum = \"{release}\"\nrules = [\"hooks/pin\"]\n");
    let fixture = Fixture::project("blobs-hooks", &config, README);
    let zero = "0".repeat(40);
    let mut list = format!("# The pin\r\nrelease v{release}\n");
    for (hook, shim) in support::SHIMS {
        fixture.write(&format!(".githooks/{hook}"), shim);
        list.push_str(&format!("{zero} {hook}\n"));
    }
    let row = nuc::pin::shims(release).expect("a row of the shims' release");
    for rule in row.rules {
        list.push_str(&format!("rule {rule}\n"));
    }
    fixture.write(".githooks/nuc.blobs", &list);
    assert_eq!(code(&fixture.nuc(&["check"])), Some(1));
    let output = fixture.nuc(&["blobs", ".githooks/nuc.blobs"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let written =
        std::fs::read_to_string(fixture.root().join(".githooks/nuc.blobs")).expect("read");
    let expected: String = list
        .split_inclusive('\n')
        .map(|line| match line.strip_prefix(&format!("{zero} ")) {
            Some(rest) => {
                let hook = rest.trim_end();
                let blob =
                    stdout(&fixture.git(&["hash-object", "--", &format!(".githooks/{hook}")]));
                format!("{} {rest}", blob.trim())
            }
            None => line.to_owned(),
        })
        .collect();
    assert_eq!(written, expected);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));

    fixture.write(".githooks/pre-push", "#!/bin/sh\nexit 0\n");
    let output = fixture.nuc(&["blobs", ".githooks/nuc.blobs"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(1),
        "an edited hook passed: {}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("[hooks/pin:"),
        "{}",
        stdout(&output)
    );
}

/// Each refusal of `nuc blobs` exits 2 with its key and leaves the list as it was.
/// Verifies: API-blob-lists-pinned-at-floor
#[test]
fn each_refusal_of_nuc_blobs_exits_2_with_its_key_and_writes_nothing() {
    let zero = "0".repeat(40);
    let fixture = Fixture::project("blobs-refusals", CONFIG, README);
    let refused = |args: &[&str], key: &str| {
        let before = std::fs::read(fixture.root().join(".githooks/nuc.blobs")).ok();
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(2), "{args:?}: {}", stderr(&output));
        assert!(
            stderr(&output).trim_end().ends_with(key),
            "{args:?}: {}",
            stderr(&output)
        );
        let after = std::fs::read(fixture.root().join(".githooks/nuc.blobs")).ok();
        assert_eq!(before, after, "{args:?} wrote the list");
    };
    refused(&["blobs"], "[blobs/run:usage]");
    refused(&["blobs", "a", "b"], "[blobs/run:usage]");
    refused(&["blobs", "nuc.toml"], "[blobs/run:usage]");
    refused(&["blobs", ".githooks/nuc.blobs"], "[blobs/run:missing]");
    fixture.write(
        ".githooks/nuc.blobs",
        &format!("release v0.16.0\n{zero} pre-push\n"),
    );
    refused(&["blobs", ".githooks/nuc.blobs"], "[blobs/run:missing]");
    fixture.write(".githooks/pre-push", "#!/bin/sh\n");
    fixture.write(
        ".githooks/nuc.blobs",
        &format!("release v0.16.0\n{zero} pre-push\nodd line\n"),
    );
    refused(&["blobs", ".githooks/nuc.blobs"], "[blobs/run:unreadable]");
    fixture.write(
        ".githooks/nuc.blobs",
        &format!("release v0.16.0\n{zero} pre-push\n"),
    );
    fixture.write(".gitattributes", ".githooks/pre-push filter=bait\n");
    fixture.git(&["config", "filter.bait.clean", "cat"]);
    refused(&["blobs", ".githooks/nuc.blobs"], "[blobs/run:hash]");
}

/// `nuc blobs` writes through no symbolic link: a list that is one, dangling out of the
/// repository or naming a file in it, or under a directory that is one, is refused keyed
/// `missing`, and nothing is written there or where the link points (Q-8); a base without a
/// `NUC-` ADR is refused, not written empty.
/// Verifies: API-blob-lists-pinned-at-floor, Q-8
#[cfg(unix)]
#[test]
fn nuc_blobs_writes_through_no_link_and_lists_no_empty_base() {
    let outside = Fixture::new("blobs-outside");
    let escaped = outside.root().join("escaped");
    let fixture = base_tree("blobs-links");
    let refused = |what: &str| {
        let output = fixture.nuc(&["blobs", "docs/adr/NUC.blobs"]);
        assert_eq!(code(&output), Some(2), "{what}: {}", stderr(&output));
        assert!(
            stderr(&output).trim_end().ends_with("[blobs/run:missing]"),
            "{what}: {}",
            stderr(&output)
        );
    };
    let list = fixture.root().join("docs/adr/NUC.blobs");
    std::fs::remove_file(&list).expect("the list removed");
    std::os::unix::fs::symlink(&escaped, &list).expect("a dangling link");
    refused("a dangling link");
    assert!(!escaped.exists(), "nuc blobs wrote outside the repository");
    std::fs::remove_file(&list).expect("the link removed");
    std::os::unix::fs::symlink("../../AGENTS.md", &list).expect("a link into the repository");
    refused("a link to AGENTS.md");
    assert_eq!(
        std::fs::read_to_string(fixture.root().join("AGENTS.md")).expect("AGENTS.md"),
        "# Agents\n"
    );
    let hooks = fixture.root().join(".githooks");
    outside.write("hooks/nuc.blobs", "release v0.16.0\n");
    std::os::unix::fs::symlink(outside.root().join("hooks"), &hooks).expect("a linked directory");
    let output = fixture.nuc(&["blobs", ".githooks/nuc.blobs"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).trim_end().ends_with("[blobs/run:missing]"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        std::fs::read_to_string(outside.root().join("hooks/nuc.blobs")).expect("the list outside"),
        "release v0.16.0\n"
    );
    let empty = Fixture::project("blobs-empty-base", CONFIG, README);
    empty
        .write("AGENTS.md", "# Agents\n")
        .write("docs/adr/README.md", "# ADRs\n");
    let output = empty.nuc(&["blobs", "docs/adr/NUC.blobs"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).trim_end().ends_with("[blobs/run:missing]"),
        "{}",
        stderr(&output)
    );
    assert!(!empty.root().join("docs/adr/NUC.blobs").exists());
}

/// What stands beside a list where `nuc blobs` or `nuc budget --lower` would write its file beside
/// it: a symbolic link out of the repository, a regular file, or a directory.
#[cfg(unix)]
#[derive(Clone, Copy, Debug)]
enum Beside {
    Link,
    File,
    Dir,
}

/// Puts `what` at `beside`, a link to `victim`; runs `run`, which must refuse with exit 2 ending
/// in `key` and naming the path that stands beside; and checks that neither the list at `list`,
/// still a file of its own, nor the path beside, nor the link's target changed (Q-8).
#[cfg(unix)]
fn refused_beside(
    what: Beside,
    rel: &str,
    list: &std::path::Path,
    victim: &std::path::Path,
    key: &str,
    run: &dyn Fn() -> std::process::Output,
) {
    let mut beside = list.as_os_str().to_owned();
    beside.push(".nuc-tmp");
    let beside = std::path::PathBuf::from(beside);
    std::fs::write(victim, "outside\n").expect("the outside file");
    match what {
        Beside::Link => std::os::unix::fs::symlink(victim, &beside).expect("the link"),
        Beside::File => std::fs::write(&beside, "standing\n").expect("the file"),
        Beside::Dir => std::fs::create_dir_all(beside.join("in")).expect("the directory"),
    }
    let before = std::fs::read(list).expect("the list");
    let output = run();
    let err = stderr(&output);
    assert_eq!(
        std::fs::read_to_string(victim).expect("the outside file"),
        "outside\n",
        "{what:?}: written outside the repository, exit {:?}: {err}",
        code(&output)
    );
    assert_eq!(code(&output), Some(2), "{what:?}: {err}");
    assert!(
        err.contains(&format!("{rel}.nuc-tmp: stands beside {rel},")),
        "{what:?}: {err}"
    );
    assert!(err.trim_end().ends_with(key), "{what:?}: {err}");
    let meta = std::fs::symlink_metadata(list).expect("the list");
    assert!(meta.is_file(), "{what:?}: the list is no file of its own");
    assert_eq!(std::fs::read(list).expect("the list"), before, "{what:?}");
    match what {
        Beside::Link => {
            assert!(std::fs::symlink_metadata(&beside).is_ok_and(|meta| meta.is_symlink()));
            std::fs::remove_file(&beside).expect("the link removed");
        }
        Beside::File => {
            assert_eq!(
                std::fs::read_to_string(&beside).expect("the file"),
                "standing\n"
            );
            std::fs::remove_file(&beside).expect("the file removed");
        }
        Beside::Dir => {
            assert!(beside.join("in").is_dir(), "{what:?}");
            std::fs::remove_dir_all(&beside).expect("the directory removed");
        }
    }
}

/// `nuc blobs` writes through no path that stands beside its list, where it makes the file it
/// renames over the list: a link there out of the repository, a file, or a directory refuses the
/// run before it writes, keyed `unreadable`, and nothing changes, neither the list nor the link's
/// target (Q-8). Once the path is gone, the list is written.
/// Verifies: API-blob-lists-pinned-at-floor, Q-8
#[cfg(unix)]
#[test]
fn nuc_blobs_writes_through_no_path_that_stands_beside_its_list() {
    let zero = "0".repeat(40);
    let outside = Fixture::new("blobs-beside-outside");
    let victim = outside.root().join("victim");
    let fixture = base_tree("blobs-beside");
    fixture.write(".githooks/pre-push", "#!/bin/sh\n").write(
        ".githooks/nuc.blobs",
        &format!("release v0.16.0\n{zero} pre-push\n"),
    );
    for (list, what) in [
        ("docs/adr/NUC.blobs", Beside::Link),
        (".githooks/nuc.blobs", Beside::Link),
        ("docs/adr/NUC.blobs", Beside::File),
        ("docs/adr/NUC.blobs", Beside::Dir),
    ] {
        refused_beside(
            what,
            list,
            &fixture.root().join(list),
            &victim,
            "[blobs/run:unreadable]",
            &|| fixture.nuc(&["blobs", list]),
        );
    }
    for list in ["docs/adr/NUC.blobs", ".githooks/nuc.blobs"] {
        let output = fixture.nuc(&["blobs", list]);
        assert_eq!(code(&output), Some(0), "{list}: {}", stderr(&output));
        assert!(stderr(&output).contains("written"), "{}", stderr(&output));
        assert!(!fixture.root().join(format!("{list}.nuc-tmp")).exists());
    }
}

/// A template tree for `nuc budget --lower`: `TEMPLATE-SETUP.md`, the two budget rules on,
/// `AGENTS.md` of two words, and the `NUC-` ADRs `nuc` reads the rule text of, each with a Decision
/// of `decision` words and an Enforcement of one.
fn budget_tree(name: &str, adrs: &[(&str, String, usize)]) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"budget/list\", \"budget/size\"]\n";
    let fixture = Fixture::project(name, config, README);
    fixture
        .write("TEMPLATE-SETUP.md", "# Setup\n")
        .write("AGENTS.md", "# Agents\n");
    for (slug, status, decision) in adrs {
        let id = cat_id("NUC", slug);
        let words = vec!["word"; *decision].join(" ");
        fixture.write(
            &format!("docs/adr/{id}.md"),
            &format!(
                "# {id}: T\n\n- **Status:** {status}\n\n## Decision\n\n{words}\n\n## Enforcement\n\n\
                 end\n"
            ),
        );
    }
    fixture
}

fn budget_list(fixture: &Fixture) -> String {
    std::fs::read_to_string(fixture.root().join("docs/budget.txt")).expect("the list is read")
}

/// After a cut of a `NUC-` ADR, `nuc budget --lower` lowers its line to the new count and exits 0
/// with nothing on the standard output; `budget/size` passes then, and a second run finds the
/// list right.
/// Verifies: API-budget-silent-on-derived-trees
#[test]
fn nuc_budget_lower_lowers_the_line_of_a_cut_and_budget_size_passes() {
    let fixture = budget_tree("budget-cut", &[("a-rule", "🟢 accepted".to_owned(), 3)]);
    let a = cat_id("NUC", "a-rule");
    fixture.write(
        "docs/budget.txt",
        &format!("# The counts\n\n2 AGENTS.md\n9 docs/adr/{a}.md\n"),
    );
    let output = fixture.nuc(&["check"]);
    assert!(
        stdout(&output).contains("[budget/size:under]"),
        "{}",
        stdout(&output)
    );
    let output = fixture.nuc(&["budget", "--lower"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let err = stderr(&output);
    assert!(
        err.contains(&format!("lowered docs/adr/{a}.md from 9 to 4")),
        "{err}"
    );
    assert!(err.contains("docs/budget.txt written"), "{err}");
    assert_eq!(
        budget_list(&fixture),
        format!("# The counts\n\n2 AGENTS.md\n4 docs/adr/{a}.md\n")
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
    let output = fixture.nuc(&["budget", "--lower"]);
    assert_eq!(code(&output), Some(0));
    assert!(
        stderr(&output).contains("is already right"),
        "{}",
        stderr(&output)
    );
}

/// With a rise and a cut in one change, only the cut's line moves: the rise and an item without a
/// line are findings on the standard output, as the budget rules give them, and the run exits 1.
/// The lines of a deleted item and of a superseded `NUC-` ADR go; a malformed line, a line of an
/// item two lines name, a count with a leading zero, comments, and blank lines stay.
/// Verifies: API-budget-silent-on-derived-trees
#[test]
fn nuc_budget_lower_moves_only_cuts_and_names_each_rise() {
    let fixture = budget_tree(
        "budget-rise",
        &[
            ("a-rule", "🟢 accepted".to_owned(), 3),
            ("b-rule", "🟢 accepted".to_owned(), 1),
            (
                "c-rule",
                format!("⚪ superseded by {}", cat_id("NUC", "a-rule")),
                1,
            ),
        ],
    );
    fixture
        .write(".agents/skills/s/SKILL.md", "one two\n")
        .write(".agents/skills/t/SKILL.md", "one two\n");
    let (a, c) = (cat_id("NUC", "a-rule"), cat_id("NUC", "c-rule"));
    let b = cat_id("NUC", "b-rule");
    fixture.write(
        "docs/budget.txt",
        &format!(
            "# The counts\n\n1 AGENTS.md\n9 docs/adr/{a}.md\n7 docs/adr/{c}.md\n\
             5 docs/adr/NUC-gone.md\nx y z\n07 .agents/skills/s/\n9 .agents/skills/t/\n\
             8 .agents/skills/t/\n"
        ),
    );
    let output = fixture.nuc(&["budget", "--lower"]);
    let (out, err) = (stdout(&output), stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert_eq!(out.lines().count(), 2, "{out}");
    assert!(
        out.contains("AGENTS.md: budget/size: 2 words over its line of 1"),
        "{out}"
    );
    assert!(out.contains("[budget/size:over]"), "{out}");
    assert!(
        out.contains(&format!("docs/adr/{b}.md: budget/list: no line")),
        "{out}"
    );
    assert!(out.contains("[budget/list:missing]"), "{out}");
    assert!(
        err.contains(&format!("deleted the line of docs/adr/{c}.md")),
        "{err}"
    );
    assert_eq!(
        budget_list(&fixture),
        format!(
            "# The counts\n\n1 AGENTS.md\n4 docs/adr/{a}.md\nx y z\n07 .agents/skills/s/\n\
             9 .agents/skills/t/\n8 .agents/skills/t/\n"
        )
    );
}

/// Each refusal of `nuc budget` exits 2 with its key `[budget/run:<reason>]`, says so on the
/// standard error alone, and leaves the list as it was.
/// Verifies: API-budget-silent-on-derived-trees
#[test]
fn nuc_budget_refuses_with_its_key_and_writes_nothing() {
    let a = cat_id("NUC", "a-rule");
    let list = format!("2 AGENTS.md\n9 docs/adr/{a}.md\n");
    let refused = |fixture: &Fixture, args: &[&str], key: &str| {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(2), "{key}: {}", stderr(&output));
        assert_eq!(stdout(&output), "", "{key}");
        assert!(stderr(&output).contains(key), "{key}: {}", stderr(&output));
    };
    let fixture = budget_tree(
        "budget-refusals",
        &[("a-rule", "🟢 accepted".to_owned(), 3)],
    );
    fixture.write("docs/budget.txt", &list);
    for args in [
        &["budget"][..],
        &["budget", "--lower", "--lower"],
        &["budget", "x"],
    ] {
        refused(&fixture, args, "[budget/run:usage]");
    }
    fixture.write("README.md", "# Fixture\n");
    refused(&fixture, &["budget", "--lower"], "[budget/run:release]");
    fixture.write(
        "README.md",
        "# Fixture\n\n- **Template release:** v0.15.0\n",
    );
    refused(&fixture, &["budget", "--lower"], "[budget/run:floor]");
    fixture.write("README.md", README);
    fixture.write("docs/budget.txt", &format!("{list}\0\n"));
    refused(&fixture, &["budget", "--lower"], "[budget/run:unreadable]");
    std::fs::remove_file(fixture.root().join("docs/budget.txt")).expect("removed");
    refused(&fixture, &["budget", "--lower"], "[budget/run:missing]");
    fixture.write("docs/budget.txt", &list);
    std::fs::remove_file(fixture.root().join("TEMPLATE-SETUP.md")).expect("removed");
    refused(&fixture, &["budget", "--lower"], "[budget/run:template]");
    assert_eq!(budget_list(&fixture), list);
    fixture.write("TEMPLATE-SETUP.md", "# Setup\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let outside = fixture.beside("budget-outside");
        std::fs::create_dir_all(&outside).expect("made");
        std::fs::write(outside.join("budget.txt"), &list).expect("written");
        std::fs::remove_file(fixture.root().join("docs/budget.txt")).expect("removed");
        std::os::unix::fs::symlink(
            outside.join("budget.txt"),
            fixture.root().join("docs/budget.txt"),
        )
        .expect("linked");
        refused(&fixture, &["budget", "--lower"], "[budget/run:missing]");
        assert_eq!(
            std::fs::read_to_string(outside.join("budget.txt")).expect("read"),
            list
        );
        std::fs::remove_file(fixture.root().join("docs/budget.txt")).expect("removed");
        std::fs::remove_dir_all(&outside).expect("removed");
        fixture.write("docs/budget.txt", &list);
        let docs = fixture.root().join("docs");
        let before = std::fs::metadata(&docs).expect("docs").permissions();
        std::fs::set_permissions(&docs, std::fs::Permissions::from_mode(0o555)).expect("read-only");
        let output = fixture.nuc(&["budget", "--lower"]);
        std::fs::set_permissions(&docs, before).expect("writable again");
        assert_eq!(code(&output), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("[budget/run:unwritable]"),
            "{}",
            stderr(&output)
        );
        assert_eq!(budget_list(&fixture), list);
    }
}

/// `nuc budget --lower` writes through no path that stands beside `docs/budget.txt`, where it
/// makes the file it renames over the list: a link there out of the repository, a file, or a
/// directory refuses the run before it writes, keyed `unwritable`, with nothing on the standard
/// output, and nothing changes, neither the list nor the link's target (Q-8). Once the path is
/// gone, the list is written.
/// Verifies: API-budget-silent-on-derived-trees, Q-8
#[cfg(unix)]
#[test]
fn nuc_budget_lower_writes_through_no_path_that_stands_beside_its_list() {
    let outside = Fixture::new("budget-beside-outside");
    let victim = outside.root().join("victim");
    let fixture = budget_tree("budget-beside", &[("a-rule", "🟢 accepted".to_owned(), 3)]);
    let a = cat_id("NUC", "a-rule");
    fixture.write(
        "docs/budget.txt",
        &format!("2 AGENTS.md\n9 docs/adr/{a}.md\n"),
    );
    let list = fixture.root().join("docs/budget.txt");
    for what in [Beside::Link, Beside::File, Beside::Dir] {
        refused_beside(
            what,
            "docs/budget.txt",
            &list,
            &victim,
            "[budget/run:unwritable]",
            &|| {
                let output = fixture.nuc(&["budget", "--lower"]);
                assert_eq!(stdout(&output), "", "{what:?}");
                output
            },
        );
    }
    let output = fixture.nuc(&["budget", "--lower"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        budget_list(&fixture),
        format!("2 AGENTS.md\n4 docs/adr/{a}.md\n")
    );
    assert!(!fixture.root().join("docs/budget.txt.nuc-tmp").exists());
}

/// An accepted ADR of the tree, its Enforcement given.
fn accepted_adr(fixture: &Fixture, id: &str, enforcement: &str) {
    fixture.write(
        &format!("docs/adr/{id}.md"),
        &format!(
            "# {id}: x\n\n- **Status:** 🟢 accepted\n\n## Decision\n\nWe will.\n\n\
             ## Enforcement\n\n{enforcement}\n"
        ),
    );
}

/// `nuc sense citations` names, for each accepted ADR, the files whose `Verifies:` markers cite it,
/// one file marked `(1 file)`, and no file that mentions the ADR without a marker. An exempt ADR is
/// shown as not mechanically decidable, and one no file cites still has its line; it exits 0 and
/// writes nothing but the report on the standard output.
/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn nuc_sense_citations_names_the_files_that_cite_each_accepted_adr() {
    let fixture = Fixture::project("sense-citations", CONFIG, RELEASE_LINE);
    let (one, two, exempt, none) = (
        cat_id("SEC", "one-file"),
        cat_id("SEC", "two-files"),
        cat_id("SEC", "exempt-one"),
        cat_id("SEC", "no-file"),
    );
    accepted_adr(&fixture, &one, "A test.");
    accepted_adr(&fixture, &two, "Tests.");
    accepted_adr(
        &fixture,
        &exempt,
        "**Not mechanically decidable:** no test can tell.",
    );
    accepted_adr(&fixture, &none, "A test, one day.");
    fixture.write("tests/a.sh", &format!("# Verifies: {one}, {two}\n"));
    fixture.write("tests/b.sh", &format!("# Verifies: {two}\n"));
    fixture.write("tests/c.sh", &format!("# {one} is only mentioned here\n"));
    fixture.commit("the record and its tests");
    let output = fixture.nuc(&["sense", "citations"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    let line = |id: &str| {
        out.lines()
            .find(|line| line.contains(&format!(" {id}:")))
            .unwrap_or_else(|| panic!("{id}: no line in {out}"))
            .to_owned()
    };
    assert!(line(&one).ends_with(": tests/a.sh (1 file)"), "{out}");
    assert!(!line(&one).contains("tests/c.sh"), "{out}");
    assert!(line(&two).ends_with(": tests/a.sh, tests/b.sh"), "{out}");
    assert!(
        line(&exempt).contains("not mechanically decidable"),
        "{out}"
    );
    assert!(!line(&none).contains("tests/"), "{out}");
    assert!(out.starts_with("Citations sensor: "), "{out}");
    assert_eq!(out.lines().count(), 5, "{out}");
    assert_eq!(stderr(&output), "");
    let output = fixture.nuc(&["sense", "citations", "--require"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

/// On a derived tree, a `NUC-` ADR that traceability/coverage counts as cited by the tests of nuc,
/// whose file is the blob `docs/adr/NUC.blobs` lists, is shown as cited by nuc, though no file of
/// the tree cites it; markers nuc cannot read refuse the run with their key.
/// Verifies: API-sensors-join-by-own-adrs
#[test]
fn nuc_sense_citations_shows_an_adr_cited_by_nuc_and_refuses_unread_markers() {
    let fixture = Fixture::project("sense-citations-nuc", CONFIG, RELEASE_LINE);
    let id = nuc::rules::traceability_coverage::CITED_BY_NUC[0];
    accepted_adr(&fixture, id, "A test of nuc.");
    let path = format!("docs/adr/{id}.md");
    let blob = stdout(&fixture.git(&["hash-object", "--", &path]));
    fixture.write("docs/adr/NUC.blobs", &format!("{} {id}.md\n", blob.trim()));
    fixture.commit("the record");
    let output = fixture.nuc(&["sense", "citations"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(&format!("  - {id}: cited by nuc\n")),
        "{}",
        stdout(&output)
    );
    let mut bytes = vec![b'x'; 40 * 1024];
    bytes.extend_from_slice(format!("\0\n# Verifies: {id}\n").as_bytes());
    std::fs::write(fixture.root().join("tests.bin"), bytes).expect("write");
    let output = fixture.nuc(&["sense", "citations"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/citations:markers]"),
        "{}",
        stderr(&output)
    );
    std::fs::remove_file(fixture.root().join("tests.bin")).expect("remove");
    fixture.write(&path, "# x\n\0\n");
    let output = fixture.nuc(&["sense", "citations"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/citations:file]"),
        "{}",
        stderr(&output)
    );
}

/// What is wrong with an entry of a `decides`, judged against the `docs/adr/` under `root`; none
/// where it holds. A `NUC-` half of a row of the table of moved clauses is held to its copy of
/// v0.18.0, whatever the tree holds; every other entry names an accepted ADR of `docs/adr/` and,
/// where it names a clause, a numbered clause of its Decision.
fn entry_wrong(root: &std::path::Path, entry: &str) -> Option<String> {
    let (id, clause) = match entry.split_once(" §") {
        Some((id, n)) => (id, Some(n.parse::<u32>().expect("a number"))),
        None => (entry, None),
    };
    if let Some(row) = nuc::explain::MOVED
        .iter()
        .find(|row| row.adr == id && Some(row.clause) == clause)
    {
        let copy = support::TEMPLATE_COPIES.iter().find(|(adr, _)| *adr == id);
        return (!copy.is_some_and(|(_, copy)| nuc::explain::holds_clause(copy.as_bytes(), row)))
            .then(|| {
                format!(
                    "no copy of v0.18.0 holds clause {} as '{}'",
                    row.clause, row.title
                )
            });
    }
    // The old ADR of a successor reads as the successor this record holds
    // (API-citations-name-homes-in-force).
    let id = successor_of(id);
    match clauses_of(root, id) {
        None => Some(format!("no file docs/adr/{id}.md")),
        Some((_, false)) => Some("not accepted".to_owned()),
        Some((numbers, true)) => clause
            .is_some_and(|n| !numbers.contains(&n))
            .then(|| "no such clause".to_owned()),
    }
}

/// A `NUC-` half of `decides` with a row of the table of moved clauses passes by its copy on a tree
/// without its file, and one without a row fails as before.
/// Verifies: API-citations-name-homes-in-force §11
#[test]
fn a_nuc_half_of_decides_is_held_to_its_row_and_its_copy() {
    let fixture = Fixture::new("decides-moved-row");
    let empty = fixture.root();
    std::fs::create_dir_all(empty.join("docs/adr")).expect("created");
    let row = &nuc::explain::MOVED[0];
    assert_eq!(
        entry_wrong(empty, &format!("{} §{}", row.adr, row.clause)),
        None
    );
    let id = row.adr;
    for entry in [format!("{id} §{}", row.clause + 1), id.to_owned()] {
        assert_eq!(
            entry_wrong(empty, &entry),
            Some(format!("no file docs/adr/{id}.md")),
            "{entry}"
        );
    }
}

/// The test of the template copies in `src/explain.rs` includes the copies of v0.18.0 under
/// `tests/support/`, the same files the contract of `decides` reads, and no file of `docs/adr/`;
/// each copy names only ADRs the tree holds or ADRs moved whole.
/// Verifies: API-citations-name-homes-in-force §12
#[test]
fn the_template_copies_are_read_from_tests_support() {
    let source = std::fs::read_to_string("src/explain.rs").expect("read");
    let included: Vec<&str> = source
        .split("include_bytes!(\"")
        .skip(1)
        .filter_map(|rest| rest.split_once('"').map(|(path, _)| path))
        .collect();
    let want: Vec<String> = support::TEMPLATE_COPIES
        .iter()
        .map(|(adr, _)| format!("../tests/support/{adr}.v0-18-0"))
        .collect();
    assert_eq!(included, want);
    // A copy names only ADRs the tree holds or ADRs moved whole.
    let id = regex::Regex::new(r"[A-Z]{2,5}-[a-z0-9]+(?:-[a-z0-9]+)+").expect("pattern");
    for (adr, copy) in support::TEMPLATE_COPIES {
        for found in id.find_iter(copy) {
            let named = found.as_str();
            let moved = nuc::explain::MOVED_WHOLE.iter().any(|(a, _)| *a == named);
            assert!(
                moved || std::path::Path::new(&format!("docs/adr/{named}.md")).is_file(),
                "{adr}: {named}"
            );
        }
    }
}

/// The numbered clauses of the Decision of the ADR `id` in the `docs/adr/` under `root`, and
/// whether it is accepted; none where it has no file.
fn clauses_of(root: &std::path::Path, id: &str) -> Option<(Vec<u32>, bool)> {
    let text = std::fs::read_to_string(root.join(format!("docs/adr/{id}.md"))).ok()?;
    let accepted = text
        .lines()
        .any(|line| line.starts_with("- **Status:** 🟢 accepted"));
    let mut numbers = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with("## ") {
            inside = line == "## Decision";
            continue;
        }
        if let Some((n, _)) = line.split_once(". ")
            && inside
            && !n.is_empty()
            && n.bytes().all(|b| b.is_ascii_digit())
        {
            numbers.push(n.parse().expect("digits"));
        }
    }
    Some((numbers, accepted))
}

/// Every entry of a `decides` names an accepted ADR of `docs/adr/` and, where it names a clause,
/// a numbered clause of its Decision; every `<ADR> §n` an explain text cites is an entry of its
/// `decides`.
/// Verifies: API-command-line-explains-clauses
#[test]
fn every_clause_a_rule_decides_is_a_clause_of_an_accepted_adr() {
    let cite =
        regex::Regex::new(r"([A-Z]{2,5}-[a-z0-9]+(?:-[a-z0-9]+)*)((?:[ ]*(?:,|and)?[ ]*§[0-9]+)+)")
            .expect("pattern");
    let number = regex::Regex::new(r"§([0-9]+)").expect("pattern");
    let mut wrong = Vec::new();
    for decider in nuc::explain::all() {
        for entry in decider.decides {
            if let Some(why) = entry_wrong(std::path::Path::new("."), entry) {
                wrong.push(format!("{}: {entry}: {why}", decider.id));
            }
        }
        for found in cite.captures_iter(decider.explain) {
            for n in number.captures_iter(&found[2]) {
                let entry = format!("{} §{}", &found[1], &n[1]);
                if !decider.decides.contains(&entry.as_str()) {
                    wrong.push(format!("{}: cites {entry}, not in decides", decider.id));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A finding cites `NUC-hooks-and-index-run-nuc` in place of its old ADR where the tree's
/// `docs/adr/` holds its file, and the old ADR where it does not; `nuc explain` of the successor
/// answers as the old ADR for the clauses they share and exits 2 beyond them.
/// Verifies: API-citations-name-homes-in-force, G-6
#[test]
fn a_finding_cites_the_successor_whose_file_the_tree_holds() {
    let (old, new, last) = nuc::explain::SUCCESSORS[0];
    let release = support::SHIMS_RELEASE;
    let config = format!("minimum = \"{release}\"\nrules = [\"hooks/pin\"]\n");
    let fixture = Fixture::project("cites-successor", &config, README);
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stdout(&output));
    assert!(
        stdout(&output).contains(&format!("({old} §2) [hooks/pin:absent]")),
        "{}",
        stdout(&output)
    );
    fixture.write(
        &format!("docs/adr/{new}.md"),
        &format!("# {new}: the successor\n"),
    );
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stdout(&output));
    assert!(
        stdout(&output).contains(&format!("({new} §2) [hooks/pin:absent]")),
        "{}",
        stdout(&output)
    );
    assert!(!stdout(&output).contains(old), "{}", stdout(&output));

    let output = fixture.nuc(&["explain", new, "§2"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        stdout(&fixture.nuc(&["explain", old, "§2"]))
    );
    assert!(
        stdout(&output).starts_with("hooks/pin "),
        "{}",
        stdout(&output)
    );
    let beyond = format!("§{}", last + 1);
    assert_eq!(code(&fixture.nuc(&["explain", new, &beyond])), Some(2));
}

/// Where the tree holds the successor's file, a finding that quotes a citation of the old ADR from
/// the tree quotes it as the line holds it: `docs/adr-refs` names the old identifier and its
/// successor, never the successor twice.
/// Verifies: API-citations-name-homes-in-force
#[test]
fn a_finding_quotes_the_old_citation_the_tree_holds() {
    let (old, new, _) = nuc::explain::SUCCESSORS[0];
    let release = support::SHIMS_RELEASE;
    let config = format!(
        "minimum = \"{release}\"\nrules = [\"docs/adr-refs\", \"traceability/citations\"]\n"
    );
    let fixture = Fixture::project("quotes-old-citation", &config, README);
    fixture
        .write(
            &format!("docs/adr/{old}.md"),
            &format!("# {old}: the old\n\n- **Status:** ⚪ superseded by {new}\n"),
        )
        .write(
            &format!("docs/adr/{new}.md"),
            &format!("# {new}: the successor\n\n- **Status:** 🟢 accepted\n"),
        )
        .write(
            "docs/notes.md",
            &format!("# Notes\n\nThe hooks run nuc ({old}).\n"),
        )
        .write(
            "tests/hooks.rs",
            &format!("/// Verifies: {old}\n#[test]\nfn hooks() {{}}\n"),
        );
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(1),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    assert!(
        stdout(&output).contains(&format!("cites '{old}', which is superseded by {new}")),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains(&format!("cites '{old}', which is superseded or rejected")),
        "{}",
        stdout(&output)
    );
}

/// The home of NUC-rule-text-is-budgeted, which clause 4 of API-citations-name-homes-in-force
/// moves whole.
const BUDGET_HOME: &str = "OPS-template-rule-text-is-budgeted";

/// The text of NUC-rule-text-is-budgeted as v0.16.0 to v0.18.0 carry it, its Decision cut to the
/// numbered lines this test reads, with `item` in place of clause 1's line.
fn budgeted_adr(item: &str) -> String {
    let id = cat_id("NUC", "rule-text-is-budgeted");
    format!(
        "# {id}: T\n\n- **Status:** 🟢 accepted\n\n## Context\n\n1. **Ratchet.** not here\n\n\
         ## Decision\n\nWe will budget.\n\n{item}\n2. **Baseline.** b\n\n## Enforcement\n\nend\n"
    )
}

/// A template tree with the two budget rules on that holds NUC-rule-text-is-budgeted as v0.16.0 to
/// v0.18.0 did, named v0.19.0, the earliest release nuc decides: its base list, that ADR, and a
/// budget list whose two lines are too low, so that `budget/size` finds each over its line.
fn budget_release_tree(name: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"budget/list\", \"budget/size\"]\n";
    let readme = "# Fixture\n\n- **Template release:** v0.19.0\n";
    let fixture = Fixture::project(name, config, readme);
    let id = cat_id("NUC", "rule-text-is-budgeted");
    fixture
        .write("TEMPLATE-SETUP.md", "# Setup\n")
        .write("AGENTS.md", "# Agents\n")
        .write(
            "docs/adr/NUC.blobs",
            &format!("0123456789012345678901234567890123456789 {id}.md\n"),
        )
        .write(
            &format!("docs/adr/{id}.md"),
            &budgeted_adr("1. **Ratchet.** r"),
        )
        .write(
            "docs/budget.txt",
            &format!("1 AGENTS.md\n1 docs/adr/{id}.md\n"),
        );
    fixture
}

/// What nuc 0.16.9 prints for `budget/size` on AGENTS.md of two words over a line of 1, with the
/// citation `cite` stands for.
fn agents_over(cite: &str) -> String {
    format!(
        "AGENTS.md: budget/size: 2 words over its line of 1 — a rise is the human's to accept: \
         raise the line in docs/budget.txt and name it in the hand-off ({cite}) [budget/size:over]"
    )
}

/// On a tree that holds NUC-rule-text-is-budgeted, each finding of the budget rules is what nuc
/// 0.16.9 prints, byte for byte, the citation of that ADR kept (a pin); so on a tree without the
/// base list, the trees of the other contract tests.
/// Verifies: API-citations-name-homes-in-force §5, API-citations-name-homes-in-force §6
#[test]
fn the_budget_findings_of_a_tree_with_the_budget_adr_are_those_of_0_16_9() {
    let id = cat_id("NUC", "rule-text-is-budgeted");
    let fixture = budget_release_tree("budget-with-adr");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "{}\ndocs/adr/{id}.md: budget/size: 10 words over its line of 1 — a rise is the \
             human's to accept: raise the line in docs/budget.txt and name it in the hand-off \
             ({id}) [budget/size:over]\n",
            agents_over(&id)
        )
    );
    std::fs::remove_file(fixture.root().join("docs/budget.txt")).expect("the list goes");
    let absent = format!(
        "docs/budget.txt: budget/list: not found — it holds one line '<count> <item>' per item of \
         the rule text ({id}) [budget/list:absent]\n"
    );
    assert_eq!(stdout(&fixture.nuc(&["check"])), absent);
    // Without the base list the citation stays, whatever the tree holds of the ADR.
    std::fs::remove_file(fixture.root().join("docs/adr/NUC.blobs")).expect("the list goes");
    std::fs::remove_file(fixture.root().join(format!("docs/adr/{id}.md"))).expect("the ADR goes");
    assert_eq!(stdout(&fixture.nuc(&["check"])), absent);
}

/// On a twin without NUC-rule-text-is-budgeted, each budget finding cites its `OPS-` home, and an
/// item path that names the `NUC-` file stays as it is.
/// Verifies: API-citations-name-homes-in-force §6
#[test]
fn a_budget_finding_cites_the_home_where_the_tree_lacks_the_adr() {
    let id = cat_id("NUC", "rule-text-is-budgeted");
    let fixture = budget_release_tree("budget-without-adr");
    std::fs::remove_file(fixture.root().join(format!("docs/adr/{id}.md"))).expect("the ADR goes");
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output),
        format!(
            "docs/budget.txt:2: budget/list: names docs/adr/{id}.md, which is no item of the \
             rule text — remove the line [budget/list:gone]\n{}\n",
            agents_over(BUDGET_HOME)
        )
    );
    std::fs::remove_file(fixture.root().join("docs/budget.txt")).expect("the list goes");
    assert_eq!(
        stdout(&fixture.nuc(&["check"])),
        format!(
            "docs/budget.txt: budget/list: not found — it holds one line '<count> <item>' per \
             item of the rule text ({BUDGET_HOME}) [budget/list:absent]\n"
        )
    );
}

/// `nuc budget --lower` prints its rises in the form `budget/size` gives them, the citation moved
/// as `nuc check` moves it: on a twin without NUC-rule-text-is-budgeted a rise left cites its
/// `OPS-` home and the run exits 1, the gone line of the ADR deleted; on the tree that holds the
/// ADR, every byte of the standard output is what 0.16.10 prints (a pin).
/// Verifies: API-budget-silent-on-derived-trees, API-citations-name-homes-in-force §6
#[test]
fn nuc_budget_lower_cites_the_home_in_force() {
    let id = cat_id("NUC", "rule-text-is-budgeted");
    let fixture = budget_release_tree("budget-lower-with-adr");
    let output = fixture.nuc(&["budget", "--lower"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "{}\ndocs/adr/{id}.md: budget/size: 10 words over its line of 1 — a rise is the \
             human's to accept: raise the line in docs/budget.txt and name it in the hand-off \
             ({id}) [budget/size:over]\n",
            agents_over(&id)
        )
    );
    let fixture = budget_release_tree("budget-lower-without-adr");
    std::fs::remove_file(fixture.root().join(format!("docs/adr/{id}.md"))).expect("the ADR goes");
    let output = fixture.nuc(&["budget", "--lower"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), format!("{}\n", agents_over(BUDGET_HOME)));
    assert_eq!(budget_list(&fixture), "1 AGENTS.md\n");
    // A refusal keeps its key and its words.
    std::fs::remove_file(fixture.root().join("TEMPLATE-SETUP.md")).expect("the setup goes");
    let output = fixture.nuc(&["budget", "--lower"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).ends_with(
            "TEMPLATE-SETUP.md: not found — docs/budget.txt is the template's, which a take-up of \
             a release replaces in a project — not decided [budget/run:template]\n"
        ),
        "{}",
        stderr(&output)
    );
}

/// A twin whose NUC-rule-text-is-budgeted holds clause 1 under another title, or the title under
/// another number, or the title outside its Decision, holds no clause, and the finding cites the
/// home; one whose file is no UTF-8, or cannot be read, keeps the `NUC-` citation.
/// Verifies: API-citations-name-homes-in-force §5
#[test]
fn a_budget_finding_cites_the_home_where_the_clause_is_not_held() {
    let id = cat_id("NUC", "rule-text-is-budgeted");
    let path = format!("docs/adr/{id}.md");
    let fixture = budget_release_tree("budget-clause-moved");
    // The template's tree, the one the budget rules hold (API-budget-silent-on-derived-trees §4);
    // the finding on AGENTS.md is the one read, whatever the list asks of the ADR.
    let agents = |output: &std::process::Output| -> Vec<String> {
        stdout(output)
            .lines()
            .filter(|line| line.starts_with("AGENTS.md:"))
            .map(str::to_owned)
            .collect()
    };
    // The one other line is the ADR's own finding, which cites the same home.
    let others = |output: &std::process::Output, cite: &str| {
        let text = stdout(output);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "{}", stdout(output));
        let adr = lines.iter().find(|line| !line.starts_with("AGENTS.md:"));
        assert!(
            adr.is_some_and(|line| line.starts_with(&format!("{path}: budget/size:"))
                && line.ends_with(&format!("({cite}) [budget/size:over]"))),
            "{}",
            stdout(output)
        );
    };
    for (item, cite) in [
        ("1. **Ratchet.** r", id.as_str()),
        ("1. **Ratchets.** r", BUDGET_HOME),
        ("1. **Budget.** r", BUDGET_HOME),
        ("7. **Ratchet.** r", BUDGET_HOME),
        ("11. **Ratchet.** r", BUDGET_HOME),
        (" 1. **Ratchet.** r", BUDGET_HOME),
        ("1. Ratchet. r", BUDGET_HOME),
    ] {
        fixture.write(&path, &budgeted_adr(item));
        let output = fixture.nuc(&["check"]);
        assert_eq!(agents(&output), [agents_over(cite)], "{item}");
        others(&output, cite);
    }
    // A file without a Decision heading holds no clause.
    fixture.write(
        &path,
        &budgeted_adr("1. **Ratchet.** r").replace("## Decision", "## Choice"),
    );
    assert_eq!(agents(&fixture.nuc(&["check"])), [agents_over(BUDGET_HOME)]);
    // A file that is no UTF-8 counts as holding it.
    let mut bytes = budgeted_adr("1. **Budget.** r").into_bytes();
    bytes.extend(b"\xff\n");
    std::fs::write(fixture.root().join(&path), bytes).expect("written");
    let output = fixture.nuc(&["check"]);
    assert_eq!(agents(&output), [agents_over(&id)], "{}", stderr(&output));
}

/// A file of NUC-rule-text-is-budgeted that cannot be read, here a directory in its place, counts
/// as holding the clause, so the finding keeps its citation.
/// Verifies: API-citations-name-homes-in-force §5
#[test]
fn an_unreadable_budget_adr_keeps_the_nuc_citation() {
    let id = cat_id("NUC", "rule-text-is-budgeted");
    let fixture = budget_release_tree("budget-adr-unreadable");
    // The template's tree, where a directory in the ADR's place is no item of the rule text.
    std::fs::write(fixture.root().join("docs/budget.txt"), "1 AGENTS.md\n").expect("written");
    let path = fixture.root().join(format!("docs/adr/{id}.md"));
    std::fs::remove_file(&path).expect("the ADR goes");
    std::fs::create_dir(&path).expect("a directory in its place");
    let output = fixture.nuc(&["check"]);
    assert_eq!(
        stdout(&output),
        format!("{}\n", agents_over(&id)),
        "{}",
        stderr(&output)
    );
}

/// `nuc explain` with NUC-rule-text-is-budgeted §1, and with its home's clause 1, lists both budget
/// rules with their keys, the same lines.
/// Verifies: API-citations-name-homes-in-force §8
#[test]
fn nuc_explain_lists_the_budget_rules_under_either_home() {
    let fixture = Fixture::new("explain-budget-homes");
    let id = cat_id("NUC", "rule-text-is-budgeted");
    let nuc = fixture.nuc(&["explain", &id, "§1"]);
    let home = fixture.nuc(&["explain", BUDGET_HOME, "§1"]);
    assert_eq!(code(&home), Some(0), "{}", stderr(&home));
    assert_eq!(stdout(&home), stdout(&nuc));
    for rule in ["budget/list", "budget/size"] {
        let line = stdout(&home)
            .lines()
            .find(|line| line.starts_with(&format!("{rule} ")))
            .map(str::to_owned);
        assert!(
            line.as_deref()
                .is_some_and(|l| l.contains(&format!("[{rule}:"))),
            "{rule}: {}",
            stdout(&home)
        );
    }
}

/// `nuc explain` lists `docs/template-release` with its keys under the home of clause 8 of the
/// release ADR, as under that clause.
/// Verifies: API-citations-name-homes-in-force §8
#[test]
fn nuc_explain_lists_the_release_rule_under_either_home() {
    let fixture = Fixture::new("explain-release-homes");
    let id = cat_id("NUC", "releases-are-semver-tags");
    let nuc = fixture.nuc(&["explain", &id, "§8"]);
    let home = fixture.nuc(&["explain", RELEASES_HOME, "§4"]);
    assert_eq!(code(&home), Some(0), "{}", stderr(&home));
    assert_eq!(stdout(&home), stdout(&nuc));
    let rule = "docs/template-release";
    assert!(
        stdout(&home)
            .lines()
            .any(|l| l.starts_with(&format!("{rule} ")) && l.contains(&format!("[{rule}:"))),
        "{}",
        stdout(&home)
    );
}

/// The headline `review-binding` prints, as nuc 0.16.9 does, over one commit that mixes ADR text
/// with other paths.
#[cfg(unix)]
const MIXED_HEADLINE: &str = "Review binding sensor: 1 commit mixing ADR text with other paths, \
                              which NUC-decisions-are-proposed-then-accepted §4 keeps in commits \
                              apart:\n";

/// `review-binding` keeps citing NUC-decisions-are-proposed-then-accepted §4 byte for byte, on a
/// template tree with the base list and without the file of that ADR as on a tree with neither,
/// and names no `OPS-` home of its third bullet (a pin).
/// Verifies: API-citations-name-homes-in-force §9
#[cfg(unix)]
#[test]
fn review_binding_keeps_citing_the_clause_of_the_moved_bullet() {
    let template = Fixture::project("review-moved-bullet", CONFIG, RELEASE_LINE);
    template
        .write("TEMPLATE-SETUP.md", "# Setup\n")
        .write(
            "docs/adr/NUC.blobs",
            "0123456789012345678901234567890123456789 NUC-a.md\n",
        )
        .commit("template");
    let plain = Fixture::project("review-moved-bullet-plain", CONFIG, RELEASE_LINE);
    for fixture in [&template, &plain] {
        review_branch(fixture);
        let output = fixture.nuc(&["sense", "review-binding"]);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        let text = stdout(&output);
        let at = text.find("Review binding sensor: 1 commit mixing");
        assert_eq!(
            at.map(|at| &text[at..at + MIXED_HEADLINE.len()]),
            Some(MIXED_HEADLINE),
            "{text}"
        );
        assert!(!text.contains("OPS-"), "{text}");
    }
}

/// `nuc explain` with the `OPS-` home of the moved bullet of
/// NUC-decisions-are-proposed-then-accepted §4 lists `nuc sense review-binding`, as `nuc explain`
/// with the `NUC-` clause does.
/// Verifies: API-citations-name-homes-in-force §9
#[test]
fn nuc_explain_lists_review_binding_under_the_home_of_the_moved_bullet() {
    let fixture = Fixture::new("explain-moved-bullet");
    let home = fixture.nuc(&["explain", "OPS-template-corrects-in-place", "§1"]);
    assert_eq!(code(&home), Some(0), "{}", stderr(&home));
    assert!(
        stdout(&home).lines().any(|line| line == "review-binding"),
        "{}",
        stdout(&home)
    );
    let nuc = fixture.nuc(&["explain", "NUC-decisions-are-proposed-then-accepted", "§4"]);
    assert!(
        stdout(&nuc).lines().any(|line| line == "review-binding"),
        "{}",
        stdout(&nuc)
    );
}

/// Each decider of a moved bullet of a clause that stays, by its ID, with the `NUC-` clause and
/// the bullet's `OPS-` home (API-citations-name-homes-in-force §9).
const MOVED_BULLETS: &[(&str, &str, &str)] = &[(
    "review-binding",
    "NUC-decisions-are-proposed-then-accepted §4",
    "OPS-template-corrects-in-place §1",
)];

/// Each rule and each sensor whose `decides` names a moved clause of `nuc::explain::MOVED` names
/// its `OPS-` home too, and each that names the home names the `NUC-` clause; each decider of a
/// moved bullet names both.
/// Verifies: API-citations-name-homes-in-force §8, API-citations-name-homes-in-force §11
/// Verifies: API-citations-name-homes-in-force §9
#[test]
fn a_rule_that_decides_a_moved_clause_names_both_homes() {
    let mut wrong = Vec::new();
    for row in nuc::explain::MOVED {
        let old = format!("{} §{}", row.adr, row.clause);
        let home = format!("{} §{}", row.home, row.home_clause);
        let mut held = false;
        for decider in nuc::explain::all() {
            let names = |entry: &str| decider.decides.contains(&entry);
            if names(&old) != names(&home) {
                wrong.push(format!("{}: names one of {old} and {home}", decider.id));
            }
            held |= names(&old);
        }
        if !held {
            wrong.push(format!("{old}: no rule decides it"));
        }
    }
    // A moved bullet of a clause that stays has no row; its deciders, by name, name both homes.
    for (id, old, home) in MOVED_BULLETS {
        match nuc::explain::all().into_iter().find(|d| d.id == *id) {
            None => wrong.push(format!("{id}: no rule or sensor")),
            Some(decider) => {
                for entry in [old, home] {
                    if !decider.decides.contains(entry) {
                        wrong.push(format!("{id}: lacks {entry}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The home of NUC-releases-are-semver-tags §8, which clause 4 of
/// API-citations-name-homes-in-force names.
const RELEASES_HOME: &str = "OPS-template-cuts-its-releases";

/// A template tree of release v0.19.0 on main, whose change moves the release line to v0.20.0
/// while a `NUC-` ADR is proposed: its base list, and its NUC-releases-are-semver-tags with
/// `item` in place of clause 8's line.
fn release_moved_tree(name: &str, item: &str) -> Fixture {
    let config = "minimum = \"0.0.0\"\nrules = [\"docs/template-release\"]\n";
    let readme = |release: &str| format!("# Fixture\n\n- **Template release:** {release}\n");
    let fixture = Fixture::project(name, config, &readme("v0.19.0"));
    let id = cat_id("NUC", "releases-are-semver-tags");
    let proposed = cat_id("NUC", "a-rule");
    fixture
        .write("TEMPLATE-SETUP.md", "# Setup\n")
        .write(
            "docs/adr/NUC.blobs",
            &format!("0123456789012345678901234567890123456789 {id}.md\n"),
        )
        .write(
            &format!("docs/adr/{id}.md"),
            &format!(
                "# {id}: T\n\n- **Status:** 🟢 accepted\n\n## Context\n\n8. **Accepted only.** \
                 not here\n\n## Decision\n\nWe will tag.\n\n7. **Re-cut.** r\n{item}\n\n\
                 ## Enforcement\n\nend\n"
            ),
        )
        .write(
            &format!("docs/adr/{proposed}.md"),
            &format!("# {proposed}: X\n\n- **Status:** 🟡 proposed\n"),
        )
        .write("README.md", &readme("v0.20.0"));
    fixture
}

/// What nuc 0.16.9 prints for `docs/template-release` on the proposed ADR of
/// [`release_moved_tree`], with the citation `cite` stands for.
fn proposed_on_a_moved_line(cite: &str) -> String {
    format!(
        "docs/adr/{}.md: docs/template-release: proposed, and the change moves the Template \
         release line from v0.19.0 to v0.20.0 — a release carries only accepted NUC- ADRs \
         ({cite}) [docs/template-release:proposed]\n",
        cat_id("NUC", "a-rule")
    )
}

/// On a tree whose NUC-releases-are-semver-tags holds clause 8 under its title, as v0.18.0 did,
/// with a proposed `NUC-` ADR and a moved release line, the finding is what nuc 0.16.9 prints, byte
/// for byte (a pin); so on a tree without the base list.
/// Verifies: API-citations-name-homes-in-force §5
#[test]
fn the_release_line_finding_of_a_tree_with_clause_8_is_that_of_0_16_9() {
    let id = cat_id("NUC", "releases-are-semver-tags");
    let fixture = release_moved_tree("release-with-clause-8", "8. **Accepted only.** a");
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let kept = proposed_on_a_moved_line(&format!("{id} §8"));
    assert_eq!(stdout(&output), kept);
    std::fs::remove_file(fixture.root().join("docs/adr/NUC.blobs")).expect("the list goes");
    std::fs::remove_file(fixture.root().join(format!("docs/adr/{id}.md"))).expect("the ADR goes");
    assert_eq!(stdout(&fixture.nuc(&["check"])), kept);
}

/// On a twin without clause 8 under its title, or without the file, the finding cites the
/// `OPS-` home's clause 4.
/// Verifies: API-citations-name-homes-in-force §5
#[test]
fn the_release_line_finding_cites_the_home_where_the_tree_lacks_clause_8() {
    let id = cat_id("NUC", "releases-are-semver-tags");
    let home = proposed_on_a_moved_line(&format!("{RELEASES_HOME} §4"));
    for item in ["8. **Accepted.** a", "9. **Accepted only.** a", ""] {
        let fixture = release_moved_tree("release-clause-8-moved", item);
        let output = fixture.nuc(&["check"]);
        assert_eq!(code(&output), Some(1), "{}", stderr(&output));
        assert_eq!(stdout(&output), home, "{item}");
    }
    let fixture = release_moved_tree("release-without-adr", "8. **Accepted only.** a");
    std::fs::remove_file(fixture.root().join(format!("docs/adr/{id}.md"))).expect("the ADR goes");
    assert_eq!(stdout(&fixture.nuc(&["check"])), home);
}

/// The pairs of a `NUC-` ADR and a rule whose `decides` need not name it, each with its reason.
const NUC_DECIDES: &str = include_str!("contract.nuc-decides");

/// Each rule and each sensor a `NUC-` ADR in force names in a code span of its Applies to, its
/// Decision, or its Enforcement, a sensor as `nuc sense <name>`, carries that ADR in its `decides`,
/// so `nuc explain` of the ADR lists it, unless `contract.nuc-decides` names the pair with its
/// reason (#270). A mention in another section is no claim and is not held.
/// Verifies: API-command-line-explains-clauses
#[test]
fn each_rule_a_nuc_adr_names_decides_that_adr() {
    let dir = support::sources::root().join("docs/adr");
    let mut adrs: Vec<(String, String)> = std::fs::read_dir(&dir)
        .expect("docs/adr/ lists")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .into_string()
                .expect("UTF-8")
        })
        .filter(|name| name.starts_with("NUC-") && name.ends_with(".md"))
        .map(|name| {
            let text = std::fs::read_to_string(dir.join(&name)).expect("the ADR reads");
            (name.trim_end_matches(".md").to_owned(), text)
        })
        .collect();
    adrs.sort();
    let (missing, held) = undecided_namings(&adrs);
    assert!(held > 0, "no rule named by a NUC- ADR in docs/adr/");
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// The same on the `NUC-` ADRs of template release v0.19.0, the copy of its tag, which this
/// repository takes up after nuc 0.16.11: its NUC-main-only-via-pr names `nuc sense
/// repo-settings` in its Applies to, where v0.18.0 named the script of the template.
/// Verifies: API-command-line-explains-clauses
#[test]
fn each_rule_a_nuc_adr_of_v0_19_0_names_decides_that_adr() {
    let adrs: Vec<(String, String)> = support::template::entries()
        .into_iter()
        .filter_map(|entry| {
            let name = entry.path.strip_prefix("docs/adr/")?;
            let id = name
                .strip_suffix(".md")
                .filter(|id| id.starts_with("NUC-"))?;
            Some((id.to_owned(), entry.text))
        })
        .collect();
    let (missing, held) = undecided_namings(&adrs);
    assert!(held > 0, "no rule named by a NUC- ADR of v0.19.0");
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// Each rule and sensor that a `NUC-` ADR of `adrs`, each its identifier and its text, names
/// where its `decides` lacks the ADR, but the pairs `contract.nuc-decides` excepts, and how many
/// namings were held.
fn undecided_namings(adrs: &[(String, String)]) -> (Vec<String>, usize) {
    let span = regex::Regex::new(r"`([a-z0-9-]+/[a-z0-9-]+)`").expect("pattern");
    // `the rules docs/adr-` or `the rules devcontainer/` names each rule the span starts.
    let prefix = regex::Regex::new(r"rules `([a-z0-9-]+/(?:[a-z0-9-]*-)?)`").expect("pattern");
    // `nuc sense <name>` names a sensor, held as a rule is.
    let sensor = regex::Regex::new(r"`nuc sense ([a-z-]+)").expect("pattern");
    let excepted: Vec<(&str, &str)> = NUC_DECIDES
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let mut words = line.split_whitespace();
            let pair = (words.next().expect("an ADR"), words.next().expect("a rule"));
            assert!(words.next().is_some(), "{line}: a pair without its reason");
            pair
        })
        .collect();
    let deciders = nuc::explain::all();
    let (mut missing, mut held) = (Vec::new(), 0);
    for (id, text) in adrs {
        let id = id.as_str();
        let status = text.lines().find(|l| l.starts_with("- **Status:**"));
        if status.and_then(|l| l.split_whitespace().last()) != Some("accepted") {
            continue;
        }
        let applies = text.lines().find(|l| l.starts_with("- **Applies to:**"));
        let section = |heading: &str| {
            text.split("\n## ")
                .find(|part| part.starts_with(heading))
                .unwrap_or_default()
                .to_owned()
        };
        let read = format!(
            "{}\n{}\n{}",
            applies.unwrap_or_default(),
            section("Decision"),
            section("Enforcement")
        );
        let exact = span
            .captures_iter(&read)
            .map(|found| (found[1].to_owned(), false));
        let starts = prefix
            .captures_iter(&read)
            .map(|found| (found[1].to_owned(), true));
        let sensed = sensor
            .captures_iter(&read)
            .map(|found| (found[1].to_owned(), false));
        let named = exact
            .chain(starts)
            .chain(sensed)
            .flat_map(|(span, starts)| {
                deciders
                    .iter()
                    .filter(move |d| d.id == span || (starts && d.id.starts_with(span.as_str())))
            });
        for decider in named {
            let rule = decider.id;
            if excepted.contains(&(id, rule)) {
                continue;
            }
            held += 1;
            let names = decider
                .decides
                .iter()
                .any(|entry| entry.split(" §").next().map(successor_of) == Some(id));
            if !names {
                missing.push(format!("{rule}: named by {id}, which its decides lacks"));
            }
        }
    }
    missing.sort();
    missing.dedup();
    (missing, held)
}

/// An ADR that only a sensor decides lists that sensor, and its clause does too, instead of exiting
/// 2 as one no rule decides.
/// Verifies: API-command-line-explains-clauses
#[test]
fn nuc_explain_lists_the_sensor_that_decides_an_adr() {
    let fixture = Fixture::new("contract-explain-sensor");
    for (args, sensor) in [
        (&["explain", "NUC-design-is-revised"][..], "revision-due"),
        (&["explain", "NUC-design-is-revised", "§4"], "revision-due"),
        (
            &["explain", "SEC-action-shas-declared-in-toml"],
            "action-refs",
        ),
    ] {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(0), "{args:?}: {}", stderr(&output));
        assert_eq!(stdout(&output), format!("{sensor}\n"), "{args:?}");
    }
}

/// `nuc explain <ADR> §n` and `nuc explain <ADR> n` list the same lines, each a rule of that
/// clause with its keys; an ADR no entry names, and a clause no entry of it names, exit 2.
/// Verifies: API-command-line-explains-clauses
#[test]
fn nuc_explain_lists_the_rules_of_an_adr_and_a_clause() {
    let fixture = Fixture::new("contract-explain-clauses");
    let adr = "NUC-main-only-via-pr";
    let signed = fixture.nuc(&["explain", adr, "§4"]);
    let plain = fixture.nuc(&["explain", adr, "4"]);
    assert_eq!(code(&signed), Some(0), "{}", stderr(&signed));
    assert_eq!(stdout(&signed), stdout(&plain));
    let out = stdout(&signed);
    assert!(
        out.lines()
            .any(|line| line == "hook/push-to-main [hook/push-to-main:main]"),
        "{out}"
    );
    assert!(
        out.lines()
            .all(|line| !line.starts_with("hook/commit-docs")),
        "{out}"
    );
    let whole = stdout(&fixture.nuc(&["explain", adr]));
    assert!(
        out.lines().all(|line| whole.lines().any(|w| w == line)),
        "{whole}"
    );
    let none = cat_id("NUC", "decided-by-none");
    for args in [
        &["explain", &none][..],
        &["explain", adr, "§99"],
        &["explain", adr, "x"],
    ] {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(2), "{args:?}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{args:?}");
    }
}

/// A `nuc.toml` of the merge's form: its minimum and its rules, each on a line of its own.
fn upgrade_toml(minimum: &str, rules: &[&str]) -> String {
    let rules: String = rules
        .iter()
        .map(|rule| format!("  \"{rule}\",\n"))
        .collect();
    format!("minimum = \"{minimum}\"\nrules = [\n{rules}]\n")
}

/// A template whose v0.20.0 drops `docs/check-lists` from its rules, adds one, raises `minimum`
/// as `minimum_new` says, changes one setup part, adds another, and deletes a third; and a project
/// derived from v0.19.0 without `TEMPLATE-SETUP.md`, with a rule of its own, one it turned off, and
/// `minimum_own`.
fn upgrade_setup_fixture(name: &str, minimum_new: &str, minimum_own: &str) -> support::Fixture {
    use support::upgrade::template;
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let old = upgrade_toml(
        "0.0.0",
        &["docs/links", "docs/check-lists", "docs/prose-width"],
    );
    let new = upgrade_toml(
        minimum_new,
        &["docs/links", "docs/prose-width", "docs/adr-refs"],
    );
    let template = template(&[
        (
            "v0.19.0",
            &[
                ("README.md", Some(readme)),
                ("nuc.toml", Some(&old)),
                ("TEMPLATE-SETUP.md", Some("# Set up\n")),
                (".github/scripts/setup.sh", Some("echo v0.19.0\n")),
                (
                    ".github/ISSUE_TEMPLATE/template-finding.md",
                    Some("a form\n"),
                ),
            ],
        ),
        (
            "v0.20.0",
            &[
                ("nuc.toml", Some(&new)),
                (".github/scripts/setup.sh", Some("echo v0.20.0\n")),
                (".agents/skills/setup-project/SKILL.md", Some("# Setup\n")),
                (".github/ISSUE_TEMPLATE/template-finding.md", None),
            ],
        ),
    ]);
    let own = upgrade_toml(
        minimum_own,
        &["docs/links", "shell/mode", "docs/check-lists"],
    );
    let project =
        support::Fixture::project(name, &own, "# Project\n\n- **Template release:** v0.19.0\n");
    project
        .write(".github/ISSUE_TEMPLATE/template-finding.md", "a form\n")
        .commit("Take up v0.19.0 and set up");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.19.0");
    fetch_release(&project, &template, "v0.20.0");
    project
}

/// `nuc upgrade` merges the rules three ways: the release's list without the rule it drops, with
/// the rule it adds, the project's own rule, and without the rule the project turned off. In a
/// project without `TEMPLATE-SETUP.md` it writes and deletes no setup part, and lists each the
/// release adds or changes as `upgrade/file:setup`; one the release deletes stays unlisted.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_merges_the_rules_and_leaves_the_setup_parts_out() {
    let project = upgrade_setup_fixture("upgrade-rules-setup", "0.15.0", "0.0.0");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert_eq!(
        read(&project, "nuc.toml"),
        upgrade_toml("0.15.0", &["docs/links", "docs/adr-refs", "shell/mode"])
    );
    let out = stdout(&output);
    let keys: Vec<&str> = out
        .lines()
        .map(|line| line.rsplit_once(" [").expect("a key").1)
        .collect();
    assert_eq!(
        keys,
        ["upgrade/file:setup]", "upgrade/file:setup]"],
        "{out}"
    );
    assert!(
        out.starts_with(".agents/skills/setup-project/SKILL.md: "),
        "{out}"
    );
    assert!(out.contains("\n.github/scripts/setup.sh: "), "{out}");
    assert!(
        !out.contains("  "),
        "a message without a run of spaces: {out}"
    );
    assert!(!project.root().join(".agents/skills/setup-project").exists());
    assert!(!project.root().join(".github/scripts/setup.sh").exists());
    assert!(!project.root().join("TEMPLATE-SETUP.md").exists());
    assert_eq!(
        read(&project, ".github/ISSUE_TEMPLATE/template-finding.md"),
        "a form\n"
    );
}

/// A take-up from v0.21.0 to v0.22.0 of the budget list: the template's v0.21.0 holds its budget
/// ADR and the list `lists[0]`; its v0.22.0 holds the list `lists[1]`, and the budget ADR where
/// `adr` says so. The project, derived from v0.21.0, holds the budget ADR, the list `lists[2]`,
/// and `TEMPLATE-SETUP.md` where `set_up` says so; `prepare` changes it before its commit. Each
/// list is its text, none where the tree has none.
fn upgrade_budget_fixture(
    name: &str,
    lists: [Option<&str>; 3],
    adr: bool,
    set_up: bool,
    prepare: impl FnOnce(&Fixture),
) -> Fixture {
    use support::upgrade::template;
    let budget_adr = format!("docs/adr/{}.md", cat_id("NUC", "rule-text-is-budgeted"));
    let list = "docs/budget.txt";
    let readme = "# NUC\n\n- **Template release:** v0.21.0 — this release.\n";
    let mut first = vec![
        ("README.md", Some(readme)),
        (budget_adr.as_str(), Some("# The budget\n")),
    ];
    first.extend(lists[0].map(|text| (list, Some(text))));
    let mut second = vec![("AGENTS.md", Some("# Agents v0.22.0\n"))];
    if !adr {
        second.push((budget_adr.as_str(), None));
    }
    match (lists[0], lists[1]) {
        (_, Some(text)) => second.push((list, Some(text))),
        (Some(_), None) => second.push((list, None)),
        (None, None) => {}
    }
    let template = template(&[("v0.21.0", &first), ("v0.22.0", &second)]);
    let project = Fixture::project(
        name,
        UPGRADE_TOML,
        "# Project\n\n- **Template release:** v0.21.0\n",
    );
    project.write(&budget_adr, "# The budget\n");
    if let Some(text) = lists[2] {
        project.write(list, text);
    }
    if set_up {
        project.write("TEMPLATE-SETUP.md", "# Set up\n");
    }
    prepare(&project);
    project.commit("Take up v0.21.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.21.0");
    fetch_release(&project, &template, "v0.22.0");
    project
}

/// In a tree without `TEMPLATE-SETUP.md`, a take-up to a release without the budget ADR deletes
/// the budget list whatever the releases hold, writes none where the project has none, and lists
/// it only where an own script sources it or a link stands there; the summary counts the deletion.
/// Verifies: API-upgrade-takes-up-from-floor, G-4
#[test]
fn upgrade_deletes_the_budget_list_at_a_release_without_the_budget_adr() {
    let (one, two, own) = (
        Some("AGENTS.md 1\n"),
        Some("AGENTS.md 2\n"),
        Some("own 3\n"),
    );
    // Each case: its lists, its exit, and the count of paths deleted, the base's ADR among them.
    let cases: [(&str, [Option<&str>; 3], i32, usize); 5] = [
        ("kept", [one, one, one], 0, 2),
        ("new", [one, two, two], 0, 2),
        ("edited", [one, None, own], 0, 2),
        ("exec", [one, one, one], 0, 2),
        ("none", [one, two, None], 0, 1),
    ];
    for (case, lists, exit, deleted) in cases {
        if case == "exec" && !cfg!(unix) {
            continue;
        }
        let project = upgrade_budget_fixture(
            &format!("upgrade-budget-{case}"),
            lists,
            false,
            false,
            |project| {
                #[cfg(unix)]
                if case == "exec" {
                    support::write_script(&project.root().join("docs/budget.txt"), "AGENTS.md 1\n");
                }
                let _ = project;
            },
        );
        if case == "exec" {
            let mode = project.git(&["ls-files", "-s", "docs/budget.txt"]);
            assert!(stdout(&mode).starts_with("100755 "), "{}", stdout(&mode));
        }
        let output = project.nuc(&["upgrade", "v0.22.0"]);
        assert_eq!(code(&output), Some(exit), "{case}: {}", stderr(&output));
        assert_eq!(stdout(&output), "", "{case}");
        assert!(
            stderr(&output).contains(&format!(
                "nuc upgrade v0.21.0 -> v0.22.0: 2 written, {deleted} deleted, 0 listed"
            )),
            "{case}: {}",
            stderr(&output)
        );
        assert!(
            std::fs::symlink_metadata(project.root().join("docs/budget.txt")).is_err(),
            "{case}"
        );
    }
}

/// An own script that sources the budget list keeps it, and its line is listed as
/// `upgrade/file:sourced`; a link at the list is listed as `upgrade/file:link` and stays.
/// Verifies: API-upgrade-takes-up-from-floor, G-4
#[test]
fn upgrade_keeps_a_sourced_budget_list_and_lists_a_linked_one() {
    let one = Some("AGENTS.md 1\n");
    let project = upgrade_budget_fixture(
        "upgrade-budget-sourced",
        [one, one, one],
        false,
        false,
        |project| {
            project.write("scripts/own.sh", "set -e\nsource docs/budget.txt\n");
        },
    );
    let output = project.nuc(&["upgrade", "v0.22.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert_eq!(
        out,
        "scripts/own.sh:2: upgrade/file: sources docs/budget.txt, which nuc upgrade deletes at the \
         take-up of v0.22.0; nuc upgrade keeps it: keep it as the project's own, or change the \
         script [upgrade/file:sourced]\n"
    );
    assert_eq!(read(&project, "docs/budget.txt"), "AGENTS.md 1\n");
    if !cfg!(unix) {
        return;
    }
    let project = upgrade_budget_fixture(
        "upgrade-budget-link",
        [one, one, None],
        false,
        false,
        |project| {
            project.write("docs/counts.txt", "AGENTS.md 1\n");
            #[cfg(unix)]
            std::os::unix::fs::symlink("counts.txt", project.root().join("docs/budget.txt"))
                .expect("the link");
        },
    );
    let output = project.nuc(&["upgrade", "v0.22.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.starts_with("docs/budget.txt: upgrade/file: ")
            && out.trim_end().ends_with("[upgrade/file:link]")
            && out.lines().count() == 1,
        "{out}"
    );
    assert!(
        std::fs::symlink_metadata(project.root().join("docs/budget.txt"))
            .is_ok_and(|meta| meta.is_symlink())
    );
}

/// A take-up to a release that still holds the budget ADR replaces a kept list, as before; in a
/// tree with `TEMPLATE-SETUP.md`, the list is decided as every other path, at a release without
/// the budget ADR too.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_replaces_the_budget_list_before_the_cut_and_in_the_setup() {
    let (one, two) = (Some("AGENTS.md 1\n"), Some("AGENTS.md 2\n"));
    for (case, adr, set_up) in [("adr", true, false), ("setup", false, true)] {
        let project = upgrade_budget_fixture(
            &format!("upgrade-budget-before-{case}"),
            [one, two, one],
            adr,
            set_up,
            |_| {},
        );
        let output = project.nuc(&["upgrade", "v0.22.0"]);
        assert_eq!(code(&output), Some(0), "{case}: {}", stderr(&output));
        assert_eq!(read(&project, "docs/budget.txt"), "AGENTS.md 2\n", "{case}");
    }
}

/// `minimum` merges as one value: where only one side changed it, that side's value stands; where
/// both changed it to different values, the project's stays and its line is judged `both`.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_merges_the_minimum_as_one_value() {
    let merged = ["docs/links", "docs/adr-refs", "shell/mode"];
    for (name, new, own, stands, judged) in [
        (
            "upgrade-minimum-release",
            "0.15.0",
            "0.0.0",
            "0.15.0",
            false,
        ),
        (
            "upgrade-minimum-project",
            "0.0.0",
            "0.16.0",
            "0.16.0",
            false,
        ),
        ("upgrade-minimum-both", "0.15.0", "0.16.0", "0.16.0", true),
    ] {
        let project = upgrade_setup_fixture(name, new, own);
        let output = project.nuc(&["upgrade", "v0.20.0"]);
        assert_eq!(
            read(&project, "nuc.toml"),
            upgrade_toml(stands, &merged),
            "{name}"
        );
        let both = "nuc.toml:1: upgrade/file: ";
        assert_eq!(
            stdout(&output)
                .lines()
                .any(|line| line.starts_with(both) && line.ends_with("[upgrade/file:both]")),
            judged,
            "{name}: {}",
            stdout(&output)
        );
    }
}

/// The rest of `nuc.toml` that both sides changed is judged `both`, the merged rules and minimum
/// still written, and a comment on a kept rule's line stays. A setup table the release adds is
/// listed as `upgrade/file:setup` in a tree without `TEMPLATE-SETUP.md`, and written with the setup
/// parts in a tree with it.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_judges_a_rest_both_changed_and_takes_up_setup_parts_in_a_tree_with_template_setup() {
    use support::upgrade::template;
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let table = "\n# The setup's self-test.\n[[check]]\nlabel = \"Setup self-test\"\nrun = \
                 [\"bash\", \".github/scripts/test-setup.sh\"]\n";
    let old = upgrade_toml("0.3.0", &["docs/links"]);
    let new = format!(
        "{}\n# The release's note.\n{table}",
        upgrade_toml("0.3.0", &["docs/links", "docs/adr-refs"])
    );
    let template = template(&[
        (
            "v0.19.0",
            &[
                ("README.md", Some(readme)),
                ("nuc.toml", Some(&old)),
                ("TEMPLATE-SETUP.md", Some("# Set up\n")),
            ],
        ),
        (
            "v0.20.0",
            &[
                ("nuc.toml", Some(&new)),
                (".github/scripts/test-setup.sh", Some("echo test\n")),
            ],
        ),
    ]);
    let own =
        "minimum = \"0.3.0\"\nrules = [\n  \"docs/links\", # ours\n]\n\n# The project's note.\n";
    for set_up in [true, false] {
        let name = format!("upgrade-rest-{set_up}");
        let project =
            support::Fixture::project(&name, own, "# Project\n\n- **Template release:** v0.19.0\n");
        project.write("docs/own.md", "# Own\n");
        if !set_up {
            project.write("TEMPLATE-SETUP.md", "# Set up\n");
        }
        project.commit("Take up v0.19.0");
        project.git(&["switch", "-q", "-c", "feat/take-up"]);
        fetch_release(&project, &template, "v0.19.0");
        fetch_release(&project, &template, "v0.20.0");
        let output = project.nuc(&["upgrade", "v0.20.0"]);
        assert_eq!(code(&output), Some(1), "{name}: {}", stderr(&output));
        let out = stdout(&output);
        let rules = "minimum = \"0.3.0\"\nrules = [\n  \"docs/links\", # ours\n  \
                     \"docs/adr-refs\",\n]\n\n# The project's note.\n";
        assert_eq!(read(&project, "nuc.toml"), rules, "{name}");
        assert!(
            out.lines()
                .any(|l| l.starts_with("nuc.toml: ") && l.ends_with("[upgrade/file:both]")),
            "{name}: {out}"
        );
        let listed = |path: &str| {
            out.lines()
                .any(|l| l.starts_with(&format!("{path}: ")) && l.ends_with("[upgrade/file:setup]"))
        };
        let script = ".github/scripts/test-setup.sh";
        assert_eq!(listed(script), set_up, "{name}: {out}");
        assert_eq!(project.root().join(script).exists(), !set_up, "{name}");
        assert_eq!(
            out.contains("'Setup self-test'") && listed("nuc.toml"),
            set_up,
            "{name}: {out}"
        );
    }
}

/// In a tree with `TEMPLATE-SETUP.md` whose `nuc.toml` rest is the old release's, the merged file
/// is the new release's text: a setup table the release adds is written, and a citation of a
/// `NUC-` ADR the release drops, which only the project's old text named, is no finding.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_writes_a_setup_table_and_reads_citations_in_the_merged_nuc_toml() {
    use support::upgrade::template;
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let (gone, kept) = (cat_id("NUC", "gone-away"), cat_id("NUC", "kept-here"));
    let table = "\n# The setup's self-test.\n[[check]]\nlabel = \"Setup self-test\"\nrun = \
                 [\"bash\", \".github/scripts/test-setup.sh\"]\n";
    let rules = upgrade_toml("0.3.0", &["docs/links"]);
    let old = format!("# Decided by {gone}.\n{rules}");
    let new = format!("# Decided by {kept}.\n{rules}{table}");
    let (gone_file, kept_file) = (format!("docs/adr/{gone}.md"), format!("docs/adr/{kept}.md"));
    let template = template(&[
        (
            "v0.19.0",
            &[
                ("README.md", Some(readme)),
                ("nuc.toml", Some(&old)),
                ("TEMPLATE-SETUP.md", Some("# Set up\n")),
                (&gone_file, Some("# gone\n")),
                (&kept_file, Some("# kept\n")),
            ],
        ),
        (
            "v0.20.0",
            &[
                ("nuc.toml", Some(&new)),
                (&gone_file, None),
                (".github/scripts/test-setup.sh", Some("echo test\n")),
            ],
        ),
    ]);
    let project = support::Fixture::project(
        "upgrade-setup-table",
        &old,
        "# Project\n\n- **Template release:** v0.19.0\n",
    );
    project
        .write("TEMPLATE-SETUP.md", "# Set up\n")
        .write(&gone_file, "# gone\n")
        .write(&kept_file, "# kept\n")
        .commit("Take up v0.19.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.19.0");
    fetch_release(&project, &template, "v0.20.0");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(read(&project, "nuc.toml"), new);
    assert_eq!(
        read(&project, ".github/scripts/test-setup.sh"),
        "echo test\n"
    );
}

/// A project whose `rules` array holds two rules on one line is out of the merge's form: its
/// `nuc.toml` is decided as every other path, and the judgment says why its rules were not merged.
/// Verifies: API-upgrade-takes-up-from-floor
#[test]
fn upgrade_says_why_a_nuc_toml_out_of_the_form_is_not_merged() {
    use support::upgrade::template;
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let old = upgrade_toml("0.0.0", &["docs/links"]);
    let new = upgrade_toml("0.0.0", &["docs/links", "docs/adr-refs"]);
    let template = template(&[
        (
            "v0.19.0",
            &[("README.md", Some(readme)), ("nuc.toml", Some(&old))],
        ),
        ("v0.20.0", &[("nuc.toml", Some(&new))]),
    ]);
    let own = "minimum = \"0.0.0\"\nrules = [\"docs/links\", \"shell/mode\"]\n";
    let project = support::Fixture::project(
        "upgrade-not-merged",
        own,
        "# Project\n\n- **Template release:** v0.19.0\n",
    );
    project
        .write("docs/own.md", "# Own\n")
        .commit("Take up v0.19.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.19.0");
    fetch_release(&project, &template, "v0.20.0");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.lines().any(|l| l.starts_with("nuc.toml: ")
            && l.contains("its rules and its minimum were not merged")
            && l.ends_with("[upgrade/file:both]")),
        "{out}"
    );
    assert_eq!(read(&project, "nuc.toml"), own);
}

/// The measures of a hand-off end to end: the record `nuc gate` writes of a run that passed, the
/// refusal of `tokens -` by `nuc branch ready` where the harness's transcripts hold requests of
/// the branch, and `nuc branch handoff`, on transcripts in a directory of the test's own.
/// Verifies: API-branch-handoff-fills-measures
mod handoff_measures {

    use std::fs;
    use std::path::PathBuf;
    use std::process::{self, Output};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::support::gate::gate_fixture;
    use crate::support::{Fixture, stderr};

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
            fs::write(self.dir.join(name), lines.join("\n") + "\n")
                .expect("the transcript is written");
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

    /// `tokens -` is refused with `[branch/ready:tokens]` where the transcripts hold a request of
    /// the branch, and nothing moves (§6).
    #[test]
    fn ready_refuses_tokens_dash_where_the_branch_has_transcripts() {
        let diverged = crate::support::branch::Diverged::new(
            "ready-tokens",
            crate::support::branch::RELEASE,
            false,
        );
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

    /// Where the transcripts hold no request of the branch, or one cannot be read, or the directory
    /// is not there, `tokens -` stands as before (§6).
    #[test]
    fn ready_accepts_tokens_dash_where_no_transcript_of_the_branch_can_be_read() {
        for case in ["other branch", "unreadable", "no directory"] {
            let diverged = crate::support::branch::Diverged::new(
                "ready-no-tokens",
                crate::support::branch::RELEASE,
                false,
            );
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

    /// A run that passes on a clean tree records the head's tree and its seconds; one with `--only`
    /// or `--changed`, one inside another gate's check, one on a tree with a change, and one that
    /// fails record nothing (§1).
    #[test]
    fn a_gate_that_passes_on_a_clean_tree_records_its_tree_and_seconds() {
        let fixture = gate_fixture("gate-record", "");
        let output = fixture.nuc(&["gate", "--only", "Documentation consistency"]);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        assert_eq!(record(&fixture), None);
        let output = fixture.nuc(&["gate", "--changed"]);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        assert_eq!(record(&fixture), None);
        let output = fixture.nuc_with(&[("NUC_GATE_LOCK_HOLDER", "1")], &["gate"]);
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
    const DRAFT: &str = "docs(handoff): the work\n\n## Summary\n\nThe work.\n\n## Related\n\nNone.\n\n\
                         ## Tests\n\n- Measures: review rounds 2 | repeats 1\n\n## Doubts\n\nNone.\n\n\
                         ## Review\n\nA fresh session.\n";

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

    /// The base of the branch holds the template's ADRs of the sections and of the lanes accepted.
    fn laned(name: &str) -> crate::support::branch::Diverged {
        let adr = |slug: &str| {
            let id = crate::support::cat_id("NUC", slug);
            (
                format!("docs/adr/{id}.md"),
                format!("# {id}: {slug}\n\n- **Status:** 🟢 accepted\n"),
            )
        };
        let (sections, lanes) = (
            adr("handoff-has-five-sections"),
            adr("changes-take-three-lanes"),
        );
        crate::support::branch::Diverged::with_base(
            name,
            crate::support::branch::RELEASE,
            false,
            &[(&sections.0, &sections.1), (&lanes.0, &lanes.1)],
        )
    }

    /// On a recorded head, the draft becomes one empty commit whose Measures line carries the
    /// gate's seconds and the branch's tokens, with its lane and both trailers, which `ready`
    /// accepts (§2–§5).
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

    /// A head with no record, a draft without its Measures line, and a draft's lane below the one
    /// the paths call for each exit 2 with their key and write no commit (§2, §3, §5).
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
            (
                DRAFT.replace("## Doubts\n\nNone.\n\n", ""),
                true,
                " [branch/ready:sections]\n",
            ),
            (
                format!("{DRAFT}\nReviewed-tree: abc1234\n"),
                true,
                " [branch/handoff:draft]\n",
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

    /// The hand-off takes its author and committer from a file `GIT_CONFIG_SYSTEM` names, where the
    /// repository's own configuration names none. Without the identity there, the identity
    /// variables of the environment count for nothing: exit 2, the message naming
    /// `GIT_CONFIG_SYSTEM` and the variables `nuc` does not take, and no commit.
    /// Verifies: SEC-branch-driver-and-identity
    #[test]
    fn handoff_takes_the_identity_of_the_caller_s_configuration() {
        let transcripts = Transcripts::new("handoff-identity");
        let diverged = laned("handoff-identity");
        recorded_green(&diverged.checkout);
        let system = crate::identity_by_system_file(&diverged.checkout);
        diverged.checkout.write("draft.md", DRAFT);
        let args = [
            "branch",
            "handoff",
            "draft.md",
            "--transcripts",
            transcripts.path(),
        ];
        let output = diverged
            .checkout
            .nuc_with(&[("GIT_CONFIG_SYSTEM", &system)], &args);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        let who = diverged
            .checkout
            .git(&["log", "-1", "--format=%an <%ae>|%cn <%ce>"]);
        assert_eq!(
            String::from_utf8_lossy(&who.stdout).trim(),
            "System Person <system@example.invalid>|System Person <system@example.invalid>"
        );

        let diverged = laned("handoff-no-identity");
        recorded_green(&diverged.checkout);
        let system = crate::identity_by_system_file(&diverged.checkout);
        fs::write(&system, "").expect("the system file is emptied");
        diverged.checkout.write("draft.md", DRAFT);
        let head = diverged.checkout.git(&["rev-parse", "HEAD"]).stdout;
        let output = diverged.checkout.nuc_with(
            &[
                ("GIT_CONFIG_SYSTEM", &system),
                ("GIT_COMMITTER_NAME", "Env Person"),
                ("GIT_COMMITTER_EMAIL", "env@example.invalid"),
            ],
            &args,
        );
        assert_eq!(code(&output), Some(2), "{}", stderr(&output));
        let message = stderr(&output);
        assert!(
            message.ends_with(" [branch/handoff:identity]\n"),
            "{message}"
        );
        assert!(message.contains("GIT_CONFIG_SYSTEM"), "{message}");
        assert!(
            message.contains("no GIT_AUTHOR_* or GIT_COMMITTER_*"),
            "{message}"
        );
        assert_eq!(diverged.checkout.git(&["rev-parse", "HEAD"]).stdout, head);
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
}

/// The successor `nuc` lists for `id` in `nuc::explain::SUCCESSORS`, or `id` itself: the record
/// of this repository holds the successor, and `nuc`'s own entries keep the old ADR.
fn successor_of(id: &str) -> &str {
    nuc::explain::SUCCESSORS
        .iter()
        .find(|(old, _, _)| *old == id)
        .map_or(id, |(_, new, _)| *new)
}
