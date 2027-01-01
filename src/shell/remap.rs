//! `nuc remap [--check] <map file> [--repo <path>]`: the shell of the port of the normalize
//! skill's `remap.sh` (API-remap-moves-accepted-citations). It reads the map from the working
//! directory, finds the top of the repository, lists the files as the script lists them, reads
//! each it does not skip, writes those the core changed, and prints what the script prints, on the
//! same streams. It reads no `nuc.toml`, as the script reads none, and exits with the script's
//! codes: every refusal prints its `remap: ` lines on the standard error and exits 1.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::remap;

use super::git;
use super::tree::Tree;

/// The exit of a refusal, the script's 1.
const REFUSED: u8 = 1;

/// `nuc remap`: the run, its refusal printed by its lines.
pub(super) fn run(args: &[&str]) -> Result<u8, String> {
    match remapped(args) {
        Ok(code) => Ok(code),
        Err(lines) => {
            let mut err = io::stderr().lock();
            for line in lines {
                let _ = err.write_all(&[line.as_slice(), b"\n"].concat());
            }
            Ok(REFUSED)
        }
    }
}

/// A file of the run: its path as git lists it, where it stands, and its bytes, read or rewritten.
struct Entry {
    listed: Vec<u8>,
    path: PathBuf,
    bytes: Vec<u8>,
}

/// The run, or the lines of its refusal, each the bytes the script prints.
fn remapped(args: &[&str]) -> Result<u8, Vec<Vec<u8>>> {
    let one = |why: String| vec![why.into_bytes()];
    let arguments = remap::arguments(args).map_err(one)?;
    let check = arguments.check;
    let (map_bytes, map_path) = if arguments.map.is_empty() {
        None
    } else {
        read_map(Path::new(arguments.map)).map_err(|why| one(format!("{}{why}", remap::PREFIX)))?
    }
    .ok_or_else(|| one(remap::no_map(arguments.map)))?;
    let start = match arguments.repo {
        Some(repo) => PathBuf::from(repo),
        None => env::current_dir().map_err(|e| {
            one(format!(
                "{}the current directory is unreadable: {e}",
                remap::PREFIX
            ))
        })?,
    };
    let root = git::toplevel(&start).map_err(|why| {
        // A git that cannot decide says why; any other failure is the script's one refusal.
        if why.ends_with("not decided") {
            one(format!("{}{why}", remap::PREFIX))
        } else {
            one(remap::OUTSIDE.to_owned())
        }
    })?;
    let map = remap::read_map(&map_bytes)?;
    let undecided = |why: String| one(format!("{}{why}", remap::PREFIX));
    let tree = Tree::new(root).map_err(undecided)?;
    let pinned = tree.read_pinned().map_err(undecided)?;
    let own = map_path
        .strip_prefix(tree.real_root())
        .ok()
        .map(|relative| {
            relative
                .components()
                .map(|part| part.as_os_str().as_encoded_bytes().to_vec())
                .collect::<Vec<_>>()
                .join(&b'/')
        });
    let listed = listed(&tree).map_err(undecided)?;
    // A line of a base ADR moves under docs/adr/ where the tree lists the file of each successor.
    let map = map.holding(|file| listed.binary_search_by(|p| p.as_slice().cmp(file)).is_ok());
    let read = read_files(&tree, listed, own.as_deref(), &pinned).map_err(undecided)?;
    // A held line moves in an accepted project ADR and its row of the index alone, so every
    // status is read before the first file is rewritten.
    let accepted = read
        .iter()
        .filter_map(|file| remap::accepted_adr(&file.listed, &file.bytes))
        .collect();
    let map = map.accepting(accepted);
    let mut changed = false;
    let mut moves = Vec::new();
    let mut left = Vec::new();
    let mut sections = Vec::new();
    let mut written = Vec::new();
    for Entry {
        listed: raw,
        path,
        bytes,
    } in read
    {
        let rewritten = remap::rewrite(&map, &raw, &bytes);
        moves.extend(rewritten.moves);
        left.extend(rewritten.left);
        sections.extend(rewritten.sections);
        if rewritten.bytes != bytes {
            changed = true;
            if !check {
                written.push(Entry {
                    listed: raw,
                    path,
                    bytes: rewritten.bytes,
                });
            }
        }
    }
    // Every file is written before the first path is printed, so that a refusal to write leaves
    // nothing on stdout (API-remap-moves-accepted-citations §8).
    for file in &written {
        write_file(&file.path, &file.bytes).map_err(undecided)?;
    }
    let mut out = io::stdout().lock();
    for file in &written {
        let _ = out.write_all(&[file.listed.as_slice(), b"\n"].concat());
    }
    if check {
        for line in &moves {
            let _ = out.write_all(&[line.as_slice(), b"\n"].concat());
        }
    }
    let _ = out.flush();
    let mut err = io::stderr().lock();
    list(&mut err, remap::LEFT_HEADING, &left);
    list(&mut err, remap::SECTIONS_HEADING, &sections);
    // The closing line counts the moves `--check` would print and the paths printed
    // (API-remap-lists-what-it-leaves §5).
    if !check {
        let _ = writeln!(err, "{}", remap::closing(moves.len(), written.len()));
    }
    Ok(remap::exit(check, changed, !left.is_empty()))
}

