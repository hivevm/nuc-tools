//! `nuc sense repo-settings` against a stand-in of `gh` first on the `PATH`: each case of the
//! template script's self-test of v0.18.0, with the answers its stand-in gave, and the calls, the
//! working directory, and the environment the stand-in sees. The stand-in is the example
//! `gh_stand_in`, which `cargo test` builds on every platform, or the test compiles where the run
//! built no examples.
//! The fixture answers the two calls of Dependabot with both settings on.
//! Verifies: API-sensors-revision-due-departs, SEC-checks-and-gh-spawned-directly, G-12

use std::path::{Path, PathBuf};
use std::process::Output;

use super::code;
use super::support::{self, CONFIG, Fixture, README, stderr, stdout};

/// The checks the fixture's `CONTRIBUTING.md` names, as the self-test writes them.
const CHECKS: &str = "`docs`, `traceability`, and `shell`";

/// The lines the script's `--jq` prints for the rules of one ruleset that matches
/// `CONTRIBUTING.md`.
fn rules() -> String {
    [
        "pull_request\tmerge\ttrue",
        "strict\ttrue",
        "check\tdocs",
        "check\tshell",
        "check\ttraceability",
        "non_fast_forward",
        "deletion",
    ]
    .join("\n")
}

/// The path of the stand-in: the example `cargo test` built beside the `nuc` under test, or,
/// where the run built no examples, as `cargo llvm-cov` and `cargo test --test` do, the same source
/// compiled once by `rustc` beside that `nuc`. It needs nothing beyond `std`.
fn built_stand_in() -> PathBuf {
    static BUILT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            let name = format!("gh_stand_in{}", std::env::consts::EXE_SUFFIX);
            let beside = Path::new(support::NUC)
                .parent()
                .expect("nuc has a directory");
            let example = beside.join("examples").join(&name);
            if example.is_file() {
                return example;
            }
            let dir = beside.join("gh-stand-in");
            std::fs::create_dir_all(&dir).expect("the stand-in's build directory");
            let built = dir.join(&name);
            let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
            let output = std::process::Command::new(rustc)
                .args(["--edition", "2024", "-o"])
                .arg(&built)
                .arg(support::sources::root().join("examples/gh_stand_in.rs"))
                .output()
                .expect("rustc runs");
            assert!(
                output.status.success(),
                "rustc builds the stand-in: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            built
        })
        .clone()
}

/// The stand-in copied as `gh` into `dir`, created. On Unix `cp` writes it, so that no thread of
/// the test binary holds it open for writing while another test forks.
fn stand_in(dir: &Path) {
    std::fs::create_dir_all(dir).expect("the stand-in's directory");
    let path = dir.join(format!("gh{}", std::env::consts::EXE_SUFFIX));
    #[cfg(unix)]
    {
        let status = std::process::Command::new("cp")
            .arg(built_stand_in())
            .arg(&path)
            .status()
            .expect("cp runs");
        assert!(status.success(), "the stand-in is copied");
    }
    #[cfg(not(unix))]
    std::fs::copy(built_stand_in(), &path).expect("the stand-in is copied");
}

/// A fixture as the self-test's `repo` builds it: the GitHub adapter, a `CONTRIBUTING.md` naming
/// three required checks, and answers that match it under `fix/`, Dependabot alerts and security
/// updates on among them, with the stand-in under `bin/`.
fn repo(name: &str) -> Fixture {
    let fixture = Fixture::project(name, CONFIG, README);
    fixture
        .write(".github/workflows/checks.yml", "name: Checks\n")
        .write(
            "CONTRIBUTING.md",
            &format!(
                "## Repository settings\n<!-- required-checks begin -->\n{CHECKS}\n<!-- required-checks end -->\n"
            ),
        );
    stand_in(&fixture.root().join("bin"));
    answer(&fixture, "repo", Some("owner/name"));
    answer(
        &fixture,
        "repos/owner/name/rules/branches/main",
        Some(&rules()),
    );
    answer(&fixture, "repos/owner/name", Some("enabled"));
    answer(
        &fixture,
        "repos/owner/name/private-vulnerability-reporting",
        Some("true"),
    );
    answer(&fixture, ALERTS, Some(""));
    answer(&fixture, UPDATES, Some("true false"));
    fixture
}

/// The endpoint of Dependabot alerts, which answers 204 and no body where they are on.
const ALERTS: &str = "repos/owner/name/vulnerability-alerts";

