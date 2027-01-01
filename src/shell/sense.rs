//! `nuc sense <name>`: the report of a sensor of the template, as the bash sensor of the tree's
//! release writes it (API-sensors-ported-pass-take-ups). The shell reads `nuc.toml` as `nuc
//! check` does, the README's release line, and what the sensor needs from the tree and from git;
//! the sensor decides; the shell writes the report on the standard output and exits 0, or ends the
//! run not decided with the sensor's key (API-command-line-explains-clauses).

use std::env;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::config;
use crate::sense::{
    self, Refusal, action_refs, adr_text, backlog, binding_adrs, change, plain_rules,
    plan_frontier, release_notes, repo_settings, review_binding, revision_due, rule_load,
    tests_kept, work_measures,
};

use super::gh::Gh;
use super::tree::Tree;
use super::{FOUND, PASSED, git};

/// `nuc sense <name> [--repo <path>] [<argument>...]`: the report of the sensor on the repository
/// that contains `path`, or the directory `nuc` runs in, given the arguments the bash sensor takes.
/// The floor is asked first, then `nuc.toml` is judged before the name, so that a `nuc` too old
/// for the project says so whatever sensor it is asked for (G-5).
pub(super) fn run(name: &str, options: &[&str]) -> Result<u8, String> {
    let (repo, args) = match options {
        ["--repo", path, rest @ ..] => (Some(PathBuf::from(path)), rest),
        rest => (None, rest),
    };
    // `--repo` names the repository, as for every command; the bash's `--root` is refused, and so
    // is every other argument that reads as an option but the `--require` of `adr-text` and
    // `plain-rules`, as the bash refuses them. `binding-adrs` and `review-binding` read their own
    // options first, and refuse the rest by `sense::positional`, as the dispatch below does for
    // `tests-kept`, `adr-text`, and `plain-rules`; `release-notes` reads its `--since` and refuses
    // the rest; `action-refs` reads its `--require` and its options of nuc's own, and refuses the
    // rest (API-action-refs-forms-and-owners §7).
    let takes_require = [adr_text::SENSOR.name, plain_rules::SENSOR.name].contains(&name);
    let flag = |(at, arg): (usize, &&str)| {
        arg.starts_with('-') && !(takes_require && at == 0 && *arg == "--require")
    };
    let own_options = [
        action_refs::SENSOR.name,
        binding_adrs::SENSOR.name,
        review_binding::SENSOR.name,
        release_notes::SENSOR.name,
    ]
    .contains(&name);
    if !own_options && args.iter().enumerate().any(flag) {
        return Err(super::usage());
    }
    // A usage error of `action-refs` is refused before the repository is read, as the check above
    // refused an option the bash does not take.
    if name == action_refs::SENSOR.name
        && action_refs::parse(args).err() == Some(action_refs::Refused::Usage)
    {
        return Err(super::usage());
    }
    let start = match repo {
        Some(repo) => repo,
        None => {
            env::current_dir().map_err(|e| format!("the current directory is unreadable: {e}"))?
        }
    };
    let root = git::toplevel(&start)?;
    let sensed = sensed(root, name, args)?;
    write_report(&sensed.report)?;
    if let Some(failed) = &sensed.failed {
        // What failed stands on the standard error, where the bash writes it, and the run exits
        // 1, as a check with findings does.
        let _ = io::stderr().write_all(failed);
        return Ok(FOUND);
    }
    Ok(PASSED)
}

/// What a sensor reported: its report, the bash's standard output, and, where its `--require`
/// failed, what it writes on the standard error, which may be nothing.
pub(super) struct Sensed {
    pub(super) report: Vec<u8>,
    pub(super) failed: Option<Vec<u8>>,
}

/// The report of the sensor `name` on the repository at `root`, given the arguments the bash sensor
/// takes, or the refusal that ends the run not decided. `nuc sense` and `nuc gate` run a sensor
/// through it (API-gate-runs-lists-per-release §1).
pub(super) fn sensed(root: PathBuf, name: &str, args: &[&str]) -> Result<Sensed, String> {
    let tree = Tree::new(root)?;
    let placed = super::placed(&tree.root)?;
    // A test of existence, which reads nothing (Q-12): a runner is a release before the floor.
    let runner = tree.root.join(crate::check_lists::CHECK_ALL).is_file();
    // The floor is asked before `nuc.toml`, so that a tree below it is refused naming the nuc
    // that takes it up, whatever its `nuc.toml` says, or without one (API-floor-at-v0-16-0
    // §1); a name no sensor carries has no key to refuse it under, and is judged after the file.
    let found = sense::find(name);
    if let Some(sensor) = found {
        sense::floor(sensor, &placed, runner).map_err(|refusal| refusal.to_string())?;
    }
    let text = tree
        .read(&tree.root.join("nuc.toml"))
        .map_err(config::unreadable)?
        .ok_or_else(|| config::Refusal::Missing.to_string())?;
    config::read(&text, super::running()).map_err(|refusal| refusal.to_string())?;
    let Some(sensor) = found else {
        return Err(format!(
            "{name}: no sensor nuc ports — it ports {} — not decided [{}]",
            sense::ALL
                .iter()
                .map(|sensor| sensor.name)
                .collect::<Vec<_>>()
                .join(", "),
            sense::UNKNOWN
        ));
    };
    sense::release(sensor, &placed, runner).map_err(|refusal| refusal.to_string())?;
    let passed = |report| Sensed {
        report,
        failed: None,
    };
    if sensor.name == repo_settings::SENSOR.name {
        return repo_settings(&tree, args).map(passed);
    }
    refuse_environment(sensor.name, &tree.root)?;
    if sensor.name == action_refs::SENSOR.name {
        let (require, own) = action_refs::parse(args).map_err(|refused| match refused {
            action_refs::Refused::Usage => super::usage(),
            action_refs::Refused::Require(value) => Refusal {
                sensor: sensor.name,
                reason: "require",
                message: format!("'--require' takes 'major-tag' or 'sha', not '{value}'"),
            }
            .to_string(),
        })?;
        let outcome = action_refs(&tree, require, own).map_err(|refusal| refusal.to_string())?;
        return Ok(Sensed {
            report: outcome.report,
            failed: outcome.failed,
        });
    }
    if sensor.name == binding_adrs::SENSOR.name {
        let parsed = binding_adrs::parse(args).ok_or_else(super::usage)?;
        if !parsed.adrs.is_empty() {
            return named_adrs(&tree, &parsed.adrs).map(passed);
        }
        let report = binding_adrs(&tree, &parsed).map_err(|refusal| refusal.to_string())?;
        return Ok(passed(report));
    }
    if sensor.name == review_binding::SENSOR.name {
        let parsed = review_binding::parse(args).ok_or_else(super::usage)?;
        return review_binding(&tree, &parsed).map_err(|refusal| refusal.to_string());
    }
    if [plain_rules::SENSOR.name, adr_text::SENSOR.name].contains(&sensor.name) {
        return required(&tree, sensor.name, args);
    }
    if sensor.name == release_notes::SENSOR.name {
        let since = release_notes::parse(args).ok_or_else(super::usage)?;
        let mut repo = SensorGit::new(&tree, release_notes::SENSOR.name);
        let report =
            release_notes::report(&mut repo, since).map_err(|refusal| refusal.to_string())?;
        return Ok(passed(report));
    }
    let report = match (sensor.name, args) {
        ("work-measures", []) => {
            let mut repo = SensorGit::new(&tree, work_measures::SENSOR.name);
            work_measures::report(&mut repo)
        }
        ("backlog", []) => backlog(&tree),
        ("citations", []) => citations(&tree),
        ("plan-frontier", []) => plan_frontier(&tree),
        ("revision-due", []) => revision_due(&tree),
        ("rule-load", []) => rule_load(&tree),
        ("tests-kept", _) => {
            let change = sense::positional(args, 2).ok_or_else(super::usage)?;
            tests_kept(&tree, change)
        }
        _ => return Err(super::usage()),
    }
    .map_err(|refusal| refusal.to_string())?;
    Ok(passed(report))
}

/// The report of `plain-rules` or `adr-text`, each of which takes an optional `--require` before
/// its base and head. A failed `--require` writes the report on the standard output, as the bash
/// of `plain-rules` does, and nothing on the standard error (API-adr-text-holds-accepted-text §8).
fn required(tree: &Tree, name: &str, args: &[&str]) -> Result<Sensed, String> {
    let (flag, rest) = args.split_at(usize::from(args.first() == Some(&"--require")));
    let change = sense::positional(rest, 2).ok_or_else(super::usage)?;
    let (report, failed) = if name == adr_text::SENSOR.name {
        let outcome =
            adr_text(tree, !flag.is_empty(), change).map_err(|refusal| refusal.to_string())?;
        (outcome.report, outcome.failed)
    } else {
        let args = [flag, change].concat();
        let outcome = plain_rules(tree, &args).map_err(|refusal| refusal.to_string())?;
        (outcome.report, outcome.failed)
    };
    Ok(Sensed {
        report,
        failed: failed.then(Vec::new),
    })
}

/// Not decided, `:environment`, where the caller's environment names a command git would run that
/// nuc's git does not see (SEC-repository-commands-neutralized-in-submodules).
fn refuse_environment(sensor: &'static str, root: &Path) -> Result<(), String> {
    let refuse = |message: String| {
        Refusal {
            sensor,
            reason: sense::ENVIRONMENT,
            message: unwrapped(message),
        }
        .to_string()
    };
    match git::environment_driver(root).map_err(refuse)? {
        Some(why) => Err(refuse(why)),
        None => Ok(()),
    }
}

/// The report written on the standard output.
fn write_report(report: &[u8]) -> Result<(), String> {
    io::stdout()
        .write_all(report)
        .and_then(|()| io::stdout().flush())
        .map_err(|e| format!("the report could not be written: {e}"))
}

