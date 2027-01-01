//! `nuc hook <name>`: the git state a hook decides on, read through git, and the answer the
//! reference shim acts on (API-pre-push-names-uncommitted-paths). It runs no command but git and no
//! script of the repository (Q-7): where a hook's check runs, it exits 3, or 4 for the
//! documentation check of `pre-commit`, and the shim runs it.

use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::check_lists::CHECK_ALL;
use crate::config;
use crate::hook::{self, Answer, HookRule};
use crate::placement;

use super::tree::Tree;
use super::{FOUND, PASSED, RUN_CHECK, RUN_DOCS, git, running};

/// How a hook decides on the state of a commit, with the hook rules turned on.
type Decide = fn(&hook::Commit, &dyn Fn(&HookRule) -> bool) -> Answer;

/// What `nuc hook <name>` runs for a hook, with the arguments git hands it.
type Run = fn(&[&str]) -> Result<u8, String>;

/// Every hook this `nuc` knows, by the name git gives it, each with what it runs: the one list
/// the dispatch and the error for an unknown hook read.
const HOOKS: &[(&str, Run)] = &[
    ("pre-commit", pre_commit),
    ("pre-merge-commit", pre_merge_commit),
    ("pre-push", pre_push),
    ("reference-transaction", reference_transaction),
    ("merge-adr-index", merge_adr_index),
];

/// `nuc hook <name>`, run in the directory git runs the hook in.
pub(super) fn run(name: &str, args: &[&str]) -> Result<u8, String> {
    let Some(&(_, run)) = HOOKS.iter().find(|(known, _)| *known == name) else {
        return Err(format!(
            "no hook '{name}' is known to this nuc — a newer nuc may know it: {}",
            config::INSTALL
        ));
    };
    run(args)
}

/// `nuc hook pre-commit`, whose shim runs `nuc gate --changed` on 3 and the documentation check on
/// 4.
fn pre_commit(args: &[&str]) -> Result<u8, String> {
    commit_hook("pre-commit", args, hook::pre_commit)
}

/// `nuc hook pre-merge-commit`, whose shim runs the documentation check on 3.
fn pre_merge_commit(args: &[&str]) -> Result<u8, String> {
    commit_hook("pre-merge-commit", args, hook::pre_merge_commit)
}

/// A hook that takes no arguments and decides on the state of a commit.
fn commit_hook(name: &str, args: &[&str], decide: Decide) -> Result<u8, String> {
    if !args.is_empty() {
        return Err(format!("nuc hook {name} takes no arguments"));
    }
    let dir = here()?;
    same_git_dir(&dir)?;
    let root = work_tree(&dir)?;
    floor(root.as_deref())?;
    let on = turned_on(root.as_deref())?;
    let state = hook::Commit {
        branch: git::probe(&dir, &["symbolic-ref", "--short", "-q", "HEAD"])?
            .map(|branch| line(&branch).to_owned()),
        merging: git::probe(&dir, &["rev-parse", "-q", "--verify", "MERGE_HEAD"])?.is_some(),
        checks: has_checks(root.as_deref()),
    };
    carry_out(decide(&state, &is_on(&on)))
}

/// Whether the work tree at `root` has a `nuc.toml`, whose checks `nuc gate` runs by the list
/// `nuc` carries (API-pre-push-names-uncommitted-paths); a test of existence, which reads nothing
/// (Q-12). Without a work tree there is none.
fn has_checks(root: Option<&Path>) -> bool {
    root.is_some_and(|root| root.join("nuc.toml").is_file())
}

/// The directory git runs the hook in.
fn here() -> Result<PathBuf, String> {
    env::current_dir().map_err(|e| format!("the current directory is unreadable: {e}"))
}

/// A one-line answer of git without its line ending.
fn line(out: &str) -> &str {
    out.trim_end_matches(['\n', '\r'])
}

/// Whether a hook rule is among those turned on.
fn is_on<'a>(on: &'a [&HookRule]) -> impl Fn(&HookRule) -> bool + 'a {
    move |rule| on.iter().any(|on| on.id == rule.id)
}

