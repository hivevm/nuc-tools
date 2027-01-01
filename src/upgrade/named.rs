//! The lines of the project that name a path the release deletes, each a judgment
//! `upgrade/path:named` at its `file:line` (API-upgrade-names-what-it-leaves).

use std::collections::{BTreeMap, BTreeSet};

use crate::adr;
use crate::bash;
use crate::config::Version;
use crate::finding::Finding;

use super::{Change, NAMED, PATH, Plan, Tree, tag};

/// The paths the release deletes: each that the old release holds and the new one lacks, a move
/// among them, where the tree as the plan leaves it, the project's `HEAD` with the plan's changes,
/// lacks it too.
pub fn deleted(old: &Tree, new: &Tree, plan: &Plan, head: &Tree) -> BTreeSet<String> {
    let left = |path: &String| match plan.changes.get(path) {
        Some(Change::Write(_)) => true,
        Some(Change::Delete) => false,
        None => head.contains_key(path),
    };
    old.keys()
        .filter(|path| !new.contains_key(*path) && !left(path))
        .cloned()
        .collect()
}

/// Whether the byte may not stand right before a named path: a letter, a digit, `_`, `-`, `.`, or
/// `/`.
fn glued_before(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/')
}

/// Whether the path starts at `at` of the line, whole: the byte before it none that
/// `glued_before` names, or a `./` with such a byte before it, or the line's start; the byte after
/// it none of a letter, a digit, `_`, `-`, and `/`, and no `.` with a letter or a digit after it.
fn whole(line: &[u8], at: usize, len: usize) -> bool {
    let start = match line[..at].strip_suffix(b"./") {
        Some(before) => before.len(),
        None => at,
    };
    let before = start == 0 || !glued_before(line[start - 1]);
    let after = match line.get(at + len..) {
        Some([b'.', next, ..]) => !next.is_ascii_alphanumeric(),
        Some([b, ..]) => !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'/')),
        _ => true,
    };
    before && after
}

/// The first offset at which the line names the path whole, if it does.
fn named_at(line: &[u8], path: &str) -> Option<usize> {
    let path = path.as_bytes();
    (0..line.len().saturating_sub(path.len() - 1))
        .find(|&at| line[at..].starts_with(path) && whole(line, at, path.len()))
}

