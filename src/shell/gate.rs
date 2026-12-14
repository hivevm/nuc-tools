//! `nuc gate` (API-gate-runs-check-all-list): reads the runner's list and `nuc.toml`, has the core
//! plan the run, holds the lock, runs the checks of the plan side by side, as many at once as
//! `NUC_GATE_JOBS` says, in-process as `nuc check` rules or a `nuc sense` sensor on a thread each,
//! or as bash, prints the findings on the standard output and the core's report on the standard
//! error, both in the order of the list, and exits 0, 1, or 2. A TERM, INT, or HUP stops each
//! script it started and ends the run by that signal, on Unix. It is the one module of `nuc` that
//! spawns a process other than git: the bash it finds on an absolute entry of the `PATH`, with the
//! script and the line's arguments, never through a shell (SEC-gate-runs-declared-commands).

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::config;
use crate::format::Format;
use crate::gate::{self, How, Placed, Ran, Verdict};
use crate::rules;

use super::tree::Tree;
use super::{FOUND, PASSED, git, running, sense};

/// `nuc gate [--changed] [--verbose]` in the repository `nuc` runs in, each option as often as
/// the runner takes it.
pub(super) fn run(options: &[&str]) -> Result<u8, String> {
    let (mut changed_mode, mut verbose) = (false, false);
    for option in options {
        match *option {
            "--changed" => changed_mode = true,
            "--verbose" => verbose = true,
            _ => return Err(gate::USAGE.to_owned()),
        }
    }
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
    let runner = tree.read_bytes(&root.join(gate::RUNNER))?.ok_or_else(|| {
        format!(
            "{}: not found — nuc gate has no list of checks to run — not decided",
            gate::RUNNER
        )
    })?;
    let list = gate::read_list(&runner)?;
    // The rules nuc.toml turns on; none where it cannot be read, which each check in-process
    // fails on.
    let turned_on = tree
        .read(&root.join("nuc.toml"))
        .ok()
        .flatten()
        .and_then(|text| config::read(&text, running()).ok())
        .map(|config| config.rules);
    let placed = placed(&tree);
    let plan = gate::plan(
        &list,
        turned_on.as_deref(),
        placed,
        &blobs(&tree, &list, placed),
    );
    let as_bash = plan
        .iter()
        .any(|check| matches!(check.how, How::Bash { .. }));
    // Changed mode skips only a self-test run as bash: where none is, it reads no change.
    let self_test_as_bash = plan
        .iter()
        .any(|check| matches!(&check.how, How::Bash { script, .. } if gate::is_self_test(script)));
    let changed = if changed_mode && self_test_as_bash {
        changed(&root)?
    } else {
        None
    };
    let bash = if as_bash {
        Some(Bash::new(&root)?)
    } else {
        None
    };
    #[cfg(unix)]
    signals::catch();
    let lock = Lock::hold(&root)?;
    let mut bash = bash;
    if let (Some(bash), Some(lock)) = (bash.as_mut(), lock.as_ref()) {
        bash.holder = Some(lock.pid);
    }
    let mut jobs = Jobs {
        tree: &tree,
        root: &root,
        bash: bash.as_ref(),
        changed: changed.as_deref(),
        lock,
    };
    let ran = jobs.run(plan, max_jobs);
    drop(jobs.lock.take());
    // A signal after the last check ended still ends the run by it.
    #[cfg(unix)]
    if let Some(signal) = signals::caught() {
        signals::end_by(signal);
    }
    let mut runs = Vec::new();
    for (findings, run) in ran {
        // The findings of the checks in-process, in the order of the list.
        let _ = std::io::stdout().write_all(&findings);
        runs.push(run);
    }
    let (report, failed) = gate::report(&runs, started.elapsed().as_secs(), verbose);
    // A standard error that cannot be written takes the report with it, as it would the runner's.
    let _ = std::io::stderr().write_all(&report);
    Ok(if failed { FOUND } else { PASSED })
}

/// What a check of the plan runs as while it runs: a script as bash, or a check in-process on a
/// thread of its own, which returns its findings and its verdict.
enum Job {
    Bash(Started),
    InProcess(JoinHandle<(Vec<u8>, Verdict)>),
}

/// The run of a plan: what each check needs, and the lock the run holds, if any.
struct Jobs<'a> {
    tree: &'a Tree,
    root: &'a Path,
    bash: Option<&'a Bash>,
    changed: Option<&'a [Vec<u8>]>,
    lock: Option<Lock>,
}

/// How often the run looks whether a check has ended or a signal came.
const POLL: Duration = Duration::from_millis(10);

