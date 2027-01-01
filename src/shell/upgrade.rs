//! `nuc upgrade <tag>`: the shell of the take-up (API-upgrade-takes-up-from-floor). It
//! reads `nuc.toml` as `nuc check` does where the project has one, the release the README names,
//! the two template tags under `refs/template/`, and the trees of both and of `HEAD`; the core
//! decides the plan; the shell refuses before the first write what the plan or the working tree
//! does not allow, reads every blob the plan writes, then writes the plan, moves the release line,
//! and prints the judgments.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::config;
use crate::finding::Finding;
use crate::upgrade::{self, Change, Entry, Found, Kind, Plan, Refusal, Tree, WorkTree, checks};

use super::tree::Tree as Repo;
use super::{FOUND, PASSED, git};

/// `nuc upgrade <tag>`: the take-up of the release `<tag>` into the working tree of the repository
/// `nuc` runs in. `nuc.toml` is judged first, where the project has one (G-5).
pub(super) fn run(args: &[&str]) -> Result<u8, String> {
    let [argument] = args else {
        return Err(refusal("usage", "usage: nuc upgrade <tag>"));
    };
    let start =
        env::current_dir().map_err(|e| format!("the current directory is unreadable: {e}"))?;
    let root = git::toplevel(&start)?;
    let repo = Repo::new(root)?;
    // A project without nuc.toml has no minimum to judge
    // (API-upgrade-takes-up-from-floor).
    if let Some(text) = repo
        .read(&repo.root.join("nuc.toml"))
        .map_err(config::unreadable)?
    {
        config::read(&text, super::running()).map_err(|refusal| refusal.to_string())?;
    }
    let root = repo.root.clone();
    let branch = git::probe(&root, &["symbolic-ref", "-q", "--short", "HEAD"])?;
    if branch.as_deref().map(str::trim) == Some("main") {
        return Err(refusal(
            "main",
            "main is checked out; take a release up on a branch of its own",
        ));
    }
    if !super::hook::clean(&root)? {
        return Err(refusal(
            "changed",
            "the working tree or the index differs from HEAD, an untracked file included, or nuc \
             cannot tell without running a command of the repository; commit or stash first",
        ));
    }
    let readme = read_readme(&repo)?;
    let (old, new) = upgrade::releases(&String::from_utf8_lossy(&readme), argument)
        .map_err(|r| r.to_string())?;
    // A test of existence, which reads nothing (Q-12); the working tree is HEAD's by now.
    upgrade::runner_refused(root.join(crate::check_lists::CHECK_ALL).is_file())
        .map_err(|r| r.to_string())?;
    let (old_ref, new_ref) = (template_ref(&root, old)?, template_ref(&root, new)?);
    refuse_newer_nuc(&root, &new_ref, new)?;
    let (was, now, head) = (
        read_tree(&root, &old_ref)?,
        read_tree(&root, &new_ref)?,
        read_tree(&root, "HEAD")?,
    );
    let mut plan = upgrade::plan(&was, &now, &head, (old, new), carries_mode(&root)?);
    let merged = merge_toml(&root, &mut plan, [&was, &now, &head], (old, new))?;
    let kept = keep_sourced(&root, &mut plan, &head, &now, new)?;
    settle(&root, &mut plan, &head)?;
    let hooks_pin = hooks_pin(&root, &mut plan, &head, &now)?;
    let (blobs, mut judgments) = read_and_cite(
        &root,
        &plan,
        &head,
        [&was, &now],
        new,
        merged.as_ref().map(|m| m.text.as_bytes()),
    )?;
    let pin = |tree: &Tree| {
        pin_list(tree)
            .and_then(|entry| blobs.get(&entry.object))
            .map(Vec::as_slice)
    };
    upgrade::pinned_hooks_judged(&mut plan, [pin(&was), pin(&now)]);
    judgments.extend(upgrade::skipped(old, new));
    let toml = toml_written(&mut plan, merged.as_ref(), &head, &blobs);
    let left = toml_after(toml.as_deref(), merged.as_ref(), &plan, &head, &blobs);
    let trees = [&was, &now, &head];
    judgments.extend(handed(&root, &mut plan, &kept, trees, &blobs, (left, new))?);
    let readme = leave_clean(&root, &mut plan, trees, &blobs, (readme, (old, new)))?;
    let mut spliced: Vec<(&str, &[u8])> = Vec::new();
    if let Some(readme) = readme.as_deref() {
        spliced.push(("README.md", readme));
    }
    if let Some(list) = hooks_pin.as_deref() {
        spliced.push((crate::pin::LIST, list));
    }
    if let Some(toml) = toml.as_deref() {
        spliced.push((checks::TOML, toml));
    }
    write_plan(&root, &plan, &blobs, &spliced)?;
    plan.judgments.extend(judgments);
    plan.judgments
        .sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    for judgment in &plan.judgments {
        println!("{judgment}");
    }
    let paths: Vec<&str> = spliced.iter().map(|(path, _)| *path).collect();
    let summary = upgrade::summary(&plan, &paths);
    eprintln!(
        "nuc upgrade {} -> {}: {} written, {} deleted, {} listed; read the notes of {}: git \
         cat-file tag {new_ref}.",
        upgrade::tag(old),
        upgrade::tag(new),
        summary.written,
        summary.deleted,
        summary.listed,
        upgrade::tag(new),
    );
    Ok(if plan.judgments.is_empty() {
        PASSED
    } else {
        FOUND
    })
}

