//! `nuc gate` (API-gate-runs-runner-lists): reads the
//! runner's list and `nuc.toml`, finds the scripts of the host loop under `scripts/host/`, has the
//! core plan the run, holds the lock, runs the checks of the plan side by side, as many at once as
//! `NUC_GATE_JOBS` says, in-process as `nuc check` rules or a `nuc sense` sensor on a thread each,
//! or as bash, prints the findings on the standard output and the core's report on the standard
//! error, both in the order of the list, each check's as soon as it and every check before it have
//! ended, and exits 0, 1, or 2. It installs no signal handler: Ctrl-C reaches its scripts through
//! the foreground process group, and the operating system releases the lock however the run ends
//! (API-gate-runs-runner-lists §8).
//! It is the one module of `nuc` that spawns a process other
//! than git: the bash it finds on an absolute entry of the `PATH`, with the script and the line's
//! arguments, and after the list the program of each check `nuc.toml` declares, found the same
//! way, with its arguments, each never through a shell (SEC-gate-executes-declared-checks).

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::catalogue::{self, Blobs, HOST_LIBRARY};
use crate::config;
use crate::format::Format;
use crate::gate::lists::{self, List, Source};
use crate::gate::{self, How, Ran, Verdict};
use crate::placement::{self, Placed};
use crate::runner::{self, Line, Range, Runner};

use super::tree::Tree;
use super::{FOUND, PASSED, git, running, sense};

/// `nuc gate [--changed] [--verbose] [--only <label>]`, or `nuc gate [--verbose] --ci <target>
/// <base> <head>`, in the repository `nuc` runs in, as [`read_options`] reads them.
pub(super) fn run(options: &[&str]) -> Result<u8, String> {
    let Options {
        changed: changed_mode,
        verbose,
        only,
        ci,
    } = read_options(options)?;
    let range = ci.as_ref().filter(|range| range.is_pull_request());
    // The runner's variables are none of its own: it reads `NUC_GATE_JOBS` alone.
    let jobs = env::var_os(gate::JOBS).map(|value| value.to_string_lossy().into_owned());
    let max_jobs = gate::jobs(
        jobs.as_deref(),
        std::thread::available_parallelism().map_or(4, usize::from),
    )?;
    let started = Instant::now();
    let here =
        env::current_dir().map_err(|e| format!("the current directory is unreadable: {e}"))?;
    let root = git::toplevel(&here)?;
    let tree = Tree::new(root.clone())?;
    let Planned { mut plan, declared } = planned(&tree, only, ci.as_ref())?;
    // The workflow the declared checks are held to, read only where the file declares one.
    // One that cannot be read fails each declared check, as a `nuc.toml` that cannot be read does.
    let workflow = match &declared {
        Ok(checks) if !checks.is_empty() => tree.read_bytes(&root.join(gate::WORKFLOW)),
        _ => Ok(None),
    };
    plan.extend(gate::declared(
        declared.as_deref().map_err(String::as_str),
        workflow
            .as_ref()
            .map(Option::as_deref)
            .map_err(String::as_str),
    ));
    let as_process = plan
        .iter()
        .any(|check| matches!(check.how, How::Bash { .. } | How::Declared(_)));
    // Changed mode and a pull request skip only a self-test run as bash: where none is, no change
    // is read.
    let self_test_as_bash = plan.iter().any(
        |check| matches!(&check.how, How::Bash { script, .. } if crate::host::is_self_test(script)),
    );
    let changed = match range {
        _ if !self_test_as_bash => None,
        Some(range) => changed_in(&root, range)?,
        None if changed_mode => changed(&root)?.map(gate::Changes::of_branch),
        None => None,
    };
    let processes = if as_process {
        Some(Processes::new(&root)?)
    } else {
        None
    };
    let lock = Lock::hold(&root)?;
    let mut processes = processes;
    if let (Some(processes), Some(lock)) = (processes.as_mut(), lock.as_ref()) {
        processes.holder = Some(lock.pid);
    }
    let jobs = Jobs {
        tree: &tree,
        root: &root,
        processes: processes.as_ref(),
        changed: changed.as_ref(),
    };
    let mut report = gate::Report::new(plan.iter().map(|c| c.label.clone()).collect(), verbose);
    jobs.run(plan, max_jobs, |n, findings, run| {
        shown(report.ended(n, findings, run));
    });
    drop(lock);
    let (due, end, failed) = report.end(started.elapsed().as_secs());
    shown(due);
    let _ = std::io::stderr().write_all(&end);
    Ok(if failed { FOUND } else { PASSED })
}

/// The checks of the list as planned, those `--only` leaves out dropped, and the checks `nuc.toml`
/// declares that the run holds to the workflow, or why they cannot be read.
struct Planned {
    plan: Vec<gate::Check>,
    declared: Result<Vec<config::Declared>, String>,
}

/// The plan of the list: that of the tree's runner, or of the one `nuc` carries for its release,
/// as `lists::source` decides (API-gate-runs-runner-lists §1, §13).
fn planned(tree: &Tree, only: Option<&str>, ci: Option<&Range<'_>>) -> Result<Planned, String> {
    let placed = placed(tree);
    let runner = tree.read_bytes(&tree.root.join(runner::RUNNER))?;
    let source = lists::source(&catalogue::TEMPLATE, lists::LISTS, &placed, runner)?;
    match source {
        Source::Runner(runner) => {
            let range = ci.filter(|range| range.is_pull_request());
            let runner = runner::read_runner(&runner, range)
                .map_err(|why| gate::unread_list(why, &placed))?;
            let list = with_hosts(tree, runner)?;
            let blobs = blobs(tree, &list, &placed);
            let plan = |on: Option<&[String]>| {
                gate::plan(
                    &catalogue::TEMPLATE,
                    &list,
                    on,
                    &placed,
                    &blobs,
                    ci.is_some(),
                )
            };
            selected(toml(tree)?, &list, only, plan)
        }
        Source::Own(list) => own(&list, toml(tree)?, only, ci),
    }
}

