//! `nuc gate` (API-gate-runs-check-all-list): reads the runner's list and `nuc.toml`, has the core
//! plan the run, runs each check of the plan one after another, in-process as `nuc check` rules or
//! a `nuc sense` sensor, or as bash, prints the findings on the standard output and the core's
//! report on the standard error, and exits 0, 1, or 2. It is the one module of `nuc` that spawns a
//! process other than git: the bash it finds on an absolute entry of the `PATH`, with the script
//! and the line's arguments, never through a shell (SEC-gate-runs-declared-commands).

use std::env;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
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
    let mut runs = Vec::new();
    for check in plan {
        let start = Instant::now();
        // Whether the check ran, which shows its time, and its verdict.
        let (timed, verdict) = match check.how {
            How::Skipped(why) => (false, Verdict::Skipped(gate::skipped(&why).into())),
            How::Bash { script, .. }
                if changed
                    .as_ref()
                    .is_some_and(|changed| !needs_run(&tree, &script, changed)) =>
            {
                (false, Verdict::Skipped(gate::UNCHANGED.into()))
            }
            How::Bash { script, args, why } => {
                let bash = bash.as_ref().expect("found for a line run as bash");
                (true, bash.run(&script, &args, &why))
            }
            How::Sense(name, args) => (true, sensed(&root, name, &args)),
            How::InProcess(rules) => (true, checked(&root, &rules)),
        };
        runs.push(Ran {
            label: check.label,
            seconds: timed.then(|| start.elapsed().as_secs()),
            verdict,
            sensor: check.sensor,
        });
    }
    let (report, failed) = gate::report(&runs, started.elapsed().as_secs(), verbose);
    // A standard error that cannot be written takes the report with it, as it would the runner's.
    let _ = std::io::stderr().write_all(&report);
    Ok(if failed { FOUND } else { PASSED })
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

/// The verdict of `nuc check` with `rules`, its findings printed on the standard output.
fn checked(root: &Path, rules: &[&str]) -> Verdict {
    match super::checked(root.to_path_buf(), |id| rules.contains(&id)) {
        Ok(checked) => {
            print!("{}", checked.document(Format::Text));
            let summary = format!("{}\n", checked.summary()).into_bytes();
            if checked.findings.is_empty() {
                Verdict::Passed(summary)
            } else {
                Verdict::Failed(summary)
            }
        }
        Err(why) => Verdict::Failed(format!("nuc: {why}\n").into()),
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

/// How a line runs as bash: the root, the bash found on the `PATH`, or why none was, and the
/// variables `git rev-parse --local-env-vars` names, which no script gets (Q-9).
struct Bash {
    root: PathBuf,
    found: Option<PathBuf>,
    unset: Vec<String>,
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
        })
    }

    /// The verdict of `bash <root>/<script> <args>...`, spawned directly from the root with the
    /// environment `nuc gate` got, git's local variables removed, and no input, its standard
    /// output and error kept together in their order and as bytes, as the runner's `> file 2>&1`
    /// keeps them: passed where it exits 0, else failed. A bash found nowhere, or one that cannot
    /// be started, fails the check, naming `why` the line runs as bash.
    fn run(&self, script: &str, args: &[String], why: &str) -> Verdict {
        let Some(bash) = &self.found else {
            return Verdict::Failed(format!(
                "nuc: {script} runs as bash, since {why}, and no absolute entry of the PATH holds \
                 {BASH}\n"
            )
            .into());
        };
        let cannot = |e: std::io::Error| {
            Verdict::Failed(format!("nuc: {} could not run {script}: {e}\n", bash.display()).into())
        };
        let mut path: OsString = self.root.as_os_str().to_owned();
        path.push("/");
        path.push(script);
        let (reader, writer) = match std::io::pipe() {
            Ok(pipe) => pipe,
            Err(e) => return cannot(e),
        };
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
            match writer.try_clone() {
                Ok(out) => command.stdout(out).stderr(writer).spawn(),
                Err(e) => Err(e),
            }
            // The command, and the ends of the pipe it holds, drop here, so that the reader sees
            // the end once the script and what it started close theirs.
        };
        let mut child = match spawned {
            Ok(child) => child,
            Err(e) => return cannot(e),
        };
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
        let status = child.wait();
        let _ = end.recv_timeout(OUTPUT_GRACE);
        // The bytes as the script wrote them, passed on unchanged (Q-10).
        let printed = std::mem::take(
            &mut *output
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        match status {
            Ok(status) if status.success() => Verdict::Passed(printed),
            Ok(_) => Verdict::Failed(printed),
            Err(e) => cannot(e),
        }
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