/// What `action-refs` needs: the workflows as the bash's globs list them, `*.yml` and then
/// `*.yaml`, each in the order of its bytes, with their texts; and `.github/dependabot.yml` where
/// it is a file. An entry the glob lists that is no file, such as a directory, has no line to read.
/// With `--files`, only the workflows `git ls-files -- <pathspec>…` lists are read
/// (API-action-refs-forms-and-owners §1).
fn action_refs(
    tree: &Tree,
    require: Option<action_refs::Form>,
    own: action_refs::Own,
) -> Result<action_refs::Outcome, Refusal> {
    let sensor = action_refs::SENSOR.name;
    let refuse = |message: String| Refusal {
        sensor,
        reason: "file",
        message: unwrapped(message),
    };
    let dir = tree.root.join(action_refs::WORKFLOWS);
    let names = tree.list(&dir).map_err(refuse)?;
    let mut workflows = Vec::new();
    for suffix in [".yml", ".yaml"] {
        for name in &names {
            if !name.starts_with('.') && name.ends_with(suffix) {
                workflows.push(name.clone());
            }
        }
    }
    if !own.files.is_empty() {
        let mut args = vec!["ls-files", "-z", "--"];
        args.extend(own.files.iter().map(String::as_str));
        let listed = git::run_bytes(&tree.root, &args).map_err(|why| Refusal {
            sensor,
            reason: "git",
            message: unwrapped(format!("git cannot list the workflows of --files: {why}")),
        })?;
        let listed: Vec<&[u8]> = listed.split(|&b| b == 0).collect();
        workflows.retain(|name| {
            let relative = format!("{}/{name}", action_refs::WORKFLOWS);
            listed.contains(&relative.as_bytes())
        });
    }
    if workflows.is_empty() {
        return Ok(action_refs::Outcome {
            report: action_refs::no_workflow(),
            failed: None,
        });
    }
    // The bytes as grep reads them; a file with a NUL byte, which grep reads as binary, is not
    // decided.
    let read = |relative: &str| tree.read_file(relative).map_err(refuse);
    let mut count = action_refs::Count::new(own);
    for name in &workflows {
        let relative = format!("{}/{name}", action_refs::WORKFLOWS);
        if let Some(text) = read(&relative)? {
            action_refs::read(&mut count, &relative, &text, require);
        }
    }
    let keeps = action_refs::keeps_actions(read(action_refs::DEPENDABOT)?.as_deref());
    Ok(action_refs::outcome(count, require, keeps))
}

/// What `revision-due` needs: the overview where it is a file, the commit that set the date, the
/// count of the changes outside `docs/` since, and where the revision is due, the entries they
/// touched that still exist; git asked as the bash asks it. The shell lists the changes, and the
/// core asks it which a closed spec covers through `revision_due::History`; the entries are those
/// of the changes it counts.
fn revision_due(tree: &Tree) -> Result<Vec<u8>, Refusal> {
    let refuse = |reason| {
        move |message: String| Refusal {
            sensor: revision_due::SENSOR.name,
            reason,
            message: unwrapped(message),
        }
    };
    let undecided = refuse("git");
    let overview_path = tree.root.join(revision_due::OVERVIEW);
    let overview = if overview_path.is_file() {
        tree.read_checked(&overview_path)
            .map_err(refuse("file"))?
            .map(String::into_bytes)
    } else {
        None
    };
    let line = revision_due::read(overview.as_deref())?;
    let root = &tree.root;
    let range = revision_range(root, line.date.as_deref())?;
    let none = revision_due::LeftOut::default();
    let Some(range) = range else {
        return Ok(revision_due::report(&line, 0, &none, &[]));
    };
    let outside_docs = revision_due::OUTSIDE_DOCS;
    let mut history = SensorGit::new(tree, revision_due::SENSOR.name);
    let changes =
        revision_due::History::rev_list(&mut history, &["--no-merges"], &range, &outside_docs)?;
    let left = revision_due::left_out(&range, &changes, &mut history)?;
    let counted = revision_due::counted(&changes, &left);
    let count = counted.len() as u64;
    if !revision_due::is_due(&line, count) {
        return Ok(revision_due::report(&line, count, &left, &[]));
    }
    // The changes counted, one a line, as `printf '%s\n'` writes them to `git log --stdin`.
    let input: Vec<u8> = counted
        .iter()
        .flat_map(|commit| [commit.as_bytes(), b"\n"].concat())
        .collect();
    let mut args = vec![
        "log",
        "--no-walk=unsorted",
        "--stdin",
        "--name-only",
        "--format=%x01",
        "--",
    ];
    args.extend(outside_docs);
    let log = git::run_bytes_with_input(root, &args, &input).map_err(undecided)?;
    Ok(revision_due::report(
        &line,
        count,
        &left,
        &existing_scopes(root, &log),
    ))
}

/// The top-level entries of `revision-due` from its log of the changes it counts, those that still
/// exist.
fn existing_scopes(root: &Path, log: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    revision_due::scopes(log)
        .into_iter()
        .filter(|(_, entry)| exists(root, revision_due::scope_path(entry)))
        .collect()
}

/// The range the count of `revision-due` reads: all of HEAD where the line names no date, the
/// commits after the one that set the date otherwise; none where there is no history or the date
/// is not committed yet.
fn revision_range(root: &Path, date: Option<&[u8]>) -> Result<Option<String>, Refusal> {
    let undecided = git_refusal(revision_due::SENSOR.name);
    let head = git::probe(root, &["rev-parse", "--verify", "-q", "HEAD"]).map_err(undecided)?;
    Ok(match (&head, date) {
        (None, _) => None,
        (Some(_), None) => Some("HEAD".to_owned()),
        (Some(_), Some(date)) => {
            let pattern = revision_due::anchor_pattern(date);
            let pattern = String::from_utf8(pattern).expect("the date is ASCII");
            // A textconv driver on the overview has the bash's `-G` search what it prints.
            let drivers = diff_drivers(root, revision_due::SENSOR.name)?;
            let overview = [revision_due::OVERVIEW.as_bytes()];
            refuse_driven(root, revision_due::SENSOR.name, &drivers, &overview, true)?;
            // No textconv driver of the repository runs on the diffs `-G` reads (Q-7): the bash's
            // git would run one, so on a repository that sets one for the overview the two may
            // find another commit.
            let log = git::diff(
                root,
                &[],
                git::Diff::Log,
                &[
                    "--reverse",
                    "--format=%H",
                    &format!("-G{pattern}"),
                    "HEAD",
                    "--",
                    revision_due::OVERVIEW,
                ],
            )
            .map_err(undecided)?;
            String::from_utf8(log)
                .map_err(|_| undecided("git log wrote no UTF-8".to_owned()))?
                .lines()
                .next()
                .filter(|anchor| !anchor.is_empty())
                .map(|anchor| format!("{anchor}..HEAD"))
        }
    })
}

/// The change a sensor reads, as `resolve_change` resolves it: the base and the head as named,
/// and whether the change ends in the working tree.
struct Change {
    base: String,
    head: String,
    worktree: bool,
}

/// The change as `resolve_change` resolves it, or the report where there is nothing to compare; a
/// base or head that resolves to no commit is refused.
fn resolve_change(
    root: &Path,
    sensor: &'static str,
    label: &str,
    base: Option<&str>,
    head: Option<&str>,
) -> Result<Result<Change, Vec<u8>>, Refusal> {
    let undecided = git_refusal(sensor);
    let given = change::given(base, head);
    let head = given.head.to_owned();
    let base = match given.base {
        Some(base) => Some(base.to_owned()),
        None => git::main_merge_base(root, &head).map_err(undecided)?,
    };
    let Some(base) = base else {
        return Ok(Err(change::nothing_to_compare(label)));
    };
    for reference in [&base, &head] {
        let verified = git::probe(
            root,
            &[
                "rev-parse",
                "--verify",
                "-q",
                &format!("{reference}^{{commit}}"),
            ],
        )
        .map_err(undecided)?;
        if verified.is_none() {
            return Err(change::unresolved(sensor, reference));
        }
    }
    Ok(Ok(Change {
        base,
        head,
        worktree: given.worktree,
    }))
}

/// A refusal of the sensor keyed `git`, for git that could not be run or failed.
fn git_refusal(sensor: &'static str) -> impl Fn(String) -> Refusal + Copy {
    move |message| Refusal {
        sensor,
        reason: "git",
        message: unwrapped(message),
    }
}

/// What `tests-kept` needs, given the base and the head it reads: the change, its deletions and
/// renames, and its diff without the paths that carry the markers as data; git asked as the bash
/// asks it, and never through a textconv driver or an external diff of the repository (Q-7). A tree
/// held to the list `nuc` carries has every form of a Rust `ignore` read
/// (API-tests-kept-reads-every-ignore).
fn tests_kept(tree: &Tree, change: &[&str]) -> Result<Vec<u8>, Refusal> {
    let (base, head) = (change.first().copied(), change.get(1).copied());
    let root = &tree.root;
    let sensor = tests_kept::SENSOR.name;
    let undecided = git_refusal(sensor);
    let (base, head) = match resolve_change(root, sensor, tests_kept::LABEL, base, head)? {
        Ok(change) => (change.base, change.head),
        Err(report) => return Ok(report),
    };
    let commit = |reference: &str, short: bool| {
        let named = format!("{reference}^{{commit}}");
        let args: &[&str] = if short {
            &["rev-parse", "--short", reference]
        } else {
            &["rev-parse", &named]
        };
        git::run(root, args)
            .map(|out| out.trim_end().to_owned())
            .map_err(undecided)
    };
    if commit(&base, false)? == commit(&head, false)? {
        return Ok(tests_kept::same_commit());
    }
    // The paths stand as git holds them, unquoted, so that the plan's are read as such and each
    // finding names its path as the markers do.
    let name_status = git::diff(
        root,
        &["core.quotePath=false"],
        git::Diff::Diff,
        &["--name-status", "-M", "--diff-filter=DR", &base, &head],
    )
    .map_err(undecided)?;
    let mut args = vec!["-U0", "--no-color", &base, &head, "--", "."];
    args.extend(tests_kept::LEFT_OUT);
    let diff =
        git::diff(root, &["core.quotePath=false"], git::Diff::Diff, &args).map_err(undecided)?;
    refuse_driven_markers(root, &base, &head, &diff)?;
    let mut findings = tests_kept::removals(&name_status);
    findings.extend(tests_kept::markers(&diff)?);
    Ok(tests_kept::report(
        &commit(&base, true)?,
        &commit(&head, true)?,
        &findings,
    ))
}