/// The plan of a list `nuc` carries, under what `nuc.toml` says.
fn own(
    list: &List<'_>,
    toml: Toml,
    only: Option<&str>,
    ci: Option<&Range<'_>>,
) -> Result<Planned, String> {
    selected(toml, list.entries, only, |on| list.plan(on, ci))
}

/// The `plan` of the list by the rules `nuc.toml` turns on, with the checks it declares. `--only`
/// selects from the plan of the whole list, since a self-test's skip depends on how another line
/// runs; a declared check it leaves out is neither held to the workflow nor run. A label of the
/// list that a declared check carries, and one of `--only` that names no one check, are not
/// decided.
fn selected(
    toml: Toml,
    list: &[impl gate::Labelled],
    only: Option<&str>,
    plan: impl FnOnce(Option<&[String]>) -> Vec<gate::Check>,
) -> Result<Planned, String> {
    let Toml {
        turned_on,
        mut declared,
    } = toml;
    if let Ok(checks) = &declared {
        gate::clash(list, checks)?;
    }
    if let Some(label) = only {
        gate::only(list, declared.as_deref().map_err(String::as_str), label)?;
    }
    let mut plan = plan(turned_on.as_deref());
    if let Some(label) = only {
        plan.retain(|check| check.label == label);
        if let Ok(checks) = &mut declared {
            checks.retain(|check| check.label == label);
        }
    }
    Ok(Planned { plan, declared })
}

/// The findings of each check due on the standard output and its line on the standard error, one
/// check after another, each check's once it and every check before it have ended. A stream that
/// cannot be written takes them with it, as it would the runner's.
fn shown(due: gate::Due) {
    for (findings, line) in due {
        let mut out = std::io::stdout();
        let _ = out.write_all(&findings).and_then(|()| out.flush());
        let _ = std::io::stderr().write_all(&line);
    }
}

/// The options of a run: `--changed`, `--verbose`, the label of `--only`, and the three values of
/// `--ci`.
struct Options<'a> {
    changed: bool,
    verbose: bool,
    only: Option<&'a str>,
    ci: Option<Range<'a>>,
}

/// The options read, `--changed` and `--verbose` as often as the runner takes them, `--only` once
/// with its label as the next argument, `--ci` once with its three values as the next arguments,
/// whatever they are, and beside neither `--changed` nor `--only`; anything else is not decided,
/// with the usage.
fn read_options<'a>(options: &[&'a str]) -> Result<Options<'a>, String> {
    let mut read = Options {
        changed: false,
        verbose: false,
        only: None,
        ci: None,
    };
    let mut options = options.iter();
    while let Some(option) = options.next() {
        match *option {
            "--changed" => read.changed = true,
            "--verbose" => read.verbose = true,
            "--only" if read.only.is_none() => {
                read.only = Some(*options.next().ok_or_else(|| gate::USAGE.to_owned())?);
            }
            "--ci" if read.ci.is_none() => {
                let mut value = || {
                    options
                        .next()
                        .copied()
                        .ok_or_else(|| gate::USAGE.to_owned())
                };
                read.ci = Some(Range {
                    target: value()?,
                    base: value()?,
                    head: value()?,
                });
            }
            _ => return Err(gate::USAGE.to_owned()),
        }
    }
    if read.ci.is_some() && (read.changed || read.only.is_some()) {
        return Err(gate::USAGE.to_owned());
    }
    Ok(read)
}

/// The rules `nuc.toml` turns on, and the checks it declares, as `nuc gate` reads the file. Without
/// one, none is turned on and none declared. Where it cannot be read, none is turned on, which each
/// check in-process fails on, and why stands for the checks it declares, which fail in their
/// place; a rule ID this `nuc` does not know leaves them declared. A refused `[[check]]` table is
/// not decided, as every command refuses it (API-command-line-and-check-keys).
fn toml(tree: &Tree) -> Result<Toml, String> {
    let unread = |why: String| Toml {
        turned_on: None,
        declared: Err(why),
    };
    let text = match tree.read(&tree.root.join("nuc.toml")) {
        Ok(None) => {
            return Ok(Toml {
                turned_on: None,
                declared: Ok(Vec::new()),
            });
        }
        Ok(Some(text)) => text,
        Err(why) => return Ok(unread(config::unreadable(why))),
    };
    match config::load(&text, running()) {
        Ok(read) => Ok(Toml {
            turned_on: config::known(&read).is_ok().then_some(read.rules),
            declared: Ok(read.checks),
        }),
        Err(refusal @ config::Refusal::Check(..)) => Err(refusal.to_string()),
        Err(refusal) => Ok(unread(refusal.to_string())),
    }
}

/// What `nuc gate` takes from `nuc.toml`: the rules it turns on, and the checks it declares or why
/// they cannot be read.
struct Toml {
    turned_on: Option<Vec<String>>,
    declared: Result<Vec<config::Declared>, String>,
}

/// What a check of the plan runs as while it runs: a process, a script as bash or a declared
/// check, or a check in-process on a thread of its own, which returns its findings and its
/// verdict.
enum Job {
    Process(Started),
    InProcess(JoinHandle<(Vec<u8>, Verdict)>),
}

/// The run of a plan: what each check needs.
struct Jobs<'a> {
    tree: &'a Tree,
    root: &'a Path,
    processes: Option<&'a Processes>,
    /// What changed, where the run selects its self-tests by it.
    changed: Option<&'a gate::Changes>,
}

/// How often the run looks whether a check has ended.
const POLL: Duration = Duration::from_millis(10);

