//! The imperative shell: the only module that spawns processes, touches the file system, reads
//! the environment, or prints (ARCH-rules-hooks-plans-with-findings). It reads the command line and
//! the repository, calls the rules, and reports what they return.

mod blobs;
mod branch;
mod budget;
mod cited;
mod gate;
mod gh;
pub mod git;
mod hook;
mod measure;
mod remap;
mod sense;
mod setup;
mod tree;
mod upgrade;
mod whole;

use std::backtrace::{Backtrace, BacktraceStatus};
use std::collections::BTreeMap;
use std::env;
use std::io::{self, Write};
use std::panic;
use std::path::Path;
use std::process::ExitCode;

use crate::config::{self, Version};
use crate::finding::Finding;
use crate::format::{self, Format};
use crate::placement::{self, Placed};
use crate::rules::{self, Carried, Input, Inputs, Outcome};

use tree::Tree;

/// Exit code of a run that found nothing.
const PASSED: u8 = 0;
/// Exit code of a check that reported findings.
const FOUND: u8 = 1;
/// Exit code of a run that could not decide, whatever the cause: it never passes (Q-1).
const UNDECIDED: u8 = 2;
/// Exit code of `nuc hook`, beside a lost claim: the hook passed so far, and its shim runs the
/// check now (API-command-line-explains-clauses).
const RUN_CHECK: u8 = 3;
/// Exit code of `nuc branch claim` alone: another session claimed the ticket first
/// (API-command-line-explains-clauses §7, §8).
const LOST: u8 = 3;
/// Exit code of `nuc hook pre-commit` alone: the hook passed so far, and its shim runs the
/// documentation check now (API-command-line-explains-clauses).
const RUN_DOCS: u8 = 4;

const USAGE: &str = "usage: nuc check [--repo <path>] [--format text|json|sarif] | nuc hook <name> | nuc \
                     measure [--harness claude-code] [--transcripts <dir>] [--branch <name>]... \
                     [--since <time>] [--until <time>] [--breakdown] [--finding] [--split] | nuc sense <name> [--repo \
                     <path>] [<argument>...] | nuc gate [--changed] [--verbose] [--findings] [--only <label>] | nuc gate [--verbose] [--findings] --ci <target> <base> <head> [--only <label>]... | nuc branch drop [--repo <path>] | nuc branch ready [--transcripts <dir>] [--repo <path>] | nuc branch handoff <draft> [--transcripts <dir>] [--repo <path>] | nuc branch claim <ticket> [<remote>] [--repo <path>] | nuc upgrade <tag> | nuc remap [--check] <map file> [--repo <path>] | nuc setup --open|--close [--repo <path>] | nuc blobs <list> | nuc budget --lower | nuc explain <rule ID|sensor|ADR [§n]> | nuc --version";

/// The entry point of the binary: runs the command named on the command line and returns the exit
/// code the process ends with. A panic is an internal error: it names its cause and where it arose,
/// and ends the process with exit 101, never a pass (API-command-line-explains-clauses, Q-1).
pub fn main() -> ExitCode {
    panic::set_hook(Box::new(|info| {
        let at = info
            .location()
            .map(|at| format!(" at {}:{}", at.file(), at.line()))
            .unwrap_or_default();
        let cause = info.payload_as_str().unwrap_or("a panic without a message");
        // Written so that a closed standard error cannot make the hook itself panic.
        let mut err = io::stderr();
        let _ = writeln!(err, "nuc: internal error{at}: {cause} — not decided");
        let trace = Backtrace::capture();
        if trace.status() == BacktraceStatus::Captured {
            let _ = writeln!(err, "{trace}");
        }
    }));
    run()
}

/// The command named on the command line, run.
fn run() -> ExitCode {
    // In a debug build only, the variable makes a panic for the test of Q-1 to show.
    #[cfg(debug_assertions)]
    if env::var_os("NUC_TEST_PANIC").is_some() {
        panic!("NUC_TEST_PANIC is set");
    }
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["check", options @ ..] => match check_options(options) {
            Some((repo, format)) => check(repo.map(Path::new), format),
            None => Err(usage()),
        },
        ["hook", name, rest @ ..] => hook::run(name, rest),
        ["measure", options @ ..] => measure::run(options),
        ["sense", name, options @ ..] => sense::run(name, options),
        ["branch", name, options @ ..] => branch::run(name, options),
        ["gate", options @ ..] => gate::run(options),
        ["upgrade", rest @ ..] => upgrade::run(rest),
        ["remap", rest @ ..] => remap::run(rest),
        ["setup", rest @ ..] => setup::run(rest),
        ["blobs", rest @ ..] => blobs::run(rest),
        ["budget", rest @ ..] => budget::run(rest),
        ["explain", id] => explain(id),
        ["explain", adr, clause] => explain_adr(adr, Some(clause)),
        ["--version"] => {
            println!("nuc {}", env!("CARGO_PKG_VERSION"));
            Ok(PASSED)
        }
        _ => Err(usage()),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(why) => {
            eprintln!("nuc: {why}");
            ExitCode::from(UNDECIDED)
        }
    }
}