/// Refused where the bash's git reads the hunks of a path of the change through a driver of the
/// repository, or prints the hunks of a submodule the change moves. Every path's hunks decide: the
/// bash's awk takes any line that starts with `+++ ` for the head of a file, and an added line
/// that starts with `++ ` reads so, whatever the extension of the path it is added to.
fn refuse_driven_markers(root: &Path, base: &str, head: &str, diff: &[u8]) -> Result<(), Refusal> {
    let sensor = tests_kept::SENSOR.name;
    let drivers = diff_drivers(root, sensor)?;
    refuse_moved_submodule(sensor, &drivers, diff)?;
    if !drivers.any() {
        return Ok(());
    }
    let mut args = vec!["-z", "--name-only", "--no-renames", base, head, "--", "."];
    args.extend(tests_kept::LEFT_OUT);
    let changed = git::diff(root, &[], git::Diff::Diff, &args).map_err(git_refusal(sensor))?;
    let paths: Vec<&[u8]> = changed
        .split(|&b| b == 0)
        .filter(|path| !path.is_empty())
        .collect();
    refuse_driven(root, sensor, &drivers, &paths, false)
}

/// What `plain-rules` needs: the change; the files of rules it touches, each with its text and the
/// lines the change adds; and the glossary and the ADR index as the change has them.
fn plain_rules(tree: &Tree, args: &[&str]) -> Result<plain_rules::Outcome, Refusal> {
    let root = &tree.root;
    let sensor = plain_rules::SENSOR.name;
    let undecided = git_refusal(sensor);
    let (require, args) = match args {
        ["--require", rest @ ..] => (true, rest),
        rest => (false, rest),
    };
    let (base, head) = (args.first().copied(), args.get(1).copied());
    let change = match resolve_change(root, sensor, plain_rules::LABEL, base, head)? {
        Ok(change) => change,
        Err(report) => {
            return Ok(plain_rules::Outcome {
                report,
                failed: false,
            });
        }
    };
    let short = |reference: &str| {
        git::run(root, &["rev-parse", "--short", reference])
            .map(|out| out.trim_end().to_owned())
            .map_err(undecided)
    };
    let range = if change.worktree {
        format!("{}..working tree", short(&change.base)?)
    } else {
        format!("{}..{}", short(&change.base)?, short(&change.head)?)
    };
    let files = rule_files(tree, &change)?;
    let glossary = change_file(tree, &change, "docs/GLOSSARY.md")?.unwrap_or_default();
    let index = change_file(tree, &change, "docs/adr/README.md")?.unwrap_or_default();
    let mut history = SensorGit {
        change: Some(&change),
        ..SensorGit::new(tree, sensor)
    };
    plain_rules::report(&range, &files, (&glossary, &index), require, &mut history)
}

/// A file as the change has it, as `change_file` reads it: in the working tree where the change
/// ends there, else at the head; none where it has no such file. A NUL byte, which the
/// bash's command substitution drops, is not decided (Q-1).
fn change_file(tree: &Tree, change: &Change, path: &str) -> Result<Option<Vec<u8>>, Refusal> {
    let bytes = if change.worktree {
        tree.read_file(path).map_err(file_refusal)?
    } else {
        git::blob_at(&tree.root, &change.head, path)
            .map_err(git_refusal(plain_rules::SENSOR.name))?
    };
    bytes.map(|bytes| without_nul(path, bytes)).transpose()
}

/// A refusal of `plain-rules` keyed `file`.
fn file_refusal(message: String) -> Refusal {
    Refusal {
        sensor: plain_rules::SENSOR.name,
        reason: "file",
        message: unwrapped(message),
    }
}

/// The bytes of a file the sensor reads, refused where they hold a NUL byte (Q-1).
fn without_nul(path: &str, bytes: Vec<u8>) -> Result<Vec<u8>, Refusal> {
    if bytes.contains(&0) {
        return Err(file_refusal(format!(
            "{path}: a NUL byte, which the bash does not read as the other bytes"
        )));
    }
    Ok(bytes)
}

/// The active filters for the sensor, as [`git::filters`] reads them: an active driver whose name
/// `-c` cannot carry is not decided, `:filter`.
fn neutralized_filters(root: &Path, sensor: &'static str) -> Result<git::Filters, Refusal> {
    git::filters(root)
        .map_err(git_refusal(sensor))?
        .map_err(|message| Refusal {
            sensor,
            reason: "filter",
            message,
        })
}

/// The diff drivers of the repository's configuration, read once a run for the sensor
/// (SEC-repository-commands-neutralized-in-submodules).
fn diff_drivers(root: &Path, sensor: &'static str) -> Result<git::DiffDrivers, Refusal> {
    git::configured_diff_drivers(root).map_err(git_refusal(sensor))
}

/// The diff drivers, read on the first call of a run and kept in `cache`.
fn cached<'c>(
    cache: &'c mut Option<git::DiffDrivers>,
    root: &Path,
    sensor: &'static str,
) -> Result<&'c git::DiffDrivers, Refusal> {
    match cache {
        Some(drivers) => Ok(drivers),
        None => Ok(cache.insert(diff_drivers(root, sensor)?)),
    }
}