/// The exit code of an answer, its findings printed on the standard output; not decided where a
/// finding's reason is not one its rule declares, whose key no list holds, or where a refusal
/// carries no finding, whose refusal no key would name (API-command-line-explains-clauses, Q-1).
fn carry_out(answer: Answer) -> Result<u8, String> {
    match answer {
        Answer::Pass => Ok(PASSED),
        Answer::Refuse(findings) => {
            if findings.is_empty() {
                return Err("a hook refuses with no finding — not decided".to_owned());
            }
            if let Some(why) = findings.iter().find_map(refusal_of) {
                return Err(why);
            }
            for finding in &findings {
                println!("{finding}");
            }
            Ok(FOUND)
        }
        Answer::RunCheck => Ok(RUN_CHECK),
        Answer::RunDocs => Ok(RUN_DOCS),
    }
}

/// Why a hook's finding cannot be printed: a rule ID no hook rule holds, or a reason its rule does
/// not declare.
fn refusal_of(finding: &crate::finding::Finding) -> Option<String> {
    match hook::find(finding.rule) {
        None => Some(format!(
            "{}: no hook rule holds this ID — not decided",
            finding.rule
        )),
        Some(rule) if !rule.reasons.contains(&finding.reason) => Some(format!(
            "{}: refuses with the reason '{}', which it does not declare — not decided",
            finding.rule, finding.reason
        )),
        Some(_) => None,
    }
}

/// The file in the git directory of the worktree that carries the tree `pre-push` decided to its
/// `--record` call, and the record of green trees in the common git directory, as the bash keeps
/// it.
const PENDING: &str = "checks-pending-tree";
const RECORD: &str = "checks-green-trees";

/// Whether the working tree at `root` is clean, as [`worktree`] reads it.
pub(super) fn clean(root: &Path) -> Result<bool, String> {
    Ok(worktree(root)? == hook::Worktree::Clean)
}

/// The working tree at `root`, told without running a command of the repository (Q-7,
/// SEC-repository-commands-neutralized-in-submodules). It is not decidable where the caller's
/// environment names a command git would run that nuc's does not see; where a submodule is checked
/// out, asked before any git looks into it, whose status would run its filters; where an active
/// filter's driver cannot be neutralized; or where a tracked path under an active filter is
/// stat-dirty or racily clean, which git would hash through the filter. Otherwise git's status
/// decides, every active filter neutralized and no submodule left out, so that a staged change of
/// a gitlink shows as the bash's git shows it: clean, or the paths it lists
/// (API-pre-push-names-uncommitted-paths).
pub(super) fn worktree(root: &Path) -> Result<hook::Worktree, String> {
    if let Some(why) = git::environment_driver(root)? {
        return Ok(hook::Worktree::Undecided(why));
    }
    if let Some(path) = git::checked_out_submodule(root)? {
        return Ok(hook::Worktree::Undecided(format!(
            "the submodule {} is checked out, whose status would run its own commands",
            String::from_utf8_lossy(&path)
        )));
    }
    let filters = match git::filters(root)? {
        Ok(filters) => filters,
        Err(why) => return Ok(hook::Worktree::Undecided(why)),
    };
    if let Some((path, how)) = git::dirty_filtered(root, &filters)? {
        let how = match how {
            git::Dirty::Changed => "stat-dirty",
            git::Dirty::Racy => "racily clean",
        };
        return Ok(hook::Worktree::Undecided(format!(
            "{} is {how} under an active filter, which git would run to read it",
            String::from_utf8_lossy(&path)
        )));
    }
    let mut args: Vec<&str> = filters
        .keys
        .iter()
        .flat_map(|key| ["-c", key.as_str()])
        .collect();
    args.extend(["status", "--porcelain"]);
    let status = git::run(root, &args)?;
    let paths: Vec<String> = status
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.get(3..).unwrap_or(line).to_owned())
        .collect();
    Ok(if paths.is_empty() {
        hook::Worktree::Clean
    } else {
        hook::Worktree::Dirty(paths)
    })
}

