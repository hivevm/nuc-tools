//! The shell's reading of the tree: `Tree` reads every file and lists every directory the rules
//! need, each resolved through [`Tree::resolve`], which refuses one outside the repository.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf, Prefix};

use super::git;
use crate::adr;
use crate::bash;
use crate::catalogue::Blobs;
use crate::glob;
use crate::markdown;
use crate::rules;

/// The repository `nuc` checks: its root as git names it, and the root resolved, within which
/// every file `nuc` reads must resolve. No rule reads beyond the tree it checks: a path that a
/// link, `..`, or a symbolic link carries outside is not decided.
pub(super) struct Tree {
    pub(super) root: PathBuf,
    inside: PathBuf,
}

/// The path with each `.` dropped and each `..` taken by name, the step before it removed, as
/// Win32 takes a path before it follows any link.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for step in path.components() {
        match step {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            _ => out.push(step),
        }
    }
    out
}

/// The path without the verbatim prefix `canonicalize` gives a disk path on Windows, `\\?\C:\`,
/// so that it compares with a path the caller names, `C:\`; any other path as it stands.
fn plain(path: &Path) -> PathBuf {
    let mut steps = path.components();
    match steps.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::VerbatimDisk(disk) => {
                let mut out = PathBuf::from(format!("{}:", char::from(disk)));
                out.extend(steps);
                out
            }
            _ => path.to_path_buf(),
        },
        _ => path.to_path_buf(),
    }
}

impl Tree {
    pub(super) fn new(root: PathBuf) -> Result<Self, String> {
        let inside =
            fs::canonicalize(&root).map_err(|e| format!("{}: unreadable — {e}", root.display()))?;
        Ok(Self { root, inside })
    }

    /// The path as the file system resolves it, or the error it gives; a path that resolves
    /// outside the repository is refused as not decided, with the message `outside` writes. Every
    /// file is read and every directory listed through it, which the structural test holds.
    fn resolve(
        &self,
        path: &Path,
        outside: impl FnOnce() -> String,
    ) -> Result<io::Result<PathBuf>, String> {
        match fs::canonicalize(path) {
            Ok(real) if !real.starts_with(&self.inside) => Err(outside()),
            resolved => Ok(resolved),
        }
    }