impl Jobs<'_> {
    /// Each check of the plan run, at most `max` at once, as the runner's `run` starts them in
    /// the order of the list, a skipped one taking no place, and handed to `on_end` as it ends, by
    /// its place in the plan, with its findings on the standard output and how it ran. A script
    /// that has exited takes no place while the run awaits the rest of its output.
    /// A declared check with `alone` starts only once every other check has ended, and nothing
    /// starts beside it: such checks run one after the other, in the order of the plan, after the
    /// rest (API-command-line-and-check-keys §9).
    fn run(&self, plan: Vec<gate::Check>, max: usize, mut on_end: impl FnMut(usize, Vec<u8>, Ran)) {
        let (alone, beside): (Vec<_>, Vec<_>) = plan
            .into_iter()
            .enumerate()
            .partition(|(_, check)| matches!(&check.how, How::Declared(d) if d.alone));
        self.run_some(beside, max, &mut on_end);
        self.run_some(alone, 1, &mut on_end);
    }

    /// The checks given, each by its place in the plan, run at most `max` at once, as [`Self::run`]
    /// runs a plan.
    fn run_some(
        &self,
        plan: Vec<(usize, gate::Check)>,
        max: usize,
        on_end: &mut impl FnMut(usize, Vec<u8>, Ran),
    ) {
        let mut running: Vec<(usize, gate::Check, Instant, Job)> = Vec::new();
        let mut next = plan.into_iter();
        let mut more = true;
        loop {
            let mut i = 0;
            while i < running.len() {
                if ended(&mut running[i].3) {
                    let (n, check, start, job) = running.swap_remove(i);
                    let (findings, verdict, took) = match job {
                        Job::Process(started) => {
                            let (verdict, at) = started.finish();
                            (Vec::new(), verdict, at - start)
                        }
                        Job::InProcess(thread) => {
                            let (findings, verdict) = thread.join().unwrap_or_else(|_| {
                                (
                                    Vec::new(),
                                    Verdict::Failed(
                                        b"nuc: the check in-process panicked\n".to_vec(),
                                    ),
                                )
                            });
                            (findings, verdict, start.elapsed())
                        }
                    };
                    on_end(n, findings, ran(check, Some(took), verdict));
                } else {
                    i += 1;
                }
            }
            // A script that has exited takes no place while the run awaits its output.
            let mut taken = 0;
            for (_, _, _, job) in &mut running {
                taken += usize::from(runs(job));
            }
            let mut free = max.saturating_sub(taken);
            while more && free > 0 {
                let Some((n, check)) = next.next() else {
                    more = false;
                    break;
                };
                let start = Instant::now();
                match self.start(&check) {
                    Ok(job) => {
                        running.push((n, check, start, job));
                        free -= 1;
                    }
                    Err((timed, verdict, findings)) => {
                        let took = timed.then(|| start.elapsed());
                        on_end(n, findings, ran(check, took, verdict));
                    }
                }
            }
            if !more && running.is_empty() {
                break;
            }
            std::thread::sleep(POLL);
        }
    }

    /// The check started, or, where it does not run or cannot start, whether it shows a time, its
    /// verdict, and its findings.
    fn start(&self, check: &gate::Check) -> Result<Job, (bool, Verdict, Vec<u8>)> {
        match &check.how {
            How::Skipped(why) => Err((
                false,
                Verdict::Skipped(gate::skipped(why).into()),
                Vec::new(),
            )),
            How::Off(off) => Err((
                false,
                Verdict::Skipped(lists::skipped_off(off).into()),
                Vec::new(),
            )),
            How::Bash { script, .. }
                if let Some(changed) =
                    self.changed.filter(|c| !needs_run(self.tree, script, c)) =>
            {
                Err((false, Verdict::Skipped(changed.note.into()), Vec::new()))
            }
            How::Bash { script, args, why } => self
                .processes
                .expect("ready for a line run as bash")
                .start(&Run::Script { script, args, why })
                .map(Job::Process)
                .map_err(|verdict| (true, verdict, Vec::new())),
            How::Declared(declared) => self
                .processes
                .expect("ready for a declared check")
                .start(&Run::Declared(declared))
                .map(Job::Process)
                .map_err(|verdict| (true, verdict, Vec::new())),
            How::Pass(says) => Err((true, Verdict::Passed(says.as_bytes().to_vec()), Vec::new())),
            How::Failed(why) => Err((false, Verdict::Failed(why.clone().into_bytes()), Vec::new())),
            How::Unmatched(finding) => Err((
                false,
                Verdict::Failed(
                    format!(
                        "nuc: {finding}\nnuc gate runs no declared check that no step of CI runs\n"
                    )
                    .into(),
                ),
                format!("{finding}\n").into(),
            )),
            How::Fixups { base, head } => {
                let (root, base, head) = (self.root.to_path_buf(), base.clone(), head.clone());
                Ok(Job::InProcess(std::thread::spawn(move || {
                    fixups(&root, &base, &head)
                        .unwrap_or_else(|why| (Vec::new(), Verdict::Failed(why.into())))
                })))
            }
            How::Sense(name, args) => {
                let (root, name, args) = (self.root.to_path_buf(), *name, args.clone());
                Ok(Job::InProcess(std::thread::spawn(move || {
                    (Vec::new(), sensed(&root, name, &args))
                })))
            }
            How::Partly { rules, off } => {
                let (root, rules, off) = (self.root.to_path_buf(), rules.clone(), off.clone());
                Ok(Job::InProcess(std::thread::spawn(move || {
                    let (findings, verdict) = checked(&root, &rules);
                    (findings, lists::naming_off(verdict, &off))
                })))
            }
            How::InProcess(rules) => {
                let (root, rules) = (self.root.to_path_buf(), rules.clone());
                Ok(Job::InProcess(std::thread::spawn(move || {
                    checked(&root, &rules)
                })))
            }
        }
    }
}

/// Whether the job has ended: the script has exited and its output has ended or been awaited
/// long enough, or the thread has returned.
fn ended(job: &mut Job) -> bool {
    match job {
        Job::Process(started) => !started.runs() && started.drained(),
        Job::InProcess(thread) => thread.is_finished(),
    }
}

/// Whether the job takes a place: a script that has exited takes none while the run awaits the
/// rest of its output.
fn runs(job: &mut Job) -> bool {
    match job {
        Job::Process(started) => started.runs(),
        Job::InProcess(thread) => !thread.is_finished(),
    }
}

