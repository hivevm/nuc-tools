use super::*;

const R: (Version, Version) = (Version(0, 14, 5), Version(0, 15, 0));
const RUNNING: Version = Version(0, 12, 0);
const OLD: &[u8] = b"#!/usr/bin/env bash\nrun \"Shell lint\" scripts/check-shell.sh\nrun \"Hooks pin\" scripts/check-hooks.sh\n";
const TOML: &[u8] = b"minimum = \"0.12.0\"\nrules = []\n";

fn moved_with(project: &[u8], toml: Option<&[u8]>) -> Moved {
    moved(
        &Runners {
            old: OLD,
            project: Some(project),
            toml,
        },
        R,
        RUNNING,
    )
}

fn reasons(moved: &Moved) -> Vec<(&'static str, Option<usize>)> {
    moved.judgments.iter().map(|j| (j.reason, j.line)).collect()
}

/// An unchanged runner adds nothing and lists nothing.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn an_unchanged_runner_adds_nothing() {
    assert_eq!(moved_with(OLD, Some(TOML)), Moved::default());
}

/// A run line of the project's own moves as a check with its label and `bash`, after the file's
/// bytes; a blank and a comment line of its own are dropped.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn a_run_line_of_the_project_s_own_moves_into_nuc_toml() {
    let project = [
        OLD,
        b"\n# ours\nrun \"Own check\" scripts/own.sh --strict a=b\n",
    ]
    .concat();
    let moved = moved_with(&project, Some(TOML));
    assert_eq!(moved.judgments, vec![]);
    let toml = String::from_utf8(moved.toml.expect("a file")).unwrap();
    assert!(
        toml.starts_with("minimum = \"0.12.0\"\nrules = []\n\n[[check]]\n"),
        "{toml}"
    );
    assert!(
        toml.ends_with(
            "[[check]]\nlabel = \"Own check\"\nrun = [\"bash\", \"scripts/own.sh\", \"--strict\", \"a=b\"]\n"
        ),
        "{toml}"
    );
    let config = config::read(&toml, RUNNING).expect("readable");
    assert_eq!(config.checks[0].label, "Own check");
    assert_eq!(config.checks[0].program, "bash");
}

/// A line with an operator, a line of code, a run line whose label the list of v0.15.0 or
/// `nuc.toml` has, and one with a word a shell reads are unmoved, each at its line, and stand as
/// comments.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn a_line_that_cannot_move_is_unmoved_and_stands_as_a_comment() {
    let toml = [
        TOML,
        b"\n[[check]]\nlabel = \"Taken\"\nrun = [\"cargo\", \"test\"]\n",
    ]
    .concat();
    let project = [
        OLD,
        b"run \"Piped\" scripts/a.sh | tee log\nfoo() { :; }\nrun \"Taken\" scripts/b.sh\nrun \"Hooks pin\" scripts/other.sh\nrun \"Quoted\" scripts/c.sh \"$x\"\n",
    ]
    .concat();
    let moved = moved_with(&project, Some(&toml));
    assert_eq!(
        reasons(&moved),
        vec![
            (UNMOVED, Some(4)),
            (UNMOVED, Some(5)),
            (UNMOVED, Some(6)),
            (UNMOVED, Some(7)),
            (UNMOVED, Some(8)),
        ]
    );
    let text = String::from_utf8(moved.toml.unwrap()).unwrap();
    assert!(text.contains("did not move"), "{text}");
    assert!(
        text.contains("\n# run \"Piped\" scripts/a.sh | tee log\n# foo() { :; }\n"),
        "{text}"
    );
    assert!(config::read(&text, RUNNING).is_ok());
}

/// A run line of the old runner the project lacks is dropped; a runner the project removed drops
/// each.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn a_run_line_of_the_old_runner_the_project_lacks_is_dropped() {
    let project = b"#!/usr/bin/env bash\nrun \"Shell lint\" scripts/check-shell.sh\n";
    let dropped = moved_with(project, Some(TOML));
    assert_eq!(reasons(&dropped), vec![(DROPPED, None)]);
    assert!(dropped.judgments[0].message.contains("Hooks pin"));
    assert_eq!(dropped.toml, None);
    let none = moved(
        &Runners {
            old: OLD,
            project: None,
            toml: Some(TOML),
        },
        R,
        RUNNING,
    );
    assert_eq!(reasons(&none), vec![(DROPPED, None), (DROPPED, None)]);
}