/// Each line of `files`, the files of the tree as the plan leaves it by path with their bytes, that
/// names one of `deleted`, the paths the release `new` deletes. A file that `old` or `new_tree`
/// holds is not read, nor one the hooks' blob list among `files` pins, a superseded or rejected
/// ADR, `nuc.toml`, whose checks on a deleted file `checks` decides, or a file with a NUL byte or
/// of no UTF-8. A line of an accepted project ADR gets a message
/// of its own.
pub fn named<T: AsRef<[u8]>>(
    files: &BTreeMap<String, T>,
    deleted: &BTreeSet<String>,
    [old, new_tree]: [&Tree; 2],
    new: Version,
) -> Vec<Finding> {
    if deleted.is_empty() {
        return Vec::new();
    }
    let mut unread: BTreeSet<String> = files
        .get(crate::pin::LIST)
        .map(|list| crate::pin::pinned_files(list.as_ref()))
        .unwrap_or_default();
    let record: adr::Dir = files
        .iter()
        .filter_map(|(path, text)| {
            let name = path.strip_prefix("docs/adr/")?;
            (!name.contains('/')).then(|| (name.to_owned(), text.as_ref().to_vec()))
        })
        .collect();
    unread.extend(adr::named_inactive_paths(&record));
    unread.insert(super::checks::TOML.to_owned());
    let mut found = Vec::new();
    for (path, text) in files {
        let text = text.as_ref();
        if old.contains_key(path)
            || new_tree.contains_key(path)
            || unread.contains(path)
            || text.contains(&0)
            || std::str::from_utf8(text).is_err()
        {
            continue;
        }
        let accepted = crate::remap::accepted_adr(path.as_bytes(), text).is_some();
        for (n, line) in bash::awk_lines(text).into_iter().enumerate() {
            let mut names: Vec<(usize, &str)> = deleted
                .iter()
                .filter_map(|gone| Some((named_at(line, gone)?, gone.as_str())))
                .collect();
            if names.is_empty() {
                continue;
            }
            names.sort_unstable();
            let names: Vec<&str> = names.into_iter().map(|(_, gone)| gone).collect();
            let what = format!("names {}, which {} deletes", names.join(", "), tag(new));
            found.push(Finding {
                rule: PATH.id,
                reason: NAMED,
                file: path.clone(),
                line: Some(n + 1),
                message: if accepted {
                    format!(
                        "{what}, in an accepted ADR, which changes only by a successor; the line \
                         may stay as history"
                    )
                } else {
                    format!("{what}; rewrite the mention by hand")
                },
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrade::{Entry, Kind};

    fn tree(paths: &[&str]) -> Tree {
        paths
            .iter()
            .map(|path| {
                let entry = Entry {
                    kind: Kind::File,
                    object: (*path).to_owned(),
                };
                ((*path).to_owned(), entry)
            })
            .collect()
    }

    #[test]
    fn a_path_is_deleted_where_the_new_release_and_the_plan_s_tree_lack_it() {
        let old = tree(&["gone.sh", "moved.md", "kept.sh", "same.md", "written.md"]);
        let new = tree(&["moved/now.md", "same.md"]);
        let head = tree(&["gone.sh", "moved.md", "kept.sh", "same.md"]);
        let mut plan = Plan::default();
        plan.changes.insert("gone.sh".to_owned(), Change::Delete);
        plan.changes.insert("moved.md".to_owned(), Change::Delete);
        plan.changes.insert(
            "written.md".to_owned(),
            Change::Write(head["same.md"].clone()),
        );
        let gone: Vec<String> = deleted(&old, &new, &plan, &head).into_iter().collect();
        assert_eq!(gone, ["gone.sh", "moved.md"]);
    }

    #[test]
    fn a_path_is_named_from_the_root_and_whole() {
        let path = "a/b.sh";
        for (line, at) in [
            ("a/b.sh", Some(0)),
            ("see a/b.sh.", Some(4)),
            ("see `a/b.sh`, then", Some(5)),
            ("(./a/b.sh)", Some(3)),
            ("a/b.sh.bak a/b.sh", Some(11)),
            ("x/a/b.sh", None),
            ("x./a/b.sh", None),
            ("../a/b.sh", None),
            ("-a/b.sh", None),
            ("_a/b.sh", None),
            ("9a/b.sh", None),
            ("a/b.shx", None),
            ("a/b.sh9", None),
            ("a/b.sh_", None),
            ("a/b.sh-", None),
            ("a/b.sh/", None),
            ("a/b.sh.9", None),
            ("a/b.sh..", Some(0)),
            ("a/b.s", None),
            ("", None),
        ] {
            assert_eq!(named_at(line.as_bytes(), path), at, "{line}");
        }
    }

    #[test]
    fn a_line_naming_deleted_paths_is_one_judgment_in_the_order_of_the_line() {
        let deleted: BTreeSet<String> = ["z.sh", "a.md"].map(str::to_owned).into();
        let own = "ok\nz.sh then a.md and z.sh\n".to_owned();
        let pin = ".githooks/nuc.blobs".to_owned();
        let list = format!("{} pre-commit\n", "a".repeat(40));
        let files = BTreeMap::from([
            ("own.md".to_owned(), own.clone()),
            ("release.md".to_owned(), own.clone()),
            ("older.md".to_owned(), own.clone()),
            (".githooks/pre-commit".to_owned(), own.clone()),
            (pin, list),
            ("nul.md".to_owned(), format!("\0{own}")),
            ("nuc.toml".to_owned(), own.clone()),
        ]);
        let (old, new) = (tree(&["older.md"]), tree(&["release.md"]));
        let found = named(&files, &deleted, [&old, &new], Version(0, 17, 0));
        let at: Vec<(&str, Option<usize>, &str)> = found
            .iter()
            .map(|f| (f.file.as_str(), f.line, f.message.as_str()))
            .collect();
        assert_eq!(
            at,
            [(
                "own.md",
                Some(2),
                "names z.sh, a.md, which v0.17.0 deletes; rewrite the mention by hand"
            )]
        );
        assert!(named(&files, &BTreeSet::new(), [&old, &new], Version(0, 17, 0)).is_empty());
        let bytes = BTreeMap::from([("x.md".to_owned(), b"\xffz.sh".to_vec())]);
        assert!(named(&bytes, &deleted, [&old, &new], Version(0, 17, 0)).is_empty());
    }
}