/// How the check ran, with the whole seconds it `took`, none where it did not run. A script's time
/// ends when it exits, not when the rest of its output has been awaited, as the runner times it.
fn ran(check: gate::Check, took: Option<Duration>, verdict: Verdict) -> Ran {
    Ran {
        label: check.label,
        seconds: took.map(|took| took.as_secs()),
        verdict,
        sensor: check.sensor,
    }
}

/// The verdict of the sensor `name` with `args`, as `nuc sense` runs it. The report is no finding:
/// it stands in the check's output alone, with what a failed `--require` writes on the standard
/// error after it, as the runner holds both.
fn sensed(root: &Path, name: &str, args: &[String]) -> Verdict {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match sense::sensed(root.to_path_buf(), name, &args) {
        Ok(sense::Sensed { mut report, failed }) => match failed {
            Some(failed) => {
                report.extend_from_slice(&failed);
                Verdict::Failed(report)
            }
            None => Verdict::Passed(report),
        },
        Err(why) => Verdict::Failed(format!("nuc: {why}\n").into()),
    }
}

/// The findings and the verdict of the fixups check on the commits of a pull request into `main`,
/// those `head` reaches and `base` does not; or why it cannot judge them, as where either names no
/// commit (API-gate-runs-runner-lists §14).
fn fixups(root: &Path, base: &str, head: &str) -> Result<(Vec<u8>, Verdict), String> {
    let commit = |name: &str| {
        let peeled = format!("{name}^{{commit}}");
        match git::probe(root, &["rev-parse", "-q", "--verify", &peeled]) {
            Ok(Some(commit)) => Ok(commit.trim().to_owned()),
            Ok(None) => Err(format!("nuc: '{name}' names no commit\n")),
            Err(why) => Err(format!("nuc: '{name}': {why}\n")),
        }
    };
    let (base, head) = (commit(base)?, commit(head)?);
    let commits = git::subjects(root, &[&head, "--not", &base])
        .map_err(|why| format!("nuc: git cannot list the commits of the pull request: {why}\n"))?;
    let findings = gate::fixups(&commits);
    let said = format!(
        "nuc gate judged the pull request into main in-process: commits judged: {}, fixups among \
         them: {}.\n",
        commits.len(),
        findings.len()
    );
    if findings.is_empty() {
        return Ok((Vec::new(), Verdict::Passed(said.into())));
    }
    let lines: String = findings
        .iter()
        .map(|finding| format!("{finding}\n"))
        .collect();
    Ok((lines.into(), Verdict::Failed(said.into())))
}

/// The findings of `nuc check` with `rules`, as it writes them on the standard output, and its
/// verdict.
fn checked(root: &Path, rules: &[&str]) -> (Vec<u8>, Verdict) {
    match super::checked(root.to_path_buf(), |id| rules.contains(&id)) {
        Ok(checked) => {
            let findings = checked.document(Format::Text).into_bytes();
            let summary = format!("{}\n", checked.summary()).into_bytes();
            if checked.findings.is_empty() {
                (findings, Verdict::Passed(summary))
            } else {
                (findings, Verdict::Failed(summary))
            }
        }
        Err(why) => (Vec::new(), Verdict::Failed(format!("nuc: {why}\n").into())),
    }
}

/// The form of the tree's README, which `placement` places the tree by for `nuc check` and `nuc
/// sense`. A README that cannot be read is placed at the newest release, and the command
/// in-process reads it again and fails on it; without a runner, `lists::source` does not decide it.
fn placed(tree: &Tree) -> Placed {
    match tree.read_checked(&tree.root.join("README.md")) {
        Ok(readme) => placement::of(readme.as_deref()),
        Err(_) => Placed::Unreadable,
    }
}

/// The list of the runner with the host scripts at the place of each host loop, where the runner
/// has one: only where the environment sets none of `runner::GLOB_ENVIRONMENT` and the loop's
/// library is the template's (API-gate-runs-runner-lists §3).
fn with_hosts(tree: &Tree, runner: Runner) -> Result<Vec<Line>, String> {
    if runner.hosts.is_empty() {
        return Ok(runner.lines);
    }
    let set: Vec<&str> = runner::GLOB_ENVIRONMENT
        .into_iter()
        .filter(|name| env::var_os(name).is_some())
        .collect();
    runner::glob_environment(&set)?;
    host_library(tree)?;
    Ok(runner::with_hosts(runner, &host_scripts(tree)?))
}

/// Whether the tree's library of the host loop is the template's, by its blob, as
/// `runner::host_library` decides (API-gate-runs-runner-lists §3).
fn host_library(tree: &Tree) -> Result<(), String> {
    let blobs = tree.blobs_of(&[HOST_LIBRARY.to_owned()]);
    let blob = &blobs[HOST_LIBRARY];
    runner::host_library(blob.as_deref().map_err(String::as_str))
}

/// The scripts the host loop runs, as `host_scripts` of the template's `scripts/lib/host.sh`
/// finds them (API-gate-runs-runner-lists §3): of those `Tree::host_scripts` finds whose
/// name the loop runs, a sensor's header read, each the loop runs, a sensor only where its header
/// does not say it runs on instruction.
fn host_scripts(tree: &Tree) -> Result<Vec<String>, String> {
    Ok(tree
        .host_scripts(&crate::host::named, &crate::host::is_sensor)?
        .into_iter()
        .filter(crate::host::Script::runs)
        .map(|script| script.path)
        .collect())
}

/// The blob of each file the plan of the list compares, each script of the list that `nuc gate`
/// ports and the libraries the template's script of the release `Catalogue::compared` names for
/// the tree sources, of the bytes the working tree holds, or why it has none
/// (API-gate-runs-runner-lists §4). One `git check-attr` and one `git hash-object` hash them
/// all.
fn blobs(tree: &Tree, list: &[Line], placed: &Placed) -> Blobs {
    tree.blobs_of(&gate::to_hash(list, placed))
}

