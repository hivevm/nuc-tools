//! `nuc remap` on fixture repositories: each case of `test-remap.sh` of template release v0.17.0,
//! run against the command in its own repository with its map, and the cases of the ADR besides.
//! Verifies: API-remap-moves-accepted-citations
//!
//! The identifiers in the fixtures are assembled at run time, as the self-test assembles them: a
//! literal one would be a reference that the rules docs/adr-refs and traceability/citations hold
//! against this repository. Where the self-test greps the output of a run with both streams in one
//! file, a case here reads both streams together; where it reads one stream, the case reads that
//! one.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use support::gate::gate_fixture;
use support::{Fixture, stderr, stdout};

/// The clause sign, as the self-test names it.
const S: &str = "§";

/// The word of a marker, assembled so that this file holds no marker of the fixtures.
fn v() -> String {
    format!("{}ies", "Verif")
}

/// The identifier `SEC-rule-<word>`, as the self-test's `id` prints it.
fn id(word: &str) -> String {
    format!("{}-rule-{word}", "SEC")
}

fn code(output: &Output) -> Option<i32> {
    output.status.code()
}

/// Both streams of a run, the standard output first, as the self-test's `> out 2>&1` reads them
/// where the order between them does not matter to the case.
fn both(output: &Output) -> String {
    format!("{}{}", stdout(output), stderr(output))
}

/// A repository with the self-test's ADR record of three files and its specification.
fn repo(name: &str) -> Fixture {
    let fixture = Fixture::new(&format!("remap-{name}"));
    fixture
        .write(
            &format!("docs/adr/{}.md", id("one")),
            &format!(
                "# {}: a\n\nSee [{}]({}.md).\n",
                id("one"),
                id("two"),
                id("two")
            ),
        )
        .write(
            &format!("docs/adr/{}.md", id("two")),
            &format!("# {}: b\n\nRests on G-1.\n", id("two")),
        )
        .write(
            &format!("docs/adr/{}.md", id("three")),
            &format!("# {}: c\n", id("three")),
        )
        .write(
            "docs/SPECIFICATION.md",
            "# Spec\n\n- **G-1** — one\n- **G-2** — two\n",
        );
    fixture
}

/// A directory outside the repository for the maps of a case, removed when it is dropped.
struct Outside(PathBuf);

impl Outside {
    fn new(fixture: &Fixture) -> Self {
        let dir = fixture.beside("maps");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the directory of the maps is made");
        Self(dir)
    }

    /// The map `name` of the lines, each ended by a newline, as the self-test's `printf '%s\n'`
    /// writes it.
    fn map(&self, name: &str, lines: &[&str]) -> String {
        let path = self.0.join(name);
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        fs::write(&path, text).expect("the map is written");
        path.to_str().expect("a UTF-8 path").to_owned()
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().expect("a UTF-8 path").to_owned()
    }
}

impl Drop for Outside {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read(fixture: &Fixture, path: &str) -> String {
    fs::read_to_string(fixture.root().join(path)).expect("the file reads")
}

fn bytes(fixture: &Fixture, path: &str) -> Vec<u8> {
    fs::read(fixture.root().join(path)).expect("the file reads")
}

fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|l| l == line)
}

/// An ADR moved to a new identifier: a citation, a clause, a link and its file, and a marker; then
/// a second run of the same map changes nothing and says so, and `--check` finds nothing to move.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn a_move_rewrites_citations_links_and_markers_and_a_second_run_changes_nothing() {
    let d = repo("move");
    let maps = Outside::new(&d);
    d.write(
        "README.md",
        &format!(
            "Read [{}](docs/adr/{}.md), then {} {S}3.\n",
            id("one"),
            id("one"),
            id("one")
        ),
    )
    .write(
        "src/test.sh",
        &format!("# {}: {} {}\n", v(), id("one"), id("two")),
    )
    .write(
        "notes.md",
        &format!("Not {}-x, x{}, nor _{}.\n", id("one"), id("one"), id("one")),
    );
    let map = maps.map("map-move", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc(&["remap", &map]);
    let out = both(&output);
    assert_eq!(code(&output), Some(0), "a move exits 0: {out}");
    assert!(
        read(&d, "README.md").contains(&format!(
            "Read [{}](docs/adr/{}.md), then {} {S}3.",
            id("four"),
            id("four"),
            id("four")
        )),
        "a move rewrites the identifier, its link, and a clause"
    );
    assert!(
        read(&d, "src/test.sh").contains(&format!("{}: {} {}", v(), id("four"), id("two"))),
        "a move rewrites a marker"
    );
    assert!(
        read(&d, "notes.md").contains(&format!(
            "Not {}-x, x{}, nor _{}.",
            id("one"),
            id("one"),
            id("one")
        )),
        "a longer identifier or word is left alone, on either side"
    );
    assert!(
        has_line(&out, "README.md") && has_line(&out, "src/test.sh"),
        "a move prints the files it changed: {out}"
    );
    let record = read(&d, &format!("docs/adr/{}.md", id("one")));
    assert!(
        has_line(&record, &format!("# {}: a", id("one")))
            && record.contains(&format!("[{}]({}.md)", id("two"), id("two"))),
        "a line of another category than NUC- leaves the record under docs/adr/"
    );

    let before = bytes(&d, "README.md");
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(0), "a second run exits 0");
    assert_eq!(
        bytes(&d, "README.md"),
        before,
        "a second run changes nothing"
    );
    assert_eq!(stdout(&output), "", "a second run prints no path");
    assert_eq!(
        stderr(&output),
        "remap: nothing to move\n",
        "a second run says that nothing moved"
    );
    let output = d.nuc(&["remap", "--check", &map]);
    assert_eq!(
        code(&output),
        Some(0),
        "--check after the map exits 0: {}",
        both(&output)
    );
}

/// `--check` lists what the map would move, changes nothing, and exits 1, before or after the
/// map; a second map is refused; a reference it would leave is listed beside a move.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn check_lists_the_moves_changes_nothing_and_exits_one() {
    let d = repo("check");
    let maps = Outside::new(&d);
    d.write("README.md", &format!("See {}.\n", id("one")));
    let map = maps.map("map-check", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc(&["remap", "--check", &map]);
    let out = both(&output);
    assert_eq!(
        code(&output),
        Some(1),
        "--check exits 1 when something would move: {out}"
    );
    assert!(
        out.contains(&format!("README.md:1: {} -> {}", id("one"), id("four"))),
        "--check names the reference: {out}"
    );
    assert!(
        has_line(&read(&d, "README.md"), &format!("See {}.", id("one"))),
        "--check changes nothing"
    );
    let output = d.nuc(&["remap", &map, "--check"]);
    assert!(
        code(&output) == Some(1)
            && has_line(&read(&d, "README.md"), &format!("See {}.", id("one"))),
        "--check after the map exits 1 and changes nothing: {}",
        both(&output)
    );
    let output = d.nuc(&["remap", &map, &map]);
    assert!(
        code(&output) == Some(1)
            && both(&output).contains("one map file only")
            && has_line(&read(&d, "README.md"), &format!("See {}.", id("one"))),
        "a second map exits 1 and changes nothing: {}",
        both(&output)
    );
    d.write(
        "README.md",
        &format!("See {} and {}.\n", id("seven"), id("three")),
    );
    let map = maps.map(
        "map-check",
        &[
            &format!("{} {} {}", id("seven"), id("one"), id("two")),
            &format!("{} {}", id("three"), id("four")),
        ],
    );
    let output = d.nuc(&["remap", "--check", &map]);
    let out = both(&output);
    assert!(
        code(&output) == Some(1)
            && out.contains(&format!("README.md:1: {} -> {}", id("three"), id("four")))
            && out.contains(&format!("README.md:1: {} is split into", id("seven"))),
        "--check lists what it would leave beside what it would move: {out}"
    );
}

