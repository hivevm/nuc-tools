//! `nuc gate` (API-gate-runs-check-all-list): reads the runner's list and `nuc.toml`, has the core
//! plan the run, runs each check of the plan in-process, one after another, as `nuc check` rules
//! or a `nuc sense` sensor, prints the findings on the standard output and the core's report on the
//! standard error, and exits 0, 1, or 2. It executes nothing but git.

use std::env;
use std::time::Instant;

use crate::config;
use crate::format::Format;
use crate::gate::{self, How, Placed, Ran, Verdict};
use crate::rules;

use super::tree::Tree;
use super::{FOUND, PASSED, git, running, sense};

/// `nuc gate [--verbose]` in the repository `nuc` runs in.
pub(super) fn run(options: &[&str]) -> Result<u8, String> {
    let verbose = match options {
        [] => false,
        ["--verbose"] => true,
        _ => return Err(gate::USAGE.to_owned()),
    };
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
    )?;
    let mut runs = Vec::new();
    for check in plan {
        let (seconds, verdict) = match check.how {
            How::Skipped(why) => (None, Verdict::Skipped(gate::skipped(&why))),
            How::Sense(name, args) => {
                let start = Instant::now();
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                // The report is no finding: it stands in the check's output alone, with what a
                // failed `--require` writes on the standard error after it, as the runner holds
                // both.
                let verdict = match sense::sensed(root.clone(), name, &args) {
                    Ok(sense::Sensed { report, failed }) => {
                        let mut printed = String::from_utf8_lossy(&report).into_owned();
                        match failed {
                            Some(failed) => {
                                printed.push_str(&String::from_utf8_lossy(&failed));
                                Verdict::Failed(printed)
                            }
                            None => Verdict::Passed(printed),
                        }
                    }
                    Err(why) => Verdict::Failed(format!("nuc: {why}\n")),
                };
                (Some(start.elapsed().as_secs()), verdict)
            }
            How::InProcess(rules) => {
                let start = Instant::now();
                let verdict = match super::checked(root.clone(), |id| rules.contains(&id)) {
                    Ok(checked) => {
                        print!("{}", checked.document(Format::Text));
                        let summary = format!("{}\n", checked.summary());
                        if checked.findings.is_empty() {
                            Verdict::Passed(summary)
                        } else {
                            Verdict::Failed(summary)
                        }
                    }
                    Err(why) => Verdict::Failed(format!("nuc: {why}\n")),
                };
                (Some(start.elapsed().as_secs()), verdict)
            }
        };
        runs.push(Ran {
            label: check.label,
            seconds,
            verdict,
            sensor: check.sensor,
        });
    }
    let (report, failed) = gate::report(&runs, started.elapsed().as_secs(), verbose);
    eprint!("{report}");
    Ok(if failed { FOUND } else { PASSED })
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