/// The paths the branch changed, for `--changed`, as the runner reads them: against the merge base
/// of `HEAD` with `origin/main`, else `main`, in the working tree, untracked files included. None
/// on `main` and without a merge base, where every self-test runs. None as well, with a notice,
/// where git would compare a file through a command of the repository or of the caller's
/// environment, which nuc's git does not run: a filter on a tracked path, a submodule checked out,
/// or a driver the environment names. Every self-test runs then, the side that never passes
/// (SEC-repository-commands-neutralized-in-submodules).
fn changed(root: &Path) -> Result<Option<Vec<Vec<u8>>>, String> {
    let (code, branch) = git::status_and_output(root, &["symbolic-ref", "--short", "-q", "HEAD"])?;
    let on_main = code == 0 && crate::bash::substituted(&branch) == b"main";
    let Some(base) = git::main_merge_base(root, "HEAD")? else {
        return Ok(None);
    };
    if on_main {
        return Ok(None);
    }
    let filters = git::filters(root)?;
    let unchanged = match &filters {
        Err(why) => Some(why.clone()),
        Ok(filters) => filters.paths.first().map(|path| {
            format!(
                "{}: a tracked path under a filter, whose driver git would run to compare it",
                String::from_utf8_lossy(path)
            )
        }),
    };
    let unchanged = match unchanged {
        Some(why) => Some(why),
        None => match git::checked_out_submodule(root)? {
            Some(path) => Some(format!(
                "{}: a submodule checked out, whose status git would ask there",
                String::from_utf8_lossy(&path)
            )),
            None => git::environment_driver(root)?,
        },
    };
    if let Some(why) = unchanged {
        eprintln!("nuc gate: --changed runs every self-test, since {why}");
        return Ok(None);
    }
    let keys: Vec<&str> = filters
        .iter()
        .flat_map(|filters| &filters.keys)
        .map(String::as_str)
        .collect();
    let mut paths = git::diff(
        root,
        &keys,
        git::Diff::Diff,
        &["-z", "--name-only", "--no-renames", &base, "--"],
    )?;
    paths.extend(git::run_bytes(
        root,
        &["ls-files", "-z", "--others", "--exclude-standard"],
    )?);
    Ok(Some(paths_of(&paths)))
}

/// The paths a pull request changed, for `--ci`, as the runner reads them: from the first parent
/// to `HEAD` where `HEAD` merges the head of the range into the target, as CI's checkout does,
/// since the base CI names may lag; else from the merge base of the base and `HEAD`. None without
/// one, with a notice, where every self-test runs (API-gate-runs-runner-lists §14). It compares
/// two commits, so git reads no file of the working tree and no filter.
fn changed_in(root: &Path, range: &Range<'_>) -> Result<Option<gate::Changes>, String> {
    let commit = |name: &str| {
        let peeled = format!("{name}^{{commit}}");
        git::probe(root, &["rev-parse", "-q", "--verify", &peeled])
    };
    let merged = commit("HEAD^2")?;
    let from = if merged.is_some() && merged == commit(range.head)? {
        commit("HEAD^1")?
    } else {
        let (code, base) = git::status_and_output(root, &["merge-base", range.base, "HEAD"])?;
        (code == 0).then(|| String::from_utf8_lossy(&base).into_owned())
    };
    let Some(from) = from else {
        eprintln!(
            "nuc gate: --ci runs every self-test, since '{}' and HEAD have no merge base here",
            range.base
        );
        return Ok(None);
    };
    let paths = git::diff(
        root,
        &[],
        git::Diff::Diff,
        &[
            "-z",
            "--name-only",
            "--no-renames",
            from.trim(),
            "HEAD",
            "--",
        ],
    )?;
    Ok(Some(gate::Changes::of_pull_request(paths_of(&paths))))
}

/// The paths of a list git ended each of with a NUL byte.
fn paths_of(list: &[u8]) -> Vec<Vec<u8>> {
    list.split(|&b| b == 0)
        .filter(|path| !path.is_empty())
        .map(<[u8]>::to_vec)
        .collect()
}

/// Whether the self-test `script`, run as bash, runs by what `changed`, as the core decides from
/// its text, read through the tree, none where it cannot be read, and each path it names tested
/// from the root as the bash's `-e "$ROOT/$path"` tests it, a symbolic link followed.
fn needs_run(tree: &Tree, script: &str, changed: &gate::Changes) -> bool {
    let text = tree.read_bytes(&tree.path(script)).ok().flatten();
    changed.run(script, text.as_deref(), |path| {
        under_root(&tree.root, path).is_some_and(|path| path.exists())
    })
}

/// `<root>/<path>`, joined as the bash joins `"$ROOT/$path"`, so that a path that starts with `/`
/// stays under the root; none where the platform cannot spell the bytes.
fn under_root(root: &Path, path: &[u8]) -> Option<PathBuf> {
    let mut joined = root.as_os_str().to_owned();
    joined.push("/");
    #[cfg(unix)]
    joined.push(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(path));
    #[cfg(not(unix))]
    joined.push(std::str::from_utf8(path).ok()?);
    Some(PathBuf::from(joined))
}

/// How `nuc gate` starts a process: the root, the bash found on the `PATH`, or why none was, the
/// variables `git rev-parse --local-env-vars` names, which no process gets (Q-9), and the process
/// id of the run that holds the lock, which each process gets as `NUC_GATE_LOCK_HOLDER`.
struct Processes {
    root: PathBuf,
    found: Option<PathBuf>,
    unset: Vec<String>,
    holder: Option<u32>,
}