/// Refused where the bash's git reads one of the paths, each one whose hunks decide the report,
/// through a driver of the repository: where `diff.external` is set, or where its `diff`
/// attribute names a driver with a textconv or a diff command. Where `log` says the paths are read
/// by `git log -G`, only a textconv driver counts: it runs neither an external diff nor a diff
/// command. A value of the attribute counts as [`git::attributes`] reads it.
fn refuse_driven(
    root: &Path,
    sensor: &'static str,
    drivers: &git::DiffDrivers,
    paths: &[&[u8]],
    log: bool,
) -> Result<(), Refusal> {
    let refuse = |path: &[u8], through: String| Refusal {
        sensor,
        reason: sense::DRIVER,
        message: format!(
            "{}: its diff decides the report, and the bash's git reads it through {through}",
            String::from_utf8_lossy(path)
        ),
    };
    if drivers.external
        && !log
        && let Some(path) = paths.first()
    {
        return Err(refuse(path, "diff.external".to_owned()));
    }
    let active: std::collections::BTreeSet<&[u8]> = if log {
        drivers.textconv.iter().map(Vec::as_slice).collect()
    } else {
        drivers
            .textconv
            .iter()
            .chain(&drivers.command)
            .map(Vec::as_slice)
            .collect()
    };
    if active.is_empty() || paths.is_empty() {
        return Ok(());
    }
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path);
        input.push(0);
    }
    let attrs = git::run_bytes_with_input(root, &["check-attr", "-z", "--stdin", "diff"], &input)
        .map_err(git_refusal(sensor))?;
    // The attributes the caller's environment has git read as well, for a path the index lacks.
    let theirs = git::attributes_under_caller(root, &["diff"], &input)
        .map_err(git_refusal(sensor))?
        .unwrap_or_default();
    for attrs in [&attrs, &theirs] {
        for attribute in git::attributes(attrs) {
            if active.contains(attribute.value) {
                return Err(refuse(
                    attribute.path,
                    format!(
                        "the diff driver '{}'",
                        String::from_utf8_lossy(attribute.value)
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// Refused where the patch moves a submodule and the configuration's `diff.submodule` has the
/// bash's git print the submodule's own hunks, which `nuc`'s `short` leaves out.
fn refuse_moved_submodule(
    sensor: &'static str,
    drivers: &git::DiffDrivers,
    diff: &[u8],
) -> Result<(), Refusal> {
    match sense::moved_submodule(diff).filter(|_| drivers.submodule) {
        Some(path) => Err(Refusal {
            sensor,
            reason: sense::DRIVER,
            message: format!(
                "{}: a submodule the change moves, whose own hunks the bash's git prints under \
                 the configuration's diff.submodule",
                String::from_utf8_lossy(&path)
            ),
        }),
        None => Ok(()),
    }
}

/// A file of rules under an active driver is not decided: the bash's git reads it through the
/// filter, nuc's would read it raw, and the two can tell another change.
fn refuse_filtered_rule_files(filters: &git::Filters) -> Result<(), Refusal> {
    match filters
        .paths
        .iter()
        .find(|path| plain_rules::is_rule_file(path))
    {
        Some(path) => Err(Refusal {
            sensor: plain_rules::SENSOR.name,
            reason: "filter",
            message: format!(
                "{}: its attributes name a filter, through which the bash's git reads it",
                String::from_utf8_lossy(path)
            ),
        }),
        None => Ok(()),
    }
}

/// The untracked files `ls-files` names, unquoted, where the change ends in the working tree.
fn untracked(root: &Path, change: &Change, sensor: &'static str) -> Result<Vec<u8>, Refusal> {
    if !change.worktree {
        return Ok(Vec::new());
    }
    let args = [
        "-c",
        "core.quotePath=false",
        "ls-files",
        "--others",
        "--exclude-standard",
    ];
    git::run_bytes(root, &args).map_err(git_refusal(sensor))
}

/// Refused where rename detection could pair a file of rules otherwise than the bash's git does.
/// Its candidates for the new side of a rename are the paths the change adds, whatever their
/// content. git hashes one under a neutralized filter as its raw bytes, where the bash's git hashes
/// the bytes its filter cleans. So such a path can take or leave the old path a file of rules the
/// change adds would pair with: the file then reads with every line added, or only with its diff's,
/// and `--require` can pass where the bash fails. That needs an old side, a path the change deletes
/// or renames, and on the new side both a file of rules and a path under an active filter; a
/// modified path is no candidate. Both listings name the same paths on either side, since whether
/// a path is added or deleted does not depend on its content.
fn refuse_filtered_renames(diff: &[u8], filters: &git::Filters) -> Result<(), Refusal> {
    let listing = plain_rules::new_sides(diff);
    if !listing.sources {
        return Ok(());
    }
    let added = listing.added;
    let filtered = added.iter().find(|path| filters.paths.contains(*path));
    let rules = added.iter().any(|path| plain_rules::is_rule_file(path));
    match filtered {
        Some(path) if rules => Err(Refusal {
            sensor: plain_rules::SENSOR.name,
            reason: "filter",
            message: format!(
                "{}: added under a filter beside a file of rules the change adds, whose rename \
                 git would find through the bytes the filter cleans",
                String::from_utf8_lossy(path)
            ),
        }),
        _ => Ok(()),
    }
}

/// The files of rules the change touches, as `rule_stream` lists them, each with its text and the
/// lines the change adds: every line of an untracked file, else the lines of its diff. A file is
/// read only where the change adds a line to it, as the bash reads it. git is asked as the bash
/// asks it, renames found, but never through a textconv driver, an external diff, or a
/// filter of the repository or of a submodule (Q-7): the diffs of a change that ends in the
/// working tree neutralize every filter driver, refuse a file of rules under one, and leave
/// submodules out, whose own filters git would run to tell whether they are dirty.
fn rule_files(tree: &Tree, change: &Change) -> Result<Vec<plain_rules::RuleFile>, Refusal> {
    let root = &tree.root;
    let sensor = plain_rules::SENSOR.name;
    let undecided = git_refusal(sensor);
    let mut refs = vec![change.base.as_str()];
    if !change.worktree {
        refs.push(&change.head);
    }
    let mut submodules = Vec::new();
    let filters = if change.worktree {
        submodules.push("--ignore-submodules=all");
        let filters = neutralized_filters(root, sensor)?;
        refuse_filtered_rule_files(&filters)?;
        Some(filters)
    } else {
        None
    };
    // The keys that neutralize the filters, for each diff that may read the working tree.
    let unfiltered: Vec<&str> = filters
        .iter()
        .flat_map(|filters| &filters.keys)
        .map(String::as_str)
        .collect();
    let mut config = vec!["core.quotePath=false"];
    config.extend(&unfiltered);
    let mut args = submodules.clone();
    args.extend(["--name-status", "-M"]);
    args.extend(&refs);
    let diff = git::diff(root, &config, git::Diff::Diff, &args).map_err(undecided)?;
    if let Some(filters) = &filters {
        refuse_filtered_renames(&diff, filters)?;
    }
    let untracked = untracked(root, change, sensor)?;
    let mut options = submodules.clone();
    options.extend(["--no-color", "-U0", "-M"]);
    options.extend(&refs);
    let mut drivers = None;
    let mut files = Vec::new();
    for (path, from) in plain_rules::listed(&diff, &untracked) {
        if !plain_rules::is_rule_file(&path) {
            continue;
        }
        let path = spelled_for(sensor, &path)?;
        let from = spelled_for(sensor, &from)?;
        // Whether the change has the file, as `-f` or `git cat-file -e` asks, before it is read.
        let at_head = if change.worktree {
            if !root.join(&path).is_file() {
                continue;
            }
            None
        } else {
            match git::blob_at(root, &change.head, &path).map_err(undecided)? {
                Some(bytes) => Some(bytes),
                None => continue,
            }
        };
        let tracked = !change.worktree
            || git::status_and_output(root, &["ls-files", "--error-unmatch", "--", &path])
                .map_err(undecided)?
                .0
                == 0;
        let (added, text) = if tracked {
            let drivers = cached(&mut drivers, root, sensor)?;
            let hunks = Hunks {
                config: &unfiltered,
                options: &options,
                drivers,
            };
            let added = rule_file_added(root, &hunks, &from, &path)?;
            if added.is_empty() {
                continue;
            }
            let text = match at_head {
                Some(bytes) => without_nul(&path, bytes)?,
                None => match change_file(tree, change, &path)? {
                    Some(text) => text,
                    None => continue,
                },
            };
            (added, text)
        } else {
            let Some(text) = change_file(tree, change, &path)? else {
                continue;
            };
            (plain_rules::every_line(&text), text)
        };
        if !added.is_empty() {
            files.push(plain_rules::RuleFile {
                path: path.into_bytes(),
                text,
                added,
            });
        }
    }
    Ok(files)
}

/// How `plain-rules` diffs a tracked file of rules: the configuration keys, the options before the
/// paths, and the diff drivers of the repository.
struct Hunks<'a> {
    config: &'a [&'a str],
    options: &'a [&'a str],
    drivers: &'a git::DiffDrivers,
}

/// The lines the change adds to a tracked file of rules, by the hunks of its diff, renamed from
/// `from` where that is not empty. The hunks of both paths decide which lines the report reads, so
/// where the bash's git reads them through a driver, the file is not decided.
fn rule_file_added(
    root: &Path,
    hunks: &Hunks,
    from: &str,
    path: &str,
) -> Result<std::collections::BTreeSet<usize>, Refusal> {
    let sensor = plain_rules::SENSOR.name;
    let decisive = [path.as_bytes(), from.as_bytes()];
    let decisive = &decisive[..if from.is_empty() { 1 } else { 2 }];
    refuse_driven(root, sensor, hunks.drivers, decisive, false)?;
    let mut args = hunks.options.to_vec();
    args.push("--");
    if !from.is_empty() {
        args.push(from);
    }
    args.push(path);
    let diff =
        git::diff(root, hunks.config, git::Diff::Diff, &args).map_err(git_refusal(sensor))?;
    plain_rules::added_lines(&diff)
}

/// What `binding-adrs` needs: the paths named, or the change and the paths it touches; the ADRs as
/// the change has them; and, for a file named with checks of its own,
/// the file and its diff. git is asked as the bash asks it, but
/// never through a textconv driver, an external diff, or a filter of the repository or of a
/// submodule (Q-7). Where the change ends in the working tree, the diffs neutralize every filter
/// driver of the repository and of each submodule checked out, whose status git asks under those
/// keys, and a path under a filter there that is stat-dirty or racily clean is not decided, since
/// the bash's git hashes it through the filter. A submodule not checked out is read under the
/// repository's own `ignore` settings, as the bash's git reads it.
fn binding_adrs(tree: &Tree, args: &binding_adrs::Args) -> Result<Vec<u8>, Refusal> {
    let root = &tree.root;
    let sensor = binding_adrs::SENSOR.name;
    let undecided = git_refusal(sensor);
    let mut unfiltered: Vec<String> = Vec::new();
    let (listing, change) = if args.named.is_empty() {
        let given = change::given(args.base, args.head);
        match resolve_change(root, sensor, binding_adrs::LABEL, args.base, args.head)? {
            Err(_) => (
                binding_adrs::Listing::Nothing,
                Change {
                    base: String::new(),
                    head: given.head.to_owned(),
                    worktree: given.worktree,
                },
            ),
            Ok(change) => {
                let (paths, keys) = changed_paths(root, &change)?;
                unfiltered = keys;
                let short = |reference: &str| {
                    git::run(root, &["rev-parse", "--short", reference])
                        .map(|out| out.trim_end().to_owned())
                        .map_err(undecided)
                };
                let range = if change.worktree {
                    format!("{}..working tree", short(&change.base)?)
                } else {
                    format!("{}..{}", short(&change.base)?, short(&change.head)?)
                };
                (binding_adrs::Listing::Changed { range, paths }, change)
            }
        }
    } else {
        let named = args.named.iter().map(|path| path.as_bytes().to_vec());
        (
            binding_adrs::Listing::Named(named.collect()),
            Change {
                base: String::new(),
                head: "HEAD".to_owned(),
                worktree: true,
            },
        )
    };
    // With nothing to compare, a head that names no commit has the bash's git read nothing at
    // it, and fail silently: no ADR, and no index.
    let unread = matches!(listing, binding_adrs::Listing::Nothing)
        && !change.worktree
        && git::status_and_output(
            root,
            &[
                "rev-parse",
                "--verify",
                "-q",
                &format!("{}^{{commit}}", change.head),
            ],
        )
        .map_err(undecided)?
        .0 != 0;
    let adrs = if !unread {
        adrs_of(tree, &change)?
    } else {
        Vec::new()
    };
    let mut record = binding_adrs::Record {
        adrs,
        worktree: change.worktree,
        ..binding_adrs::Record::default()
    };
    binding_adrs::refuse_split_names(&record)?;
    if !unread {
        record.index = shown(tree, &change, "docs/adr/README.md")?;
    }
    // The file of each ADR a proposed successor supersedes, read before the report.
    for path in binding_adrs::superseded(&record) {
        let spelled = spelled_for(sensor, &path)?;
        let file = shown(tree, &change, &spelled)?;
        record.superseded.insert(path, file);
    }
    // The file and the diff of each path the bash runs `checked` on, read before the report.
    let mut drivers = None;
    let mut diffs = binding_adrs::Diffs::new();
    for path in binding_adrs::checked_paths(&listing, &record) {
        // The hunks of a file named with checks decide whether it binds.
        let drivers = cached(&mut drivers, root, sensor)?;
        refuse_driven(root, sensor, drivers, &[&path], false)?;
        let spelled = spelled_for(sensor, &path)?;
        let file = shown(tree, &change, &spelled)?;
        let config: Vec<&str> = unfiltered.iter().map(String::as_str).collect();
        let mut args = vec!["--no-color", "-U0", "--no-renames", &change.base];
        if !change.worktree {
            args.push(&change.head);
        }
        args.extend(["--", &spelled]);
        let diff = git::diff(root, &config, git::Diff::Diff, &args).map_err(undecided)?;
        refuse_moved_submodule(sensor, drivers, &diff)?;
        diffs.insert(path, binding_adrs::Diffed { file, diff });
    }
    binding_adrs::report(args.form, &listing, &record, &diffs)
}

/// What `binding-adrs --adr <ID>...` prints: the sections of each ADR named, `docs/adr/<ID>.md` in
/// the working tree whatever its status, read as `--path` reads the ADRs. An ID that names no
/// such file is a usage error, and nothing is printed (API-binding-adrs-prints-compact §6).
fn named_adrs(tree: &Tree, ids: &[&str]) -> Result<Vec<u8>, String> {
    let change = Change {
        base: String::new(),
        head: "HEAD".to_owned(),
        worktree: true,
    };
    let mut adrs = Vec::new();
    for id in ids {
        let path = format!("{}/{id}.md", binding_adrs::DIR);
        let named = !id.contains(['/', '\\'])
            && crate::adr::is_category_name(&format!("{id}.md"))
            && tree.is_file_inside(&tree.root.join(&path))?;
        if !named {
            return Err(format!("--adr {id}: no ADR {path}; {}", super::usage()));
        }
        let text = shown(tree, &change, &path).map_err(|refusal| refusal.to_string())?;
        adrs.push(binding_adrs::Adr {
            path: path.into_bytes(),
            text,
            searched: false,
        });
    }
    Ok(binding_adrs::named_sections(&adrs))
}

/// The paths a change touches, as `git diff --name-only --no-renames` names them unquoted under
/// `core.quotePath=false`, with the untracked files where it ends in the working tree, sorted and
/// unique; and the keys that keep a diff against the working tree from running a filter.
fn changed_paths(root: &Path, change: &Change) -> Result<(Vec<Vec<u8>>, Vec<String>), Refusal> {
    let sensor = binding_adrs::SENSOR.name;
    let mut keys: Vec<String> = Vec::new();
    if change.worktree {
        keys = worktree_filter_keys(root, sensor)?;
    }
    let mut config = vec!["core.quotePath=false"];
    config.extend(keys.iter().map(String::as_str));
    let mut args = vec!["--name-only", "--no-renames", &change.base];
    if !change.worktree {
        args.push(&change.head);
    }
    let mut out = git::diff(root, &config, git::Diff::Diff, &args).map_err(git_refusal(sensor))?;
    if change.worktree {
        out.extend(untracked(root, change, sensor)?);
    }
    let mut paths: Vec<Vec<u8>> = crate::bash::read_lines(&out)
        .into_iter()
        .filter(|path| !path.is_empty())
        .map(<[u8]>::to_vec)
        .collect();
    paths.sort();
    paths.dedup();
    Ok((paths, keys))
}

/// The keys that keep git from running a filter of the repository or of a submodule checked out
/// below it, nested ones included, as [`git::filters`] reads each; refused where a tracked path
/// under an active filter of any of them may differ from its index to the bash's git, as
/// [`refuse_filtered_dirty`] finds it. git hands the keys a diff gets with `-c` to the status it
/// runs in each submodule checked out, so that the diff decides whether a submodule is dirty
/// under the effective `ignore` settings, as the bash's git decides it, and runs no filter (Q-7).
fn worktree_filter_keys(root: &Path, sensor: &'static str) -> Result<Vec<String>, Refusal> {
    let mut repos: Vec<(PathBuf, git::Filters)> = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(repo) = pending.pop() {
        let filters = neutralized_filters(&repo, sensor)?;
        for (path, dir) in git::checked_out_submodules(&repo).map_err(git_refusal(sensor))? {
            let Some(dir) = dir else {
                return Err(Refusal {
                    sensor,
                    reason: "submodule",
                    message: format!(
                        "{}: a submodule checked out whose path this platform cannot spell",
                        String::from_utf8_lossy(&path)
                    ),
                });
            };
            pending.push(dir);
        }
        repos.push((repo, filters));
    }
    let mut keys: Vec<String> = Vec::new();
    for (_, filters) in &repos {
        for key in &filters.keys {
            if !keys.contains(key) {
                keys.push(key.clone());
            }
        }
    }
    for (repo, filters) in repos {
        let within = git::Filters {
            keys: keys.clone(),
            paths: filters.paths,
        };
        let shown = repo.strip_prefix(root).unwrap_or(&repo).to_path_buf();
        refuse_filtered_dirty(&repo, &shown, &within)?;
    }
    Ok(keys)
}

/// Refused where a tracked path under an active filter may differ from the index to the bash's git,
/// which hashes it through the filter where nuc's runs none: one stat-dirty or racily clean, as
/// [`git::dirty_filtered`] finds it (SEC-repository-commands-neutralized-in-submodules). `shown` is
/// the repository's directory below the root, which the message names the path under.
fn refuse_filtered_dirty(repo: &Path, shown: &Path, filters: &git::Filters) -> Result<(), Refusal> {
    let sensor = binding_adrs::SENSOR.name;
    let why = match git::dirty_filtered(repo, filters).map_err(git_refusal(sensor))? {
        None => return Ok(()),
        Some((path, git::Dirty::Changed)) => (path, "changed in the working tree under a filter"),
        Some((path, git::Dirty::Racy)) => (
            path,
            "racily clean under a filter, its modification time no older than the index's",
        ),
    };
    let path = String::from_utf8_lossy(&why.0);
    let path = if shown.as_os_str().is_empty() {
        path.into_owned()
    } else {
        format!("{}/{path}", shown.display())
    };
    Err(Refusal {
        sensor,
        reason: "filter",
        message: format!(
            "{path}: {}, so the bash's git reads it through its filter",
            why.1
        ),
    })
}

/// The ADR files as the change has them, as `adr_list` lists them, with their bytes: in the
/// working tree each regular file directly in `docs/adr/` whose name the bash's glob matches
/// and holds no newline, as `find -type f` lists them, in byte order; else each the head lists
/// there, as `ADR_FILE_RE` matches the lines of `git ls-tree`. A file that is no blob at the head
/// reads as empty.
fn adrs_of(tree: &Tree, change: &Change) -> Result<Vec<binding_adrs::Adr>, Refusal> {
    let sensor = binding_adrs::SENSOR.name;
    let paths: Vec<(String, bool)> = if change.worktree {
        let dir = tree.root.join(binding_adrs::DIR);
        let names = tree
            .regular_files(&dir, &|name| crate::adr::is_category_name(name))
            .map_err(|message| Refusal {
                sensor,
                reason: "file",
                message: unwrapped(message),
            })?;
        // `find | while read` splits a name at its newline into paths that name no ADR.
        names
            .into_iter()
            .filter(|name| !name.contains('\n'))
            .map(|name| (format!("{}/{name}", binding_adrs::DIR), true))
            .collect()
    } else {
        // The entries with their modes, so that a symbolic link, which `git grep` skips, is no
        // successor; the tree and the names are those `ls-tree -r --name-only` reads.
        let ls_tree = git::run_bytes(
            &tree.root,
            &["ls-tree", "-r", &change.head, "--", "docs/adr/"],
        )
        .map_err(git_refusal(sensor))?;
        binding_adrs::listed_entries(&ls_tree)
            .into_iter()
            .map(|(path, regular)| Ok((spelled_for(sensor, &path)?, regular)))
            .collect::<Result<_, Refusal>>()?
    };
    paths
        .into_iter()
        .map(|(path, searched)| {
            let text = shown(tree, change, &path)?;
            Ok(binding_adrs::Adr {
                path: path.into_bytes(),
                text,
                searched,
            })
        })
        .collect()
}

/// A file as `binding-adrs` shows it, as `change_file` gives it: in the working tree as `cat`
/// reads it where it is a file, else at the head as `git show` shows a blob; empty where neither
/// has one. A NUL byte is not decided (Q-1).
fn shown(tree: &Tree, change: &Change, path: &str) -> Result<Vec<u8>, Refusal> {
    let sensor = binding_adrs::SENSOR.name;
    let bytes = if change.worktree {
        let at = tree.root.join(path);
        if at.is_file() {
            tree.read_bytes(&at).map_err(|message| Refusal {
                sensor,
                reason: "file",
                message: unwrapped(message),
            })?
        } else {
            None
        }
    } else {
        git::blob_at(&tree.root, &change.head, path).map_err(git_refusal(sensor))?
    };
    let bytes = bytes.unwrap_or_default();
    if bytes.contains(&0) {
        return Err(binding_adrs::with_nul(path));
    }
    Ok(bytes)
}

/// The lines of git's output as `while IFS= read -r` reads them.
fn lines_of(
    root: &Path,
    args: &[&str],
    undecided: impl Fn(String) -> Refusal,
) -> Result<Vec<Vec<u8>>, Refusal> {
    let out = git::run_bytes(root, args).map_err(undecided)?;
    Ok(output_lines(&out))
}

/// The lines of git's output, as `read` gives them.
fn output_lines(out: &[u8]) -> Vec<Vec<u8>> {
    crate::bash::read_lines(out)
        .into_iter()
        .map(<[u8]>::to_vec)
        .collect()
}

/// What `review-binding` needs: git asked as the bash asks it, in its order, through
/// [`SensorGit`]. A failed `--require` writes its report on the standard output, as `plain-rules`
/// does, and nothing on the standard error (API-review-binding-fails-unbound §4).
fn review_binding(tree: &Tree, args: &review_binding::Args) -> Result<Sensed, Refusal> {
    let sensor = review_binding::SENSOR.name;
    let change = match resolve_change(
        &tree.root,
        sensor,
        review_binding::LABEL,
        args.base,
        args.head,
    )? {
        Ok(change) => change,
        // With nothing to compare, the sensor cannot tell that the review binds the head, and
        // `--require` fails: a check that cannot decide never passes (Q-1).
        Err(report) => {
            return Ok(Sensed {
                report,
                failed: args.require.then(Vec::new),
            });
        }
    };
    let mut repo = SensorGit::new(tree, sensor);
    let outcome = review_binding::report(&mut repo, &change.base, &change.head)?;
    Ok(Sensed {
        report: outcome.report,
        failed: (args.require && outcome.unbound).then(Vec::new),
    })
}

/// What `adr-text` needs: the change, resolved as the other sensors of a range resolve it; the
/// core asks git the rest through `adr_text::Repo` (API-adr-text-holds-accepted-text).
fn adr_text(tree: &Tree, require: bool, change: &[&str]) -> Result<adr_text::Outcome, Refusal> {
    let sensor = adr_text::SENSOR.name;
    let (base, head) = (change.first().copied(), change.get(1).copied());
    let change = match resolve_change(&tree.root, sensor, adr_text::LABEL, base, head)? {
        Ok(change) => change,
        Err(report) => {
            return Ok(adr_text::Outcome {
                report,
                failed: false,
            });
        }
    };
    let mut repo = SensorGit::new(tree, sensor);
    adr_text::report(&mut repo, &change.base, &change.head, require)
}

/// git as the core of a sensor asks it, as the bash of that sensor asks it, for every core that
/// asks (API-sensors-ported-pass-take-ups), each refusal keyed `git` for the sensor it
/// answers. Its diffs never run a textconv driver or an external diff of the repository (Q-7); they
/// compare commits and read no working tree, so no filter runs. The diffstat keeps the colour the
/// repository's configuration gives it, since review-binding shows it as the bash's git writes it.
///
/// Each reading of git's exit stands in one helper, whatever sensor asks: [`Self::output`] refuses
/// any exit but 0, [`Self::succeeds`] and [`Self::text_if_succeeds`] read a failure as an answer,
/// [`Self::written`] reads the output whatever git exits with, as work-measures and release-notes
/// read the merges of main, and `merge_base` reads exit 1 without output as none.
struct SensorGit<'a> {
    tree: &'a Tree,
    sensor: &'static str,
    /// The change in which plain-rules reads the history of a project ADR.
    change: Option<&'a Change>,
}

impl<'a> SensorGit<'a> {
    /// The adapter for `sensor` on the repository of `tree`, given no change.
    fn new(tree: &'a Tree, sensor: &'static str) -> Self {
        Self {
            tree,
            sensor,
            change: None,
        }
    }

    /// A refusal of the sensor keyed `git`.
    fn refusal(&self) -> impl Fn(String) -> Refusal + Copy {
        git_refusal(self.sensor)
    }

    /// The change plain-rules gave.
    fn change(&self) -> &Change {
        self.change.expect("plain-rules gives its change")
    }

    /// The standard output of git, refused where git exits other than 0.
    fn output(&self, args: &[&str]) -> Result<Vec<u8>, Refusal> {
        git::run_bytes(&self.tree.root, args).map_err(self.refusal())
    }

    /// The lines of [`Self::output`], as `while IFS= read -r` reads them.
    fn lines(&self, args: &[&str]) -> Result<Vec<Vec<u8>>, Refusal> {
        self.output(args).map(|out| output_lines(&out))
    }

    /// The first line of [`Self::output`] as text, as a command substitution gives it.
    fn text(&self, args: &[&str]) -> Result<String, Refusal> {
        let out = self.output(args)?;
        String::from_utf8(crate::bash::substituted(&out).to_vec())
            .map_err(|_| self.refusal()(format!("git {} wrote no UTF-8", args.join(" "))))
    }

    /// The exit code of git and its standard output, whatever the code; refused only where git
    /// could not be run or was ended by a signal.
    fn status(&self, args: &[&str]) -> Result<(i32, Vec<u8>), Refusal> {
        git::status_and_output(&self.tree.root, args).map_err(self.refusal())
    }

    /// Whether git exits 0, for a call the bash tests by its status alone.
    fn succeeds(&self, args: &[&str]) -> Result<bool, Refusal> {
        Ok(self.status(args)?.0 == 0)
    }

    /// The output as a command substitution gives it where git exits 0, none where it exits
    /// otherwise, for a call the bash tests by its status and then reads.
    fn text_if_succeeds(&self, args: &[&str]) -> Result<Option<String>, Refusal> {
        let (code, out) = self.status(args)?;
        Ok((code == 0)
            .then(|| String::from_utf8_lossy(crate::bash::substituted(&out)).into_owned()))
    }

    /// The output of git, as the bash reads it whatever git exits with: nothing where git fails
    /// before it writes anything; not decided where it fails after.
    fn written(&self, args: &[&str]) -> Result<Vec<u8>, Refusal> {
        let (code, out) = self.status(args)?;
        if code != 0 && !out.is_empty() {
            return Err(self.refusal()(format!(
                "git {} exited {code} after it wrote its output",
                args.join(" ")
            )));
        }
        Ok(out)
    }

    /// The lines of [`Self::written`], as `mapfile -t` reads them, an unterminated last one kept.
    fn mapped(&self, args: &[&str]) -> Result<Vec<Vec<u8>>, Refusal> {
        let out = self.written(args)?;
        Ok(crate::bash::awk_lines(&out)
            .into_iter()
            .map(<[u8]>::to_vec)
            .collect())
    }

    /// The standard output of the diff `command` with `args`, with every guard, refused where git
    /// exits other than 0.
    fn diff(&self, command: git::Diff, args: &[&str]) -> Result<Vec<u8>, Refusal> {
        git::diff(&self.tree.root, &[], command, args).map_err(self.refusal())
    }

    /// The first line of the output, as `| head -n 1` within a command substitution gives it.
    fn first_line(out: &[u8]) -> Vec<u8> {
        crate::bash::sed_lines(out)
            .next()
            .unwrap_or_default()
            .to_vec()
    }

    /// The output of git where it exits 0, none where it exits 1 without output, as
    /// `merge-base --is-ancestor` and `rev-parse -q --verify` answer no; refused on any other exit.
    fn no_if_exit_1(&self, args: &[&str]) -> Result<Option<Vec<u8>>, Refusal> {
        match self.status(args)? {
            (0, out) => Ok(Some(out)),
            (1, out) if out.is_empty() => Ok(None),
            (code, _) => Err(self.refusal()(format!(
                "git {} exited {code}",
                args.join(" ")
            ))),
        }
    }

    /// The commit `git rev-parse -q --verify <rev>` names, by [`Self::no_if_exit_1`].
    fn commit_of(&self, rev: &str) -> Result<Option<String>, Refusal> {
        let out = self.no_if_exit_1(&["rev-parse", "-q", "--verify", rev])?;
        Ok(out.map(|out| String::from_utf8_lossy(crate::bash::substituted(&out)).into_owned()))
    }
}

/// The arguments of `git <command> <options> <range> [-- <pathspecs>]`.
fn ranged<'s>(
    command: &'s str,
    options: &[&'s str],
    range: &'s str,
    pathspecs: &[&'s str],
) -> Vec<&'s str> {
    let mut args = vec![command];
    args.extend(options);
    args.push(range);
    if !pathspecs.is_empty() {
        args.push("--");
        args.extend(pathspecs);
    }
    args
}

impl revision_due::History for SensorGit<'_> {
    fn rev_list(
        &mut self,
        options: &[&str],
        range: &str,
        pathspecs: &[&str],
    ) -> Result<Vec<String>, Refusal> {
        let out = self.output(&ranged("rev-list", options, range, pathspecs))?;
        crate::bash::read_lines(&out)
            .into_iter()
            .map(|line| {
                String::from_utf8(crate::bash::read_pair(line).0)
                    .map_err(|_| self.refusal()(format!("git rev-list {range} wrote no UTF-8")))
            })
            .collect()
    }

    fn log(
        &mut self,
        options: &[&str],
        range: &str,
        pathspecs: &[&str],
    ) -> Result<Vec<u8>, Refusal> {
        self.output(&ranged("log", options, range, pathspecs))
    }

    fn is_ancestor(&mut self, ancestor: &str, commit: &str) -> Result<bool, Refusal> {
        self.succeeds(&["merge-base", "--is-ancestor", ancestor, commit])
    }
}

impl plain_rules::History for SensorGit<'_> {
    fn commits(&mut self, path: &[u8]) -> Result<Vec<String>, Refusal> {
        let path = spelled_for(self.sensor, path)?;
        let change = self.change();
        let range = format!("{}..{}", change.base, change.head);
        crate::bash::read_lines(&self.output(&["rev-list", &range, "--", &path])?)
            .into_iter()
            .filter(|line| !line.is_empty())
            .map(|line| spelled_for(self.sensor, line))
            .collect()
    }

    fn file_at(&mut self, at: plain_rules::At, path: &[u8]) -> Result<Option<Vec<u8>>, Refusal> {
        let path = spelled_for(self.sensor, path)?;
        let rev = match at {
            plain_rules::At::Base => self.change().base.as_str(),
            plain_rules::At::Commit(commit) => commit,
        };
        git::blob_at(&self.tree.root, rev, &path)
            .map_err(self.refusal())?
            .map(|bytes| without_nul(&path, bytes))
            .transpose()
    }
}