/// The usage error: the commands this `nuc` knows, and how to get one that knows more.
fn usage() -> String {
    format!(
        "{USAGE} — a newer nuc may know the command: {}",
        config::INSTALL
    )
}

/// The options of `nuc check`, each at most once and in any order: the repository and the format,
/// text where none is named; none where an option is unknown, repeated, or has no value.
fn check_options<'a>(options: &[&'a str]) -> Option<(Option<&'a str>, Format)> {
    let (mut repo, mut format) = (None, None);
    let mut options = options.iter();
    while let Some(&option) = options.next() {
        let value = *options.next()?;
        match option {
            "--repo" if repo.is_none() => repo = Some(value),
            "--format" if format.is_none() => format = Some(Format::parse(value)?),
            _ => return None,
        }
    }
    Some((repo, format.unwrap_or(Format::Text)))
}

/// The version of this `nuc`, which `nuc.toml` sets the floor for.
fn running() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).expect("the package version is X.Y.Z")
}

/// `nuc check`: the rules `nuc.toml` turns on, run over the repository that contains `repo`, or
/// the directory `nuc` runs in, the findings written in `format`.
fn check(repo: Option<&Path>, format: Format) -> Result<u8, String> {
    let start = match repo {
        Some(repo) => repo.to_path_buf(),
        None => {
            env::current_dir().map_err(|e| format!("the current directory is unreadable: {e}"))?
        }
    };
    let root = git::toplevel(&start)?;
    let checked = checked(root, |_| true)?;
    let adapter_rule = checked
        .rules
        .iter()
        .any(|rule| crate::check_lists::WITHOUT_ADAPTER_RULES.contains(&rule.id));
    if checked.without_adapter && adapter_rule {
        eprint!("{}", crate::check_lists::without_adapter_note("nuc check"));
    }
    print!("{}", checked.document(format));
    eprintln!("{}", checked.summary());
    Ok(if checked.findings.is_empty() {
        PASSED
    } else {
        FOUND
    })
}

/// What a run of `nuc check` decided: the rules it ran, their findings, and their notes.
struct Checked {
    rules: Vec<&'static rules::Rule>,
    findings: Vec<Finding>,
    notes: Vec<String>,
    /// Whether the tree has no `.github/` (API-tree-without-adapter-reports-nothing §1).
    without_adapter: bool,
}

impl Checked {
    /// The findings in `format`, as `nuc check` writes them on the standard output.
    fn document(&self, format: Format) -> String {
        let rules: Vec<_> = self
            .rules
            .iter()
            .map(|rule| (rule.id, rule.explain))
            .collect();
        let report = format::Report {
            findings: &self.findings,
            notes: &self.notes,
            rules: &rules,
            version: env!("CARGO_PKG_VERSION"),
        };
        format::document(format, &report)
    }

    /// The closing line of the run, as `nuc check` writes it on the standard error.
    fn summary(&self) -> String {
        summary(self.rules.len(), self.findings.len(), &self.notes)
    }
}

/// The rules `nuc.toml` turns on that `only` keeps, run over the repository at `root`, or why
/// the run is not decided. `nuc check` keeps every rule; `nuc gate` the rules of one check.
fn checked(root: std::path::PathBuf, only: impl Fn(&str) -> bool) -> Result<Checked, String> {
    checked_in(&Tree::new(root)?, only)
}