/// The endpoint of Dependabot security updates.
const UPDATES: &str = "repos/owner/name/automated-security-fixes";

/// The answer of one endpoint, a line as `printf '%s\n'` writes it; without text the endpoint
/// fails.
fn answer(fixture: &Fixture, path: &str, text: Option<&str>) {
    let file = fixture.root().join("fix").join(path.replace('/', "_"));
    std::fs::create_dir_all(file.parent().expect("fix/")).expect("fix/");
    match text {
        Some(text) => std::fs::write(&file, format!("{text}\n")).expect("an answer"),
        None => {
            let _ = std::fs::remove_file(&file);
        }
    }
}

/// A `PATH` of the directories given, then git alone.
fn path_of(fixture: &Fixture, dirs: &[PathBuf]) -> String {
    let mut all = dirs.to_vec();
    all.push(support::git_alone(fixture));
    std::env::join_paths(all)
        .expect("a PATH")
        .into_string()
        .expect("UTF-8")
}

/// `nuc sense repo-settings` on the fixture, the stand-in first on the `PATH`, with `vars` beside.
fn sensed_with(fixture: &Fixture, vars: &[(&str, &str)], args: &[&str]) -> Output {
    let path = path_of(fixture, &[fixture.root().join("bin")]);
    let fix = fixture.root().join("fix").display().to_string();
    let mut all = vec![("PATH", path.as_str()), ("NUC_GH_STAND_IN", fix.as_str())];
    all.extend_from_slice(vars);
    let mut command = vec!["sense", "repo-settings"];
    command.extend_from_slice(args);
    fixture.nuc_with(&all, &command)
}

fn sensed(fixture: &Fixture) -> Output {
    sensed_with(fixture, &[], &[])
}

/// The report's first line where `n` points differ.
fn differs(n: usize) -> String {
    format!(
        "Repository settings sensor: owner/name differs from CONTRIBUTING.md → Repository settings in {n} point(s):\n"
    )
}

const MATCHES: &str = "Repository settings sensor: owner/name matches CONTRIBUTING.md → Repository settings — nothing to report.\n";

/// The calls the stand-in recorded: each its working directory, its `GIT_DIR=`, and its
/// arguments.
fn calls(fixture: &Fixture) -> Vec<Vec<String>> {
    let Ok(log) = std::fs::read(fixture.root().join("fix/calls")) else {
        return Vec::new();
    };
    log.split(|&b| b == 0x1e)
        .filter(|call| !call.is_empty())
        .map(|call| {
            call.strip_suffix(&[0])
                .unwrap_or(call)
                .split(|&b| b == 0)
                .map(|field| String::from_utf8_lossy(field).into_owned())
                .collect()
        })
        .collect()
}

/// The script's expressions for `--jq`, in its order, read from the copy this repository carries
/// of the template's `.github/scripts/sensor-repo-settings.sh` of v0.18.0, which v0.19.0 deletes.
fn script_expressions() -> Vec<String> {
    let script = std::fs::read_to_string(
        support::sources::root().join("tests/support/sensor-repo-settings.v0-18-0"),
    )
    .expect("the template's script is readable");
    assert!(
        script.contains("\"$GH\" repo view --json nameWithOwner --jq .nameWithOwner"),
        "the script resolves the repository as nuc does"
    );
    script
        .split("--jq '")
        .skip(1)
        .map(|rest| rest.split_once('\'').expect("a closing quote").0.to_owned())
        .collect()
}

/// A case of the script's self-test: its name, how it changes the answers or the guide, a part of
/// the report, and a part the report must not hold.
type Case = (
    &'static str,
    fn(&Fixture),
    &'static str,
    Option<&'static str>,
);

/// The rules answered with `extra` lines after those that match.
fn rules_and(fixture: &Fixture, extra: &str) {
    answer(
        fixture,
        "repos/owner/name/rules/branches/main",
        Some(&format!("{}\n{extra}", rules())),
    );
}

/// The guide naming the three checks and `extra` between its markers.
fn guide_with(fixture: &Fixture, extra: &str) {
    fixture.write(
        "CONTRIBUTING.md",
        &format!("<!-- required-checks begin -->\n{CHECKS}{extra}\n<!-- required-checks end -->\n"),
    );
}