/// `nuc hook pre-push [<remote> [<url>]]`, with git's refs on the standard input, or
/// `nuc hook pre-push --record` after the checks passed.
fn pre_push(args: &[&str]) -> Result<u8, String> {
    let record = match args {
        ["--record"] => true,
        [] | [_] | [_, _] if !args.iter().any(|arg| arg.starts_with("--")) => false,
        _ => {
            return Err(
                "usage: nuc hook pre-push [<remote> [<url>]] | nuc hook pre-push --record"
                    .to_owned(),
            );
        }
    };
    let dir = here()?;
    same_git_dir(&dir)?;
    let git_path = |which: &str| {
        git::run(&dir, &["rev-parse", "--path-format=absolute", which])
            .map(|out| PathBuf::from(line(&out)))
    };
    let pending = git_path("--git-dir")?.join(PENDING);
    let green = git_path("--git-common-dir")?.join(RECORD);
    if record {
        return record_pending(&pending, &green);
    }
    let pushed = hook::pushed_refs(&read_stdin()?)?;
    let root = work_tree(&dir)?;
    floor(root.as_deref())?;
    let on = turned_on(root.as_deref())?;
    let worktree = match &root {
        Some(root) => worktree(root)?,
        None => hook::Worktree::None,
    };
    let tree = match &root {
        Some(_) => git::probe(&dir, &["rev-parse", "-q", "--verify", "HEAD^{tree}"])?
            .map(|tree| line(&tree).to_owned()),
        None => None,
    };
    let recorded = match &tree {
        Some(tree) => read_in_git_dir(&green)?.is_some_and(|text| hook::holds(&text, tree)),
        None => false,
    };
    // Without a work tree, `nuc.toml` turns on no rule that reads the fixups, so none is judged.
    let judged = match root.as_deref() {
        Some(_) => judged(&dir, &pushed, &is_on(&on))?,
        None => Vec::new(),
    };
    let state = hook::Push {
        refs: pushed,
        tree,
        recorded,
        worktree,
        checks: has_checks(root.as_deref()),
        judged,
    };
    let out = hook::pre_push(&state, &is_on(&on));
    for notice in &out.notices {
        eprintln!("{notice}");
    }
    if out.answer == Answer::RunCheck {
        // The tree decided now is the one `--record` records, whatever the checks do meanwhile, and
        // only for the run of the shim that wrote it; a tree that is not clean records none.
        match state
            .tree
            .as_ref()
            .filter(|_| state.worktree == hook::Worktree::Clean)
        {
            Some(tree) => fs::write(&pending, format!("{tree} {}\n", shim_run()))
                .map_err(|e| format!("{}: unwritable — {e} — not decided", pending.display()))?,
            None => remove(&pending)?,
        }
    }
    carry_out(out.answer)
}

/// The commits of each ref of the push bound for `main`, where [`hook::reads_fixups`] says so;
/// nothing is read otherwise, and the README never, since the rule needs no release
/// (API-hook-fixups-v0-14-2 §6): those the sent object reaches and `origin/main` does not, else
/// `main`, else all. Not decided where the sent object or the bound names no commit the repository
/// has, which `nuc` never fetches (SEC-git-transport-on-users-route), or where git cannot list the
/// commits.
fn judged(
    dir: &Path,
    pushed: &[hook::PushedRef],
    on: &dyn Fn(&HookRule) -> bool,
) -> Result<Vec<hook::Judged>, String> {
    if !hook::reads_fixups(pushed, on) {
        return Ok(Vec::new());
    }
    let mut bound = None;
    for (name, short) in hook::BOUNDS {
        if git::probe(dir, &["rev-parse", "-q", "--verify", name])?.is_some() {
            commit_of(dir, name, None)?;
            bound = Some((name, short));
            break;
        }
    }
    let mut judged = Vec::new();
    for pushed in pushed.iter().filter(|pushed| hook::bound_for_main(pushed)) {
        let object = pushed.local_object.as_deref().unwrap_or_default();
        commit_of(dir, object, Some(&pushed.remote_ref))?;
        let mut revisions = vec![object];
        if let Some((name, _)) = bound {
            revisions.extend(["--not", name]);
        }
        let commits = git::subjects(dir, &revisions).map_err(|e| {
            format!(
                "{}: git cannot list the commits it sends: {e} — not decided",
                pushed.remote_ref
            )
        })?;
        judged.push(hook::Judged {
            pushed: pushed.clone(),
            bound: bound.map(|(_, short)| short),
            commits,
        });
    }
    Ok(judged)
}