impl Jobs<'_> {
    /// Each check of the plan run, at most `max` at once, as the runner's `run` starts them in
    /// the order of the list, a skipped one taking no place: its findings on the standard output
    /// and how it ran, in the order of the list. A signal stops every check still running and
    /// ends the run by it (`stop`).
    fn run(&mut self, plan: Vec<gate::Check>, max: usize) -> Vec<(Vec<u8>, Ran)> {
        let mut done: Vec<Option<(Vec<u8>, Ran)>> = plan.iter().map(|_| None).collect();
        let mut running: Vec<(usize, gate::Check, Instant, Job)> = Vec::new();
        let mut next = plan.into_iter().enumerate();
        let mut more = true;
        loop {
            #[cfg(unix)]
            if let Some(signal) = signals::caught() {
                self.stop(&mut running, signal);
            }
            let mut i = 0;
            while i < running.len() {
                if ended(&mut running[i].3) {
                    let (n, check, start, job) = running.swap_remove(i);
                    let (findings, verdict) = match job {
                        Job::Bash(started) => (Vec::new(), started.finish()),
                        Job::InProcess(thread) => thread.join().unwrap_or_else(|_| {
                            (
                                Vec::new(),
                                Verdict::Failed(b"nuc: the check in-process panicked\n".to_vec()),
                            )
                        }),
                    };
                    done[n] = Some((findings, ran(check, Some(start), verdict)));
                } else {
                    i += 1;
                }
            }
            while more && running.len() < max {
                let Some((n, check)) = next.next() else {
                    more = false;
                    break;
                };
                let start = Instant::now();
                match self.start(&check) {
                    Ok(job) => running.push((n, check, start, job)),
                    Err((timed, verdict)) => {
                        done[n] = Some((Vec::new(), ran(check, timed.then_some(start), verdict)));
                    }
                }
            }
            if !more && running.is_empty() {
                break;
            }
            std::thread::sleep(POLL);
        }
        done.into_iter()
            .map(|run| run.expect("each check of the plan ran"))
            .collect()
    }

    /// The check started, or, where it does not run or cannot start, whether it shows a time and
    /// its verdict.
    fn start(&self, check: &gate::Check) -> Result<Job, (bool, Verdict)> {
        match &check.how {
            How::Skipped(why) => Err((false, Verdict::Skipped(gate::skipped(why).into()))),
            How::Bash { script, .. }
                if self
                    .changed
                    .is_some_and(|changed| !needs_run(self.tree, script, changed)) =>
            {
                Err((false, Verdict::Skipped(gate::UNCHANGED.into())))
            }
            How::Bash { script, args, why } => {
                let bash = self.bash.expect("found for a line run as bash");
                bash.start(script, args, why)
                    .map(Job::Bash)
                    .map_err(|verdict| (true, verdict))
            }
            How::Sense(name, args) => {
                let (root, name, args) = (self.root.to_path_buf(), *name, args.clone());
                Ok(Job::InProcess(std::thread::spawn(move || {
                    (Vec::new(), sensed(&root, name, &args))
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

    /// On a signal, as the runner's `stop` on its trap: TERM to each script still running, a wait
    /// for each to end, the lock released, and the run ended by the signal it got. A check
    /// in-process ends with the run; what a script started in turn may outlive it.
    #[cfg(unix)]
    fn stop(&mut self, running: &mut [(usize, gate::Check, Instant, Job)], signal: i32) -> ! {
        for (_, _, _, job) in running.iter_mut() {
            if let Job::Bash(started) = job {
                signals::terminate(&started.child);
            }
        }
        for (_, _, _, job) in running.iter_mut() {
            if let Job::Bash(started) = job {
                let _ = started.child.wait();
            }
        }
        drop(self.lock.take());
        signals::end_by(signal)
    }
}

/// Whether the job has ended: the script has exited, or the thread has returned.
fn ended(job: &mut Job) -> bool {
    match job {
        Job::Bash(started) => !matches!(started.child.try_wait(), Ok(None)),
        Job::InProcess(thread) => thread.is_finished(),
    }
}

/// How the check ran, with the whole seconds since `start`, none where it did not run.
fn ran(check: gate::Check, start: Option<Instant>, verdict: Verdict) -> Ran {
    Ran {
        label: check.label,
        seconds: start.map(|start| start.elapsed().as_secs()),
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

/// Where `nuc check` and `nuc sense` place the tree: at the release its README names; at the
/// newest release `nuc` knows where it names `unreleased`, as `nuc sense` reports for it; for a
/// README that names no release, only where `docs/template-release` reports the line; nowhere for
/// `nuc check` without a README; and nowhere before the earliest release whose checks this `nuc`
/// ports. A README that cannot be read is placed at the newest release, and the check in-process
/// fails on it.
fn placed(tree: &Tree) -> Placed {
    match tree.read_checked(&tree.root.join("README.md")) {
        Ok(None) => Placed::NoReadme,
        Ok(Some(readme)) => match rules::docs_template_release::carried(&readme) {
            Some(rules::Carried::Release(release)) if release < super::EARLIEST_RELEASE => {
                Placed::Before
            }
            Some(rules::Carried::Release(release)) => Placed::At(release),
            Some(rules::Carried::Unreleased) => Placed::At(gate::newest()),
            None => Placed::NoLine,
        },
        Err(_) => Placed::At(gate::newest()),
    }
}

/// The blob of each file the plan of the list compares, each script of the list that `nuc gate`
/// ports and the libraries the template's script of the release the tree is placed at sources,
/// as git would store the file, or why it has none (API-gate-runs-check-all-list §2). One
/// `git check-attr` and one `git hash-object` hash them all.
fn blobs(tree: &Tree, list: &[gate::Line], placed: Placed) -> gate::Blobs {
    let files = gate::to_hash(list, placed);
    let (present, absent): (Vec<&str>, Vec<&str>) = files
        .iter()
        .map(String::as_str)
        .partition(|file| tree.path(file).is_file());
    let mut blobs: gate::Blobs = absent
        .into_iter()
        .map(|file| (file.to_owned(), Err("it is no file".to_owned())))
        .collect();
    for (file, blob) in present.iter().zip(tree.hash_files(&present)) {
        let blob = blob.and_then(|blob| blob.ok_or_else(|| "git cannot hash it".to_owned()));
        blobs.insert((*file).to_owned(), blob);
    }
    blobs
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
    Ok(Some(
        paths
            .split(|&b| b == 0)
            .filter(|path| !path.is_empty())
            .map(<[u8]>::to_vec)
            .collect(),
    ))
}

/// Whether the self-test `script`, run as bash, runs in changed mode, as the core decides from its
/// text, read through the tree, none where it cannot be read, and each path it names tested from
/// the root as the bash's `-e "$ROOT/$path"` tests it, a symbolic link followed.
fn needs_run(tree: &Tree, script: &str, changed: &[Vec<u8>]) -> bool {
    let text = tree.read_bytes(&tree.path(script)).ok().flatten();
    gate::needs_run(
        script,
        text.as_deref(),
        |path| under_root(&tree.root, path).is_some_and(|path| path.exists()),
        changed,
    )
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

/// How a line runs as bash: the root, the bash found on the `PATH`, or why none was, the
/// variables `git rev-parse --local-env-vars` names, which no script gets (Q-9), and the process
/// id of the run that holds the lock, which each script gets as `NUC_GATE_LOCK_HOLDER`.
struct Bash {
    root: PathBuf,
    found: Option<PathBuf>,
    unset: Vec<String>,
    holder: Option<u32>,
}

/// A script started as bash: the process, the bytes it printed so far, and the end of its output.
struct Started {
    child: Child,
    output: Arc<Mutex<Vec<u8>>>,
    end: mpsc::Receiver<()>,
}

impl Started {
    /// The verdict of the script once it has exited: passed where it exits 0, else failed, with
    /// what it printed, the rest of its output awaited for a moment.
    fn finish(mut self) -> Verdict {
        let status = self.child.wait();
        let _ = self.end.recv_timeout(OUTPUT_GRACE);
        // The bytes as the script wrote them, passed on unchanged (Q-10).
        let printed = std::mem::take(
            &mut *self
                .output
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        match status {
            Ok(status) if status.success() => Verdict::Passed(printed),
            Ok(_) => Verdict::Failed(printed),
            Err(e) => {
                Verdict::Failed(format!("nuc: the script could not be awaited: {e}\n").into())
            }
        }
    }
}

/// The program `bash` is found as: `bash.exe` on Windows, which accepts only an executable there.
const BASH: &str = if cfg!(windows) { "bash.exe" } else { "bash" };

/// How long `nuc gate` waits for the rest of a script's output once the script has ended: a
/// process it started in the background may hold the output open, and the runner waits for the
/// script alone.
const OUTPUT_GRACE: Duration = Duration::from_millis(500);

impl Bash {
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

    /// `bash <root>/<script> <args>...` started, spawned directly from the root with the
    /// environment `nuc gate` got, git's local variables removed, the holder of the lock set, and
    /// no input, its standard output and error kept together in their order and as bytes, as the
    /// runner's `> file 2>&1` keeps them. A bash found nowhere, or one that cannot be started,
    /// fails the check, naming `why` the line runs as bash.
    fn start(&self, script: &str, args: &[String], why: &str) -> Result<Started, Verdict> {
        let Some(bash) = &self.found else {
            return Err(Verdict::Failed(
                format!(
                    "nuc: {script} runs as bash, since {why}, and no absolute entry of the PATH \
                     holds {BASH}\n"
                )
                .into(),
            ));
        };
        let cannot = |e: std::io::Error| {
            Verdict::Failed(format!("nuc: {} could not run {script}: {e}\n", bash.display()).into())
        };
        let mut path: OsString = self.root.as_os_str().to_owned();
        path.push("/");
        path.push(script);
        let (reader, writer) = std::io::pipe().map_err(cannot)?;
        let spawned = {
            let mut command = Command::new(bash);
            command
                .arg(&path)
                .args(args)
                .current_dir(&self.root)
                .stdin(Stdio::null());
            for name in &self.unset {
                command.env_remove(name);
            }
            if let Some(holder) = self.holder {
                command.env(HOLDER, holder.to_string());
            }
            match writer.try_clone() {
                Ok(out) => command.stdout(out).stderr(writer).spawn(),
                Err(e) => Err(e),
            }
            // The command, and the ends of the pipe it holds, drop here, so that the reader sees
            // the end once the script and what it started close theirs.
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
        Ok(Started { child, output, end })
    }
}

/// The program `name` on the first absolute entry of the `PATH` that holds it as an executable
/// file, as a path the spawn takes without a search of its own; an empty entry, which names the
/// current directory, and a relative one are skipped (SEC-gate-runs-declared-commands §3). None
/// where no entry holds it.
fn resolve(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|path| executable(path))
}

/// Whether the path is a file a spawn can execute: one with an execute bit on Unix.
#[cfg(unix)]
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/// Whether the path is a file a spawn can execute: on Windows, any file of the name, which ends in
/// `.exe`.
#[cfg(not(unix))]
fn executable(path: &Path) -> bool {
    path.is_file()
}

/// The variable that marks a run beneath the run holding the lock, which takes none.
const HOLDER: &str = "NUC_GATE_LOCK_HOLDER";

/// The variable that names the lock in place of its default.
const LOCK: &str = "NUC_GATE_LOCK";

/// The lock's directory in the common git directory, where `NUC_GATE_LOCK` names none: one for
/// every worktree of the repository (SEC-gate-runs-declared-commands §6, Q-8).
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
            #[cfg(unix)]
            if let Some(signal) = signals::caught() {
                signals::end_by(signal);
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

/// The signals that stop a run of `nuc gate`, as they stop the runner, caught on Unix through the
/// C library the standard library links, which offers no handler of its own. A handler only notes
/// the signal; the run looks for it between its checks (`Jobs::run`). It starts no process.
#[cfg(unix)]
mod signals {
    use std::process::Child;
    use std::sync::atomic::{AtomicI32, Ordering};

    /// SIGHUP, SIGINT, and SIGTERM, whose numbers Linux and macOS share.
    const STOPPING: [i32; 3] = [1, 2, 15];

    /// SIGTERM, which the runner's `kill` sends each check.
    const TERM: i32 = 15;

    /// The signal caught, 0 for none.
    static CAUGHT: AtomicI32 = AtomicI32::new(0);

    // SAFETY: the declarations match POSIX's `signal` and `kill`, with `int` and `pid_t` as `i32`
    // on Linux and macOS, and a handler as a nullable function pointer, null being `SIG_DFL`.
    unsafe extern "C" {
        fn signal(signum: i32, handler: Option<extern "C" fn(i32)>) -> usize;
        safe fn kill(pid: i32, signum: i32) -> i32;
    }

    /// The handler: an atomic store, which is safe in a signal handler.
    extern "C" fn note(signum: i32) {
        CAUGHT.store(signum, Ordering::SeqCst);
    }

    /// Each stopping signal caught from now on.
    pub(super) fn catch() {
        for signum in STOPPING {
            // SAFETY: the handler only stores into an atomic.
            unsafe { signal(signum, Some(note)) };
        }
    }

    /// The signal caught, if any.
    pub(super) fn caught() -> Option<i32> {
        Some(CAUGHT.load(Ordering::SeqCst)).filter(|&signum| signum != 0)
    }

    /// TERM sent to the child, which may have ended already.
    pub(super) fn terminate(child: &Child) {
        if let Ok(pid) = i32::try_from(child.id()) {
            kill(pid, TERM);
        }
    }

    /// The process ended by `signum`, as it would have been without the handler, so that its
    /// caller sees the signal; by exit 128 + `signum` should the signal not end it.
    pub(super) fn end_by(signum: i32) -> ! {
        // SAFETY: the default action, which a handler does not run.
        unsafe { signal(signum, None) };
        if let Ok(pid) = i32::try_from(std::process::id()) {
            kill(pid, signum);
        }
        std::process::exit(128 + signum)
    }
}
