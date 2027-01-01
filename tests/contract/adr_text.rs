//! `nuc sense adr-text` on fixture repositories: each case of the self-test of
//! `scripts/check-adr-text.sh` and each row of its fixture table, copied to `adr_text.txt`, as the
//! commit that proposed API-adr-text-holds-accepted-text held them, with the sensor's keys in place
//! of the script's; and the arguments, the exits, and `--require` the ADR decides.
//! Verifies: API-adr-text-holds-accepted-text, NUC-decisions-are-proposed-then-accepted

use std::process::Output;

use super::code;
use super::support::{CONFIG, Fixture, README, cat_id, stderr, stdout};

/// An ADR with that status, its body two lines of prose on lines 8 and 9, as the self-test wrote
/// it.
fn adr(status: &str) -> String {
    format!(
        "# X-a: A decision\n\n- **Status:** {status}\n- **Date:** 2026-01-01\n\n## Decision\n\n\
         We will do it.\nAnd so on.\n"
    )
}

/// The path of the ADR `<category>-<slug>` under `docs/adr/`.
fn path(category: &str, slug: &str) -> String {
    format!("docs/adr/{}.md", cat_id(category, slug))
}

/// The proposed, the accepted, and the template's ADR of the fixture.
fn proposed() -> String {
    path("API", "proposed")
}
fn accepted() -> String {
    path("API", "accepted")
}
fn base() -> String {
    path("NUC", "base")
}

/// A project whose main holds a proposed, an accepted, and a `NUC-` ADR, on a branch `work` off
/// main, as the self-test's `repo` builds it.
fn repo(name: &str) -> Fixture {
    let fixture = Fixture::project(name, CONFIG, README);
    fixture
        .write(&proposed(), &adr("🟡 proposed"))
        .write(&accepted(), &adr("🟢 accepted"))
        .write(&base(), &adr("🟢 accepted"));
    fixture.commit("The record");
    fixture.git(&["switch", "-q", "-c", "work"]);
    fixture
}

/// The file rewritten by `change`.
fn edit(fixture: &Fixture, path: &str, change: impl Fn(&str) -> String) {
    let file = fixture.root().join(path);
    let text = std::fs::read_to_string(&file).expect("the ADR is read");
    std::fs::write(&file, change(&text)).expect("the ADR is written");
}

/// The short hash of `rev`, as the report names a commit.
fn short(fixture: &Fixture, rev: &str) -> String {
    stdout(&fixture.git(&["rev-parse", "--short", rev]))
        .trim_end()
        .to_owned()
}

/// The sensor against main, with `--require`.
fn required(fixture: &Fixture) -> Output {
    fixture.nuc(&["sense", "adr-text", "--require", "main"])
}

/// Whether a line of the report ends in `[<key>]` and holds each subject, in that order, with no
/// ASCII letter, digit, hyphen, or underscore beside it, in its part before the key: the form of
/// the fixture table of the self-test.
fn holds(report: &str, key: &str, subjects: &[&str]) -> bool {
    let word =
        |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    report.lines().any(|line| {
        let Some(text) = line.strip_suffix(&format!("[{key}]")) else {
            return false;
        };
        let mut from = 0;
        subjects.iter().all(|subject| {
            let found = text[from..].match_indices(subject).find(|(at, _)| {
                let at = from + at;
                !word(text[..at].chars().next_back())
                    && !word(text[at + subject.len()..].chars().next())
            });
            found.is_some_and(|(at, _)| {
                from += at + subject.len();
                true
            })
        })
    })
}

/// Asserts the exit and, for a failing case, the subjects of each finding.
fn expect(name: &str, output: &Output, want: i32, findings: &[(&str, &[&str])]) {
    let report = stdout(output);
    assert_eq!(
        code(output),
        Some(want),
        "{name}: {report}{}",
        stderr(output)
    );
    for (key, subjects) in findings {
        assert!(
            holds(&report, key, subjects),
            "{name}: no {key} with {subjects:?}: {report}"
        );
    }
    if want == 0 {
        assert!(!report.contains("[sense/adr-text:"), "{name}: {report}");
    }
}

const CHANGED: &str = "sense/adr-text:changed";
const DELETED: &str = "sense/adr-text:deleted";