/// The files of a declared check's `files`, none without the key: the paths git lists for its
/// pathspecs, tracked and untracked but not ignored, in git's order, each one argument that no
/// shell reads (SEC-gate-executes-declared-checks §9). Where git fails, the check fails, as one
/// whose program is found nowhere does.
fn listed_files(root: &Path, declared: &config::Declared) -> Result<Vec<OsString>, Verdict> {
    if declared.files.is_empty() {
        return Ok(Vec::new());
    }
    let mut args = vec![
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
        "--",
    ];
    args.extend(declared.files.iter().map(String::as_str));
    let listed = git::run_bytes(root, &args).map_err(|why| {
        Verdict::Failed(
            format!(
                "nuc: git cannot list the files of the check '{}': {why}\n",
                declared.label
            )
            .into(),
        )
    })?;
    Ok(paths_of(&listed).into_iter().map(os_string).collect())
}

/// The path git wrote as bytes, as the program gets it: the bytes themselves where the platform
/// takes them, else their text, which git writes as UTF-8 there.
fn os_string(path: Vec<u8>) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(path)
    }
    #[cfg(not(unix))]
    {
        OsString::from(String::from_utf8_lossy(&path).into_owned())
    }
}

/// What a process of the plan runs: a script of the runner's list as bash, with the line's
/// arguments and why it is not in-process, or a check `nuc.toml` declares.
enum Run<'a> {
    Script {
        script: &'a str,
        args: &'a [String],
        why: &'a str,
    },
    Declared(&'a config::Declared),
}

/// A process started: the process, the bytes it printed so far, the end of its output, and how and
/// when it exited, once it has.
struct Started {
    child: Child,
    output: Arc<Mutex<Vec<u8>>>,
    end: mpsc::Receiver<()>,
    exited: Option<(std::io::Result<ExitStatus>, Instant)>,
}

impl Started {
    /// Whether the script still runs; its exit noted once it has exited.
    fn runs(&mut self) -> bool {
        if self.exited.is_none() {
            self.exited = self
                .child
                .try_wait()
                .transpose()
                .map(|status| (status, Instant::now()));
        }
        self.exited.is_none()
    }

    /// Whether the rest of the output of the script that exited has ended, or `OUTPUT_GRACE` has
    /// passed since its exit. The run looks again on its next round, so the wait holds up no other
    /// check.
    fn drained(&self) -> bool {
        self.exited.as_ref().is_some_and(|(_, at)| {
            !matches!(self.end.try_recv(), Err(mpsc::TryRecvError::Empty))
                || at.elapsed() >= OUTPUT_GRACE
        })
    }

    /// The verdict of the script that exited, passed where it exited 0, else failed, with what it
    /// printed, and the instant it exited.
    fn finish(self) -> (Verdict, Instant) {
        // The bytes as the script wrote them, passed on unchanged (Q-10).
        let printed = std::mem::take(
            &mut *self
                .output
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        let (status, at) = self
            .exited
            .expect("a script is finished once it has exited");
        let verdict = match status {
            Ok(status) if status.success() => Verdict::Passed(printed),
            Ok(_) => Verdict::Failed(printed),
            Err(e) => {
                Verdict::Failed(format!("nuc: the script could not be awaited: {e}\n").into())
            }
        };
        (verdict, at)
    }
}

/// The program `bash` is found as: `bash.exe` on Windows, which accepts only an executable there.
const BASH: &str = if cfg!(windows) { "bash.exe" } else { "bash" };

/// How long `nuc gate` waits for the rest of a script's output once the script has ended: a
/// process it started in the background may hold the output open, and the runner waits for the
/// script alone. The wait delays neither the start of another check nor the end of another.
const OUTPUT_GRACE: Duration = Duration::from_millis(500);

impl Processes {
    fn new(root: &Path) -> Result<Self, String> {
        let unset = git::run(root, &["rev-parse", "--local-env-vars"])?
            .lines()
            .map(str::to_owned)
            .collect();
        Ok(Self {
            root: root.to_path_buf(),
            found: resolve(BASH),
            unset,
            holder: None,
        })
    }

