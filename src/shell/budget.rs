//! `nuc budget --lower`: the shell of the writer of the template's list of counts
//! (API-budget-silent-on-derived-trees). It finds the root of the working tree and refuses it where
//! `nuc check` refuses it, and a tree without `TEMPLATE-SETUP.md`; reads the list and its items as
//! the budget rules read them; and writes the one file the core gives, through no symbolic link.
//! The standard output carries the rises, each as the rule that names it gives it, its citation
//! moved by `cited` as `nuc check` moves it; the standard error names the list and what changed.
//! It writes nothing when it refuses.

use std::env;
use std::path::Path;

use crate::budget::{LIST, RUN, lower};
use crate::finding::Finding;
use crate::placement;
use crate::rules::{self, Inputs};

use super::tree::Tree;
use super::{FOUND, PASSED, blobs, config, git, running};

/// The refusal `[budget/run:<reason>]` with the message `why`, whose closing words of a refusal,
/// where it has them, are dropped so that they stand once.
fn refused(reason: &'static str, why: &str) -> String {
    debug_assert!(crate::budget::RUN_REASONS.contains(&reason), "{reason}");
    let why = why.strip_suffix(" — not decided").unwrap_or(why);
    format!("{why} — not decided [{RUN}:{reason}]")
}

/// `nuc budget --lower`: exit 0 where no rise is left, 1 where one is, or the refusal.
pub(super) fn run(args: &[&str]) -> Result<u8, String> {
    if args != ["--lower"] {
        return Err(refused("usage", "usage: nuc budget --lower"));
    }
    let unreadable = |why: String| refused("unreadable", &why);
    let start = env::current_dir()
        .map_err(|e| unreadable(format!("the current directory is unreadable: {e}")))?;
    let root = git::toplevel(&start).map_err(unreadable)?;
    let tree = Tree::new(root).map_err(unreadable)?;
    placed(&tree)?;
    let text = tree
        .read(&tree.root.join("nuc.toml"))
        .map_err(config::unreadable)?
        .ok_or_else(|| config::Refusal::Missing.to_string())?;
    config::read(&text, running()).map_err(|refusal| refusal.to_string())?;
    git::refuse_environment(&tree.root)?;
    if !tree.root.join("TEMPLATE-SETUP.md").is_file() {
        return Err(refused(
            "template",
            &format!(
                "TEMPLATE-SETUP.md: not found — {LIST} is the template's, which a take-up of a \
                 release replaces in a project"
            ),
        ));
    }
    if let Some(link) = blobs::link_on(&tree.root, LIST) {
        return Err(refused(
            "missing",
            &format!(
                "{LIST}: {} is a symbolic link, which nuc budget does not write through",
                link.display()
            ),
        ));
    }
    let path = tree.path(LIST);
    if !path.is_file() {
        return Err(refused(
            "missing",
            &format!("{LIST}: not found — it holds one line '<count> <item>' per item"),
        ));
    }
    let budget = tree.read_budget().map_err(unreadable)?;
    let lowered = lower(&budget)
        .ok_or_else(|| unreadable(format!("{LIST}: unreadable")))?
        .map_err(unreadable)?;
    // The rises cite the home in force, as the findings of `nuc check` do
    // (API-citations-follow-the-clause-home §6, §7).
    let (rises, _) = super::cited(&tree, Ok((rises(&budget, &lowered.list), Vec::new())))?;
    if budget.list.as_deref() != Some(lowered.list.as_slice()) {
        write(&path, &lowered.list)?;
        for (item, was, now) in &lowered.lowered {
            eprintln!("nuc budget: lowered {item} from {was} to {now}");
        }
        for item in &lowered.deleted {
            eprintln!("nuc budget: deleted the line of {item}, which is gone");
        }
        eprintln!("nuc budget: {LIST} written");
    } else {
        eprintln!("nuc budget: {LIST} is already right");
    }
    for rise in &rises {
        println!("{rise}");
    }
    Ok(if rises.is_empty() { PASSED } else { FOUND })
}

/// Refused where `nuc check` refuses the tree by its README: below the floor with `floor`, placed
/// nowhere with `release` (API-floor-at-v0-16-0 §1, §5).
fn placed(tree: &Tree) -> Result<(), String> {
    let readme = tree
        .read_checked(&tree.root.join("README.md"))
        .map_err(|why| refused("unreadable", &why))?;
    let placed = placement::of(readme.as_deref());
    let runner = tree.root.join(crate::check_lists::CHECK_ALL).is_file();
    if let Some(refusal) = placement::refused(&placed, runner, RUN) {
        return Err(refusal);
    }
    placement::checked_as(&placed, false).map_err(|why| refused("release", &why))?;
    Ok(())
}

/// The rises left in the list `list`, each as the budget rules give it: a line whose item counts
/// more words, `[budget/size:over]`, and an item without a line, `[budget/list:missing]`.
fn rises(budget: &crate::budget::Budget, list: &[u8]) -> Vec<Finding> {
    let mut budget = budget.clone();
    budget.list = Some(list.to_vec());
    let inputs = Inputs {
        budget,
        setup_file: true,
        ..Inputs::default()
    };
    let mut rises = Vec::new();
    // The two rules as `nuc check` runs them, from the list of every rule: their findings of a
    // rise, as they give them.
    for (id, reason) in [("budget/size", "over"), ("budget/list", "missing")] {
        for rule in rules::ALL.iter().filter(|rule| rule.id == id) {
            rises.extend(
                (rule.check)(&inputs)
                    .findings
                    .into_iter()
                    .filter(|finding| finding.reason == reason),
            );
        }
    }
    rises
}

/// The list written whole, as `nuc blobs` writes its list, or the refusal `unwritable`, a path
/// standing beside the list among them.
fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    blobs::write(path, LIST, "nuc budget", bytes).map_err(|why| refused("unwritable", &why))
}