/// `nuc.toml` decided by its parts where the old release, the new one, and `HEAD` each hold it as
/// a regular file in the form the merge reads (API-upgrade-takes-up-from-floor): the
/// path rule's change and judgments on it are dropped from the plan, and its judgments added. None,
/// and the plan as it was, where one of them does not.
fn merge_toml(
    root: &Path,
    plan: &mut Plan,
    trees: [&Tree; 3],
    (old, new): (config::Version, config::Version),
) -> Result<Option<upgrade::toml::Merged>, String> {
    let entries: Vec<&Entry> = trees
        .iter()
        .filter_map(|tree| tree.get(checks::TOML))
        .filter(|entry| entry.kind.regular())
        .collect();
    let [was, now, have] = entries.as_slice() else {
        return Ok(None);
    };
    let objects = BTreeSet::from([
        was.object.as_str(),
        now.object.as_str(),
        have.object.as_str(),
    ]);
    let blobs = read_blobs(root, &objects)?;
    let text = |entry: &Entry| {
        blobs
            .get(&entry.object)
            .and_then(|bytes| std::str::from_utf8(bytes).ok())
    };
    let (Some(was), Some(now), Some(have)) = (text(was), text(now), text(have)) else {
        return Ok(None);
    };
    // A file this nuc does not read is decided as every other path.
    let reads = |text: &str| config::read(text, super::running()).is_ok();
    if ![was, now, have].into_iter().all(reads) {
        return Ok(None);
    }
    let set_up = !trees[2].contains_key(upgrade::TEMPLATE_SETUP);
    let tags = (upgrade::tag(old), upgrade::tag(new));
    let Some(merged) = upgrade::toml::merge(was, now, have, set_up, (&tags.0, &tags.1)) else {
        // The file is decided as every other path; a judgment on it says why its rules and its
        // minimum were not merged.
        for judgment in plan
            .judgments
            .iter_mut()
            .filter(|j| j.rule == upgrade::FILE.id && j.file == checks::TOML)
        {
            judgment.message.push_str(upgrade::toml::NOT_MERGED);
        }
        return Ok(None);
    };
    plan.changes.remove(checks::TOML);
    plan.judgments
        .retain(|j| !(j.rule == upgrade::FILE.id && j.file == checks::TOML));
    plan.judgments.extend(merged.judgments.iter().cloned());
    Ok(Some(merged))
}

/// The hooks' list the plan writes, decided once the plan is settled, so that a hook settled into a
/// judgment leaves it, and settled in turn where the plan now writes it: the bytes to write where
/// they differ from the new release's list and the settled plan still writes it. The new
/// release's list is read before the first write; none is read where it has none.
fn hooks_pin(
    root: &Path,
    plan: &mut Plan,
    head: &Tree,
    now: &Tree,
) -> Result<Option<Vec<u8>>, String> {
    let list = match pin_list(now) {
        Some(entry) => {
            read_blobs(root, &BTreeSet::from([entry.object.as_str()]))?.remove(&entry.object)
        }
        None => None,
    };
    let before = plan.changes.get(crate::pin::LIST).cloned();
    let bytes = upgrade::pinned_hooks_written(plan, head, now, list.as_deref());
    if plan.changes.get(crate::pin::LIST) != before.as_ref() {
        settle(root, plan, head)?;
    }
    Ok(bytes.filter(|_| plan.changes.contains_key(crate::pin::LIST)))
}