/// The cases of the required checks.
fn check_cases() -> Vec<Case> {
    vec![
        (
            "settings as CONTRIBUTING.md lists them report nothing",
            |_| {},
            "nothing to report",
            None,
        ),
        (
            "the check runs of a matrix job, as CONTRIBUTING.md names them, report nothing",
            |f| {
                guide_with(f, ", `build (ubuntu-latest)`, `build (macos-latest)`");
                rules_and(
                    f,
                    "check\tbuild (macos-latest)\ncheck\tbuild (ubuntu-latest)",
                );
            },
            "nothing to report",
            None,
        ),
        (
            "jobs named with a capital and an underscore, in both lists, report nothing",
            |f| {
                guide_with(f, ", `Build_it`, `_Test (a)`");
                rules_and(f, "check\tBuild_it\ncheck\t_Test (a)");
            },
            "nothing to report",
            None,
        ),
        (
            "a check run CONTRIBUTING.md names and the ruleset lacks",
            |f| guide_with(f, ", `build (ubuntu-latest)`"),
            "main: the required checks lack 'build (ubuntu-latest)', which CONTRIBUTING.md names",
            None,
        ),
        (
            "a list of checks longer than a pipe holds is read whole",
            |f| {
                let pad = "z".repeat(50000);
                let mut named = String::new();
                let mut extra = Vec::new();
                for c in ["a", "b", "c", "d"] {
                    named.push_str(&format!(", `z{c}{pad}`"));
                    extra.push(format!("check\tz{c}{pad}"));
                }
                guide_with(f, &named);
                rules_and(f, &extra.join("\n"));
            },
            "nothing to report",
            None,
        ),
        (
            "no required status checks",
            |f| {
                let rest = rules()
                    .lines()
                    .filter(|l| !l.starts_with("strict") && !l.starts_with("check"))
                    .collect::<Vec<_>>()
                    .join("\n");
                answer(f, "repos/owner/name/rules/branches/main", Some(&rest));
            },
            "no status checks are required — CONTRIBUTING.md names: docs shell traceability",
            None,
        ),
        (
            "a check CONTRIBUTING.md names is not required",
            |f| replaced(f, "check\ttraceability", "check\tbuild"),
            "the required checks lack 'traceability'",
            None,
        ),
        (
            "a required check CONTRIBUTING.md does not name",
            |f| replaced(f, "check\ttraceability", "check\tbuild"),
            "the required check 'build' is not among those",
            None,
        ),
        (
            "a check whose name holds a space is one check",
            |f| rules_and(f, "check\tbuild (ubuntu-latest)"),
            "the required check 'build (ubuntu-latest)' is not among those",
            Some("'(ubuntu-latest)'"),
        ),
        (
            "a branch need not be up to date",
            |f| replaced(f, "strict\ttrue", "strict\tfalse"),
            "need not be up to date with main",
            None,
        ),
    ]
}

/// The cases of the rulesets but their checks.
fn rule_cases() -> Vec<Case> {
    vec![
        (
            "no ruleset on main",
            |f| answer(f, "repos/owner/name/rules/branches/main", Some("")),
            "main: no ruleset is in effect",
            None,
        ),
        (
            "rules that cannot be read are not reported as missing",
            |f| answer(f, "repos/owner/name/rules/branches/main", None),
            "the rules in effect could not be read",
            Some("no ruleset is in effect"),
        ),
        (
            "no pull request required",
            |f| without(f, "pull_request"),
            "main: no pull request is required",
            None,
        ),
        (
            "squash allowed beside merge commits",
            |f| replaced(f, "merge\ttrue", "merge,squash\ttrue"),
            "the merge methods are 'merge,squash'",
            None,
        ),
        (
            "Code Owners review off",
            |f| replaced(f, "merge\ttrue", "merge\tfalse"),
            "the Code Owners review is not required",
            None,
        ),
        (
            "two rulesets whose strictest rules match CONTRIBUTING.md report nothing",
            |f| {
                let two = "pull_request\tmerge,squash\tfalse\npull_request\tmerge\ttrue\n\
                           strict\tfalse\ncheck\tdocs\nstrict\ttrue\ncheck\tshell\n\
                           check\ttraceability\nnon_fast_forward\ndeletion";
                answer(f, "repos/owner/name/rules/branches/main", Some(two));
            },
            "nothing to report",
            None,
        ),
        (
            "two rulesets that both allow squash",
            |f| {
                let rest = rules()
                    .lines()
                    .filter(|l| !l.starts_with("pull_request"))
                    .collect::<Vec<_>>()
                    .join("\n");
                let two = format!(
                    "pull_request\tmerge,squash\tfalse\npull_request\tmerge,rebase,squash\tfalse\n{rest}"
                );
                answer(f, "repos/owner/name/rules/branches/main", Some(&two));
            },
            "the merge methods are 'merge,squash'",
            None,
        ),
        (
            "force pushes not blocked",
            |f| without(f, "non_fast_forward"),
            "force pushes are not blocked",
            None,
        ),
        (
            "deletion not blocked",
            |f| without(f, "deletion"),
            "the branch's deletion is not blocked",
            None,
        ),
        (
            "a linear history refuses merge commits",
            |f| rules_and(f, "required_linear_history"),
            "a linear history is required",
            None,
        ),
        (
            "a merge queue that squashes",
            |f| rules_and(f, "merge_queue\tSQUASH"),
            "the merge queue merges by 'SQUASH'",
            None,
        ),
        (
            "a merge queue that merges by merge commit reports nothing",
            |f| rules_and(f, "merge_queue\tMERGE"),
            "nothing to report",
            None,
        ),
    ]
}