impl review_binding::Repo for SensorGit<'_> {
    fn full(&mut self, rev: &str) -> Result<String, Refusal> {
        self.text(&["rev-parse", rev])
    }

    fn short(&mut self, rev: &str) -> Result<String, Refusal> {
        self.text(&["rev-parse", "--short", rev])
    }

    fn rev_list(&mut self, options: &[&str], range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        self.lines(&ranged("rev-list", options, range, &[]))
    }

    fn count(&mut self, options: &[&str], range: &str) -> Result<u64, Refusal> {
        let mut args = vec!["rev-list", "--count"];
        args.extend(options);
        args.push(range);
        let count = self.text(&args)?;
        count
            .parse()
            .map_err(|_| self.refusal()(format!("git rev-list --count wrote '{count}'")))
    }

    fn subject(&mut self, commit: &str) -> Result<Vec<u8>, Refusal> {
        let out = self.output(&["log", "-1", "--format=%h %s", commit])?;
        Ok(crate::bash::substituted(&out).to_vec())
    }

    fn stat(&mut self, from: &str, to: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        self.diff(git::Diff::Diff, &["--stat", from, to])
            .map(|out| output_lines(&out))
    }

    fn patch(&mut self, commit: &str, pathspecs: &[&str]) -> Result<Vec<u8>, Refusal> {
        let mut args = vec![
            "-r",
            "--root",
            "--no-commit-id",
            "-p",
            "-U0",
            "--no-color",
            commit,
            "--",
        ];
        args.extend(pathspecs);
        self.diff(git::Diff::DiffTree, &args)
    }

    fn outside_record(&mut self, commit: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        let mut args = vec![
            "-r",
            "--root",
            "--no-commit-id",
            "--name-only",
            commit,
            "--",
        ];
        args.extend(review_binding::OUTSIDE_RECORD);
        self.diff(git::Diff::DiffTree, &args)
            .map(|out| output_lines(&out))
    }

    fn file(&mut self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, Refusal> {
        if !self.succeeds(&["cat-file", "-e", &format!("{rev}:{path}")])? {
            return Ok(None);
        }
        git::blob_at(&self.tree.root, rev, path).map_err(self.refusal())
    }

    fn exists(&mut self, object: &str) -> Result<bool, Refusal> {
        self.succeeds(&["cat-file", "-e", object])
    }

    fn object(&mut self, rev: &str) -> Result<Option<String>, Refusal> {
        self.text_if_succeeds(&["rev-parse", rev])
    }
}