    /// The bytes of the file, `None` when it does not exist, or why it cannot be read; a file
    /// that resolves outside the repository is not decided.
    pub(super) fn read_bytes(&self, path: &Path) -> Result<Option<Vec<u8>>, String> {
        let real = match self.resolve(path, || outside(path))? {
            Ok(real) => real,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("{}: unreadable — {e}", path.display())),
        };
        match fs::read(&real) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: unreadable — {e}", path.display())),
        }
    }

    /// Whether the path is a file, as the bash's `-f` finds it, a symbolic link followed; a path
    /// that resolves outside the repository is not decided before any file there is tested or
    /// read.
    pub(super) fn is_file_inside(&self, path: &Path) -> Result<bool, String> {
        match self.resolve(path, || outside(path))? {
            Ok(real) => Ok(real.is_file()),
            Err(_) => Ok(false),
        }
    }

    /// Whether `path` is named in the repository, to be read through the tree: the file it names
    /// lies inside, or the way to it passes a symbolic link the repository carries, which the tree
    /// then refuses where it leads outside. The way is taken step by step as the file system
    /// takes it, each link one level at a time, its target's steps taken in its place, and `..`
    /// from where the step before led, so that a path that leaves the repository by `..` is named
    /// outside, and a link outside that leads to a link inside is seen. A step that does not
    /// resolve ends the way, inside where it was to lie inside. Only links on the way are read,
    /// never a file.
    pub(super) fn names_inside(&self, path: &Path) -> bool {
        // The bound of links on one way, as Linux bounds it before ELOOP.
        const LINKS: usize = 40;
        let inside = plain(&self.inside);
        let steps = |path: &Path| -> Vec<PathBuf> {
            let steps = path.components().rev();
            steps.map(|step| PathBuf::from(step.as_os_str())).collect()
        };
        // Win32 takes `..` by name before it follows a link; Unix takes it where the link led.
        let path = if cfg!(windows) {
            lexical(path)
        } else {
            path.to_path_buf()
        };
        let mut pending = steps(&path);
        let mut way = PathBuf::new();
        let mut links = 0;
        while let Some(step) = pending.pop() {
            match step.components().next() {
                None | Some(Component::CurDir) => {}
                Some(Component::ParentDir) => {
                    way.pop();
                }
                // A target's root replaces the way, keeping a disk on Windows, as `push` does.
                Some(Component::Prefix(_)) => way = plain(&step),
                Some(Component::RootDir) => way.push(&step),
                Some(Component::Normal(_)) => {
                    let next = way.join(&step);
                    let is_inside = plain(&next).starts_with(&inside);
                    match fs::symlink_metadata(&next) {
                        Ok(meta) if meta.file_type().is_symlink() => {
                            links += 1;
                            if is_inside || links > LINKS {
                                return is_inside;
                            }
                            match fs::read_link(&next) {
                                Ok(target) => pending.extend(steps(&target)),
                                Err(_) => return false,
                            }
                        }
                        Ok(_) => way = next,
                        Err(_) => return is_inside,
                    }
                }
            }
        }
        way.starts_with(&inside)
    }

    /// The text of a file `nuc` itself reads, which must be UTF-8.
    pub(super) fn read(&self, path: &Path) -> Result<Option<String>, String> {
        self.read_bytes(path)?
            .map(|bytes| {
                String::from_utf8(bytes)
                    .map_err(|_| format!("{}: unreadable — not UTF-8", path.display()))
            })
            .transpose()
    }

    /// The text of a file the rules read as the bash checks do, byte by byte: a byte that is no
    /// UTF-8 stands for itself, as for grep in the C locale. A NUL byte makes grep read the file
    /// as binary, which it reports or not depending on where the byte falls; `nuc` does not
    /// decide such a file (Q-1).
    pub(super) fn read_checked(&self, path: &Path) -> Result<Option<String>, String> {
        self.read_record_file(path)
            .map(|bytes| bytes.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
    }

    /// The files check 13 reads for the template's placeholders, each that is a file.
    pub(super) fn read_identity(&self) -> Result<BTreeMap<String, Vec<u8>>, String> {
        let mut identity = BTreeMap::new();
        for &file in rules::docs_template_identity::FILES {
            let path = self.root.join(file);
            if file == crate::identity::FINDING_FORM {
                if path.is_file() {
                    identity.insert(file.to_owned(), Vec::new());
                }
                continue;
            }
            if path.is_file()
                && let Some(bytes) = self.read_record_file(&path)?
            {
                identity.insert(file.to_owned(), bytes);
            }
        }
        Ok(identity)
    }

    /// The files that carry a `Verifies:` marker, as the traceability check reads them: each path
    /// git lists as tracked or new and not ignored, separated by NUL bytes so that no path is
    /// quoted, that is a file as `-f` finds it and not Markdown. A NUL byte in the first buffer
    /// grep reads makes the file binary to `grep -I`, which leaves it out; a later one, in a file
    /// that holds the marker, is binary to grep or not depending on its buffers, and not decided.
    pub(super) fn read_markers(&self) -> Result<BTreeMap<String, Vec<u8>>, String> {
        let mut files = BTreeMap::new();
        for raw in self.listed(Listing::Nul, Files::TrackedAndNew)? {
            let raw = raw.as_slice();
            let Some(full) = path_of(&self.root, raw) else {
                continue;
            };
            if raw.ends_with(b".md") || !full.is_file() {
                continue;
            }
            let Some(bytes) = self.read_bytes(&full)? else {
                continue;
            };
            if !bash::contains(&bytes, b"Verifies:") {
                continue;
            }
            // A path a finding could not name is read only where it holds no marker.
            let Ok(path) = std::str::from_utf8(raw) else {
                return Err(format!(
                    "{}: a path that is no UTF-8 holds a 'Verifies:' marker, which a finding could not name — not decided",
                    String::from_utf8_lossy(raw)
                ));
            };
            match grep_reads(&bytes) {
                Grep::Binary => {}
                Grep::Undecided => {
                    return Err(format!(
                        "{path}: holds a 'Verifies:' marker and a NUL byte past its first {GREP_FIRST_BUFFER} bytes, which grep reads as text or as binary depending on its buffers — not decided"
                    ));
                }
                Grep::Text => {
                    files.insert(path.to_owned(), bytes);
                }
            }
        }
        Ok(files)
    }

    /// The bytes of the specification when it is a file, as `-f` finds it, read as `read` reads
    /// it.
    pub(super) fn read_specification(&self) -> Result<Option<Vec<u8>>, String> {
        let path = self.root.join(crate::traceability::SPECIFICATION);
        if path.is_file() {
            self.read_record_file(&path)
        } else {
            Ok(None)
        }
    }

    /// The bytes of the file at the path under the root where it is a file, as `-f` finds it, read
    /// as grep reads it; a NUL byte, which makes grep read it as binary, is not decided (Q-1).
    pub(super) fn read_file(&self, relative: &str) -> Result<Option<Vec<u8>>, String> {
        let path = self.root.join(relative);
        if path.is_file() {
            self.read_record_file(&path)
        } else {
            Ok(None)
        }
    }

    /// The bytes of a file awk or `read` reads for a rule of the record, `None` when it is
    /// missing; a NUL byte, which they do not read as the other bytes, is not decided (Q-1).
    fn read_record_file(&self, path: &Path) -> Result<Option<Vec<u8>>, String> {
        let Some(bytes) = self.read_bytes(path)? else {
            return Ok(None);
        };
        if bytes.contains(&0) {
            return Err(format!(
                "{}: holds a NUL byte, which the bash checks read as binary — not decided",
                path.display()
            ));
        }
        Ok(Some(bytes))
    }

    /// The files of the directory the bash reads for the record: each ADR file of its own, as
    /// `find -type f` lists it, and the index and the template wherever they resolve, as `-f`
    /// and `grep` do; empty when the directory does not exist. A directory that resolves outside
    /// the repository is not listed, and not decided. Its own files are those named `<CAT>-<slug>`
    /// and the numbered files the record refuses.
    pub(super) fn read_adr(&self, dir: &Path) -> Result<adr::Dir, String> {
        let entries = match self.resolve(dir, || outside(dir))?.and_then(fs::read_dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(adr::Dir::new()),
            Err(e) => return Err(format!("{}: unreadable — {e}", dir.display())),
        };
        let mut files = adr::Dir::new();
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: unreadable — {e}", dir.display()))?;
            let path = dir.join(entry.file_name());
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                return Err(format!(
                    "{}: a file name that is no UTF-8 — not decided",
                    path.display()
                ));
            };
            let own_file = entry.file_type().is_ok_and(|kind| kind.is_file());
            let ours = adr::is_category_name(&name) || adr::is_numbered_name(&name);
            let wanted = (own_file && ours)
                || ((name == "README.md" || name == "template.md") && path.is_file());
            let bytes = if wanted {
                self.read_record_file(&path)?
                    .map(|bytes| unit_separator_free(&path, bytes))
                    .transpose()?
            } else {
                None
            };
            if let Some(bytes) = bytes {
                files.insert(name, bytes);
            }
        }
        Ok(files)
    }

    /// The base as `docs/base-blobs` reads it: the blob of each `NUC-` file of the record and,
    /// where there is one, of `AGENTS.md` after them, as `adr_blobs` has git hash each, or the line
    /// adr_blobs ends on where git could not; and the bytes of `docs/adr/NUC.blobs`. `AGENTS.md`
    /// is hashed only where it resolves inside the repository, since git would read it (Q-12).
    /// git hashes each file as it would store it, its line endings converted, as the bash does;
    /// `--no-filters` would hash other blobs than the bash where line endings are converted. A
    /// file under an active filter, tracked or not, is not decided before any hash, since git
    /// would run the filter's driver to hash it
    /// (SEC-repository-commands-neutralized-in-submodules).
    pub(super) fn read_base(&self) -> Result<rules::docs_base_blobs::Base, String> {
        let dir = self.root.join("docs/adr");
        let record = self.read_adr(&dir)?;
        let mut names: Vec<String> = adr::category_names(&record)
            .into_iter()
            .filter(|name| name.starts_with("NUC-"))
            .map(str::to_owned)
            .collect();
        // A list that is no file, as `-f` finds it, is no list.
        let list_path = dir.join("NUC.blobs");
        let list = if list_path.is_file() {
            self.read_bytes(&list_path)?
        } else {
            None
        };
        if names.is_empty() {
            return Ok(rules::docs_base_blobs::Base {
                blobs: Ok(Vec::new()),
                list,
            });
        }
        let agents = self.root.join("AGENTS.md");
        if agents.is_file() {
            self.resolve(&agents, || outside(&agents))?
                .map_err(|e| format!("{}: unreadable — {e}", agents.display()))?;
            names.push("AGENTS.md".to_owned());
        }
        let paths: Vec<String> = names
            .iter()
            .map(|name| {
                if name == "AGENTS.md" {
                    name.clone()
                } else {
                    format!("docs/adr/{name}")
                }
            })
            .collect();
        let hashed: Vec<&str> = paths.iter().map(String::as_str).collect();
        git::refuse_filtered_hash(&self.root, &hashed)?;
        git::refuse_attributes_under_caller(&self.root, &hashed)?;
        let mut args = vec!["hash-object", "--"];
        args.extend(paths.iter().map(String::as_str));
        let output = git::command(&self.root, &args)?.output().map_err(|e| {
            format!("git could not be run ({e}) — install git and put it on the PATH")
        })?;
        let blobs = if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            Ok(names
                .into_iter()
                .zip(text.lines().map(str::to_owned))
                .collect())
        } else {
            // The last line the bash's adr_blobs writes when git fails, the record named from the
            // root rather than by the root's own path.
            Err("adr_blobs: git hash-object failed in docs/adr".to_owned())
        };
        Ok(rules::docs_base_blobs::Base { blobs, list })
    }

    /// The file each row of the index links, resolved under `docs/adr/` as `-f` resolves it: its
    /// bytes when it is a file, or none.
    pub(super) fn read_adr_targets(
        &self,
        adr: &adr::Dir,
    ) -> Result<BTreeMap<String, Option<Vec<u8>>>, String> {
        let Some(index) = adr.get("README.md") else {
            return Ok(BTreeMap::new());
        };
        let base = self.root.join("docs/adr");
        let mut targets = BTreeMap::new();
        for target in rules::docs_adr_index::targets(index) {
            let path = base.join(&target);
            let resolved = self.resolve(&path, || {
                format!(
                    "docs/adr/README.md: a row links '{target}', outside the repository — not decided"
                )
            })?;
            let bytes = match resolved {
                Ok(real) if real.is_file() => self.read_bytes(&real)?,
                _ => None,
            };
            targets.insert(target, bytes);
        }
        Ok(targets)
    }

    /// Every text file of the repository by its path, as the bash's collect_text_files lists
    /// them: the lines of `git ls-files --cached --others --exclude-standard`, read as they
    /// stand, so that a path git quotes names no file; each a file with a byte other than a
    /// newline that `grep -Il .` reads as text under `LC_ALL=C`. A path that is no UTF-8, which git
    /// lists unquoted under `core.quotePath=false`, is read by its bytes and keyed by its text with
    /// each such byte replaced; those keys come back as well, since a finding cannot name them as
    /// the bash does. A Markdown file of such a path is not decided: its links and attributes are
    /// found from its path. A path `left_out` names is no text file, as a pinned file is none from
    /// template release v0.12.0 on.
    pub(super) fn read_text_files(&self, left_out: &BTreeSet<String>) -> Result<TextFiles, String> {
        let mut text = TextFiles::default();
        for raw in self.listed(Listing::Lines, Files::TrackedAndNew)? {
            if left_out.iter().any(|path| path.as_bytes() == raw) {
                continue;
            }
            let Some(full) = path_of(&self.root, &raw) else {
                continue;
            };
            if !full.is_file() {
                continue;
            }
            let Some(bytes) = self.read_bytes(&full)? else {
                continue;
            };
            let path = String::from_utf8_lossy(&raw).into_owned();
            match grep_reads(&bytes) {
                Grep::Binary => continue,
                Grep::Undecided => {
                    return Err(format!(
                        "{path}: holds a NUL byte past its first {GREP_FIRST_BUFFER} bytes, which grep reads as text or as binary depending on its buffers — not decided"
                    ));
                }
                Grep::Text if bytes.iter().any(|&b| b != b'\n') => {
                    if std::str::from_utf8(&raw).is_err() {
                        // The bash resolves a Markdown file's links and attributes from its
                        // path's bytes, which the replaced text would name otherwise.
                        if raw.ends_with(b".md") {
                            return Err(format!(
                                "{path}: a Markdown file whose path is no UTF-8, from whose bytes the bash resolves its links and attributes — not decided"
                            ));
                        }
                        text.unspelled.insert(path.clone());
                    }
                    if text.files.insert(path.clone(), bytes).is_some() {
                        return Err(format!(
                            "{path}: two paths git lists read the same once their bytes of no UTF-8 are replaced — not decided"
                        ));
                    }
                }
                Grep::Text => {}
            }
        }
        if text.files.is_empty() {
            return Err(format!(
                "no text files found under {} — the file list is empty, so nothing was checked",
                self.root.display()
            ));
        }
        Ok(text)
    }

    /// The files the blob list of the hooks pins, as pinned_files of the template's
    /// `scripts/lib/pin.sh` reads `.githooks/nuc.blobs` where it is a file, as `-f` finds it;
    /// none without one.
    pub(super) fn read_pinned(&self) -> Result<BTreeSet<String>, String> {
        Ok(self
            .read_hook_list()?
            .map(|bytes| crate::pin::pinned_files(&bytes))
            .unwrap_or_default())
    }

    /// The bytes of the blob list of the hooks, `.githooks/nuc.blobs`, where it is a file, as `-f`
    /// finds it.
    pub(super) fn read_hook_list(&self) -> Result<Option<Vec<u8>>, String> {
        let list = self.root.join(crate::pin::LIST);
        if !list.is_file() {
            return Ok(None);
        }
        self.read_bytes(&list)
    }

    /// The blob of each hook of the five that is a file under `.githooks/`, as `-f` finds it, by
    /// its name, as `scripts/check-hooks.sh` hashes it from the root: `git hash-object` converts
    /// the line endings and applies the attributes as git would to store the file, so the blob
    /// holds under `core.autocrlf`; none where git cannot hash it. The first hook, in the order of
    /// the five, that [`Tree::hash_files`] refuses is not decided.
    pub(super) fn read_hook_blobs(&self) -> Result<BTreeMap<String, Option<String>>, String> {
        let mut hooks = Vec::new();
        for hook in crate::pin::PINNED_HOOKS {
            let relative = format!(".githooks/{hook}");
            if self.path(&relative).is_file() {
                hooks.push((hook, relative));
            }
        }
        let relatives: Vec<&str> = hooks
            .iter()
            .map(|(_, relative)| relative.as_str())
            .collect();
        let mut blobs = BTreeMap::new();
        for ((hook, _), blob) in hooks.iter().zip(self.hash_files(&relatives)) {
            blobs.insert((*hook).to_owned(), blob?);
        }
        Ok(blobs)
    }

    /// The file at `relative`, `/` between its parts, under the root, joined part by part, so that
    /// it shows with the platform's separator.
    pub(super) fn path(&self, relative: &str) -> PathBuf {
        relative
            .split('/')
            .fold(self.root.clone(), |path, part| path.join(part))
    }

    /// The blob git would store for each file of `relatives`, from the root, in their order, as
    /// `git hash-object` hashes it there; none where git cannot hash it. A file that resolves
    /// outside the repository is not decided, and neither is one whose attributes name a filter:
    /// git would run its driver, a command of the repository's, to hash it (Q-7). Nor is one the
    /// caller's environment gives another attribute, nor any file after it, which git did not
    /// tell. One `git check-attr` and one `git hash-object` serve every file. The caller has found
    /// each file.
    pub(super) fn hash_files(&self, relatives: &[&str]) -> Vec<Result<Option<String>, String>> {
        self.hash_by(&["hash-object", "--"], relatives)
    }

    /// The blob of each file of `relatives`, as [`Tree::hash_files`] gives it, by the `git
    /// hash-object` of `command`, which the paths follow.
    fn hash_by(&self, command: &[&str], relatives: &[&str]) -> Vec<Result<Option<String>, String>> {
        let mut hashed: Vec<Result<Option<String>, String>> = relatives
            .iter()
            .map(|relative| {
                let path = self.path(relative);
                self.resolve(&path, || outside(&path))?
                    .map_err(|e| format!("{}: unreadable — {e}", path.display()))?;
                Ok(None)
            })
            .collect();
        // Every value but unspecified and unset is refused whatever the configuration, `set` and a
        // driver whose command the configuration lacks included: refusing is never a pass (Q-1),
        // while hashing with a driver would run a command of the repository (Q-7). An unspecified
        // or unset value is refused too where a driver of that name has a `clean` or `process`
        // command, as `git::attributes` reads a value.
        let open = |hashed: &[Result<Option<String>, String>]| -> Vec<usize> {
            (0..relatives.len())
                .filter(|&i| hashed[i].is_ok())
                .collect()
        };
        let checked = open(&hashed);
        if checked.is_empty() {
            return hashed;
        }
        let mut args = vec!["check-attr", "-z", "filter", "--"];
        args.extend(checked.iter().map(|&i| relatives[i]));
        match git::run_bytes(&self.root, &args) {
            // One attribute for each path, in their order.
            Ok(attrs) => {
                let told = git::attributes(&attrs);
                let active = match git::active_filters(&self.root, git::READS) {
                    Ok(active) => active,
                    Err(why) => {
                        checked.iter().for_each(|&i| hashed[i] = Err(why.clone()));
                        return hashed;
                    }
                };
                for (n, &i) in checked.iter().enumerate() {
                    let value = told.get(n).map(|a| a.value);
                    if !matches!(value, Some(b"unspecified" | b"unset"))
                        || value.is_some_and(|value| active.contains(value))
                    {
                        hashed[i] = Err(format!(
                            "{}: its attributes name a filter, whose driver git would run to hash \
                             it — not decided",
                            relatives[i]
                        ));
                    }
                }
            }
            Err(why) => checked.iter().for_each(|&i| hashed[i] = Err(why.clone())),
        }
        let checked = open(&hashed);
        let paths: Vec<&str> = checked.iter().map(|&i| relatives[i]).collect();
        match git::attributed_under_caller(&self.root, &paths) {
            Ok(None) => {}
            Ok(Some((path, refusal))) => {
                // Git tells the first such path; those after it go untold, and are refused too,
                // each as not checked rather than for that path's attribute.
                let first = paths.iter().position(|p| p.as_bytes() == path).unwrap_or(0);
                hashed[checked[first]] = Err(refusal);
                for &i in &checked[first + 1..] {
                    hashed[i] = Err(format!(
                        "{}: not checked for an attribute of the caller's environment, since git \
                         tells only the first path that has one, {} — not decided",
                        relatives[i],
                        String::from_utf8_lossy(&path)
                    ));
                }
            }
            Err(why) => checked.iter().for_each(|&i| hashed[i] = Err(why.clone())),
        }
        let checked = open(&hashed);
        if checked.is_empty() {
            return hashed;
        }
        let hash = |paths: &[&str]| -> Result<Option<Vec<String>>, String> {
            let mut args = command.to_vec();
            args.extend(paths);
            let (code, out) = git::status_and_output(&self.root, &args)?;
            let blobs: Vec<String> = String::from_utf8_lossy(&out)
                .lines()
                .map(str::to_owned)
                .collect();
            Ok((code == 0 && blobs.len() == paths.len()).then_some(blobs))
        };
        let paths: Vec<&str> = checked.iter().map(|&i| relatives[i]).collect();
        match hash(&paths) {
            Ok(Some(blobs)) => {
                for (&i, blob) in checked.iter().zip(blobs) {
                    hashed[i] = Ok(Some(blob));
                }
            }
            // Git stops at the first file it cannot hash: each is hashed alone then.
            Ok(None) => {
                for (&i, path) in checked.iter().zip(paths) {
                    hashed[i] = hash(&[path]).map(|blobs| blobs.and_then(|mut b| b.pop()));
                }
            }
            Err(why) => checked.iter().for_each(|&i| hashed[i] = Err(why.clone())),
        }
        hashed
    }

    /// The blob of each of `files`, by its path from the root, of the bytes the working tree holds,
    /// or why it has none: no file, or one git cannot hash. Bash runs those bytes, so git must not
    /// convert them: under `core.autocrlf` a script with CRLF line ends would hash as the
    /// template's, though bash fails on it (Q-1). `nuc gate` and `nuc sense rule-load` hash through
    /// it.
    pub(super) fn blobs_of(&self, files: &[String]) -> Blobs {
        let (present, absent): (Vec<&str>, Vec<&str>) = files
            .iter()
            .map(String::as_str)
            .partition(|file| self.path(file).is_file());
        let mut blobs: Blobs = absent
            .into_iter()
            .map(|file| (file.to_owned(), Err("it is no file".to_owned())))
            .collect();
        let command = ["hash-object", "--no-filters", "--"];
        for (file, blob) in present.iter().zip(self.hash_by(&command, &present)) {
            let blob = blob.and_then(|blob| blob.ok_or_else(|| "git cannot hash it".to_owned()));
            blobs.insert((*file).to_owned(), blob);
        }
        blobs
    }

    /// The sensors as part 4 of the bash's traceability check reads them: each path git lists as
    /// tracked or new and not ignored that is a sensor, with `host` a host's too, and is a file,
    /// as `-f` finds it, with whether its self-test is a file; and whether `docs/adr/` holds the
    /// ADR that decides the checks. A sensor's path that is no UTF-8 and a file is not decided,
    /// since a finding could not name it.
    pub(super) fn read_sensors(
        &self,
        host: bool,
    ) -> Result<rules::traceability_sensor_tests::Sensors, String> {
        use crate::host::self_test;
        use rules::traceability_sensor_tests::{CHECKS_ADR, Sensors, is_sensor};
        let mut sensors = Vec::new();
        for raw in self.listed(Listing::Nul, Files::TrackedAndNew)? {
            // A byte that is no UTF-8 reads as U+FFFD, which is neither a `/` nor part of the
            // words the path is matched by.
            if !is_sensor(&String::from_utf8_lossy(&raw), host)
                || !path_of(&self.root, &raw).is_some_and(|full| full.is_file())
            {
                continue;
            }
            let Ok(path) = std::str::from_utf8(&raw) else {
                return Err(format!(
                    "{}: a sensor's path that is no UTF-8, which a finding could not name — not decided",
                    String::from_utf8_lossy(&raw)
                ));
            };
            let tested = self.root.join(self_test(path)).is_file();
            sensors.push((path.to_owned(), tested));
        }
        let checks_adr = self
            .root
            .join(format!("docs/adr/{CHECKS_ADR}.md"))
            .is_file();
        Ok(Sensors {
            sensors,
            checks_adr,
        })
    }

    /// Every path git lists, the tracked ones and with `files` the new ones it does not ignore,
    /// as a bash script asks for them: separated by NUL bytes with `-z`, so that no path is
    /// quoted, or by lines, so that a path git quotes stays quoted and names no file.
    fn listed(&self, listing: Listing, files: Files) -> Result<Vec<Vec<u8>>, String> {
        let mut args = match files {
            Files::TrackedAndNew => vec!["ls-files", "--cached", "--others", "--exclude-standard"],
            Files::Tracked => vec!["ls-files", "--cached"],
        };
        let separator = match listing {
            Listing::Nul => {
                args.push("-z");
                0
            }
            Listing::Lines => b'\n',
        };
        let out = git::run_bytes(&self.root, &args)?;
        Ok(out
            .split(|&b| b == separator)
            .filter(|path| !path.is_empty())
            .map(<[u8]>::to_vec)
            .collect())
    }

    /// Each path a relative link of a Markdown file the bash reads names, tested as the bash
    /// tests it: the path is the root and the text the link names joined, never resolved by
    /// `nuc`, so that the file system resolves `..` and links as `-e` does. A file is read only
    /// where the bash reads it, for an anchor of lines or into a Markdown file. A path that is
    /// no UTF-8 is not decided, since the file system is asked for a name `nuc` cannot spell.
    pub(super) fn read_link_targets(
        &self,
        text_files: &BTreeMap<String, Vec<u8>>,
        adr: &adr::Dir,
        fences: &[markdown::Fences],
    ) -> Result<BTreeMap<String, rules::docs_links::Resolved>, String> {
        let inactive = adr::named_inactive_paths(adr);
        let read = text_files
            .iter()
            .filter(|(file, _)| file.ends_with(".md") && !inactive.contains(file.as_str()));
        let mut resolved: BTreeMap<String, rules::docs_links::Resolved> = BTreeMap::new();
        for (file, text) in read {
            let targets = fences
                .iter()
                .flat_map(|&f| markdown::relative_targets(file, text, markdown::PLACEHOLDER, f));
            for target in targets {
                let Some(path) = target.path else { continue };
                let named = target.target.split(|&b| b == b'#').next().unwrap_or(&[]);
                if std::str::from_utf8(named).is_err() {
                    return Err(format!(
                        "{file}:{}: a link names a path that is no UTF-8 — not decided",
                        target.line
                    ));
                }
                let full = PathBuf::from(format!("{}/{path}", self.root.display()));
                let entry = resolved.entry(path.clone()).or_default();
                entry.exists = fs::metadata(&full).is_ok();
                let reads = target.fragment.as_deref().is_some_and(|f| {
                    !f.is_empty() && (markdown::is_line_anchor(f) || path.ends_with(".md"))
                });
                if !reads || entry.file.is_some() || !full.is_file() {
                    continue;
                }
                entry.file = self.read_bytes(&full).map_err(|why| {
                    format!("{file}: a link's anchor looks into '{path}' — {why}")
                })?;
            }
        }
        Ok(resolved)
    }
}