/// A clause moved to another ADR: the citation and the file of its link move together, and the
/// other clauses of the old ADR stay.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_clause_moves_with_the_file_of_its_link_and_another_clause_stays() {
    let d = repo("clause");
    let maps = Outside::new(&d);
    d.write(
        "README.md",
        &format!(
            "[{} {S}3](docs/adr/{}.md) and {} {S}4.\n",
            id("one"),
            id("one"),
            id("one")
        ),
    );
    let map = maps.map(
        "map-clause",
        &[&format!("{}{S}3 {}{S}1", id("one"), id("five"))],
    );
    let output = d.nuc(&["remap", &map]);
    assert_eq!(
        code(&output),
        Some(0),
        "a clause map exits 0: {}",
        both(&output)
    );
    assert!(
        read(&d, "README.md").contains(&format!(
            "[{} {S}1](docs/adr/{}.md) and {} {S}4.",
            id("five"),
            id("five"),
            id("one")
        )),
        "a clause moves with the file of its link, and another clause stays: {}",
        read(&d, "README.md")
    );
}

/// A split: references are left for the hand and listed, but a marker that already names one of
/// the successors drops the old identifier.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_split_is_left_and_listed_and_a_marker_naming_a_successor_drops_the_old() {
    let d = repo("split");
    let maps = Outside::new(&d);
    d.write("README.md", &format!("See {}.\n", id("seven")))
        .write(
            "src/test.sh",
            &format!(
                "# {}: {} {}\n# {}: {}, {}\n",
                v(),
                id("seven"),
                id("one"),
                v(),
                id("two"),
                id("seven")
            ),
        );
    let map = maps.map(
        "map-split",
        &[&format!("{} {} {}", id("seven"), id("one"), id("two"))],
    );
    let output = d.nuc(&["remap", &map]);
    let out = both(&output);
    assert_eq!(code(&output), Some(2), "a split exits 2: {out}");
    assert!(
        out.contains(&format!(
            "README.md:1: {} is split into {} {}",
            id("seven"),
            id("one"),
            id("two")
        )),
        "a split lists the reference with its successors: {out}"
    );
    assert!(
        has_line(&read(&d, "README.md"), &format!("See {}.", id("seven"))),
        "a split leaves the reference"
    );
    let test = read(&d, "src/test.sh");
    assert!(
        has_line(&test, &format!("# {}: {}", v(), id("one")))
            && has_line(&test, &format!("# {}: {}", v(), id("two"))),
        "a marker that names a successor drops the old identifier: {test}"
    );
}

/// A marker that already names the successor of a move drops the old identifier too, and the old
/// one dropped first takes the separator after it.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_marker_that_already_names_the_successor_keeps_it_once() {
    let d = repo("marker");
    let maps = Outside::new(&d);
    d.write(
        "src/test.sh",
        &format!("# {}: {} {}\n", v(), id("four"), id("three")),
    );
    let map = maps.map("map-marker", &[&format!("{} {}", id("three"), id("four"))]);
    let output = d.nuc(&["remap", &map]);
    assert!(
        code(&output) == Some(0)
            && has_line(
                &read(&d, "src/test.sh"),
                &format!("# {}: {}", v(), id("four"))
            ),
        "a marker that already names the successor keeps it once: {} {}",
        both(&output),
        read(&d, "src/test.sh")
    );
    d.write(
        "src/test.sh",
        &format!("# {}: {}, {}\n", v(), id("three"), id("four")),
    );
    let output = d.nuc(&["remap", &map]);
    assert!(
        code(&output) == Some(0)
            && has_line(
                &read(&d, "src/test.sh"),
                &format!("# {}: {}", v(), id("four"))
            ),
        "an old identifier dropped first in a marker takes the separator after it: {} {}",
        both(&output),
        read(&d, "src/test.sh")
    );
}

/// A chain or a cycle among ADR identifiers is refused, with and without `--check`, and so is an
/// option the command does not read, such as the `--record` the script once had; a refused map
/// changes nothing.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_chain_a_cycle_and_an_unknown_option_are_refused() {
    let d = repo("chain");
    let maps = Outside::new(&d);
    d.write("README.md", &format!("{}\n", id("one")));
    let cases: [(&str, Vec<String>, bool); 4] = [
        (
            "a cycle of ADR identifiers",
            vec![
                format!("{} {}", id("one"), id("two")),
                format!("{} {}", id("two"), id("one")),
            ],
            true,
        ),
        (
            "a chain of ADR identifiers",
            vec![
                format!("{} {}", id("one"), id("two")),
                format!("{} {}", id("two"), id("three")),
            ],
            false,
        ),
        (
            "a successor whose clause is mapped",
            vec![
                format!("{} {}", id("one"), id("two")),
                format!("{}{S}2 {}{S}1", id("two"), id("three")),
            ],
            true,
        ),
        (
            "a clause whose successor's identifier is mapped",
            vec![
                format!("{}{S}3 {}{S}1", id("one"), id("two")),
                format!("{} {}", id("two"), id("three")),
            ],
            true,
        ),
    ];
    for (name, lines, names) in &cases {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let map = maps.map("map-chain", &lines);
        for check in [false, true] {
            let args: Vec<&str> = if check {
                vec!["remap", "--check", &map]
            } else {
                vec!["remap", &map]
            };
            let output = d.nuc(&args);
            let out = both(&output);
            assert_eq!(
                code(&output),
                Some(1),
                "{name} exits 1 (--check {check}): {out}"
            );
            assert!(!names || out.contains("never used twice"), "{name}: {out}");
            assert_eq!(
                stdout(&output),
                "",
                "{name}: nothing on the standard output"
            );
        }
    }
    assert!(
        has_line(&read(&d, "README.md"), &id("one")),
        "a refused map changes nothing"
    );
    let map = maps.map("map-record", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc(&["remap", "--record", &map]);
    assert!(
        code(&output) == Some(1)
            && both(&output).contains("remap: unknown argument '--record'")
            && has_line(&read(&d, "README.md"), &id("one")),
        "an option it does not read exits 1 and changes nothing: {}",
        both(&output)
    );
}

/// Under `--check`, exit 1 is both a refusal and a move; what the command prints tells them
/// apart. A refusal prints nothing on stdout and only `remap: ` lines on stderr, and changes
/// nothing. A move prints `file:line: OLD -> NEW` on stdout, and a reference left follows the line
/// `remap: references left to rewrite by hand:` on stderr, though the exit says only the move.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn under_check_a_refusal_and_a_move_are_told_apart_by_what_is_printed() {
    let d = repo("apart");
    let maps = Outside::new(&d);
    d.write(
        "README.md",
        &format!("See {} and {}.\n", id("one"), id("two")),
    );
    let ok = maps.map("map-ok", &[&format!("{} {}", id("one"), id("four"))]);
    let bad = maps.map("map-bad", &["not a map line"]);
    let missing = maps.path("no-such-map");
    let nogit = maps.0.join("nogit");
    fs::create_dir_all(&nogit).expect("the directory outside git is made");
    let before = read(&d, "README.md");
    let refused = |name: &str, dir: &Path, args: &[&str]| {
        let output = support::cleared(&mut std::process::Command::new(support::NUC))
            .current_dir(dir)
            .arg("remap")
            .arg("--check")
            .args(args)
            .output()
            .expect("nuc runs");
        let err = stderr(&output);
        assert!(
            code(&output) == Some(1)
                && stdout(&output).is_empty()
                && !err.is_empty()
                && err.lines().all(|line| line.starts_with("remap: "))
                && read(&d, "README.md") == before,
            "{name}: exit 1, nothing on stdout, only 'remap: ' on stderr, nothing changed: {:?} {} {err}",
            code(&output),
            stdout(&output)
        );
    };
    refused("an unknown option", d.root(), &["--record", &ok]);
    refused("a second map", d.root(), &[&ok, &ok]);
    refused("no map file", d.root(), &[&missing]);
    refused("no map named", d.root(), &[]);
    refused("an invalid map", d.root(), &[&bad]);
    refused("no git repository", &nogit, &[&ok]);
    let map = maps.map(
        "map-both",
        &[
            &format!("{} {}", id("one"), id("four")),
            &format!("{} -", id("two")),
        ],
    );
    let output = d.nuc(&["remap", "--check", &map]);
    assert!(
        code(&output) == Some(1)
            && stdout(&output).contains(&format!("README.md:1: {} -> {}", id("one"), id("four"))),
        "a move and a reference left under --check exit 1, the move on stdout: {}",
        both(&output)
    );
    let err = stderr(&output);
    let mut lines = err.lines();
    assert_eq!(
        lines.next(),
        Some("remap: references left to rewrite by hand:"),
        "{err}"
    );
    assert!(
        lines.any(|line| line.contains(&id("two"))),
        "a reference left is listed on stderr after its heading, though the exit says the move: {err}"
    );
}