impl adr_text::Repo for SensorGit<'_> {
    fn commits(&mut self, range: &str) -> Result<Vec<String>, Refusal> {
        self.lines(&["rev-list", "--reverse", "--no-merges", range])?
            .into_iter()
            .map(|line| {
                String::from_utf8(line)
                    .map_err(|_| self.refusal()(format!("git rev-list {range} wrote no UTF-8")))
            })
            .collect()
    }

    fn message(&mut self, commit: &str) -> Result<Vec<u8>, Refusal> {
        self.output(&["log", "-1", "--format=%B", commit])
    }

    fn short(&mut self, rev: &str) -> Result<String, Refusal> {
        self.text(&["rev-parse", "--short", rev])
    }

    fn changes(&mut self, commit: &str) -> Result<Vec<u8>, Refusal> {
        self.diff(
            git::Diff::DiffTree,
            &[
                "-z",
                "--no-commit-id",
                "--no-renames",
                "-r",
                "--name-status",
                commit,
            ],
        )
    }

    fn file(&mut self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, Refusal> {
        if !self.succeeds(&["cat-file", "-e", &format!("{rev}:{path}")])? {
            return Ok(None);
        }
        git::blob_at(&self.tree.root, rev, path).map_err(self.refusal())
    }

    fn patch(&mut self, commit: &str, path: &str) -> Result<Vec<u8>, Refusal> {
        let literal = format!(":(literal){path}");
        self.diff(
            git::Diff::DiffTree,
            &[
                "-r",
                "--no-commit-id",
                "-p",
                "-U0",
                "--no-color",
                commit,
                "--",
                &literal,
            ],
        )
    }

    fn record(&mut self, rev: &str) -> Result<Vec<u8>, Refusal> {
        self.output(&["ls-tree", "-z", "--name-only", rev, "docs/adr/"])
    }
}