/// Not decided where `rev` names no commit the repository has, as `check-fixups.sh` refuses a
/// base or a head that names none: a sent tag is peeled to its commit, while a blob, a tree, or an
/// object the repository lacks names none. The message names the ref an object is sent to, where
/// it is one, before the object; a bound names itself.
fn commit_of(dir: &Path, rev: &str, sent_to: Option<&str>) -> Result<(), String> {
    let named = match sent_to {
        Some(remote_ref) => format!("{remote_ref}: {rev}"),
        None => rev.to_owned(),
    };
    let peeled = format!("{rev}^{{commit}}");
    match git::probe(dir, &["rev-parse", "-q", "--verify", &peeled]) {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(format!(
            "{named} names no commit the repository has, so hook/push-fixups cannot list its \
             commits — not decided"
        )),
        Err(e) => Err(format!("{named}: {e} — not decided")),
    }
}

/// The standard input git hands the hook, which reads no file. A ref name may hold bytes that are
/// no UTF-8, which git accepts; each stands for U+FFFD here, so that no such name refuses, and
/// `main`, `origin/main`, and the objects, all ASCII, read as they are.
fn read_stdin() -> Result<String, String> {
    let mut input = Vec::new();
    io::stdin()
        .read_to_end(&mut input)
        .map_err(|e| format!("the standard input of the hook is unreadable: {e} — not decided"))?;
    Ok(String::from_utf8_lossy(&input).into_owned())
}

/// `nuc hook reference-transaction <state>`, with the updates on the standard input: in the
/// `prepared` state, where a refusal aborts the transaction, a move of the local `main` only to a
/// commit `origin/main` has as the transaction leaves it; every other state passes.
fn reference_transaction(args: &[&str]) -> Result<u8, String> {
    let [state] = args else {
        return Err("usage: nuc hook reference-transaction <state>".to_owned());
    };
    if *state != "prepared" {
        return Ok(PASSED);
    }
    let updates = hook::ref_updates(&read_stdin()?)?;
    let dir = here()?;
    // Git runs a hook from the root of the work tree, or in the git directory of a bare
    // repository (githooks(5)), so `nuc.toml` is read there without asking git: this hook runs on
    // every update of a ref, and each git call costs a process (Q-5). Where git was pointed at a
    // work tree outside the directory it runs in, the check of the git directory below refuses.
    // A transaction that touches no main moves none, and needs no more of git: its pass depends
    // on no repository, so the git directory git hands the hook is checked only past it.
    if !updates
        .iter()
        .any(|update| update.reference == "refs/heads/main")
    {
        turned_on(Some(&dir))?;
        return Ok(PASSED);
    }
    same_git_dir(&dir)?;
    // Only a move of main is decided, so the floor refuses only there, before `nuc.toml` is read:
    // a transaction this hook passes on any tree stays passed, and `git fetch` keeps working on a
    // tree below the floor (API-floor-at-v0-19-0 §1).
    floor(work_tree(&dir)?.as_deref())?;
    let on = turned_on(Some(&dir))?;
    let refs = git::run(
        &dir,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/heads/main",
            "refs/remotes/origin/main",
        ],
    )?;
    let object = |name: &str| {
        refs.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
            .map(str::to_owned)
    };
    // Without origin/main, a repository that has no remote's main yet, nothing is decided.
    let Some(remote) = hook::remote_main(&updates, object("refs/remotes/origin/main")) else {
        return Ok(PASSED);
    };
    let current = object("refs/heads/main");
    let moves = hook::moves_of_main(&updates, current.as_deref());
    // A commit origin/main has: one it is or descends from. Where git cannot tell, it has none,
    // as the bash reads a failing merge-base.
    let has = |commit: &str| {
        git::probe(&dir, &["merge-base", "--is-ancestor", commit, &remote])
            .is_ok_and(|answer| answer.is_some())
    };
    carry_out(hook::reference_transaction(
        &moves,
        current.as_deref(),
        &has,
        &is_on(&on),
    ))
}