/// A swap of two criteria: in Markdown, on a marker line, and in an ADR; never in the
/// specification and never on another line of a file that is not Markdown.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_criteria_swap_moves_them_in_markdown_markers_and_adrs_only() {
    let d = repo("criteria");
    let maps = Outside::new(&d);
    d.write("README.md", "G-1 before G-2, not XG-1.\n").write(
        "src/test.sh",
        &format!("# {}: G-1 G-2\nlabel = \"G-1\"\n", v()),
    );
    let map = maps.map("map-criteria", &["G-1 G-2", "G-2 G-1"]);
    let output = d.nuc(&["remap", &map]);
    assert_eq!(
        code(&output),
        Some(0),
        "a criteria swap exits 0: {}",
        both(&output)
    );
    assert!(
        read(&d, "README.md").contains("G-2 before G-1, not XG-1."),
        "a criteria swap moves them in Markdown, and leaves a longer word alone"
    );
    let test = read(&d, "src/test.sh");
    assert!(
        test.contains(&format!("{}: G-2 G-1", v())),
        "a criteria swap moves a marker's identifiers"
    );
    assert!(
        test.contains("label = \"G-1\""),
        "a criterion on a line without a marker stays outside Markdown"
    );
    assert!(
        read(&d, &format!("docs/adr/{}.md", id("two"))).contains("Rests on G-2."),
        "a criterion cited in an ADR moves"
    );
    assert!(
        read(&d, "docs/SPECIFICATION.md").contains("- **G-1** — one"),
        "the specification is left as it was"
    );
}

/// An ADR with no successor: its references stay and are listed, a link's among them, and the
/// rest still moves.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_reference_to_an_adr_without_successor_is_listed_and_the_rest_moves() {
    let d = repo("noheir");
    let maps = Outside::new(&d);
    d.write("README.md", &format!("{}, {}.\n", id("one"), id("three")))
        .write(
            "index.md",
            &format!("See [{}]({}.md).\n", id("three"), id("three")),
        );
    let map = maps.map(
        "map-noheir",
        &[
            &format!("{} {}", id("one"), id("four")),
            &format!("{} -", id("three")),
        ],
    );
    let output = d.nuc(&["remap", &map]);
    let out = both(&output);
    assert_eq!(
        code(&output),
        Some(2),
        "a reference to an ADR with no successor exits 2: {out}"
    );
    assert!(
        out.contains(&format!("README.md:1: {} has no successor", id("three"))),
        "a reference to an ADR with no successor is listed: {out}"
    );
    assert!(
        read(&d, "README.md").contains(&format!("{}, {}.", id("four"), id("three"))),
        "the other references still move"
    );
    assert!(
        out.contains(&format!("index.md:1: {} has no successor", id("three"))),
        "a link to an ADR with no successor is listed: {out}"
    );
}

/// A file git ignores is left alone.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn an_ignored_file_is_left_alone() {
    let d = repo("ignored");
    let maps = Outside::new(&d);
    d.write(".gitignore", "notes.md\n")
        .write("notes.md", &format!("{}\n", id("one")));
    let map = maps.map("map-ignored", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc(&["remap", &map]);
    assert!(
        code(&output) == Some(0) && has_line(&read(&d, "notes.md"), &id("one")),
        "an ignored file is left alone: {}",
        both(&output)
    );
}

/// A hook the hooks' blob list pins is another repository's file and is left alone; a hook it
/// does not pin moves like any other file.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_pinned_hook_is_left_alone_and_an_unpinned_one_moves() {
    let d = repo("pinned");
    let maps = Outside::new(&d);
    d.write(
        ".githooks/pre-push",
        &format!("#!/bin/sh\n# {} {S}1\n", id("one")),
    )
    .write(".githooks/own", &format!("#!/bin/sh\n# {}\n", id("one")))
    .write(
        ".githooks/nuc.blobs",
        &format!("release v1.0.0\n{} pre-push\n", "0".repeat(40)),
    );
    let map = maps.map("map-pinned", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc(&["remap", &map]);
    assert!(
        code(&output) == Some(0)
            && has_line(
                &read(&d, ".githooks/pre-push"),
                &format!("# {} {S}1", id("one"))
            ),
        "a pinned hook is left alone: {}",
        both(&output)
    );
    assert!(
        has_line(&read(&d, ".githooks/own"), &format!("# {}", id("four"))),
        "a hook the blob list does not pin moves"
    );
}

/// A release's map, applied from where the tree ships it: a whole ADR moves, a split is left for
/// the hand, and the map file itself, which names both, stays as it was.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_map_shipped_in_the_tree_applies_and_stays_as_it_was() {
    let d = repo("shipped");
    let shipped = ".agents/skills/normalize/map-release.txt";
    d.write(
        shipped,
        &format!(
            "{} {}\n{} {} {}\n",
            id("three"),
            id("four"),
            id("seven"),
            id("one"),
            id("two")
        ),
    )
    .write(
        "README.md",
        &format!("See {} and {}.\n", id("three"), id("seven")),
    );
    let before = bytes(&d, shipped);
    let output = d.nuc(&["remap", shipped]);
    assert_eq!(
        code(&output),
        Some(2),
        "a release's map exits 2 on a split: {}",
        both(&output)
    );
    assert!(
        has_line(
            &read(&d, "README.md"),
            &format!("See {} and {}.", id("four"), id("seven"))
        ),
        "a release's map moves a whole ADR and leaves a split"
    );
    assert_eq!(
        bytes(&d, shipped),
        before,
        "a release's map leaves its own file as it was"
    );
}

/// A file the map does not change keeps its bytes, a binary one and one without a final newline
/// among them, and a file it changes keeps a missing final newline. Stderr holds the closing line
/// alone.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn files_keep_their_bytes_and_a_missing_final_newline() {
    let d = repo("bytes");
    let maps = Outside::new(&d);
    fs::write(d.root().join("seed.bin"), [1u8, 2, 255]).expect("written");
    d.write("drawing.txt", "no final newline")
        .write("open.md", &format!("see {}", id("one")));
    let map = maps.map("map-bytes", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc(&["remap", &map]);
    assert_eq!(
        code(&output),
        Some(0),
        "a map over files without a final newline exits 0"
    );
    assert_eq!(
        bytes(&d, "seed.bin"),
        [1u8, 2, 255],
        "a binary file the map does not change keeps its bytes"
    );
    assert_eq!(
        read(&d, "drawing.txt"),
        "no final newline",
        "a text file the map does not change keeps its bytes"
    );
    assert_eq!(
        stdout(&output),
        "open.md\n",
        "only the file the map changes is printed"
    );
    assert_eq!(stderr(&output), "remap: moved 1 citation in 1 file\n");
    assert_eq!(
        read(&d, "open.md"),
        format!("see {}", id("four")),
        "a changed file keeps a missing final newline"
    );
}