/// The plan settled against the working tree: each path refused that no platform writes, and each
/// write the working tree has a path of its own at a judgment.
fn settle(root: &Path, plan: &mut Plan, head: &Tree) -> Result<(), String> {
    upgrade::refuse_paths(plan, head).map_err(|r| r.to_string())?;
    let work = work_tree(root, plan)?;
    upgrade::settle(plan, head, &work).map_err(|r| r.to_string())
}

/// The bytes of `nuc.toml` to write: the merged file, or the one the plan leaves, with the checks
/// that name a file the plan deletes edited; the merged file is written where its bytes differ
/// from HEAD's, edited or not.
fn toml_written(
    plan: &mut Plan,
    merged: Option<&upgrade::toml::Merged>,
    head: &Tree,
    blobs: &Blobs,
) -> Option<Vec<u8>> {
    let toml = match merged {
        Some(merged) => Some(merged.text.as_bytes()),
        None => toml_left(plan, head, blobs),
    };
    let edited = checks::declared(plan, toml, |text| {
        config::read(text, super::running()).is_ok()
    });
    edited.or_else(|| {
        let merged = merged?;
        let have = head.get(checks::TOML).and_then(|e| blobs.get(&e.object));
        (have.map(Vec::as_slice) != Some(merged.text.as_bytes()))
            .then(|| merged.text.clone().into_bytes())
    })
}

/// What the tree as the plan leaves it gives the hand (API-upgrade-takes-up-from-floor), `left`
/// the `nuc.toml` it writes and `blobs` the bytes of each file it leaves:
/// - each of the `kept` files whose only lint was a check table the plan leaves out of `nuc.toml`,
///   a judgment `unlinted` added to the plan; `HEAD`'s `nuc.toml` is read only where a file is
///   kept, before the first write;
/// - the pins of the nuc Action below the minimum of `left` in the workflows, returned;
/// - each line of a file that neither release holds that names a path the release `new` deletes,
///   returned.
fn handed(
    root: &Path,
    plan: &mut Plan,
    kept: &BTreeSet<String>,
    [was, now, head]: [&Tree; 3],
    blobs: &Blobs,
    (left, new): (Option<&[u8]>, config::Version),
) -> Result<Vec<Finding>, String> {
    if let Some(entry) = head.get(checks::TOML).filter(|e| e.kind.regular())
        && !kept.is_empty()
    {
        let have = read_blobs(root, &BTreeSet::from([entry.object.as_str()]))?;
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        let left = left.map(text).unwrap_or_default();
        checks::unlinted(plan, kept, &text(&have[&entry.object]), &left);
    }
    let minimum = left
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .and_then(config::minimum_first);
    let files: BTreeMap<String, &[u8]> = upgrade::kept_files(plan, head)
        .into_iter()
        .filter_map(|(path, object)| Some((path, blobs.get(&object)?.as_slice())))
        .collect();
    let mut found = upgrade::action::old_pins(&files, minimum);
    let deleted = upgrade::named::deleted(was, now, plan, head);
    found.extend(upgrade::named::named(&files, &deleted, [was, now], new));
    Ok(found)
}

/// The README to write, its release line moved from the project's `readme`, as `upgrade::readme`
/// returns it; and each judgment `both` left out whose three-way merge is clean and leaves the file
/// as the plan leaves it: the README with its line moved for `README.md`, `HEAD`'s blob otherwise
/// (API-upgrade-leaves-clean-merges). The merge is the command the judgment names, run on the
/// three blobs by `--object-id`; it writes nothing, and its output is read from git's standard
/// output alone. An exit other than 0, as a conflict, a binary file, or a git before 2.43.0, keeps
/// the judgment; a git ended by a signal refuses the run, as every git call does. A judgment where
/// the new release changed a mode the project's file lacks is not merged.
fn leave_clean(
    root: &Path,
    plan: &mut Plan,
    trees: [&Tree; 3],
    blobs: &Blobs,
    (project, releases): (Vec<u8>, (config::Version, config::Version)),
) -> Result<Option<Vec<u8>>, String> {
    let moved = upgrade::readme(plan, &project, blobs, releases).map_err(|r| r.to_string())?;
    let readme = moved.as_deref().unwrap_or(&project);
    // A path the plan keeps is among the files `read_and_cite` read, a `both` path with them.
    for merge in upgrade::merges(plan, trees) {
        let [ours, base, theirs] = &merge.objects;
        let left = match merge.path.as_str() {
            "README.md" => Some(readme),
            _ => blobs.get(ours).map(Vec::as_slice),
        };
        let Some(left) = left else { continue };
        let (code, merged) = git::status_and_output(
            root,
            &["merge-file", "-q", "-p", "--object-id", ours, base, theirs],
        )?;
        upgrade::leave_clean(plan, &merge.path, (code, &merged), left);
    }
    Ok(moved)
}