impl change::Log for SensorGit<'_> {
    fn log(&mut self, commit: &str, format: &str) -> Result<Vec<u8>, Refusal> {
        self.output(&["log", "-1", &format!("--format={format}"), commit])
    }
}

impl change::Merges for SensorGit<'_> {
    /// None where git exits 1 without output, finding none; not decided on any other exit.
    fn merge_base(&mut self, one: &str, other: &str) -> Result<Option<String>, Refusal> {
        let (code, out) = self.status(&["merge-base", one, other])?;
        match code {
            0 => Ok(Some(
                String::from_utf8_lossy(crate::bash::substituted(&out)).into_owned(),
            )),
            1 if out.is_empty() => Ok(None),
            _ => Err(self.refusal()(format!(
                "git merge-base {one} {other} exited {code}"
            ))),
        }
    }

    fn no_merges(&mut self, range: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        self.lines(&["rev-list", "--no-merges", range])
    }
}

impl work_measures::History for SensorGit<'_> {
    fn is_commit(&mut self, rev: &str) -> Result<bool, Refusal> {
        self.succeeds(&["rev-parse", "-q", "--verify", &format!("{rev}^{{commit}}")])
    }

    fn merges(&mut self, main: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        self.mapped(&[
            "log",
            "--first-parent",
            "--merges",
            "--format=%H %s",
            main,
            "--",
        ])
    }

    fn first_authored(&mut self, range: &str) -> Result<Vec<u8>, Refusal> {
        let out = self.output(&["log", "--reverse", "--format=%at", range])?;
        Ok(Self::first_line(&out))
    }
}

impl release_notes::History for SensorGit<'_> {
    fn is_tag(&mut self, name: &str) -> Result<bool, Refusal> {
        self.succeeds(&["rev-parse", "-q", "--verify", &format!("refs/tags/{name}")])
    }

    fn tags(&mut self) -> Result<Vec<Vec<u8>>, Refusal> {
        self.mapped(&["tag", "--list", "v*", "--sort=-v:refname"])
    }

    fn peeled(&mut self, name: &str) -> Result<Option<String>, Refusal> {
        self.commit_of(&format!("refs/tags/{name}^{{commit}}"))
    }

    fn head_is_commit(&mut self) -> Result<bool, Refusal> {
        Ok(self.commit_of("HEAD^{commit}")?.is_some())
    }

    fn parents(&mut self, commit: &str) -> Result<Vec<String>, Refusal> {
        let line = self.text(&["rev-list", "--parents", "-n", "1", commit, "--"])?;
        Ok(line.split(' ').skip(1).map(str::to_owned).collect())
    }

    fn merged_tags(&mut self) -> Result<Vec<Vec<u8>>, Refusal> {
        self.mapped(&["tag", "--merged", "HEAD", "--list", "v*"])
    }

    fn holds(&mut self, commit: &str) -> Result<bool, Refusal> {
        let args = ["merge-base", "--is-ancestor", commit, "HEAD"];
        Ok(self.no_if_exit_1(&args)?.is_some())
    }

    fn list_at(&mut self, rev: &str) -> Result<Option<Vec<u8>>, Refusal> {
        // An unborn `HEAD` names no commit, so it holds no list.
        if self.commit_of(&format!("{rev}^{{commit}}"))?.is_none() {
            return Ok(None);
        }
        git::file_at(&self.tree.root, rev, crate::budget::LIST).map_err(self.refusal())
    }

    fn merges_since(&mut self, since: &str) -> Result<Vec<Vec<u8>>, Refusal> {
        self.mapped(&[
            "log",
            "--reverse",
            "--first-parent",
            "--merges",
            "--format=%H %s",
            &format!("{since}..HEAD"),
            "--",
        ])
    }
}

/// What `citations` needs: the markers of the tree, as `traceability/coverage` reads them, the
/// record, and the base, whose blob list tells the `NUC-` ADRs the tests of `nuc` cite
/// (API-sensors-ported-pass-take-ups).
fn citations(tree: &Tree) -> Result<Vec<u8>, Refusal> {
    let refused = |reason: &'static str| {
        move |message: String| Refusal {
            sensor: crate::sense::citations::SENSOR.name,
            reason,
            message: unwrapped(message),
        }
    };
    let markers = tree.read_markers().map_err(refused("markers"))?;
    if let Some(why) = crate::traceability::unspaced(&markers) {
        return Err(refused("markers")(why));
    }
    let record = tree
        .read_adr(&tree.root.join("docs/adr"))
        .map_err(refused("file"))?;
    let base = tree.read_base().map_err(refused("file"))?;
    Ok(crate::sense::citations::report(&markers, &record, &base))
}

/// The report of the repository settings sensor, which takes no argument: nothing, and a note on
/// the standard error, on a tree without `.github/`; otherwise the script's calls of `gh`, the
/// repository first, and the text of `CONTRIBUTING.md`, handed to the core. It asks gh, not git's
/// diffs, so the caller's environment that names a command git would run on a diff refuses
/// nothing of it, as the script reported under it (API-sensors-ported-pass-take-ups).
fn repo_settings(tree: &Tree, args: &[&str]) -> Result<Vec<u8>, String> {
    if !args.is_empty() {
        return Err(super::usage());
    }
    reported_settings(tree).map_err(|refusal| refusal.to_string())
}