/// An invalid map changes nothing, each kind of bad line refused with exit 1.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn an_invalid_map_exits_one_and_changes_nothing() {
    let d = repo("invalid");
    let maps = Outside::new(&d);
    d.write("README.md", &format!("{}\n", id("one")));
    let cases: [(&str, Vec<String>, &str); 8] = [
        (
            "a criterion mapped across kinds",
            vec![format!("{} {}", id("one"), id("four")), "G-1 Q-1".into()],
            "",
        ),
        (
            "an ADR mapped twice",
            vec![
                format!("{} {}", id("one"), id("four")),
                format!("{} {}", id("one"), id("five")),
            ],
            "mapped twice",
        ),
        ("a line without NEW", vec![id("one")], ""),
        (
            "an empty map",
            vec!["# only a comment".into()],
            "the map is empty",
        ),
        (
            "a clause mapped to two",
            vec![format!(
                "{}{S}3 {}{S}1 {}{S}1",
                id("one"),
                id("two"),
                id("three")
            )],
            "only a clause maps to, and alone",
        ),
        (
            "a clause mapped to two identifiers",
            vec![format!("{}{S}3 {} {}", id("one"), id("two"), id("three"))],
            "a clause maps to one clause",
        ),
        (
            "an identifier mapped to a clause",
            vec![format!("{} {}{S}1", id("one"), id("two"))],
            "only a clause maps to",
        ),
        (
            "a numbered ADR file in a map",
            vec![format!("0001-alpha.md {}", id("four"))],
            "is no identifier",
        ),
    ];
    for (name, lines, says) in &cases {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let map = maps.map("map-invalid", &lines);
        let output = d.nuc(&["remap", &map]);
        let out = both(&output);
        assert!(
            code(&output) == Some(1) && out.contains(says),
            "{name} exits 1: {out}"
        );
        assert!(
            has_line(&read(&d, "README.md"), &id("one")),
            "{name}: an invalid map changes nothing"
        );
    }
}

/// Outside a repository the command refuses, with exit 1 and its line.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn outside_a_repository_the_command_refuses() {
    let d = repo("bare");
    let maps = Outside::new(&d);
    let map = maps.map("map-bare", &[&format!("{} {}", id("one"), id("four"))]);
    let bare = maps.0.join("bare");
    fs::create_dir_all(&bare).expect("the directory is made");
    let output = support::cleared(&mut std::process::Command::new(support::NUC))
        .current_dir(&bare)
        .args(["remap", &map])
        .output()
        .expect("nuc runs");
    assert_eq!(
        code(&output),
        Some(1),
        "outside a repository the command exits 1"
    );
    assert_eq!(stderr(&output), "remap: not inside a git repository\n");
    assert_eq!(stdout(&output), "");
}

/// Under `docs/adr/` a line of another category than `NUC-` moves no ADR identifier or clause, but
/// a criterion moves; in `docs/SPECIFICATION.md` no criterion moves, but an identifier does.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn the_record_keeps_its_identifiers_and_the_specification_its_criteria() {
    let d = repo("record");
    let maps = Outside::new(&d);
    let record = format!("docs/adr/{}.md", id("three"));
    d.write(
        &record,
        &format!(
            "# {}: c\n\nAfter {} {S}2, on G-1.\n",
            id("three"),
            id("one")
        ),
    )
    .write(
        "docs/SPECIFICATION.md",
        &format!("# Spec\n\n- **G-1** — one, by {}\n", id("one")),
    );
    let map = maps.map(
        "map-record",
        &[&format!("{} {}", id("one"), id("four")), "G-1 G-2"],
    );
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(
        read(&d, &record),
        format!(
            "# {}: c\n\nAfter {} {S}2, on G-2.\n",
            id("three"),
            id("one")
        )
    );
    assert_eq!(
        read(&d, "docs/SPECIFICATION.md"),
        format!("# Spec\n\n- **G-1** — one, by {}\n", id("four"))
    );
}

/// A symbolic link, a file with a NUL byte, and the map file in the tree stay as they were; the
/// file a link names outside the repository is not written through it.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_link_a_file_with_a_nul_byte_and_the_map_stay() {
    let d = repo("skipped");
    let maps = Outside::new(&d);
    let outside = maps.0.join("outside.md");
    fs::write(&outside, format!("{}\n", id("one"))).expect("written");
    let mut nul = format!("{}\n", id("one")).into_bytes();
    nul.push(0);
    fs::write(d.root().join("nul.txt"), &nul).expect("written");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, d.root().join("link.md")).expect("the link is made");
    d.write("src/map.txt", &format!("{} {}\n", id("one"), id("four")))
        .write("README.md", &format!("{}\n", id("one")));
    // Run below the top: the map's relative path is read from the working directory.
    let output = d.nuc_in("src", &["remap", "map.txt"]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(stdout(&output), "README.md\n");
    assert_eq!(read(&d, "README.md"), format!("{}\n", id("four")));
    assert_eq!(bytes(&d, "nul.txt"), nul, "a file with a NUL byte stays");
    assert_eq!(
        read(&d, "src/map.txt"),
        format!("{} {}\n", id("one"), id("four")),
        "the map stays"
    );
    assert_eq!(
        fs::read_to_string(&outside).expect("reads"),
        format!("{}\n", id("one")),
        "the file a link names stays"
    );
    #[cfg(unix)]
    assert!(
        fs::symlink_metadata(d.root().join("link.md"))
            .expect("the link stays")
            .file_type()
            .is_symlink()
    );
}

/// An empty map is refused with exit 1 and its `remap: ` line, and an invalid one prints one
/// `remap: ` line per bad line.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn an_empty_map_and_each_bad_line_are_refused_by_their_lines() {
    let d = repo("lines");
    let maps = Outside::new(&d);
    let map = maps.map("map-empty", &["", "# a comment", "   "]);
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(1));
    assert_eq!(stderr(&output), "remap: the map is empty\n");
    let map = maps.map(
        "map-bad",
        &[
            &id("one"),
            &format!("{} {}", id("two"), id("four")),
            "G-1 Q-2",
            "# fine",
            "bad words",
        ],
    );
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(1));
    assert_eq!(
        stderr(&output),
        "remap: map line 1: expected 'OLD NEW'\n\
         remap: map line 3: 'Q-2' is no single 'G-n' and no '-'\n\
         remap: map line 5: 'bad' is no identifier, clause, or criterion\n"
    );
    assert_eq!(stdout(&output), "");
}

/// A tree whose `nuc.toml` cannot be read is remapped as any other: the command reads none; and
/// `--repo` names the repository while the map's path is read from the working directory.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn an_unreadable_nuc_toml_is_remapped_and_repo_names_the_repository() {
    let d = repo("toml");
    let maps = Outside::new(&d);
    d.write("nuc.toml", &format!("minimum = [\n# {}\n", id("one")))
        .write("README.md", &format!("{}\n", id("one")));
    fs::write(
        maps.0.join("map"),
        format!("{} {}\n", id("one"), id("four")),
    )
    .expect("written");
    let output = support::cleared(&mut std::process::Command::new(support::NUC))
        .current_dir(&maps.0)
        .args(["remap", "map", "--repo"])
        .arg(d.root())
        .output()
        .expect("nuc runs");
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(stdout(&output), "README.md\nnuc.toml\n");
    assert_eq!(
        read(&d, "nuc.toml"),
        format!("minimum = [\n# {}\n", id("four"))
    );
}

/// `--check` names an old identifier it would drop beside its successor.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn check_names_an_identifier_it_would_drop() {
    let d = repo("dropped");
    let maps = Outside::new(&d);
    d.write(
        "src/test.sh",
        &format!("# {}: {} {}\n", v(), id("four"), id("three")),
    );
    let map = maps.map("map-dropped", &[&format!("{} {}", id("three"), id("four"))]);
    let output = d.nuc(&["remap", "--check", &map]);
    assert_eq!(code(&output), Some(1), "{}", both(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "src/test.sh:1: {} -> (dropped, its successor is named)\n",
            id("three")
        )
    );
    assert_eq!(
        read(&d, "src/test.sh"),
        format!("# {}: {} {}\n", v(), id("four"), id("three"))
    );
}

/// `nuc gate` does not run `nuc remap`: no line of the list it prints names it.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn gate_does_not_run_remap() {
    let fixture = gate_fixture("remap-gate", "");
    let output = fixture.nuc(&["gate", "--verbose"]);
    let out = both(&output);
    assert_eq!(code(&output), Some(0), "{out}");
    assert!(!out.contains("remap"), "{out}");
}