/// The run of the shim that calls `nuc hook pre-push` and then its `--record`, as the shim names
/// it in `NUC_HOOK_RUN`: two pushes from one worktree at once each record only their own tree.
fn shim_run() -> String {
    env::var("NUC_HOOK_RUN").unwrap_or_default()
}

/// `--record`: the pending tree moved into the record of green trees; nothing without one, and
/// not decided where another run's push replaced it meanwhile, whose checks are not these.
fn record_pending(pending: &Path, green: &Path) -> Result<u8, String> {
    let Some(text) = read_in_git_dir(pending)? else {
        return Ok(PASSED);
    };
    let entry = text.trim_end_matches(['\n', '\r']);
    let (tree, run_of) = entry.split_once(' ').unwrap_or((entry, ""));
    if run_of != shim_run() {
        return Err(format!(
            "{}: another push from this worktree decided its tree meanwhile, so this one is not \
             recorded — not decided",
            pending.display()
        ));
    }
    let existing = read_in_git_dir(green)?.unwrap_or_default();
    let next = green.with_extension(format!("{}", std::process::id()));
    if let Err(e) =
        fs::write(&next, hook::record(&existing, tree)).and_then(|()| fs::rename(&next, green))
    {
        let _ = fs::remove_file(&next);
        return Err(format!(
            "{}: unwritable — {e} — not decided",
            green.display()
        ));
    }
    remove(pending)?;
    Ok(PASSED)
}

/// The text of a file `nuc` keeps in the git directory git names, none where it is no file, as
/// the bash's `-f` finds it. It reads only the two files of the green-tree record, whose paths git
/// gives.
fn read_in_git_dir(path: &Path) -> Result<Option<String>, String> {
    // A test of existence, which reads nothing (Q-12).
    if !path.is_file() {
        return Ok(None);
    }
    match fs::read(path) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| format!("{}: unreadable — not UTF-8 — not decided", path.display())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!(
            "{}: unreadable — {e} — not decided",
            path.display()
        )),
    }
}

/// The file removed, where it exists.
fn remove(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(format!(
            "{}: cannot be removed — {e} — not decided",
            path.display()
        )),
        _ => Ok(()),
    }
}

/// Not decided where git hands the hook a git directory, as `git --git-dir` and a linked worktree
/// do, other than the one `nuc` finds from the directory it runs in: `nuc` takes the repository
/// never from the environment (SEC-git-transport-on-users-route), so it would decide on another
/// one, and a hook that cannot tell never passes (Q-1). The handed directory is only named to git,
/// to be spelled as git spells the one it finds.
fn same_git_dir(dir: &Path) -> Result<(), String> {
    let Some(handed) = env::var_os("GIT_DIR") else {
        return Ok(());
    };
    let handed = handed.into_string().map_err(|_| {
        "git hands the hook a git directory that is no UTF-8 — not decided".to_owned()
    })?;
    let spelled = |args: &[&str]| git::run(dir, args).map(|out| line(&out).to_owned());
    let found = spelled(&["rev-parse", "--absolute-git-dir"]);
    let named = spelled(&["--git-dir", &handed, "rev-parse", "--absolute-git-dir"]);
    match (found, named) {
        (Ok(found), Ok(named)) if found == named => Ok(()),
        (found, named) => Err(format!(
            "git hands the hook the git directory {}, and nuc finds {} from {} — nuc reads no \
             repository from the environment, so it cannot decide this one — not decided",
            named.unwrap_or(handed),
            found.unwrap_or_else(|_| "none".to_owned()),
            dir.display()
        )),
    }
}