#[test]
fn a_line_of_an_accepted_adr_changed_is_reported_and_fails_under_require() {
    let fixture = repo("adr-text-body");
    edit(&fixture, &accepted(), |t| {
        t.replace("We will do it.", "We will do it otherwise.")
    });
    fixture.commit("Reword an accepted ADR");
    let at = format!("{}:8", accepted());
    let head = short(&fixture, "HEAD");
    expect(
        "a line of an accepted ADR changed",
        &required(&fixture),
        1,
        &[(CHANGED, &[&head, &at])],
    );
    // Without `--require`, the same report exits 0, and a failed `--require` writes nothing on the
    // standard error.
    let reported = fixture.nuc(&["sense", "adr-text", "main"]);
    assert_eq!(code(&reported), Some(0), "{}", stderr(&reported));
    assert_eq!(stdout(&reported), stdout(&required(&fixture)));
    assert_eq!(stderr(&required(&fixture)), "");
    assert!(holds(&stdout(&reported), CHANGED, &[&head, &at]));
}

#[test]
fn a_flip_of_the_status_and_date_lines_alone_passes() {
    let fixture = repo("adr-text-flip");
    edit(&fixture, &proposed(), |t| {
        t.replace("🟡 proposed", "🟢 accepted")
            .replace("2026-01-01", "2026-02-02")
    });
    fixture.commit("Accept an ADR");
    expect("a flip", &required(&fixture), 0, &[]);
    let fixture = repo("adr-text-supersede");
    edit(&fixture, &accepted(), |t| {
        t.replace(
            "🟢 accepted",
            &format!("⚪ superseded by {}", cat_id("API", "other")),
        )
        .replace("2026-01-01", "2026-03-03")
    });
    fixture.commit("Supersede an ADR");
    expect("a flip to superseded", &required(&fixture), 0, &[]);
}

#[test]
fn a_flip_to_accepted_that_rewords_the_adr_fails() {
    let fixture = repo("adr-text-flip-and-body");
    edit(&fixture, &proposed(), |t| {
        t.replace("🟡 proposed", "🟢 accepted")
            .replace("And so on.", "And so forth.")
    });
    fixture.commit("Accept an ADR and reword it");
    let at = format!("{}:9", proposed());
    expect(
        "a flip that rewords",
        &required(&fixture),
        1,
        &[(CHANGED, &[&at])],
    );
}

#[test]
fn a_normalization_a_nuc_adr_and_a_proposed_adr_pass() {
    let fixture = repo("adr-text-normalization");
    edit(&fixture, &accepted(), |t| {
        t.replace("We will do it.", "We will do it, restated.")
    });
    fixture.git(&["add", "-A"]);
    let map = format!("{0} {0}", cat_id("API", "accepted"));
    fixture.git(&[
        "commit",
        "-q",
        "-m",
        "Restate the record",
        "-m",
        "ADR map:",
        "-m",
        &map,
    ]);
    expect("a normalization's commit", &required(&fixture), 0, &[]);

    let fixture = repo("adr-text-nuc");
    edit(&fixture, &base(), |t| {
        t.replace("We will do it.", "We will do it as the template says.")
    });
    fixture.commit("Take up a template release");
    expect("a NUC- ADR", &required(&fixture), 0, &[]);

    let fixture = repo("adr-text-proposed");
    edit(&fixture, &proposed(), |t| {
        t.replace("We will do it.", "We will do it better.")
    });
    fixture.commit("Revise a proposed ADR");
    expect("a proposed ADR left proposed", &required(&fixture), 0, &[]);
}

#[test]
fn an_accepted_adr_deleted_fails() {
    let fixture = repo("adr-text-deleted");
    std::fs::remove_file(fixture.root().join(accepted())).expect("removed");
    fixture.commit("Delete an accepted ADR");
    let head = short(&fixture, "HEAD");
    expect(
        "an accepted ADR deleted",
        &required(&fixture),
        1,
        &[(DELETED, &[&head, &accepted()])],
    );
}

#[test]
fn each_commit_is_read_alone_and_a_rewording_taken_back_fails() {
    let fixture = repo("adr-text-later");
    edit(&fixture, &accepted(), |t| {
        t.replace("And so on.", "And so forth.")
    });
    fixture.commit("Reword an accepted ADR");
    edit(&fixture, &accepted(), |t| {
        t.replace("And so forth.", "And so on.")
    });
    fixture.commit("Take the rewording back");
    let at = format!("{}:9", accepted());
    let (first, second) = (short(&fixture, "HEAD~1"), short(&fixture, "HEAD"));
    expect(
        "each commit read alone",
        &required(&fixture),
        1,
        &[(CHANGED, &[&first, &at]), (CHANGED, &[&second, &at])],
    );
}