/// The refusal of a path that resolves outside the repository.
fn outside(path: &Path) -> String {
    format!(
        "{}: resolves outside the repository — not decided",
        path.display()
    )
}

/// The bytes of an ADR file without the unit separator, byte 0x1F, which the bash splits its awk
/// output on, so that a field holding it reads differently there; such a file is not decided
/// (Q-1).
fn unit_separator_free(path: &Path, bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if bytes.contains(&0x1F) {
        return Err(format!(
            "{}: holds the byte 0x1F, which the bash reads the record's fields apart by — not decided",
            path.display()
        ));
    }
    Ok(bytes)
}

/// The bytes within which `grep -I` finds a NUL byte however its buffers fall: GNU grep reads
/// at least this much before it decides.
const GREP_FIRST_BUFFER: usize = 32 * 1024;

/// The text files of the repository by their paths, and the paths among them that are no UTF-8,
/// by the text they are keyed by.
#[derive(Debug, Default)]
pub(super) struct TextFiles {
    pub(super) files: BTreeMap<String, Vec<u8>>,
    pub(super) unspelled: BTreeSet<String>,
}

/// How a bash script asks git for its listing.
#[derive(Clone, Copy)]
enum Listing {
    /// `-z`: the paths separated by NUL bytes, none quoted.
    Nul,
    /// One path a line, as `while read` reads them.
    Lines,
}