/// A refusal of the map prints the bytes of its line as the script prints them, a byte no
/// character encodes among them.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_bad_line_of_the_map_is_printed_as_its_bytes() {
    let d = repo("raw");
    let maps = Outside::new(&d);
    let map = maps.path("map-raw");
    let mut line = format!("{} caf", id("one")).into_bytes();
    line.extend_from_slice(b"\xe9\n");
    fs::write(&map, &line).expect("the map is written");
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(1));
    assert_eq!(
        output.stderr,
        b"remap: map line 1: 'caf\xe9' is no identifier and no '-'\n".to_vec()
    );
}

/// Whether the file at `path`, its mode just taken away, still opens: under root it does, and a
/// case that needs a file it cannot open has nothing to assert.
#[cfg(unix)]
fn opens_all_the_same(path: &Path, write: bool) -> bool {
    fs::OpenOptions::new()
        .read(!write)
        .write(write)
        .open(path)
        .is_ok()
}

/// Sets the mode of the file at `path`.
#[cfg(unix)]
fn mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("the mode is set");
}

/// A file it cannot write refuses with exit 1 and its line; the file written before it stays
/// written, and nothing stands on stdout, as for every refusal.
/// Verifies: API-remap-moves-accepted-citations
#[cfg(unix)]
#[test]
fn a_file_it_cannot_write_refuses_and_prints_nothing_on_stdout() {
    let d = repo("unwritable");
    let maps = Outside::new(&d);
    d.write("a.md", &format!("{}\n", id("one")))
        .write("z.md", &format!("{}\n", id("one")));
    let locked = d.root().join("z.md");
    mode(&locked, 0o444);
    if opens_all_the_same(&locked, true) {
        return;
    }
    let map = maps.map(
        "map-unwritable",
        &[&format!("{} {}", id("one"), id("four"))],
    );
    let output = d.nuc(&["remap", &map]);
    mode(&locked, 0o644);
    assert_eq!(code(&output), Some(1), "{}", both(&output));
    assert_eq!(stdout(&output), "", "a refusal prints nothing on stdout");
    assert!(
        stderr(&output).starts_with("remap: ") && stderr(&output).contains("z.md: unwritable — "),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        read(&d, "a.md"),
        format!("{}\n", id("four")),
        "written before"
    );
    assert_eq!(read(&d, "z.md"), format!("{}\n", id("one")));
}

/// A listed file, a blob list of the hooks, or a map it cannot read refuses with exit 1 and the
/// line that names it, before any file is written; the script skips the first two and reads the
/// map as empty.
/// Verifies: API-remap-moves-accepted-citations
#[cfg(unix)]
#[test]
fn a_file_a_blob_list_or_a_map_it_cannot_read_refuses() {
    let d = repo("unreadable");
    let maps = Outside::new(&d);
    d.write("a.md", "a\n")
        .write("b.md", &format!("{}\n", id("one")))
        .write(".githooks/nuc.blobs", "");
    let map = maps.map(
        "map-unreadable",
        &[&format!("{} {}", id("one"), id("four"))],
    );
    for (path, name) in [
        (d.root().join("a.md"), "a.md"),
        (d.root().join(".githooks/nuc.blobs"), "nuc.blobs"),
        (PathBuf::from(&map), "map-unreadable"),
    ] {
        mode(&path, 0o000);
        if opens_all_the_same(&path, false) {
            mode(&path, 0o644);
            return;
        }
        let output = d.nuc(&["remap", &map]);
        mode(&path, 0o644);
        assert_eq!(code(&output), Some(1), "{name}: {}", both(&output));
        assert_eq!(stdout(&output), "", "{name}");
        let err = stderr(&output);
        assert!(
            err.starts_with("remap: ")
                && err.contains(&format!("{name}: unreadable — "))
                && !err.contains("the map is empty"),
            "{name}: {err}"
        );
        assert_eq!(read(&d, "b.md"), format!("{}\n", id("one")), "{name}");
    }
}