/// The cases of push protection and private vulnerability reporting.
fn other_cases() -> Vec<Case> {
    vec![
        (
            "push protection disabled",
            |f| answer(f, "repos/owner/name", Some("disabled")),
            "push protection is disabled",
            None,
        ),
        (
            "push protection hidden from a non-admin",
            |f| answer(f, "repos/owner/name", Some("unreadable")),
            "push protection could not be read",
            None,
        ),
        (
            "private vulnerability reporting disabled",
            |f| {
                answer(
                    f,
                    "repos/owner/name/private-vulnerability-reporting",
                    Some("false"),
                )
            },
            "private vulnerability reporting is disabled",
            None,
        ),
        (
            "private vulnerability reporting that cannot be read",
            |f| answer(f, "repos/owner/name/private-vulnerability-reporting", None),
            "private vulnerability reporting could not be read",
            None,
        ),
    ]
}

/// Each case of the script's self-test that exits 0, with the answers its stand-in gave: the
/// report holds the line the case expects, and reads in full where nothing differs. The three
/// that exit 2 stand in `no_gh_on_the_path_or_no_repository_exits_two_with_its_key`.
#[test]
fn each_case_of_the_scripts_self_test_reports_as_the_script() {
    let cases: Vec<Case> = [check_cases(), rule_cases(), other_cases()].concat();
    assert_eq!(
        cases.len(),
        26,
        "the self-test's 29 cases but the three that exit 2"
    );
    for (at, (name, change, needle, absent)) in cases.iter().enumerate() {
        let fixture = repo(&format!("repo-settings-case-{at}"));
        change(&fixture);
        let output = sensed(&fixture);
        let out = stdout(&output);
        assert_eq!(code(&output), Some(0), "{name}: {}", stderr(&output));
        assert!(out.contains(needle), "{name}: {out}");
        if let Some(absent) = absent {
            assert!(!out.contains(absent), "{name}: {out}");
        }
        if *needle == "nothing to report" {
            assert_eq!(out, MATCHES, "{name}");
        } else {
            let head = "Repository settings sensor: owner/name differs from CONTRIBUTING.md → \
                        Repository settings in ";
            assert!(out.starts_with(head), "{name}: {out}");
        }
    }
}

/// The answers with the lines of the rules that start with `prefix` taken out.
fn without(fixture: &Fixture, prefix: &str) {
    let rest = rules()
        .lines()
        .filter(|l| !l.starts_with(prefix))
        .collect::<Vec<_>>()
        .join("\n");
    answer(fixture, "repos/owner/name/rules/branches/main", Some(&rest));
}

/// The answers with the first `from` of the rules replaced by `to`, as `${RULES/from/to}` does.
fn replaced(fixture: &Fixture, from: &str, to: &str) {
    answer(
        fixture,
        "repos/owner/name/rules/branches/main",
        Some(&rules().replacen(from, to, 1)),
    );
}

/// Several points stand in the script's order, each on a line of its own, under their count.
#[test]
fn several_points_stand_in_the_scripts_order_under_their_count() {
    let fixture = repo("repo-settings-several");
    answer(
        &fixture,
        "repos/owner/name/rules/branches/main",
        Some(
            "pull_request\tmerge\tfalse\nstrict\tfalse\ncheck\tdocs\ncheck\tshell\ncheck\ttraceability\ncheck\tlint",
        ),
    );
    answer(&fixture, "repos/owner/name", Some("disabled"));
    answer(
        &fixture,
        "repos/owner/name/private-vulnerability-reporting",
        Some("false"),
    );
    let output = sensed(&fixture);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "{}  - main: the Code Owners review is not required (expected without a second maintainer)\n  - main: a branch need not be up to date with main before it merges\n  - main: the required check 'lint' is not among those CONTRIBUTING.md names\n  - main: force pushes are not blocked\n  - main: the branch's deletion is not blocked\n  - secret scanning: push protection is disabled\n  - private vulnerability reporting is disabled\n",
            differs(7)
        )
    );
}