/// The bytes of `nuc.toml` the take-up leaves: `written`, where it writes them, else the merged
/// file, else the file as the plan leaves it.
fn toml_after<'a>(
    written: Option<&'a [u8]>,
    merged: Option<&'a upgrade::toml::Merged>,
    plan: &Plan,
    head: &Tree,
    blobs: &'a Blobs,
) -> Option<&'a [u8]> {
    written
        .or(merged.map(|m| m.text.as_bytes()))
        .or_else(|| toml_left(plan, head, blobs))
}

/// The bytes of `nuc.toml` as the plan leaves it: the new release's where the plan writes it, the
/// project's where it keeps it, none where it deletes it or the project has no regular file there.
fn toml_left<'a>(plan: &Plan, head: &Tree, blobs: &'a Blobs) -> Option<&'a [u8]> {
    match plan.changes.get(checks::TOML) {
        Some(Change::Write(entry)) => Some(entry),
        Some(Change::Delete) => None,
        None => head.get(checks::TOML).filter(|entry| entry.kind.regular()),
    }
    .and_then(|entry| blobs.get(&entry.object))
    .map(Vec::as_slice)
}

/// The README's bytes as they are, which the release line is spliced into, every other byte kept;
/// only a regular file, which a write cannot follow out of the tree.
fn read_readme(repo: &Repo) -> Result<Vec<u8>, String> {
    let root = &repo.root;
    match found(root, "README.md") {
        Found::Nothing => None,
        Found::Regular => repo.read_bytes(&root.join("README.md"))?,
        _ => {
            return Err(refusal(
                "release",
                "README.md: no regular file, so no release line nuc upgrade reads and writes",
            ));
        }
    }
    .ok_or_else(|| {
        refusal(
            "release",
            "README.md: not found, so no release to take up from",
        )
    })
}

/// The refusal keyed `[upgrade/run:<reason>]`, as the shell returns it.
fn refusal(reason: &'static str, message: impl Into<String>) -> String {
    Refusal::new(reason, message).to_string()
}

/// Whether the working tree carries an executable bit: never on a platform without one, and
/// elsewhere where `core.fileMode` is not false, as git reads it.
fn carries_mode(root: &Path) -> Result<bool, String> {
    if cfg!(not(unix)) {
        return Ok(false);
    }
    let value = git::probe(root, &["config", "--type=bool", "core.fileMode"])?;
    Ok(value.as_deref().map(str::trim) != Some("false"))
}

/// The ref of the release, `refs/template/<tag>`, refused unless it is an annotated tag of that
/// name, with the command that fetches it where it is missing.
fn template_ref(root: &Path, release: config::Version) -> Result<String, String> {
    let tag = upgrade::tag(release);
    let name = format!("refs/template/{tag}");
    let out = git::run(
        root,
        &[
            "for-each-ref",
            "--format=%(refname) %(objecttype) %(tag)",
            &name,
        ],
    )?;
    let expected = format!("{name} tag {tag}");
    if out.lines().any(|line| line == expected) {
        return Ok(name);
    }
    if out
        .lines()
        .any(|line| line.starts_with(&format!("{name} ")))
    {
        return Err(refusal(
            "ref",
            format!("{name}: no annotated tag named {tag}; fetch the template's tag {tag} there"),
        ));
    }
    Err(refusal(
        "ref",
        format!(
            "{name}: missing; fetch it with 'git fetch --no-tags <template> \
             refs/tags/{tag}:{name}'"
        ),
    ))
}

/// Refused where the new release's `nuc.toml` asks for a `nuc` newer than this one, or cannot be
/// read by it (G-5); a release without one asks for no minimum.
fn refuse_newer_nuc(root: &Path, new_ref: &str, new: config::Version) -> Result<(), String> {
    let tag = upgrade::tag(new);
    let Some(text) = git::blob_at(root, new_ref, "nuc.toml")? else {
        return Ok(());
    };
    let text = String::from_utf8(text)
        .map_err(|_| refusal("version", format!("{tag}: its nuc.toml is no UTF-8")))?;
    config::read(&text, super::running()).map_err(|why| {
        refusal(
            "version",
            format!("{tag}: its nuc.toml asks for another nuc: {why}"),
        )
    })?;
    Ok(())
}