/// A listed path below a directory that is now a symbolic link out of the repository refuses with
/// exit 1, and the file it leads to stays; the script rewrites that file.
/// Verifies: API-remap-moves-accepted-citations
#[cfg(unix)]
#[test]
fn a_path_out_through_a_linked_directory_refuses() {
    let d = repo("linked-dir");
    let maps = Outside::new(&d);
    d.write("d/f.md", &format!("{}\n", id("one")));
    d.git(&["add", "d/f.md"]);
    fs::remove_dir_all(d.root().join("d")).expect("the directory goes");
    let ext = maps.0.join("ext");
    fs::create_dir_all(&ext).expect("the directory is made");
    fs::write(ext.join("f.md"), format!("{}\n", id("one"))).expect("written");
    std::os::unix::fs::symlink(&ext, d.root().join("d")).expect("the link is made");
    let map = maps.map("map-linked", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(1), "{}", both(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("resolves outside the repository — not decided"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        fs::read_to_string(ext.join("f.md")).expect("reads"),
        format!("{}\n", id("one")),
        "the file outside stays"
    );
}

/// A file whose first NUL byte stands past grep's first buffer is skipped all the same, as every
/// file with a NUL byte is. The NUL stands past 128 KiB, beyond the first buffer of the greps in
/// use, so the script's `grep -Iq .` reads the file as text where a grep is at hand.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_nul_byte_past_the_first_buffer_skips_the_file() {
    let d = repo("late-nul");
    let maps = Outside::new(&d);
    let mut late = format!("{}\n", id("one")).into_bytes();
    late.extend(std::iter::repeat_n(b'x', 256 * 1024));
    late.push(0);
    fs::write(d.root().join("late.txt"), &late).expect("written");
    if let Ok(grep) = std::process::Command::new("grep")
        .args(["-Iq", "."])
        .arg(d.root().join("late.txt"))
        .output()
    {
        assert_eq!(
            grep.status.code(),
            Some(0),
            "the script's grep reads the file as text"
        );
    }
    d.write("README.md", &format!("{}\n", id("one")));
    let map = maps.map("map-late", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(stdout(&output), "README.md\n");
    assert_eq!(bytes(&d, "late.txt"), late, "the file stays");
}

/// The files changed are printed in the order of their bytes, as `LC_ALL=C` sorts them, whatever
/// the locale.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn the_output_is_in_the_order_of_bytes() {
    let d = repo("order");
    let maps = Outside::new(&d);
    // No two names differ by case alone, since the file systems of Windows and macOS fold it.
    for name in ["zed.md", "a_b.md", "_x.md", "Yak.md", "a-b.md", "README.md"] {
        d.write(name, &format!("{}\n", id("one")));
    }
    let map = maps.map("map-order", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc_with(&[("LC_ALL", "en_US.UTF-8")], &["remap", &map]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(
        stdout(&output),
        "README.md\nYak.md\n_x.md\na-b.md\na_b.md\nzed.md\n"
    );
}

/// The identifier `NUC-rule-<word>` of the template's base, assembled as [`id`] assembles its own.
fn base(word: &str) -> String {
    format!("{}-rule-{word}", "NUC")
}

/// A project ADR of the fixtures with its status, citing the old base ADR by a clause and its
/// link, and by another clause, on its fifth line.
fn status_adr(word: &str, status: &str) -> String {
    format!(
        "# {}: o\n\n- **Status:** {status}\n\nRests on [{} {S}4]({}.md), and on {} {S}2.\n",
        id(word),
        base("old"),
        base("old"),
        base("old")
    )
}

/// The row of the index for the project ADR, its *Applies to* citing the old base ADR.
fn row(word: &str, status: &str) -> String {
    format!(
        "| [{}]({}.md) | t | after {} {S}2 | {status} |\n",
        id(word),
        id(word),
        base("old")
    )
}

/// The index of [`moved_base`]: a line of prose, the row of the base ADR, and a row of each
/// project ADR.
fn index() -> String {
    format!(
        "The base: {}.\n\n| [{}]({}.md) |\n{}{}{}{}{}",
        base("old"),
        base("old"),
        base("old"),
        row("own", "🟢 accepted"),
        row("also", "🟢 accepted"),
        row("prop", "🟡 proposed"),
        row("sup", "⚪ superseded"),
        row("rej", "🔴 rejected"),
    )
}

/// A derived tree whose base moved: the base ADR of the successor and the base's blob list, two
/// accepted project ADRs that each cite the old base ADR by a clause, its link, and a clause line
/// of the map, a proposed, a superseded, and a rejected one that cite it alike, the template, and
/// the index.
fn moved_base(name: &str) -> Fixture {
    let d = repo(name);
    d.write(
        &format!("docs/adr/{}.md", base("new")),
        &format!("# {}: n\n\nOnce {} {S}4.\n", base("new"), base("old")),
    )
    .write(
        "docs/adr/NUC.blobs",
        &format!("{}.md 0123\n{}.md 4567\n", base("new"), base("old")),
    )
    .write(
        &format!("docs/adr/{}.md", id("own")),
        &status_adr("own", "🟢 accepted"),
    )
    .write(
        &format!("docs/adr/{}.md", id("also")),
        &status_adr("also", "🟢 accepted"),
    )
    .write(
        &format!("docs/adr/{}.md", id("prop")),
        &status_adr("prop", "🟡 proposed"),
    )
    .write(
        &format!("docs/adr/{}.md", id("sup")),
        &status_adr("sup", &format!("⚪ superseded by {}", id("own"))),
    )
    .write(
        &format!("docs/adr/{}.md", id("rej")),
        &status_adr("rej", "🔴 rejected"),
    )
    .write(
        "docs/adr/template.md",
        &format!("Cite as [{} {S}4]({}.md).\n", base("old"), base("old")),
    )
    .write("docs/adr/README.md", &index());
    d
}

/// The files under `docs/adr/` that a `NUC-` line leaves byte for byte: the base, each project ADR
/// not accepted, and the template.
fn kept(d: &Fixture) -> Vec<(String, Vec<u8>)> {
    [
        format!("docs/adr/{}.md", base("new")),
        "docs/adr/NUC.blobs".to_owned(),
        format!("docs/adr/{}.md", id("prop")),
        format!("docs/adr/{}.md", id("sup")),
        format!("docs/adr/{}.md", id("rej")),
        "docs/adr/template.md".to_owned(),
    ]
    .into_iter()
    .map(|path| {
        let before = bytes(d, &path);
        (path, before)
    })
    .collect()
}

/// A map line `NUC-<old> NUC-<new>` moves a citation in an accepted project ADR under
/// `docs/adr/`, the file of its link, and a clause line of the map, and `--check` prints the line
/// it would move there. It moves the index row of each accepted ADR. The base, a proposed, a
/// superseded, and a rejected ADR, their rows, the rest of the index, and the template stay byte
/// for byte.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_base_line_moves_a_citation_only_in_an_accepted_adr_and_its_row() {
    let d = moved_base("base-moves");
    let maps = Outside::new(&d);
    let own = format!("docs/adr/{}.md", id("own"));
    let kept = kept(&d);
    let map = maps.map(
        "map-base",
        &[
            &format!("{} {}", base("old"), base("new")),
            &format!("{}{S}2 {}{S}3", base("old"), base("new")),
        ],
    );
    let output = d.nuc(&["remap", "--check", &map]);
    let out = stdout(&output);
    assert_eq!(
        code(&output),
        Some(1),
        "--check finds a move: {}",
        both(&output)
    );
    assert!(
        has_line(
            &out,
            &format!("{own}:5: {} {S}2 -> {} {S}3", base("old"), base("new"))
        ),
        "--check prints the move in the accepted ADR: {out}"
    );
    for (path, _) in &kept {
        assert!(
            !out.contains(&format!("{path}:")),
            "--check prints no move in {path}: {out}"
        );
    }
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(
        read(&d, &own),
        format!(
            "# {}: o\n\n- **Status:** 🟢 accepted\n\nRests on [{} {S}4]({}.md), and on {} {S}3.\n",
            id("own"),
            base("new"),
            base("new"),
            base("new")
        ),
        "the citation, the file of its link, and the clause line move"
    );
    let moved_row = |word: &str| {
        format!(
            "| [{}]({}.md) | t | after {} {S}3 | 🟢 accepted |\n",
            id(word),
            id(word),
            base("new")
        )
    };
    assert_eq!(
        read(&d, "docs/adr/README.md"),
        index()
            .replace(&row("own", "🟢 accepted"), &moved_row("own"))
            .replace(&row("also", "🟢 accepted"), &moved_row("also")),
        "the row of each accepted ADR moves, the rest of the index stays"
    );
    assert_eq!(
        read(&d, &format!("docs/adr/{}.md", id("also"))),
        status_adr("also", "🟢 accepted")
            .replace(&base("old"), &base("new"))
            .replace(
                &format!("{} {S}2", base("new")),
                &format!("{} {S}3", base("new"))
            ),
        "the second accepted ADR moves too"
    );
    for (path, before) in &kept {
        assert_eq!(&bytes(&d, path), before, "{path} stays byte for byte");
    }
    assert!(
        read(&d, &format!("docs/adr/{}.md", id("one"))).contains(&format!(
            "See [{}]({}.md).",
            id("two"),
            id("two")
        )),
        "the rest of the record stays"
    );
}

/// A map line of a criterion leaves a base file byte for byte, and moves the criterion in another
/// file under `docs/adr/`, a proposed ADR and the template among them.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_criterion_moves_under_docs_adr_but_not_in_the_base() {
    let d = moved_base("base-criterion");
    let maps = Outside::new(&d);
    let base_adr = format!("docs/adr/{}.md", base("new"));
    let prop = format!("docs/adr/{}.md", id("prop"));
    d.write(&base_adr, &format!("# {}: n\n\nServes G-1.\n", base("new")))
        .write("docs/adr/NUC.blobs", "G-1 0123\n")
        .write(&prop, &format!("# {}: p\n\nServes G-1.\n", id("prop")))
        .write("docs/adr/template.md", "Serves G-1.\n");
    let base_before = bytes(&d, &base_adr);
    let blobs_before = bytes(&d, "docs/adr/NUC.blobs");
    let map = maps.map("map-criterion", &["G-1 G-2"]);
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(
        bytes(&d, &base_adr),
        base_before,
        "a base ADR keeps its criterion"
    );
    assert_eq!(
        bytes(&d, "docs/adr/NUC.blobs"),
        blobs_before,
        "the base's blob list keeps its criterion"
    );
    assert!(
        read(&d, &prop).contains("Serves G-2."),
        "a criterion in a proposed ADR moves"
    );
    assert_eq!(
        read(&d, "docs/adr/template.md"),
        "Serves G-2.\n",
        "a criterion in the template moves"
    );
}

/// A map line `NUC-<old> <new>` whose new file the tree lacks moves nothing, under `docs/adr/`
/// and outside it. Each citation is listed as left where the line would otherwise move: outside
/// `docs/adr/`, and in an accepted project ADR and its row of the index. The run exits 2.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn a_base_line_without_the_new_file_moves_nothing_under_docs_adr() {
    let d = moved_base("base-lacks");
    let maps = Outside::new(&d);
    d.write("README.md", &format!("See {}.\n", base("old")));
    let own = format!("docs/adr/{}.md", id("own"));
    let own_before = bytes(&d, &own);
    let index_before = bytes(&d, "docs/adr/README.md");
    let kept = kept(&d);
    let map = maps.map("map-lacks", &[&format!("{} {}", base("old"), id("absent"))]);
    let output = d.nuc(&["remap", &map]);
    let err = stderr(&output);
    assert_eq!(code(&output), Some(2), "{}", both(&output));
    assert_eq!(stdout(&output), "", "no file changed");
    assert_eq!(read(&d, "README.md"), format!("See {}.\n", base("old")));
    assert_eq!(bytes(&d, &own), own_before, "the project ADR stays");
    assert_eq!(
        bytes(&d, "docs/adr/README.md"),
        index_before,
        "the index stays"
    );
    let lacks =
        |at: &str, tok: &str, new: &str| format!("{at}: {tok} -> {new}, whose file the tree lacks");
    let old4 = format!("{} {S}4", base("old"));
    let old2 = format!("{} {S}2", base("old"));
    let new4 = format!("{} {S}4", id("absent"));
    let new2 = format!("{} {S}2", id("absent"));
    let also = format!("docs/adr/{}.md", id("also"));
    let index = index();
    let row_line = |word: &str| {
        index
            .lines()
            .position(|line| line.starts_with(&format!("| [{}]", id(word))))
            .expect("the row")
            + 1
    };
    assert_eq!(
        err,
        [
            "remap: references left to rewrite by hand:".to_owned(),
            lacks("README.md:1", &base("old"), &id("absent")),
            lacks(
                &format!("docs/adr/README.md:{}", row_line("own")),
                &old2,
                &new2
            ),
            lacks(
                &format!("docs/adr/README.md:{}", row_line("also")),
                &old2,
                &new2
            ),
            lacks(&format!("{also}:5"), &old4, &new4),
            lacks(&format!("{also}:5"), &base("old"), &id("absent")),
            lacks(&format!("{also}:5"), &old2, &new2),
            lacks(&format!("{own}:5"), &old4, &new4),
            lacks(&format!("{own}:5"), &base("old"), &id("absent")),
            lacks(&format!("{own}:5"), &old2, &new2),
            "remap: nothing to move".to_owned(),
        ]
        .map(|line| line + "\n")
        .concat(),
        "each citation where the line would move, the file of a link among them, is listed, then the \
         closing line"
    );
    for (path, before) in &kept {
        assert_eq!(&bytes(&d, path), before, "{path} stays byte for byte");
    }
}