/// Both Dependabot settings off, or their calls failed, each read as a point after the script's
/// points, which keep their bytes, under a headline that counts all; the run exits 0.
/// Verifies: API-repo-settings-reads-dependabot
#[test]
fn dependabot_settings_off_or_unreadable_follow_the_scripts_points() {
    let fixture = repo("repo-settings-dependabot-off");
    answer(&fixture, ALERTS, None);
    answer(&fixture, UPDATES, Some("false false"));
    let output = sensed(&fixture);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "{}  - Dependabot alerts are off, or could not be read\n  - Dependabot security updates are off\n",
            differs(2)
        )
    );

    let fixture = repo("repo-settings-dependabot-unreadable");
    answer(&fixture, ALERTS, None);
    answer(&fixture, UPDATES, None);
    answer(&fixture, "repos/owner/name", Some("disabled"));
    let output = sensed(&fixture);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "{}  - secret scanning: push protection is disabled\n  - Dependabot alerts are off, or could not be read\n  - Dependabot security updates are off, or could not be read\n",
            differs(3)
        )
    );

    let fixture = repo("repo-settings-dependabot-paused");
    answer(&fixture, UPDATES, Some("true true"));
    let output = sensed(&fixture);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!("{}  - Dependabot security updates are paused\n", differs(1))
    );
}

/// A `CONTRIBUTING.md` the script's `sed` cannot read, here a directory, names no check, as a
/// missing one does: the sensor reports and refuses nothing.
#[test]
fn an_unreadable_contributing_guide_names_none_as_a_missing_one() {
    let missing = repo("repo-settings-guide-missing");
    std::fs::remove_file(missing.root().join("CONTRIBUTING.md")).expect("removed");
    let unreadable = repo("repo-settings-guide-directory");
    let guide = unreadable.root().join("CONTRIBUTING.md");
    std::fs::remove_file(&guide).expect("removed");
    std::fs::create_dir(&guide).expect("a directory");
    let (expected, output) = (sensed(&missing), sensed(&unreadable));
    assert_eq!(code(&expected), Some(0), "{}", stderr(&expected));
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), stdout(&expected));
}

/// The sensor asks `gh` the script's calls, each with its expression for `--jq`, then the two
/// calls of Dependabot, each from the root, without `GIT_DIR` though the caller set it, and passes
/// on neither the standard error of `gh` nor a token of the environment.
/// Verifies: API-repo-settings-reads-dependabot
#[test]
fn gh_is_asked_the_scripts_calls_from_the_root_without_gits_variables() {
    let fixture = repo("repo-settings-calls");
    let decoy = fixture.root().join("decoy").display().to_string();
    let output = sensed_with(
        &fixture,
        &[
            ("GIT_DIR", decoy.as_str()),
            ("GH_TOKEN", "canary-token-of-the-test"),
        ],
        &[],
    );
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), MATCHES);
    let err = stderr(&output);
    assert!(!err.contains("stand-in:"), "{err}");
    for out in [stdout(&output), err] {
        assert!(!out.contains("canary-token-of-the-test"), "{out}");
    }
    let jq = script_expressions();
    assert_eq!(jq.len(), 3, "{jq:?}");
    let expected: Vec<Vec<String>> = [
        vec![
            "repo",
            "view",
            "--json",
            "nameWithOwner",
            "--jq",
            ".nameWithOwner",
        ],
        vec![
            "api",
            "--paginate",
            "repos/owner/name/rules/branches/main",
            "--jq",
            &jq[0],
        ],
        vec!["api", "repos/owner/name", "--jq", &jq[1]],
        vec![
            "api",
            "repos/owner/name/private-vulnerability-reporting",
            "--jq",
            &jq[2],
        ],
        vec!["api", ALERTS, "--silent"],
        vec!["api", UPDATES, "--jq", r#""\(.enabled) \(.paused)""#],
    ]
    .iter()
    .map(|call| call.iter().map(|w| (*w).to_owned()).collect())
    .collect();
    let recorded = calls(&fixture);
    let root = fixture.root().canonicalize().expect("the root resolves");
    assert_eq!(recorded.len(), expected.len(), "{recorded:?}");
    for (call, want) in recorded.iter().zip(&expected) {
        let cwd = Path::new(&call[0])
            .canonicalize()
            .expect("the cwd resolves");
        assert_eq!(cwd, root, "{call:?}");
        assert_eq!(call[1], "GIT_DIR=-", "{call:?}");
        assert_eq!(&call[2..], want.as_slice());
    }
}