/// The tree of the revision, each path it holds with its entry; refused where a path is no UTF-8
/// or a mode names no entry `nuc upgrade` knows.
fn read_tree(root: &Path, rev: &str) -> Result<Tree, String> {
    let listing = git::run_bytes(root, &["ls-tree", "-r", "-z", "--full-tree", rev])?;
    let mut tree = Tree::new();
    // '<mode> <type> <object>\t<path>\0' for each entry.
    for entry in listing.split(|&b| b == 0).filter(|e| !e.is_empty()) {
        let unread = || {
            refusal(
                "path",
                format!(
                    "{rev}: an entry nuc upgrade cannot read: {}",
                    String::from_utf8_lossy(entry)
                ),
            )
        };
        let tab = entry.iter().position(|&b| b == b'\t').ok_or_else(unread)?;
        let head = std::str::from_utf8(&entry[..tab]).map_err(|_| unread())?;
        let path = std::str::from_utf8(&entry[tab + 1..]).map_err(|_| unread())?;
        let fields: Vec<&str> = head.split(' ').collect();
        let [mode, _, object] = fields.as_slice() else {
            return Err(unread());
        };
        let kind = Kind::of_mode(mode).ok_or_else(unread)?;
        tree.insert(
            path.to_owned(),
            Entry {
                kind,
                object: (*object).to_owned(),
            },
        );
    }
    Ok(tree)
}

/// What `settle` needs of the working tree: what it holds at each path of the plan and each
/// directory above, each entry below a directory at a path the plan writes, and whether its file
/// system ignores case.
fn work_tree(root: &Path, plan: &Plan) -> Result<WorkTree, String> {
    let found: BTreeMap<String, Found> = upgrade::asked(plan)
        .into_iter()
        .map(|path| {
            let at = found(root, &path);
            (path, at)
        })
        .collect();
    let mut below = BTreeMap::new();
    for (path, change) in &plan.changes {
        // Listed only where the path and each directory above it is a directory, no link, so that
        // nothing outside the tree is read (Q-12).
        let real = path
            .match_indices('/')
            .map(|(at, _)| &path[..at])
            .chain(std::iter::once(path.as_str()))
            .all(|dir| found.get(dir) == Some(&Found::Dir));
        if matches!(change, Change::Write(_)) && real {
            list_below(root, path, &mut below)?;
        }
    }
    let ignores_case = git::probe(root, &["config", "--type=bool", "core.ignoreCase"])?
        .is_some_and(|value| value.trim() == "true");
    Ok(WorkTree {
        found,
        below,
        ignores_case,
    })
}

