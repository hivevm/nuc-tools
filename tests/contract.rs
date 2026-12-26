//! The command-line contract of `nuc`, clause by clause, on fixture repositories, and `nuc sense`:
//! the names it knows and refuses, `nuc.toml` judged first, `--repo` in place of the bash's
//! `--root`, the release a sensor reports as, and the exits and keys of its refusals. The reports
//! themselves are compared with the bash sensors by the parity harness.
//! Verifies: API-command-line-and-check-keys, API-sensors-ported-to-the-list, G-9

mod support;

use support::gate::{
    copy_name, docs_rules, gate_fixture, newest_runner, stub, table_rules, template_script,
};
use support::upgrade::{UPGRADE_TOML, derived, fetch_release, two_releases};
use support::{CONFIG, Fixture, README, sensor_of, stderr, stdout};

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

/// Verifies: API-toml-refusals-keyed, G-5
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
/// Verifies: API-toml-refusals-keyed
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

/// Verifies: API-toml-refusals-keyed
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

/// Only `nuc hook` answers 3 or 4, where a shim runs a check; no other command exits 3 or 4, on a
/// clean tree, a finding, a refusal, an unknown command, or an explanation.
#[test]
fn no_command_but_hook_exits_three_or_four() {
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
/// Verifies: API-hook-checks-without-runner, API-gate-runs-runner-lists
/// Verifies: API-gate-runs-runner-lists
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

/// `nuc measure` writes its measures on the standard output, ending in `tokens <n>`, and exits 0;
/// where it cannot read a transcript it exits 2, with nothing on the standard output.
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
    assert!(
        stdout(&output).ends_with("tokens 10\n"),
        "{}",
        stdout(&output)
    );

    let output = fixture.nuc(&["measure", "--transcripts", path, "--breakdown"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.starts_with("session s: input 1 cache read 2 cache written 3 output 4\n"),
        "{text}"
    );
    assert!(
        text.ends_with("tokens 10\n"),
        "the breakdown stands before the line: {text}"
    );
    let output = fixture.nuc(&["measure", "--transcripts", path, "--finding"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.starts_with("## Template release\n"), "{text}");
    assert!(
        text.ends_with("tokens 10\n"),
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

/// Every key `nuc` has printed, kept beside this test.
const RULE_KEYS: &str = include_str!("contract.rule-keys");

/// The keys the shims under `shims/` write (API-hook-checks-without-runner):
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

/// Verifies: API-command-line-and-check-keys, API-hook-checks-without-runner, G-6
/// Verifies: API-toml-refusals-keyed, API-sensors-ported-to-the-list
/// Verifies: API-upgrade-across-the-cut
#[test]
fn every_key_stays_once_listed_and_each_reason_is_in_lower_case() {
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
        .chain(
            nuc::upgrade::RUN_REASONS
                .iter()
                .map(|reason| (nuc::upgrade::RUN.to_owned(), (*reason).to_owned())),
        )
        .chain([(nuc::gate::FIXUPS.to_owned(), nuc::gate::FIXUP.to_owned())])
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

/// The rule IDs of the rows of a table of the parity harness, its second field by tabs.
fn parity_rules(text: &str) -> Vec<String> {
    entries(text)
        .filter_map(|line| line.split('\t').nth(1))
        .map(str::to_owned)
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

/// Verifies: API-command-line-and-check-keys, NUC-decisions-cite-tests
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
    let rules: Vec<String> = ["variants.tsv", "normalize.tsv"]
        .iter()
        .flat_map(|name| {
            let path = root.join("tests/parity").join(name);
            parity_rules(&std::fs::read_to_string(path).expect("a parity table is read"))
        })
        .collect();
    let findings = unshown_findings(&keys, &test_texts(), &tables, &rules, UNSHOWN);
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

/// Verifies: API-command-line-and-check-keys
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
        "a rule of several keys shows none of them by a row of the parity harness: {findings:?}"
    );
}

/// Verifies: API-command-line-and-check-keys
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

/// Verifies: API-command-line-and-check-keys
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

/// Verifies: ARCH-rules-git-gate-runs-bash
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
fn the_sensors_left_to_the_bash_and_an_unknown_name_exit_two_with_their_key() {
    let fixture = project("sense-unknown", README, LINE);
    for name in ["red-commits", "repo-settings", "no-such-sensor"] {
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

/// A tree of a release before every sensor's is not decided by any: each exits 2 with its key.
#[test]
fn a_tree_whose_release_has_no_such_sensor_is_not_decided() {
    let fixture = project(
        "sense-release",
        "# Fixture\n\n- **Template release:** v0.0.9\n",
        LINE,
    );
    for key in [
        "[sense/action-refs:release]",
        "[sense/backlog:release]",
        "[sense/binding-adrs:release]",
        "[sense/plain-rules:release]",
        "[sense/plan-frontier:release]",
        "[sense/release-notes:release]",
        "[sense/review-binding:release]",
        "[sense/revision-due:release]",
        "[sense/rule-load:release]",
        "[sense/tests-kept:release]",
        "[sense/work-measures:release]",
    ] {
        let output = fixture.nuc(&["sense", sensor_of(key)]);
        assert_eq!(code(&output), Some(2), "{key}");
        assert_eq!(stdout(&output), "", "{key}");
        assert!(
            stderr(&output).trim_end().ends_with(key),
            "{key}: {}",
            stderr(&output)
        );
    }
}

const EARLIEST: nuc::config::Version = nuc::rules::EARLIEST;

/// A README of the earliest release `nuc` decides.
const RELEASE_LINE: &str = "# Fixture\n\n- **Template release:** v0.14.2\n";
const BINDING_SCRIPT: &str = "scripts/sensor-binding-adrs.sh";

/// `rule-load` runs no script of the tree: on a tree of v0.14.2 and on one that says
/// `unreleased` with a runner, a canary in place of the binding ADRs sensor stays unrun, and the
/// command exits 2 with `[sense/rule-load:blob]`. The tests below copy the template's binding ADRs
/// sensor, and hold the report to the bash's.
/// Verifies: API-sensors-ported-to-the-list
#[test]
fn rule_load_runs_no_script_of_the_tree() {
    let fixture = project("sense-rule-load", RELEASE_LINE, LINE);
    let canary = fixture.root().join("canary-ran");
    fixture.write(
        BINDING_SCRIPT,
        &format!("#!/usr/bin/env bash\ntouch '{}'\n", canary.display()),
    );
    fixture.write("scripts/check-all.sh", "");
    for readme in ["v0.14.2", "unreleased"] {
        fixture.write(
            "README.md",
            &format!("# Fixture\n\n- **Template release:** {readme}\n"),
        );
        let output = fixture.nuc(&["sense", "rule-load"]);
        assert_eq!(code(&output), Some(2), "{readme}");
        assert_eq!(stdout(&output), "", "{readme}");
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with("[sense/rule-load:blob]"),
            "{readme}: {}",
            stderr(&output)
        );
        assert!(!canary.exists(), "{readme}: the canary ran");
    }
}

/// A repository for `rule-load` on v0.14.2: the template's binding ADRs sensor of that release and
/// each library it sources, copied, a `nuc.toml`, `AGENTS.md`, and an ADR in force whose *Applies
/// to* is prose.
/// The expected reports come from the template's `scripts/sensor-rule-load.sh` under
/// `LC_ALL=C`, run on a copy of each fixture.
fn rule_load_fixture(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    assert!(
        template_script(&fixture, BINDING_SCRIPT, EARLIEST),
        "carried"
    );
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
/// Verifies: API-sensors-ported-to-the-list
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

/// Verifies: API-sensors-ported-to-the-list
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

/// A canary where the tree's binding ADRs sensor stands stays unrun; a changed or missing library
/// is not decided either.
///
/// Each case runs `nuc sense rule-load` on the template's scripts of the release, whose blobs `nuc`
/// carries, with one file changed or gone.
/// Verifies: API-sensors-ported-to-the-list
#[test]
fn rule_load_refuses_a_binding_adrs_sensor_or_library_other_than_the_template_s() {
    let fixture = rule_load_fixture("rule-load-canary");
    let canary = fixture.root().join("canary-ran");
    fixture.write(
        BINDING_SCRIPT,
        &format!("#!/usr/bin/env bash\ntouch '{}'\n", canary.display()),
    );
    let shown = rule_load_refused(rule_load(&fixture), "[sense/rule-load:blob]");
    assert!(
        shown.contains(
            "scripts/sensor-binding-adrs.sh is not the template's script of release v0.14.2, by \
             its blob"
        ),
        "{shown}"
    );
    assert!(!canary.exists(), "the canary ran");

    let fixture = rule_load_fixture("rule-load-library");
    fixture.write("scripts/lib/adr.sh", "# Another adr.sh.\n");
    let shown = rule_load_refused(rule_load(&fixture), "[sense/rule-load:blob]");
    assert!(
        shown.contains(
            "scripts/lib/adr.sh, which scripts/sensor-binding-adrs.sh sources or runs, is not the \
             template's library of release v0.14.2"
        ),
        "{shown}"
    );
    std::fs::remove_file(fixture.root().join("scripts/lib/adr.sh")).expect("removed");
    let shown = rule_load_refused(rule_load(&fixture), "[sense/rule-load:blob]");
    assert!(
        shown.contains("has no blob to compare: it is no file"),
        "{shown}"
    );
}

/// On a tree of a release newer than any `nuc` knows to ship a runner, and before the first that
/// ships none, the sensor reports as on one of the newest where the binding ADRs sensor and its
/// libraries are that release's, and refuses where one differs.
/// Verifies: API-sensors-ported-to-the-list
#[test]
fn rule_load_compares_a_tree_of_a_newer_release_at_the_newest_nuc_knows() {
    let fixture = rule_load_fixture("rule-load-newer");
    let known = rule_load(&fixture).expect("a report");
    fixture.write(
        "README.md",
        "# Fixture\n\n- **Template release:** v0.14.9\n",
    );
    assert_eq!(rule_load(&fixture).expect("a report"), known);
    fixture.write("scripts/lib/adr.sh", "# Another adr.sh.\n");
    let shown = rule_load_refused(rule_load(&fixture), "[sense/rule-load:blob]");
    assert!(
        shown.contains(&format!(
            "scripts/lib/adr.sh, which scripts/sensor-binding-adrs.sh sources or runs, is not the \
             template's library of release v{}, the one nuc compares a tree of v0.14.9 at, by \
             its blob",
            newest_runner()
        )),
        "{shown}"
    );
}

/// On a tree of v0.15.0 or later, whose list `nuc` carries, or of `unreleased` without the runner,
/// held to the newest list, the sensor compares no blob: it reports as on v0.14.2 with `nuc`'s
/// port, whether the binding ADRs sensor is another file or none, and runs neither. On v0.14.5 a
/// changed one still refuses, and so does a tree of v0.15.0 with a runner, which is read as its
/// bash reads it and whose blobs `nuc` does not carry, as `nuc gate` decides no such tree.
/// Verifies: API-sensors-ported-to-the-list
#[test]
fn rule_load_compares_no_blob_on_a_tree_whose_list_nuc_carries() {
    let fixture = rule_load_fixture("rule-load-list");
    let known = rule_load(&fixture).expect("a report");
    let canary = fixture.root().join("canary-ran");
    fixture.write(
        BINDING_SCRIPT,
        &format!("#!/usr/bin/env bash\ntouch '{}'\n", canary.display()),
    );
    for readme in ["v0.15.0", "v99.0.0", "unreleased"] {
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
    fixture.write(
        "README.md",
        "# Fixture\n\n- **Template release:** v0.14.5\n",
    );
    rule_load_refused(rule_load(&fixture), "[sense/rule-load:blob]");
    fixture.write(
        "README.md",
        "# Fixture\n\n- **Template release:** v0.15.0\n",
    );
    fixture.write("scripts/check-all.sh", "");
    rule_load_refused(rule_load(&fixture), "[sense/rule-load:blob]");
    assert!(!canary.exists(), "the canary ran");
}

/// The bash reports 56 words on both trees, its binding ADRs sensor 53; `nuc`'s port refuses each,
/// and the sensor exits 2 with its own key, the port's in its message.
/// Verifies: API-sensors-ported-to-the-list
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
/// Verifies: API-sensors-ported-to-the-list
#[test]
fn rule_load_refuses_a_skill_whose_name_awk_splits() {
    let fixture = rule_load_fixture("rule-load-skill-name");
    fixture.write(".agents/skills/a b/SKILL.md", "one\n");
    rule_load_refused(rule_load(&fixture), "[sense/rule-load:name]");
}

/// What the bash reads through a link outside the repository, or as 0 words since it cannot read
/// it, is not decided.
/// Verifies: API-sensors-ported-to-the-list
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
/// Verifies: API-sensors-ported-to-the-list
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
/// Verifies: API-sensors-ported-to-the-list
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
/// Verifies: API-sensors-ported-to-the-list, Q-1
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
/// Verifies: API-sensors-ported-to-the-list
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
/// Verifies: API-sensors-ported-to-the-list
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
/// these tests expect; the sensor scenarios of the parity harness hold the template's report.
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

/// The report of the bash of v0.14.2 on the twin of the history.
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
/// as the bash of v0.14.2, the repeats and the tokens of each merge, and alike where the README
/// says `unreleased`; twice or as many repeats as rounds read as unknown. The hours are the same
/// under two time zones, since git gives the times in seconds since the epoch.
/// Verifies: API-sensors-ported-to-the-list
#[test]
fn work_measures_reports_the_merges_as_the_bash() {
    for release in ["v0.14.2", "unreleased"] {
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

/// `nuc sense release-notes` on v0.14.2 reads the field of each merge since the tag from the
/// hand-off commit of its branch, else from the merge message, and says where neither has it; the
/// tag is the one `--since` names, else the tag `v*` of the highest version, not the newest;
/// `--since` a name that is no tag exits 2.
/// Verifies: API-sensors-ported-to-the-list
#[test]
fn release_notes_reads_the_field_of_each_merge_as_the_bash() {
    let fixture = merges_fixture("sense-notes", "v0.14.2");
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
/// Verifies: API-sensors-ported-to-the-list
#[cfg(unix)]
#[test]
fn release_notes_refuses_a_tag_whose_name_is_no_utf_8() {
    use std::io::Write;
    let fixture = merges_fixture("sense-notes-name", "v0.14.2");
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
/// Verifies: API-sensors-ported-to-the-list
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
/// Verifies: API-sensors-ported-to-the-list
#[test]
fn work_measures_and_release_notes_say_when_there_is_nothing_to_read() {
    let fixture = merges_fixture("sense-nothing", "v0.14.2");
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
    for release in ["v0.14.2", "unreleased"] {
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
/// Verifies: API-releases-nuc-knows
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
        revision_due_at(&fixture, "v0.14.2"),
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
        revision_due_at(&fixture, "v0.14.2"),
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
    for release in ["v0.14.2", "unreleased"] {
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
    for release in ["v0.14.2", "unreleased"] {
        assert_eq!(
            revision_due_at(&fixture, release),
            (Some(0), not_due(2, 9)),
            "{release}"
        );
    }
}

/// The closing merge is the innermost merge whose range holds the closing commit, and a merge of a
/// `feat/` branch gives its spec none of its range: the bash's readings of the closing merge.
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
    for release in ["v0.14.2", "unreleased"] {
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
    for release in ["v0.14.2", "unreleased"] {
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
#[test]
fn revision_due_leaves_a_deletion_of_another_spec_to_it() {
    let named = gathered(
        "sense-revision-elsewhere",
        &["s1", "s2"],
        "s1",
        "docs/plan/s2/01-a.md",
    );
    assert_eq!(revision_due_at(&named, "v0.14.2"), (Some(0), not_due(2, 9)));
    let numbered = gathered(
        "sense-revision-numbered",
        &["1", "01"],
        "1",
        "docs/plan/01/01-a.md",
    );
    for release in ["v0.14.2", "unreleased"] {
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
    assert_eq!(revision_due_at(&word, "v0.14.2"), (Some(0), not_due(2, 9)));
    let notes = planned("sense-revision-notes", 9, &["1"]);
    notes.write("docs/plan/0x1/notes.md", "x\n");
    notes.commit("notes");
    notes.git(&["switch", "-q", "-c", "revise"]);
    change(&notes, "work", &["src/x.rs", "-docs/plan/0x1/notes.md"]);
    change(&notes, "close", &["-docs/plan/1/spec.md"]);
    merge(&notes, "revise", "Merge pull request #2 from o/revise");
    change(&notes, "other", &["tools/t"]);
    assert_eq!(
        revision_due_at(&notes, "v0.14.2"),
        (Some(0), format!("{}{}", not_due(1, 9), left_line(1, "1")))
    );
}

/// The commits the merge of a ticket branch of the open spec s2 brings in are s2's, though the
/// same merge closes s1, so they count.
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
        revision_due_at(&fixture, "v0.14.2"),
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
/// that reads as an option, wherever it stands, on v0.14.2 and on a tree that says `unreleased`.
#[test]
fn a_sensor_reads_its_positional_arguments_by_one_rule() {
    let sensors = [
        "tests-kept",
        "plain-rules",
        "binding-adrs",
        "review-binding",
    ];
    for release in ["v0.14.2", "unreleased"] {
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
/// reason; on a tree of v0.14.5 it reports the bare `#[ignore]` alone, as its bash does.
/// Verifies: API-tests-kept-reads-every-ignore
#[test]
fn tests_kept_reads_every_ignore_on_a_tree_held_to_the_list() {
    for (release, reported) in [("v0.15.0", true), ("v0.14.5", false)] {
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
/// the rules (Q-7). The parity scenario `plain_filtered` holds the report to the bash's.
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
/// clean checkout, as CI runs the gate, with the driver configured and without one. The parity
/// scenario `plain_filtered_added` holds the report to the bash's.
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
    for (release, reason) in [("v0.14.1", "release"), ("v0.7.0", "release")] {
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
        let (exit, report) = plain_rules_at(&fixture, "v0.14.2");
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
        ("v0.14.2", &["--path", "zzz"][..]),
        ("v0.14.2", &["main", "work"][..]),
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
        rows("v0.14.2"),
        ["  - FIX-c-rule: the code under `src/`, and `README.md`"]
    );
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
        (&fixture, "[sense/backlog:environment]"),
        (&fixture, "[sense/binding-adrs:environment]"),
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

/// The eleven sensors API-sensors-ported-to-the-list ports
/// are known to `nuc sense`: none is refused as unknown, and the two it leaves to the bash are
/// refused as unknown by
/// `the_sensors_left_to_the_bash_and_an_unknown_name_exit_two_with_their_key`.
#[test]
fn every_sensor_the_adr_ports_is_known() {
    let ported = [
        "action-refs",
        "backlog",
        "binding-adrs",
        "plain-rules",
        "plan-frontier",
        "release-notes",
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
        // The fixture carries no `scripts/sensor-binding-adrs.sh`, so rule-load exits 2 by blob
        // whatever `src/gate.blobs` holds: the tests of `rule_load_fixture` hold its report.
        if name == "rule-load" {
            assert!(
                stderr(&output)
                    .trim_end()
                    .ends_with("[sense/rule-load:blob]"),
                "{name}: {}",
                stderr(&output)
            );
            continue;
        }
        assert_ne!(stdout(&output), "", "{name}: {}", stderr(&output));
    }
}

/// A branch off main for `review-binding`: an ADR's text with code, then more code, and the
/// hand-off commit, which names the tree of the first of them as reviewed. Returns the head.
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

/// A project of v0.14.2 on main, and the branch feature checked out.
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
/// Verifies: API-releases-nuc-knows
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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
/// Verifies: API-releases-nuc-knows API-toml-rules-and-hooks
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

/// A commit the review did not see is listed where its parent is none, as the root of a history
/// merged in: its tree differs from no tree, as the bash reports it.
/// Verifies: API-toml-rules-and-hooks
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
/// Verifies: API-releases-nuc-knows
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
/// Verifies: API-releases-nuc-knows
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
/// Verifies: API-sensors-ported-to-the-list, Q-12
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

/// Verifies: API-upgrade-across-the-cut, G-4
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
    let output = project.nuc(&["upgrade", "v0.15.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("nuc upgrade v0.14.2 -> v0.15.0: 6 written, 1 deleted, 0 listed"),
        "{}",
        stderr(&output)
    );
    assert_eq!(read(&project, "AGENTS.md"), "# Agents v0.15.0\n");
    assert_eq!(read(&project, "docs/adr/NUC.blobs"), "blobs v0.15.0\n");
    assert_eq!(
        read(&project, "docs/adr/NUC-changed.md"),
        "# NUC-changed v0.15.0\n"
    );
    assert_eq!(read(&project, "docs/adr/NUC-new.md"), "# NUC-new\n");
    assert!(!project.root().join("docs/adr/NUC-gone.md").exists());
    let mut expected =
        "# Project\n\nIt took up v0.14.2 once.\n\n- **Template release:** v0.15.0 — \
                        the release of NUC this project carries.\n"
            .as_bytes()
            .to_vec();
    expected.extend_from_slice(b"\nCaf\xe9.\n");
    assert_eq!(
        std::fs::read(project.root().join("README.md")).expect("read"),
        expected
    );
    // The script the project left as v0.14.2 had it is taken up; nuc writes no index and no commit.
    assert_eq!(read(&project, "scripts/check-docs.sh"), "echo v0.15.0\n");
    let status = stdout(&project.git(&["status", "--porcelain"]));
    assert_eq!(
        status,
        " M AGENTS.md\n M README.md\n M docs/adr/NUC-changed.md\n D docs/adr/NUC-gone.md\n M \
         docs/adr/NUC.blobs\n M scripts/check-docs.sh\n?? docs/adr/NUC-new.md\n"
    );
}

/// Verifies: API-upgrade-across-the-cut, G-4
#[test]
fn upgrade_takes_up_every_path_the_project_left_and_lists_the_rest() {
    use support::upgrade::{three_way_project, three_way_releases};
    let template = three_way_releases();
    let project = three_way_project(&template);
    let output = project.nuc(&["upgrade", "v0.15.0"]);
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
    assert_eq!(read(&project, "scripts/taken.sh"), "taken v0.15.0\n");
    assert_eq!(read(&project, "scripts/new.sh"), "new\n");
    assert!(!project.root().join("scripts/gone.sh").exists());
    assert_eq!(read(&project, "swap-a/inner.md"), "now inner\n");
    assert_eq!(read(&project, "swap-b"), "now a file\n");
    // The README both changed keeps the project's bytes, its release line moved.
    assert_eq!(
        read(&project, "README.md"),
        "# Project\n\n- **Template release:** v0.15.0\n"
    );
    assert!(
        stderr(&output).contains("5 written, 3 deleted, 5 listed"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: API-upgrade-across-the-cut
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
        let output = project.nuc(&["upgrade", "v0.15.0"]);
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

/// Verifies: API-upgrade-across-the-cut
#[test]
fn upgrade_takes_up_a_readme_the_project_left_and_keeps_its_release_line() {
    use support::upgrade::{three_way_project, three_way_releases};
    let template = three_way_releases();
    let project = three_way_project(&template);
    project
        .write(
            "README.md",
            "# NUC\n\n- **Template release:** v0.14.2 — this release.\n",
        )
        .commit("The template's README");
    let output = project.nuc(&["upgrade", "v0.15.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        !stdout(&output).contains("README.md"),
        "{}",
        stdout(&output)
    );
    assert_eq!(
        read(&project, "README.md"),
        "# NUC\n\n- **Template release:** v0.15.0 — this release.\n"
    );
    assert!(
        stderr(&output).contains("5 written, 3 deleted, 4 listed"),
        "{}",
        stderr(&output)
    );
}

/// Verifies: API-upgrade-across-the-cut
#[cfg(unix)]
#[test]
fn upgrade_writes_the_mode_of_the_new_release() {
    use std::os::unix::fs::PermissionsExt;
    let template = two_releases();
    template.git(&["update-index", "--chmod=+x", "docs/adr/NUC-kept.md"]);
    template.git(&["commit", "-q", "-m", "v0.15.1"]);
    template.git(&["tag", "-a", "-m", "NUC v0.15.1", "v0.15.1"]);
    let project = derived(&template);
    fetch_release(&project, &template, "v0.15.1");
    // The release before, taken up first, so that no release is skipped.
    let output = project.nuc(&["upgrade", "v0.15.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    project.commit("Take up v0.15.0");
    let output = project.nuc(&["upgrade", "v0.15.1"]);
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

/// Verifies: API-upgrade-across-the-cut
#[test]
fn upgrade_lists_a_mode_the_working_tree_cannot_carry() {
    let template = two_releases();
    template.git(&["update-index", "--chmod=+x", "docs/adr/NUC-kept.md"]);
    template.git(&["commit", "-q", "-m", "v0.15.1"]);
    template.git(&["tag", "-a", "-m", "NUC v0.15.1", "v0.15.1"]);
    let project = derived(&template);
    fetch_release(&project, &template, "v0.15.1");
    project.git(&["config", "core.fileMode", "false"]);
    let output = project.nuc(&["upgrade", "v0.15.1"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    // The jump past v0.15.0 lists its notes; the mode stands beside the rest of the plan, written.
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
    assert_eq!(read(&project, "AGENTS.md"), "# Agents v0.15.0\n");
}

/// The setup of a case of a refusal: the project and the template.
type Setup = fn(&Fixture, &Fixture);

/// Each refusal of `nuc upgrade`: its key, the arguments, and what makes the project refuse.
fn upgrade_refusals() -> Vec<(&'static str, &'static [&'static str], Setup)> {
    vec![
        ("[upgrade/run:usage]", &[], |_, _| {}),
        ("[upgrade/run:usage]", &["v0.15.0", "v0.16.0"], |_, _| {}),
        ("[upgrade/run:usage]", &["0.15.0"], |_, _| {}),
        ("[upgrade/run:main]", &["v0.15.0"], |p, _| {
            p.git(&["switch", "-q", "main"]);
        }),
        ("[upgrade/run:changed]", &["v0.15.0"], |p, _| {
            p.write("AGENTS.md", "# Agents, unstaged\n");
        }),
        ("[upgrade/run:changed]", &["v0.15.0"], |p, _| {
            p.write("notes.txt", "untracked\n");
        }),
        ("[upgrade/run:changed]", &["v0.15.0"], |p, _| {
            p.write("AGENTS.md", "# Agents, staged\n");
            p.git(&["add", "AGENTS.md"]);
            p.write("AGENTS.md", "# Agents v0.14.2\n");
        }),
        ("[upgrade/run:release]", &["v0.15.0"], |p, _| {
            p.write("README.md", "- **Template release:** banana\n")
                .commit("Unreadable");
        }),
        ("[upgrade/run:release]", &["v0.15.0"], |p, _| {
            p.git(&["rm", "-q", "README.md"]);
            p.commit("No README");
        }),
        ("[upgrade/run:release]", &["v0.15.0"], |p, _| {
            // The first release line is no UTF-8; a later example line is not written in its
            // place.
            let readme =
                b"- **Template release:** v0.14.2 caf\xe9\n\n**Template release:** v0.14.2\n";
            std::fs::write(p.root().join("README.md"), readme).expect("written");
            p.commit("Latin-1 line");
        }),
        ("[upgrade/run:release]", &["v0.15.0"], |p, _| {
            p.write("README.md", "- **Template release:** unreleased\n")
                .commit("Unreleased");
        }),
        ("[upgrade/run:release]", &["v0.15.0"], |p, _| {
            p.write("README.md", "- **Template release:** v0.14.2, forked\n")
                .commit("Fork");
        }),
        ("[upgrade/run:old]", &["v0.15.0"], |p, _| {
            p.write("README.md", "- **Template release:** v0.14.1\n")
                .commit("Old");
        }),
        ("[upgrade/run:order]", &["v0.14.2"], |_, _| {}),
        ("[upgrade/run:ref]", &["v0.17.0"], |_, _| {}),
        ("[upgrade/run:ref]", &["v0.17.1"], |p, t| {
            let source = t.root().to_str().expect("a UTF-8 path").to_owned();
            p.git(&[
                "fetch",
                "-q",
                "--no-tags",
                &source,
                "refs/tags/v0.17.1:refs/template/v0.17.1",
            ]);
        }),
        ("[upgrade/run:ref]", &["v0.15.0"], |p, t| {
            // The annotated tag v0.17.0 where v0.15.0 is asked for.
            let source = t.root().to_str().expect("a UTF-8 path").to_owned();
            let refspec = "refs/tags/v0.17.0:refs/template/v0.15.0";
            p.git(&["fetch", "-q", "--no-tags", "--force", &source, refspec]);
        }),
        ("[upgrade/run:version]", &["v0.17.0"], |p, t| {
            fetch_release(p, t, "v0.17.0")
        }),
        ("[upgrade/run:version]", &["v0.18.0"], |p, t| {
            fetch_release(p, t, "v0.18.0")
        }),
    ]
}

/// A project on v0.14.2 whose template ships no `nuc.toml` takes up v0.15.0, the first release
/// that ships one, whose minimum this `nuc` meets: the release's `nuc.toml` is judged and taken up
/// as a file the template adds.
/// Verifies: API-upgrade-across-the-cut, G-4, G-5
#[test]
fn upgrade_takes_up_the_first_release_with_a_nuc_toml_into_a_project_without_one() {
    use support::upgrade::template;
    let readme = "# NUC\n\n- **Template release:** v0.14.2 — this release.\n";
    let template = template(&[
        (
            "v0.14.2",
            &[
                ("README.md", Some(readme)),
                ("AGENTS.md", Some("# Agents v0.14.2\n")),
            ],
        ),
        (
            "v0.15.0",
            &[
                ("AGENTS.md", Some("# Agents v0.15.0\n")),
                ("nuc.toml", Some(UPGRADE_TOML)),
            ],
        ),
    ]);
    let project = Fixture::new("upgrade-no-toml");
    project
        .write(
            "README.md",
            "# Project\n\n- **Template release:** v0.14.2\n",
        )
        .write("AGENTS.md", "# Agents v0.14.2\n")
        .commit("Take up v0.14.2");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.14.2");
    fetch_release(&project, &template, "v0.15.0");
    let output = project.nuc(&["upgrade", "v0.15.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(read(&project, "AGENTS.md"), "# Agents v0.15.0\n");
    assert_eq!(read(&project, "nuc.toml"), UPGRADE_TOML);
    assert_eq!(
        read(&project, "README.md"),
        "# Project\n\n- **Template release:** v0.15.0\n"
    );
}

/// A write of the plan that fails once the run has written refuses it, `write`, and names what
/// it wrote before: here a directory the user may not write to, which `scripts/check-docs.sh`
/// of the new release stands in.
/// Verifies: API-upgrade-across-the-cut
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
    let output = project.nuc(&["upgrade", "v0.15.0"]);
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

/// Verifies: API-upgrade-across-the-cut, G-5
#[test]
fn every_refusal_of_upgrade_writes_nothing_and_ends_in_its_key() {
    let template = two_releases();
    // v0.17.0, the first release that ships a nuc.toml, asks for a nuc newer than this one; v0.17.1
    // is a tag that is not annotated, on the same commit, refused before its nuc.toml is read.
    template
        .write("nuc.toml", "minimum = \"99.0.0\"\nrules = []\n")
        .commit("v0.17.0");
    template.git(&["tag", "-a", "-m", "NUC v0.17.0", "v0.17.0"]);
    template.git(&["tag", "v0.17.1"]);
    // v0.18.0 ships a nuc.toml this nuc cannot read.
    template
        .write("nuc.toml", "unknown = 1\n")
        .commit("v0.18.0");
    template.git(&["tag", "-a", "-m", "NUC v0.18.0", "v0.18.0"]);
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

/// A project of v0.14.1, before v0.14.2, the earliest release `nuc` takes up from, is refused with
/// the reason `old`, exit 2, and the step it takes first named, whatever release it asks for;
/// nothing is written.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn upgrade_refuses_a_project_of_v0_14_1_as_old() {
    let template = two_releases();
    let project = derived(&template);
    project
        .write(
            "README.md",
            "# Project\n\n- **Template release:** v0.14.1\n",
        )
        .commit("Old");
    let before = work_tree(&project);
    for tag in ["v0.14.2", "v0.15.0"] {
        let output = project.nuc(&["upgrade", tag]);
        assert_eq!(code(&output), Some(2), "{tag}: {}", stderr(&output));
        assert_eq!(stdout(&output), "", "{tag}");
        let err = stderr(&output);
        assert!(
            err.contains(
                "the project carries v0.14.1, before v0.14.2, the earliest nuc takes up from: it \
                 takes up v0.14.2 first with nuc 0.8.0"
            ),
            "{tag}: {err}"
        );
        assert!(
            err.trim_end().ends_with("[upgrade/run:old]"),
            "{tag}: {err}"
        );
        assert_eq!(work_tree(&project), before, "{tag}");
    }
}

/// Verifies: API-upgrade-across-the-cut, G-5
#[test]
fn upgrade_judges_nuc_toml_before_anything_else() {
    let template = two_releases();
    let project = derived(&template);
    project
        .write("nuc.toml", "minimum = \"99.0.0\"\nrules = []\n")
        .commit("Newer");
    project.write("notes.txt", "untracked\n");
    let output = project.nuc(&["upgrade", "v0.15.0"]);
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

/// v0.14.2 to v0.16.0 of a template whose v0.15.0 removes the first ADR of `recut_ids` from its
/// base, and a project derived from v0.14.2 that cites it, with the three tags fetched.
fn recut() -> (Fixture, Fixture) {
    use support::upgrade::template;
    let (gone, kept) = recut_ids();
    let (gone_file, kept_file) = (format!("docs/adr/{gone}.md"), format!("docs/adr/{kept}.md"));
    let (gone_text, kept_text) = (format!("# {gone}\n"), format!("# {kept}\n"));
    let (cites_gone, cites_kept) = (
        format!("# As {gone} says.\n"),
        format!("# As {kept} says.\n"),
    );
    let kept_later = format!("# {kept}, v0.16.0\n");
    let readme = "# NUC\n\n- **Template release:** v0.14.2 — this release.\n";
    let template = template(&[
        (
            "v0.14.2",
            &[
                ("README.md", Some(readme)),
                (&gone_file, Some(&gone_text)),
                (&kept_file, Some(&kept_text)),
                ("scripts/cites.sh", Some(&cites_gone)),
            ],
        ),
        (
            "v0.15.0",
            &[(&gone_file, None), ("scripts/cites.sh", Some(&cites_kept))],
        ),
        ("v0.16.0", &[(&kept_file, Some(&kept_later))]),
    ]);
    let project = Fixture::project(
        "upgrade-recut",
        UPGRADE_TOML,
        "# Project\n\n- **Template release:** v0.14.2\n",
    );
    project
        .write(&gone_file, &gone_text)
        .write(&kept_file, &kept_text)
        .write("scripts/cites.sh", &cites_gone)
        // A copy of another record, which TEST-copies-keep-foreign-identifiers has left as it is.
        .write(
            "tests/parity/copied.sh",
            &format!("# The bash of v0.14.2 cites {gone}.\n"),
        )
        .write(
            "docs/adr/own.md",
            &format!(
                "# Own\n\nIt narrows {gone} §2 and {kept} §1.\n\nNot `{gone}`, a code span.\n"
            ),
        )
        .commit("Take up v0.14.2");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    for tag in ["v0.14.2", "v0.15.0", "v0.16.0"] {
        fetch_release(&project, &template, tag);
    }
    (template, project)
}

/// Verifies: API-upgrade-across-the-cut
#[test]
fn upgrade_lists_each_citation_of_a_nuc_adr_the_new_release_lacks() {
    let (gone, kept) = recut_ids();
    let (_template, project) = recut();
    let own = read(&project, "docs/adr/own.md");
    let copied = read(&project, "tests/parity/copied.sh");
    let output = project.nuc(&["upgrade", "v0.15.0"]);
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

/// Verifies: API-upgrade-across-the-cut
#[test]
fn upgrade_lists_a_take_up_that_skips_a_release() {
    let (_template, project) = recut();
    let output = project.nuc(&["upgrade", "v0.16.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    let notes: Vec<&str> = out
        .lines()
        .filter(|line| line.contains("upgrade/notes"))
        .collect();
    assert_eq!(notes.len(), 1, "{out}");
    assert!(
        notes[0]
            .starts_with("README.md: upgrade/notes: the take-up from v0.14.2 to v0.16.0 skips ")
            && notes[0].ends_with(" [upgrade/notes:skipped]"),
        "{}",
        notes[0]
    );
}

/// Verifies: API-upgrade-across-the-cut, G-6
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

/// Across the cut, an unchanged runner and the template's scripts are gone, the project's own
/// script stays, and the take-up exits 0.
/// Verifies: API-upgrade-across-the-cut, G-4
#[test]
fn upgrade_across_the_cut_deletes_an_unchanged_runner_and_keeps_the_project_s_scripts() {
    use support::upgrade::{CUT_RUNNER, CUT_TOML, across_the_cut, across_the_cut_project};
    let template = across_the_cut();
    let project = across_the_cut_project(&template, CUT_RUNNER);
    let output = project.nuc(&["upgrade", "v0.15.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    for gone in [
        "scripts/check-all.sh",
        "scripts/check-docs.sh",
        "scripts/check-hooks.sh",
    ] {
        assert!(!project.root().join(gone).exists(), "{gone}");
    }
    assert_eq!(read(&project, "scripts/own.sh"), "echo own\n");
    assert_eq!(read(&project, "nuc.toml"), CUT_TOML);
}

/// Across the cut, a `run` line of the project's own becomes a check of `nuc.toml` with its label,
/// and no runner is left.
/// Verifies: API-upgrade-across-the-cut, G-4
#[test]
fn upgrade_across_the_cut_moves_a_run_line_of_the_project_s_own_into_nuc_toml() {
    use support::upgrade::{CUT_RUNNER, CUT_TOML, across_the_cut, across_the_cut_project};
    let template = across_the_cut();
    let runner = format!("{CUT_RUNNER}run \"Own check\" scripts/own.sh --strict\n");
    let project = across_the_cut_project(&template, &runner);
    let output = project.nuc(&["upgrade", "v0.15.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(!project.root().join("scripts/check-all.sh").exists());
    let toml = read(&project, "nuc.toml");
    assert!(toml.starts_with(CUT_TOML), "{toml}");
    assert!(
        toml.ends_with(
            "[[check]]\nlabel = \"Own check\"\nrun = [\"bash\", \"scripts/own.sh\", \"--strict\"]\n"
        ),
        "{toml}"
    );
    assert!(
        stderr(&output).contains("nuc upgrade v0.14.5 -> v0.15.0: 2 written, 3 deleted, 0 listed"),
        "{}",
        stderr(&output)
    );
    let config = nuc::config::read(&toml, nuc::config::Version(0, 12, 0)).expect("readable");
    assert_eq!(config.checks.len(), 1);
    assert_eq!(config.checks[0].label, "Own check");
}

/// Across the cut, a line with an operator is `upgrade/runner:unmoved`, exits 1, and stands as a
/// comment in `nuc.toml`; a `run` line of the old runner the project dropped is
/// `upgrade/runner:dropped`.
/// Verifies: API-upgrade-across-the-cut, G-4
#[test]
fn upgrade_across_the_cut_lists_a_line_it_cannot_move_and_a_line_the_project_dropped() {
    use support::upgrade::{CUT_RUNNER, across_the_cut, across_the_cut_project};
    let template = across_the_cut();
    let runner = CUT_RUNNER.replace("run \"Hooks pin\" scripts/check-hooks.sh\n", "")
        + "run \"Piped\" scripts/own.sh | tee log\n";
    let project = across_the_cut_project(&template, &runner);
    let output = project.nuc(&["upgrade", "v0.15.0"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.contains("scripts/check-all.sh:4: ") && out.contains("[upgrade/runner:unmoved]"),
        "{out}"
    );
    assert!(
        out.contains("Hooks pin") && out.contains("[upgrade/runner:dropped]"),
        "{out}"
    );
    assert!(!project.root().join("scripts/check-all.sh").exists());
    let toml = read(&project, "nuc.toml");
    assert!(
        toml.ends_with("\n# run \"Piped\" scripts/own.sh | tee log\n"),
        "{toml}"
    );
}

/// Across the cut, a project that left its `nuc.toml` takes up the template's, which turns on the
/// budget rules; with a skill of the template it changed, `nuc check` stays green there, since a
/// project counts only the base. The take-up raises its `minimum` and names the raise.
/// Verifies: API-rules-read-list-without-scripts, API-upgrade-across-the-cut
#[test]
fn a_project_that_takes_up_the_budget_rules_across_the_cut_stays_green() {
    use support::upgrade::{CUT_RUNNER, UPGRADE_TOML, fetch_release, template};
    let toml = "minimum = \"0.3.0\"\nrules = [\"budget/list\", \"budget/size\"]\n";
    let readme = "# NUC\n\n- **Template release:** v0.14.5 — this release.\n";
    let template = template(&[
        (
            "v0.14.5",
            &[
                ("README.md", Some(readme)),
                ("AGENTS.md", Some("# Agents\n")),
                ("nuc.toml", Some(UPGRADE_TOML)),
                (".agents/skills/s/SKILL.md", Some("one two\n")),
                ("scripts/check-all.sh", Some(CUT_RUNNER)),
            ],
        ),
        (
            "v0.15.0",
            &[
                ("nuc.toml", Some(toml)),
                (
                    "docs/budget.txt",
                    Some("2 AGENTS.md\n2 .agents/skills/s/\n"),
                ),
                ("scripts/check-all.sh", None),
            ],
        ),
    ]);
    let project = Fixture::project(
        "upgrade-cut-budget",
        UPGRADE_TOML,
        "# Project\n\n- **Template release:** v0.14.5 — the release of NUC.\n",
    );
    project
        .write("AGENTS.md", "# Agents\n")
        .write(".agents/skills/s/SKILL.md", "one two three four\n")
        .write("scripts/check-all.sh", CUT_RUNNER)
        .commit("Take up v0.14.5");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.14.5");
    fetch_release(&project, &template, "v0.15.0");
    let output = project.nuc(&["upgrade", "v0.15.0"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    // The take-up raises the template's minimum to the first nuc that carries the list of v0.15.0,
    // and names the raise.
    assert_eq!(
        read(&project, "nuc.toml"),
        toml.replace("\"0.3.0\"", "\"0.12.0\"")
    );
    assert!(
        stderr(&output).contains(
            "nuc upgrade: nuc.toml: 'minimum' raised from 0.3.0 to 0.12.0, the oldest nuc that \
             reads what the take-up wrote."
        ),
        "{}",
        stderr(&output)
    );
    let output = project.nuc(&["check"]);
    assert_eq!(
        code(&output),
        Some(0),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    // The template itself counts the skill.
    project.write("TEMPLATE-SETUP.md", "# Setup\n");
    let output = project.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("[budget/size:over]"),
        "{}",
        stdout(&output)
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
/// Verifies: API-branch-commands-keep-remote-hooks SEC-git-transport-on-users-route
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
/// Verifies: API-branch-commands-keep-remote-hooks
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
/// Verifies: API-branch-commands-keep-remote-hooks G-10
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
/// Verifies: API-branch-commands-keep-remote-hooks G-10 API-command-line-and-check-keys §8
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
/// Verifies: SEC-branch-merges-through-own-driver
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

/// A tree whose release has no drop script is not decided.
/// Verifies: API-branch-commands-keep-remote-hooks G-10
#[test]
fn branch_drop_refuses_a_release_without_the_script() {
    let merged = support::branch::Merged::new(
        "branch-release",
        "# Fixture\n\n- **Template release:** v0.4.0\n",
    );
    let output = merged.checkout.nuc(&["branch", "drop"]);
    assert_eq!(code(&output), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[branch/drop:release]"),
        "{}",
        stderr(&output)
    );
    assert_eq!(merged.head(), "feat/work");
}

/// A tree of v0.14.1, before v0.14.2, the earliest release `nuc` decides, is not decided by any
/// sensor or by `nuc branch drop` or `nuc branch ready`: each exits 2, writes nothing on the
/// standard output, and names v0.14.2.
/// Verifies: API-releases-nuc-knows
#[test]
fn a_tree_of_v0_14_1_is_refused_by_sense_and_branch() {
    let readme = "# Fixture\n\n- **Template release:** v0.14.1\n";
    let fixture = project("sense-floor", readme, LINE);
    for sensor in nuc::sense::ALL {
        let output = fixture.nuc(&["sense", sensor.name]);
        assert_eq!(
            code(&output),
            Some(2),
            "{}: {}",
            sensor.name,
            stdout(&output)
        );
        assert_eq!(stdout(&output), "", "{}", sensor.name);
        let err = stderr(&output);
        assert!(err.contains("before v0.14.2"), "{err}");
        assert!(
            err.trim_end()
                .ends_with(&format!("[sense/{}:release]", sensor.name)),
            "{err}"
        );
    }
    for command in ["drop", "ready"] {
        let merged = support::branch::Merged::new(&format!("branch-floor-{command}"), readme);
        let output = merged.checkout.nuc(&["branch", command]);
        assert_eq!(code(&output), Some(2), "{command}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{command}");
        let err = stderr(&output);
        assert!(err.contains("before v0.14.2"), "{err}");
        assert!(
            err.trim_end()
                .ends_with(&format!("[branch/{command}:release]")),
            "{err}"
        );
        assert_eq!(merged.head(), "feat/work", "{command}");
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
/// Verifies: API-branch-commands-keep-remote-hooks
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
/// Verifies: API-branch-commands-keep-remote-hooks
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
/// Verifies: API-branch-commands-keep-remote-hooks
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
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: API-branch-commands-keep-remote-hooks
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

/// Two clones claim the same ticket on one remote: one claims it, the other exits 2 as the script
/// does, and the remote holds the one branch the first pushed.
/// Verifies: API-branch-commands-keep-remote-hooks G-10 API-command-line-and-check-keys §8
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
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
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

/// The ends of `nuc branch` that carry no key: a refusal of the script's, exit 1, and a lost claim,
/// exit 2, whose line opens with the script's label. A refusal before the subcommand runs exits 2
/// with a line that opens with `nuc:` and no `branch/` key, but a claim outside a git working
/// tree, which exits 1 with its script's line.
/// `branch_drop_refuses_an_active_filter_before_it_writes` holds a refusal with a key.
/// Verifies: API-command-line-and-check-keys §8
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
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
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
/// Verifies: API-branch-commands-keep-remote-hooks G-10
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
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: API-branch-commands-keep-remote-hooks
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
/// Verifies: API-branch-commands-keep-remote-hooks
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
/// Verifies: API-branch-commands-keep-remote-hooks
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
/// Verifies: API-branch-commands-keep-remote-hooks SEC-branch-merges-through-own-driver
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

/// A path both sides changed under another merge driver is refused before the rebase; nothing
/// moves and the driver does not run.
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: API-branch-commands-keep-remote-hooks
#[test]
fn branch_ready_stops_on_a_conflict_with_the_rebase_in_progress() {
    let diverged =
        support::branch::Diverged::new("branch-ready-conflict", support::branch::RELEASE, true);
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
/// Verifies: API-branch-commands-keep-remote-hooks G-10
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
    let output = diverged.checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        !canary.exists(),
        "a hook ran: {}",
        std::fs::read_to_string(&canary).unwrap_or_default()
    );
}

/// An active filter on a path the rebase writes, a signer of the repository's own configuration,
/// and a release before the rebasing script are each refused before the rebase.
/// Verifies: API-branch-commands-keep-remote-hooks SEC-branch-merges-through-own-driver
#[test]
fn branch_ready_refuses_a_filter_a_signer_and_an_earlier_release() {
    for case in ["filter", "sign", "release"] {
        let readme = if case == "release" {
            "# Fixture\n\n- **Template release:** v0.14.1\n"
        } else {
            support::branch::RELEASE
        };
        let diverged =
            support::branch::Diverged::new(&format!("branch-ready-{case}"), readme, false);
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
        assert!(
            stderr(&output)
                .trim_end()
                .ends_with(&format!("[branch/ready:{case}]")),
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
/// Verifies: API-branch-commands-keep-remote-hooks G-10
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
    configure(&diverged.checkout, &run);
    let output = diverged.checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(!canary.exists(), "ready ran a hook of the configuration");
}

/// A merge driver `merge.default` names for every path without a `merge` attribute, and one the
/// attributes name for a path `origin/main` renamed, are refused before the rebase.
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: SEC-branch-merges-through-own-driver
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
/// Verifies: API-branch-commands-keep-remote-hooks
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

/// Without a committer git knows under the environment `nuc` passes, the rebase is refused before
/// it starts, rather than stopping in its middle.
/// Verifies: API-branch-commands-keep-remote-hooks
/// Verifies: SEC-branch-merges-through-own-driver
#[test]
fn branch_ready_refuses_without_a_committer() {
    let diverged =
        support::branch::Diverged::new("branch-ready-ident", support::branch::RELEASE, false);
    let checkout = &diverged.checkout;
    checkout.git(&["config", "--unset", "user.email"]);
    checkout.git(&["config", "user.useConfigOnly", "true"]);
    let head = diverged.head();
    let output = checkout.nuc(&["branch", "ready"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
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

/// The last line names the host's step that marks the pull request ready, as the readiness script
/// words it, on v0.14.2 and on a tree that says `unreleased`. Each line is the one the template's
/// `scripts/ready-for-main.sh` of v0.14.2 prints on the same fixture.
/// Verifies: API-branch-commands-keep-remote-hooks
#[test]
fn branch_ready_names_the_host_s_step() {
    for release in ["v0.14.2", "unreleased"] {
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
/// review/handoff.md, which the readiness script asks for from v0.14.4.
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

/// From v0.14.4, on a tree that says `unreleased`, a branch whose head is no hand-off commit is
/// refused and stays where it was; with the hand-off, the rebase keeps it at the head even where
/// the clone sets `rebase.backend=apply`, whose rebase stops at an empty commit.
/// Verifies: API-branch-commands-keep-remote-hooks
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

/// From v0.14.4, a hand-off commit that changes a path is no hand-off, as the script's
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
/// Verifies: API-branch-commands-keep-remote-hooks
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
        "chore: hand-off\n\nReviewed-tree: {}\nReviewed-base: {}",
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

/// The template release a README's release value places `nuc gate` at, for the blobs of its
/// scripts: the release it names, or the newest `nuc` knows for `unreleased`.
fn gate_release(release: &str) -> nuc::config::Version {
    release
        .strip_prefix('v')
        .and_then(nuc::config::Version::parse)
        .unwrap_or_else(newest_runner)
}

/// A release `nuc` does not know, after the newest that ships a runner and before the first it
/// carries a list for: a tree of it with a runner is compared at the newest that ships one.
fn between() -> String {
    let after = newest_runner();
    let between = nuc::config::Version(after.0, after.1, after.2 + 1);
    let first_list = nuc::gate::lists::LISTS
        .iter()
        .map(|list| list.release)
        .min();
    assert!(first_list.is_none_or(|first| between < first));
    assert!(!nuc::placement::KNOWN.contains(&between));
    format!("v{between}")
}

/// The copies under `tests/gate/` are each a blob `nuc` carries for its script or library, its
/// marks restored, so that a copy edited by hand, or one of a release `nuc` drops, fails here.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn each_copy_of_a_template_script_is_a_blob_nuc_carries() {
    let dir = support::sources::root().join("tests/gate");
    let hashing = Fixture::new("gate-copies");
    for entry in std::fs::read_dir(&dir).expect("tests/gate/ is read") {
        let file = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        let (name, release) = file.split_once('.').expect("<name>.<release>");
        let release = release
            .strip_prefix('v')
            .map(|r| r.replace('-', "."))
            .and_then(|r| nuc::config::Version::parse(&r))
            .unwrap_or_else(|| panic!("{file}: not <name>.v<major>-<minor>-<patch>"));
        let text = std::fs::read_to_string(dir.join(&file)).expect("a copy is read");
        hashing.write("copy", &support::gate::restored(&text));
        let output = hashing.git(&["hash-object", "--", "copy"]);
        let script = match name.strip_prefix("lib-") {
            Some(library) => format!("scripts/lib/{library}.sh"),
            None => format!("scripts/{name}.sh"),
        };
        assert_eq!(copy_name(&script), name);
        assert_eq!(
            Some(stdout(&output).trim()),
            nuc::catalogue::TEMPLATE.blob(release, &script),
            "tests/gate/{file} is not the blob nuc carries for {script} of v{release}"
        );
    }
}

/// Each copy under `tests/passes/` is the blob its line of `tests/passes.blobs` names, and each
/// line has its copy, so that a copy edited by hand fails here; `scripts/check-parity.sh` holds
/// each line to the template's tag.
/// Verifies: API-gate-runs-runner-lists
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

/// What a line run as bash shows where no bash is on the `PATH`: its script, and why it runs as
/// bash.
fn without_bash(script: &str, why: &str) -> String {
    format!(
        "nuc: {script} runs as bash, since {why}, and no absolute entry of the PATH holds {BASH}\n"
    )
}

/// `nuc gate` runs the runner's list: the documentation check in-process, where `nuc.toml` turns
/// on every `docs/` rule, and its self-test skipped with CI named; each check's line and the
/// summary on the standard error, nothing on the standard output of a green tree.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_runs_the_documentation_check_in_process_and_leaves_its_self_test_to_ci() {
    let fixture = gate_fixture("gate-green", "");
    let output = fixture.nuc(&["gate"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert_eq!(stdout(&output), "", "{err}");
    let rules = docs_rules().len();
    assert!(
        err.contains(
            "ok: Documentation self-test — skipped — nuc gate runs scripts/check-docs.sh \
             in-process; CI runs it\n"
        ),
        "{err}"
    );
    assert!(
        err.contains(&format!(
            "ok: Documentation consistency (N s) — nuc check passed ({rules} rules).\n"
        )),
        "{err}"
    );
    assert!(
        err.contains("Slowest: Documentation consistency, N s; the run took N s.\n"),
        "{err}"
    );
    assert!(err.ends_with("All checks passed.\n"), "{err}");
    assert!(
        err.find("Documentation self-test") < err.find("Documentation consistency"),
        "the order of the list: {err}"
    );
}

/// A finding of an in-process check stands on the standard output in the line form of `nuc
/// check`, and the check stands under the failed ones on the standard error.
/// Verifies: API-gate-runs-runner-lists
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

/// A check whose rules `nuc.toml` does not all turn on runs as bash, and its self-test with it:
/// without bash on the `PATH`, each fails naming why it runs as bash, and nothing runs.
/// Verifies: API-gate-runs-runner-lists, Q-6
#[test]
fn gate_runs_no_check_in_process_whose_rules_are_not_all_turned_on() {
    let fixture = gate_fixture("gate-rule-off", "docs/links");
    let output = gate(&fixture, false, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(1), "{err}");
    assert_eq!(stdout(&output), "");
    let why = "nuc.toml leaves the rule 'docs/links' of scripts/check-docs.sh off";
    for script in ["scripts/test-check-docs.sh", "scripts/check-docs.sh"] {
        assert!(err.contains(&without_bash(script, why)), "{script}: {err}");
    }
    assert!(
        err.ends_with("FAILED:\n  - Documentation self-test\n  - Documentation consistency\n"),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// `--verbose` shows all each check printed; an unknown argument exits 2 with the usage.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_verbose_shows_each_check_whole_and_an_unknown_argument_exits_two() {
    let fixture = gate_fixture("gate-verbose", "");
    let output = fixture.nuc(&["gate", "--verbose"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    let rules = docs_rules().len();
    assert!(
        err.starts_with(&format!(
            "\n==> Documentation self-test\nskipped — nuc gate runs scripts/check-docs.sh \
             in-process; CI runs it\n\n==> Documentation consistency (N s)\nnuc check passed \
             ({rules} rules).\n"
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

/// A tree whose template release `nuc check` cannot place, one before v0.14.2, one whose tag is
/// past the range of a version, or one without a README, runs the documentation check and its
/// self-test as bash: without bash on the `PATH`, each fails naming why, and nothing runs.
/// Verifies: API-gate-runs-runner-lists, API-releases-nuc-knows, Q-1
#[test]
fn gate_on_a_tree_nuc_check_cannot_place_runs_the_check_and_its_self_test_as_bash() {
    let fixture = gate_fixture("gate-unplaced", "");
    for readme in [
        Some("# Fixture\n\n## Template\n\n- **Template release:** v0.14.1\n"),
        Some("# Fixture\n\n## Template\n\n- **Template release:** v99999999999999999999.0.0\n"),
        None,
    ] {
        match readme {
            Some(text) => {
                fixture.write("README.md", text);
            }
            None => std::fs::remove_file(fixture.root().join("README.md")).expect("removed"),
        }
        let output = gate(&fixture, false, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(1), "{readme:?}: {err}");
        let why = "nuc check cannot place the template release the tree carries, which \
                   scripts/check-docs.sh checks as";
        for script in ["scripts/test-check-docs.sh", "scripts/check-docs.sh"] {
            assert!(
                err.contains(&without_bash(script, why)),
                "{readme:?}: {err}"
            );
        }
        assert!(!err.contains("ok:"), "a check passed: {err}");
        assert_eq!(ran(&fixture), Vec::<String>::new());
    }
}

/// Without a runner, and with a `run` line it cannot read, `nuc gate` is not decided and names
/// the cause.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_without_a_runner_or_with_an_unreadable_run_line_is_not_decided() {
    let fixture = gate_fixture("gate-unreadable", "");
    let runner = fixture.root().join("scripts/check-all.sh");
    std::fs::remove_file(&runner).expect("the runner is removed");
    let output = fixture.nuc(&["gate"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("scripts/check-all.sh: not found"),
        "{}",
        stderr(&output)
    );
    for (line, cause) in [
        ("run \"Docs\" scripts/check-docs.sh \"$x\"\n", "cannot read"),
        ("run \"Docs $x\" scripts/check-docs.sh\n", "cannot read"),
        ("run Docs scripts/check-docs.sh\n", "cannot read"),
        (
            "run \"Docs\" scripts/check-docs.sh; touch x\n",
            "cannot read",
        ),
        ("run \"Docs\" scripts/check-docs.sh", "no newline"),
        ("echo none\n", "no 'run <label> <script>' line"),
    ] {
        fixture.write("scripts/check-all.sh", line);
        let output = fixture.nuc(&["gate"]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{line}: {err}");
        assert!(err.contains("scripts/check-all.sh"), "{line}: {err}");
        assert!(err.contains(cause), "{line}: {err}");
        assert!(err.trim_end().ends_with("not decided"), "{line}: {err}");
    }
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// Without a runner, `nuc gate` names the release the README carries, or that it names none, where
/// that release ships a runner: none of them is decided. A tree of v0.15.0, of a release past it,
/// or of `unreleased` takes the list `nuc` carries for v0.15.0 and runs each of its entries. A
/// runner that is a directory is not decided either.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_without_a_runner_names_the_release_of_the_tree() {
    let fixture = gate_fixture("gate-no-runner", "");
    let runner = fixture.root().join("scripts/check-all.sh");
    std::fs::remove_file(&runner).expect("the runner is removed");
    for release in ["v0.15.0", "v99.0.0", "unreleased"] {
        fixture.write(
            "README.md",
            &format!("# Fixture\n\n- **Template release:** {release}\n"),
        );
        let output = gate(&fixture, false, &[]);
        let err = stderr(&output);
        assert!(
            !err.contains("nuc: scripts/check-all.sh"),
            "{release}: {err}"
        );
        for entry in nuc::gate::lists::LISTS[0].entries {
            assert!(
                err.contains(entry.label),
                "{release}: {}: {err}",
                entry.label
            );
        }
    }
    for (release, named) in [
        ("v0.14.3", "names template release v0.14.3"),
        ("v0.13.2", "names template release v0.13.2"),
        ("none", "names no template release"),
    ] {
        fixture.write(
            "README.md",
            &format!("# Fixture\n\n- **Template release:** {release}\n"),
        );
        for args in [&["gate"][..], &["gate", "--ci", "main", "HEAD", "HEAD"]] {
            let output = fixture.nuc(args);
            let err = stderr(&output);
            assert_eq!(code(&output), Some(2), "{release}: {err}");
            assert!(err.contains(named), "{release}: {err}");
            assert!(err.trim_end().ends_with("not decided"), "{release}: {err}");
        }
    }
    std::fs::create_dir(&runner).expect("a directory in the runner's place");
    let output = fixture.nuc(&["gate"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// Where `nuc.toml` is missing, cannot be read, or asks for a newer `nuc`, each check of rules runs
/// in-process and fails on the file, and none is skipped: the fate of an entry of a list `nuc`
/// carries, planned the same way.
/// Verifies: API-gate-runs-runner-lists, Q-1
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
        assert!(!err.contains("runs as bash"), "{toml:?}: {err}");
    }
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// `nuc gate` executes no script of the runner's list it runs in-process or leaves to CI, and
/// without bash on the `PATH`, no other one either. Where `bash` and `sh` first on the `PATH` write
/// a canary, with git still reachable, the run that checks the template's `check-docs.sh`
/// in-process leaves no canary: neither the script nor its self-test, a stub, ran by either
/// through the `PATH`. The stubs do not catch a run by an absolute path such as `/bin/bash`. The
/// `PATH` part is for Unix alone: Windows finds a program by its `.exe`, which a stub script is
/// not.
/// Verifies: API-gate-runs-runner-lists, Q-7
#[test]
fn gate_executes_no_script_it_runs_in_process_or_leaves_to_ci() {
    let fixture = gate_fixture("gate-canary", "");
    let output = fixture.nuc(&["gate"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(ran(&fixture), Vec::<String>::new());
    #[cfg(unix)]
    {
        let bin = Fixture::new("gate-canary-bin");
        for shell in ["bash", "sh"] {
            let canary = fixture.root().join(format!("canary-{shell}"));
            support::write_script(
                &bin.root().join(shell),
                &format!("#!/bin/sh\necho ran > '{}'\nexit 1\n", canary.display()),
            );
        }
        let path = std::env::join_paths(std::iter::once(bin.root().to_path_buf()).chain(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
        ))
        .expect("a PATH");
        let output = fixture.nuc_with(&[("PATH", path.to_str().expect("UTF-8"))], &["gate"]);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        assert_eq!(ran(&fixture), Vec::<String>::new());
        // The stubs are what that PATH runs as `bash` and `sh`, and each writes its canary.
        for shell in ["bash", "sh"] {
            std::process::Command::new(shell)
                .env("PATH", &path)
                .arg("scripts/check-docs.sh")
                .current_dir(fixture.root())
                .status()
                .expect("the stub runs");
        }
        assert_eq!(ran(&fixture), ["bash", "sh"]);
        for shell in ["bash", "sh"] {
            std::fs::remove_file(fixture.root().join(format!("canary-{shell}"))).expect("removed");
        }
    }
    stub(&fixture, "other");
    fixture.write(
        "scripts/check-all.sh",
        "run \"Documentation consistency\" scripts/check-docs.sh\nrun \"Other\" scripts/other.sh\n",
    );
    let output = gate(&fixture, false, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(
        err.contains(&without_bash(
            "scripts/other.sh",
            "nuc gate runs scripts/other.sh in-process nowhere"
        )),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// A tree whose `nuc.toml` turns on `rules`, whose README carries `release`, and whose runner
/// holds `lines`, committed: each ported script the template's of that release, and every other a
/// stub that writes its canary if it runs.
fn gate_tree(name: &str, release: &str, rules: &[&str], lines: &[&str]) -> Fixture {
    let quoted: Vec<String> = rules.iter().map(|id| format!("\"{id}\"")).collect();
    let fixture = Fixture::project(
        name,
        &format!("minimum = \"0.0.0\"\nrules = [{}]\n", quoted.join(", ")),
        &format!("# Fixture\n\n## Template\n\n- **Template release:** {release}\n"),
    );
    let mut runner = String::from("#!/usr/bin/env bash\n");
    for line in lines {
        runner.push_str(line);
        runner.push('\n');
    }
    fixture.write("scripts/check-all.sh", &runner);
    for line in lines {
        let script = line
            .split_whitespace()
            .find_map(|word| word.strip_prefix("scripts/"))
            .and_then(|script| script.strip_suffix(".sh"))
            .expect("a script");
        // A ported script is the template's of the release, where nuc carries its blob; every
        // other is a stub, and so is a ported one of a release nuc carries none for.
        if !template_script(
            &fixture,
            &format!("scripts/{script}.sh"),
            gate_release(release),
        ) {
            stub(&fixture, script);
        }
    }
    fixture.commit("The runner");
    fixture
}

/// Every mapped rule of the table of `nuc gate`.
fn every_mapped_rule() -> Vec<&'static str> {
    nuc::gate::PORTED
        .iter()
        .filter_map(|(_, port)| match port {
            nuc::gate::Port::Rules(table) => Some(table.iter().copied()),
            nuc::gate::Port::Sensor { .. } | nuc::gate::Port::Fixups => None,
        })
        .flatten()
        .collect()
}

/// Whether the table's entry `port` ports its script at `release`: from the release its first
/// rule or its sensor reports from on; a pass at every release.
fn ports_at(port: nuc::gate::Port, release: nuc::config::Version) -> bool {
    match port {
        nuc::gate::Port::Rules(table) => table
            .iter()
            .any(|id| nuc::rules::find(id).is_some_and(|rule| rule.since <= release)),
        nuc::gate::Port::Sensor { name } => {
            nuc::sense::find(name).is_some_and(|sensor| sensor.since <= release)
        }
        nuc::gate::Port::Fixups => true,
    }
}

/// `nuc gate` runs each script of its table in-process on a tree of the newest release it knows,
/// the checks as their rules and the sensors with the arguments of this repository's runner, and
/// shows each self-test as skipped with CI named: those of the scripts it runs in-process, and
/// those of the runner and of the two branch scripts, which `nuc gate` and `nuc branch` port.
/// Nothing runs as bash. An entry of a script under `scripts/host/`, which only the runner's host
/// loop runs, has no `run` line here; the gate scenarios hold the host loop on the template's
/// trees.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_runs_every_ported_script_in_process_and_leaves_each_self_test_to_ci() {
    let mut lines = Vec::new();
    let mut in_process = Vec::new();
    let mut skipped = Vec::new();
    for (script, port) in nuc::gate::PORTED {
        if !ports_at(*port, newest_runner()) || script.starts_with("scripts/host/") {
            continue;
        }
        let name = script
            .strip_prefix("scripts/")
            .and_then(|s| s.strip_suffix(".sh"))
            .expect("a script");
        let args = match port {
            nuc::gate::Port::Sensor {
                name: "plain-rules",
                ..
            } => " --require",
            nuc::gate::Port::Sensor {
                name: "action-refs",
                ..
            } => " --require sha",
            _ => "",
        };
        lines.push(format!("run \"Self-test {name}\" scripts/test-{name}.sh"));
        lines.push(format!("run \"Run {name}\" {script}{args}"));
        skipped.push((
            format!("Self-test {name}"),
            format!("nuc gate runs {script} in-process"),
        ));
        in_process.push(format!("Run {name}"));
    }
    for (name, command) in [
        ("check-all", "nuc gate"),
        ("ready-for-main", "nuc branch ready"),
        ("drop-merged-branch", "nuc branch drop"),
    ] {
        lines.push(format!("run \"Self-test {name}\" scripts/test-{name}.sh"));
        skipped.push((
            format!("Self-test {name}"),
            format!("{command} ports scripts/{name}.sh"),
        ));
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let newest = format!("v{}", newest_runner());
    let fixture = gate_tree("gate-every", &newest, &every_mapped_rule(), &lines);
    let output = fixture.nuc(&["gate", "--verbose"]);
    let err = untimed(&stderr(&output));
    assert_ne!(code(&output), Some(2), "{err}");
    assert!(!err.contains("runs as bash"), "{err}");
    for label in &in_process {
        assert!(
            err.contains(&format!("\n==> {label} (N s)\n")),
            "{label}: {err}"
        );
    }
    for (label, why) in &skipped {
        assert!(
            err.contains(&format!("\n==> {label}\nskipped — {why}; CI runs it\n")),
            "{label}: {err}"
        );
    }
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// A tree of `unreleased`, which the rules read as the newest release they know, is placed at it:
/// where its scripts are the template's of that release, each runs in-process, and its self-test
/// is left to CI. Nothing runs as bash.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_runs_the_scripts_of_an_unreleased_tree_as_those_of_the_newest_release() {
    let scripts = [
        "scripts/check-docs.sh",
        "scripts/check-traceability.sh",
        "scripts/sensor-backlog.sh",
    ];
    let mut lines: Vec<String> = Vec::new();
    for script in scripts {
        let name = script
            .strip_prefix("scripts/")
            .and_then(|s| s.strip_suffix(".sh"))
            .expect("a script");
        lines.push(format!("run \"Self-test {name}\" scripts/test-{name}.sh"));
        lines.push(format!("run \"Run {name}\" {script}"));
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let fixture = gate_tree(
        "gate-unreleased",
        "unreleased",
        &every_mapped_rule(),
        &lines,
    );
    let output = gate(&fixture, false, &["--verbose"]);
    let err = untimed(&stderr(&output));
    // The fixture is no template tree: the checks run in-process, and fail on its findings.
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(
        err.contains("==> Run check-docs (N s)\nnuc check: "),
        "{err}"
    );
    assert!(
        err.ends_with("FAILED:\n  - Run check-docs\n  - Run check-traceability\n"),
        "{err}"
    );
    assert!(!err.contains("runs as bash"), "{err}");
    for script in scripts {
        assert!(
            err.contains(&format!(
                "skipped — nuc gate runs {script} in-process; CI runs it\n"
            )),
            "{script}: {err}"
        );
    }
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// A sensor's line with `--require` is a check: where the change adds a soft modal verb to a
/// project ADR, it fails and shows all it printed, as the runner shows a failed check. Without
/// `--require`, the sensor passes and shows its first line, the headline of `nuc sense`, and how
/// many more lines it has.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_fails_a_required_sensor_and_shows_a_sensor_by_its_headline() {
    let fixture = gate_tree(
        "gate-plain-rules",
        "v0.14.2",
        &["docs/template-release"],
        &[
            "run \"Plain rules sensor\" scripts/sensor-plain-rules.sh",
            "run \"Plain rules check\" scripts/sensor-plain-rules.sh --require",
        ],
    );
    fixture.git(&["switch", "-q", "-c", "work"]);
    fixture.write(
        "docs/adr/FIX-rule-y.md",
        "# FIX-rule-y: Y\n\n## Decision\n\nWe might do it.\n",
    );
    fixture.commit("A soft modal verb");
    let sensed = stdout(&fixture.nuc(&["sense", "plain-rules"]));
    let shown: Vec<&str> = sensed.lines().filter(|l| !l.trim().is_empty()).collect();
    let more = match shown.len() - 1 {
        0 => String::new(),
        1 => " (+1 line; --verbose shows them)".to_owned(),
        n => format!(" (+{n} lines; --verbose shows them)"),
    };
    let output = fixture.nuc(&["gate"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert_eq!(stdout(&output), "", "{err}");
    assert!(
        err.starts_with(&format!(
            "sensor: Plain rules sensor (N s) — {}{more}\n\n==> Plain rules check (N s)\n",
            shown[0]
        )),
        "{err}"
    );
    assert!(
        err.contains("the soft modal verb \"might\" (fails)"),
        "{err}"
    );
    assert!(err.ends_with("FAILED:\n  - Plain rules check\n"), "{err}");
    fixture.write(
        "scripts/check-all.sh",
        "run \"Plain rules sensor\" scripts/sensor-plain-rules.sh\n",
    );
    let output = fixture.nuc(&["gate"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(err.ends_with("All checks passed.\n"), "{err}");
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// The runner's line of the review-binding sensor passes no hand-off: `nuc gate` shows the report
/// `nuc sense review-binding` gives without one, which is the bash's.
/// Verifies: API-gate-runs-runner-lists, API-sensors-ported-to-the-list
#[test]
fn gate_shows_the_review_binding_report_without_a_hand_off() {
    let fixture = gate_tree(
        "gate-review-binding",
        "v0.14.2",
        &["docs/template-release"],
        &["run \"Review binding sensor\" scripts/sensor-review-binding.sh"],
    );
    review_branch(&fixture);
    let sensed = fixture.nuc(&["sense", "review-binding"]);
    assert_eq!(code(&sensed), Some(0), "{}", stderr(&sensed));
    let report = stdout(&sensed);
    assert!(report.lines().count() > 1, "{report}");
    let output = fixture.nuc(&["gate", "--verbose"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.starts_with(&format!("\n==> Review binding sensor (N s)\n{report}\n")),
        "{err}"
    );
    let output = fixture.nuc(&["gate"]);
    let err = untimed(&stderr(&output));
    let first = report.lines().next().expect("a headline");
    assert!(
        err.starts_with(&format!("sensor: Review binding sensor (N s) — {first} (+")),
        "{err}"
    );
}

/// On a tree of v0.14.1, before v0.14.2, which `nuc check` and `nuc sense` cannot place, neither a
/// check nor a sensor runs in-process: each runs as bash, and so does its self-test. Without bash
/// on the `PATH`, each fails naming why; with it, the stubs of both run and the run passes. Without
/// a README, `nuc sense` reports as the newest release where `nuc check` refuses: the sensor runs
/// in-process there, its self-test is left to CI, and the check and its self-test run as bash.
/// Verifies: API-gate-runs-runner-lists, API-releases-nuc-knows
#[test]
fn gate_on_a_tree_of_v0_14_1_runs_neither_a_check_nor_a_sensor_in_process() {
    for (line, why) in [
        (
            "run \"Traceability\" scripts/check-traceability.sh",
            "nuc check cannot place the template release the tree carries, which \
             scripts/check-traceability.sh checks as",
        ),
        (
            "run \"Backlog sensor\" scripts/sensor-backlog.sh",
            "nuc sense cannot place the template release the tree carries, which \
             scripts/sensor-backlog.sh reports as",
        ),
    ] {
        let script = line
            .split_whitespace()
            .find(|word| word.starts_with("scripts/"))
            .expect("a script");
        let name = script
            .strip_prefix("scripts/")
            .and_then(|s| s.strip_suffix(".sh"))
            .expect("a script");
        let self_test = format!("run \"Self-test\" scripts/test-{name}.sh");
        let fixture = gate_tree(
            "gate-before",
            "v0.14.1",
            &table_rules("scripts/check-traceability.sh"),
            &[&self_test, line],
        );
        let output = gate(&fixture, false, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(1), "{line}: {err}");
        for script in [format!("scripts/test-{name}.sh"), script.to_owned()] {
            assert!(err.contains(&without_bash(&script, why)), "{line}: {err}");
        }
        assert_eq!(stdout(&output), "");
        assert_eq!(ran(&fixture), Vec::<String>::new());
        let output = gate(&fixture, true, &[]);
        assert_eq!(code(&output), Some(0), "{line}: {}", stderr(&output));
        assert_eq!(ran(&fixture), [name.to_owned(), format!("test-{name}")]);
        for ran in ran(&fixture) {
            std::fs::remove_file(fixture.root().join(format!("canary-{ran}"))).expect("removed");
        }
        std::fs::remove_file(fixture.root().join("README.md")).expect("removed");
        // Without a README, the tree's scripts compare with the newest release's.
        template_script(&fixture, script, newest_runner());
        let output = gate(&fixture, false, &[]);
        let err = untimed(&stderr(&output));
        if line.contains("check-traceability") {
            assert_eq!(code(&output), Some(1), "{line}: {err}");
            assert!(err.contains("nuc check cannot place"), "{line}: {err}");
        } else {
            assert!(!err.contains("runs as bash"), "{line}: {err}");
            assert!(
                err.contains(&format!(
                    "ok: Self-test — skipped — nuc gate runs {script} in-process; CI runs it\n"
                )),
                "{line}: {err}"
            );
        }
        assert_eq!(ran(&fixture), Vec::<String>::new());
    }
}

/// On a tree of a release `nuc` does not know, after the newest that ships a runner, a check and a
/// sensor whose scripts are that release's run in-process, and their self-tests are left to CI.
/// Where the script or a library of it differs, it runs as bash with its self-test.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_compares_a_tree_of_an_unknown_release_at_the_latest_before_it() {
    let between = between();
    for name in ["check-traceability", "sensor-backlog"] {
        let script = format!("scripts/{name}.sh");
        let fixture = gate_tree(
            "gate-newer-same",
            &between,
            &table_rules("scripts/check-traceability.sh"),
            &[
                &format!("run \"Self-test\" scripts/test-{name}.sh"),
                &format!("run \"Ported\" {script}"),
            ],
        );
        assert!(template_script(&fixture, &script, newest_runner()));
        let output = gate(&fixture, false, &[]);
        let err = untimed(&stderr(&output));
        assert!(!err.contains("runs as bash"), "{name}: {err}");
        assert!(
            err.contains(&format!(
                "ok: Self-test — skipped — nuc gate runs {script} in-process; CI runs it\n"
            )),
            "{name}: {err}"
        );
        assert_eq!(ran(&fixture), Vec::<String>::new());
        for (changed, why) in [
            (
                "scripts/lib/root.sh".to_owned(),
                format!(
                    "scripts/lib/root.sh, which {script} sources or runs, is not the template's \
                     library of release v{}, the one nuc compares a tree of {between} at, by its blob",
                    newest_runner()
                ),
            ),
            (
                script.clone(),
                format!(
                    "{script} is not the template's script of release v{}, the one nuc compares a tree \
                     of {between} at, by its blob",
                    newest_runner()
                ),
            ),
        ] {
            fixture.write(&changed, "# Another.\n");
            let output = gate(&fixture, false, &[]);
            let err = stderr(&output);
            assert_eq!(code(&output), Some(1), "{name}, {changed}: {err}");
            for runs in [&format!("scripts/test-{name}.sh"), &script] {
                assert!(
                    err.contains(&without_bash(runs, &why)),
                    "{name}, {changed}: {err}"
                );
            }
        }
    }
}

/// One tree of a release newer than any `nuc` knows, through each lookup by release, against the
/// same tree at the newest, v0.15.0, which ships no runner. `nuc check` reports alike and decides.
/// With a runner, `nuc gate` refuses both alike, since the release they are read as ships none.
/// Without it, `nuc hook pre-commit` answers its check on both, and `nuc gate` runs the list `nuc`
/// carries for v0.15.0 on both alike. `nuc check` names no release in its findings, so the
/// equality with the tree at the newest decides for it. The sensor rule-load has a test of its
/// own, on a tree of its own.
/// Verifies: API-releases-nuc-knows, API-gate-runs-runner-lists
/// Verifies: API-hook-checks-without-runner
#[test]
fn a_tree_of_a_newer_release_goes_through_every_lookup_by_release() {
    let newest = format!("v{}", nuc::placement::newest());
    let mut rules = docs_rules();
    rules.push("hook/commit-docs");
    let tree = |name: &str, release: &str| {
        let fixture = gate_tree(
            name,
            release,
            &rules,
            &["run \"Documentation consistency\" scripts/check-docs.sh"],
        );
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
    let (refused, err) = gated(&newer);
    assert_eq!(refused, Some(2), "{err}");
    assert!(
        err.contains(&format!(
            "names template release {newest}, a release that ships none"
        )),
        "{err}"
    );
    assert_eq!((refused, err), gated(&at_newest));
    for fixture in [&newer, &at_newest] {
        std::fs::remove_file(fixture.root().join("scripts/check-all.sh")).expect("the runner goes");
        fixture.commit("no runner");
    }
    let answer = |fixture: &Fixture| code(&fixture.nuc(&["hook", "pre-commit"]));
    assert_eq!(answer(&newer), Some(4));
    assert_eq!(answer(&at_newest), Some(4));
    let (listed, err) = gated(&newer);
    assert!(err.contains("==> Documentation consistency"), "{err}");
    assert!(err.contains("Script modes"), "{err}");
    assert_eq!((listed, err), gated(&at_newest));
}

/// A script with one mapped rule turned off runs as bash, whichever check it is, and its self-test
/// is not skipped: without bash on the `PATH`, both fail naming why.
/// Verifies: API-gate-runs-runner-lists, Q-6
#[test]
fn gate_runs_no_check_in_process_with_one_mapped_rule_turned_off() {
    for script in [
        "scripts/check-traceability.sh",
        "scripts/check-devcontainer.sh",
        "scripts/check-hooks.sh",
    ] {
        let mut rules = table_rules(script);
        let off = rules.remove(rules.len() - 1);
        let self_test = script.replace("scripts/", "scripts/test-");
        let lines = [
            format!("run \"Self-test\" {self_test}"),
            format!("run \"Check\" {script}"),
        ];
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let fixture = gate_tree("gate-one-off", "v0.14.2", &rules, &lines);
        let output = gate(&fixture, false, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(1), "{script}: {err}");
        let why = format!("nuc.toml leaves the rule '{off}' of {script} off");
        for run in [&self_test, script] {
            assert!(err.contains(&without_bash(run, &why)), "{script}: {err}");
        }
        assert!(!err.contains("skipped"), "{script}: {err}");
        assert_eq!(ran(&fixture), Vec::<String>::new());
    }
}

/// A `nuc.toml` naming a rule no `nuc` knows fails each check and sensor in-process with the
/// refusal of `nuc.toml`, and the run exits 1: nothing runs as bash for it.
/// Verifies: API-gate-runs-runner-lists, API-toml-refusals-keyed
#[test]
fn gate_fails_each_check_on_a_nuc_toml_naming_an_unknown_rule() {
    let mut rules = docs_rules();
    rules.push("docs/no-such-rule");
    let fixture = gate_tree(
        "gate-unknown-rule",
        "v0.14.2",
        &rules,
        &[
            "run \"Documentation consistency\" scripts/check-docs.sh",
            "run \"Backlog sensor\" scripts/sensor-backlog.sh",
        ],
    );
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
    assert!(
        err.ends_with("FAILED:\n  - Documentation consistency\n  - Backlog sensor\n"),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// The shell lint and its self-test never run in-process, even with `shell/mode` turned on: they
/// run as bash, and without bash on the `PATH` each fails naming why.
/// Verifies: API-gate-runs-runner-lists, ARCH-rules-git-gate-runs-bash
#[test]
fn gate_never_runs_the_shell_lint_in_process() {
    for (line, script) in [
        (
            "run \"Shell lint\" scripts/check-shell.sh",
            "scripts/check-shell.sh",
        ),
        (
            "run \"Shell lint self-test\" scripts/test-check-shell.sh",
            "scripts/test-check-shell.sh",
        ),
    ] {
        let fixture = gate_tree("gate-shell", "v0.14.2", &["shell/mode"], &[line]);
        let output = gate(&fixture, false, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(1), "{err}");
        assert!(
            err.contains(&without_bash(
                script,
                &format!("nuc gate runs {script} in-process nowhere")
            )),
            "{err}"
        );
        assert!(!err.contains("ok:"), "{err}");
        assert_eq!(ran(&fixture), Vec::<String>::new());
    }
}

/// `sense::takes`, which decides whether `nuc gate` runs a sensor's line in-process, accepts
/// exactly the arguments `nuc sense` takes: for each sensor and each shape of arguments,
/// `nuc sense` exits 2 where `takes` refuses them, and otherwise decides. `--repo`, which
/// `nuc sense` takes for every command and no runner's line passes, is left out.
/// Verifies: API-gate-runs-runner-lists, API-sensors-ported-to-the-list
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
            // rule-load exits 2 by blob on a shape it takes, whatever `src/gate.blobs` holds: the
            // fixture carries no `scripts/sensor-binding-adrs.sh`. A shape it does not take exits
            // with the usage before the blobs are read.
            let by_blob = stderr(&output)
                .trim_end()
                .ends_with("[sense/rule-load:blob]");
            assert_eq!(
                code(&output) != Some(2) || by_blob,
                takes,
                "nuc sense {} {args:?}: takes {takes}, exit {:?}: {}",
                sensor.name,
                code(&output),
                stderr(&output)
            );
        }
    }
}

/// A ported script the project changed is not the template's: `nuc gate` runs it as bash, and its
/// self-test with it, so that without bash on the `PATH` both fail naming why. A check and a sensor
/// alike, before the change in-process. So it is where the script is the template's but a library
/// it sources is changed or gone.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_runs_a_ported_script_the_project_changed_as_bash_with_its_self_test() {
    for (script, rules) in [
        (
            "scripts/check-traceability.sh",
            table_rules("scripts/check-traceability.sh"),
        ),
        ("scripts/sensor-tests-kept.sh", vec![]),
    ] {
        let name = script
            .strip_prefix("scripts/")
            .and_then(|s| s.strip_suffix(".sh"))
            .expect("a script");
        let lines = [
            format!("run \"Self-test\" scripts/test-{name}.sh"),
            format!("run \"Script\" {script}"),
        ];
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let fixture = gate_tree("gate-changed", "v0.14.2", &rules, &lines);
        let output = gate(&fixture, false, &[]);
        let err = stderr(&output);
        assert!(!err.contains("runs as bash"), "{script}: {err}");
        // Both lines run as bash for `why`, and fail without bash.
        let as_bash = |output: &std::process::Output, why: &str| {
            let err = stderr(output);
            assert_eq!(code(output), Some(1), "{script}: {err}");
            for run in [format!("scripts/test-{name}.sh"), script.to_owned()] {
                assert!(
                    err.contains(&without_bash(&run, why)),
                    "{script}: {why}: {err}"
                );
            }
        };
        let template = std::fs::read_to_string(fixture.root().join(script)).expect("read");
        fixture.write(
            script,
            &format!("{template}# A rule of the project's own.\n"),
        );
        as_bash(
            &gate(&fixture, false, &[]),
            &format!("{script} is not the template's script of release v0.14.2, by its blob"),
        );
        // The template's script, a library it sources changed, and then gone.
        fixture.write(script, &template);
        let library = "scripts/lib/root.sh";
        let kept = std::fs::read_to_string(fixture.root().join(library)).expect("read");
        fixture.write(
            library,
            &format!("{kept}# A helper of the project's own.\n"),
        );
        as_bash(
            &gate(&fixture, false, &[]),
            &format!(
                "{library}, which {script} sources or runs, is not the template's library of release \
                 v0.14.2, by its blob"
            ),
        );
        // The template's library, under an attribute that names a filter git would run.
        fixture.write(library, &kept);
        fixture.write(".gitattributes", &format!("/{library} filter=project\n"));
        let output = gate(&fixture, false, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(1), "{script}: {err}");
        assert!(
            err.contains(&format!(
                "since {library}, which {script} sources or runs, has no blob to compare: {library}: its \
                 attributes name a filter"
            )),
            "{script}: {err}"
        );
        std::fs::remove_file(fixture.root().join(".gitattributes")).expect("removed");
        // A library git cannot read: the other files keep their blobs, as each is then hashed
        // alone, and this one has none. Where the user reads it all the same, as root does, the
        // case decides nothing and is left out.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let path = fixture.root().join(library);
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000))
                .expect("the mode is set");
            if std::fs::read(&path).is_err() {
                let output = gate(&fixture, false, &[]);
                let err = stderr(&output);
                assert_eq!(code(&output), Some(1), "{script}: {err}");
                assert!(
                    err.contains(&format!(
                        "since {library}, which {script} sources or runs, has no blob to compare: git \
                         cannot hash it"
                    )),
                    "{script}: {err}"
                );
            }
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
                .expect("the mode is set");
        }
        std::fs::remove_file(fixture.root().join(library)).expect("removed");
        as_bash(
            &gate(&fixture, false, &[]),
            &format!(
                "{library}, which {script} sources or runs, has no blob to compare: it is no file"
            ),
        );
        assert_eq!(ran(&fixture), Vec::<String>::new());
    }
}

/// A ported script whose working copy ends its lines in CRLF is not the template's, though git
/// under `core.autocrlf` stores it as the template's blob: bash fails on its carriage returns, so
/// `nuc gate` runs it as bash instead of passing in-process. So it is where a library it sources is
/// the one that ends its lines so.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_compares_a_ported_script_by_its_bytes_not_as_git_would_convert_them() {
    for script in [
        "scripts/check-traceability.sh",
        "scripts/sensor-tests-kept.sh",
    ] {
        let rules = match script {
            "scripts/check-traceability.sh" => table_rules(script),
            _ => vec![],
        };
        let line = format!("run \"Script\" {script}");
        for changed in [script, "scripts/lib/root.sh"] {
            let fixture = gate_tree("gate-crlf", "v0.14.2", &rules, &[&line]);
            fixture.git(&["config", "core.autocrlf", "true"]);
            let err = stderr(&gate(&fixture, false, &[]));
            assert!(!err.contains("runs as bash"), "{script}: {err}");
            let stored = stdout(&fixture.git(&["hash-object", "--", changed]));
            let template = std::fs::read_to_string(fixture.root().join(changed)).expect("read");
            fixture.write(changed, &template.replace('\n', "\r\n"));
            assert_eq!(
                stdout(&fixture.git(&["hash-object", "--", changed])),
                stored,
                "{changed}: git stores the CRLF copy as the template's blob"
            );
            let output = gate(&fixture, false, &[]);
            let err = stderr(&output);
            assert_eq!(code(&output), Some(1), "{script}, {changed}: {err}");
            let why = if changed == script {
                format!("{script} is not the template's script of release v0.14.2, by its blob")
            } else {
                format!(
                    "{changed}, which {script} sources or runs, is not the template's library of \
                     release v0.14.2, by its blob"
                )
            };
            assert!(
                err.contains(&without_bash(script, &why)),
                "{script}, {changed}: {err}"
            );
        }
    }
}

/// Where the caller's environment gives a ported script an attribute for a driver with a command,
/// git tells that path alone, and each file hashed after it is refused as not checked, with that
/// path named, never as if refused for its attribute. The self-test on the first line runs as bash
/// for the reason of the script it tests, whose files are hashed after the attributed one.
/// Verifies: API-gate-runs-runner-lists, SEC-repository-commands-neutralized-in-submodules
#[test]
fn gate_names_the_files_after_one_the_caller_s_environment_attributes_as_not_checked() {
    let scripts = [
        "scripts/check-traceability.sh",
        "scripts/check-devcontainer.sh",
    ];
    let rules: Vec<&str> = scripts.iter().flat_map(|s| table_rules(s)).collect();
    let lines: Vec<String> =
        std::iter::once("run \"Self-test\" scripts/test-check-devcontainer.sh".to_owned())
            .chain(
                scripts
                    .iter()
                    .map(|script| format!("run \"Script\" {script}")),
            )
            .collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let fixture = gate_tree("gate-caller-attribute", "v0.14.2", &rules, &lines);
    fixture.git(&["config", "filter.bait.clean", "cat"]);
    let outside = Fixture::new("gate-caller-attribute-file");
    let attributes = outside.root().join("attributes");
    std::fs::write(&attributes, format!("/{} filter=bait\n", scripts[0])).expect("written");
    let parameters = format!(
        "'core.attributesfile'='{}'",
        attributes.to_str().expect("UTF-8").replace('\\', "/")
    );
    let path = std::env::join_paths([support::git_alone(&fixture)]).expect("a PATH");
    let output = fixture.nuc_with(
        &[
            ("GIT_CONFIG_PARAMETERS", &parameters),
            ("PATH", path.to_str().expect("UTF-8")),
        ],
        &["gate"],
    );
    let err = stderr(&output);
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(
        err.contains(&without_bash(
            "scripts/test-check-devcontainer.sh",
            &format!(
                "{} has no blob to compare: {}: not checked for an attribute of the caller's \
                 environment, since git tells only the first path that has one, {} — not decided",
                scripts[1], scripts[1], scripts[0]
            )
        )),
        "{err}"
    );
    let self_test = err
        .lines()
        .find(|line| line.starts_with("nuc: scripts/test-check-devcontainer.sh"))
        .expect("the self-test's line");
    assert!(
        !self_test.contains("the caller's environment gives it"),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// A README without a release line places the tree only for the documentation check, whose rule
/// `docs/template-release` reports the line: it fails in-process. The traceability, Dev Container,
/// and hooks pin checks, whose rules lack that one, each run as bash, and without bash on the
/// `PATH` fail naming why. A sensor reports as the newest release.
/// Verifies: API-gate-runs-runner-lists, API-releases-nuc-knows
#[test]
fn gate_on_a_readme_without_a_release_line_runs_only_the_documentation_check_in_process() {
    for script in [
        "scripts/check-traceability.sh",
        "scripts/check-devcontainer.sh",
        "scripts/check-hooks.sh",
    ] {
        let line = format!("run \"Check\" {script}");
        let fixture = gate_tree("gate-no-line", "unreleased", &every_mapped_rule(), &[&line]);
        fixture.write("README.md", "# Fixture\n\nNo release line.\n");
        let output = gate(&fixture, false, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(1), "{script}: {err}");
        let why = format!(
            "README.md names no template release, so nuc check places the tree only for \
             docs/template-release, which {script} lacks"
        );
        assert!(err.contains(&without_bash(script, &why)), "{script}: {err}");
        assert_eq!(ran(&fixture), Vec::<String>::new());
    }
    let fixture = gate_tree(
        "gate-no-line-docs",
        "unreleased",
        &every_mapped_rule(),
        &[
            "run \"Documentation consistency\" scripts/check-docs.sh",
            "run \"Backlog sensor\" scripts/sensor-backlog.sh",
        ],
    );
    fixture.write("README.md", "# Fixture\n\nNo release line.\n");
    let output = fixture.nuc(&["gate"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(
        stdout(&output).contains("[docs/template-release:"),
        "{}",
        stdout(&output)
    );
    assert!(err.contains("sensor: Backlog sensor (N s)"), "{err}");
    assert!(
        err.ends_with("FAILED:\n  - Documentation consistency\n"),
        "{err}"
    );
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

/// A tree whose runner holds `lines`, each a label, a script, and the script's text, committed on
/// `main`; no README and no `nuc.toml`, so that `nuc gate` ports none of them.
fn bash_tree(name: &str, lines: &[(&str, &str, &str)]) -> Fixture {
    let fixture = Fixture::new(name);
    bash_lines(&fixture, lines);
    fixture
}

/// Writes the runner of `lines` and each script of it by [`script`], and commits them.
fn bash_lines(fixture: &Fixture, lines: &[(&str, &str, &str)]) {
    let mut runner = String::from("#!/usr/bin/env bash\n");
    for (label, name, text) in lines {
        runner.push_str(&format!("run \"{label}\" scripts/{name}.sh\n"));
        script(fixture, name, text);
    }
    fixture.write("scripts/check-all.sh", &runner);
    fixture.commit("The runner");
}

/// A line `nuc gate` does not port runs as bash, from the root, its standard output and error
/// kept together in their order: one that passes shows its last line and each line that says it
/// skipped something, one that fails shows all it printed and is named under the failed ones, and
/// the run exits 1 with nothing on the standard output. Without bash on the `PATH`, each such
/// line is a check that cannot run, and fails the run.
/// Verifies: API-gate-runs-runner-lists, SEC-gate-executes-declared-checks, Q-1
#[test]
fn gate_runs_a_line_it_does_not_port_as_bash_and_shows_it_as_the_runner_does() {
    let fixture = bash_tree(
        "gate-bash",
        &[
            (
                "Passes",
                "passes",
                "echo first\necho 'ShellCheck skipped' >&2\necho last\n",
            ),
            (
                "Fails",
                "fails",
                "echo out\necho err >&2\necho 'out again'\nexit 3\n",
            ),
        ],
    );
    let output = gate(&fixture, true, &[]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert_eq!(stdout(&output), "", "{err}");
    assert_eq!(
        err,
        "ok: Passes (N s) — last\n    ShellCheck skipped\n\n==> Fails (N s)\nout\nerr\nout again\n\n\
         Slowest: Passes, N s; the run took N s.\nFAILED:\n  - Fails\n"
    );
    let output = gate(&fixture, false, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(1), "{err}");
    for name in ["passes", "fails"] {
        let script = format!("scripts/{name}.sh");
        assert!(
            err.contains(&without_bash(
                &script,
                &format!("nuc gate runs {script} in-process nowhere")
            )),
            "{err}"
        );
    }
    assert!(err.ends_with("FAILED:\n  - Passes\n  - Fails\n"), "{err}");
}

/// What a script run as bash prints reaches the standard error byte for byte, bytes that are no
/// UTF-8 among them. All of a failing one's output follows, as the runner's `cat` passes it on. Of
/// a passing one, the last line that is not blank follows, its carriage return kept. That is the
/// line the runner's `grep -v` and `tail` pick in the C locale. Its command substitution strips
/// line feeds alone.
/// Verifies: API-gate-runs-runner-lists, Q-10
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

/// `nuc gate` spawns the bash of the first absolute entry of the `PATH`, never one an empty entry,
/// the directory it runs in, or a relative entry names: each of those holds a `bash` that would
/// write a canary, and on Windows a `bash.exe` that is no program, which would fail the run.
/// Verifies: SEC-gate-executes-declared-checks, Q-7
#[test]
fn gate_spawns_the_bash_of_an_absolute_entry_of_the_path_alone() {
    let fixture = bash_tree(
        "gate-path",
        &[("Stub", "stub", "echo ran > \"${0%/*}/../canary-stub\"\n")],
    );
    let canary = fixture.root().join("canary-decoy");
    for dir in ["", "relative"] {
        let decoy = fixture.root().join(dir).join(BASH);
        std::fs::create_dir_all(decoy.parent().expect("a parent")).expect("the directory");
        #[cfg(unix)]
        support::write_script(
            &decoy,
            &format!("#!/bin/sh\necho ran > '{}'\n", canary.display()),
        );
        #[cfg(not(unix))]
        std::fs::write(&decoy, "no program").expect("written");
    }
    let dirs = [
        std::path::PathBuf::new(),
        std::path::PathBuf::from("relative"),
        support::git_alone(&fixture),
        bash_dir(),
    ];
    let path = std::env::join_paths(dirs).expect("a PATH");
    let output = fixture.nuc_with(&[("PATH", path.to_str().expect("UTF-8"))], &["gate"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(!canary.exists(), "a bash of an empty or relative entry ran");
    assert_eq!(ran(&fixture), ["stub"]);
}

/// A script `nuc gate` runs as bash gets the environment `nuc gate` got, without git's local
/// variables: `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_CONFIG_PARAMETERS`, and
/// `GIT_CONFIG_COUNT` set to a decoy reach it unset, while another variable reaches it as set.
/// `GIT_CONFIG_KEY_0` and `GIT_CONFIG_VALUE_0`, which `git rev-parse --local-env-vars` does not
/// name, stay, and are inert without the count: the git the script runs sees neither decoy's
/// configuration. It runs from the root, with the arguments of its line.
/// Verifies: SEC-gate-executes-declared-checks, Q-9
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
             test -f scripts/check-all.sh && echo 'at the root'\necho \"args: $*\"\n",
        )],
    );
    fixture.write(
        "scripts/check-all.sh",
        "run \"Environment\" scripts/env.sh --x a=b\n",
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

/// The self-tests of the runner's cases of `--changed`, as `scripts/test-check-all.sh` builds
/// them: each prints its name, and names its inputs in an `# Inputs:` line, a file, a directory, a
/// path that does not exist, or no line at all; a check beside them, and the files they name,
/// committed on `main`, with the branch `feature` checked out.
fn changed_tree(name: &str) -> Fixture {
    let stub = |name: &str, inputs: &str| {
        let line = if inputs.is_empty() {
            String::new()
        } else {
            format!("# Inputs: {inputs}\n")
        };
        format!("{line}echo ran > \"${{0%/*}}/../canary-{name}\"\n")
    };
    let lines = [
        ("Check", "check-x", stub("check-x", "")),
        (
            "By file",
            "test-by-file",
            stub("test-by-file", "src/by-file.sh"),
        ),
        ("No line", "test-no-line", stub("test-no-line", "")),
        ("By directory", "test-by-dir", stub("test-by-dir", "lib/")),
        (
            "Missing",
            "test-missing",
            stub("test-missing", "src/by-file.sh gone/"),
        ),
        ("Other", "test-other", stub("test-other", "src/other.sh")),
    ];
    let lines: Vec<(&str, &str, &str)> = lines
        .iter()
        .map(|(label, name, text)| (*label, *name, text.as_str()))
        .collect();
    let fixture = Fixture::new(name);
    for file in ["src/by-file.sh", "src/other.sh", "lib/x.sh"] {
        fixture.write(file, "");
    }
    bash_lines(&fixture, &lines);
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture
}

/// What `nuc gate` shows of a self-test it skips in changed mode on a tree of the newest release,
/// or of none, as the runner's `skipped_note` words it without `--ci`.
const UNCHANGED_NEWEST: &str = "skipped — neither it nor its inputs changed against main";

/// `nuc gate --changed` with bash on the `PATH` runs the check and the self-tests `ran` names, each
/// by its canary, which it then removes, and shows every other self-test as skipped without a
/// time, as the runner of the newest release words it, since the tree names no release.
fn changed_ran(fixture: &Fixture, ran_: &[&str]) {
    let output = gate(fixture, true, &["--changed"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    let mut want: Vec<String> = ran_.iter().map(|name| (*name).to_owned()).collect();
    want.sort();
    assert_eq!(ran(fixture), want, "{err}");
    for name in ["by-file", "no-line", "by-dir", "missing", "other"] {
        let skipped = !ran_.contains(&format!("test-{name}").as_str());
        assert_eq!(
            err.contains(&format!(" — {UNCHANGED_NEWEST}\n"))
                && err.lines().any(|line| {
                    line.starts_with("ok: ")
                        && !line.contains(" s) — ")
                        && line.ends_with(&format!("— {UNCHANGED_NEWEST}"))
                        && line.contains(match name {
                            "by-file" => "By file",
                            "no-line" => "No line",
                            "by-dir" => "By directory",
                            "missing" => "Missing",
                            _ => "Other",
                        })
                }),
            skipped,
            "test-{name}: {err}"
        );
    }
    for name in ran(fixture) {
        std::fs::remove_file(fixture.root().join(format!("canary-{name}"))).expect("removed");
    }
}

/// `nuc gate --changed` words a self-test it skips as the runner's `skipped_note` without `--ci`
/// does, without "; CI runs it", on v0.14.2 and on a tree that says `unreleased`.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_changed_words_a_skipped_self_test_as_the_runner_does() {
    for release in ["v0.14.2", "unreleased"] {
        let fixture = changed_tree(&format!("gate-changed-words-{release}"));
        fixture.write(
            "README.md",
            &format!("# Fixture\n\n- **Template release:** {release}\n"),
        );
        let output = gate(&fixture, true, &["--changed"]);
        let err = untimed(&stderr(&output));
        assert_eq!(code(&output), Some(0), "{release}: {err}");
        assert!(
            err.contains(&format!("ok: Other — {UNCHANGED_NEWEST}\n")),
            "{release}: {err}"
        );
    }
}

/// `--changed` decides each case of the runner's self-test as the runner does: a self-test runs
/// where the branch changed it or a path its inputs name, against the merge base with
/// `origin/main`, else `main`, in the working tree, untracked files included; one without an
/// `# Inputs:` line, or naming a path that does not exist, runs; the check always runs; on `main`,
/// and without a merge base, every self-test runs, and so it does without `--changed`.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_changed_runs_a_self_test_only_where_the_branch_changed_it_or_its_inputs() {
    let always = ["check-x", "test-no-line", "test-missing"];
    let with = |extra: &[&'static str]| -> Vec<&'static str> {
        always.iter().chain(extra).copied().collect()
    };
    let every = with(&["test-by-file", "test-by-dir", "test-other"]);

    let fixture = changed_tree("gate-changed-untouched");
    changed_ran(&fixture, &with(&[]));
    let output = gate(&fixture, true, &[]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    let mut all: Vec<String> = every.iter().map(|name| (*name).to_owned()).collect();
    all.sort();
    assert_eq!(ran(&fixture), all, "without --changed everything runs");

    let fixture = changed_tree("gate-changed-file");
    fixture.write("src/by-file.sh", "change\n");
    changed_ran(&fixture, &with(&["test-by-file"]));

    let fixture = changed_tree("gate-changed-committed");
    fixture.write("lib/x.sh", "change\n");
    fixture.commit("change");
    changed_ran(&fixture, &with(&["test-by-dir"]));

    let fixture = changed_tree("gate-changed-untracked");
    fixture.write("lib/new.sh", "");
    changed_ran(&fixture, &with(&["test-by-dir"]));

    let fixture = changed_tree("gate-changed-special-untracked");
    fixture.write("lib/ä.sh", "");
    changed_ran(&fixture, &with(&["test-by-dir"]));

    // A quote in a file name, which Windows does not allow.
    #[cfg(unix)]
    {
        let fixture = changed_tree("gate-changed-special-committed");
        fixture.write("lib/a \"b\".sh", "x");
        fixture.commit("quote");
        changed_ran(&fixture, &with(&["test-by-dir"]));
    }

    let fixture = changed_tree("gate-changed-itself");
    let path = fixture.root().join("scripts/test-by-file.sh");
    let mut text = std::fs::read_to_string(&path).expect("read");
    text.push_str("# edited\n");
    std::fs::write(&path, text).expect("written");
    changed_ran(&fixture, &with(&["test-by-file"]));

    let fixture = changed_tree("gate-changed-prefix");
    fixture.write("library.sh", "");
    changed_ran(&fixture, &with(&[]));

    let fixture = changed_tree("gate-changed-origin-main");
    fixture.git(&["update-ref", "refs/remotes/origin/main", "main"]);
    fixture.write("lib/x.sh", "change\n");
    fixture.commit("change");
    fixture.git(&["branch", "-f", "main", "feature"]);
    changed_ran(&fixture, &with(&["test-by-dir"]));

    let fixture = changed_tree("gate-changed-on-main");
    fixture.git(&["switch", "-q", "main"]);
    changed_ran(&fixture, &every);

    let fixture = changed_tree("gate-changed-no-base");
    fixture.git(&["branch", "-D", "main"]);
    changed_ran(&fixture, &every);
}

/// Where git would compare a tracked file through a filter of the repository, which nuc's git does
/// not run, `--changed` runs every self-test and says why, the side that never passes. Where no
/// self-test runs as bash, none could be skipped, and `--changed` reads no change and says nothing.
/// Verifies: API-gate-runs-runner-lists, SEC-repository-commands-neutralized-in-submodules
#[test]
fn gate_changed_runs_every_self_test_where_a_filter_would_decide_a_change() {
    let fixture = changed_tree("gate-changed-filter");
    fixture.git(&["config", "filter.bait.clean", "cat"]);
    fixture.write(".gitattributes", "/src/other.sh filter=bait\n");
    fixture.commit("A filter");
    let output = gate(&fixture, true, &["--changed"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.starts_with(
            "nuc gate: --changed runs every self-test, since src/other.sh: a tracked path under a \
             filter, whose driver git would run to compare it\n"
        ),
        "{err}"
    );
    let every = [
        "check-x",
        "test-by-dir",
        "test-by-file",
        "test-missing",
        "test-no-line",
        "test-other",
    ];
    assert_eq!(ran(&fixture), every);
    for name in every {
        std::fs::remove_file(fixture.root().join(format!("canary-{name}"))).expect("removed");
    }
    fixture.write("scripts/check-all.sh", "run \"Check\" scripts/check-x.sh\n");
    let output = gate(&fixture, true, &["--changed"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(err.starts_with("ok: Check"), "{err}");
    assert_eq!(ran(&fixture), ["check-x"]);
    // A submodule checked out, whose status git would ask in it: every self-test runs as well.
    let fixture = changed_tree("gate-changed-submodule");
    let sub = Fixture::new("gate-changed-submodule-sub");
    sub.write("x", "x").commit("x");
    fixture.git(&[
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "add",
        "-q",
        sub.root().to_str().expect("UTF-8"),
        "sub",
    ]);
    fixture.commit("A submodule");
    let output = gate(&fixture, true, &["--changed"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.starts_with(
            "nuc gate: --changed runs every self-test, since sub: a submodule checked out, whose \
             status git would ask there\n"
        ),
        "{err}"
    );
    assert_eq!(ran(&fixture), every);
}

/// A bash on the `PATH` that cannot be started, a file with the execute bit whose interpreter does
/// not exist, fails the check, naming it and the script. Its first line names that interpreter, so
/// that the start fails on Linux and macOS alike: a file that is no program at all, which Linux
/// refuses, macOS's spawn hands to a shell.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[cfg(unix)]
#[test]
fn gate_fails_a_check_whose_bash_cannot_be_started() {
    let fixture = bash_tree("gate-unstarted", &[("Stub", "stub", "exit 0\n")]);
    let bin = Fixture::new("gate-unstarted-bin");
    support::write_script(&bin.root().join("bash"), "#!/nonexistent/interpreter\n");
    let path = std::env::join_paths([bin.root().to_path_buf(), support::git_alone(&fixture)])
        .expect("a PATH");
    let output = fixture.nuc_with(&[("PATH", path.to_str().expect("UTF-8"))], &["gate"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(
        err.contains(&format!(
            "nuc: {} could not run scripts/stub.sh: ",
            bin.root().join("bash").display()
        )),
        "{err}"
    );
    assert!(err.ends_with("FAILED:\n  - Stub\n"), "{err}");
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
/// Verifies: API-gate-runs-runner-lists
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
        shown[0],
        "ok: First (N s) — first\nok: Second (N s) — second\nok: Third (N s) — third\n\n\
         Slowest: First, N s; the run took N s.\nAll checks passed.\n"
    );
    assert_eq!(shown[0], shown[1]);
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
/// Verifies: API-gate-runs-runner-lists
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
        err.replace("Slowest: Waits,", "Slowest: Fails,"),
        "\n==> Fails (N s)\nwhy\nok: Waits (N s) — waited\n\n\
         Slowest: Fails, N s; the run took N s.\nFAILED:\n  - Fails\n"
    );
}

/// A check that ends before one above it in the list is not shown before it: with two checks at
/// once, the second fails at once while the first waits for a file, and the third and the fourth
/// run in its place one after another, so that the run has taken the end of the second in by the
/// time the fourth starts. Nothing of the second stands on the standard error before the test
/// writes the file, and then each line stands in the order of the list.
/// Verifies: API-gate-runs-runner-lists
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
    assert_eq!(before, Vec::<String>::new(), "{err}");
    assert_eq!(code, Some(1), "{err}");
    assert_eq!(out, "", "a check run as bash has no findings");
    assert_eq!(
        err,
        "ok: Waits (N s) — waited\n\n==> Fails (N s)\nwhy\nok: After (N s) — after\n\
         ok: Last (N s) — last\n\nSlowest: Waits, N s; the run took N s.\nFAILED:\n  - Fails\n"
    );
}

/// A job count of 0, or one that is no number, is not decided: `nuc gate` exits 2 before it
/// runs a check or takes the lock. The runner's `CHECK_ALL_JOBS` is none of its variables.
/// Verifies: API-gate-runs-runner-lists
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
/// Verifies: API-gate-runs-runner-lists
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
/// Verifies: API-gate-runs-runner-lists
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
/// Verifies: API-gate-runs-runner-lists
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
/// Verifies: API-gate-runs-runner-lists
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
    assert!(err.starts_with("ok: Left (N s) — before\n"), "{err}");
    assert!(took < std::time::Duration::from_secs(15), "{took:?}");
}

/// An empty `NUC_GATE_LOCK` names no place: the run takes the lock in the common git directory, as
/// the runner's `${CHECK_ALL_LOCK:-}` falls back on an empty value.
/// Verifies: API-gate-runs-runner-lists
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
/// Verifies: SEC-gate-executes-declared-checks, API-gate-runs-runner-lists, Q-8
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
        usage.contains(
            "NUC_GATE_LOCK=<dir> names another place, the user's own choice; a run of \
             scripts/check-all.sh holds a lock of its own, and the two do not wait for each other"
        ),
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

/// A tree whose runner runs the stub script `Stub` as bash, which writes `canary-stub`, and whose
/// `nuc.toml` declares `tables`, each with its step in `checks.yml`, committed.
fn declared_tree(name: &str, tables: &str) -> Fixture {
    let fixture = bash_tree(name, &[("Stub", "stub", "echo ran > canary-stub\n")]);
    fixture
        .write("nuc.toml", &declaring("", tables))
        .write(".github/workflows/checks.yml", &steps_of(tables));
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
/// Verifies: SEC-gate-executes-declared-checks, API-command-line-and-check-keys, Q-1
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
/// Verifies: SEC-gate-executes-declared-checks, API-gate-runs-runner-lists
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
        err.starts_with("ok: Stub (N s)\nok: Record (N s) — recorded\n"),
        "{err}"
    );
    let received = std::fs::read_to_string(fixture.root().join("canary-record")).expect("ran");
    assert_eq!(received, format!("{}\n", args.join("\n")));
    assert_eq!(ran(&fixture), ["record", "stub"]);
}

/// A declared check with `files` gets the paths git lists for its pathspecs after the words of
/// its `run`: tracked and untracked, ignored ones left out, `:!` magic read, each path one
/// argument as git wrote it, a space or a leading `-` included, and no shell between. A pathspec
/// that matches nothing runs the check with `run` alone. A table of `label` and `run` alone runs as
/// before (a pin).
/// Verifies: SEC-gate-executes-declared-checks, API-command-line-and-check-keys, Q-7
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
                "minimum = \"{}\"\nrules = []\n{tables}",
                nuc::config::KEYS_SINCE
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
    fixture.commit("The declared checks with files");
    fixture.write("new.lint", "n\n");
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
        ["-lead.lint", "a.lint", "new.lint", "with space.lint"]
    );
    let count = std::fs::read_to_string(fixture.root().join("canary-count")).expect("ran");
    assert_eq!(count, "1\n");
    let plain = std::fs::read_to_string(fixture.root().join("canary-plain")).expect("ran");
    assert_eq!(plain, "y\n");
    assert_eq!(ran(&fixture), ["count", "plain", "record", "stub"]);
}

/// A tree whose runner runs the stub `Stub` and whose `nuc.toml`, of the first `minimum` that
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
/// Verifies: API-command-line-and-check-keys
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
/// Verifies: API-command-line-and-check-keys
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
            "#!/bin/sh\necho \"start $1\" >> '{0}'\nsleep 0.3\necho \"end $1\" >> '{0}'\n",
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
/// Verifies: API-command-line-and-check-keys, API-toml-refusals-keyed, Q-1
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
/// Verifies: API-command-line-and-check-keys, API-toml-refusals-keyed, Q-1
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
/// Verifies: SEC-gate-executes-declared-checks, Q-7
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
/// Verifies: SEC-gate-executes-declared-checks, API-command-line-and-check-keys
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
/// Verifies: SEC-gate-executes-declared-checks, API-gate-runs-runner-lists, Q-1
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

/// A declared check whose label is that of a line of the runner's list is not decided: `nuc gate`
/// exits 2 before any check runs.
/// Verifies: API-command-line-and-check-keys
#[test]
fn gate_does_not_decide_a_declared_label_of_the_runner_s_list() {
    let fixture = declared_tree("gate-declared-clash", &table("Stub", &["record"]));
    let output = gate_with_programs(&fixture, &[], &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.contains(
            "nuc.toml:4: the check 'Stub' carries the label of line 2 of scripts/check-all.sh"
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
/// Verifies: API-hook-checks-without-runner, API-gate-runs-runner-lists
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

/// `--only` with a label no check carries, byte for byte, or one two checks carry, exits 2 before
/// any check runs and before the lock is taken, and names the label. So do `--only` without a
/// label, given twice, or as `--only=<label>`, with the usage, and a label whose list holds a line
/// `nuc gate` cannot read, as a full run reads the list whole, and a `nuc.toml` that cannot be
/// read, which hides the labels it declares.
/// Verifies: API-hook-checks-without-runner, API-gate-runs-runner-lists, Q-1
#[test]
fn gate_only_does_not_decide_a_label_no_check_or_two_checks_carry() {
    let fixture = bash_tree(
        "gate-only-undecided",
        &[
            ("Twice", "one", "echo ran > canary-one\n"),
            ("Twice", "two", "echo ran > canary-two\n"),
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
    undecided(
        &["--only", "Twice"],
        "the label 'Twice' names no one check, as line 2 of scripts/check-all.sh and line 3 of \
         scripts/check-all.sh carry it",
    );
    for args in [
        &["--only"][..],
        &["--only=Three"],
        &["--only", "Three", "--only", "Three"],
        &["--changed", "--only"],
    ] {
        undecided(
            args,
            "usage: nuc gate [--changed] [--verbose] [--only <label>]",
        );
    }
    fixture.write(
        "scripts/check-all.sh",
        "run \"Three\" scripts/three.sh\nrun \"Odd $x\" scripts/one.sh\n",
    );
    undecided(
        &["--only", "Three"],
        "cannot read 'run \"Odd $x\" scripts/one.sh'",
    );
    fixture.write("scripts/check-all.sh", "run \"Three\" scripts/three.sh\n");
    fixture.write("nuc.toml", "minimum = \"99.0.0\"\nrules = []\n");
    undecided(&["--only", "Three"], "the label 'Three'");
}

/// A `run` line whose array argument `nuc gate` cannot read, since it is none of the three words
/// of the range arrays of template release v0.13.2's runner.
const V013_LINE: &str =
    "run \"Tests-kept sensor\" scripts/sensor-tests-kept.sh \"${range_other[@]}\"";

/// A runner in a tree whose README names a release newer than any `nuc` knows is not decided
/// before its list is read, since `nuc` reads that release as v0.15.0, which ships none; the
/// refusal names no newer `nuc`, which would refuse it the same: the full run of a merge's shim,
/// and the documentation check the commit's shim runs. Nothing runs.
/// Verifies: API-gate-runs-runner-lists, API-command-line-and-check-keys
/// Verifies: API-releases-nuc-knows
#[test]
fn gate_refuses_the_runner_of_a_newer_release_before_it_reads_it() {
    let fixture = gate_tree(
        "gate-newer-release",
        "v99.0.0",
        &["hook/commit-docs"],
        &[
            "run \"Documentation consistency\" scripts/check-docs.sh",
            V013_LINE,
        ],
    );
    fixture.git(&["switch", "-q", "-c", "feature"]);
    let output = fixture.nuc(&["hook", "pre-commit"]);
    assert_eq!(code(&output), Some(4), "{}", stderr(&output));
    let refusal = format!(
        "nuc: scripts/check-all.sh: README.md names template release v99.0.0, which nuc reads as \
         v{}, a release that ships none, and nuc gate drops no check of a runner unseen; declare \
         the checks of the project's own in nuc.toml and remove it — not decided\n",
        nuc::placement::newest()
    );
    for args in [
        &["--only", "Documentation consistency", "--verbose"][..],
        &["--changed"],
    ] {
        let output = gate(&fixture, true, args);
        assert_eq!(code(&output), Some(2), "{args:?}: {}", stderr(&output));
        assert_eq!(stderr(&output), refusal, "{args:?}");
        assert_eq!(stdout(&output), "", "{args:?}");
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{args:?}");
    }
}

/// A runner whose list `nuc gate` cannot read in a tree of a release `nuc` knows, of
/// `unreleased`, or with a README that cannot be read, which `nuc gate` places at the newest
/// release, is not decided as before, and its refusal names no newer `nuc`.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_names_no_newer_nuc_where_a_known_release_s_list_cannot_be_read() {
    let newest = format!("v{}", newest_runner());
    for release in [newest.as_str(), "unreleased", "README.md a directory"] {
        let fixture = gate_tree(
            &format!("gate-known-release-{}", release.replace(' ', "-")),
            release,
            &[],
            &[V013_LINE],
        );
        if release == "README.md a directory" {
            std::fs::remove_file(fixture.root().join("README.md")).expect("removed");
            fixture.write("README.md/x", "- **Template release:** v99.0.0\n");
        }
        let output = gate(&fixture, true, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{release}: {err}");
        assert!(
            err.starts_with(&format!(
                "nuc: scripts/check-all.sh:2: cannot read '{V013_LINE}'"
            )),
            "{release}: {err}"
        );
        assert!(err.ends_with(" — not decided\n"), "{release}: {err}");
        assert!(!err.contains(nuc::config::INSTALL), "{release}: {err}");
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{release}");
    }
}

/// A README that cannot be read, here a directory, is placed at the newest release: each script
/// of that release runs in-process, so that the command that reads the README again refuses it.
/// `nuc check` and `nuc sense` fail their checks on it; the fixups pass, which reads no README,
/// passes. Nothing runs as bash.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_places_a_readme_it_cannot_read_at_the_newest_release() {
    let newest = format!("v{}", newest_runner());
    let fixture = gate_tree(
        "gate-readme-unreadable",
        &newest,
        &every_mapped_rule(),
        &[
            "run \"Docs\" scripts/check-docs.sh",
            "run \"Backlog\" scripts/sensor-backlog.sh",
            "run \"Fixups\" scripts/check-fixups.sh",
        ],
    );
    std::fs::remove_file(fixture.root().join("README.md")).expect("removed");
    fixture.write("README.md/x", "- **Template release:** v0.4.0\n");
    let output = gate(&fixture, false, &["--verbose"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(!err.contains("runs as bash"), "{err}");
    for label in ["Docs", "Backlog"] {
        let shown = err
            .split(&format!("==> {label} (N s)\n"))
            .nth(1)
            .and_then(|rest| rest.lines().next())
            .unwrap_or_default();
        assert!(
            shown.starts_with("nuc: ") && shown.contains("README.md: unreadable"),
            "{label}: {err}"
        );
    }
    assert!(
        err.contains("==> Fixups (N s)\nnuc gate passed it in-process"),
        "{err}"
    );
    assert!(err.ends_with("FAILED:\n  - Docs\n  - Backlog\n"), "{err}");
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// `--only` runs its check as a full run does: a self-test whose script another line runs
/// in-process is skipped with CI named, the check itself runs in-process, and with `--changed` a
/// self-test run as bash whose inputs the branch left alone is skipped, one it changed runs.
/// Verifies: API-hook-checks-without-runner, API-gate-runs-runner-lists
#[test]
fn gate_only_skips_a_self_test_the_branch_left_alone_under_changed() {
    let fixture = gate_fixture("gate-only-docs", "");
    let output = fixture.nuc(&["gate", "--only", "Documentation self-test"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.starts_with(
            "ok: Documentation self-test — skipped — nuc gate runs scripts/check-docs.sh \
             in-process; CI runs it\n\n"
        ),
        "{err}"
    );
    assert!(!err.contains("Documentation consistency"), "{err}");
    let output = fixture.nuc(&["gate", "--only", "Documentation consistency"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.starts_with(&format!(
            "ok: Documentation consistency (N s) — nuc check passed ({} rules).\n\n",
            docs_rules().len()
        )),
        "{err}"
    );
    assert!(!err.contains("Documentation self-test"), "{err}");
    assert_eq!(ran(&fixture), Vec::<String>::new());

    let fixture = changed_tree("gate-only-changed");
    let skipped = format!("ok: By file — {UNCHANGED_NEWEST}\n");
    let output = gate(&fixture, true, &["--changed", "--only", "By file"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(err.starts_with(&skipped), "{err}");
    assert_eq!(ran(&fixture), Vec::<String>::new(), "{err}");
    let output = gate(&fixture, true, &["--changed", "--only", "Check"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(ran(&fixture), ["check-x"], "the check always runs");
    std::fs::remove_file(fixture.root().join("canary-check-x")).expect("removed");
    fixture.write("src/by-file.sh", "change\n");
    let output = gate(&fixture, true, &["--changed", "--only", "By file"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(ran(&fixture), ["test-by-file"]);
}

/// Every command reads the `[[check]]` tables, not `nuc gate` alone (Q-1): an empty `run`, a key
/// a table does not know, a table without `label`, two tables of one label, and a table under a
/// `minimum` below the first `nuc` that reads tables make `nuc.toml` unreadable to `nuc check`,
/// `nuc hook`, `nuc sense`, `nuc upgrade`, and `nuc gate`, each exiting 2 with the key
/// `[config/toml:unreadable]`; the key unknown to this `nuc` names a newer one. Under a `minimum`
/// above the running `nuc`, the same file is refused as too old.
/// Verifies: API-command-line-and-check-keys, API-toml-refusals-keyed, Q-1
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
    fixture.write(
        "scripts/check-all.sh",
        "#!/usr/bin/env bash\nrun \"Stub\" scripts/stub.sh\n",
    );
    stub(&fixture, "stub");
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
/// is one line of those words, split at spaces, matches it; a `run` with a quote, a backslash, or
/// a `$` matches no declared check, and neither does one in a block, one that goes on, one of a
/// step with its own `shell:` or `working-directory:`, nor a workflow other than `checks.yml`.
/// Verifies: SEC-gate-executes-declared-checks, API-command-line-and-check-keys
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
    let output = fixture.nuc(&["check"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).starts_with(unmatched)
            && stdout(&output).ends_with("[checks/declared:unmatched]\n"),
        "{}",
        stdout(&output)
    );
    for run in ["cargo fmt --all --check", "cargo  fmt --all --check  "] {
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
        "|\n          cargo fmt --all --check",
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
/// Verifies: SEC-gate-executes-declared-checks, Q-7
#[cfg(unix)]
#[test]
fn no_command_but_gate_runs_a_declared_check() {
    let fixture = declared_tree("declared-canary", &table("Canary", &["canary"]));
    fixture.write("README.md", README);
    fixture.commit("The README");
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
/// exits 1, the runner's list run as before (Q-1).
/// Verifies: API-gate-runs-runner-lists, API-command-line-and-check-keys, Q-1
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
            .ends_with("FAILED:\n  - The checks nuc.toml declares"),
        "{err}"
    );
    assert_eq!(ran(&fixture), ["stub"]);
}

/// `nuc gate` holds each declared check to `checks.yml` as the rule `checks/declared` does,
/// whatever `nuc.toml` turns on: a declared check no step runs as one line of its words fails with
/// the rule's finding, on the standard output and in its block, and does not run; one with its
/// step runs. A gate that ran it first would let the local gate pass what CI never runs
/// (SEC-gate-executes-declared-checks §8).
/// Verifies: SEC-gate-executes-declared-checks, Q-1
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
        "jobs:\n  build:\n    steps:\n      - run: record b\n      - uses: x/y@v1\n        \
         with:\n          run: record a\n",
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
/// Verifies: SEC-gate-executes-declared-checks, API-gate-runs-runner-lists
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

/// The template's lines of the option `--ci` and of the range arrays, as its runner of v0.13.2
/// holds them: `ci=()`, the arm of `--ci`, and the four lines of the arrays.
const RANGE_LINES: &str = r#"ci=()
usage="usage: scripts/check-all.sh [--changed] [--verbose] [--ci <target> <base> <head>]"
while (($#)); do
  case "$1" in
    --ci)
      (($# >= 4)) || { echo "check-all: --ci wants a target, a base, and a head — $usage" >&2; exit 2; }
      ci=("$2" "$3" "$4")
      shift 3 ;;
    *) echo "check-all: unknown argument '$1' — $usage" >&2; exit 2 ;;
  esac
  shift
done
range_base=() range_review=() range_fixups=()
if [[ -n "${ci[0]:-}" ]]; then
  range_base=("${ci[1]}") range_review=("${ci[1]}" "${ci[2]}") range_fixups=("${ci[@]}")
fi
"#;

/// The template's line that sources the library of the host loop.
const HOST_SOURCE: &str = "source \"$(dirname \"${BASH_SOURCE[0]}\")/lib/host.sh\"\n";

/// The template's host loop, its four lines.
const HOST_LOOP: &str = r#"while IFS= read -r script; do
  host="${script#scripts/host/}"
  run "${host%%/*}: ${script##*/}" "$script"
done < <(host_scripts "$ROOT")
"#;

/// A tree whose runner is `runner`, each script one of its `run` lines names a stub that writes
/// its canary, and the template's `scripts/lib/host.sh`, committed.
fn forms_tree(name: &str, runner: &str) -> Fixture {
    let fixture = Fixture::new(name);
    fixture.write("scripts/check-all.sh", runner);
    support::gate::host_library(&fixture);
    if let Ok(list) = nuc::runner::read_list(runner.as_bytes()) {
        for line in list {
            support::gate::arg_stub(&fixture, &line.script, "", 0);
        }
    }
    fixture.commit("The runner");
    fixture
}

/// The arguments the stub of `script` ran with, as its canary holds them: their number and the
/// arguments; none where it did not run.
fn ran_with(fixture: &Fixture, script: &str) -> Option<String> {
    let canary = format!("canary-{}", support::gate::canary_of(script));
    std::fs::read_to_string(fixture.root().join(canary))
        .ok()
        .map(|text| text.trim_end().to_owned())
}

/// Removes every canary of the fixture.
fn clear_canaries(fixture: &Fixture) {
    for name in ran(fixture) {
        std::fs::remove_file(fixture.root().join(format!("canary-{name}"))).expect("removed");
    }
}

/// The labels of the lines of a report of `nuc gate`, or of the runner, in their order: each
/// check's line that starts with `ok: ` or `sensor: `, or `==> `, up to the time or the end.
fn labels(report: &str) -> Vec<String> {
    report
        .lines()
        .filter_map(|line| {
            ["ok: ", "sensor: ", "==> "]
                .iter()
                .find_map(|kind| line.strip_prefix(kind))
        })
        .map(|rest| {
            let end = [" (", " — "]
                .iter()
                .filter_map(|cut| rest.find(cut))
                .min()
                .unwrap_or(rest.len());
            rest[..end].to_owned()
        })
        .collect()
}

/// The template's runner run by bash on the fixture with `args`, its lock in the fixture's git
/// directory: its output, standard error after standard output, and its exit code.
// macOS ships bash 3.2, below the runner's floor of bash 4.4 (NUC-checks-are-bash §1).
#[cfg(all(unix, not(target_os = "macos")))]
fn by_the_runner(fixture: &Fixture, args: &[&str]) -> (String, Option<i32>) {
    let output = support::cleared(&mut std::process::Command::new("bash"))
        .current_dir(fixture.root())
        .env("CHECK_ALL_LOCK", fixture.root().join(".git/check-all.lock"))
        .arg("scripts/check-all.sh")
        .args(args)
        .output()
        .expect("bash runs");
    (
        format!("{}{}", stdout(&output), stderr(&output)),
        output.status.code(),
    )
}

/// The scripts `host_scripts` of the template's `scripts/lib/host.sh` lists in the fixture, run by
/// bash: the oracle of the discovery of `nuc gate`.
#[cfg(unix)]
fn host_scripts_of_the_runner(fixture: &Fixture) -> Vec<String> {
    let output = support::cleared(&mut std::process::Command::new("bash"))
        .current_dir(fixture.root())
        .args(["-c", "source scripts/lib/host.sh && host_scripts \"$PWD\""])
        .output()
        .expect("bash runs");
    assert!(output.status.success(), "{}", stderr(&output));
    stdout(&output).lines().map(str::to_owned).collect()
}

/// On the template's runner of v0.13.2, `nuc gate` reads the five `run` lines that pass a range
/// array and runs each script without an argument from it, as the runner does without `--ci`.
/// Every check runs as bash, since each script is a stub, not the template's by its blob, but the
/// self-tests of the scripts `nuc` ports itself, which it leaves to CI. The host scripts run at the
/// loop's place, and the run passes or fails as the runner's does.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_reads_the_range_arrays_of_v0_13_2_as_no_argument_and_agrees_with_the_runner() {
    let fixture = support::gate::runner_tree("gate-v0-13-2", "");
    let output = gate(&fixture, true, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    for script in [
        "scripts/sensor-tests-kept.sh",
        "scripts/sensor-binding-adrs.sh",
        "scripts/check-fixups.sh",
        "scripts/sensor-review-binding.sh",
    ] {
        assert_eq!(ran_with(&fixture, script).as_deref(), Some("0"), "{script}");
    }
    assert_eq!(
        ran_with(&fixture, "scripts/sensor-plain-rules.sh").as_deref(),
        Some("1 --require")
    );
    let runner = support::gate::runner_copy("check-all.v0-13-2");
    let list = nuc::runner::read_list(runner.as_bytes()).expect("read");
    let left = [
        "scripts/test-check-all.sh",
        "scripts/test-ready-for-main.sh",
        "scripts/test-drop-merged-branch.sh",
    ];
    for line in &list {
        assert_eq!(
            ran_with(&fixture, &line.script).is_some(),
            !left.contains(&line.script.as_str()),
            "{}: {err}",
            line.script
        );
    }
    for (script, _) in support::gate::GITHUB_HOST {
        assert_eq!(
            ran_with(&fixture, script).is_some(),
            !script.ends_with("/sensor-repo-settings.sh"),
            "{script}: {err}"
        );
    }
    let shown = labels(&err);
    assert_eq!(
        shown[shown.len() - 5..],
        [
            "github: check-github.sh",
            "github: sensor-action-refs.sh",
            "github: test-check-github.sh",
            "github: test-sensor-action-refs.sh",
            "github: test-sensor-repo-settings.sh",
        ]
    );
    // macOS ships bash 3.2, below the runner's floor of bash 4.4 (NUC-checks-are-bash §1).
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        clear_canaries(&fixture);
        let (out, exit) = by_the_runner(&fixture, &[]);
        assert_eq!(exit, Some(0), "{out}");
        assert_eq!(labels(&out), shown, "{out}");
        assert_eq!(
            ran_with(&fixture, "scripts/check-fixups.sh").as_deref(),
            Some("0")
        );
    }
    for failing in [
        "scripts/check-fixups.sh",
        "scripts/host/github/test-check-github.sh",
    ] {
        let fixture = support::gate::runner_tree("gate-v0-13-2-red", failing);
        let output = gate(&fixture, true, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(1), "{err}");
        let label = if failing.contains("/host/") {
            "github: test-check-github.sh".to_owned()
        } else {
            "Fixups check".to_owned()
        };
        assert!(err.ends_with(&format!("FAILED:\n  - {label}\n")), "{err}");
        // macOS ships bash 3.2, below the runner's floor of bash 4.4 (NUC-checks-are-bash §1).
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let (out, exit) = by_the_runner(&fixture, &[]);
            assert_eq!(exit, Some(1), "{out}");
            assert!(out.ends_with(&format!("FAILED:\n  - {label}\n")), "{out}");
        }
    }
}

/// The fixups check's line runs as bash with its self-test where its script is not the template's,
/// here a stub the test writes, with and without the argument `main`, on a tree of v0.14.2 and on
/// one that says `unreleased`, with a `nuc.toml` that turns no rule on: without an argument for the
/// stub's reason, that it is not the template's script of v0.14.2, by its blob, and with `main` for
/// the argument, which `nuc gate` reads first.
/// `gate_passes_the_template_s_fixups_check_in_process_only_without_an_argument` holds the
/// template's script.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_runs_the_fixups_check_as_bash_with_its_self_test_where_it_does_not_pass_it() {
    for release in ["v0.14.2", "unreleased"] {
        for argument in ["", " main"] {
            let line = format!("run \"Fixups check\" scripts/check-fixups.sh{argument}");
            let fixture = gate_tree(
                &format!("gate-fixups-{release}{}", argument.replace(' ', "-")),
                release,
                &[],
                &[
                    "run \"Fixups check self-test\" scripts/test-check-fixups.sh",
                    &line,
                ],
            );
            // The stub in place of the template's script, whatever blob nuc carries for it; today
            // gate_tree wrote the same stub, so the commit may be empty.
            stub(&fixture, "check-fixups");
            fixture.git(&["add", "-A"]);
            fixture.git(&[
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "A fixups check of the project's own",
            ]);
            // Without bash on the PATH, each line names why it runs as bash.
            let output = gate(&fixture, false, &[]);
            let err = stderr(&output);
            assert_eq!(code(&output), Some(1), "{release}{argument}: {err}");
            // With `main`, the argument is the first reason, as for the template's script.
            // A tree of v0.14.2 is compared at it. One of `unreleased` is placed at the newest
            // release, and compared at the newest that ships a runner.
            let at = if release == "unreleased" {
                format!(
                    "{}, the one nuc compares a tree of v{} at",
                    newest_runner(),
                    nuc::placement::newest()
                )
            } else {
                release.trim_start_matches('v').to_owned()
            };
            let why = if argument.is_empty() {
                format!(
                    "scripts/check-fixups.sh is not the template's script of release v{at}, by its \
                     blob"
                )
            } else {
                FIXUPS_BY_BASH.to_owned()
            };
            for script in ["scripts/test-check-fixups.sh", "scripts/check-fixups.sh"] {
                assert!(
                    err.contains(&without_bash(script, &why)),
                    "{release}{argument} {script}: {err}"
                );
            }
            assert_eq!(ran(&fixture), Vec::<String>::new());
            let output = gate(&fixture, true, &[]);
            let err = untimed(&stderr(&output));
            assert_eq!(code(&output), Some(0), "{release}{argument}: {err}");
            assert_eq!(
                ran(&fixture),
                ["check-fixups", "test-check-fixups"],
                "{release}{argument}: {err}"
            );
            assert!(
                err.contains("ok: Fixups check self-test (N s)\n")
                    && err.contains("ok: Fixups check (N s)\n"),
                "{release}{argument}: {err}"
            );
        }
    }
}

/// Why a line of the template's fixups check with an argument of its own runs as bash.
const FIXUPS_BY_BASH: &str =
    "nuc gate judges it in-process only without arguments but the range of a pull request";

/// The template's `scripts/check-fixups.sh` of v0.14.2 passes in-process on a tree of v0.14.2, and
/// on one that says `unreleased`, where its line has no argument, whatever
/// `nuc.toml` turns on, and its self-test is skipped with CI named. With the argument `main`, the
/// same script runs as bash with its self-test, the argument the only reason: without bash on the
/// `PATH`, both fail naming it.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_passes_the_template_s_fixups_check_in_process_only_without_an_argument() {
    for release in ["v0.14.2", "unreleased"] {
        let fixture = gate_tree(
            &format!("gate-fixups-template-{release}"),
            release,
            &[],
            &[
                "run \"Fixups check self-test\" scripts/test-check-fixups.sh",
                "run \"Fixups check\" scripts/check-fixups.sh",
            ],
        );
        assert!(
            fixture.root().join("scripts/check-fixups.sh").is_file()
                && !std::fs::read_to_string(fixture.root().join("scripts/check-fixups.sh"))
                    .expect("read")
                    .contains("canary-"),
            "{release}: the template's script"
        );
        let output = gate(&fixture, false, &[]);
        let err = untimed(&stderr(&output));
        assert_eq!(code(&output), Some(0), "{release}: {err}");
        assert_eq!(
            err,
            "ok: Fixups check self-test — skipped — nuc gate runs scripts/check-fixups.sh \
             in-process; CI runs it\n\
             ok: Fixups check (N s) — nuc gate passed it in-process: no pull request into main to \
             judge.\n\n\
             Slowest: Fixups check, N s; the run took N s.\nAll checks passed.\n",
            "{release}"
        );
        assert_eq!(stdout(&output), "", "{release}");
        fixture.write(
            "scripts/check-all.sh",
            "#!/usr/bin/env bash\nrun \"Fixups check self-test\" scripts/test-check-fixups.sh\n\
             run \"Fixups check\" scripts/check-fixups.sh main\n",
        );
        let output = gate(&fixture, false, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(1), "{release}: {err}");
        for script in ["scripts/test-check-fixups.sh", "scripts/check-fixups.sh"] {
            assert!(
                err.contains(&without_bash(script, FIXUPS_BY_BASH)),
                "{release} {script}: {err}"
            );
        }
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{release}");
    }
}

/// The host loop runs, at its place in the list, each self-test, check, and sensor directly in a
/// subdirectory of `scripts/host/`, a sensor only where its header does not say it runs on
/// instruction, in C order, labelled `<host>: <file>`. A header ends at its first line that does
/// not start with `#` in the first column, so an `# On instruction:` line after a blank line, or
/// after a line with blanks before its `#`, is no part of it. Neither a file of another name nor
/// one in a directory below runs. The scripts are those the template's `host_scripts` lists.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_runs_the_host_scripts_at_the_loop_s_place_as_the_runner_finds_them() {
    let runner = format!(
        "#!/usr/bin/env bash\n{HOST_SOURCE}run \"First\" scripts/first.sh\n{HOST_LOOP}run \"Last\" scripts/last.sh\n"
    );
    let fixture = forms_tree("gate-host-loop", &runner);
    let host = "scripts/host/github";
    for (name, header) in [
        ("test-a.sh", ""),
        ("check-b.sh", ""),
        ("sensor-c.sh", "# Sensor: c.\n"),
        ("sensor-d.sh", "#\n# On instruction: it asks a host.\n"),
        ("sensor-e.sh", "\n# On instruction: past the header.\n"),
        (
            "sensor-f.sh",
            "#\n  # x\n# On instruction: past the header.\n",
        ),
        ("lib.sh", ""),
        ("sub/check-g.sh", ""),
    ] {
        support::gate::arg_stub(&fixture, &format!("{host}/{name}"), header, 0);
    }
    fixture.commit("The host scripts");
    let output = gate(&fixture, true, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    let found = [
        "check-b.sh",
        "sensor-c.sh",
        "sensor-e.sh",
        "sensor-f.sh",
        "test-a.sh",
    ];
    let mut want = vec!["First".to_owned()];
    want.extend(found.iter().map(|name| format!("github: {name}")));
    want.push("Last".to_owned());
    assert_eq!(labels(&err), want, "{err}");
    assert!(
        err.contains("sensor: github: sensor-c.sh (") && err.contains("ok: github: check-b.sh ("),
        "{err}"
    );
    let mut canaries: Vec<String> = found
        .iter()
        .map(|name| support::gate::canary_of(&format!("{host}/{name}")))
        .chain(["first".to_owned(), "last".to_owned()])
        .collect();
    canaries.sort();
    assert_eq!(ran(&fixture), canaries, "{err}");
    #[cfg(unix)]
    {
        let listed: Vec<String> = found.iter().map(|name| format!("{host}/{name}")).collect();
        assert_eq!(host_scripts_of_the_runner(&fixture), listed);
    }
}

/// A host loop with one line changed by one byte, or a `run` line with an array word other than
/// the three of the range arrays, is not decided: `nuc gate` exits 2, names the line, and runs
/// nothing.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_does_not_decide_a_changed_loop_line_or_another_array_word() {
    let loop_lines: Vec<&str> = HOST_LOOP.lines().collect();
    for (i, changed) in [
        "while IFS= read -r script ; do",
        "  host=\"${script#scripts/host/}\" ",
        "  run \"${host%%/*}: ${script##*/}\" \"$script\" ",
        "done < <(host_scripts \"$ROOT\" )",
    ]
    .iter()
    .enumerate()
    {
        let mut lines = loop_lines.clone();
        lines[i] = changed;
        let runner = format!(
            "#!/usr/bin/env bash\n{HOST_SOURCE}run \"First\" scripts/first.sh\n{}\n",
            lines.join("\n")
        );
        let fixture = forms_tree("gate-loop-changed", &runner);
        let output = gate(&fixture, true, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{changed}: {err}");
        assert!(
            err.contains(&format!("scripts/check-all.sh:{}: ", i + 4))
                && err.contains(&format!("'{changed}'")),
            "{changed}: {err}"
        );
        assert!(err.trim_end().ends_with("not decided"), "{err}");
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{changed}");
    }
    // A runner that ends inside the loop names the template's line that is missing.
    let cut = format!(
        "#!/usr/bin/env bash\n{HOST_SOURCE}run \"First\" scripts/first.sh\n{}\n",
        loop_lines[..3].join("\n")
    );
    let fixture = forms_tree("gate-loop-cut", &cut);
    let output = gate(&fixture, true, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.contains(&format!(
            "scripts/check-all.sh:6: '{}' stands without the template's line '{}' of the host loop",
            loop_lines[2], loop_lines[3]
        )),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
    let line = "run \"Other\" scripts/other.sh \"${other[@]}\"";
    let runner =
        format!("#!/usr/bin/env bash\n{RANGE_LINES}run \"First\" scripts/first.sh\n{line}\n");
    let fixture = forms_tree("gate-other-array", &runner);
    support::gate::arg_stub(&fixture, "scripts/other.sh", "", 0);
    let output = gate(&fixture, true, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.contains(&format!("scripts/check-all.sh:19: cannot read '{line}'")),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// A runner with a range word must hold the template's lines of the arrays and its `ci=()`, and
/// no other line of code that names one of the four closed names. A line of the arrays changed by
/// one byte, a runner without `ci=()`, and each other line that names a closed name, whatever it
/// does with it, is not decided: `nuc gate` exits 2, names the line, and runs nothing. The
/// template's line `ci=("$2" "$3" "$4")` without its six blanks is such a line, in the arm of
/// `--ci` or at the top level, since a line is compared with its indentation.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_does_not_decide_range_arrays_a_line_could_fill() {
    let tail = "run \"Kept\" scripts/sensor-tests-kept.sh \"${range_base[@]}\"\n";
    let runner = format!("#!/usr/bin/env bash\n{RANGE_LINES}{tail}");
    let fixture = forms_tree("gate-range-read", &runner);
    let output = gate(&fixture, true, &[]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        ran_with(&fixture, "scripts/sensor-tests-kept.sh").as_deref(),
        Some("0")
    );
    let mut cases: Vec<(String, String)> = Vec::new();
    for (from, to) in [
        (
            "range_base=() range_review=() range_fixups=()",
            "range_base=() range_review=() range_fixups=(x)",
        ),
        (
            "if [[ -n \"${ci[0]:-}\" ]]; then",
            "if [[ -n \"${ci[0]}\" ]]; then",
        ),
        (
            "  range_base=(\"${ci[1]}\") range_review",
            "  range_base=(\"${ci[2]}\") range_review",
        ),
        ("\nfi\n", "\nfi;\n"),
        (
            "      ci=(\"$2\" \"$3\" \"$4\")",
            "ci=(\"$2\" \"$3\" \"$4\")",
        ),
    ] {
        let changed = runner.replacen(from, to, 1);
        assert_ne!(changed, runner, "{from}");
        let line = changed
            .lines()
            .zip(runner.lines())
            .find(|(new, old)| new != old)
            .map(|(new, _)| new.to_owned())
            .expect("a line changed");
        cases.push((changed, line));
    }
    for line in [
        "range_fixups=(main origin/main HEAD)",
        "range_base+=(x)",
        "ci=(main a b)",
        "printf -v range_fixups %s main",
        "eval 'range_fixups=(x)'",
        ": \"${ci[0]:=main}\"",
        "ci=(\"$2\" \"$3\" \"$4\")",
    ] {
        cases.push((format!("{runner}{line}\n"), line.to_owned()));
    }
    for (text, line) in cases {
        let fixture = forms_tree("gate-range-refused", &text);
        let output = gate(&fixture, true, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{line}: {err}");
        let number = text
            .lines()
            .position(|l| l == line)
            .map(|i| i + 1)
            .expect("the line stands in the runner");
        assert!(
            err.contains(&format!("scripts/check-all.sh:{number}: '{line}'")),
            "{line}: {err}"
        );
        assert!(err.trim_end().ends_with("not decided"), "{err}");
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{line}");
    }
    // A runner that ends inside the arrays names the template's line that is missing.
    let head = RANGE_LINES
        .split_once("range_base=() range_review=() range_fixups=()\n")
        .expect("the arrays")
        .0;
    let cut =
        format!("#!/usr/bin/env bash\n{head}{tail}range_base=() range_review=() range_fixups=()\n");
    let fixture = forms_tree("gate-range-cut", &cut);
    let output = gate(&fixture, true, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.contains(
            "scripts/check-all.sh:15: 'range_base=() range_review=() range_fixups=()' stands \
             without the template's line 'if [[ -n \"${ci[0]:-}\" ]]; then' of the range arrays"
        ),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
    let fixture = forms_tree("gate-range-no-ci", &runner.replacen("ci=()\n", "", 1));
    let output = gate(&fixture, true, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.contains(
            "scripts/check-all.sh:13: the range arrays stand without the template's line 'ci=()'"
        ),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());
}

/// A comment line is not read, a label or a plain argument `ci` is no use of the name, and the
/// template's lines of `--ci` are its own, so none of them makes the runner not decided; the line
/// runs with its argument `ci`.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_reads_a_comment_a_label_and_a_plain_word_that_name_ci() {
    let runner = format!(
        "#!/usr/bin/env bash\n# The ci of a pull request fills range_fixups with --ci.\n  # ci=(x)\n\
         {RANGE_LINES}run \"Lint the ci config\" scripts/check-ci-config.sh ci\n\
         run \"Kept\" scripts/sensor-tests-kept.sh \"${{range_base[@]}}\"\n"
    );
    let fixture = forms_tree("gate-range-ci", &runner);
    let output = gate(&fixture, true, &[]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        ran_with(&fixture, "scripts/check-ci-config.sh").as_deref(),
        Some("1 ci")
    );
}

/// A runner without a range word and without the host loop, as the template's of v0.12.3, is read
/// as before, whatever its lines name: a project's line that names `ci` changes nothing.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_reads_a_runner_without_the_closed_forms_whatever_its_lines_name() {
    let runner = "#!/usr/bin/env bash\nci=(\"$@\")\nrun \"Check\" scripts/check-x.sh\n";
    let fixture = forms_tree("gate-v0-12-ci", runner);
    let output = gate(&fixture, true, &[]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        ran_with(&fixture, "scripts/check-x.sh").as_deref(),
        Some("0")
    );
}

/// A runner with the host loop must source the template's library by the template's line, and no
/// other line of code may name `host_scripts`, `host_on_instruction`, or `host.sh`: a runner that
/// defines `host_scripts` after its `source` lines, or sources another file for it, is not
/// decided, and so is the loop where the template's `source` line is missing. A `run` line whose
/// label names `host.sh` is read as any other.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_does_not_decide_a_host_loop_whose_functions_another_line_defines() {
    let runner =
        format!("#!/usr/bin/env bash\n{HOST_SOURCE}run \"First\" scripts/first.sh\n{HOST_LOOP}");
    for (text, line) in [
        (
            runner.replacen(
                HOST_SOURCE,
                &format!("{HOST_SOURCE}host_scripts() {{ :; }}\n"),
                1,
            ),
            "host_scripts() { :; }",
        ),
        (
            runner.replacen("/lib/host.sh\"", "/lib/host.sh.local\"", 1),
            "source \"$(dirname \"${BASH_SOURCE[0]}\")/lib/host.sh.local\"",
        ),
        (
            format!("{runner}source \"$ROOT/scripts/lib/host.sh\"\n"),
            "source \"$ROOT/scripts/lib/host.sh\"",
        ),
    ] {
        let fixture = forms_tree("gate-host-defined", &text);
        let output = gate(&fixture, true, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{line}: {err}");
        let number = text.lines().position(|l| l == line).expect("stands") + 1;
        assert!(
            err.contains(&format!("scripts/check-all.sh:{number}: '{line}'")),
            "{line}: {err}"
        );
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{line}");
    }
    let text = runner.replacen("/lib/host.sh", "/lib/hosts.sh", 1);
    let fixture = forms_tree("gate-host-other-file", &text);
    let output = gate(&fixture, true, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.contains("scripts/check-all.sh:4: the host loop stands without the template's line"),
        "{err}"
    );
    assert_eq!(ran(&fixture), Vec::<String>::new());

    let fixture = forms_tree(
        "gate-host-lib-check",
        &format!("{runner}run \"Lint lib/host.sh\" scripts/check-host-lib.sh\n"),
    );
    let output = gate(&fixture, true, &[]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        ran_with(&fixture, "scripts/check-host-lib.sh").as_deref(),
        Some("0")
    );
}

/// A runner with the host loop may not name `shopt`, `GLOBIGNORE`, or `GLOBSORT`, which change
/// what the glob of `host_scripts` finds or its order: each such line of the template's runner of
/// v0.13.2 is not decided, named, and runs nothing. The same line in a runner of v0.12.3, without
/// the loop, is read as before.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_does_not_decide_a_runner_with_the_loop_that_sets_a_glob_option() {
    let runner = support::gate::runner_copy("check-all.v0-13-2");
    let source = HOST_SOURCE.trim_end();
    for line in [
        "shopt -s dotglob",
        "shopt -s nocaseglob",
        "shopt -s nocasematch",
        "GLOBIGNORE=x",
        "GLOBSORT=-name",
    ] {
        let fixture = support::gate::runner_tree("gate-glob-option", "");
        let text = runner.replacen(source, &format!("{source}\n{line}"), 1);
        fixture.write("scripts/check-all.sh", &text);
        let number = text.lines().position(|l| l == line).expect("stands") + 1;
        let output = gate(&fixture, true, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{line}: {err}");
        assert!(
            err.contains(&format!("scripts/check-all.sh:{number}: '{line}'")),
            "{line}: {err}"
        );
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{line}");

        // The guard the Enforcement names: a runner of v0.12.x with the line is read as before.
        // The unit test of the closed names decides that the names of the loop need the loop.
        let old = format!("#!/usr/bin/env bash\n{line}\nrun \"Check\" scripts/check-x.sh\n");
        let fixture = forms_tree("gate-glob-option-v0-12", &old);
        let output = gate(&fixture, true, &[]);
        assert_eq!(code(&output), Some(0), "{line}: {}", stderr(&output));
        assert_eq!(
            ran_with(&fixture, "scripts/check-x.sh").as_deref(),
            Some("0")
        );
    }
}

/// A runner with the host loop is not decided where the environment of `nuc gate` sets `BASHOPTS`
/// or `GLOBSORT`, through which bash sets the options or the order of the runner's glob: it exits
/// 2, names the variable, and runs nothing. A runner of v0.12.3, without the loop, is read as
/// before.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_does_not_decide_the_host_loop_under_a_glob_variable_of_the_environment() {
    for (name, value) in [("BASHOPTS", "dotglob:nocasematch"), ("GLOBSORT", "-name")] {
        let fixture = support::gate::runner_tree("gate-glob-environment", "");
        let output = gate_env(&fixture, &[(name, value)], &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{name}: {err}");
        assert!(
            err.contains(&format!("takes {name} from the environment")),
            "{name}: {err}"
        );
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{name}");

        let old = "#!/usr/bin/env bash\nrun \"Check\" scripts/check-x.sh\n";
        let fixture = forms_tree("gate-glob-environment-v0-12", old);
        let output = gate_env(&fixture, &[(name, value)], &[]);
        assert_eq!(code(&output), Some(0), "{name}: {}", stderr(&output));
        assert_eq!(
            ran_with(&fixture, "scripts/check-x.sh").as_deref(),
            Some("0")
        );
    }
}

/// The host scripts are those of the working tree: an untracked and an ignored one run, a hidden
/// directory and a directory named as a script do not, and a link to a check in the tree and a
/// host directory that links to one in the tree are followed, as the runner's `host_scripts`
/// decides. A plain file directly under `scripts/host/` holds no scripts. The order is that of
/// the whole paths in the C locale, so the host `a-b` comes before the host `a`, since `-` sorts
/// before `/`.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_finds_the_host_scripts_of_the_working_tree_as_host_scripts_does() {
    let runner =
        format!("#!/usr/bin/env bash\n{HOST_SOURCE}run \"First\" scripts/first.sh\n{HOST_LOOP}");
    let fixture = forms_tree("gate-host-tree", &runner);
    fixture.write(".gitignore", "check-i.sh\n");
    fixture.commit("The ignore");
    fixture.write("scripts/host/README.md", "The adapters.\n");
    for script in [
        "scripts/host/a/check-x.sh",
        "scripts/host/a-b/check-x.sh",
        "scripts/host/github/check-u.sh",
        "scripts/host/github/check-i.sh",
        "scripts/host/.x/check-h.sh",
        "scripts/host/github/check-d.sh/check-e.sh",
    ] {
        support::gate::arg_stub(&fixture, script, "", 0);
    }
    #[cfg(not(unix))]
    let want = [
        "a-b: check-x.sh",
        "a: check-x.sh",
        "github: check-i.sh",
        "github: check-u.sh",
    ]
    .as_slice();
    #[cfg(unix)]
    let want = {
        support::gate::arg_stub(&fixture, "tools/hosted/check-z.sh", "", 0);
        support::gate::arg_stub(&fixture, "tools/check-real.sh", "", 0);
        std::os::unix::fs::symlink(
            "../../../tools/check-real.sh",
            fixture.root().join("scripts/host/github/check-l.sh"),
        )
        .expect("a link");
        std::os::unix::fs::symlink("../../tools/hosted", fixture.root().join("scripts/host/gl"))
            .expect("a link");
        [
            "a-b: check-x.sh",
            "a: check-x.sh",
            "github: check-i.sh",
            "github: check-l.sh",
            "github: check-u.sh",
            "gl: check-z.sh",
        ]
        .as_slice()
    };
    let output = gate(&fixture, true, &[]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{err}");
    let mut labelled = vec!["First".to_owned()];
    labelled.extend(want.iter().map(|label| (*label).to_owned()));
    assert_eq!(labels(&err), labelled, "{err}");
    for script in [
        "scripts/host/.x/check-h.sh",
        "scripts/host/github/check-d.sh/check-e.sh",
    ] {
        assert_eq!(ran_with(&fixture, script), None, "{script}");
    }
    #[cfg(unix)]
    {
        assert_eq!(
            ran_with(&fixture, "tools/check-real.sh").as_deref(),
            Some("0")
        );
        assert_eq!(
            ran_with(&fixture, "tools/hosted/check-z.sh").as_deref(),
            Some("0")
        );
        assert_eq!(
            host_scripts_of_the_runner(&fixture),
            [
                "scripts/host/a-b/check-x.sh",
                "scripts/host/a/check-x.sh",
                "scripts/host/github/check-i.sh",
                "scripts/host/github/check-l.sh",
                "scripts/host/github/check-u.sh",
                "scripts/host/gl/check-z.sh",
            ]
        );
    }
}

/// A host script, or a directory of them, whose symbolic link leads outside the repository is not
/// decided: `nuc gate` exits 2, names the link, and runs nothing (Q-12).
/// Verifies: API-gate-runs-runner-lists, Q-12
#[cfg(unix)]
#[test]
fn gate_does_not_decide_a_host_script_that_links_outside() {
    let runner =
        format!("#!/usr/bin/env bash\n{HOST_SOURCE}run \"First\" scripts/first.sh\n{HOST_LOOP}");
    for (case, link) in [
        ("file", "scripts/host/github/check-out.sh"),
        ("dir", "scripts/host/out"),
    ] {
        let fixture = forms_tree(&format!("gate-host-outside-{case}"), &runner);
        let outside = fixture.beside("outside");
        std::fs::create_dir_all(&outside).expect("a directory outside");
        std::fs::write(outside.join("check-o.sh"), "exit 0\n").expect("a script outside");
        let target = if case == "file" {
            outside.join("check-o.sh")
        } else {
            outside.clone()
        };
        std::fs::create_dir_all(fixture.root().join("scripts/host/github")).expect("directories");
        std::os::unix::fs::symlink(&target, fixture.root().join(link)).expect("a link");
        let output = gate(&fixture, true, &[]);
        let _ = std::fs::remove_dir_all(&outside);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{case}: {err}");
        assert!(
            err.contains(&format!(
                "{link}: resolves outside the repository — not decided"
            )),
            "{case}: {err}"
        );
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{case}");
    }
}

/// A script of a host's directory whose name the loop does not run is not read by it, so one that
/// links outside the repository leaves the run decided, as `host_scripts` never tests it.
/// Verifies: API-gate-runs-runner-lists, Q-12
#[cfg(unix)]
#[test]
fn gate_decides_past_an_unnamed_host_script_that_links_outside() {
    let runner =
        format!("#!/usr/bin/env bash\n{HOST_SOURCE}run \"First\" scripts/first.sh\n{HOST_LOOP}");
    let fixture = forms_tree("gate-host-outside-unnamed", &runner);
    let outside = fixture.beside("outside");
    std::fs::create_dir_all(&outside).expect("a directory outside");
    std::fs::write(outside.join("lib.sh"), "exit 0\n").expect("a script outside");
    std::fs::create_dir_all(fixture.root().join("scripts/host/github")).expect("directories");
    std::os::unix::fs::symlink(
        outside.join("lib.sh"),
        fixture.root().join("scripts/host/github/deploy.sh"),
    )
    .expect("a link");
    let output = gate(&fixture, true, &[]);
    let _ = std::fs::remove_dir_all(&outside);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        ran_with(&fixture, "scripts/first.sh").is_some(),
        "{}",
        stderr(&output)
    );
}

/// The host loop is read only where `scripts/lib/host.sh` is the template's library of a release
/// whose runner has the loop, by its blob: one that differs, or none, is not decided, and the
/// library is named.
/// Verifies: API-gate-runs-runner-lists, Q-1
#[test]
fn gate_does_not_decide_a_host_loop_whose_library_differs() {
    let runner =
        format!("#!/usr/bin/env bash\n{HOST_SOURCE}run \"First\" scripts/first.sh\n{HOST_LOOP}");
    let fixture = forms_tree("gate-host-library", &runner);
    let library = fixture.root().join("scripts/lib/host.sh");
    let mut text = std::fs::read_to_string(&library).expect("read");
    text.push_str("# a project's line\n");
    std::fs::write(&library, text).expect("written");
    for case in ["differs", "missing"] {
        if case == "missing" {
            std::fs::remove_file(&library).expect("removed");
        }
        let output = gate(&fixture, true, &[]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{case}: {err}");
        assert!(
            err.contains("host_scripts of scripts/lib/host.sh, which")
                && err.trim_end().ends_with("not decided"),
            "{case}: {err}"
        );
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{case}");
    }
}

/// With `--changed`, a host self-test whose `# Inputs:` the branch left alone is skipped as the
/// runner of the newest release skips it, the tree naming none, by the name of its file; a host
/// sensor shows its first line as a sensor.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_changed_skips_a_host_self_test_and_shows_a_host_sensor_as_a_sensor() {
    let runner =
        format!("#!/usr/bin/env bash\n{HOST_SOURCE}run \"First\" scripts/first.sh\n{HOST_LOOP}");
    let fixture = forms_tree("gate-host-changed", &runner);
    let host = "scripts/host/github";
    support::gate::arg_stub(&fixture, &format!("{host}/check-a.sh"), "", 0);
    support::gate::arg_stub(
        &fixture,
        &format!("{host}/test-check-a.sh"),
        "# Inputs: scripts/host/github/check-a.sh\n",
        0,
    );
    fixture.write(
        &format!("{host}/sensor-b.sh"),
        "#!/usr/bin/env bash\necho 'Sensor b: two things.'\necho one\necho two\n",
    );
    fixture.commit("The host scripts");
    fixture.git(&["switch", "-q", "-c", "feature"]);
    fixture.write("other.txt", "change\n");
    let output = gate(&fixture, true, &["--changed"]);
    let err = untimed(&stderr(&output));
    assert_eq!(code(&output), Some(0), "{err}");
    assert!(
        err.contains(&format!(
            "ok: github: test-check-a.sh — {UNCHANGED_NEWEST}\n"
        )),
        "{err}"
    );
    assert!(
        err.contains("sensor: github: sensor-b.sh (N s) — Sensor b: two things. (+2 lines;"),
        "{err}"
    );
    assert_eq!(ran_with(&fixture, &format!("{host}/test-check-a.sh")), None);
    fixture.write(
        &format!("{host}/check-a.sh"),
        "#!/usr/bin/env bash\nexit 0\n",
    );
    let output = gate(&fixture, true, &["--changed"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(ran_with(&fixture, &format!("{host}/test-check-a.sh")).is_some());
}

/// The five scripts of the template's runner of v0.13.2 whose `run` lines pass a range array,
/// each with the arguments its stub gets under `--ci main b h`, as its canary holds them, and
/// without a range.
const RANGED: [(&str, &str, &str); 5] = [
    ("scripts/sensor-tests-kept.sh", "1 b", "0"),
    ("scripts/sensor-binding-adrs.sh", "1 b", "0"),
    (
        "scripts/sensor-plain-rules.sh",
        "2 --require b",
        "1 --require",
    ),
    ("scripts/check-fixups.sh", "3 main b h", "0"),
    ("scripts/sensor-review-binding.sh", "2 b h", "0"),
];

/// On the template's runner of v0.13.2, `nuc gate --ci` hands each script run as bash the range its
/// line's array holds: the base, the base and the head, or the target, the base, and the head.
/// An empty target is no pull request, whatever the base and the head, and each script gets what
/// it gets without `--ci`. Every self-test runs as bash, those `nuc gate` leaves to CI without
/// `--ci` among them. Every script gets the arguments the runner gives it with the same option; the
/// base names no commit, where the runner runs every self-test as well.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_hands_each_script_the_range_of_its_array_as_the_runner_does() {
    let fixture = support::gate::runner_tree("gate-ci-arrays", "");
    let runner = support::gate::runner_copy("check-all.v0-13-2");
    let mut scripts: Vec<String> = nuc::runner::read_list(runner.as_bytes())
        .expect("read")
        .into_iter()
        .map(|line| line.script)
        .collect();
    scripts.extend(
        support::gate::GITHUB_HOST
            .iter()
            .map(|(script, _)| (*script).to_owned())
            .filter(|script| !script.ends_with("/sensor-repo-settings.sh")),
    );
    for (ranged, args) in [
        (true, ["--ci", "main", "b", "h"]),
        (false, ["--ci", "", "", ""]),
        (false, ["--ci", "", "b", "h"]),
    ] {
        clear_canaries(&fixture);
        let output = gate(&fixture, true, &args);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(0), "{args:?}: {err}");
        let with: Vec<Option<String>> = scripts.iter().map(|s| ran_with(&fixture, s)).collect();
        for (script, with) in scripts.iter().zip(&with) {
            let expected = match RANGED.iter().find(|(named, _, _)| named == script) {
                Some((_, range, _)) if ranged => *range,
                Some((_, _, none)) => *none,
                None => "0",
            };
            assert_eq!(with.as_deref(), Some(expected), "{args:?}: {script}: {err}");
        }
        // macOS ships bash 3.2, below the runner's floor of bash 4.4 (NUC-checks-are-bash §1).
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            clear_canaries(&fixture);
            let (out, exit) = by_the_runner(&fixture, &args);
            assert_eq!(exit, Some(0), "{args:?}: {out}");
            let by_runner: Vec<Option<String>> =
                scripts.iter().map(|s| ran_with(&fixture, s)).collect();
            assert_eq!(by_runner, with, "{args:?}: {out}");
        }
    }
}

/// A tree of v0.14.2 whose runner holds the template's lines of the range arrays and `line`, its
/// script the template's, committed on `main`; `nuc gate` without `--ci` finds nothing to report
/// on `main`, whose merge base with itself is its head.
fn ranged_tree(name: &str, line: &str) -> Fixture {
    let fixture = gate_tree(name, "v0.14.2", &[], &[line]);
    fixture.write(
        "scripts/check-all.sh",
        &format!("#!/usr/bin/env bash\n{RANGE_LINES}{line}\n"),
    );
    fixture.commit("The range arrays");
    fixture
}

/// `nuc gate --ci` hands a sensor in-process the base its line's array holds: the tests-kept
/// sensor reports a test file deleted since `<base>` as `nuc sense tests-kept <base>` does, where a
/// run without a range reports none. No bash is on the `PATH`.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_hands_a_sensor_in_process_the_base() {
    let fixture = ranged_tree(
        "gate-ci-tests-kept",
        "run \"Tests-kept sensor\" scripts/sensor-tests-kept.sh \"${range_base[@]}\"",
    );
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
        err.starts_with(&format!("\n==> Tests-kept sensor (N s)\n{sensed}")),
        "{err}"
    );
    for args in [&["--verbose"][..], &["--verbose", "--ci", "", &base, &head]] {
        let err = stderr(&gate(&fixture, false, args));
        assert!(!err.contains("tests/gone.rs"), "{args:?}: {err}");
    }
}

/// A required sensor that fails on the range alone fails `nuc gate --ci`, and passes without it.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_fails_a_required_sensor_that_fails_on_the_range_alone() {
    let fixture = ranged_tree(
        "gate-ci-required",
        "run \"Plain rules check\" scripts/sensor-plain-rules.sh --require \"${range_base[@]}\"",
    );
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

/// Under `--ci` the self-test of a script `nuc gate` runs in-process runs as bash, though the check
/// itself runs in-process, and so it does with an empty target.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_runs_the_self_test_of_a_ported_script_as_bash() {
    for args in [["--ci", "main", "HEAD~1", "HEAD"], ["--ci", "", "", ""]] {
        let fixture = gate_fixture("gate-ci-self-test", "");
        fixture.write("scripts/fixtures/check-docs.txt", "another case\n");
        fixture.commit("A script changed");
        let output = gate(&fixture, true, &args);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(0), "{args:?}: {err}");
        assert_eq!(ran(&fixture), ["test-check-docs"], "{args:?}: {err}");
        assert!(err.contains("nuc check passed"), "{args:?}: {err}");
        assert!(!err.contains("skipped"), "{args:?}: {err}");
    }
}

/// A tree of v0.14.2 whose runner holds the template's line of the fixups check, its script the
/// template's, with the tag `base` at its head.
fn fixups_tree(name: &str) -> Fixture {
    ranged_tree(
        name,
        "run \"Fixups check\" scripts/check-fixups.sh \"${range_fixups[@]}\"",
    )
}

/// An empty commit with the message `message`, given as bytes, on the branch checked out.
fn commit_bytes(fixture: &Fixture, message: &[u8]) {
    fixture.git_with_input(&["commit", "-q", "--allow-empty", "-F", "-"], message);
}

/// The template's cases of the fixups check hold for `nuc gate --ci` in-process: it exits 1 where
/// the bash does, and names each fixup by a finding on the standard output, the short hash of its
/// commit the location. No bash is on the `PATH`. An empty target and one that is not `main`, which
/// the table holds as well, pass.
/// Verifies: API-gate-runs-runner-lists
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
/// Verifies: API-gate-runs-runner-lists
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
/// `main`, and the check names it.
/// Verifies: API-gate-runs-runner-lists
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
        let output = gate(&fixture, false, &["--ci", "feat/x", base, head]);
        assert_eq!(code(&output), Some(0), "{named}: {}", stderr(&output));
    }
}

/// A subject that is no UTF-8, and a repository whose configuration asks for another log encoding,
/// change no verdict: `nuc gate --ci` exits as the template's script does on the same range. But
/// where the encoding leaves an incomplete UTF-8 sequence before the line feed, bash in a UTF-8
/// locale loses the commit, and `nuc` still finds it, as bash does in the C locale.
/// Verifies: API-gate-runs-runner-lists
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
            // macOS ships bash 3.2, below the scripts' floor of bash 4.4 (NUC-checks-are-bash §1).
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                let bash = support::cleared(&mut std::process::Command::new("bash"))
                    .current_dir(fixture.root())
                    .args(["scripts/check-fixups.sh", "main", &base, "HEAD"])
                    .output()
                    .expect("bash runs");
                assert_eq!(
                    bash.status.code(),
                    Some(exit),
                    "{encoding}: {}",
                    stderr(&bash)
                );
            }
        }
    }
    let fixture = fixups_tree("gate-ci-fixups-bytes-end");
    let base = full(&fixture, "HEAD");
    commit_bytes(&fixture, b"fixup! caf\xe9");
    fixture.git(&["config", "i18n.logOutputEncoding", "ISO-8859-1"]);
    let output = gate(&fixture, false, &["--ci", "main", &base, "HEAD"]);
    assert_eq!(code(&output), Some(1), "{}", stderr(&output));
}

/// A `scripts/check-fixups.sh` the project changed runs as bash with the three values, and so does
/// a line of the template's script that passes a word of its own.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_runs_a_changed_fixups_check_as_bash_with_the_three_values() {
    let fixture = fixups_tree("gate-ci-fixups-changed");
    support::gate::arg_stub(&fixture, "scripts/check-fixups.sh", "", 0);
    let output = gate(&fixture, true, &["--ci", "main", "b", "h"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        ran_with(&fixture, "scripts/check-fixups.sh").as_deref(),
        Some("3 main b h")
    );
    let fixture = ranged_tree(
        "gate-ci-fixups-plain",
        "run \"Fixups check\" scripts/check-fixups.sh main HEAD HEAD",
    );
    let output = gate(&fixture, false, &["--ci", "main", "HEAD", "HEAD"]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(1), "{err}");
    assert!(
        err.contains(&without_bash("scripts/check-fixups.sh", FIXUPS_BY_BASH)),
        "{err}"
    );
}

/// `nuc explain history/fixups` gives its reason, while a `nuc.toml` that lists it names an unknown
/// rule, since it is no rule of `nuc check`.
/// Verifies: API-gate-runs-runner-lists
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

/// What `nuc gate --ci` shows of a self-test a pull request leaves out, as the runner's
/// `skipped_note` words it with `--ci`.
const UNCHANGED_IN_CI: &str = "skipped — neither it nor its inputs changed in the pull request; \
                               the run on main runs it";

/// `nuc gate` with `args` and bash on the `PATH` runs the check and the self-tests `ran_` names,
/// each by its canary, which it then removes, and shows each other self-test of the tree as skipped
/// in the runner's words for a pull request. Its standard error is returned.
fn ci_ran(fixture: &Fixture, args: &[&str], ran_: &[&str]) -> String {
    let output = gate(fixture, true, args);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(0), "{args:?}: {err}");
    let mut want: Vec<&str> = ran_.to_vec();
    want.sort_unstable();
    assert_eq!(ran(fixture), want, "{args:?}: {err}");
    let list = std::fs::read(fixture.root().join("scripts/check-all.sh")).expect("a runner");
    for line in nuc::runner::read_list(&list).expect("read") {
        let name = support::gate::canary_of(&line.script);
        assert_eq!(
            err.contains(&format!("ok: {} — {UNCHANGED_IN_CI}\n", line.label)),
            !ran_.contains(&name.as_str()),
            "{args:?}: {name}: {err}"
        );
    }
    clear_canaries(fixture);
    err
}

/// The self-tests of [`changed_tree`] that run whatever changed, and the check, with `extra`.
fn always_and(extra: &[&'static str]) -> Vec<&'static str> {
    ["check-x", "test-no-line", "test-missing"]
        .iter()
        .chain(extra)
        .copied()
        .collect()
}

/// Every script of [`changed_tree`].
fn every_script() -> Vec<&'static str> {
    always_and(&["test-by-file", "test-by-dir", "test-other"])
}

/// With a target, `nuc gate --ci` runs a self-test only where the pull request changed it or a
/// path its inputs name, against the merge base of the base and `HEAD`, and not where the working
/// tree alone or the base's side changed one. An empty target runs every self-test.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_runs_a_self_test_only_where_the_pull_request_changed_its_inputs() {
    let fixture = changed_tree("gate-ci-changed");
    let range = ["--ci", "main", "main", "feature"];
    ci_ran(&fixture, &range, &always_and(&[]));
    fixture.write("src/by-file.sh", "change\n");
    fixture.commit("change");
    ci_ran(&fixture, &range, &always_and(&["test-by-file"]));
    fixture.write("src/other.sh", "not committed\n");
    ci_ran(&fixture, &range, &always_and(&["test-by-file"]));
    fixture.git(&["checkout", "-q", "--", "src/other.sh"]);
    fixture.git(&["switch", "-q", "main"]);
    fixture.write("lib/x.sh", "the target's\n");
    fixture.commit("the target moves");
    fixture.git(&["switch", "-q", "feature"]);
    ci_ran(&fixture, &range, &always_and(&["test-by-file"]));
    ci_ran(&fixture, &["--ci", "", "", ""], &every_script());
}

/// A pull request that changes a path under `scripts/`, `.agents/skills/`, or `.githooks/` runs
/// every self-test but one that repeats the others, which runs by its inputs, as the runner says.
/// A path that only starts like one of the three directories runs none more.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_runs_every_self_test_where_a_script_a_skill_or_a_hook_changed() {
    for (n, (path, every)) in [
        ("scripts/new.sh", true),
        (".agents/skills/x/SKILL.md", true),
        (".githooks/pre-push", true),
        ("scripts-old/new.sh", false),
        ("docs/scripts/new.sh", false),
    ]
    .into_iter()
    .enumerate()
    {
        let fixture = changed_tree(&format!("gate-ci-every-{n}"));
        fixture.git(&["switch", "-q", "main"]);
        let test = fixture.root().join("scripts/test-other.sh");
        let text = std::fs::read_to_string(&test).expect("read");
        fixture.write(
            "scripts/test-other.sh",
            &format!("# Repeats the others: it runs each again.\n{text}"),
        );
        fixture.commit("one repeats the others");
        fixture.git(&["branch", "-f", "feature", "main"]);
        fixture.git(&["switch", "-q", "feature"]);
        fixture.write(path, "x\n");
        fixture.commit("change");
        let range = ["--ci", "main", "main", "HEAD"];
        let most = always_and(&["test-by-file", "test-by-dir"]);
        let want = if every { most } else { always_and(&[]) };
        ci_ran(&fixture, &range, &want);
        fixture.write("src/other.sh", "change\n");
        fixture.commit("its input");
        let want = if every {
            every_script()
        } else {
            always_and(&["test-other"])
        };
        ci_ran(&fixture, &range, &want);
    }
}

/// In a checkout that merges the head into the target, as CI's is, the changed paths are those
/// against the first parent, though the base CI names lags. The same checkout with another commit
/// as the head is no such merge, and the paths count against the merge base.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_reads_a_merge_of_the_head_against_its_first_parent() {
    let fixture = changed_tree("gate-ci-merge");
    let base = full(&fixture, "main");
    fixture.write("src/by-file.sh", "change\n");
    fixture.commit("change");
    let head = full(&fixture, "HEAD");
    fixture.git(&["switch", "-q", "main"]);
    fixture.write("lib/x.sh", "the target's\n");
    fixture.commit("the target moves");
    fixture.git(&["merge", "-q", "--no-ff", "-m", "merge", "feature"]);
    ci_ran(
        &fixture,
        &["--ci", "main", &base, &head],
        &always_and(&["test-by-file"]),
    );
    ci_ran(
        &fixture,
        &["--ci", "main", &base, "HEAD"],
        &always_and(&["test-by-file", "test-by-dir"]),
    );
}

/// Without a merge base of the base and `HEAD`, every self-test runs, and a notice says why: a
/// base that names no commit, and one of a history of its own.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_runs_every_self_test_without_a_merge_base_and_says_why() {
    let fixture = changed_tree("gate-ci-no-base");
    let tree = stdout(&fixture.git(&["rev-parse", "HEAD^{tree}"]));
    let apart = stdout(&fixture.git(&["commit-tree", "-m", "apart", tree.trim()]));
    for base in ["nowhere", apart.trim()] {
        let err = ci_ran(&fixture, &["--ci", "main", base, "HEAD"], &every_script());
        assert!(
            err.starts_with(&format!(
                "nuc gate: --ci runs every self-test, since '{base}' and HEAD have no merge base \
                 here\n"
            )),
            "{err}"
        );
    }
}

/// `--ci` without its three values, given twice, or beside `--changed` or `--only`, in either
/// order, is not decided: the usage stands on the standard error, and nothing runs.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_does_not_decide_ci_without_its_values_twice_or_beside_changed_or_only() {
    let fixture = support::gate::runner_tree("gate-ci-refused", "");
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
        &["--ci", "main", "b", "h", "--only", "Fixups check"],
        &["--only", "Fixups check", "--ci", "main", "b", "h"],
    ] {
        let output = gate(&fixture, true, args);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{args:?}: {err}");
        assert!(err.contains(nuc::gate::USAGE), "{args:?}: {err}");
        assert_eq!(stdout(&output), "", "{args:?}");
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{args:?}");
    }
    assert!(nuc::gate::USAGE.contains("--ci <target> <base> <head>"));
}

/// Under `--ci`, a runner whose lines of the range arrays are not the template's is not decided,
/// and nothing runs, since `nuc gate` cannot tell what each array would hold.
/// Verifies: API-gate-runs-runner-lists
#[test]
fn gate_ci_does_not_decide_range_arrays_that_are_not_the_template_s() {
    let tail = "run \"Kept\" scripts/sensor-tests-kept.sh \"${range_base[@]}\"\n";
    for (name, from, to) in [
        (
            "base",
            "range_base=(\"${ci[1]}\")",
            "range_base=(\"${ci[2]}\")",
        ),
        ("emptied", "ci=()\n", ""),
    ] {
        let lines = RANGE_LINES.replacen(from, to, 1);
        assert_ne!(lines, RANGE_LINES);
        let fixture = forms_tree(
            &format!("gate-ci-differs-{name}"),
            &format!("#!/usr/bin/env bash\n{lines}{tail}"),
        );
        support::gate::arg_stub(&fixture, "scripts/sensor-tests-kept.sh", "", 0);
        let output = gate(&fixture, true, &["--ci", "main", "b", "h"]);
        let err = stderr(&output);
        assert_eq!(code(&output), Some(2), "{name}: {err}");
        assert!(err.contains("not decided"), "{name}: {err}");
        assert_eq!(ran(&fixture), Vec::<String>::new(), "{name}");
    }
}

/// The copies of the template's runner files under `tests/runners/`, restored, are the blobs of
/// their releases, and the library of the host loop is one `nuc` carries.
/// Verifies: API-gate-runs-runner-lists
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
    let files = support::gate::RUNNER_FILES
        .into_iter()
        .chain([support::gate::LAST_RUNNER]);
    let mut named: Vec<String> = files.clone().map(|(copy, _, _)| copy.to_owned()).collect();
    named.sort();
    assert_eq!(copies, named);
    let fixture = Fixture::new("runner-copies");
    for (copy, path, blob) in files {
        let text = support::gate::runner_copy(copy);
        let output = fixture.git_with_input(&["hash-object", "--stdin"], text.as_bytes());
        assert_eq!(
            stdout(&output).trim(),
            blob,
            "tests/runners/{copy} is not {path}"
        );
    }
    let host = support::gate::RUNNER_FILES[3].2;
    assert!(nuc::catalogue::host_blobs().any(|(_, blob)| blob == host));
}