    /// The process of `run` started, spawned directly from the root with the environment `nuc
    /// gate` got, git's local variables removed, the holder of the lock set, and no input, its
    /// standard output and error kept together in their order and as bytes, as the runner's `>
    /// file 2>&1` keeps them. A script runs as `bash <root>/<script> <args>...`; a declared check
    /// as its program, found on the `PATH` as `resolve` finds it, with its arguments, never
    /// through a shell (SEC-gate-executes-declared-checks §4). A program found nowhere, or one that
    /// cannot be started, fails the check; for a script it names `why` the line runs as bash.
    fn start(&self, run: &Run<'_>) -> Result<Started, Verdict> {
        let (mut command, shown) = match run {
            Run::Script { script, args, why } => {
                let Some(bash) = &self.found else {
                    return Err(Verdict::Failed(
                        format!(
                            "nuc: {script} runs as bash, since {why}, and no absolute entry of \
                             the PATH holds {BASH}\n"
                        )
                        .into(),
                    ));
                };
                let mut path: OsString = self.root.as_os_str().to_owned();
                path.push("/");
                path.push(script);
                let mut command = Command::new(bash);
                command.arg(&path).args(*args);
                (
                    command,
                    format!("{} could not run {script}", bash.display()),
                )
            }
            Run::Declared(declared) => {
                let Some(resolved) = resolve(&declared.program) else {
                    return Err(Verdict::Failed(
                        format!(
                            "nuc: no absolute entry of the PATH holds the program '{}' of the \
                             check '{}'\n",
                            declared.program, declared.label
                        )
                        .into(),
                    ));
                };
                let files = listed_files(&self.root, declared)?;
                let mut command = Command::new(&resolved);
                command.args(&declared.args).args(files);
                (command, format!("{} could not run", resolved.display()))
            }
        };
        let cannot = |e: std::io::Error| Verdict::Failed(format!("nuc: {shown}: {e}\n").into());
        let (reader, writer) = std::io::pipe().map_err(cannot)?;
        let spawned = {
            command.current_dir(&self.root).stdin(Stdio::null());
            for name in &self.unset {
                command.env_remove(name);
            }
            if let Some(holder) = self.holder {
                command.env(HOLDER, holder.to_string());
            }
            let spawned = match writer.try_clone() {
                Ok(out) => command.stdout(out).stderr(writer).spawn(),
                Err(e) => Err(e),
            };
            // The command, and the ends of the pipe it holds, drop here, so that the reader sees
            // the end once the process and what it started close theirs.
            drop(command);
            spawned
        };
        let child = spawned.map_err(cannot)?;
        let output = Arc::new(Mutex::new(Vec::new()));
        let (ended, end) = mpsc::channel();
        let kept = Arc::clone(&output);
        std::thread::spawn(move || {
            let mut reader = reader;
            let mut buffer = [0u8; 8192];
            while let Ok(n @ 1..) = reader.read(&mut buffer) {
                kept.lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .extend_from_slice(&buffer[..n]);
            }
            let _ = ended.send(());
        });
        Ok(Started {
            child,
            output,
            end,
            exited: None,
        })
    }
}

/// The program `name` on the first absolute entry of the `PATH` that holds it as an executable
/// file, as a path the spawn takes without a search of its own; an empty entry, which names the
/// current directory, and a relative one are skipped (SEC-gate-executes-declared-checks §3). On
/// Windows a name without an ending is looked up with `.exe` appended. A candidate that does not
/// lie directly in its entry, as a name with a drive such as `C:tool.exe` would join, is skipped
/// too, though `nuc.toml` refuses such a name first. None where no entry holds it.
fn resolve(name: &str) -> Option<PathBuf> {
    let file = if cfg!(windows) && Path::new(name).extension().is_none() {
        format!("{name}.exe")
    } else {
        name.to_owned()
    };
    env::split_paths(&env::var_os("PATH")?)
        .filter(|dir| dir.is_absolute())
        .map(|dir| (dir.join(&file), dir))
        .find(|(path, dir)| path.parent() == Some(dir.as_path()) && executable(path))
        .map(|(path, _)| path)
}

/// Whether the path is a file a spawn can execute: one with an execute bit on Unix.
#[cfg(unix)]
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/// Whether the path is a file a spawn can execute: on Windows, a file that ends in `.exe`.
#[cfg(not(unix))]
fn executable(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .is_some_and(|ending| ending.eq_ignore_ascii_case("exe"))
}

/// The variable that marks a run beneath the run holding the lock, which takes none.
const HOLDER: &str = "NUC_GATE_LOCK_HOLDER";

/// The variable that names the lock in place of its default.
const LOCK: &str = "NUC_GATE_LOCK";

/// The lock's directory in the common git directory, where `NUC_GATE_LOCK` names none: one for
/// every worktree of the repository (SEC-gate-executes-declared-checks §6, Q-8).
const LOCK_DIR: &str = "nuc-gate.lock";

/// How often a run that waits for the lock tries it again.
const LOCK_POLL: Duration = Duration::from_millis(100);

/// The lock one run of `nuc gate` holds while it runs, as the runner's: a directory, by default in
/// the git directory, or where `NUC_GATE_LOCK` names. The platform's lock on the file `lock` in it
/// decides who holds it, and the platform releases it when its process ends, however it ends. The
/// file `pid` holds the process id of the run that holds it, for a run that waits to name, and is
/// removed before the lock is released: one found by the run that takes the lock names a run that
/// ended without releasing it.
struct Lock {
    dir: PathBuf,
    pid: u32,
    _file: fs::File,
}

impl Lock {
    /// The lock taken, once its holder releases it; none for a run beneath the holder, which
    /// inherits `NUC_GATE_LOCK_HOLDER`.
    fn hold(root: &Path) -> Result<Option<Self>, String> {
        if env::var_os(HOLDER).is_some_and(|holder| !holder.is_empty()) {
            return Ok(None);
        }
        let dir = match env::var_os(LOCK) {
            Some(dir) if !dir.is_empty() => PathBuf::from(dir),
            _ => {
                let common = git::run(
                    root,
                    &["rev-parse", "--path-format=absolute", "--git-common-dir"],
                )?;
                PathBuf::from(common.trim_end_matches(['\n', '\r'])).join(LOCK_DIR)
            }
        };
        Self::take(dir).map(Some)
    }

    /// The lock of `dir` taken: at once where it is free, else after a wait that says so once,
    /// naming the holder. A holder that ended without releasing it is named as taken over.
    fn take(dir: PathBuf) -> Result<Self, String> {
        let refused = |e: std::io::Error| {
            format!(
                "{}: the lock cannot be taken — {e} — not decided",
                dir.display()
            )
        };
        fs::create_dir_all(&dir).map_err(refused)?;
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("lock"))
            .map_err(refused)?;
        let pid_file = dir.join("pid");
        let mut said = false;
        loop {
            match file.try_lock() {
                Ok(()) => break,
                Err(fs::TryLockError::WouldBlock) => {}
                Err(fs::TryLockError::Error(e)) => return Err(refused(e)),
            }
            if !said {
                eprintln!(
                    "nuc gate: waits for run {} to end, which holds the lock {}",
                    holder(&pid_file).as_deref().unwrap_or("?"),
                    dir.display()
                );
                said = true;
            }
            std::thread::sleep(LOCK_POLL);
        }
        if let Some(ended) = holder(&pid_file) {
            eprintln!(
                "nuc gate: takes over the lock {} of run {ended}, which has ended",
                dir.display()
            );
        }
        let pid = std::process::id();
        fs::write(&pid_file, format!("{pid}\n")).map_err(refused)?;
        Ok(Self {
            dir,
            pid,
            _file: file,
        })
    }
}

impl Drop for Lock {
    /// The holder's process id removed, then the lock released as the file closes.
    fn drop(&mut self) {
        let _ = fs::remove_file(self.dir.join("pid"));
    }
}