/// Where nuc.toml with the check would not read, as one with a key this `nuc` does not know, the
/// line stands as a comment and is listed; without a file, a new one names the minimum that reads
/// the list of the new release.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn a_check_that_would_not_read_stands_as_a_comment() {
    let project = [OLD, b"run \"Own\" scripts/own.sh\n"].concat();
    let unknown = b"minimum = \"0.12.0\"\nrules = []\nlater = 1";
    let refused = moved_with(&project, Some(unknown));
    assert_eq!(reasons(&refused), vec![(UNMOVED, Some(4))]);
    assert_eq!(refused.raised, None);
    let text = String::from_utf8(refused.toml.unwrap()).unwrap();
    assert!(
        text.starts_with("minimum = \"0.12.0\"\nrules = []\nlater = 1\n\n# The lines"),
        "{text}"
    );
    assert!(text.ends_with("# run \"Own\" scripts/own.sh\n"), "{text}");
    let fresh = moved_with(&project, None);
    assert_eq!(fresh.judgments, vec![]);
    assert_eq!(fresh.raised, None);
    let text = String::from_utf8(fresh.toml.unwrap()).unwrap();
    assert!(text.starts_with("minimum = \"0.12.0\"\n"), "{text}");
}

/// The take-up raises `minimum` to the oldest `nuc` that reads what it wrote: the first that
/// carries the list of the new release, and the first that reads `not_gates` where the file names
/// one. It changes only the value between the quotes, raises it before the checks move, and never
/// lowers it.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn the_take_up_raises_minimum_to_the_oldest_nuc_that_reads_it_and_never_lowers_it() {
    let running = Version(0, 14, 0);
    let with = |toml: &[u8], project: &[u8]| {
        moved(
            &Runners {
                old: OLD,
                project: Some(project),
                toml: Some(toml),
            },
            R,
            running,
        )
    };
    let gates = b"minimum = \"0.11.0\" # the project's\nrules = []\nnot_gates = [\".github/workflows/release.yml\"]\n";
    let raised = with(gates, OLD);
    assert_eq!(raised.judgments, vec![]);
    assert_eq!(raised.raised, Some((Version(0, 11, 0), Version(0, 13, 0))));
    assert_eq!(
        raised.toml.as_deref(),
        Some(&b"minimum = \"0.13.0\" # the project's\nrules = []\nnot_gates = [\".github/workflows/release.yml\"]\n"[..])
    );
    // A minimum on a later line is raised where it stands.
    let later = with(b"# ours\nminimum = \"0.11.0\"\nrules = []\n", OLD);
    assert_eq!(
        later.toml.as_deref(),
        Some(&b"# ours\nminimum = \"0.12.0\"\nrules = []\n"[..])
    );
    // A minimum before the tables is raised first, so the check moves.
    let project = [OLD, b"run \"Own\" scripts/own.sh\n"].concat();
    let early = with(b"minimum = \"0.1.0\"\nrules = []\n", &project);
    assert_eq!(early.judgments, vec![]);
    assert_eq!(early.raised, Some((Version(0, 1, 0), Version(0, 12, 0))));
    let text = String::from_utf8(early.toml.unwrap()).unwrap();
    assert!(
        text.starts_with("minimum = \"0.12.0\"\nrules = []\n\n[[check]]\n"),
        "{text}"
    );
    // A minimum at the floor or past it stands.
    for minimum in ["0.13.0", "0.14.0"] {
        let toml = format!("minimum = \"{minimum}\"\nrules = []\nnot_gates = [\"a.yml\"]\n");
        let stands = with(toml.as_bytes(), OLD);
        assert_eq!(stands, Moved::default(), "{minimum}");
    }
}

