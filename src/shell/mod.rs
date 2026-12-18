//! The imperative shell: the only module that spawns processes, touches the file system, reads
//! the environment, or prints (ARCH-rules-hooks-plans-with-findings). It reads the command line and
//! the repository, calls the rules, and reports what they return.

mod branch;
mod gate;
pub mod git;
mod hook;
mod measure;
mod sense;
mod tree;
mod upgrade;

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
use crate::rules::{self, Carried, Input, Inputs, Outcome};

use tree::Tree;

/// Exit code of a run that found nothing.
const PASSED: u8 = 0;
/// Exit code of a check that reported findings.
const FOUND: u8 = 1;
/// Exit code of a run that could not decide, whatever the cause: it never passes (Q-1).
const UNDECIDED: u8 = 2;
/// Exit code of `nuc hook` alone: the hook passed so far, and its shim runs the check now
/// (API-command-line-declares-checks).
const RUN_CHECK: u8 = 3;
/// Exit code of `nuc hook pre-commit` alone: the hook passed so far, and its shim runs the
/// documentation check now (API-command-line-declares-checks).
const RUN_DOCS: u8 = 4;

const USAGE: &str = "usage: nuc check [--repo <path>] [--format text|json|sarif] | nuc hook <name> | nuc \
                     measure [--harness claude-code] [--transcripts <dir>] [--branch <name>]... \
                     [--since <time>] [--until <time>] [--breakdown] [--finding] [--split] | nuc sense <name> [--repo \
                     <path>] [<argument>...] | nuc gate [--changed] [--verbose] [--only <label>] | nuc branch drop|ready [--repo <path>] | nuc branch claim <ticket> [<remote>] [--repo <path>] | nuc upgrade <tag> | nuc explain <rule ID> | nuc --version";

/// The entry point of the binary: runs the command named on the command line and returns the exit
/// code the process ends with. A panic is an internal error: it names its cause and where it arose,
/// and ends the process with exit 101, never a pass (API-command-line-declares-checks, Q-1).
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

/// The report of `nuc sense rule-load` on the repository at `root`, at `release`, with the
/// template's blobs of the list `carried` in place of those `nuc` carries, or its refusal. For the
/// tests alone: `src/gate.blobs` carries no line of v0.13.2 until `nuc gate` runs the scripts of
/// v0.13.x in-process, so a test gives the blobs (API-sensors-ported-while-git-only).
#[doc(hidden)]
pub fn rule_load_with(
    root: &Path,
    release: Version,
    carried: &'static str,
) -> Result<Vec<u8>, crate::sense::Refusal> {
    sense::rule_load_with(root, release, carried)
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
        ["explain", id] => explain(id),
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
    let tree = Tree::new(root)?;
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
    // A tree without a README names no release, so no rule can say which bash it checks as,
    // whatever rules are turned on (API-releases-decided-new-hooks-off).
    let readme = tree
        .read_checked(&tree.root.join("README.md"))?
        .ok_or("README.md: not found — the tree names no template release — not decided")?;
    // The release its Template release line names, read once, for every use of it.
    let carried = rules::docs_template_release::carried(&readme);
    refuse_before_earliest(carried)?;
    // A tag past the range of a version names a release that `docs/template-release` passes and
    // nuc cannot place (API-releases-decided-new-hooks-off, Decision: `nuc` refuses a tree whose
    // release it cannot place; §9 gives no rule that fails the run on it).
    if let Some(tag) = rules::docs_template_release::unplaceable(&readme) {
        return Err(format!(
            "README.md: the Template release line names {tag}, which nuc cannot place — not decided"
        ));
    }
    if needs(Input::Readme) {
        inputs.readme = Some(readme);
    }
    if needs(Input::Toml) {
        inputs.toml = Some(config);
    }
    // A README whose line names no release is not decided whatever rules are turned on, unless
    // the Template release rule fails the run on it
    // (API-releases-decided-new-hooks-off §9): with no
    // tag left that it cannot place, the rule reports each line that names none.
    let reported = selected
        .iter()
        .any(|rule| rule.id == rules::docs_template_release::RULE_ID);
    match carried_release(carried, reported)? {
        Some(release) => inputs.release = release,
        None => unplaced = needs(Input::Release),
    }
    read_guide(&tree, &mut inputs, &needs)?;
    if needs(Input::Adr) {
        read_record(&tree, &mut inputs)?;
    }
    if needs(Input::TextFiles) {
        unspelled = read_text(
            &tree,
            &mut inputs,
            needs(Input::LinkTargets),
            carried.as_ref(),
        )?;
    }
    if needs(Input::Agents) {
        let agents = tree.root.join("AGENTS.md");
        inputs.agents = if agents.is_file() {
            tree.read_bytes(&agents)?
        } else {
            None
        };
    }
    // The bash counts the scripts of a host's subdirectory from v0.13.1 on.
    if needs(Input::CheckLists) {
        let host = carries_since(carried.as_ref(), rules::HOST_ADAPTERS);
        inputs.check_lists = tree.read_check_lists(host)?;
    }
    // The bash reads the checks for their tables from v0.13.0 on, a host's from v0.13.1 on.
    if needs(Input::CheckTables) && carries_since(carried.as_ref(), rules::CHECK_TABLES) {
        let host = carries_since(carried.as_ref(), rules::HOST_ADAPTERS);
        inputs.check_tables = tree.read_check_tables(host)?;
    }
    if needs(Input::Skills) {
        inputs.skills = tree.read_skills()?;
    }
    let setup_file = tree.root.join("TEMPLATE-SETUP.md").is_file();
    // The bash holds the rule text to its budget from v0.13.1 on, the template's every item.
    if needs(Input::Budget) && carries_since(carried.as_ref(), rules::RULE_TEXT_BUDGET) {
        inputs.budget = tree.read_budget(setup_file)?;
    }
    // The bash holds the core scripts apart from the host from v0.13.1 on.
    if needs(Input::CoreScripts) && carries_since(carried.as_ref(), rules::CORE_BOUNDARY) {
        inputs.core_scripts = tree.read_core_scripts()?;
    }
    if needs(Input::SetupFile) {
        inputs.setup_file = setup_file;
    }
    if needs(Input::Generated) {
        let every = carries_since(carried.as_ref(), rules::CHECK_TABLES);
        inputs.generated = generated(&tree, &inputs.text_files, every);
    }
    read_by_git(&tree, &mut inputs, &needs, carried.as_ref())?;
    read_devcontainer(&tree, &mut inputs, &needs)?;
    read_traceability(&tree, &mut inputs, &needs, carried.as_ref())?;
    // While the setup file exists the identity rule is silent, so it reads nothing (check 13).
    if needs(Input::Identity) && !inputs.setup_file {
        inputs.identity = tree.read_identity()?;
    }
    let (findings, notes) = run_rules(&selected, &inputs, unplaced)?;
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
    })
}