/// Not decided where the floor refuses the work tree at `root`: its README names a release before
/// the floor, or the runner lies in it, whatever its README names. Every hook refuses as its
/// refusals do, fail closed, under the one key [`placement::HOOK_KEY`]
/// (API-floor-at-v0-19-0 §1). Without a work tree there is no tree to refuse. A README that
/// cannot be read is not decided (Q-12).
fn floor(root: Option<&Path>) -> Result<(), String> {
    let Some(root) = root else {
        return Ok(());
    };
    // A test of existence, which reads nothing (Q-12).
    let runner = root.join(CHECK_ALL).is_file();
    let readme = Tree::new(root.to_path_buf())?.read_checked(&root.join("README.md"))?;
    let placed = placement::of(readme.as_deref());
    match placement::refused(&placed, runner, placement::HOOK_KEY) {
        Some(refusal) => Err(refusal),
        None => Ok(()),
    }
}

/// The root of the work tree git runs the hook in, none where the repository has no work tree.
fn work_tree(dir: &Path) -> Result<Option<PathBuf>, String> {
    let inside = git::run(dir, &["rev-parse", "--is-inside-work-tree"])?;
    if inside.trim_end() != "true" {
        return Ok(None);
    }
    git::toplevel(dir).map(Some)
}

/// The hook rules turned on: without `nuc.toml`, every one that ports a bash hook; with it, those
/// its list names, after it is read as `nuc check` reads it, fail closed
/// (API-toml-minimum-rules-workflows §5).
fn turned_on(root: Option<&Path>) -> Result<Vec<&'static HookRule>, String> {
    let defaults = || hook::ALL.iter().filter(|rule| rule.ports_bash).collect();
    let Some(root) = root else {
        return Ok(defaults());
    };
    let tree = Tree::new(root.to_path_buf())?;
    let Some(text) = tree
        .read(&root.join("nuc.toml"))
        .map_err(config::unreadable)?
    else {
        return Ok(defaults());
    };
    config::turned_on(&text, running(), hook::ALL).map_err(|refusal| refusal.to_string())
}

/// `nuc hook merge-adr-index <base> <ours> <theirs> [<base label> <ours label> <theirs label>]`,
/// the merge driver of the ADR index, as `.gitattributes` names it: the union of both sides' lines,
/// one row per ADR, written into ours where its prose is the prose merged on its own and the sides
/// imply each such row, exit 0; else the usual conflict markers with git's labels, exit 1 (G-3).
fn merge_adr_index(args: &[&str]) -> Result<u8, String> {
    let (&[base, ours, theirs], labels) = (args.get(..3).unwrap_or_default(), args.get(3..)) else {
        return Err("usage: nuc hook merge-adr-index <base> <ours> <theirs> [<base label> <ours label> <theirs label>]".to_owned());
    };
    // Labels past the third are ignored, as the bash driver ignores them.
    let labels = labels.unwrap_or_default();
    let dir = here()?;
    // Git runs a merge driver at the root of the work tree; a nuc.toml it cannot hold refuses
    // here as in every hook (API-toml-minimum-rules-workflows).
    floor(Some(&dir))?;
    turned_on(Some(&dir))?;
    let scratch = scratch_dir(&dir)?;
    let merged = merge_sides(&dir, &scratch, [base, ours, theirs]);
    let _ = fs::remove_dir_all(&scratch);
    if let Some(union) = merged? {
        fs::write(ours, union).map_err(|e| format!("{ours}: unwritable — {e} — not decided"))?;
        return Ok(PASSED);
    }
    // An empty or missing label is the default, as the bash's ${5:-ours} reads it.
    let label = |i: usize, default: &'static str| {
        labels
            .get(i)
            .copied()
            .filter(|label| !label.is_empty())
            .unwrap_or(default)
    };
    let mut conflict = vec!["merge-file", "-q"];
    for name in [label(1, "ours"), label(0, "base"), label(2, "theirs")] {
        conflict.extend(["-L", name]);
    }
    conflict.extend([ours, base, theirs]);
    let (code, _) = git::status_and_output(&dir, &conflict)?;
    if !(0..=127).contains(&code) {
        return Err(format!(
            "git merge-file could not merge {ours} (exit {code}) — not decided"
        ));
    }
    Ok(FOUND)
}