/// Every comment line the take-up writes into `nuc.toml` holds at most 100 columns, and no table
/// it moved has a comment above it; a line it left keeps its own text behind `# `.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn the_take_up_writes_comments_within_the_width_and_none_above_a_table() {
    let long = format!("echo {}", "x".repeat(120));
    let project = [
        OLD,
        b"run \"Own\" scripts/own.sh\nrun \"Piped\" scripts/a.sh | tee log\n",
        long.as_bytes(),
        b"\n",
    ]
    .concat();
    let moved = moved_with(&project, Some(TOML));
    let text = String::from_utf8(moved.toml.unwrap()).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    for (n, line) in lines.iter().enumerate() {
        if *line == "[[check]]" {
            assert!(!lines[n - 1].starts_with('#'), "{text}");
        }
        if line.starts_with('#') && *line != format!("# {long}") {
            assert!(line.chars().count() <= 100, "{line}");
        }
    }
    let comments = lines.iter().filter(|line| line.starts_with('#')).count();
    assert_eq!(
        comments, 4,
        "two lines of the header and the two lines left: {text}"
    );
    assert!(
        text.ends_with(&format!(
            "# run \"Piped\" scripts/a.sh | tee log\n# {long}\n"
        )),
        "{text}"
    );
    assert_eq!(wrapped("a b"), "# a b\n");
    let word = "y".repeat(120);
    assert_eq!(
        wrapped(&format!("a {word} b")),
        format!("# a\n# {word}\n# b\n")
    );
    assert_eq!(wrapped(&word), format!("# {word}\n"));
    // A line of exactly 100 columns stands; one more column breaks it.
    let full = format!("{} b", "z".repeat(96));
    assert_eq!(wrapped(&full), format!("# {full}\n"));
    let over = format!("{} bc", "z".repeat(96));
    assert_eq!(wrapped(&over), format!("# {}\n# bc\n", "z".repeat(96)));
}

/// The cut holds where the old tree has the runner and the new one none.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn the_cut_is_a_runner_the_new_release_lacks() {
    let entry = super::super::Entry {
        kind: super::super::Kind::File,
        object: "a".to_owned(),
    };
    let with: Tree = [(RUNNER.to_owned(), entry)].into_iter().collect();
    assert!(crosses(&with, &Tree::new()));
    assert!(!crosses(&with, &with));
    assert!(!crosses(&Tree::new(), &Tree::new()));
}

/// Across the cut the plan deletes the runner the project changed, where it would keep it
/// otherwise, and the project's own script stays; the template's script it left goes.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn across_the_cut_the_plan_deletes_the_runner_and_keeps_the_project_s_scripts() {
    use super::super::{Change, Entry, Kind, plan};
    let entry = |object: &str| Entry {
        kind: Kind::File,
        object: object.to_owned(),
    };
    let old: Tree = [
        (RUNNER.to_owned(), entry("runner")),
        ("scripts/check-docs.sh".to_owned(), entry("docs")),
    ]
    .into_iter()
    .collect();
    let mut head = old.clone();
    head.insert(RUNNER.to_owned(), entry("changed"));
    head.insert("scripts/own.sh".to_owned(), entry("own"));
    let p = plan(&old, &Tree::new(), &head, R, true);
    assert_eq!(p.judgments, vec![]);
    assert_eq!(
        p.changes.into_iter().collect::<Vec<_>>(),
        vec![
            (RUNNER.to_owned(), Change::Delete),
            ("scripts/check-docs.sh".to_owned(), Change::Delete),
        ]
    );
    // Without the cut, a runner both sides changed is a judgment, as before.
    let new: Tree = [(RUNNER.to_owned(), entry("newer"))].into_iter().collect();
    let both = plan(&old, &new, &head, R, true);
    assert_eq!(both.judgments.len(), 1);
    assert_eq!(both.judgments[0].reason, super::super::BOTH);
}

/// A line of the project's own that is no UTF-8, or holds a control character, is listed but
/// stands in nuc.toml as no comment, which would break the file.
/// Verifies: API-upgrade-across-the-cut
#[test]
fn a_line_that_would_break_nuc_toml_is_listed_alone() {
    let project = [
        OLD,
        b"echo \x1b[1m\nrun \"Caf\xe9\" scripts/c.sh\necho\tok\n",
    ]
    .concat();
    let moved = moved_with(&project, Some(TOML));
    assert_eq!(
        reasons(&moved),
        vec![(UNMOVED, Some(4)), (UNMOVED, Some(5)), (UNMOVED, Some(6))]
    );
    let text = String::from_utf8(moved.toml.expect("a file")).expect("UTF-8");
    assert!(config::read(&text, RUNNING).is_ok(), "{text}");
    assert!(text.ends_with("or drop it.\n# echo\tok\n"), "{text}");
}

/// The labels of the list a take-up moves into are those of the list `nuc gate` runs on the new
/// release: a release past the one of a list is read as it.
/// Verifies: API-rules-read-list-without-scripts
#[test]
fn a_release_past_a_list_takes_the_labels_of_the_list_it_is_read_as() {
    let carried = list_labels(Version(0, 15, 0));
    assert!(!carried.is_empty());
    assert_eq!(list_labels(Version(0, 15, 1)), carried);
    assert!(list_labels(Version(0, 14, 5)).is_empty());
}