/// Which paths a bash script asks git to list.
#[derive(Clone, Copy)]
enum Files {
    /// `--cached --others --exclude-standard`: the tracked paths and the new ones git does not
    /// ignore.
    TrackedAndNew,
    /// `--cached`: the tracked paths alone, as check 10 lists them.
    Tracked,
}

/// How `grep -I` takes the bytes of a file.
#[derive(Debug, PartialEq, Eq)]
enum Grep {
    /// A NUL byte in the first buffer grep reads: binary, and the file is left out.
    Binary,
    /// A NUL byte past it: binary or text depending on where grep's buffers fall.
    Undecided,
    /// No NUL byte.
    Text,
}

/// How `grep -I` takes the bytes, as [`Grep`] sorts them.
fn grep_reads(bytes: &[u8]) -> Grep {
    match bytes.iter().position(|&b| b == 0) {
        Some(at) if at < GREP_FIRST_BUFFER => Grep::Binary,
        Some(_) => Grep::Undecided,
        None => Grep::Text,
    }
}

/// The path under the root of the bytes git names: on Unix any bytes, elsewhere only UTF-8,
/// which is what git writes there.
fn path_of(root: &Path, raw: &[u8]) -> Option<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Some(root.join(std::ffi::OsStr::from_bytes(raw)))
    }
    #[cfg(not(unix))]
    {
        std::str::from_utf8(raw).ok().map(|path| root.join(path))
    }
}