/// A directory of the driver's own for the prose of the three sides, made fresh in the git
/// directory of the repository: nothing outside the repository is written (Q-8), and a directory
/// that already exists is never taken, so that no file in it is one someone else placed.
fn scratch_dir(dir: &Path) -> Result<PathBuf, String> {
    let git_dir = git::run(dir, &["rev-parse", "--absolute-git-dir"])?;
    let git_dir = Path::new(line(&git_dir));
    let pid = std::process::id();
    let mut last = String::new();
    for attempt in 0..16 {
        let scratch = git_dir.join(format!("nuc-merge-adr-index-{pid}-{attempt}"));
        match fs::create_dir(&scratch) {
            Ok(()) => return Ok(scratch),
            Err(e) => last = format!("{}: cannot be made — {e}", scratch.display()),
        }
    }
    Err(format!("{last} — not decided"))
}

/// The union of the three sides where it stands, as the bash driver decides it, with the rows of
/// each ADR it holds twice folded into one (API-index-driver-folds-rows); none where the
/// merge is a conflict. The prose of each side is written into `scratch` for git to merge.
fn merge_sides(
    dir: &Path,
    scratch: &Path,
    [base, ours, theirs]: [&str; 3],
) -> Result<Option<Vec<u8>>, String> {
    let mut prose_paths = Vec::new();
    let mut texts = Vec::new();
    for (side, path) in [("base", base), ("ours", ours), ("theirs", theirs)] {
        let text = read_merge_side(Path::new(path))?;
        let prose_path = scratch.join(side);
        fs::write(&prose_path, hook::prose(&text))
            .map_err(|e| format!("{}: unwritable — {e} — not decided", prose_path.display()))?;
        prose_paths.push(prose_path.display().to_string());
        texts.push(text);
    }
    let clean = |args: &[&str]| -> Result<Option<Vec<u8>>, String> {
        let (code, out) = git::status_and_output(dir, args)?;
        Ok((code == 0).then_some(out))
    };
    let prose_merged = clean(&[
        "merge-file",
        "-q",
        "-p",
        &prose_paths[1],
        &prose_paths[0],
        &prose_paths[2],
    ])?;
    let union = clean(&["merge-file", "-q", "-p", "--union", ours, base, theirs])?;
    let Some(union) = union.filter(|union| hook::takes_union(prose_merged.as_deref(), Some(union)))
    else {
        return Ok(None);
    };
    Ok(hook::fold_rows([&texts[0], &texts[1], &texts[2]], &union))
}

/// The bytes of one side of a merge, at the path git hands the driver, a file git wrote for it.
fn read_merge_side(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: unreadable — {e} — not decided", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finding::Finding;

    fn refusal(rule: &'static str, reason: &'static str) -> Finding {
        Finding {
            rule,
            reason,
            file: "refs/heads/main".to_owned(),
            line: None,
            message: "m".to_owned(),
        }
    }

    /// Verifies: ARCH-rules-hooks-plans-with-findings
    #[test]
    fn a_refusal_prints_only_with_a_reason_its_hook_rule_declares() {
        for rule in hook::ALL {
            for reason in rule.reasons {
                assert_eq!(refusal_of(&refusal(rule.id, reason)), None, "{}", rule.id);
            }
        }
        assert_eq!(
            refusal_of(&refusal("hook/commit-on-main", "branch")).as_deref(),
            Some(
                "hook/commit-on-main: refuses with the reason 'branch', which it does not \
                 declare — not decided"
            )
        );
        assert!(refusal_of(&refusal("hook/merge-checks", "main")).is_some());
        assert!(refusal_of(&refusal("hook/no-such-rule", "main")).is_some());
        assert!(
            carry_out(Answer::Refuse(vec![
                refusal("hook/commit-on-main", "main"),
                refusal("hook/commit-on-main", "branch"),
            ]))
            .is_err()
        );
        assert_eq!(
            carry_out(Answer::Refuse(Vec::new())),
            Err("a hook refuses with no finding — not decided".to_owned())
        );
    }
}