/// The outcome of every rule turned on, carried out alike: the first refusal ends the run not
/// decided before any finding is printed (Q-1); else the findings and the notes of them all.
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

/// The text files that git's attributes mark `linguist-generated`, as the bash asks
/// `git check-attr --stdin` for them, a path a line, and reads its answer: a path git quotes is not
/// one. From v0.13.0 on, `generated_files` asks for every text file, which `docs/adr-refs` reads
/// too; before, `docs/prose-width` asked for its wide Markdown files alone, as without `every`. A
/// failure of git leaves the set empty, as the bash's `2>/dev/null` leaves it.
fn generated(
    tree: &Tree,
    text_files: &BTreeMap<String, Vec<u8>>,
    every: bool,
) -> std::collections::BTreeSet<String> {
    let mut paths = Vec::new();
    for (file, text) in text_files {
        if every || (file.ends_with(".md") && !rules::docs_prose_width::wide_lines(text).is_empty())
        {
            paths.extend_from_slice(file.as_bytes());
            paths.push(b'\n');
        }
    }
    if paths.is_empty() {
        return std::collections::BTreeSet::new();
    }
    let args = ["check-attr", "--stdin", "linguist-generated"];
    let answer = git::run_bytes_with_input(&tree.root, &args, &paths).unwrap_or_default();
    String::from_utf8_lossy(&answer)
        .lines()
        .filter_map(|line| {
            ["set", "true"].iter().find_map(|value| {
                line.strip_suffix(&format!(": linguist-generated: {value}"))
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

/// The Template release the README at `root` names, read through the tree as every command reads
/// the repository; none where the README is missing or its line names no release. `nuc branch`,
/// `nuc measure`, and `nuc sense` ask it alike; each decides what a refusal of the read means for
/// it.
fn template_release(root: &Path) -> Result<Option<Carried>, String> {
    let tree = Tree::new(root.to_path_buf())?;
    let readme = tree.read_checked(&root.join("README.md"))?;
    Ok(readme.and_then(|readme| rules::docs_template_release::carried(&readme)))
}

/// A tree whose README names a release before the earliest is not decided, whatever rules are
/// turned on (API-releases-decided-new-hooks-off §5).
fn refuse_before_earliest(carried: Option<Carried>) -> Result<(), String> {
    match carried {
        Some(Carried::Release(release)) if release < rules::EARLIEST => Err(format!(
            "README.md: template release v{release} is before v{}, the earliest whose checks this nuc ports — not decided",
            rules::EARLIEST
        )),
        _ => Ok(()),
    }
}

/// The findings of a rule that checks by the release on a tree whose README names none: those it
/// reports on every release it knows, which no release could take back. A finding is the same on
/// two releases when only its citations differ, as `uncited` strips them: the citation groups with
/// a section sign wherever they stand in the message, since a later release may cite a renamed
/// ADR. The message is the newest release's. Any other change of wording makes two findings: so
/// `docs/check-lists`, which words `inline`, `extra`, and `orphan` anew from v0.12.2 on and its
/// `orphan` again from v0.13.1 on, reports none of them here. The rules `hooks/pin`, `hooks/toml`,
/// and `devcontainer/nuc` return early below v0.12.0, and `docs/check-tables` below v0.13.0.
fn on_every_release(rule: &rules::Rule, inputs: &Inputs) -> Outcome {
    let runs: Vec<Outcome> = rules::RELEASES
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

/// The template release the tree carries, as its README's line names it: none for `unreleased`,
/// checked as the newest release. A README that names none is not decided, whatever rules are
/// turned on, unless the rule `reported` on, the Template release rule, fails the run on it: then a
/// rule that reads the release reports only what it reports on every release
/// (API-releases-decided-new-hooks-off §9). The outer none is that case, a release the README does
/// not name.
fn carried_release(
    carried: Option<Carried>,
    reported: bool,
) -> Result<Option<Option<Version>>, String> {
    match carried {
        Some(Carried::Unreleased) => Ok(Some(None)),
        None if reported => Ok(None),
        Some(Carried::Release(release)) => Ok(Some(Some(release))),
        None => Err(
            "README.md: no Template release line names the release the tree carries — not decided"
                .to_owned(),
        ),
    }
}

/// Every text file, and the targets of their relative links where `links` asks for them; the paths
/// that are no UTF-8, which no finding can name as the bash does.
fn read_text(
    tree: &Tree,
    inputs: &mut Inputs,
    links: bool,
    carried: Option<&rules::Carried>,
) -> Result<std::collections::BTreeSet<String>, String> {
    let pinned = if hooks_pinned(carried) {
        tree.read_pinned()?
    } else {
        std::collections::BTreeSet::new()
    };
    let text = tree.read_text_files(&pinned)?;
    inputs.text_files = text.files;
    if links {
        inputs.link_targets = tree.read_link_targets(&inputs.text_files, &inputs.adr)?;
    }
    Ok(text.unspelled)
}

/// What the rules of the area `traceability` read: the specification, the markers, and the
/// sensors, a host's among them where the release holds them.
fn read_traceability(
    tree: &Tree,
    inputs: &mut Inputs,
    needs: &dyn Fn(Input) -> bool,
    carried: Option<&rules::Carried>,
) -> Result<(), String> {
    if needs(Input::Specification) {
        inputs.specification = tree.read_specification()?;
    }
    if needs(Input::Markers) {
        inputs.markers = tree.read_markers()?;
    }
    // The bash holds the sensors of a host's subdirectory from v0.13.1 on.
    if needs(Input::Sensors) {
        let host = carries_since(carried, rules::HOST_ADAPTERS);
        inputs.sensors = tree.read_sensors(host)?;
    }
    Ok(())
}

/// The entries of git's index that `shell/mode` reads, as the bash's `git ls-files -s -z` lists
/// them for `scripts/*.sh` and `.agents/skills/*/*.sh`, whose `*` matches a `/` too: each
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

/// The rule keys a header of `scripts/check-docs.sh` lists, as the bash reads its own from template
/// release v0.10.0 on: up to the first line that opens with `set `, each line `#   <area>/<name>`,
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
    carried: Option<&rules::Carried>,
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
    if needs(Input::HookList) && hooks_pinned(carried) {
        inputs.hooks.list = tree.read_hook_list()?;
    }
    if needs(Input::HookBlobs) && hooks_pinned(carried) {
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
/// `main_merge_base` and `git show` read it from template release v0.10.0 on: a candidate that is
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

/// Whether the blob list pins the hooks, from template release v0.12.0 on, and for `unreleased` or
/// a README that names none, as the newest release (NUC-hooks-run-nuc §2): the files it pins are
/// left out of the text files, and the list and the hooks' blobs are read for the rules of
/// `scripts/check-hooks.sh`.
fn hooks_pinned(carried: Option<&rules::Carried>) -> bool {
    carries_since(carried, rules::HOOK_PINS)
}

/// Whether the tree is read as the bash of `release` or of a later one: from that release on, and
/// for `unreleased` or a README that names none, as the newest release.
fn carries_since(carried: Option<&rules::Carried>, release: Version) -> bool {
    match carried {
        Some(rules::Carried::Release(carried)) => *carried >= release,
        _ => true,
    }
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

/// `nuc explain <id>`: the reason of the rule (G-6).
fn explain(id: &str) -> Result<u8, String> {
    let (id, reason) = config::explanation(id)
        .or_else(|| crate::upgrade::find(id).map(|rule| (rule.id, rule.explain)))
        .ok_or_else(|| format!("no rule '{id}' is known to this nuc"))?;
    println!("{id}: {reason}");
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
            // A rule whose messages change at the newest release `nuc` knows.
            let named = inputs.carries_at_least(rules::HOOK_PINS);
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
            reads: &[],
            check,
        };
        let kept: Vec<String> = on_every_release(&rule, &Inputs::default())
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
            reads: &[],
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