/// The process id the lock's file `pid` names, none where it names none.
fn holder(pid_file: &Path) -> Option<String> {
    let text = fs::read(pid_file).ok()?;
    let pid = String::from_utf8(text).ok()?;
    let pid = pid.trim_end();
    (!pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit())).then(|| pid.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list `nuc` carries is planned under what `nuc.toml` says: where its rules are not known,
    /// for a file that is missing, unreadable, too new, or names an unknown rule, the entry of
    /// rules runs, to fail on the file, and is not skipped; `--ci` reaches the fixups entry;
    /// `--only` leaves the one check it names, of the list or declared; and a declared check with
    /// the label of an entry is not decided.
    /// Verifies: API-gate-runs-runner-lists, Q-1
    #[test]
    fn a_carried_list_is_planned_under_what_nuc_toml_says() {
        let entry = |label, port| lists::Entry {
            label,
            port,
            args: &[],
            range: None,
        };
        let entries = [
            entry("Hooks pin", gate::Port::Rules(&["hooks/pin"])),
            entry("Fixups check", gate::Port::Fixups),
        ];
        let list = List {
            release: config::Version(97, 1, 0),
            entries: &entries,
        };
        let declaring = |label: &str| {
            let text = format!(
                "minimum = \"0.3.0\"\nrules = []\n\n[[check]]\nlabel = \"{label}\"\nrun = \
                 [\"cargo\", \"fmt\"]\n"
            );
            config::load(&text, running()).expect("read").checks
        };
        let toml = |turned_on: Option<&[&str]>, declared| Toml {
            turned_on: turned_on.map(|on| on.iter().map(|id| (*id).to_owned()).collect()),
            declared,
        };
        let labels = |planned: &Planned| -> Vec<String> {
            planned.plan.iter().map(|c| c.label.clone()).collect()
        };
        let range = Range {
            target: "main",
            base: "b",
            head: "h",
        };
        for declared in [Ok(Vec::new()), Err("why".to_owned())] {
            let planned = own(&list, toml(None, declared), None, Some(&range)).expect("planned");
            assert_eq!(planned.plan[0].how, How::InProcess(vec!["hooks/pin"]));
            assert_eq!(
                planned.plan[1].how,
                How::Fixups {
                    base: "b".to_owned(),
                    head: "h".to_owned()
                }
            );
        }
        let off = own(&list, toml(Some(&[]), Ok(Vec::new())), None, None).expect("planned");
        assert_eq!(off.plan[0].how, How::Off(vec!["hooks/pin"]));
        assert_eq!(off.plan[1].how, How::Pass(gate::NO_PULL_REQUEST));
        for (only, listed, declared) in [
            ("Hooks pin", vec!["Hooks pin"], 0),
            ("Format", Vec::new(), 1),
        ] {
            let toml = toml(Some(&["hooks/pin"]), Ok(declaring("Format")));
            let planned = own(&list, toml, Some(only), None).expect("planned");
            assert_eq!(labels(&planned), listed);
            assert_eq!(planned.declared.expect("read").len(), declared, "{only}");
        }
        let clash = toml(None, Ok(declaring("Hooks pin")));
        assert!(own(&list, clash, None, None).is_err());
        let unknown = toml(None, Ok(Vec::new()));
        assert!(own(&list, unknown, Some("Hooks"), None).is_err());
    }

    /// An entry all of whose rules are off is skipped without a time, for that; one with a rule on
    /// runs and names the others beside its verdict, here in a directory without a `nuc.toml`,
    /// which fails it.
    /// Verifies: API-gate-runs-runner-lists
    #[test]
    fn an_entry_is_skipped_without_its_rules_and_names_those_left_off() {
        let root = PathBuf::from("src");
        let tree = Tree::new(root.clone()).expect("a directory is a tree");
        let jobs = Jobs {
            tree: &tree,
            root: &root,
            processes: None,
            changed: None,
        };
        let check = |how| gate::Check {
            label: "Hooks pin".to_owned(),
            how,
            sensor: false,
        };
        match jobs.start(&check(How::Off(vec!["hooks/pin", "hooks/toml"]))) {
            Err((false, Verdict::Skipped(printed), findings)) => {
                let printed = String::from_utf8(printed).expect("UTF-8");
                assert_eq!(
                    printed,
                    "skipped — nuc.toml leaves off hooks/pin, hooks/toml\n"
                );
                assert!(findings.is_empty());
            }
            _ => panic!("an entry without a rule is skipped"),
        }
        let partly = How::Partly {
            rules: vec!["hooks/pin"],
            off: vec!["hooks/toml"],
        };
        match jobs.start(&check(partly)) {
            Ok(Job::InProcess(thread)) => match thread.join().expect("ended") {
                (findings, Verdict::Failed(printed)) => {
                    let printed = String::from_utf8(printed).expect("UTF-8");
                    assert!(printed.starts_with("nuc: nuc.toml: "), "{printed}");
                    assert!(
                        printed.ends_with(" — nuc.toml leaves off hooks/toml\n"),
                        "{printed}"
                    );
                    assert!(findings.is_empty());
                }
                (_, verdict) => panic!("{verdict:?}"),
            },
            _ => panic!("an entry with a rule on runs in-process"),
        }
    }

    /// A pass ends as it starts, without a process, as passed with its line and a time, in changed
    /// mode too, where only a self-test run as bash may be skipped
    /// (API-gate-runs-runner-lists §4).
    #[test]
    fn a_pass_ends_at_once_as_passed_with_its_line() {
        // The pass reads nothing, so any directory stands for the root.
        let root = PathBuf::from(".");
        let tree = Tree::new(root.clone()).expect("a directory is a tree");
        let check = gate::Check {
            label: "Fixups check".to_owned(),
            how: How::Pass("passed\n"),
            sensor: false,
        };
        for changed in [None, Some(&gate::Changes::of_branch(Vec::new()))] {
            let jobs = Jobs {
                tree: &tree,
                root: &root,
                processes: None,
                changed,
            };
            match jobs.start(&check) {
                Err((timed, Verdict::Passed(printed), findings)) => {
                    assert!(timed);
                    assert_eq!(printed, b"passed\n");
                    assert!(findings.is_empty());
                }
                Err((_, verdict, _)) => panic!("{verdict:?}"),
                Ok(_) => panic!("a pass started a job"),
            }
        }
    }
}