/// The rules `nuc.toml` turns on that `only` keeps, run over `tree`, the repository read whole or
/// a view of it without one file, as `nuc setup --open` reads it; or why the run is not decided.
fn checked_in(tree: &Tree, only: impl Fn(&str) -> bool) -> Result<Checked, String> {
    // Where the README places the tree, read once, for every use of it. The floor is asked first,
    // before `nuc.toml`, so that a tree below it is refused naming the nuc that takes it up
    // whatever its `nuc.toml` says, or without one (API-floor-at-v0-16-0 §1).
    let readme = tree.read_checked(&tree.root.join("README.md"))?;
    let placed = placement::of(readme.as_deref());
    // A test of existence, which reads nothing (Q-12): a runner is a release before the floor.
    let runner = tree.root.join(crate::check_lists::CHECK_ALL).is_file();
    if let Some(refusal) = placement::refused(&placed, runner, placement::CHECK_KEY) {
        return Err(refusal);
    }
    let text = tree
        .read(&tree.root.join("nuc.toml"))
        .map_err(config::unreadable)?
        .ok_or_else(|| config::Refusal::Missing.to_string())?;
    // A hook rule decides in `nuc hook` alone: its ID is known, and it is in no `rules::ALL`, so
    // it runs never here.
    let config = config::read(&text, running()).map_err(|refusal| refusal.to_string())?;
    // A command the caller's environment configures, which the bash's git runs and nuc's does not
    // see (SEC-repository-commands-neutralized-in-submodules).
    git::refuse_environment(&tree.root)?;
    let mut selected = config::select(&config, rules::ALL);
    selected.retain(|rule| only(rule.id));
    // Only what a rule turned on reads: an input no rule needs can neither refuse nor cost.
    let needs = |input: Input| selected.iter().any(|rule| rule.reads.contains(&input));
    let mut inputs = Inputs::default();
    let mut unplaced = false;
    // The text files whose paths are no UTF-8, which no finding can name as the bash does.
    let mut unspelled = std::collections::BTreeSet::new();
    // The tree is placed nowhere without a README, for a tag nuc cannot place, or for a line that
    // names no release unless the Template release rule fails the run on it, whatever rules are
    // turned on (API-floor-at-v0-16-0 §5).
    let reported = selected
        .iter()
        .any(|rule| rule.id == rules::docs_template_release::RULE_ID);
    let checked = placement::checked_as(&placed, reported)?;
    if needs(Input::Readme) {
        inputs.readme = readme;
    }
    if needs(Input::Toml) {
        inputs.toml = Some(config);
    }
    inputs.release = release_for_rules(checked);
    if checked == placement::Checked::OnEveryRelease {
        unplaced = needs(Input::Release);
    }
    read_guide(tree, &mut inputs, &needs)?;
    if needs(Input::Adr) {
        read_record(tree, &mut inputs)?;
    }
    if needs(Input::TextFiles) {
        unspelled = read_text(tree, &mut inputs, needs(Input::LinkTargets))?;
    }
    if needs(Input::Agents) {
        let agents = tree.root.join("AGENTS.md");
        inputs.agents = if agents.is_file() {
            tree.read_bytes(&agents)?
        } else {
            None
        };
    }
    if needs(Input::CheckLists) {
        inputs.check_lists = tree.read_check_lists()?;
    }
    if needs(Input::CheckTables) {
        inputs.check_tables = tree.read_check_tables()?;
    }
    if needs(Input::Skills) {
        inputs.skills = tree.read_skills()?;
    }
    let setup_file = tree.is_file(&tree.root.join("TEMPLATE-SETUP.md"));
    // The budget rules hold the template's tree alone, so a derived tree's list and items are
    // read for no rule (API-budget-silent-on-derived-trees §4).
    if needs(Input::Budget) && setup_file {
        inputs.budget = tree.read_budget()?;
    }
    if needs(Input::CoreScripts) {
        inputs.core_scripts = tree.read_core_scripts()?;
    }
    if needs(Input::SetupFile) {
        inputs.setup_file = setup_file;
    }
    if needs(Input::Generated) {
        inputs.generated = marked(tree, &inputs.text_files, "linguist-generated");
    }
    if needs(Input::Vendored) {
        inputs.vendored = marked(tree, &inputs.text_files, "linguist-vendored");
    }
    read_by_git(tree, &mut inputs, &needs)?;
    read_devcontainer(tree, &mut inputs, &needs)?;
    read_traceability(tree, &mut inputs, &needs)?;
    // While the setup file exists the identity rule is silent, so it reads nothing (check 13).
    if needs(Input::Identity) && !inputs.setup_file {
        inputs.identity = tree.read_identity()?;
    }
    let (findings, notes) = cited(tree, run_rules(&selected, &inputs, unplaced))?;
    if let Some(finding) = findings.iter().find(|f| unspelled.contains(&f.file)) {
        return Err(format!(
            "{}: a finding names a path that is no UTF-8, which nuc cannot spell as the bash does — not decided",
            finding.file
        ));
    }
    Ok(Checked {
        rules: selected,
        findings,
        notes,
        without_adapter: !tree.has_adapter(),
    })
}