/// The identifier `OPS-rule-<word>`, a home of the fixtures outside the base.
fn home(word: &str) -> String {
    format!("{}-rule-{word}", "OPS")
}

/// A derived tree without the file of the home, whose guide under `docs/` links a clause of the
/// old base ADR, as in hivevm/nuc#219.
fn without_home(name: &str) -> Fixture {
    let d = moved_base(name);
    d.write(
        "docs/guide.md",
        &format!("Tags: [{} {S}3](adr/{}.md).\n", base("old"), base("old")),
    );
    d
}

/// A clause line of the base whose new home the tree lacks leaves its citation outside
/// `docs/adr/`, as in hivevm/nuc#219: the document keeps its bytes, the citation is listed as left,
/// and the run exits 2, with `--check` and without. `--check` prints no closing line.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn a_line_to_a_home_the_tree_lacks_leaves_the_citation_outside_docs_adr() {
    let d = without_home("home-lacks");
    let maps = Outside::new(&d);
    let before = bytes(&d, "docs/guide.md");
    let map = maps.map(
        "map-home",
        &[&format!("{}{S}3 {}{S}2", base("old"), home("cuts"))],
    );
    let listed = format!(
        "remap: references left to rewrite by hand:\ndocs/guide.md:1: {} {S}3 -> {} {S}2, whose file the tree lacks\n",
        base("old"),
        home("cuts")
    );
    let output = d.nuc(&["remap", "--check", &map]);
    assert_eq!(code(&output), Some(2), "{}", both(&output));
    assert_eq!(stdout(&output), "", "--check prints no move");
    assert_eq!(
        stderr(&output),
        listed,
        "--check lists the citation as left"
    );
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(2), "{}", both(&output));
    assert_eq!(stdout(&output), "", "no file changed");
    assert_eq!(
        stderr(&output),
        format!("{listed}remap: nothing to move\n"),
        "the citation is listed as left, then the closing line"
    );
    assert_eq!(
        bytes(&d, "docs/guide.md"),
        before,
        "the guide keeps its bytes"
    );
}

/// The same line moves the citation and the file of its link where the tree holds the home's file,
/// as before, and the closing line counts the move.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn a_line_to_a_home_the_tree_holds_moves_the_citation_as_before() {
    let d = without_home("home-held");
    let maps = Outside::new(&d);
    d.write(
        &format!("docs/adr/{}.md", home("cuts")),
        &format!("# {}: h\n", home("cuts")),
    );
    let map = maps.map(
        "map-home",
        &[&format!("{}{S}3 {}{S}2", base("old"), home("cuts"))],
    );
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(stdout(&output), "docs/guide.md\n");
    assert_eq!(stderr(&output), "remap: moved 1 citation in 1 file\n");
    assert_eq!(
        read(&d, "docs/guide.md"),
        format!("Tags: [{} {S}2](adr/{}.md).\n", home("cuts"), home("cuts"))
    );
}

/// A map line of a criterion moves the criterion as before, in a document and in a project ADR,
/// beside a line whose home the tree lacks, which is left and listed.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn a_criterion_moves_beside_a_line_without_a_home() {
    let d = without_home("home-criterion");
    let maps = Outside::new(&d);
    d.write("docs/goals.md", "Serves G-1.\n");
    let before = bytes(&d, "docs/guide.md");
    let map = maps.map(
        "map-home",
        &[
            &format!("{}{S}3 {}{S}2", base("old"), home("cuts")),
            "G-1 G-2",
        ],
    );
    let output = d.nuc(&["remap", &map]);
    let err = stderr(&output);
    assert_eq!(
        code(&output),
        Some(2),
        "a reference is left: {}",
        both(&output)
    );
    assert_eq!(
        stdout(&output),
        format!("docs/adr/{}.md\ndocs/goals.md\n", id("two"))
    );
    assert_eq!(
        read(&d, "docs/goals.md"),
        "Serves G-2.\n",
        "the criterion moves"
    );
    assert_eq!(
        bytes(&d, "docs/guide.md"),
        before,
        "the guide keeps its bytes"
    );
    assert!(
        err.ends_with("whose file the tree lacks\nremap: moved 2 citations in 2 files\n"),
        "the left citation, then the closing line: {err}"
    );
}

/// The closing line counts the citations `--check` would print and the files a run prints: in two
/// files, a dropped identifier among them; and a map that moves nothing says so, with nothing on
/// stdout and exit 0.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn the_closing_line_says_what_moved_or_that_nothing_did() {
    let d = repo("closing");
    let maps = Outside::new(&d);
    d.write(
        "README.md",
        &format!("See {} and {} {S}2.\n", id("one"), id("one")),
    )
    .write(
        "src/test.sh",
        &format!("# {}: {} {}\n", v(), id("one"), id("four")),
    );
    let map = maps.map("map-closing", &[&format!("{} {}", id("one"), id("four"))]);
    let output = d.nuc(&["remap", "--check", &map]);
    let moves = stdout(&output).lines().count();
    assert_eq!(moves, 3, "{}", both(&output));
    assert_eq!(stderr(&output), "", "--check prints no closing line");
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(stdout(&output), "README.md\nsrc/test.sh\n");
    assert_eq!(stderr(&output), "remap: moved 3 citations in 2 files\n");
    let map = maps.map("map-none", &[&format!("{} {}", id("nine"), id("ten"))]);
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), "remap: nothing to move\n");
}

/// A field that starts with `#` ends the map line: `OLD NEW # why` moves `OLD` to `NEW`, as
/// `OLD NEW #why` does, and a third field without `#` is still a split.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_comment_ends_a_map_line_and_a_third_field_is_still_a_split() {
    let d = repo("comment");
    let maps = Outside::new(&d);
    d.write(
        "README.md",
        &format!("See {} and {}.\n", id("one"), id("two")),
    );
    let map = maps.map(
        "map-comment",
        &[
            "# a whole line of comment",
            &format!(
                "{} {}      # why, with {} in it",
                id("one"),
                id("four"),
                id("five")
            ),
            &format!("{} {} #why", id("two"), id("six")),
        ],
    );
    let output = d.nuc(&["remap", &map]);
    assert_eq!(
        code(&output),
        Some(0),
        "the commented lines apply: {}",
        both(&output)
    );
    assert_eq!(
        read(&d, "README.md"),
        format!("See {} and {}.\n", id("four"), id("six"))
    );
    let map = maps.map(
        "map-split",
        &[&format!("{} {} {}", id("four"), id("seven"), id("eight"))],
    );
    let output = d.nuc(&["remap", &map]);
    let out = both(&output);
    assert_eq!(code(&output), Some(2), "a third field is a split: {out}");
    assert!(
        out.contains(&format!(
            "README.md:1: {} is split into {} {}",
            id("four"),
            id("seven"),
            id("eight")
        )),
        "{out}"
    );
}