/// Each entry below the directory at `dir`, with what it is, read without following a link: a
/// directory is listed in turn, a link is not. An entry whose name is no UTF-8 counts as a file of
/// the working tree's own, which the plan deletes nowhere.
fn list_below(root: &Path, dir: &str, below: &mut BTreeMap<String, Found>) -> Result<(), String> {
    let entries = fs::read_dir(root.join(dir))
        .map_err(|e| format!("{dir}: unreadable — {e} — not decided"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{dir}: unreadable — {e} — not decided"))?;
        let name = entry.file_name();
        let path = format!("{dir}/{}", name.to_string_lossy());
        let kind = match entry.file_type() {
            Ok(kind) if kind.is_symlink() => Found::Link,
            Ok(kind) if kind.is_dir() => Found::Dir,
            Ok(kind) if kind.is_file() => Found::Regular,
            _ => Found::Other,
        };
        let kind = if name.to_str().is_none() {
            Found::Other
        } else {
            kind
        };
        below.insert(path.clone(), kind);
        if kind == Found::Dir {
            list_below(root, &path, below)?;
        }
    }
    Ok(())
}

/// What the working tree holds at the path, read without following a link.
fn found(root: &Path, path: &str) -> Found {
    match fs::symlink_metadata(root.join(path)) {
        Err(_) => Found::Nothing,
        Ok(meta) if meta.file_type().is_symlink() => Found::Link,
        Ok(meta) if meta.is_file() => Found::Regular,
        Ok(meta) if meta.is_dir() => Found::Dir,
        Ok(_) => Found::Other,
    }
}

/// The deletions dropped where an own script sources the file, read from the files
/// `upgrade::sourced_inputs` names, in one batch before the first write; none is read where there
/// is none (API-upgrade-takes-up-from-floor). The files kept so are returned.
fn keep_sourced(
    root: &Path,
    plan: &mut Plan,
    head: &Tree,
    now: &Tree,
    new: config::Version,
) -> Result<BTreeSet<String>, String> {
    let scripts = upgrade::sourced_inputs(plan, head, now);
    if scripts.is_empty() {
        return Ok(BTreeSet::new());
    }
    let objects: BTreeSet<&str> = scripts.values().map(String::as_str).collect();
    let blobs = read_blobs(root, &objects)?;
    let texts: BTreeMap<String, &[u8]> = scripts
        .iter()
        .map(|(path, object)| (path.clone(), blobs[object].as_slice()))
        .collect();
    Ok(upgrade::keep_sourced(plan, &texts, now, new))
}

/// The entry of the hooks' blob list in the tree, where it is a regular file.
fn pin_list(tree: &Tree) -> Option<&Entry> {
    tree.get(crate::pin::LIST)
        .filter(|entry| entry.kind.regular())
}

/// The blobs the plan writes, the files outside the base as the plan leaves it, and the hooks'
/// blob list of each release, `[was, now]`, read in one batch before the first write, and each line
/// of those files that cites a `NUC-` ADR the new release, `now` at `new`, lacks.
fn read_and_cite(
    root: &Path,
    plan: &Plan,
    head: &Tree,
    [was, now]: [&Tree; 2],
    new: config::Version,
    merged: Option<&[u8]>,
) -> Result<(Blobs, Vec<Finding>), String> {
    let kept = upgrade::kept_files(plan, head);
    let mut objects: BTreeSet<&str> = kept.values().map(String::as_str).collect();
    objects.extend(
        [was, now]
            .into_iter()
            .filter_map(|tree| Some(pin_list(tree)?.object.as_str())),
    );
    objects.extend(plan.changes.values().filter_map(|change| match change {
        Change::Write(entry) => Some(entry.object.as_str()),
        Change::Delete => None,
    }));
    let blobs = read_blobs(root, &objects)?;
    // A hook the new release's list pins is read for no citation, as one the list the plan
    // leaves pins is not (API-upgrade-takes-up-from-floor).
    let pinned_now = pin_list(now)
        .map(|entry| crate::pin::pinned_files(&blobs[&entry.object]))
        .unwrap_or_default();
    let mut texts: BTreeMap<String, &[u8]> = kept
        .iter()
        .filter(|(path, _)| !pinned_now.contains(*path))
        .map(|(path, object)| (path.clone(), blobs[object].as_slice()))
        .collect();
    // `nuc.toml` decided by its parts is read as the merge writes it.
    if let Some(merged) = merged {
        texts.insert(checks::TOML.to_owned(), merged);
    }
    let judgments = upgrade::citations(
        &texts,
        &upgrade::base_identifiers(was),
        &upgrade::base_identifiers(now),
        new,
    );
    Ok((blobs, judgments))
}

/// The bytes of blobs, by object.
type Blobs = BTreeMap<String, Vec<u8>>;

/// The bytes of each blob, read by one `git cat-file --batch` before the first write, so that a
/// blob the clone lacks refuses the run with nothing written (SEC-git-transport-on-users-route).
fn read_blobs(root: &Path, objects: &BTreeSet<&str>) -> Result<Blobs, String> {
    let mut input = Vec::new();
    for object in objects {
        input.extend_from_slice(object.as_bytes());
        input.push(b'\n');
    }
    let out = git::run_bytes_with_input(root, &["cat-file", "--batch"], &input)?;
    let mut blobs = BTreeMap::new();
    let mut rest = out.as_slice();
    for object in objects {
        // '<object> blob <size>\n<bytes>\n', or '<object> missing\n'.
        let end = rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
        let head = String::from_utf8_lossy(&rest[..end]).into_owned();
        let size = match head.split(' ').collect::<Vec<_>>().as_slice() {
            [name, "blob", size] if name == object => size.parse::<usize>().ok(),
            _ => None,
        };
        let Some(size) = size.filter(|size| end + 1 + size < rest.len() + 1) else {
            return Err(format!(
                "the object {object} is not a blob in the repository, as in a partial clone, and \
                 nuc fetches none — fetch it first — not decided"
            ));
        };
        let body = &rest[end + 1..end + 1 + size];
        blobs.insert((*object).to_owned(), body.to_vec());
        rest = rest.get(end + 2 + size..).unwrap_or_default();
    }
    Ok(blobs)
}

/// The plan written into the working tree at `root`, and nowhere else: the deletions first, then
/// each directory they leave empty, then each file with the blob's bytes as git stores them, its
/// missing directories made, then the files spliced after the plan, the README with the release
/// line moved and `nuc.toml` with the runner's checks, each keeping its mode. A write that fails
/// after the first refuses the run, `write`, naming what was written.
fn write_plan(
    root: &Path,
    plan: &Plan,
    blobs: &BTreeMap<String, Vec<u8>>,
    spliced: &[(&str, &[u8])],
) -> Result<(), String> {
    let mut done: Vec<&str> = Vec::new();
    let failed = |path: &str, e: std::io::Error, done: &[&str]| {
        refusal(
            "write",
            format!(
                "{path}: {e}; written before it: {}; 'git restore .' and 'git clean' undo them",
                if done.is_empty() {
                    "nothing".to_owned()
                } else {
                    done.join(", ")
                }
            ),
        )
    };
    for (path, change) in &plan.changes {
        if *change == Change::Delete {
            fs::remove_file(root.join(path)).map_err(|e| failed(path, e, &done))?;
            done.push(path);
            let mut dir = Path::new(path.as_str()).parent();
            while let Some(parent) = dir.filter(|d| !d.as_os_str().is_empty()) {
                match fs::remove_dir(root.join(parent)) {
                    Ok(()) => dir = parent.parent(),
                    Err(e) if e.kind() == ErrorKind::DirectoryNotEmpty => break,
                    Err(e) if e.kind() == ErrorKind::NotFound => dir = parent.parent(),
                    Err(e) => return Err(failed(path, e, &done)),
                }
            }
        }
    }
    for (path, change) in &plan.changes {
        let Change::Write(entry) = change else {
            continue;
        };
        let file = root.join(path);
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent).map_err(|e| failed(path, e, &done))?;
        }
        // A file there is removed, not written over, so that a hard link to a file outside the
        // tree carries no byte out (Q-8), as git replaces a file it checks out.
        // A directory there, which the plan's deletions left empty, is removed first.
        let removed = match fs::symlink_metadata(&file) {
            Ok(meta) if meta.is_dir() => fs::remove_dir(&file),
            _ => fs::remove_file(&file),
        };
        match removed {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(failed(path, e, &done)),
            _ => {}
        }
        fs::write(&file, &blobs[&entry.object]).map_err(|e| failed(path, e, &done))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if entry.kind == Kind::Executable {
                0o755
            } else {
                0o644
            };
            fs::set_permissions(&file, fs::Permissions::from_mode(mode))
                .map_err(|e| failed(path, e, &done))?;
        }
        done.push(path);
    }
    for &(path, bytes) in spliced {
        let file = root.join(path);
        let mode = fs::symlink_metadata(&file).map(|meta| meta.permissions());
        match fs::remove_file(&file) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(failed(path, e, &done)),
            _ => {}
        }
        fs::write(&file, bytes).map_err(|e| failed(path, e, &done))?;
        if let Ok(mode) = mode {
            fs::set_permissions(&file, mode).map_err(|e| failed(path, e, &done))?;
        }
        done.push(path);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrade::Kind;

    /// The hooks' blob list of a release is read only where it is a regular file: a link's object
    /// is its target, and a submodule's a commit, which `git cat-file --batch` reads as no blob
    /// and so would refuse the take-up as not decided.
    #[test]
    fn the_blob_list_of_a_release_is_read_only_where_it_is_a_regular_file() {
        // The modes `git ls-tree` writes for a file, an executable, a link, and a submodule.
        for (mode, read) in [
            ("100644", true),
            ("100755", true),
            ("120000", false),
            ("160000", false),
        ] {
            let kind = Kind::of_mode(mode).expect("a mode of a tree's entry");
            let entry = Entry {
                kind,
                object: "a".repeat(40),
            };
            let tree = Tree::from([(crate::pin::LIST.to_owned(), entry.clone())]);
            assert_eq!(pin_list(&tree), read.then_some(&entry), "{kind:?}");
        }
        assert_eq!(pin_list(&Tree::new()), None);
    }
}