/// The findings and the refusal of a run with each citation of a moved clause moved to its `OPS-`
/// home where the tree holds the base list and not the clause, then each citation of an old ADR
/// moved to its successor where the tree holds the successor's file, by a test of existence
/// (API-citations-name-the-clause-home §7). A `NUC-` ADR of a moved clause is read through the
/// tree, inside it (Q-12), only for a message that cites it, and once per run; a file that cannot
/// be read counts as holding the clause. A file outside the tree counts as held too; today the
/// budget rules refuse such a file before a citation is moved.
fn cited(
    tree: &Tree,
    run: Result<(Vec<Finding>, Vec<String>), String>,
) -> Result<(Vec<Finding>, Vec<String>), String> {
    let root = &tree.root;
    let present = |id: &str| root.join("docs/adr").join(format!("{id}.md")).is_file();
    let base_list = tree.is_file(&root.join(crate::blobs::BASE));
    let mut read: std::collections::BTreeMap<&str, Result<Option<Vec<u8>>, String>> =
        std::collections::BTreeMap::new();
    let mut cite = |text: &str| {
        let holds = |row: &crate::explain::Moved| {
            let file = read.entry(row.adr).or_insert_with(|| {
                tree.read_bytes(&root.join("docs/adr").join(format!("{}.md", row.adr)))
            });
            match file {
                Ok(Some(text)) => crate::explain::holds_clause(text, row),
                Ok(None) => false,
                Err(_) => true,
            }
        };
        let moved = crate::explain::cite_moved(text, base_list, holds);
        crate::explain::cite_in_force(&moved, present)
    };
    let (mut findings, notes) = run.map_err(|refusal| cite(&refusal))?;
    for finding in &mut findings {
        finding.message = cite(&finding.message);
    }
    Ok((findings, notes))
}

/// The outcome of every rule turned on, carried out alike: the first refusal ends the run not
/// decided before any finding is printed (Q-1); else the findings and the notes of them all.
/// `unplaced` holds where the README names no release, and a rule that reads the release then
/// reports what it reports on every release.
fn run_rules(
    selected: &[&rules::Rule],
    inputs: &Inputs,
    unplaced: bool,
) -> Result<(Vec<Finding>, Vec<String>), String> {
    let outcomes: Vec<Outcome> = selected
        .iter()
        .map(|rule| {
            if unplaced && rule.reads.contains(&Input::Release) {
                on_every_release(rule, inputs)
            } else {
                (rule.check)(inputs)
            }
        })
        .collect();
    if let Some(refusal) = selected
        .iter()
        .zip(&outcomes)
        .find_map(|(rule, outcome)| outcome.refusal_of(rule.id, rule.reasons))
    {
        return Err(refusal);
    }
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    for outcome in outcomes {
        findings.extend(outcome.findings);
        notes.extend(outcome.notes);
    }
    Ok((findings, notes))
}

/// The closing line of `nuc check`: whether it passed, and the notes of the rules, as the criteria
/// no test cites yet. Notes are no findings and never change the exit code.
fn summary(rules: usize, found: usize, notes: &[String]) -> String {
    let mut line = if found == 0 {
        format!("nuc check passed ({rules} rules)")
    } else {
        format!("nuc check: {found} finding(s)")
    };
    for note in notes {
        line.push_str("; ");
        line.push_str(note);
    }
    line.push('.');
    line
}

/// The text files that git's attributes mark with `attribute`, `linguist-generated` or
/// `linguist-vendored`, set or true, as the bash asks `git check-attr --stdin` for them, a path a
/// line, and reads its answer: a path git quotes is not one. It asks for every text file. A failure
/// of git leaves the set empty, as the bash's `2>/dev/null` leaves it.
fn marked(
    tree: &Tree,
    text_files: &BTreeMap<String, Vec<u8>>,
    attribute: &str,
) -> std::collections::BTreeSet<String> {
    let mut paths = Vec::new();
    for file in text_files.keys() {
        paths.extend_from_slice(file.as_bytes());
        paths.push(b'\n');
    }
    if paths.is_empty() {
        return std::collections::BTreeSet::new();
    }
    let args = ["check-attr", "--stdin", attribute];
    let answer = git::run_bytes_with_input(&tree.root, &args, &paths).unwrap_or_default();
    String::from_utf8_lossy(&answer)
        .lines()
        .filter_map(|line| {
            ["set", "true"].iter().find_map(|value| {
                line.strip_suffix(&format!(": {attribute}: {value}"))
                    .map(str::to_owned)
            })
        })
        .collect()
}

/// The guide `CONTRIBUTING.md`, which holds the required checks and the Project Layout, and the
/// paths of its layout.
fn read_guide(
    tree: &Tree,
    inputs: &mut Inputs,
    needs: &dyn Fn(Input) -> bool,
) -> Result<(), String> {
    if needs(Input::Contributing) {
        inputs.contributing = tree.read_checked(&tree.root.join("CONTRIBUTING.md"))?;
    }
    if needs(Input::Layout) {
        inputs.layout = tree.read_layout(inputs.contributing.as_deref())?;
    }
    Ok(())
}

/// The README at `root`, read through the tree as every command reads the repository; none where
/// it is missing.
fn readme(root: &Path) -> Result<Option<String>, String> {
    Tree::new(root.to_path_buf())?.read_checked(&root.join("README.md"))
}