/// The lines of a list on the standard error after its heading, nothing where it is empty.
fn list(err: &mut impl Write, heading: &str, lines: &[Vec<u8>]) {
    if !lines.is_empty() {
        let _ = writeln!(err, "{heading}");
        for line in lines {
            let _ = err.write_all(&[line.as_slice(), b"\n"].concat());
        }
    }
}

/// Each listed file the run reads, as the script reads it: its path as git lists it, where it
/// stands, and its bytes. It skips the map, a pinned hook, a symbolic link, a path that is no
/// regular file, and a file that is no text.
fn read_files(
    tree: &Tree,
    listed: Vec<Vec<u8>>,
    own: Option<&[u8]>,
    pinned: &BTreeSet<String>,
) -> Result<Vec<Entry>, String> {
    let mut read = Vec::new();
    for raw in listed {
        if own == Some(raw.as_slice()) || pinned.iter().any(|path| path.as_bytes() == raw) {
            continue;
        }
        let Some(path) = git::relative_path(&tree.root, &raw) else {
            continue;
        };
        // The script's `-f` and `-L` on the path as git lists it. Only the path's own metadata is
        // read here: `Tree::read_bytes` below resolves it and refuses one outside the repository
        // before a byte of it is read.
        if !path.is_file() || path.is_symlink() {
            continue;
        }
        let Some(bytes) = tree.read_bytes(&path)? else {
            continue;
        };
        if !remap::is_text(&bytes) {
            continue;
        }
        read.push(Entry {
            listed: raw,
            path,
            bytes,
        });
    }
    Ok(read)
}

/// The files of the tree as `git ls-files` lists them, in the order of their bytes, each once.
fn listed(tree: &Tree) -> Result<Vec<Vec<u8>>, String> {
    let mut listed = tree.listed_lines()?;
    listed.sort();
    listed.dedup();
    Ok(listed)
}

/// The bytes of the map at `path`, read from the working directory where it is relative, and where
/// it stands, its directory resolved, as the script names it by `pwd -P`; none where it is no
/// file, as `-f` finds it. The map may stand outside the repository: its path is the one
/// argument of `nuc remap` read outside it (API-remap-moves-accepted-citations §3).
fn read_map(path: &Path) -> Result<Option<(Vec<u8>, PathBuf)>, String> {
    if !path.is_file() {
        return Ok(None);
    }
    // A file has a name; its directory is the working directory where the path names none.
    let name = path.file_name().unwrap_or(path.as_os_str());
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let bytes = fs::read(path).map_err(|e| format!("{}: unreadable — {e}", path.display()))?;
    let dir =
        fs::canonicalize(parent).map_err(|e| format!("{}: unreadable — {e}", path.display()))?;
    Ok(Some((bytes, dir.join(name))))
}

/// Writes the new bytes of a file of the working tree the run changed, at the path git lists
/// below the root, which is no symbolic link and was read inside the repository.
fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("{}: unwritable — {e}", path.display()))
}