/// The report of [`repo_settings`], or its refusal.
fn reported_settings(tree: &Tree) -> Result<Vec<u8>, Refusal> {
    let refused = |reason: &'static str| {
        move |message: String| Refusal {
            sensor: repo_settings::SENSOR.name,
            reason,
            message: unwrapped(message),
        }
    };
    if !tree.has_adapter() {
        eprint!("{}", repo_settings::without_adapter_note());
        return Ok(Vec::new());
    }
    let not_installed = || refused(repo_settings::GH)(repo_settings::not_installed());
    let gh = Gh::new(&tree.root)
        .ok_or_else(not_installed)?
        .map_err(refused("git"))?;
    let root = tree.root.display().to_string();
    let view = gh
        .ask(&repo_settings::REPO_VIEW)
        .ok_or_else(not_installed)?;
    let repo = repo_settings::resolved(&view)
        .ok_or_else(|| refused(repo_settings::REPO)(repo_settings::unresolved(&root)))?;
    // The script's `sed` names nothing of a guide it cannot read, a directory or a file without
    // the right to read it; one that resolves outside the repository is not decided.
    let guide = tree.root.join("CONTRIBUTING.md");
    let contributing = if tree.is_file_inside(&guide).map_err(refused("file"))? {
        tree.read_bytes(&guide).ok().flatten()
    } else {
        None
    };
    let expected = repo_settings::expected(contributing.as_deref());
    let [rules, push, pvr, alerts, updates] = repo_settings::calls(&repo).map(|call| {
        let args: Vec<&str> = call.iter().map(String::as_str).collect();
        gh.ask(&args).unwrap_or_default()
    });
    Ok(repo_settings::report(
        &repo, &expected, &rules, &push, &pvr, &alerts, &updates,
    ))
}

/// What `backlog` needs: main, the first of the candidates that names a commit; the entries of
/// main's tree; and those each local branch that main does not hold adds after its merge base,
/// each with the text git shows of it.
fn backlog(tree: &Tree) -> Result<Vec<u8>, Refusal> {
    let root = &tree.root;
    let undecided = git_refusal(backlog::SENSOR.name);
    let Some(main) = first_commit(root, &backlog::MAINS).map_err(undecided)? else {
        return Ok(backlog::no_commit());
    };
    let dir = format!("{}/", backlog::DIR);
    let shown = |reference: &[u8], path: &[u8]| -> Result<Option<Vec<u8>>, Refusal> {
        // `git show` of a blob is its bytes; a path the commit lacks shows nothing, and an object
        // the clone lacks is not decided.
        git::blob_at(root, &spelled(reference)?, &spelled(path)?).map_err(undecided)
    };
    let mut entries = Vec::new();
    let mut on_main = std::collections::BTreeSet::new();
    for path in lines_of(
        root,
        &["ls-tree", "-r", "--name-only", main, "--", &dir],
        undecided,
    )? {
        if !backlog::is_entry(&path) {
            continue;
        }
        let title = backlog::title(shown(main.as_bytes(), &path)?.as_deref(), &path);
        on_main.insert(path.clone());
        entries.push(backlog::Entry {
            path,
            title,
            branch: None,
        });
    }
    let branches = lines_of(
        root,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads/"],
        undecided,
    )?;
    for branch in branches {
        if branch == b"main" {
            continue;
        }
        let name = spelled(&branch)?;
        let Some(base) = unmerged_base(root, &name, main).map_err(undecided)? else {
            continue;
        };
        let added = git::diff(
            root,
            &[],
            git::Diff::Diff,
            &[
                "--no-renames",
                "--name-only",
                "--diff-filter=A",
                &base,
                &name,
                "--",
                &dir,
            ],
        )
        .map_err(undecided)?;
        let added = output_lines(&added);
        for path in added {
            if !backlog::is_entry(&path) || on_main.contains(&path) {
                continue;
            }
            let title = backlog::title(shown(&branch, &path)?.as_deref(), &path);
            entries.push(backlog::Entry {
                path,
                title,
                branch: Some(branch.clone()),
            });
        }
    }
    Ok(backlog::report(main, &entries))
}

/// The first of the candidates that names a commit, as the bash tries them.
fn first_commit(root: &Path, candidates: &[&'static str]) -> Result<Option<&'static str>, String> {
    for candidate in candidates {
        let commit = format!("{candidate}^{{commit}}");
        if git::probe(root, &["rev-parse", "-q", "--verify", &commit])?.is_some() {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

/// The merge base of the branch with main, where main does not hold the branch and git finds one.
fn unmerged_base(root: &Path, branch: &str, main: &str) -> Result<Option<String>, String> {
    let (merged, _) = git::status_and_output(root, &["merge-base", "--is-ancestor", branch, main])?;
    if merged == 0 {
        return Ok(None);
    }
    let (code, base) = git::status_and_output(root, &["merge-base", main, branch])?;
    Ok((code == 0).then(|| String::from_utf8_lossy(&base).trim_end().to_owned()))
}

/// The bytes as text, where they are UTF-8: a branch or a path git names that is none is not
/// decided, since nuc hands git its arguments as text, and a name it would spell otherwise names
/// another object.
fn spelled(bytes: &[u8]) -> Result<String, Refusal> {
    spelled_for(backlog::SENSOR.name, bytes)
}

/// The bytes as text for the sensor, as [`spelled`] reads them.
fn spelled_for(sensor: &'static str, bytes: &[u8]) -> Result<String, Refusal> {
    String::from_utf8(bytes.to_vec()).map_err(|_| Refusal {
        sensor,
        reason: "name",
        message: format!(
            "'{}': a name git gives that is no UTF-8, which nuc cannot hand back to git",
            String::from_utf8_lossy(bytes)
        ),
    })
}

/// What `plan-frontier` needs: the tickets as `find` lists them, with their texts; the ticket
/// branches, local or remote; and which blockers of each are still files.
fn plan_frontier(tree: &Tree) -> Result<Vec<u8>, Refusal> {
    let root = &tree.root;
    let sensor = plan_frontier::SENSOR.name;
    let tickets = tree.read_tickets().map_err(|message| Refusal {
        sensor,
        reason: "file",
        message: unwrapped(message),
    })?;
    let refs = git::run_bytes(
        root,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/heads/ticket",
            "refs/remotes",
        ],
    )
    .map_err(git_refusal(sensor))?;
    let claims = plan_frontier::claims(&refs);
    let (mut placed, mut errors) = (Vec::new(), Vec::new());
    for (path, text) in &tickets {
        let ticket = match plan_frontier::read(path, text) {
            Ok(ticket) => ticket,
            Err(error) => {
                errors.push(error);
                continue;
            }
        };
        if claims.contains(ticket.branch.as_bytes()) {
            placed.push((ticket, plan_frontier::Place::Claimed));
            continue;
        }
        let open: Vec<Vec<u8>> = ticket
            .blockers
            .iter()
            .filter(|p| p.as_slice() != path.as_bytes() && is_file(root, p))
            .cloned()
            .collect();
        let place = if open.is_empty() {
            plan_frontier::Place::Frontier
        } else {
            plan_frontier::Place::Blocked(open)
        };
        placed.push((ticket, place));
    }
    plan_frontier::report(tickets.len(), &placed, &errors)
}

/// What `rule-load` needs, on a tree whose list `nuc` carries, without a comparison of any script
/// of the tree (API-sensors-ported-pass-take-ups, API-floor-at-v0-16-0 §7): `AGENTS.md`
/// where it is a file, as `-f` finds it; the report of `nuc`'s port of the binding ADRs sensor,
/// given the bash's arguments; and each skill the glob `.agents/skills/*/SKILL.md` finds, a name
/// that starts with no `.`, whose `SKILL.md` is a file as `-f` finds it, a link followed. Where
/// the port refuses, the sensor exits 2 with its own key; it runs no script of the tree
/// (API-sensors-ported-pass-take-ups). A file the bash counts as 0 words since it cannot
/// read it, one that resolves outside the repository, and a skill whose name is no UTF-8 are not
/// decided.
fn rule_load(tree: &Tree) -> Result<Vec<u8>, Refusal> {
    let refused = |message: String| Refusal {
        sensor: rule_load::SENSOR.name,
        reason: "file",
        message: unwrapped(message),
    };
    // A file `-f` found that is gone before it is read counts 0 words, as the bash's `words`
    // prints 0 where its redirect fails.
    let read = |path: &Path| -> Result<Option<Vec<u8>>, Refusal> {
        if !tree.is_file_inside(path).map_err(refused)? {
            return Ok(None);
        }
        Ok(Some(
            tree.read_bytes(path).map_err(refused)?.unwrap_or_default(),
        ))
    };
    let agents = read(&tree.path("AGENTS.md"))?;
    let args = binding_adrs::parse(&rule_load::BINDING_ARGS).expect("the bash's arguments");
    let binding = binding_adrs(tree, &args).map_err(|port| rule_load::binding_refused(&port))?;
    let dir = tree.path(".agents/skills");
    let mut skills = Vec::new();
    for name in tree.list(&dir).map_err(refused)? {
        if name.starts_with('.') {
            continue;
        }
        if let Some(text) = read(&dir.join(&name).join("SKILL.md"))? {
            skills.push(rule_load::Skill {
                name: name.into_bytes(),
                text,
            });
        }
    }
    rule_load::report(agents.as_deref(), &binding, &skills)
}

/// Whether the path under the root is a file, as the bash's `-f` tests it: it follows a symbolic
/// link and reads nothing (Q-12).
fn is_file(root: &Path, relative: &[u8]) -> bool {
    std::str::from_utf8(relative)
        .map(|relative| root.join(relative).is_file())
        .unwrap_or(false)
}

/// The message of a refusal the tree or git gave, without the words `Refusal` adds itself.
fn unwrapped(message: String) -> String {
    message
        .strip_suffix(" — not decided")
        .map(str::to_owned)
        .unwrap_or(message)
}

/// Whether the path under the root exists, as the bash's `-e` tests it: it follows a symbolic link
/// and reads nothing (Q-12).
fn exists(root: &Path, relative: &[u8]) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let mut path = root.as_os_str().to_owned();
        path.push("/");
        path.push(std::ffi::OsStr::from_bytes(relative));
        Path::new(&path).exists()
    }
    #[cfg(not(unix))]
    {
        std::str::from_utf8(relative)
            .map(|relative| Path::new(&format!("{}/{relative}", root.display())).exists())
            .unwrap_or(false)
    }
}
