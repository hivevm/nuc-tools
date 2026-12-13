//! `nuc gate` (API-gate-runs-check-all-list): reads the runner's list and `nuc.toml`, has the core
//! plan the run, runs each check of the plan in-process, one after another, prints the findings on
//! the standard output and the core's report on the standard error, and exits 0, 1, or 2. It
//! executes nothing but git.

use std::env;
use std::time::Instant;

use crate::config;
use crate::format::Format;
use crate::gate::{self, How, Ran, Verdict};
use crate::rules;

use super::tree::Tree;
use super::{FOUND, PASSED, git, running};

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
    let plan = gate::plan(&list, turned_on.as_deref(), placed(&tree))?;
    let mut runs = Vec::new();
    for check in plan {
        let (seconds, verdict) = match check.how {
            How::Skipped(script) => (None, Verdict::Skipped(gate::skipped(&script))),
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
        });
    }
    let (report, failed) = gate::report(&runs, started.elapsed().as_secs(), verbose);
    eprint!("{report}");
    Ok(if failed { FOUND } else { PASSED })
}

/// Whether `nuc check` can place the template release the tree carries: a README, and no release
/// before the earliest whose checks this `nuc` ports. A README without a release line is placed,
/// since every `docs/` rule is on where the documentation check runs in-process, the Template
/// release rule among them, and the rules then report what every release reports. A README that
/// cannot be read is placed, and the check in-process fails on it.
fn placed(tree: &Tree) -> bool {
    match tree.read_checked(&tree.root.join("README.md")) {
        Ok(None) => false,
        Ok(Some(readme)) => !matches!(
            rules::docs_template_release::carried(&readme),
            Some(rules::Carried::Release(release)) if release < super::EARLIEST_RELEASE
        ),
        Err(_) => true,
    }
}