/// The Template release the README at `root` names, none where the README is missing or its line
/// names no release: what `nuc measure` prints. It decides what a refusal of the read means for it.
fn template_release(root: &Path) -> Result<Option<Carried>, String> {
    Ok(readme(root)?.and_then(|readme| rules::docs_template_release::carried(&readme)))
}

/// The form of the README at `root`, which `placement` places the tree by. `nuc branch`, `nuc
/// hook`, and `nuc sense` ask it alike; each decides what a refusal of the read means for it.
fn placed(root: &Path) -> Result<Placed, String> {
    Ok(placement::of(readme(root)?.as_deref()))
}

/// The release `nuc check` hands the rules for a tree placed as `checked`: the one `nuc` compares
/// it at, the latest it knows at or before the tree's (API-floor-at-v0-16-0 §2, §3); none for
/// `unreleased` and for a README that names no release.
fn release_for_rules(checked: placement::Checked) -> Option<Version> {
    match checked {
        placement::Checked::At(release) => {
            placement::compared(placement::KNOWN.iter().copied(), release)
        }
        placement::Checked::Unreleased | placement::Checked::OnEveryRelease => None,
    }
}

/// The findings of a rule that checks by the release on a tree whose README names none: those it
/// reports on every release it knows, which no release could take back.
fn on_every_release(rule: &rules::Rule, inputs: &Inputs) -> Outcome {
    on_each(rule, inputs, rules::RELEASES)
}

/// The findings of the rule on every one of `releases`. A finding is the same on two releases when
/// only its citations differ, as `uncited` strips them: the citation groups with a section sign
/// wherever they stand in the message, since a later release may cite a renamed ADR. The message
/// is the newest release's. Any other change of wording makes two findings.
fn on_each(rule: &rules::Rule, inputs: &Inputs, releases: &[Version]) -> Outcome {
    let runs: Vec<Outcome> = releases
        .iter()
        .map(|&release| {
            let inputs = Inputs {
                release: Some(release),
                ..inputs.clone()
            };
            (rule.check)(&inputs)
        })
        .collect();
    let (first, rest) = runs.split_first().expect("the rules know a release");
    let newest = runs.last().expect("the rules know a release");
    let same = |a: &Finding, b: &Finding| {
        (a.rule, a.reason, &a.file, a.line, uncited(&a.message))
            == (b.rule, b.reason, &b.file, b.line, uncited(&b.message))
    };
    Outcome {
        findings: newest
            .findings
            .iter()
            .filter(|finding| {
                runs.iter()
                    .all(|run| run.findings.iter().any(|other| same(finding, other)))
            })
            .cloned()
            .collect(),
        refusal: runs.iter().find_map(|run| run.refusal.clone()),
        notes: first
            .notes
            .iter()
            .filter(|note| rest.iter().all(|run| run.notes.contains(note)))
            .cloned()
            .collect(),
    }
}