/// A map line `NUC-<old> -`, which names no new identifier, and a split whose new files the tree
/// holds, each list a citation in an accepted project ADR under `docs/adr/` for the hand and exit
/// 2; the base and each ADR not accepted stay byte for byte and are not listed.
/// Verifies: API-remap-moves-accepted-citations
#[test]
fn a_base_line_without_successor_or_split_lists_a_citation_under_docs_adr() {
    let own = format!("docs/adr/{}.md", id("own"));
    for (name, line, listed) in [
        (
            "base-none",
            format!("{} -", base("old")),
            format!("{own}:5: {} has no successor", base("old")),
        ),
        (
            "base-split",
            format!("{} {} {}", base("old"), base("new"), id("one")),
            format!(
                "{own}:5: {} is split into {} {}",
                base("old"),
                base("new"),
                id("one")
            ),
        ),
    ] {
        let d = moved_base(name);
        let maps = Outside::new(&d);
        let own_before = bytes(&d, &own);
        let kept = kept(&d);
        let map = maps.map(&format!("map-{name}"), &[&line]);
        let output = d.nuc(&["remap", &map]);
        let out = both(&output);
        assert_eq!(code(&output), Some(2), "{name}: references are left: {out}");
        assert!(
            out.contains(&listed),
            "{name}: the citation is listed: {out}"
        );
        assert_eq!(bytes(&d, &own), own_before, "{name}: the project ADR stays");
        for (path, before) in &kept {
            assert!(
                !out.contains(&format!("{path}:")),
                "{name}: nothing of {path} is listed: {out}"
            );
            assert_eq!(&bytes(&d, path), before, "{name}: {path} stays");
        }
    }
}

/// A derived tree whose base ADR moved whole, with the successor's file: an accepted project ADR
/// cites a clause of the old ADR on its fifth line and links its *Latitude* on its sixth, and a
/// guide names the *Latitude* of the old ADR in prose, as in hivevm/nuc#216.
fn moved_section(name: &str) -> Fixture {
    let d = repo(name);
    d.write(
        &format!("docs/adr/{}.md", base("new")),
        &format!("# {}: n\n", base("new")),
    )
    .write(
        &format!("docs/adr/{}.md", id("own")),
        &format!(
            "# {}: o\n\n- **Status:** 🟢 accepted\n\nRests on {old} {S}2.\nSee [{old}]({old}.md#latitude).\n",
            id("own"),
            old = base("old")
        ),
    )
    .write(
        "docs/guide.md",
        &format!("The Latitude of {} holds.\n", base("old")),
    );
    d
}

/// A line that moves an ADR whole moves each citation of its *Latitude*, as a link with the
/// fragment and in prose, and lists each under `remap: citations of a section to read:`, with
/// `--check` and without; the list changes no exit.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn a_citation_of_a_section_of_a_moved_adr_moves_and_is_listed_to_read() {
    let d = moved_section("section-read");
    let maps = Outside::new(&d);
    let own = format!("docs/adr/{}.md", id("own"));
    let map = maps.map(
        "map-section",
        &[&format!("{} {}", base("old"), base("new"))],
    );
    let listed = format!(
        "remap: citations of a section to read:\n{own}:6: {old}#latitude -> {new}\ndocs/guide.md:1: {old}#latitude -> {new}\n",
        old = base("old"),
        new = base("new")
    );
    let output = d.nuc(&["remap", "--check", &map]);
    assert_eq!(code(&output), Some(1), "{}", both(&output));
    assert_eq!(stdout(&output).lines().count(), 4, "{}", both(&output));
    assert_eq!(stderr(&output), listed, "--check lists what would move");
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(0), "{}", both(&output));
    assert_eq!(stdout(&output), format!("{own}\ndocs/guide.md\n"));
    assert_eq!(
        stderr(&output),
        format!("{listed}remap: moved 4 citations in 2 files\n"),
        "the citations of a section, then the closing line"
    );
    assert!(
        read(&d, &own).ends_with(&format!(
            "Rests on {new} {S}2.\nSee [{new}]({new}.md#latitude).\n",
            new = base("new")
        )),
        "the clause and the link with its fragment move: {}",
        read(&d, &own)
    );
    assert_eq!(
        read(&d, "docs/guide.md"),
        format!("The Latitude of {} holds.\n", base("new")),
        "the prose citation moves"
    );
}

/// A section line `<old>#latitude -` keeps each citation of the *Latitude* byte for byte and lists
/// it as left, and the run exits 2; a citation of a clause of the same ADR on another line moves.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn a_section_line_keeps_the_citations_of_its_section_and_lists_them_as_left() {
    let d = moved_section("section-kept");
    let maps = Outside::new(&d);
    let own = format!("docs/adr/{}.md", id("own"));
    let guide = bytes(&d, "docs/guide.md");
    let map = maps.map(
        "map-section",
        &[
            &format!("{} {}", base("old"), base("new")),
            &format!("{}#latitude -", base("old")),
        ],
    );
    let listed = format!(
        "remap: references left to rewrite by hand:\n{own}:6: {old}#latitude has no successor\ndocs/guide.md:1: {old}#latitude has no successor\n",
        old = base("old")
    );
    let output = d.nuc(&["remap", "--check", &map]);
    assert_eq!(code(&output), Some(1), "{}", both(&output));
    assert_eq!(
        stdout(&output),
        format!("{own}:5: {} {S}2 -> {} {S}2\n", base("old"), base("new")),
        "--check prints the clause alone"
    );
    assert_eq!(stderr(&output), listed);
    let output = d.nuc(&["remap", &map]);
    assert_eq!(code(&output), Some(2), "{}", both(&output));
    assert_eq!(stdout(&output), format!("{own}\n"));
    assert_eq!(
        stderr(&output),
        format!("{listed}remap: moved 1 citation in 1 file\n")
    );
    assert!(
        read(&d, &own).ends_with(&format!(
            "Rests on {new} {S}2.\nSee [{old}]({old}.md#latitude).\n",
            new = base("new"),
            old = base("old")
        )),
        "the clause moves, the link of the Latitude keeps its bytes: {}",
        read(&d, &own)
    );
    assert_eq!(
        bytes(&d, "docs/guide.md"),
        guide,
        "the guide keeps its bytes"
    );
}

/// A section line whose ADR no other line moves whole is refused, as is one after a line `-`;
/// nothing changes and the run exits 1.
/// Verifies: API-remap-lists-what-it-leaves
#[test]
fn a_section_line_of_an_adr_no_line_moves_whole_is_refused() {
    let d = moved_section("section-alone");
    let maps = Outside::new(&d);
    let guide = bytes(&d, "docs/guide.md");
    for (name, lines) in [
        ("alone", vec![format!("{}#latitude -", base("old"))]),
        (
            "none",
            vec![
                format!("{} -", base("old")),
                format!("{}#latitude -", base("old")),
            ],
        ),
    ] {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let map = maps.map(&format!("map-{name}"), &lines);
        let output = d.nuc(&["remap", &map]);
        assert_eq!(code(&output), Some(1), "{name}: {}", both(&output));
        assert_eq!(stdout(&output), "", "{name}");
        assert_eq!(
            stderr(&output),
            format!(
                "remap: map line {}: '{}#latitude' marks a section of an ADR no line moves whole\n",
                lines.len(),
                base("old")
            ),
            "{name}"
        );
        assert_eq!(bytes(&d, "docs/guide.md"), guide, "{name}: nothing changes");
    }
}
