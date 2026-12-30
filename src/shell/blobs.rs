//! `nuc blobs <list>`: the shell of the writer of a blob list (API-blob-lists-written-and-pinned).
//! It
//! finds the root of the working tree, reads the list and the files it names, has git alone hash
//! them as `docs/base-blobs` and `hooks/pin` do, refusing a file under a filter (Q-7), and writes
//! the one file the core gives. It writes nothing on the standard output, names the list and
//! whether it changed on the standard error, and writes nothing when it refuses.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;

use crate::blobs::{self, List, Refusal};

use super::tree::Tree;
use super::{PASSED, git, whole};

/// The refusal for `reason` with the message `why`, which may end in the words of a refusal
/// itself, dropped so that the key's words stand once.
fn refused(reason: &'static str, why: String) -> Refusal {
    let why = why
        .strip_suffix(" — not decided")
        .map_or(why.clone(), str::to_owned);
    Refusal::new(reason, why)
}

/// `nuc blobs <list>`: the list written, or the refusal keyed `[blobs/run:<reason>]`.
pub(super) fn run(args: &[&str]) -> Result<u8, String> {
    written(args).map_err(|refusal| refusal.to_string())
}

/// The run, or its refusal.
fn written(args: &[&str]) -> Result<u8, Refusal> {
    let list = List::parse(args)?;
    let unreadable = |why: String| refused("unreadable", why);
    let start = env::current_dir()
        .map_err(|e| unreadable(format!("the current directory is unreadable: {e}")))?;
    let root = git::toplevel(&start).map_err(unreadable)?;
    let tree = Tree::new(root).map_err(unreadable)?;
    let path = tree.path(list.path());
    refuse_links(&tree.root, list.path())?;
    let (old, new) = match list {
        List::Base => {
            let base = tree.read_base().map_err(|why| refused("hash", why))?;
            let blobs = base.blobs.map_err(|why| refused("hash", why))?;
            if blobs.is_empty() {
                return Err(Refusal::new(
                    "missing",
                    format!(
                        "docs/adr: no NUC- ADR, so no base for {} to list",
                        blobs::BASE
                    ),
                ));
            }
            (base.list, blobs::base_list(&blobs))
        }
        List::Hooks => {
            if !path.is_file() {
                return Err(Refusal::new(
                    "missing",
                    format!("{}: not found — it pins the hooks it names", blobs::HOOKS),
                ));
            }
            let old = tree
                .read_bytes(&path)
                .map_err(unreadable)?
                .ok_or_else(|| unreadable(format!("{}: unreadable", blobs::HOOKS)))?;
            let hooks = blobs::hooks_named(&old)?;
            let relatives: Vec<String> = hooks
                .iter()
                .map(|hook| format!(".githooks/{hook}"))
                .collect();
            if let Some(gone) = relatives
                .iter()
                .find(|relative| !tree.path(relative).is_file())
            {
                return Err(Refusal::new(
                    "missing",
                    format!("{gone}: no file, though {} names it", blobs::HOOKS),
                ));
            }
            let names: Vec<&str> = relatives.iter().map(String::as_str).collect();
            let mut hashed = BTreeMap::new();
            for ((hook, relative), blob) in hooks.iter().zip(&names).zip(tree.hash_files(&names)) {
                let blob = blob.map_err(|why| refused("hash", why))?.ok_or_else(|| {
                    Refusal::new("hash", format!("{relative}: git cannot hash it"))
                })?;
                hashed.insert(hook.clone(), blob);
            }
            let new = blobs::hooks_list(&old, &hashed)?;
            (Some(old), new)
        }
    };
    if old.as_deref() == Some(new.as_slice()) {
        eprintln!("nuc blobs: {} is already right", list.path());
        return Ok(PASSED);
    }
    write(&path, list.path(), "nuc blobs", &new).map_err(|why| Refusal::new("unreadable", why))?;
    eprintln!("nuc blobs: {} written", list.path());
    Ok(PASSED)
}

/// Refused where the list, or a directory above it in the working tree, is a symbolic link, which
/// a write would follow out of the list, or out of the repository (Q-8); keyed `missing`, as the
/// list is then no file of its own.
fn refuse_links(root: &Path, relative: &str) -> Result<(), Refusal> {
    match link_on(root, relative) {
        Some(at) => Err(Refusal::new(
            "missing",
            format!(
                "{relative}: {} is a symbolic link, which nuc blobs does not write through",
                at.display()
            ),
        )),
        None => Ok(()),
    }
}

/// The first symbolic link on the way from `root` to the file `relative` names, the file itself
/// among them: what a write would follow out of the file, or out of the repository (Q-8). `nuc
/// blobs` and `nuc budget` refuse the file then.
pub(super) fn link_on(root: &Path, relative: &str) -> Option<std::path::PathBuf> {
    let mut at = root.to_path_buf();
    for part in relative.split('/') {
        at.push(part);
        if fs::symlink_metadata(&at).is_ok_and(|meta| meta.file_type().is_symlink()) {
            return Some(at);
        }
    }
    None
}

/// The list at `relative`, `path` from the root, written whole by the shell's one writer, made
/// beside it anew and renamed over it, so that a write that fails leaves the list as it was. A
/// path already standing beside the list, a link out of the repository among them, refuses the
/// write before it, named, and is neither written through nor removed (Q-8). `nuc blobs` and
/// `nuc budget`, named `command`, write their lists so.
pub(super) fn write(
    path: &Path,
    relative: &str,
    command: &str,
    bytes: &[u8],
) -> Result<(), String> {
    if whole::stands_beside(path) {
        return Err(format!(
            "{relative}.nuc-tmp: stands beside {relative}, where {command} writes the list anew; \
             remove it and run {command} again"
        ));
    }
    whole::write(path, bytes, None).map_err(|e| format!("{}: unwritable — {e}", path.display()))
}