#[test]
fn a_line_that_reads_as_a_diffs_header_inside_a_hunk_is_a_line_of_the_file() {
    let fixture = repo("adr-text-rule");
    edit(&fixture, &accepted(), |t| {
        t.replace("And so on.\n", "---\n")
    });
    fixture.commit("Turn a line of an accepted ADR into a rule");
    let at = format!("{}:9", accepted());
    expect(
        "a rule inside a hunk",
        &required(&fixture),
        1,
        &[(CHANGED, &[&at])],
    );
}

#[test]
fn a_path_beyond_ascii_is_named_as_it_is() {
    let fixture = repo("adr-text-unicode");
    edit(&fixture, &accepted(), |t| {
        t.replace("We will do it.", "We will do it otherwise.")
    });
    let odd = path("API", "ä b");
    std::fs::rename(fixture.root().join(accepted()), fixture.root().join(&odd)).expect("moved");
    fixture.commit("Rename an accepted ADR beyond ASCII and reword it");
    let at = format!("{odd}:1");
    expect(
        "a path beyond ASCII",
        &required(&fixture),
        1,
        &[(CHANGED, &[&at]), (DELETED, &[&accepted()])],
    );
}

#[test]
fn a_merge_commit_is_not_read() {
    let fixture = repo("adr-text-merge");
    fixture.git(&["switch", "-q", "-c", "side"]);
    fixture.write("side.txt", "side\n");
    fixture.commit("A side commit");
    fixture.git(&["switch", "-q", "work"]);
    fixture.write("work.txt", "work\n");
    fixture.commit("A work commit");
    // The merge rewords the accepted ADR in its resolution, which no commit of its parents does.
    fixture.git(&["merge", "-q", "--no-commit", "side"]);
    edit(&fixture, &accepted(), |t| {
        t.replace("And so on.", "And so forth.")
    });
    fixture.git(&["add", "-A"]);
    fixture.git(&["commit", "-q", "-m", "Merge side"]);
    assert_eq!(
        stdout(&fixture.git(&["rev-list", "--merges", "main..HEAD"]))
            .lines()
            .count(),
        1
    );
    expect("a merge commit", &required(&fixture), 0, &[]);
}

#[test]
fn a_range_without_a_finding_exits_0_under_require() {
    let fixture = repo("adr-text-clean");
    fixture.write("src.txt", "code\n");
    fixture.commit("Some code");
    let output = required(&fixture);
    expect("a range without a finding", &output, 0, &[]);
    assert!(stdout(&output).contains("1 commit"), "{}", stdout(&output));
}

#[test]
fn no_main_to_compare_with_exits_0() {
    let fixture = Fixture::project("adr-text-no-main", CONFIG, README);
    fixture.git(&["branch", "-q", "-m", "other"]);
    for args in [
        &["sense", "adr-text"][..],
        &["sense", "adr-text", "--require"],
    ] {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(0), "{}", stderr(&output));
        assert!(
            stdout(&output).contains("nothing to compare"),
            "{}",
            stdout(&output)
        );
    }
}

#[test]
fn a_base_that_names_no_commit_a_third_argument_and_root_exit_2() {
    let fixture = repo("adr-text-arguments");
    let output = fixture.nuc(&["sense", "adr-text", "no-such-base"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output).trim_end().ends_with("[sense/adr-text:ref]"),
        "{}",
        stderr(&output)
    );
    let output = fixture.nuc(&["sense", "adr-text", "--require", "main", "nowhere"]);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(stderr(&output).trim_end().ends_with("[sense/adr-text:ref]"));
    for args in [
        &["sense", "adr-text", "main", "HEAD", "extra"][..],
        &["sense", "adr-text", "--root", "."],
        &["sense", "adr-text", "main", "--require"],
    ] {
        let output = fixture.nuc(args);
        assert_eq!(code(&output), Some(2), "{args:?}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{args:?}");
    }
}