/// A message without its citations: each group with a section sign such as ` (<ADR> \u{a7}N)`,
/// wherever it stands; every other group stays. It holds by a convention of the rules: such a group
/// is a fixed citation, and what tells two findings apart stands outside it.
fn uncited(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(open) = rest.find(" (") {
        let Some(close) = rest[open + 2..].find(')').map(|at| open + 2 + at) else {
            break;
        };
        if rest[open + 2..close].contains('\u{a7}') {
            out.push_str(&rest[..open]);
        } else {
            out.push_str(&rest[..=close]);
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Every text file, and the targets of their relative links where `links` asks for them; the paths
/// that are no UTF-8, which no finding can name as the bash does.
fn read_text(
    tree: &Tree,
    inputs: &mut Inputs,
    links: bool,
) -> Result<std::collections::BTreeSet<String>, String> {
    // The files the blob list of the hooks pins are another repository's
    // (NUC-hooks-and-index-run-nuc §2).
    let pinned = tree.read_pinned()?;
    let text = tree.read_text_files(&pinned)?;
    inputs.text_files = text.files;
    if links {
        inputs.link_targets = tree.read_link_targets(&inputs.text_files, &inputs.adr)?;
    }
    Ok(text.unspelled)
}

/// What the rules of the area `traceability` read: the specification, the markers, and the
/// sensors, a host's among them.
fn read_traceability(
    tree: &Tree,
    inputs: &mut Inputs,
    needs: &dyn Fn(Input) -> bool,
) -> Result<(), String> {
    if needs(Input::Specification) {
        inputs.specification = tree.read_specification()?;
    }
    if needs(Input::Markers) {
        inputs.markers = tree.read_markers()?;
    }
    if needs(Input::Sensors) {
        inputs.sensors = tree.read_sensors()?;
        // The rule decides nothing from the record on a tree without a sensor, so it reads none.
        if !inputs.sensors.sensors.is_empty() {
            inputs.sensors.checks_adr = tree.read_checks_adr()?;
        }
    }
    Ok(())
}

/// The entries of git's index that `shell/mode` reads, as the bash's `git ls-files -s -z` lists
/// them for `scripts/*.sh` and `.agents/skills/*/*.sh`, and for `.github/scripts/*.sh`, the
/// adapter's (API-shell-mode-holds-adapter-scripts), whose `*` matches a `/` too: each
/// `<mode> <object> <stage>\t<path>`. A path that is no UTF-8 is read with U+FFFD in place of
/// its bytes, which the rule refuses to spell only where it would report the path.
fn read_index_modes(root: &Path) -> Result<Vec<rules::shell_mode::IndexEntry>, String> {
    let out = git::run_bytes(
        root,
        &[
            "ls-files",
            "-s",
            "-z",
            "--",
            "scripts/*.sh",
            ".agents/skills/*/*.sh",
            ".github/scripts/*.sh",
        ],
    )?;
    let mut entries = Vec::new();
    for record in out.split(|&b| b == 0).filter(|r| !r.is_empty()) {
        let Some(tab) = record.iter().position(|&b| b == b'\t') else {
            return Err("git ls-files -s wrote an entry without a tab — not decided".to_owned());
        };
        let meta = String::from_utf8_lossy(&record[..tab]);
        let path = String::from_utf8_lossy(&record[tab + 1..]);
        let fields: Vec<&str> = meta.split(' ').collect();
        let [mode, _, stage] = fields[..] else {
            return Err(format!("git ls-files -s wrote '{meta}' — not decided"));
        };
        entries.push(rules::shell_mode::IndexEntry {
            path: path.into_owned(),
            mode: mode.to_owned(),
            stage: stage.to_owned(),
        });
    }
    Ok(entries)
}

/// The rule keys a header of `scripts/check-docs.sh` lists, as the bash reads its own:
/// up to the first line that opens with `set `, each line `#   <area>/<name>`,
/// with the old keys a ` (was: <keys>)` after it names.
fn rule_keys(text: &[u8]) -> std::collections::BTreeSet<String> {
    static ITEM: std::sync::OnceLock<regex::bytes::Regex> = std::sync::OnceLock::new();
    let item = ITEM.get_or_init(|| {
        regex::bytes::Regex::new(r"(?-u)^#   ([a-z]+/[a-z0-9-]+)( \(was: ([^)]+)\))?$")
            .expect("a valid pattern")
    });
    let mut keys = std::collections::BTreeSet::new();
    for line in crate::bash::awk_lines(text) {
        if line.starts_with(b"set ") {
            break;
        }
        if let Some(c) = item.captures(line) {
            let words = [c.get(1), c.get(3)].into_iter().flatten();
            for word in words.flat_map(|w| {
                w.as_bytes()
                    .split(|&b| b == b',' || crate::bash::is_space(b))
                    .filter(|w| !w.is_empty())
            }) {
                keys.insert(String::from_utf8_lossy(word).into_owned());
            }
        }
    }
    keys
}

/// What the rules read through git, and the header of `scripts/check-docs.sh`, each where a rule
/// turned on needs it: the blobs of the base, the history of the deleted ADRs, `README.md` at the
/// merge base with `main`, the modes of the scripts in the index, the blob list of the hooks and
/// their blobs, and the rule keys the header lists, none without the script.
fn read_by_git(
    tree: &Tree,
    inputs: &mut Inputs,
    needs: &dyn Fn(Input) -> bool,
) -> Result<(), String> {
    if needs(Input::Base) {
        inputs.base = tree.read_base()?;
    }
    if needs(Input::History) {
        inputs.history = read_history(&tree.root)?;
    }
    if needs(Input::ReleaseBase) {
        inputs.release_base = read_release_base(&tree.root)?;
    }
    if needs(Input::IndexModes) {
        inputs.index_modes = read_index_modes(&tree.root)?;
    }
    if needs(Input::Tracked) {
        inputs.tracked = cited::read_tracked(tree)?;
    }
    if needs(Input::CitedCommits) {
        inputs.cited = cited::read_cited(tree)?;
    }
    if needs(Input::HookList) {
        inputs.hooks.list = tree.read_hook_list()?;
    }
    if needs(Input::HookBlobs) {
        inputs.hooks.blobs = tree.read_hook_blobs()?;
    }
    if needs(Input::RuleKeys) {
        let script = tree.root.join("scripts/check-docs.sh");
        inputs.rule_keys = if script.is_file() {
            tree.read_bytes(&script)?.map(|text| rule_keys(&text))
        } else {
            None
        };
    }
    Ok(())
}

/// What the rules of `scripts/check-devcontainer.sh` read, each where a rule turned on needs it:
/// whether `.devcontainer/` and `.vscode/` are directories, as `-d` finds them, and each of their
/// files that is a file, as `-f` finds it.
fn read_devcontainer(
    tree: &Tree,
    inputs: &mut Inputs,
    needs: &dyn Fn(Input) -> bool,
) -> Result<(), String> {
    use crate::devcontainer::{CONFIG, LOCK, SETTINGS};
    let files = &mut inputs.devcontainer;
    if needs(Input::Devcontainer) {
        files.dir = tree.root.join(".devcontainer").is_dir();
        files.config = tree.read_file(CONFIG)?;
    }
    if needs(Input::DevcontainerLock) {
        files.lock = tree.read_file(LOCK)?;
    }
    if needs(Input::VscodeSettings) {
        files.vscode = tree.root.join(".vscode").is_dir();
        files.settings = tree.read_file(SETTINGS)?;
    }
    Ok(())
}

/// `README.md` at the merge base of `HEAD` with `origin/main`, else with `main`, as the bash's
/// `main_merge_base` and `git show` read it: a candidate that is
/// no commit, or that has no merge base with `HEAD`, is passed over; a merge base without the file
/// gives it empty. `git cat-file` reads the blob, which runs no textconv driver.
fn read_release_base(root: &Path) -> Result<Option<Vec<u8>>, String> {
    for candidate in ["origin/main", "main"] {
        let commit = format!("{candidate}^{{commit}}");
        if git::status_and_output(root, &["rev-parse", "-q", "--verify", &commit])?.0 != 0 {
            continue;
        }
        let (code, out) = git::status_and_output(root, &["merge-base", candidate, "HEAD"])?;
        if code != 0 {
            continue;
        }
        let base = String::from_utf8_lossy(&out).trim().to_owned();
        let blob = git::blob_at(root, &base, "README.md")?;
        return Ok(Some(blob.unwrap_or_default()));
    }
    Ok(None)
}

/// The files of the record and the targets of its index.
fn read_record(tree: &Tree, inputs: &mut Inputs) -> Result<(), String> {
    inputs.adr = tree.read_adr(&tree.root.join("docs/adr"))?;
    inputs.adr_targets = tree.read_adr_targets(&inputs.adr)?;
    Ok(())
}

/// The ADR files the first-parent history deleted, read by the `git log` the bash runs; none
/// without a commit. A git that cannot read the history,
/// as one before 2.31 rejects `--diff-merges`, is the rule's finding, not a refusal, as in the
/// bash; its standard error stays out of the list.
fn read_history(root: &Path) -> Result<rules::docs_adr_identifiers::History, String> {
    use rules::docs_adr_identifiers::{History, LOG, deleted};
    if git::probe(root, &["rev-parse", "-q", "--verify", "HEAD^{commit}"])?.is_none() {
        return Ok(History::default());
    }
    let output = git::command(root, &LOG)?
        .output()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    if output.status.success() {
        return Ok(History {
            deleted: deleted(&String::from_utf8_lossy(&output.stdout)),
            error: None,
        });
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    Ok(History {
        deleted: std::collections::BTreeMap::new(),
        error: Some(stderr.lines().next().unwrap_or("").to_owned()),
    })
}

/// `nuc explain <id>`: the reason of the rule, or what the sensor `nuc sense` ports under that name
/// reads and reports (G-6, API-command-line-explains-clauses).
fn explain(id: &str) -> Result<u8, String> {
    if crate::explain::is_adr(id) {
        return explain_adr(id, None);
    }
    let (id, reason) = config::explanation(id)
        .or_else(|| crate::upgrade::find(id).map(|rule| (rule.id, rule.explain)))
        .or_else(|| {
            (id == crate::gate::FIXUPS)
                .then_some((crate::gate::FIXUPS, crate::gate::FIXUPS_EXPLAIN))
        })
        .or_else(|| {
            (id == crate::branch::ready::ID)
                .then_some((crate::branch::ready::ID, crate::branch::ready::EXPLAIN))
        })
        .or_else(|| crate::sense::find(id).map(|sensor| (sensor.name, sensor.explain)))
        .ok_or_else(|| format!("no rule '{id}' is known to this nuc"))?;
    println!("{id}: {reason}");
    Ok(PASSED)
}

/// `nuc explain <ADR> [§n]`: the rules and the sensors whose `decides` names the ADR, or that
/// clause of it; exit 2 where none does, or the clause is no number
/// (API-command-line-explains-clauses §10).
fn explain_adr(adr: &str, clause: Option<&str>) -> Result<u8, String> {
    if !crate::explain::is_adr(adr) {
        return Err(usage());
    }
    let number = match clause {
        Some(arg) => Some(crate::explain::clause(arg).ok_or_else(usage)?),
        None => None,
    };
    let lines = crate::explain::lines(adr, number);
    if lines.is_empty() {
        let what = number.map_or_else(|| adr.to_owned(), |n| format!("{adr} §{n}"));
        return Err(format!("no rule or sensor this nuc knows decides {what}"));
    }
    for line in lines {
        println!("{line}");
    }
    Ok(PASSED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule_keys_of_the_header_are_read_with_their_old_keys_up_to_set() {
        let text =
            b"#!/usr/bin/env bash\n#   docs/adr-index\n#      prose\n#   docs/adr-identifiers \
                     (was: docs/adr-numbering, docs/old)\nset -uo pipefail\n#   docs/after\n";
        assert_eq!(
            rule_keys(text).into_iter().collect::<Vec<_>>(),
            [
                "docs/adr-identifiers",
                "docs/adr-index",
                "docs/adr-numbering",
                "docs/old"
            ]
        );
    }

    /// `nuc check` hands the rules the release it compares a tree at: a tree of a release newer
    /// than any it knows as the newest, one it knows as itself.
    #[test]
    fn nuc_check_hands_the_rules_the_compared_release() {
        use crate::placement::{Checked, newest};
        let past = Version(newest().0 + 1, 0, 0);
        assert_eq!(release_for_rules(Checked::At(past)), Some(newest()));
        assert_eq!(
            release_for_rules(Checked::At(rules::EARLIEST)),
            Some(rules::EARLIEST)
        );
        assert_eq!(release_for_rules(Checked::Unreleased), None);
        assert_eq!(release_for_rules(Checked::OnEveryRelease), None);
    }

    #[test]
    fn a_finding_is_kept_without_a_release_line_only_when_every_release_reports_it() {
        use crate::testing::cat_id;
        fn check(inputs: &Inputs) -> Outcome {
            let at = |reason, line, message: &str| Finding {
                rule: "x/y",
                reason,
                file: "a.md".to_owned(),
                line: Some(line),
                message: message.to_owned(),
            };
            // A rule whose messages change at the later of two releases.
            let named = inputs.release >= Some(Version(0, 17, 0));
            let (cited, other) = if named {
                (
                    format!("({} \u{a7}6)", cat_id("NUC", "x-y")),
                    cat_id("SEC", "y-rule"),
                )
            } else {
                (
                    format!("({} \u{a7}2)", cat_id("NUC", "x-z")),
                    cat_id("SEC", "z-rule"),
                )
            };
            vec![
                at("stray", 1, &format!("is stray {cited}")),
                at("unmatched", 2, &format!("reference '{other}' matches none")),
            ]
            .into()
        }
        let rule = rules::Rule {
            id: "x/y",
            reasons: &["stray", "unmatched"],
            explain: "",
            decides: &[],
            reads: &[],
            since: rules::EARLIEST,
            check,
        };
        let releases = [rules::EARLIEST, Version(0, 17, 0)];
        let kept: Vec<String> = on_each(&rule, &Inputs::default(), &releases)
            .findings
            .into_iter()
            .map(|f| f.message)
            .collect();
        assert_eq!(
            kept,
            [format!("is stray ({} \u{a7}6)", cat_id("NUC", "x-y"))]
        );
        assert_eq!(
            uncited(&format!("no ({} \u{a7}3)", cat_id("NUC", "x-y"))),
            "no"
        );
        assert_eq!(uncited("no (see a.md)"), "no (see a.md)");
        assert_eq!(uncited("no (ADR-0003)"), "no (ADR-0003)");
        // A citation inside the message.
        assert_eq!(
            uncited(&format!("a ({} \u{a7}2); b", cat_id("NUC", "x-y"))),
            "a; b"
        );
        assert_eq!(uncited("a (b) c (d"), "a (b) c (d");
    }

    #[test]
    fn a_rule_that_reports_under_another_id_ends_the_run_not_decided() {
        let foreign = rules::Rule {
            id: "x/a",
            reasons: &["r"],
            explain: "",
            decides: &[],
            reads: &[],
            since: rules::EARLIEST,
            check: |_| {
                vec![Finding {
                    rule: "x/b",
                    reason: "r",
                    file: "a.md".to_owned(),
                    line: None,
                    message: "m".to_owned(),
                }]
                .into()
            },
        };
        let refusal = run_rules(&[&foreign], &Inputs::default(), false).expect_err("not decided");
        assert!(
            refusal.starts_with("x/a: reports a finding under the rule ID 'x/b'"),
            "{refusal}"
        );
    }
}