/// Without `gh` on the `PATH`, a variable `GH` naming one runs nothing, and the sensor exits 2
/// with the script's message and its key; a `gh` that resolves no repository exits 2 too; and
/// so does a root that does not exist.
#[test]
fn no_gh_on_the_path_or_no_repository_exits_two_with_its_key() {
    let fixture = repo("repo-settings-no-gh");
    let named = fixture.root().join("named");
    stand_in(&named);
    let gh = named
        .join(format!("gh{}", std::env::consts::EXE_SUFFIX))
        .display()
        .to_string();
    let path = path_of(&fixture, &[]);
    let fix = fixture.root().join("fix").display().to_string();
    let output = fixture.nuc_with(
        &[
            ("PATH", path.as_str()),
            ("NUC_GH_STAND_IN", fix.as_str()),
            ("GH", gh.as_str()),
        ],
        &["sense", "repo-settings"],
    );
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert_eq!(stdout(&output), "");
    assert!(
        err.contains("the GitHub CLI (gh) is not installed"),
        "{err}"
    );
    assert!(
        err.trim_end().ends_with("[sense/repo-settings:gh]"),
        "{err}"
    );
    assert!(calls(&fixture).is_empty(), "the named program ran");

    answer(&fixture, "repo", None);
    let output = sensed(&fixture);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert_eq!(stdout(&output), "");
    assert!(err.contains("gh cannot resolve the repository of"), "{err}");
    assert!(
        err.trim_end().ends_with("[sense/repo-settings:repo]"),
        "{err}"
    );
    assert_eq!(calls(&fixture).len(), 1, "only the repository is asked");

    let missing = fixture.root().join("missing").display().to_string();
    let output = sensed_with(&fixture, &[], &["--repo", &missing]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
}

/// A tree without `.github/` asks nothing and reports nothing, and says so on the standard
/// error; `--require`, which the script does not take, is a usage error.
/// Verifies: API-repo-settings-reads-dependabot
#[test]
fn a_tree_without_the_adapter_reports_nothing_and_require_is_refused() {
    let fixture = repo("repo-settings-no-adapter");
    std::fs::remove_dir_all(fixture.root().join(".github")).expect(".github/ is removed");
    let output = sensed(&fixture);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("the tree has no .github/"));
    assert!(calls(&fixture).is_empty(), "gh was asked");

    let fixture = repo("repo-settings-require");
    let output = sensed_with(&fixture, &[], &["--require"]);
    assert_eq!(code(&output), Some(2), "{}", stderr(&output));
    assert!(calls(&fixture).is_empty(), "gh was asked");
}

/// A `CONTRIBUTING.md` that leads outside the repository is not read: the sensor exits 2 with its
/// key, before it asks `gh` the rules (Q-12).
#[cfg(unix)]
#[test]
fn a_contributing_guide_outside_the_repository_is_refused() {
    let fixture = repo("repo-settings-outside");
    let outside = fixture.beside("outside.md");
    std::fs::write(&outside, "<!-- required-checks begin -->\n`x`\n").expect("outside");
    std::fs::remove_file(fixture.root().join("CONTRIBUTING.md")).expect("removed");
    std::os::unix::fs::symlink(&outside, fixture.root().join("CONTRIBUTING.md")).expect("a link");
    let output = sensed(&fixture);
    let _ = std::fs::remove_file(&outside);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{err}");
    assert!(
        err.trim_end().ends_with("[sense/repo-settings:file]"),
        "{err}"
    );
    assert_eq!(calls(&fixture).len(), 1, "only the repository is asked");
}

/// `nuc explain` with the ADR of the Dependabot points lists the sensor.
/// Verifies: API-repo-settings-reads-dependabot
#[test]
fn nuc_explain_lists_repo_settings_under_its_dependabot_adr() {
    let fixture = repo("repo-settings-explain");
    let output = fixture.nuc(&["explain", "API-repo-settings-reads-dependabot"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).lines().any(|line| line == "repo-settings"),
        "{}",
        stdout(&output)
    );
}