/// A held path that is no UTF-8 cannot be handed back to git, and is not decided.
#[cfg(target_os = "linux")]
#[test]
fn a_held_path_that_is_no_utf8_is_not_decided() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = repo("adr-text-name");
    let odd = fixture
        .root()
        .join("docs/adr")
        .join(std::ffi::OsStr::from_bytes(b"API-\xff.md"));
    std::fs::write(&odd, adr("🟡 proposed")).expect("written");
    fixture.commit("An ADR whose name is no UTF-8");
    let output = required(&fixture);
    assert_eq!(code(&output), Some(2), "{}", stdout(&output));
    assert!(
        stderr(&output)
            .trim_end()
            .ends_with("[sense/adr-text:name]"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn nuc_explain_adr_text_names_the_adr() {
    let fixture = repo("adr-text-explain");
    let output = fixture.nuc(&["explain", "adr-text"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("API-adr-text-holds-accepted-text"),
        "{}",
        stdout(&output)
    );
    let output = fixture.nuc(&["explain", "API-adr-text-holds-accepted-text"]);
    assert_eq!(code(&output), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).lines().any(|line| line == "adr-text"),
        "{}",
        stdout(&output)
    );
}

/// The rows of the fixture table of the self-test, as commit 41cc757b holds them.
const TABLE: &str = include_str!("adr_text.txt");

/// The notation of the table read: a colon after two to five capital letters, not preceded by a
/// letter, a digit, or `_`, and before a letter or a digit is a hyphen.
fn hyphens(line: &str) -> String {
    let colon = regex::Regex::new(r"(^|[^A-Za-z0-9_])([A-Z]{2,5}):([A-Za-z0-9])").expect("pattern");
    colon.replace_all(line, "${1}${2}-${3}").into_owned()
}

/// Line `n` of the file replaced by the text, as the self-test's awk replaces it.
fn replace_line(fixture: &Fixture, path: &str, n: usize, text: &str) {
    edit(fixture, path, |old| {
        old.lines()
            .enumerate()
            .map(|(i, line)| if i + 1 == n { text } else { line })
            .flat_map(|line| [line, "\n"])
            .collect()
    });
}

/// The case of a row built on a fixture of its own and run: none where its result equals the
/// row's, else what differs.
fn table_case(n: usize, line: &str) -> Option<String> {
    let line = hyphens(line);
    let fields: Vec<&str> = line.splitn(4, " | ").collect();
    let [want, needle, name, tree] = fields[..] else {
        return Some(format!("row {n}: not four fields: {line}"));
    };
    let fixture = repo(&format!("adr-text-table-{n}"));
    let mut message = "A case of the table".to_owned();
    for step in tree.split("; ") {
        let mut words = step.splitn(4, ' ');
        let (op, path) = (words.next().unwrap_or_default(), words.next());
        match (op, path) {
            ("edit", Some(path)) => {
                let at = words.next().and_then(|at| at.parse().ok()).expect("a line");
                let text = words.next().unwrap_or_default().replace("\\n", "\n");
                replace_line(&fixture, path, at, &text);
            }
            ("merged", None) => {
                fixture.commit("The record before the case");
                fixture.git(&["branch", "-q", "-f", "main", "HEAD"]);
            }
            ("commit", None) => fixture.commit(&message),
            ("adr", Some(path)) => {
                fixture.write(path, &adr("🟡 proposed"));
            }
            ("rm", Some(path)) => std::fs::remove_file(fixture.root().join(path)).expect("removed"),
            ("map", None) => {
                let id = cat_id("API", "proposed");
                message = format!("{message}\n\nADR map:\n\n{id} {id}");
            }
            _ => return Some(format!("{name}: an unknown step '{step}'")),
        }
    }
    fixture.commit(&message);
    let output = required(&fixture);
    let report = stdout(&output);
    let head = short(&fixture, "HEAD");
    let mut parts = needle.split(" @ ");
    let key = match parts.next() {
        Some("adr-text/status:named") => "sense/adr-text:named",
        Some("adr-text/check:passed") => "",
        other => return Some(format!("{name}: a key the reader does not take: {other:?}")),
    };
    let subjects: Vec<String> = parts.map(|part| part.replace("<commit>", &head)).collect();
    let subjects: Vec<&str> = subjects.iter().map(String::as_str).collect();
    let agrees = match want {
        "pass" => code(&output) == Some(0) && !report.contains("[sense/adr-text:"),
        "fail" => code(&output) == Some(1) && holds(&report, key, &subjects),
        _ => false,
    };
    (!agrees).then(|| {
        format!(
            "{name}: expected {want} with {key} {subjects:?}, exit {:?}:\n{report}{}",
            code(&output),
            stderr(&output)
        )
    })
}

/// Each row of the fixture table, each on a fixture of its own, gives the row's result.
#[test]
fn each_row_of_the_fixture_table_gives_its_result() {
    let rows: Vec<(usize, &str)> = TABLE
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .enumerate()
        .collect();
    assert!(rows.len() > 40, "{} rows", rows.len());
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = rows
            .chunks(8)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .filter_map(|(n, line)| table_case(*n, line))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        runs.into_iter()
            .flat_map(|run| run.join().expect("the cases ran"))
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