impl Tree {
    /// The names of the regular files directly in the directory that `wanted` takes, as
    /// `find <dir> -maxdepth 1 -type f` lists them, in byte order: a symbolic link is none, and a
    /// directory that is itself a link lists nothing, since find does not follow it. A name that is
    /// no UTF-8 is not decided where `wanted` takes it with each such byte replaced.
    pub(super) fn regular_files(
        &self,
        dir: &Path,
        wanted: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<String>, String> {
        if !fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()) {
            return Ok(Vec::new());
        }
        let real = match self.resolve(dir, || outside(dir))? {
            Ok(real) => real,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("{}: unreadable — {e}", dir.display())),
        };
        let entries =
            fs::read_dir(&real).map_err(|e| format!("{}: unreadable — {e}", real.display()))?;
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: unreadable — {e}", real.display()))?;
            if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            let name = entry.file_name();
            if !wanted(&name.to_string_lossy()) {
                continue;
            }
            let Some(name) = name.to_str() else {
                return Err(format!(
                    "{}: a file name that is no UTF-8 — not decided",
                    entry.path().display()
                ));
            };
            names.push(name.to_owned());
        }
        names.sort();
        Ok(names)
    }

    /// Each entry of the directory whose name `wanted` takes, with its kind as `lstat` gives it, a
    /// link not followed, in byte order, as `find <dir> -maxdepth 1` lists them: none where the
    /// directory is itself a link or no directory, since find does not follow it. A name `wanted`
    /// takes that is no UTF-8, with each such byte replaced, or that holds a line break, which the
    /// bash's pipe splits, is not decided.
    fn found(
        &self,
        dir: &Path,
        wanted: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<(String, fs::FileType)>, String> {
        if !fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()) {
            return Ok(Vec::new());
        }
        let real = match self.resolve(dir, || outside(dir))? {
            Ok(real) => real,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("{}: unreadable — {e}", dir.display())),
        };
        let entries =
            fs::read_dir(&real).map_err(|e| format!("{}: unreadable — {e}", real.display()))?;
        let mut found = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: unreadable — {e}", real.display()))?;
            let name = entry.file_name();
            if !wanted(&name.to_string_lossy()) {
                continue;
            }
            let Some(name) = name.to_str().filter(|name| !name.contains('\n')) else {
                return Err(format!(
                    "{}: a file name that is no UTF-8 or holds a line break — not decided",
                    entry.path().display()
                ));
            };
            let kind = entry
                .file_type()
                .map_err(|e| format!("{}: unreadable — {e}", entry.path().display()))?;
            found.push((name.to_owned(), kind));
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(found)
    }

    /// The names of the entries of a directory of the repository, sorted by their bytes as a glob
    /// in the C locale sorts them; empty when it is no directory. A directory that resolves
    /// outside the repository is not listed, and a name that is no UTF-8 is not decided.
    pub(super) fn list(&self, dir: &Path) -> Result<Vec<String>, String> {
        let real = match self.resolve(dir, || outside(dir))? {
            Ok(real) => real,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("{}: unreadable — {e}", dir.display())),
        };
        let entries = match fs::read_dir(&real) {
            Ok(entries) => entries,
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                return Ok(Vec::new());
            }
            Err(e) => return Err(format!("{}: unreadable — {e}", real.display())),
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: unreadable — {e}", real.display()))?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                return Err(format!(
                    "{}: a file name that is no UTF-8 — not decided",
                    entry.path().display()
                ));
            };
            names.push(name);
        }
        names.sort();
        Ok(names)
    }

    /// The tickets of the plan as `find docs/plan -mindepth 2 -maxdepth 2 -type f -name
    /// '[0-9][0-9]-*.md' | LC_ALL=C sort` lists them, each with its text: a regular file in a
    /// directory of the plan, neither a symbolic link, and none where the plan itself is one, since
    /// `find` follows none. A ticket with a NUL byte, which awk and grep do not read as the other
    /// bytes, is not decided.
    pub(super) fn read_tickets(&self) -> Result<Vec<(String, Vec<u8>)>, String> {
        use crate::sense::plan_frontier::{PLAN, is_ticket_name};
        let plan = self.root.join(PLAN);
        if !fs::symlink_metadata(&plan).is_ok_and(|m| m.is_dir()) {
            return Ok(Vec::new());
        }
        let mut tickets = Vec::new();
        for spec in self.list(&plan)? {
            let dir = plan.join(&spec);
            if !fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
                continue;
            }
            for name in self.list(&dir)? {
                let file = dir.join(&name);
                if !is_ticket_name(name.as_bytes())
                    || !fs::symlink_metadata(&file).is_ok_and(|m| m.is_file())
                {
                    continue;
                }
                let text = self.read_record_file(&file)?.unwrap_or_default();
                tickets.push((format!("{PLAN}/{spec}/{name}"), text));
            }
        }
        tickets.sort();
        Ok(tickets)
    }

    /// The hosts' subdirectories as the glob `scripts/host/*/` of `host_scripts` lists them, each
    /// `scripts/host/<host>` from the root, in the order of their bytes. Unlike
    /// [`Tree::host_dirs_found`], it reads through links and skips dot names: each entry whose
    /// name does not start with a `.`, a symbolic link followed, a linked `scripts/host/` too, and
    /// an entry that is no directory kept, since listing it finds nothing. It refuses a name that
    /// is no UTF-8 and a `scripts/host/` that resolves outside the repository (Q-12).
    fn host_dirs_globbed(&self) -> Result<Vec<String>, String> {
        Ok(self
            .list(&self.path(crate::host::DIR))?
            .iter()
            .filter(|host| !host.starts_with('.'))
            .map(|host| crate::host::dir(host))
            .collect())
    }

    /// The hosts' subdirectories as the bash's `find scripts` of `docs/check-tables` reaches them,
    /// each `scripts/host/<host>` from the root, in the order of their bytes. Unlike
    /// [`Tree::host_dirs_globbed`], it follows no link and keeps dot names: each directory, a name
    /// starting with a `.` too, none that is a link, and none where `scripts/` or `scripts/host/`
    /// is one. It refuses a name that is no UTF-8 or holds a line break.
    fn host_dirs_found(&self) -> Result<Vec<String>, String> {
        let (scripts, host) = crate::host::DIR.split_once('/').unwrap_or_default();
        let real_dir = |(_, kind): &(String, fs::FileType)| kind.is_dir();
        if !self
            .found(&self.root.join(scripts), &|name| name == host)?
            .iter()
            .any(real_dir)
        {
            return Ok(Vec::new());
        }
        // Only spares a read: `found` lists nothing in a link or a file.
        Ok(self
            .found(&self.path(crate::host::DIR), &|_| true)?
            .iter()
            .filter(|entry| real_dir(entry))
            .map(|(name, _)| crate::host::dir(name))
            .collect())
    }

    /// The scripts of the hosts' subdirectories, as the glob `scripts/host/*/*.sh` of the template
    /// lists them and `-f` tests them: each `scripts/host/<host>/<name>.sh` in the working tree
    /// whose name the caller wants, untracked and ignored files included, neither name starting
    /// with a `.`, a symbolic link followed, a linked `scripts/host/` or `scripts/host/<host>/`
    /// too; in the order of the bytes of their paths. Where `header` holds for its name, whether
    /// its header says it runs on instruction, as `host_on_instruction` reads it; elsewhere it is
    /// not read and taken to say nothing. A link, of a directory or of a wanted script, that
    /// resolves outside the repository is not decided (Q-12).
    pub(super) fn host_scripts(
        &self,
        wanted: &dyn Fn(&str) -> bool,
        header: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<crate::host::Script>, String> {
        let mut scripts = Vec::new();
        for dir in self.host_dirs_globbed()? {
            for name in self.list(&self.path(&dir))? {
                if name.starts_with('.') || !name.ends_with(".sh") || !wanted(&name) {
                    continue;
                }
                let path = format!("{dir}/{name}");
                let full = self.path(&path);
                if !self.is_file_inside(&full)? {
                    continue;
                }
                let on_instruction = header(&name)
                    && crate::host::on_instruction(&self.read_bytes(&full)?.unwrap_or_default());
                scripts.push(crate::host::Script {
                    path,
                    on_instruction,
                });
            }
        }
        scripts.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(scripts)
    }

    /// The files of check 9: `checks.yml`, `check-all.sh`, the workflows as the bash's globs
    /// list them, and the scripts as `find -type f` lists them; with `host`, the scripts of each
    /// host's subdirectory of `scripts/` as `host_scripts` reads them.
    pub(super) fn read_check_lists(
        &self,
        host: bool,
    ) -> Result<crate::check_lists::CheckLists, String> {
        let file = |path: &str| -> Result<Option<Vec<u8>>, String> {
            let full = self.root.join(path);
            if full.is_file() {
                self.read_record_file(&full)
            } else {
                Ok(None)
            }
        };
        let mut lists = crate::check_lists::CheckLists {
            checks: file(".github/workflows/checks.yml")?,
            check_all: file("scripts/check-all.sh")?,
            ..crate::check_lists::CheckLists::default()
        };
        let dir = self.root.join(".github/workflows");
        let names = self.list(&dir)?;
        lists.workflow_files = names
            .iter()
            .filter(|name| dir.join(name).is_file())
            .cloned()
            .collect();
        for suffix in [".yml", ".yaml"] {
            for name in names
                .iter()
                .filter(|name| !name.starts_with('.') && name.ends_with(suffix))
            {
                let rel = format!(".github/workflows/{name}");
                if let Some(bytes) = file(&rel)? {
                    lists.workflows.push((rel, bytes));
                }
            }
        }
        let scripts = self.root.join("scripts");
        for name in self.list(&scripts)? {
            let regular = fs::symlink_metadata(scripts.join(&name)).is_ok_and(|m| m.is_file());
            if regular && name.ends_with(".sh") {
                lists.scripts.push(name);
            }
        }
        if host {
            // Every name: one the loop does not run is held too. The header decides only for such a
            // name and a sensor's.
            lists.hosts = self.host_scripts(&|_| true, &|name| {
                !crate::host::named(name) || crate::host::is_sensor(name)
            })?;
        }
        Ok(lists)
    }

    /// What `docs/check-tables` reads, as the bash's `check_check_tables` finds it: the checks of
    /// `scripts/` and, with `host`, of each subdirectory of `scripts/host/`, which `find` reaches
    /// without following a link. Of each check `check-*.sh` but the runner that is a file, a link
    /// followed, and whose text holds a rule key: the tables under the directory's `fixtures/` its
    /// glob lists, and the self-test where it has a table of its own. A self-test with a NUL byte,
    /// which `grep -v` reads as binary, is not decided.
    pub(super) fn read_check_tables(
        &self,
        host: bool,
    ) -> Result<rules::docs_check_tables::Checks, String> {
        use rules::docs_check_tables::{
            Checks, ChecksDir, Keyed, RUNNER, SCRIPTS, is_keyed, own_tables,
        };
        let mut dirs = vec![SCRIPTS.to_owned()];
        if host {
            dirs.extend(self.host_dirs_found()?);
        }
        let mut checks = Checks::default();
        for dir in dirs {
            // Sorted without `.sh`, as the bash's `sed | LC_ALL=C sort` sorts them, so that
            // `check-a` comes before `check-a-b`.
            let mut names: Vec<String> = self
                .found(&self.root.join(&dir), &crate::host::is_check)?
                .into_iter()
                .filter(|(_, kind)| kind.is_file() || kind.is_symlink())
                .map(|(name, _)| name[..name.len() - ".sh".len()].to_owned())
                .collect();
            names.sort();
            if names.is_empty() {
                continue;
            }
            let mut keyed = Vec::new();
            for name in names.iter().filter(|name| *name != RUNNER) {
                let check = self.root.join(format!("{dir}/{name}.sh"));
                if !self.is_file_inside(&check)? {
                    continue;
                }
                if !self.read_bytes(&check)?.is_some_and(|text| is_keyed(&text)) {
                    continue;
                }
                let fixtures = format!("{dir}/fixtures");
                let mut tables = Vec::new();
                let exact = format!("{fixtures}/{name}.txt");
                if self.is_file_inside(&self.root.join(&exact))? {
                    tables.push(exact);
                }
                let longer = format!("{name}-");
                for file in self.list(&self.root.join(&fixtures))? {
                    let table = format!("{fixtures}/{file}");
                    if file.starts_with(&longer)
                        && file.ends_with(".txt")
                        && self.is_file_inside(&self.root.join(&table))?
                    {
                        tables.push(table);
                    }
                }
                let test = self.root.join(format!("{dir}/test-{name}.sh"));
                let test = if !own_tables(name, &names, &tables).is_empty()
                    && self.is_file_inside(&test)?
                {
                    self.read_record_file(&test)?
                } else {
                    None
                };
                keyed.push(Keyed {
                    name: name.clone(),
                    tables,
                    test,
                });
            }
            checks.dirs.push(ChecksDir { dir, names, keyed });
        }
        Ok(checks)
    }

    /// What check 10 tests: each path of the Project Layout block of the contributing guide, given
    /// by its text, as `compgen -G`, `-d`, or `-f` tests it, and the first part of every tracked
    /// path.
    pub(super) fn read_layout(
        &self,
        guide: Option<&str>,
    ) -> Result<rules::docs_project_layout::Layout, String> {
        let mut layout = rules::docs_project_layout::Layout::default();
        for path in guide
            .map(rules::docs_project_layout::listed)
            .unwrap_or_default()
        {
            if path.contains('\u{FFFD}') {
                return Err(format!(
                    "CONTRIBUTING.md: the Project Layout lists a path that is no UTF-8, '{path}' — not decided"
                ));
            }
            let there = if rules::docs_project_layout::is_pattern(&path) {
                self.glob_matches(&path)?
            } else if let Some(dir) = path.strip_suffix('/') {
                // Joined as text, as the bash joins it: an absolute path stays under the root.
                Path::new(&format!("{}/{dir}", self.root.display())).is_dir()
            } else {
                Path::new(&format!("{}/{path}", self.root.display())).is_file()
            };
            layout.found.insert(path, there);
        }
        // Check 10 reads `git ls-files --cached`, cut at the first '/' and sorted by bytes.
        let mut top: Vec<Vec<u8>> = self
            .listed(Listing::Lines, Files::Tracked)?
            .into_iter()
            .map(|path| path.split(|&b| b == b'/').next().unwrap_or(&[]).to_vec())
            .collect();
        top.sort();
        top.dedup();
        for part in top {
            let name = String::from_utf8_lossy(&part).into_owned();
            if std::str::from_utf8(&part).is_err() {
                layout.unspelled.insert(name.clone());
            }
            layout.top_level.push(name);
        }
        Ok(layout)
    }

    /// Whether the pattern matches a path under the root, as bash's pathname expansion matches
    /// it. A directory the walk would list outside the repository is not decided.
    fn glob_matches(&self, pattern: &str) -> Result<bool, String> {
        let (pattern, want_dir) = match pattern.strip_suffix('/') {
            Some(p) => (p, true),
            None => (pattern, false),
        };
        let segments: Vec<&str> = pattern.split('/').collect();
        let mut current = vec![self.root.clone()];
        for (i, segment) in segments.iter().enumerate() {
            let last = i + 1 == segments.len();
            let mut next = Vec::new();
            for dir in &current {
                if !glob::has_magic(segment) {
                    let path = dir.join(glob::unescape(segment));
                    let exists = if last && !want_dir {
                        fs::symlink_metadata(&path).is_ok()
                    } else {
                        path.is_dir()
                    };
                    if exists {
                        next.push(path);
                    }
                    continue;
                }
                if !dir.as_os_str().is_empty() {
                    self.resolve(dir, || {
                        format!(
                            "README.md: the Project Layout pattern '{pattern}' looks outside the repository — not decided"
                        )
                    })?
                    .map_err(|e| format!("{}: unreadable — {e}", dir.display()))?;
                }
                for name in self.list(dir)? {
                    let matched = glob::matches(segment, &name).ok_or_else(|| {
                        format!(
                            "README.md: the Project Layout pattern '{pattern}' uses a bracket nuc does not read — not decided"
                        )
                    })?;
                    let path = dir.join(&name);
                    if matched && (!(want_dir || !last) || path.is_dir()) {
                        next.push(path);
                    }
                }
            }
            current = next;
        }
        Ok(!current.is_empty())
    }

    /// What check 11 tests: each skill and what stands at its pointer, and each entry of the
    /// pointer directory, resolved as `cd -P` resolves it.
    pub(super) fn read_skills(&self) -> Result<rules::docs_skill_pointers::Skills, String> {
        let skills = self.root.join(".agents/skills");
        let pointers = self.root.join(".claude/skills");
        let has_skill = |name: &str| skills.join(name).join("SKILL.md").is_file();
        let mut found = rules::docs_skill_pointers::Skills::default();
        for name in self.list(&skills)? {
            if name.starts_with('.') || !skills.join(&name).is_dir() || !has_skill(&name) {
                continue;
            }
            let pointer = match fs::symlink_metadata(pointers.join(&name)) {
                Ok(m) if m.file_type().is_symlink() => rules::docs_skill_pointers::Pointer::Symlink,
                Ok(_) => rules::docs_skill_pointers::Pointer::Other,
                Err(_) => rules::docs_skill_pointers::Pointer::Missing,
            };
            // The front matter of each skill is read.
            if let Some(text) = self.read_bytes(&skills.join(&name).join("SKILL.md"))? {
                found.texts.insert(name.clone(), text);
            }
            found.skills.push((name, pointer));
        }
        for name in self.list(&pointers)? {
            if name.starts_with('.') {
                continue;
            }
            let p = pointers.join(&name);
            let symlink = fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink());
            let entry = if !symlink {
                rules::docs_skill_pointers::Entry::NotSymlink {
                    skill: has_skill(&name),
                }
            } else {
                // Resolved as `cd -P` resolves it, to compare and show, never read: a pointer
                // outside the repository is a finding, not a refusal.
                let real_dir = |path: &Path| fs::canonicalize(path).ok().filter(|r| r.is_dir());
                match real_dir(&p) {
                    None => rules::docs_skill_pointers::Entry::Dangles,
                    Some(target) => {
                        let want = real_dir(&skills.join(&name));
                        let at_skill = want.as_ref() == Some(&target) && has_skill(&name);
                        rules::docs_skill_pointers::Entry::Points {
                            target: self.shown(&target),
                            at_skill,
                        }
                    }
                }
            };
            found.pointers.push((name, entry));
        }
        Ok(found)
    }

    /// What the template's `scripts/check-budget.sh` reads: the list `scripts/budget.txt` where it
    /// is a file, as `-f` finds it, and the items of the rule text the tree has, as its tests and
    /// globs find them, a link followed: `AGENTS.md` where it is a file, each directory of
    /// `.agents/skills/` whose name starts with no `.`, named as `$(basename "$d")` names it, its
    /// trailing line breaks dropped, and each file `docs/adr/NUC-*.md`. The text of an item is read
    /// only where the bash counts it: with a list, an item a line names, and in the template every
    /// item. A skill is tested as `-d` tests it, a link followed wherever it leads, which reads
    /// nothing, and refused only where its text is read through a link outside the repository.
    /// `AGENTS.md` and the ADRs are tested as the other rules test the files they read, and a link
    /// of theirs outside the repository is not decided whether the bash counts the item or not. A
    /// list with a NUL byte, which `read` drops, and an ADR with one, which awk reads otherwise,
    /// are not decided (Q-12).
    pub(super) fn read_budget(&self, template: bool) -> Result<crate::budget::Budget, String> {
        use crate::budget::{Budget, LIST, listed};
        let mut have = Vec::new();
        if self.is_file_inside(&self.path("AGENTS.md"))? {
            have.push("AGENTS.md".to_owned());
        }
        for name in self.list(&self.path(".agents/skills"))? {
            let dir = self.path(&format!(".agents/skills/{name}"));
            let item = format!(".agents/skills/{}/", name.trim_end_matches('\n'));
            if !name.starts_with('.') && fs::metadata(&dir).is_ok_and(|meta| meta.is_dir()) {
                have.push(item);
            }
        }
        for name in self.list(&self.path("docs/adr"))? {
            let file = format!("docs/adr/{name}");
            if name.starts_with("NUC-")
                && name.ends_with(".md")
                && self.is_file_inside(&self.path(&file))?
            {
                have.push(file);
            }
        }
        let list_path = self.path(LIST);
        let list = if self.is_file_inside(&list_path)? {
            self.read_record_file(&list_path)?
        } else {
            None
        };
        let named = list.as_deref().map(listed).unwrap_or_default();
        let mut budget = Budget {
            list,
            ..Budget::default()
        };
        for item in have {
            let counted = budget.list.is_some() && (template || named.contains(item.as_bytes()));
            let text = if !counted {
                None
            } else if let Some(skill) = item.strip_suffix('/') {
                Some(self.markdown_below(&self.path(skill))?)
            } else if item.starts_with("docs/adr/") {
                self.read_record_file(&self.path(&item))?
            } else {
                self.read_bytes(&self.path(&item))?
            };
            budget.items.insert(item, text);
        }
        Ok(budget)
    }

    /// The core scripts of the boundary check, each with its bytes, as its `core_files` lists them
    /// and `LC_ALL=C sort` sorts them:
    /// - each entry of `scripts/` whose name ends in `.sh`, and each entry of `scripts/lib/` and
    ///   `.githooks/`, as the bash's globs list them: a name that starts with `.` left out, the
    ///   directory followed where it is a link, and the entry taken where `-f` finds a file, a
    ///   link followed;
    /// - each regular file below `.agents/skills/` whose name ends in `.sh`, as `find` lists it:
    ///   hidden ones too, no link followed, and none where `.agents/skills` is itself a link.
    ///
    /// A name `test-*.sh` is left out. The bash reads the list one path a line, so a path it takes
    /// that holds a line break, or that is no UTF-8, is not decided. A directory or a file that
    /// resolves outside the repository is not decided.
    pub(super) fn read_core_scripts(&self) -> Result<Vec<(String, Vec<u8>)>, String> {
        let unreadable = |at: &Path, e: io::Error| format!("{}: unreadable — {e}", at.display());
        let spelled = |at: &Path, rel: Option<&str>| match rel {
            Some(rel) if !rel.contains('\n') => Ok(rel.to_owned()),
            _ => Err(format!(
                "{}: a core script whose path is no UTF-8 or holds a line break, which the \
                 boundary check reads one path a line — not decided",
                at.display()
            )),
        };
        use crate::host::is_self_test;
        let mut paths = Vec::new();
        for (dir, suffix) in [("scripts", ".sh"), ("scripts/lib", ""), (".githooks", "")] {
            let full = self.path(dir);
            let real = match self.resolve(&full, || outside(&full))? {
                Ok(real) => real,
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(e) => return Err(unreadable(&full, e)),
            };
            let entries = match fs::read_dir(&real) {
                Ok(entries) => entries,
                Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                    continue;
                }
                Err(e) => return Err(unreadable(&full, e)),
            };
            for entry in entries {
                let entry = entry.map_err(|e| unreadable(&full, e))?;
                let name = entry.file_name();
                let lossy = name.to_string_lossy();
                if lossy.starts_with('.') || !lossy.ends_with(suffix) || is_self_test(&lossy) {
                    continue;
                }
                let file = full.join(&name);
                if self.is_file_inside(&file)? {
                    let name = spelled(&file, name.to_str())?;
                    paths.push((format!("{dir}/{name}"), file));
                }
            }
        }
        let skills = self.path(".agents/skills");
        if fs::symlink_metadata(&skills).is_ok_and(|meta| meta.is_dir()) {
            let real = match self.resolve(&skills, || outside(&skills))? {
                Ok(real) => real,
                Err(e) => return Err(unreadable(&skills, e)),
            };
            let mut pending = vec![real.clone()];
            while let Some(at) = pending.pop() {
                for entry in fs::read_dir(&at).map_err(|e| unreadable(&at, e))? {
                    let entry = entry.map_err(|e| unreadable(&at, e))?;
                    let kind = entry
                        .file_type()
                        .map_err(|e| unreadable(&entry.path(), e))?;
                    let name = entry.file_name();
                    let lossy = name.to_string_lossy();
                    if kind.is_dir() {
                        pending.push(entry.path());
                    } else if kind.is_file() && lossy.ends_with(".sh") && !is_self_test(&lossy) {
                        let file = entry.path();
                        let below = file.strip_prefix(&real).ok().and_then(|below| {
                            let parts: Option<Vec<&str>> =
                                below.components().map(|c| c.as_os_str().to_str()).collect();
                            parts.map(|parts| parts.join("/"))
                        });
                        let below = spelled(&file, below.as_deref())?;
                        paths.push((format!(".agents/skills/{below}"), file));
                    }
                }
            }
        }
        paths.sort();
        let mut scripts = Vec::new();
        for (path, file) in paths {
            if let Some(bytes) = self.read_bytes(&file)? {
                scripts.push((path, bytes));
            }
        }
        Ok(scripts)
    }

    /// The Markdown files below the directory, one after the other, as `find <dir>/ -type f
    /// -name '*.md' -print0 | LC_ALL=C sort -z | xargs -0 -r cat` gives them: the directory
    /// followed where it is a link, as its trailing `/` makes `find` follow it, and no link below
    /// it; each regular file whose name ends in `.md`, hidden ones and those in hidden directories
    /// too, in the order of the bytes of their paths; nothing where the path names no directory,
    /// as for a skill whose name `basename` cut, where `find` reads none. A name may hold a line
    /// break, which the NUL bytes of the pipe keep whole. The paths are sorted as text, so a
    /// directory's name, or a `*.md` file's, that is no UTF-8 is not decided; any other file's is
    /// left out, as `-name` leaves it. A directory that resolves outside the repository is not
    /// decided.
    fn markdown_below(&self, dir: &Path) -> Result<Vec<u8>, String> {
        let real = match self.resolve(dir, || outside(dir))? {
            Ok(real) => real,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("{}: unreadable — {e}", dir.display())),
        };
        if !real.is_dir() {
            return Ok(Vec::new());
        }
        let unreadable = |at: &Path, e: io::Error| format!("{}: unreadable — {e}", at.display());
        let mut files = Vec::new();
        let mut pending = vec![(String::new(), real)];
        while let Some((below, at)) = pending.pop() {
            for entry in fs::read_dir(&at).map_err(|e| unreadable(&at, e))? {
                let entry = entry.map_err(|e| unreadable(&at, e))?;
                let kind = entry
                    .file_type()
                    .map_err(|e| unreadable(&entry.path(), e))?;
                let name = entry.file_name();
                let markdown = kind.is_file() && name.to_string_lossy().ends_with(".md");
                if !kind.is_dir() && !markdown {
                    continue;
                }
                let Some(name) = name.to_str() else {
                    return Err(format!(
                        "{}: a name that is no UTF-8 — not decided",
                        entry.path().display()
                    ));
                };
                let path = format!("{below}/{name}");
                if kind.is_dir() {
                    pending.push((path, entry.path()));
                } else {
                    files.push((path, entry.path()));
                }
            }
        }
        files.sort();
        let mut text = Vec::new();
        for (_, file) in files {
            text.extend(self.read_bytes(&file)?.unwrap_or_default());
        }
        Ok(text)
    }

    /// A resolved path as the bash shows it: relative to the root when under it, `/` between its
    /// parts, and whole otherwise.
    fn shown(&self, real: &Path) -> String {
        match real.strip_prefix(&self.inside) {
            Ok(rel) if !rel.as_os_str().is_empty() => rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/"),
            _ => real.display().to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_taken_by_name_drops_each_dot_and_the_step_before_each_dot_dot() {
        let taken = lexical(Path::new("/out/missing/../../repo/./linkdir/h.md"));
        assert_eq!(taken, Path::new("/repo/linkdir/h.md"));
        assert_eq!(lexical(Path::new("/../a")), Path::new("/a"));
        assert_eq!(lexical(Path::new("./a/../b")), Path::new("b"));
    }

    #[test]
    fn a_path_without_a_verbatim_prefix_stands_as_it_is() {
        assert_eq!(plain(Path::new("/repo/a")), Path::new("/repo/a"));
    }
}
