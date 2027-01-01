//! `nuc upgrade <tag>`: the take-up of a template release, decided from three trees, the old
//! release's, the new release's, and the project's `HEAD`, as a plan the shell writes into the
//! working tree once no refusal stands (API-upgrade-leaves-clean-merges). Every
//! function here is pure; the shell reads the trees and the README, and carries out the plan.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::adr;
use crate::bash;
use crate::config::Version;
use crate::finding::Finding;
use crate::rules::{Carried, docs_base_blobs, docs_template_release};

pub mod action;
pub mod checks;
pub mod named;
pub mod sourced;
pub mod toml;

/// A rule of `nuc upgrade`: the ID and reasons of the judgments it lists, and what `nuc explain`
/// gives for it. `nuc.toml` turns none of them on or off.
#[derive(Debug)]
pub struct Rule {
    pub id: &'static str,
    pub reasons: &'static [&'static str],
    pub explain: &'static str,
    /// The clauses it decides, each `<ADR> §n`, or an ADR as a whole: what `nuc explain <ADR>
    /// [§n]` lists it under (API-command-line-explains-clauses §10).
    pub decides: &'static [&'static str],
}

/// A path of the template's own work, under `docs/plan/` or `docs/backlog/`, that the release
/// adds, changes, or deletes, where the project's entry differs from the new release's; `nuc
/// upgrade` never writes or deletes it.
pub const TEMPLATE: &str = "template";

/// A setup part that the release adds or changes, in a project without `TEMPLATE-SETUP.md`.
pub const SETUP: &str = "setup";

/// A path the plan would write or delete that a tree holds otherwise than as a file.
pub const LINK: &str = "link";

/// A path the plan would write where the working tree keeps a file or a directory of its own, or
/// a file above it.
pub const ADDED: &str = "added";

/// A mode the plan writes that the working tree cannot carry.
pub const MODE: &str = "mode";

/// A path both the template and the project changed.
pub const BOTH: &str = "both";

/// A path the template changed that the project lacks.
pub const DELETED: &str = "deleted";

/// A path or a check table of `nuc.toml` the template removes that the project changed.
pub const KEPT: &str = "kept";

/// A line of an own script that sources a file the plan keeps for it.
pub const SOURCED: &str = "sourced";

/// A file the plan keeps for an own script, which only check tables the plan leaves out named
/// (API-upgrade-leaves-clean-merges).
pub const UNLINTED: &str = "unlinted";

/// A declared check of `nuc.toml` dropped for its deleted program, or one on a deleted file that
/// the plan cannot edit.
pub const CHECK: &str = "check";

/// The judgments on a path of the tree.
pub const FILE: Rule = Rule {
    id: "upgrade/file",
    reasons: &[
        TEMPLATE, SETUP, ADDED, BOTH, DELETED, KEPT, SOURCED, UNLINTED, CHECK, LINK, MODE,
    ],
    explain: "nuc upgrade takes up a path of a template release only where the project left it as \
              its release had it, and writes regular files only; it never writes or deletes a \
              path of the template's own plan or backlog, under docs/plan/ or docs/backlog/, and \
              lists each such path the release adds, changes, or deletes, unless the project \
              holds it as the new release does; in a project without \
              TEMPLATE-SETUP.md it never writes or deletes a setup part, and lists each the \
              release adds or changes; it merges the rules of nuc.toml three ways, keeping the \
              project's own rules and leaving out those it turned off, and its minimum as one \
              value; it drops a check table the release drops where the project kept it as the \
              old release had it, lists one the project changed, and keeps the project's own \
              tables, at the end of a file written from the release's text; it keeps a file the \
              release deletes that an own script sources, and lists \
              each line that sources it, and the file where only check tables it leaves out of \
              nuc.toml named it (API-upgrade-leaves-clean-merges); it \
              writes the hooks' blob list with the hooks it writes; it drops from nuc.toml a \
              check whose program the release deletes and each deleted argument of another, and \
              lists a check it drops or cannot edit so; in a project without \
              TEMPLATE-SETUP.md it deletes docs/budget.txt at a take-up, writes none, and lists \
              it only where it is a link or a submodule there \
              (API-upgrade-leaves-clean-merges); it lists each other path for \
              the maintainer to take up by hand, and leaves its bytes as they are \
              (API-upgrade-leaves-clean-merges), naming for a file both sides \
              changed but README.md and nuc.toml the git merge-file command that merges it three \
              ways, the old release's as its base (API-upgrade-leaves-clean-merges). It lists no \
              such file, README.md among them but not nuc.toml, where that merge, run on the \
              blobs, is clean and leaves the file as the take-up leaves it, its release line \
              moved, and the release changed no mode the file lacks \
              (API-upgrade-leaves-clean-merges).",
    decides: &[],
};

/// A citation of a `NUC-` ADR the new release lacks.
pub const REMOVED: &str = "removed";

/// The citations a release that merges, splits, or removes a `NUC-` ADR leaves behind.
pub const CITATION: Rule = Rule {
    id: "upgrade/citation",
    reasons: &[REMOVED],
    explain: "a line of the project names a NUC- ADR the old release has and the new release no \
              longer has; nuc upgrade moves no citation, and the maintainer moves it by the map \
              in the release's notes (API-upgrade-leaves-clean-merges). A file the \
              hooks' blob list pins, of the new release or as the plan leaves it, \
              docs/adr/template.md, and a superseded or rejected ADR hold none, as docs/adr-refs \
              reads none of them.",
    decides: &[],
};

/// A take-up past a release whose notes were not read.
pub const SKIPPED: &str = "skipped";

/// The notes of the releases between the two a take-up skips.
pub const NOTES: Rule = Rule {
    id: "upgrade/notes",
    reasons: &[SKIPPED],
    explain: "the take-up skips releases between the two, whose notes may ask for more than files; \
              the maintainer reads each (API-upgrade-leaves-clean-merges).",
    decides: &[],
};

/// The lines of the project's runner across the cut, the release without
/// `scripts/check-all.sh`, which `nuc` 0.14.0 lists and this `nuc` never reports: it takes up no
/// release before v0.15.0 (API-upgrade-leaves-clean-merges). Its keys stay, as a key
/// stays once listed.
pub const RUNNER_RULE: Rule = Rule {
    id: "upgrade/runner",
    reasons: &["dropped", "unmoved"],
    explain: "This nuc takes up no release before v0.15.0, so it reports nothing under this \
              rule (API-upgrade-leaves-clean-merges). nuc 0.14.0 takes a project \
              across the cut, the release without scripts/check-all.sh, and lists the run lines \
              of its runner it cannot move into nuc.toml.",
    decides: &[],
};

/// A pin of the nuc Action below the minimum the take-up leaves.
pub const OLD: &str = "old";

/// The pins of the nuc Action in the workflows the plan leaves (API-upgrade-leaves-clean-merges).
pub const PIN: Rule = Rule {
    id: "upgrade/pin",
    reasons: &[OLD],
    explain: "a workflow directly under .github/workflows/ pins the nuc Action, \
              hivevm/nuc-tools@<ref> or hivevm/nuc-tools/<path>@<ref> with a comment # v<X.Y.Z>, at a version below the minimum \
              of the nuc.toml the take-up leaves; raise the pin to a release at or above it, its \
              commit and its comment (API-upgrade-leaves-clean-merges). A pin by a tag without \
              such a comment is not read, nor is a file outside that directory.",
    decides: &[],
};

/// A line that names a path the release deletes.
pub const NAMED: &str = "named";

/// The lines of the project that name a path the release deletes
/// (API-upgrade-leaves-clean-merges).
pub const PATH: Rule = Rule {
    id: "upgrade/path",
    reasons: &[NAMED],
    explain: "a line of a file that neither release holds names, from the root of the tree and \
              whole, a path the old release holds and the new one and the take-up's tree lack, a \
              moved path among them; nuc upgrade rewrites no mention, the maintainer does, and a \
              line of an accepted ADR, which changes only by a successor, may stay as history \
              (API-upgrade-leaves-clean-merges). The base, a file the hooks' blob list pins, a \
              superseded or rejected ADR, nuc.toml, and a file with a NUL byte or of no UTF-8 \
              are not read.",
    decides: &[],
};

/// Every rule of `nuc upgrade`.
pub const ALL: &[&Rule] = &[&FILE, &CITATION, &NOTES, &RUNNER_RULE, &PIN, &PATH];

/// The rule a refusal of `nuc upgrade` is keyed under, `[upgrade/run:<reason>]`.
pub const RUN: &str = "upgrade/run";

/// The reasons of a refusal, each a cause that keeps `nuc upgrade` from writing.
pub const RUN_REASONS: &[&str] = &[
    "usage", "main", "changed", "release", "old", "order", "ref", "version", "path", "write",
    "floor",
];

/// The earliest release a take-up starts from, the earliest `nuc` decides
/// (API-floor-at-v0-19-0 §1): a project before it takes it up with the `nuc` of
/// [`crate::placement::TAKES_UP`] first.
pub const EARLIEST: Version = crate::rules::EARLIEST;

/// The refusal of a project whose tree has the runner, `scripts/check-all.sh`, whatever its README
/// names: a runner is a release before the floor (API-floor-at-v0-19-0 §1).
pub fn runner_refused(runner: bool) -> Result<(), Refusal> {
    match crate::placement::below_floor(&crate::placement::Placed::Unreleased, runner) {
        Some(message) => Err(Refusal::new(crate::placement::FLOOR, message)),
        None => Ok(()),
    }
}

/// The rule of that ID, if `nuc upgrade` has it.
pub fn find(id: &str) -> Option<&'static Rule> {
    ALL.iter().copied().find(|rule| rule.id == id)
}

/// A refusal: nothing is written, and the run exits 2 with the key `[upgrade/run:<reason>]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub reason: &'static str,
    pub message: String,
}

impl Refusal {
    pub fn new(reason: &'static str, message: impl Into<String>) -> Self {
        debug_assert!(RUN_REASONS.contains(&reason), "{reason}");
        Self {
            reason,
            message: message.into(),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} — not decided [{RUN}:{}]", self.message, self.reason)
    }
}

/// The tag `vX.Y.Z` of a release.
pub fn tag(release: Version) -> String {
    format!("v{release}")
}

/// The release a tag `vX.Y.Z` names, each number without a leading zero, as
/// NUC-releases-are-semver-tags forms it; none for any other text.
pub fn parse_tag(text: &str) -> Option<Version> {
    let rest = docs_template_release::tag(text)?;
    rest.is_empty()
        .then(|| Version::parse(&text[1..]))
        .flatten()
}

/// The old release, the one the README's Template release line names, and the new one, the
/// argument; refused where the line names none, `unreleased`, or a fork, where the old release is
/// before [`EARLIEST`], and where the new one is no tag above the old.
pub fn releases(readme: &str, argument: &str) -> Result<(Version, Version), Refusal> {
    let old = match docs_template_release::carried(readme) {
        Some(Carried::Release(old)) if !docs_base_blobs::forked(readme) => old,
        Some(Carried::Release(old)) => {
            return Err(Refusal::new(
                "release",
                format!(
                    "README.md: the Template release line names {}, forked; a fork takes up a \
                     release by hand",
                    tag(old)
                ),
            ));
        }
        Some(Carried::Unreleased) => {
            return Err(Refusal::new(
                "release",
                "README.md: the Template release line names 'unreleased', no release to take up \
                 from",
            ));
        }
        None => {
            return Err(Refusal::new(
                "release",
                "README.md: no Template release line names a 'vX.Y.Z' tag to take up from",
            ));
        }
    };
    if old < EARLIEST {
        return Err(Refusal::new(
            "old",
            format!(
                "the project carries {}, before {}, the earliest nuc takes up from: nuc {} \
                 takes it up to {} first",
                tag(old),
                tag(EARLIEST),
                crate::placement::TAKES_UP,
                tag(EARLIEST)
            ),
        ));
    }
    let new = parse_tag(argument).ok_or_else(|| {
        Refusal::new(
            "usage",
            format!("'{argument}' is no release tag 'vX.Y.Z' to take up"),
        )
    })?;
    if new <= old {
        return Err(Refusal::new(
            "order",
            format!(
                "{} is not above {}, the release the project carries",
                tag(new),
                tag(old)
            ),
        ));
    }
    Ok((old, new))
}

/// What a tree holds at a path: a regular file, executable or not, a symbolic link, or a
/// submodule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Executable,
    Link,
    Submodule,
}

impl Kind {
    /// Whether the entry is a regular file, executable or not.
    pub fn regular(self) -> bool {
        matches!(self, Self::File | Self::Executable)
    }

    /// The kind a mode of `git ls-tree` names; none for a mode git writes for no entry of a tree
    /// it lists recursively.
    pub fn of_mode(mode: &str) -> Option<Self> {
        match mode {
            "100644" => Some(Self::File),
            "100755" => Some(Self::Executable),
            "120000" => Some(Self::Link),
            "160000" => Some(Self::Submodule),
            _ => None,
        }
    }
}

/// An entry of a tree: its kind and its object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: Kind,
    pub object: String,
}

/// A tree, every path it holds below its root, `/`-separated, with its entry.
pub type Tree = BTreeMap<String, Entry>;

/// What the plan does to a path: write the entry, a regular file, or delete the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Write(Entry),
    Delete,
}

/// A take-up: the changes to the working tree, by path, and the judgments it leaves to the
/// maintainer, each a finding.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Plan {
    pub changes: BTreeMap<String, Change>,
    pub judgments: Vec<Finding>,
}

/// Whether the path is part of the base a project never edits: `AGENTS.md`, `docs/adr/NUC.blobs`,
/// and each `docs/adr/NUC-*.md` (NUC-base-is-fixed §2).
pub fn is_base(path: &str) -> bool {
    path == "AGENTS.md"
        || path == "docs/adr/NUC.blobs"
        || path
            .strip_prefix("docs/adr/NUC-")
            .is_some_and(|rest| rest.ends_with(".md") && !rest.contains('/'))
}

/// Whether the path is the template's own work, its plan or its backlog, which a take-up never
/// writes or deletes (API-upgrade-leaves-clean-merges).
fn is_template_work(path: &str) -> bool {
    path.starts_with("docs/plan/") || path.starts_with("docs/backlog/")
}

/// The judgment `template` on a path of the template's own work that the release adds, changes,
/// or deletes, between the releases `from` and `to`.
fn template_work(
    path: &str,
    was: Option<&Entry>,
    now: Option<&Entry>,
    (from, to): (&str, &str),
) -> Finding {
    let diff = format!("git diff refs/template/{from} refs/template/{to} -- {path}");
    let (what, how) = match (was, now) {
        (None, _) => ("adds", format!("git show refs/template/{to}:{path}")),
        (_, None) => ("deletes", diff),
        _ => ("changes", diff),
    };
    judgment(
        path,
        TEMPLATE,
        format!(
            "{to} {what} it, the template's own plan or backlog, which nuc upgrade never writes \
             or deletes; take it up by hand if the project wants it: {how}"
        ),
    )
}

/// The file whose presence in the project's `HEAD` makes it take up the setup parts as every
/// other path (API-upgrade-leaves-clean-merges).
pub const TEMPLATE_SETUP: &str = crate::setup::SETUP_FILE;

/// The template's budget list, which a take-up deletes from a project without
/// `TEMPLATE-SETUP.md` (API-upgrade-leaves-clean-merges).
pub const BUDGET_LIST: &str = crate::budget::LIST;

/// Whether the path is a setup part: [`TEMPLATE_SETUP`], each path under the setup skill, its
/// pointer and each path under it, the adapter's setup script and its self-test, and the issue
/// form of a template finding, each as `nuc setup` names it (API-upgrade-leaves-clean-merges). The
/// setup tables of `nuc.toml` are parts too, which `upgrade::toml` decides.
pub fn is_setup_part(path: &str) -> bool {
    use crate::setup::{close::SKILL, github};
    let [skill, pointer] = SKILL;
    let under = |dir: &str| {
        path.strip_prefix(dir)
            .is_some_and(|rest| rest.starts_with('/'))
    };
    path == TEMPLATE_SETUP
        || under(skill)
        || path == pointer
        || under(pointer)
        || path == github::SCRIPT
        || path == github::SELF_TEST
        || path == github::FINDING_FORM
}

/// The judgment `setup` on a setup part that the release `to` adds or changes, in a project
/// without `TEMPLATE-SETUP.md`.
fn setup_part(path: &str, was: Option<&Entry>, (from, to): (&str, &str)) -> Finding {
    let (what, how) = match was {
        None => ("adds", format!("git show refs/template/{to}:{path}")),
        Some(_) => (
            "changes",
            format!("git diff refs/template/{from} refs/template/{to} -- {path}"),
        ),
    };
    judgment(
        path,
        SETUP,
        format!(
            "{to} {what} it, a setup part, which nuc upgrade never writes or deletes in a project \
             without {TEMPLATE_SETUP}; take it up by hand if the project wants it: {how}"
        ),
    )
}

/// The judgment `link` at the path, where a tree holds a symbolic link or a submodule.
fn linked_judgment(path: &str) -> Finding {
    judgment(
        path,
        LINK,
        "a symbolic link or a submodule in the old release, the new one, or the project; take \
         the path up by hand"
            .to_owned(),
    )
}

/// What the message of a judgment `both` on the path adds: the `git merge-file` command that
/// merges it three ways, the old release's as its base, with the git it needs and what its exit
/// means; nothing for `README.md` and `nuc.toml`, which the plan writes in part, and a merge from
/// `HEAD` would undo (API-upgrade-leaves-clean-merges).
fn merge_command(path: &str, (from, to): (&str, &str)) -> String {
    if path == "README.md" || path == checks::TOML {
        return String::new();
    }
    format!(
        "; or merge it three ways, {from} as its base, with git 2.43.0 or later: git merge-file -p \
         --object-id HEAD:{path} refs/template/{from}:{path} refs/template/{to}:{path} > {path}; \
         it exits with the count of conflicts, at most 127, each marked in the file, and 255 where \
         git fails"
    )
}

/// A judgment of `upgrade/file` at the path.
fn judgment(path: &str, reason: &'static str, message: String) -> Finding {
    Finding {
        rule: FILE.id,
        reason,
        file: path.to_owned(),
        line: None,
        message,
    }
}

/// The take-up from `old` to `new` of the project at `head`, the releases named for the messages.
/// A path of the template's own work is never written or deleted, and is a judgment where the two
/// releases differ and the project's entry differs from the new release's, before any other rule
/// and the links. In a project without `TEMPLATE-SETUP.md`, the budget list is deleted where the
/// project holds a regular file, and is a judgment where it holds a link or a submodule, whatever
/// the releases hold (API-upgrade-leaves-clean-merges). The base takes the new release's entry,
/// whatever the project holds, and a base path the new release lacks is deleted. Every other path
/// takes the new release's entry, or is deleted, where the project's entry equals the old
/// release's, a missing one equal to a missing one; where the template left it, or the project
/// holds the new release's entry already, nothing; and any other case is a judgment. A path the
/// plan would write or delete is a judgment instead where one of the trees holds a link or a
/// submodule there. Where the working tree carries no executable bit, as `carries_mode` says, a
/// file whose bit the plan changes is written, and its mode is a judgment.
pub fn plan(
    old: &Tree,
    new: &Tree,
    head: &Tree,
    releases: (Version, Version),
    carries_mode: bool,
) -> Plan {
    let mut plan = Plan::default();
    let (from, to) = (tag(releases.0), tag(releases.1));
    let paths: BTreeSet<&String> = old.keys().chain(new.keys()).chain(head.keys()).collect();
    let set_up = !head.contains_key(TEMPLATE_SETUP);
    for path in paths {
        let (was, now, have) = (old.get(path), new.get(path), head.get(path));
        if is_template_work(path) {
            if now != was && have != now {
                plan.judgments
                    .push(template_work(path, was, now, (&from, &to)));
            }
            continue;
        }
        // A setup part of a project set up already is never written or deleted; one the release
        // adds or changes is listed, one it deletes is not
        // (API-upgrade-leaves-clean-merges).
        if set_up && is_setup_part(path) {
            if now.is_some() && now != was {
                plan.judgments.push(setup_part(path, was, (&from, &to)));
            }
            continue;
        }
        // The budget list of a project set up already: deleted where the project holds a regular
        // file, nothing where it holds none, and a judgment where it holds a link or a submodule,
        // whatever the releases hold (API-upgrade-leaves-clean-merges). This decides before the
        // guard below.
        if set_up && path == BUDGET_LIST {
            match have {
                Some(entry) if entry.kind.regular() => {
                    plan.changes.insert(path.clone(), Change::Delete);
                }
                Some(_) => plan.judgments.push(linked_judgment(path)),
                None => {}
            }
            continue;
        }
        if now == have || (now == was && !is_base(path)) {
            continue;
        }
        let linked = [was, now, have]
            .into_iter()
            .flatten()
            .any(|entry| matches!(entry.kind, Kind::Link | Kind::Submodule));
        if linked {
            plan.judgments.push(linked_judgment(path));
            continue;
        }
        if !is_base(path) && have != was {
            let diff = format!("git diff refs/template/{from} refs/template/{to} -- {path}");
            let (reason, message) = match (was, now, have) {
                (Some(_), Some(_), Some(_)) => (
                    BOTH,
                    format!(
                        "{to} changed it since {from}, and so did the project; merge it by hand: {diff}{}",
                        merge_command(path, (&from, &to))
                    ),
                ),
                (Some(_), Some(_), None) => (
                    DELETED,
                    format!(
                        "{to} changed it since {from}, and the project has none; take it up or leave it out: {diff}"
                    ),
                ),
                (Some(_), None, _) => (
                    KEPT,
                    format!(
                        "{to} removes it, and the project changed it since {from}; delete it or keep it: {diff}"
                    ),
                ),
                (None, _, _) => (
                    ADDED,
                    format!(
                        "{to} adds it, and the project has a path of its own there; merge it by hand: git show refs/template/{to}:{path}"
                    ),
                ),
            };
            plan.judgments.push(judgment(path, reason, message));
            continue;
        }
        let change = match now {
            Some(entry) => Change::Write(entry.clone()),
            None => Change::Delete,
        };
        if let Change::Write(entry) = &change {
            let executable =
                |entry: Option<&Entry>| entry.is_some_and(|e| e.kind == Kind::Executable);
            if !carries_mode && executable(Some(entry)) != executable(have) {
                plan.judgments.push(judgment(
                    path,
                    MODE,
                    format!(
                        "written, but the working tree carries no executable bit; set it in the \
                         index with 'git update-index --chmod={}x {path}'",
                        if executable(Some(entry)) { '+' } else { '-' }
                    ),
                ));
            }
        }
        plan.changes.insert(path.clone(), change);
    }
    plan
}

/// Whether the file at `path` is an own script against the new release `new`: its path ends in
/// `.sh`, and the new release has no file there (API-upgrade-leaves-clean-merges).
fn own_script(path: &str, new: &Tree) -> bool {
    path.ends_with(".sh") && !new.contains_key(path)
}

/// The files `keep_sourced` may read, each by path with its object: the own scripts of the tree as
/// the plan leaves it, and each own script the plan deletes outside the base, which a line that
/// sources it may keep (API-upgrade-leaves-clean-merges).
pub fn sourced_inputs(plan: &Plan, head: &Tree, new: &Tree) -> BTreeMap<String, String> {
    let mut files = kept_files(plan, head);
    for (path, change) in &plan.changes {
        if *change == Change::Delete
            && !is_base(path)
            && let Some(entry) = head.get(path).filter(|entry| entry.kind.regular())
        {
            files.insert(path.clone(), entry.object.clone());
        }
    }
    files.retain(|path, _| own_script(path, new));
    files
}

/// Who deletes `target` in the message of a `sourced` judgment: the budget list is no file of a
/// release, so the take-up deletes it; any other file the release does.
fn deleted_by(target: &str, release: Version) -> String {
    if target == BUDGET_LIST {
        format!(
            "which nuc upgrade deletes at the take-up of {}",
            tag(release)
        )
    } else {
        format!("which {} deletes", tag(release))
    }
}

/// The deletions the plan drops where an own script sources the file, each line that sources it a
/// judgment `sourced` at its `file:line` (API-upgrade-leaves-clean-merges). `scripts`
/// are the files `sourced_inputs` names, by path with their bytes. A file kept so is in the tree as
/// the plan leaves it, so its own lines are read in turn, until no script is left to read. Each
/// line that sources a file the plan deleted is listed, kept by an earlier pass or not. A script
/// the plan judges for an earlier reason carries that reason alone, its lines still keep a file,
/// and that reason's message names each file they keep. The files kept so are returned.
pub fn keep_sourced<T: AsRef<[u8]>>(
    plan: &mut Plan,
    scripts: &BTreeMap<String, T>,
    new: &Tree,
    release: Version,
) -> BTreeSet<String> {
    let judged: BTreeSet<String> = plan
        .judgments
        .iter()
        .filter(|finding| finding.rule == FILE.id)
        .map(|finding| finding.file.clone())
        .collect();
    let deleted = |plan: &Plan| -> BTreeSet<String> {
        plan.changes
            .iter()
            .filter(|(path, change)| **change == Change::Delete && !is_base(path))
            .map(|(path, _)| path.clone())
            .collect()
    };
    // A line is listed where it sources a file the plan deleted before any was kept, so a file an
    // earlier pass kept still lists the line of a script read later.
    let planned = deleted(plan);
    let mut read = BTreeSet::new();
    let mut keeps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut all_kept = BTreeSet::new();
    loop {
        let deleted = deleted(plan);
        let mut kept = BTreeSet::new();
        for (path, text) in scripts {
            if !own_script(path, new) || deleted.contains(path) || !read.insert(path.clone()) {
                continue;
            }
            let mut seen = BTreeSet::new();
            for (n, command) in sourced::commands(text.as_ref()) {
                let Some(target) = sourced::sourced_path(path, &command) else {
                    continue;
                };
                // A line read joined and on its own is listed once.
                if !seen.insert((n, target.clone())) {
                    continue;
                }
                if !planned.contains(&target) {
                    continue;
                }
                if judged.contains(path) {
                    keeps
                        .entry(path.clone())
                        .or_default()
                        .insert(target.clone());
                } else {
                    plan.judgments.push(Finding {
                        rule: FILE.id,
                        reason: SOURCED,
                        file: path.clone(),
                        line: Some(n),
                        message: format!(
                            "sources {target}, {}; nuc upgrade keeps it: keep it as the project's \
                             own, or change the script",
                            deleted_by(&target, release)
                        ),
                    });
                }
                kept.insert(target);
            }
        }
        if kept.is_empty() {
            break;
        }
        for path in kept {
            plan.changes.remove(&path);
            all_kept.insert(path);
        }
    }
    // The earlier reason's message names each file the script's lines keep.
    for finding in &mut plan.judgments {
        let Some(files) = keeps.get(&finding.file) else {
            continue;
        };
        if finding.rule != FILE.id || finding.reason == SOURCED {
            continue;
        }
        let files = files
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        let with = format!(
            "delete it or keep it, and with it {files}, which it sources and nuc upgrade keeps:"
        );
        finding.message = match finding.message.split_once("delete it or keep it:") {
            Some((head, tail)) => format!("{head}{with}{tail}"),
            None => format!(
                "{}; it sources {files}, which nuc upgrade keeps",
                finding.message
            ),
        };
    }
    all_kept
}

/// The judgment that the take-up skips releases: none where the new release is the one after the
/// old, `vX.Y.(Z+1)`, `vX.(Y+1).0`, or `v(X+1).0.0`.
pub fn skipped(old: Version, new: Version) -> Option<Finding> {
    let Version(x, y, z) = old;
    let next = [
        z.checked_add(1).map(|z| Version(x, y, z)),
        y.checked_add(1).map(|y| Version(x, y, 0)),
        x.checked_add(1).map(|x| Version(x, 0, 0)),
    ];
    (!next.contains(&Some(new))).then(|| Finding {
        rule: NOTES.id,
        reason: SKIPPED,
        file: "README.md".to_owned(),
        line: None,
        message: format!(
            "the take-up from {} to {} skips the releases between them, whose notes were not \
             read; read each",
            tag(old),
            tag(new)
        ),
    })
}

/// The files outside the base in the tree as the plan leaves it, each with its object: the new
/// release's where the plan writes the path, the project's where it keeps it.
pub fn kept_files(plan: &Plan, head: &Tree) -> BTreeMap<String, String> {
    let regular = |entry: &Entry| matches!(entry.kind, Kind::File | Kind::Executable);
    let mut files: BTreeMap<String, String> = head
        .iter()
        .filter(|(path, entry)| !plan.changes.contains_key(*path) && regular(entry))
        .map(|(path, entry)| (path.clone(), entry.object.clone()))
        .collect();
    for (path, change) in &plan.changes {
        if let Change::Write(entry) = change {
            files.insert(path.clone(), entry.object.clone());
        }
    }
    files.retain(|path, _| !is_base(path));
    files
}

/// The `NUC-` identifiers the tree's base holds, each a file `docs/adr/NUC-<slug>.md`.
pub fn base_identifiers(tree: &Tree) -> BTreeSet<String> {
    tree.keys()
        .filter_map(|path| path.strip_prefix("docs/adr/"))
        .filter(|name| name.starts_with("NUC-"))
        .filter_map(|name| name.strip_suffix(".md"))
        .map(str::to_owned)
        .collect()
}

/// Each line of the files, by path with their bytes, that names a `NUC-` identifier the old
/// release holds, `held`, and the new one lacks, `known`
/// (API-upgrade-leaves-clean-merges),
/// read as the rule `docs/adr-refs` reads a reference: a code span of a Markdown file is none. A
/// file that holds a NUL byte or is no UTF-8 is read as no text. Nor is a file the files' blob list
/// of the hooks pins, the record's template, or a superseded or rejected ADR: `docs/adr-refs` reads
/// none of them, since a pinned file is no text file of the tree. A `linguist-generated` file is
/// read, since `docs/adr-refs` reports an unmatched identifier there.
pub fn citations<T: AsRef<[u8]>>(
    files: &BTreeMap<String, T>,
    held: &BTreeSet<String>,
    known: &BTreeSet<String>,
    new: Version,
) -> Vec<Finding> {
    let categories = ["NUC".to_owned()];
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
    unread.insert("docs/adr/template.md".to_owned());
    let mut found = Vec::new();
    for (path, text) in files {
        let text = text.as_ref();
        if unread.contains(path) || text.contains(&0) || std::str::from_utf8(text).is_err() {
            continue;
        }
        for (n, raw) in bash::awk_lines(text).into_iter().enumerate() {
            let line = if path.ends_with(".md") {
                adr::code_spans_out(raw)
            } else {
                raw.to_vec()
            };
            let named: BTreeSet<String> = adr::named_references(&line, &categories)
                .into_iter()
                .map(|reference| String::from_utf8_lossy(reference).into_owned())
                .filter(|reference| held.contains(reference) && !known.contains(reference))
                .collect();
            for reference in named {
                found.push(Finding {
                    rule: CITATION.id,
                    reason: REMOVED,
                    file: path.clone(),
                    line: Some(n + 1),
                    message: format!(
                        "names {reference}, which {} lacks; move the citation by the map in its \
                         notes",
                        tag(new)
                    ),
                });
            }
        }
    }
    found
}

/// The hooks' blob list, `.githooks/nuc.blobs`, written where the plan writes a hook the new
/// release's list names (API-upgrade-leaves-clean-merges): by the writer of
/// `nuc blobs`, from the new release's list, each hook line with the blob of that hook as the plan
/// leaves it. It holds where each hook that list names takes or has the new release's entry,
/// whatever the project's list holds, which is then no judgment; the bytes are given where they
/// differ from the new release's list. Where a hook stays a judgment, or the list is a link,
/// nothing changes.
pub fn pinned_hooks_written(
    plan: &mut Plan,
    head: &Tree,
    now: &Tree,
    list: Option<&[u8]>,
) -> Option<Vec<u8>> {
    let pin = crate::pin::LIST;
    let entry = now.get(pin).filter(|entry| entry.kind.regular())?;
    let list = list?;
    let hooks = crate::blobs::hooks_named(list).ok()?;
    let path = |hook: &String| format!(".githooks/{hook}");
    let judged = |plan: &Plan, path: &str| plan.judgments.iter().any(|j| j.file == path);
    let writes = hooks
        .iter()
        .any(|hook| matches!(plan.changes.get(&path(hook)), Some(Change::Write(_))));
    if !writes
        || [LINK, TEMPLATE].iter().any(|reason| {
            plan.judgments
                .iter()
                .any(|j| j.file == pin && j.reason == *reason)
        })
    {
        return None;
    }
    let mut blobs = BTreeMap::new();
    for hook in &hooks {
        let at = path(hook);
        let new = now.get(&at).filter(|entry| entry.kind.regular())?;
        let left = match plan.changes.get(&at) {
            Some(change) => *change == Change::Write(new.clone()),
            None => head.get(&at) == Some(new),
        };
        if !left || judged(plan, &at) {
            return None;
        }
        blobs.insert(hook.clone(), new.object.clone());
    }
    let bytes = crate::blobs::hooks_list(list, &blobs).ok()?;
    if head.get(pin) == Some(entry) && bytes == list {
        return None;
    }
    plan.judgments
        .retain(|j| !(j.rule == FILE.id && j.file == pin));
    plan.changes
        .insert(pin.to_owned(), Change::Write(entry.clone()));
    (bytes != list).then_some(bytes)
}

/// The judgment on the hooks' blob list, `.githooks/nuc.blobs`, where the plan leaves the list
/// alone, says which hooks the old release's list or the new one's pins the plan writes or
/// deletes, whose lines the list must take up too, or `hooks/pin` fails; its key stays.
pub fn pinned_hooks_judged(plan: &mut Plan, pins: [Option<&[u8]>; 2]) {
    if plan.changes.contains_key(crate::pin::LIST) {
        return;
    }
    let pinned: BTreeSet<String> = pins
        .into_iter()
        .flatten()
        .flat_map(crate::pin::pinned_files)
        .collect();
    let changed: Vec<(&String, &Change)> = plan
        .changes
        .iter()
        .filter(|(path, _)| pinned.contains(*path))
        .collect();
    if changed.is_empty() {
        return;
    }
    let writes = changed.iter().any(|(_, c)| matches!(c, Change::Write(_)));
    let deletes = changed.iter().any(|(_, c)| matches!(c, Change::Delete));
    let verb = match (writes, deletes) {
        (true, true) => "writes or deletes",
        (true, false) => "writes",
        _ => "deletes",
    };
    let hooks: Vec<&str> = changed.iter().map(|(path, _)| path.as_str()).collect();
    let sentence = format!(
        "; the plan {verb} the hooks it pins ({}), so take up their lines too, or hooks/pin fails",
        hooks.join(", ")
    );
    for judgment in &mut plan.judgments {
        if judgment.rule == FILE.id && judgment.file == crate::pin::LIST {
            judgment.message.push_str(&sentence);
        }
    }
}

/// What the working tree holds at a path, read without following a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    Nothing,
    Regular,
    Dir,
    Link,
    /// Anything else, such as a device or a socket.
    Other,
}

/// What `settle` knows of the working tree: what it holds at each path `asked` names; each entry
/// below a directory at a path the plan writes, read without following a link; and whether its
/// file system ignores case, as `core.ignoreCase` says.
#[derive(Debug, Default, Clone)]
pub struct WorkTree {
    pub found: BTreeMap<String, Found>,
    pub below: BTreeMap<String, Found>,
    pub ignores_case: bool,
}

/// The paths of the working tree `settle` needs: each path the plan writes or deletes, and each
/// directory above it.
pub fn asked(plan: &Plan) -> BTreeSet<String> {
    plan.changes
        .keys()
        .flat_map(|path| {
            path.match_indices('/')
                .map(move |(at, _)| path[..at].to_owned())
                .chain(std::iter::once(path.clone()))
        })
        .collect()
}

/// Refused where a path of the plan is one `nuc upgrade` writes on no platform, or differs only in
/// letter case from another it writes or one `HEAD` keeps: nothing is written.
pub fn refuse_paths(plan: &Plan, head: &Tree) -> Result<(), Refusal> {
    for path in plan.changes.keys() {
        if let Some(why) = refused_path(path) {
            return Err(Refusal::new("path", format!("{path}: {why}")));
        }
    }
    let writes: Vec<&str> = plan
        .changes
        .iter()
        .filter(|(_, change)| matches!(change, Change::Write(_)))
        .map(|(path, _)| path.as_str())
        .collect();
    let kept: Vec<&str> = head
        .keys()
        .filter(|path| plan.changes.get(*path) != Some(&Change::Delete))
        .map(String::as_str)
        .collect();
    if let Some((path, other)) = case_collision(&writes, &kept) {
        return Err(Refusal::new(
            "path",
            format!(
                "{path}: differs only in letter case from {other}, which a file system that \
                 ignores case reads as one"
            ),
        ));
    }
    Ok(())
}

/// Whether the plan's deletions leave the directory at `path` empty, as `below` lists what it
/// holds: it holds a file the plan deletes, every other entry below it is one too, and each
/// directory below holds one, so that removing each directory a deletion leaves empty removes it.
fn emptied(plan: &Plan, below: &BTreeMap<String, Found>, path: &str) -> bool {
    let deleted_below = |dir: &str| {
        let prefix = format!("{dir}/");
        plan.changes
            .iter()
            .any(|(other, change)| *change == Change::Delete && other.starts_with(&prefix))
    };
    let prefix = format!("{path}/");
    deleted_below(path)
        && below
            .iter()
            .filter(|(entry, _)| entry.starts_with(&prefix))
            .all(|(entry, kind)| match kind {
                Found::Dir => deleted_below(entry),
                _ => plan.changes.get(entry) == Some(&Change::Delete),
            })
}

/// The plan settled against the working tree, as `found` reads each path `asked` names: refused
/// where a directory above a path is a symbolic link or no file and no directory, since a write
/// there would leave the tree (Q-8). A write the working tree has a path of its own at, a file or
/// a directory the plan's deletions do not empty, or a file above that the plan does not delete,
/// becomes a judgment.
pub fn settle(plan: &mut Plan, head: &Tree, work: &WorkTree) -> Result<(), Refusal> {
    let WorkTree {
        found,
        below,
        ignores_case,
    } = work;
    let ignores_case = *ignores_case;
    let at = |path: &str| found.get(path).copied().unwrap_or(Found::Nothing);
    // A path the plan deletes that the working tree lacks, as under a sparse checkout, needs no
    // deletion.
    plan.changes
        .retain(|path, change| *change != Change::Delete || at(path) != Found::Nothing);
    let emptied = |path: &str| emptied(plan, below, path);
    // A file a file system that ignores case finds at a path the plan writes, where the plan
    // deletes the path of the same letters in another case: the release renamed it by case.
    let renamed = |path: &str| {
        ignores_case
            && plan.changes.iter().any(|(other, change)| {
                *change == Change::Delete
                    && other != path
                    && other.to_lowercase() == path.to_lowercase()
            })
    };
    let mut taken = Vec::new();
    for (path, change) in &plan.changes {
        let mut file_above = None;
        for (end, _) in path.match_indices('/') {
            let dir = &path[..end];
            match at(dir) {
                Found::Link | Found::Other => {
                    return Err(Refusal::new(
                        "path",
                        format!(
                            "{path}: {dir} in the working tree is a symbolic link or no directory, \
                             through which a write would leave the tree"
                        ),
                    ));
                }
                Found::Regular if plan.changes.get(dir) != Some(&Change::Delete) => {
                    file_above.get_or_insert(dir);
                }
                _ => {}
            }
        }
        let tracked_file = head
            .get(path)
            .is_some_and(|entry| matches!(entry.kind, Kind::File | Kind::Executable));
        let own = match change {
            Change::Write(_) => match at(path) {
                Found::Nothing => None,
                Found::Regular if tracked_file || renamed(path) => None,
                Found::Regular => Some("a file of the working tree's own".to_owned()),
                Found::Dir if emptied(path) => None,
                Found::Dir => Some("a directory of the working tree".to_owned()),
                Found::Link | Found::Other => {
                    Some("a symbolic link or no file of the working tree".to_owned())
                }
            },
            Change::Delete => match at(path) {
                Found::Regular | Found::Nothing => None,
                _ => {
                    return Err(Refusal::new(
                        "path",
                        format!("{path}: the working tree keeps no file there to delete"),
                    ));
                }
            },
        };
        let own = own.or_else(|| file_above.map(|dir| format!("the file {dir} above it")));
        if let Some(own) = own {
            taken.push((path.clone(), own));
        }
    }
    for (path, own) in taken {
        plan.changes.remove(&path);
        plan.judgments
            .retain(|judgment| judgment.file != path || judgment.reason != MODE);
        plan.judgments.push(Finding {
            rule: FILE.id,
            reason: ADDED,
            file: path,
            line: None,
            message: format!(
                "the new release writes this path, and the working tree keeps {own}; take it up by \
                 hand"
            ),
        });
    }
    plan.judgments.sort_by(|a, b| a.file.cmp(&b.file));
    Ok(())
}

/// The code points HFS+ ignores in a name, as git's `is_hfs_dotgit` skips them.
fn hfs_ignored(c: char) -> bool {
    matches!(
        c,
        '\u{200c}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{206a}'..='\u{206f}' | '\u{feff}'
    )
}

/// Whether a component of a path names the git directory to some file system: `.git` in any
/// case, `.git` with the code points HFS+ ignores, and the names NTFS reads as `.git`, its short
/// name `git~1` and either followed by dots and spaces or by a stream after a colon, as git's
/// `verify_path` refuses them with `core.protectHFS` and `core.protectNTFS` on.
fn names_git_dir(component: &str) -> bool {
    let hfs: String = component.chars().filter(|&c| !hfs_ignored(c)).collect();
    if hfs.eq_ignore_ascii_case(".git") {
        return true;
    }
    let lower = component.to_ascii_lowercase();
    [".git", "git~1"].iter().any(|name| {
        lower.strip_prefix(name).is_some_and(|rest| {
            let rest = rest.trim_start_matches(['.', ' ']);
            rest.is_empty() || rest.starts_with(':')
        })
    })
}

/// Why `nuc upgrade` refuses to write or delete the path, whatever the platform: none where it may.
/// Refused are an absolute path, a colon, which names a drive or a stream, a backslash, an empty,
/// `.`, or `..` component, and a component that names the git directory to some file system.
pub fn refused_path(path: &str) -> Option<&'static str> {
    if path.starts_with('/') {
        return Some("an absolute path");
    }
    if path.contains('\\') {
        return Some("a backslash, which Windows reads as a separator");
    }
    if path.contains(':') {
        return Some("a colon, which Windows reads as a drive or a stream of a file");
    }
    for component in path.split('/') {
        if component.is_empty() || component == "." || component == ".." {
            return Some("an empty, '.', or '..' component");
        }
        if names_git_dir(component) {
            return Some("a component a file system reads as '.git'");
        }
    }
    None
}

/// The first two paths, one the plan writes, that a file system which ignores case reads as one:
/// a path or a directory above it that differs only in letter case from another the plan writes or
/// one the working tree keeps.
pub fn case_collision<'a>(writes: &[&'a str], kept: &[&'a str]) -> Option<(&'a str, &'a str)> {
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    let prefixes = |path: &'a str| {
        path.match_indices('/')
            .map(move |(at, _)| &path[..at])
            .chain(std::iter::once(path))
    };
    for path in kept.iter().copied().flat_map(prefixes) {
        seen.entry(path.to_lowercase()).or_insert(path);
    }
    for path in writes.iter().copied().flat_map(prefixes) {
        match seen.get(&path.to_lowercase()) {
            Some(&other) if other != path => return Some((path, other)),
            Some(_) => {}
            None => {
                seen.insert(path.to_lowercase(), path);
            }
        }
    }
    None
}

/// The README with the old tag in its first Template release line replaced by the new one, and
/// no other byte changed; the README as it is where that line names the new tag already, and none
/// where it names neither or is no UTF-8. The line and the tag's place on it are the ones
/// `docs_template_release::release_at` reads, the reading `releases` takes the old release from.
pub fn move_release_line(readme: &[u8], old: Version, new: Version) -> Option<Vec<u8>> {
    let (carried, at) = docs_template_release::release_at(readme)?;
    if carried == Carried::Release(new) {
        return Some(readme.to_vec());
    }
    if carried != Carried::Release(old) {
        return None;
    }
    let mut moved = readme[..at.start].to_vec();
    moved.extend_from_slice(tag(new).as_bytes());
    moved.extend_from_slice(&readme[at.end..]);
    Some(moved)
}

/// The README a take-up writes in place of the one the plan leaves, its release line moved: in the
/// new release's bytes where the plan writes `README.md`, in the project's otherwise; none where
/// the line names the new release already. Refused with `release` where the plan deletes
/// `README.md`, and where its first release line, read as UTF-8, names neither release. `blobs`
/// holds the object of every path the plan writes, as the shell reads them before.
pub fn readme(
    plan: &Plan,
    project: &[u8],
    blobs: &BTreeMap<String, Vec<u8>>,
    (old, new): (Version, Version),
) -> Result<Option<Vec<u8>>, Refusal> {
    let readme = match plan.changes.get("README.md") {
        None => project,
        Some(Change::Write(entry)) => blobs[&entry.object].as_slice(),
        Some(Change::Delete) => {
            return Err(Refusal::new(
                "release",
                format!(
                    "README.md: {} removes it, and with it the release line",
                    tag(new)
                ),
            ));
        }
    };
    let moved = move_release_line(readme, old, new).ok_or_else(|| {
        Refusal::new(
            "release",
            format!(
                "README.md: the Template release line, read as UTF-8, names neither {} nor {}",
                tag(old),
                tag(new)
            ),
        )
    })?;
    Ok((readme != moved).then_some(moved))
}

/// A judgment `both` whose three-way merge decides whether it is listed: its path and the
/// objects of `HEAD`, the old release, and the new release, in the order `git merge-file` takes
/// them, the old release's as its base (API-upgrade-leaves-clean-merges).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merge {
    pub path: String,
    pub objects: [String; 3],
}

/// Each judgment `both` of the plan on a path, without a line, where `HEAD`, the old release, and
/// the new release each hold a regular file; never one on `nuc.toml`, which the plan writes with
/// the merged `rules` and `minimum`, nor one where the new release changed a mode the project's
/// file lacks, which the merge does not see (API-upgrade-leaves-clean-merges).
pub fn merges(plan: &Plan, [was, now, head]: [&Tree; 3]) -> Vec<Merge> {
    plan.judgments
        .iter()
        .filter(|j| both_on_path(j))
        .filter(|j| j.file != checks::TOML)
        .filter(|j| {
            let kind = |tree: &Tree| tree.get(&j.file).map(|entry| entry.kind);
            kind(now) == kind(was) || kind(now) == kind(head)
        })
        .filter_map(|j| {
            let object = |tree: &Tree| {
                tree.get(&j.file)
                    .filter(|entry| entry.kind.regular())
                    .map(|entry| entry.object.clone())
            };
            Some(Merge {
                path: j.file.clone(),
                objects: [object(head)?, object(was)?, object(now)?],
            })
        })
        .collect()
}

/// The judgment `both` on `path` left out of the plan where git exited 0 with `merged`, equal byte
/// for byte to `left`, the file as the plan leaves it: a clean merge that changes nothing in it. A
/// conflict, another exit, and another output keep it (API-upgrade-leaves-clean-merges).
pub fn leave_clean(plan: &mut Plan, path: &str, (code, merged): (i32, &[u8]), left: &[u8]) {
    if code == 0 && merged == left {
        plan.judgments
            .retain(|j| !(both_on_path(j) && j.file == path));
    }
}

/// Whether the finding is a judgment `both` on a path, without a line.
fn both_on_path(judgment: &Finding) -> bool {
    judgment.rule == FILE.id && judgment.reason == BOTH && judgment.line.is_none()
}

/// What the summary of a take-up counts.
#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    /// The paths written, the README among them where only its release line moved.
    pub written: usize,
    pub deleted: usize,
    /// The paths listed, several findings at one path counted once.
    pub listed: usize,
}

/// The summary of the plan once written, with `spliced` the paths written after it: the README
/// `readme` returned, and `nuc.toml` with the checks of the runner across the cut.
pub fn summary(plan: &Plan, spliced: &[&str]) -> Summary {
    let (written, deleted) = plan
        .changes
        .values()
        .fold((0, 0), |(w, d), change| match change {
            Change::Write(_) => (w + 1, d),
            Change::Delete => (w, d + 1),
        });
    Summary {
        written: written
            + spliced
                .iter()
                .filter(|path| !plan.changes.contains_key(**path))
                .count(),
        deleted,
        listed: plan
            .judgments
            .iter()
            .map(|judgment| judgment.file.as_str())
            .collect::<BTreeSet<_>>()
            .len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cat_id;

    /// The hooks' list is written where the plan writes a hook it names and each hook it names is
    /// the new release's, its judgment dropped and the bytes given where its blobs are stale; it is
    /// left where a hook stays a judgment, where the list is a link, and where the project's list
    /// is already the one to write.
    /// Verifies: API-upgrade-leaves-clean-merges
    #[test]
    fn the_hooks_list_is_written_only_where_each_hook_it_names_is_the_releases() {
        let file = |object: &str| Entry {
            kind: Kind::File,
            object: object.to_owned(),
        };
        let pin = crate::pin::LIST;
        let (one, two) = ("1".repeat(40), "2".repeat(40));
        let list = format!(
            "release v0.16.0\n{} pre-push\n{} pre-commit\n",
            "0".repeat(40),
            "0".repeat(40)
        );
        let now: Tree = [
            (pin.to_owned(), file("list")),
            (".githooks/pre-push".to_owned(), file(&one)),
            (".githooks/pre-commit".to_owned(), file(&two)),
        ]
        .into();
        let mut head = now.clone();
        head.insert(".githooks/pre-push".to_owned(), file("old"));
        head.insert(pin.to_owned(), file("own"));
        let plan_of = |judged: &[(&str, &'static str)]| {
            let mut plan = Plan::default();
            plan.changes
                .insert(".githooks/pre-push".to_owned(), Change::Write(file(&one)));
            for (path, reason) in judged {
                plan.judgments.push(judgment(path, reason, String::new()));
            }
            plan
        };
        let mut plan = plan_of(&[(pin, BOTH)]);
        let bytes = pinned_hooks_written(&mut plan, &head, &now, Some(list.as_bytes()));
        assert_eq!(
            bytes.as_deref(),
            Some(format!("release v0.16.0\n{one} pre-push\n{two} pre-commit\n").as_bytes())
        );
        assert_eq!(plan.changes.get(pin), Some(&Change::Write(file("list"))));
        assert!(plan.judgments.is_empty());
        // A hook the project changed stays a judgment, and so does the list.
        let mut changed = head.clone();
        changed.insert(".githooks/pre-commit".to_owned(), file("mine"));
        let mut plan = plan_of(&[(pin, BOTH), (".githooks/pre-commit", BOTH)]);
        assert_eq!(
            pinned_hooks_written(&mut plan, &changed, &now, Some(list.as_bytes())),
            None
        );
        assert_eq!((plan.changes.len(), plan.judgments.len()), (1, 2));
        // A list that is a link is left to its judgment.
        let mut plan = plan_of(&[(pin, LINK)]);
        assert_eq!(
            pinned_hooks_written(&mut plan, &head, &now, Some(list.as_bytes())),
            None
        );
        assert!(!plan.changes.contains_key(pin));
        // The project's list is already the new release's, and right.
        let right = format!("release v0.16.0\n{one} pre-push\n{two} pre-commit\n");
        let mut kept = head.clone();
        kept.insert(pin.to_owned(), file("list"));
        let mut plan = plan_of(&[]);
        assert_eq!(
            pinned_hooks_written(&mut plan, &kept, &now, Some(right.as_bytes())),
            None
        );
        assert!(!plan.changes.contains_key(pin));
    }

    fn file(object: &str) -> Entry {
        Entry {
            kind: Kind::File,
            object: object.to_owned(),
        }
    }

    const R: (Version, Version) = (Version(0, 9, 0), Version(0, 10, 0));

    fn work(found: BTreeMap<String, Found>, ignores_case: bool) -> WorkTree {
        WorkTree {
            found,
            below: BTreeMap::new(),
            ignores_case,
        }
    }

    fn tree(entries: &[(&str, Entry)]) -> Tree {
        entries
            .iter()
            .map(|(path, entry)| ((*path).to_owned(), entry.clone()))
            .collect()
    }

    const README: &str = "# P\n\n- **Template release:** v0.19.0 — the release of NUC.\n";

    /// Verifies: API-upgrade-leaves-clean-merges
    #[test]
    fn the_template_s_own_work_the_project_holds_as_the_release_does_is_no_judgment() {
        let old = tree(&[
            ("docs/backlog/gone.md", file("g")),
            ("docs/plan/changed.md", file("c1")),
        ]);
        let new = tree(&[
            ("docs/plan/new/spec.md", file("n")),
            ("docs/plan/changed.md", file("c2")),
        ]);
        let head = tree(&[
            ("docs/plan/new/spec.md", file("n")),
            ("docs/plan/changed.md", file("c2")),
        ]);
        let plan = plan(&old, &new, &head, R, true);
        assert!(plan.changes.is_empty(), "{:?}", plan.changes);
        assert!(plan.judgments.is_empty(), "{:?}", plan.judgments);
    }

    /// Verifies: API-upgrade-leaves-clean-merges
    #[test]
    fn a_line_naming_a_nuc_adr_neither_release_holds_is_no_judgment() {
        let (gone, never) = (cat_id("NUC", "gone-away"), cat_id("NUC", "never-held"));
        let held: BTreeSet<String> = [gone.clone()].into();
        let files: BTreeMap<String, Vec<u8>> = [(
            "docs/own.md".to_owned(),
            format!("As {never} says.\nAs {gone} says.\n").into_bytes(),
        )]
        .into();
        let found: Vec<Option<usize>> = citations(&files, &held, &BTreeSet::new(), R.1)
            .into_iter()
            .map(|f| f.line)
            .collect();
        assert_eq!(found, [Some(2)]);
    }

    #[test]
    fn the_releases_are_the_line_s_and_the_argument_s() {
        assert_eq!(
            releases(README, "v0.20.0"),
            Ok((Version(0, 19, 0), Version(0, 20, 0)))
        );
    }

    #[test]
    fn a_line_without_a_release_to_start_from_is_refused() {
        for readme in [
            "# P\n",
            "- **Template release:** unreleased\n",
            "- **Template release:** v0.19.0, forked\n",
        ] {
            assert_eq!(releases(readme, "v0.20.0").unwrap_err().reason, "release");
        }
    }

    /// A project of v0.18.0 or v0.15.2 is refused with `old`, naming `nuc` 0.16.15; one of
    /// v0.19.0 is not.
    /// Verifies: API-upgrade-leaves-clean-merges, API-floor-at-v0-19-0 §1
    #[test]
    fn a_release_before_v0_19_0_is_refused() {
        for old in ["v0.18.0", "v0.15.2"] {
            let readme = format!("- **Template release:** {old}\n");
            let refusal = releases(&readme, "v0.20.0").unwrap_err();
            assert_eq!(refusal.reason, "old");
            assert_eq!(
                refusal.message,
                format!(
                    "the project carries {old}, before v0.19.0, the earliest nuc takes up from: \
                     nuc 0.16.15 takes it up to v0.19.0 first"
                )
            );
        }
        let readme = "- **Template release:** v0.19.0\n";
        assert!(releases(readme, "v0.20.0").is_ok());
    }

    #[test]
    fn the_new_release_is_a_tag_above_the_old() {
        assert_eq!(releases(README, "v0.19.0").unwrap_err().reason, "order");
        assert_eq!(releases(README, "v0.18.0").unwrap_err().reason, "order");
        for argument in ["0.20.0", "v0.20", "v0.020.0", "v0.20.0-rc1", "main"] {
            assert_eq!(
                releases(README, argument).unwrap_err().reason,
                "usage",
                "{argument}"
            );
        }
    }

    #[test]
    fn a_refusal_ends_in_its_key() {
        let refusal = Refusal::new("main", "main is checked out");
        assert_eq!(
            refusal.to_string(),
            "main is checked out — not decided [upgrade/run:main]"
        );
    }

    #[test]
    fn the_base_is_agents_the_blob_list_and_the_nuc_adrs() {
        for path in [
            "AGENTS.md",
            "docs/adr/NUC.blobs",
            "docs/adr/NUC-base-is-fixed.md",
        ] {
            assert!(is_base(path), "{path}");
        }
        for path in [
            "docs/adr/README.md",
            "docs/adr/API-x.md",
            "docs/adr/NUC-x/y.md",
            "docs/adr/NUC-x.txt",
            "sub/AGENTS.md",
        ] {
            assert!(!is_base(path), "{path}");
        }
    }

    #[test]
    fn the_base_takes_the_new_release_s_entry_whatever_the_project_holds() {
        let old = tree(&[
            ("AGENTS.md", file("a1")),
            ("docs/adr/NUC-gone.md", file("g1")),
            ("docs/adr/NUC-same.md", file("s1")),
        ]);
        let new = tree(&[
            ("AGENTS.md", file("a2")),
            ("docs/adr/NUC-new.md", file("n2")),
            ("docs/adr/NUC-same.md", file("s1")),
        ]);
        let head = tree(&[
            ("AGENTS.md", file("edited")),
            ("docs/adr/NUC-gone.md", file("g1")),
            ("docs/adr/NUC-same.md", file("s1")),
            ("docs/adr/API-own.md", file("own")),
        ]);
        let plan = plan(&old, &new, &head, R, true);
        assert!(plan.judgments.is_empty());
        let expected: BTreeMap<String, Change> = [
            ("AGENTS.md", Change::Write(file("a2"))),
            ("docs/adr/NUC-gone.md", Change::Delete),
            ("docs/adr/NUC-new.md", Change::Write(file("n2"))),
        ]
        .into_iter()
        .map(|(path, change)| (path.to_owned(), change))
        .collect();
        assert_eq!(plan.changes, expected);
    }

    #[test]
    fn a_mode_the_new_release_changes_is_written() {
        let exec = Entry {
            kind: Kind::Executable,
            object: "a1".to_owned(),
        };
        let old = tree(&[("AGENTS.md", file("a1"))]);
        let new = tree(&[("AGENTS.md", exec.clone())]);
        assert_eq!(
            plan(&old, &new, &old, R, true).changes.get("AGENTS.md"),
            Some(&Change::Write(exec))
        );
        assert_eq!(plan(&old, &old, &old, R, true), Plan::default());
    }

    #[test]
    fn a_link_where_the_plan_would_write_is_a_judgment() {
        let link = Entry {
            kind: Kind::Link,
            object: "l".to_owned(),
        };
        let old = tree(&[("AGENTS.md", file("a1"))]);
        let new = tree(&[("AGENTS.md", file("a2"))]);
        let head = tree(&[("AGENTS.md", link.clone())]);
        let plan = plan(&old, &new, &head, R, true);
        assert!(plan.changes.is_empty());
        assert_eq!(plan.judgments.len(), 1);
        assert_eq!(plan.judgments[0].reason, LINK);
        let shown = plan.judgments[0].to_string();
        assert!(shown.ends_with(" [upgrade/file:link]"), "{shown}");
        assert_eq!(plan.judgments[0].file, "AGENTS.md");
        // The same link in every tree is left alone.
        let same = tree(&[("AGENTS.md", link)]);
        assert_eq!(super::plan(&same, &same, &same, R, true), Plan::default());
    }

    #[test]
    fn a_symlink_above_a_path_to_write_is_refused() {
        let new = tree(&[("docs/adr/NUC-new.md", file("n"))]);
        let mut plan = plan(&Tree::new(), &new, &Tree::new(), R, true);
        let found: BTreeMap<String, Found> = [("docs".to_owned(), Found::Link)].into();
        assert_eq!(
            settle(&mut plan, &Tree::new(), &work(found.clone(), true))
                .unwrap_err()
                .reason,
            "path"
        );
    }

    #[test]
    fn a_path_the_working_tree_keeps_of_its_own_is_a_judgment() {
        let new = tree(&[
            ("AGENTS.md", file("a")),
            ("docs/adr/NUC-dir.md", file("d")),
            ("docs/adr/NUC-link.md", file("l")),
        ]);
        let mut plan = plan(&Tree::new(), &new, &Tree::new(), R, true);
        assert_eq!(asked(&plan).len(), 5);
        let found: BTreeMap<String, Found> = [
            ("AGENTS.md".to_owned(), Found::Regular),
            ("docs".to_owned(), Found::Dir),
            ("docs/adr".to_owned(), Found::Dir),
            ("docs/adr/NUC-dir.md".to_owned(), Found::Dir),
            ("docs/adr/NUC-link.md".to_owned(), Found::Link),
        ]
        .into();
        settle(&mut plan, &Tree::new(), &work(found.clone(), true)).unwrap();
        assert!(plan.changes.is_empty());
        let files: Vec<(&str, &str)> = plan
            .judgments
            .iter()
            .map(|j| (j.file.as_str(), j.reason))
            .collect();
        assert_eq!(
            files,
            [
                ("AGENTS.md", ADDED),
                ("docs/adr/NUC-dir.md", ADDED),
                ("docs/adr/NUC-link.md", ADDED)
            ]
        );
    }

    /// Verifies: API-upgrade-leaves-clean-merges
    #[test]
    fn a_file_both_changed_names_its_merge_but_the_readme_and_nuc_toml() {
        let paths = ["docs/guide.md", "README.md", "nuc.toml"];
        let trees: Vec<Tree> = ["1", "2", "3"]
            .iter()
            .map(|n| tree(&paths.map(|path| (path, file(&format!("{path}{n}"))))))
            .collect();
        let plan = plan(&trees[0], &trees[1], &trees[2], R, true);
        let merges: Vec<(&str, &str, bool)> = plan
            .judgments
            .iter()
            .map(|j| {
                (
                    j.file.as_str(),
                    j.reason,
                    j.message.contains("git merge-file"),
                )
            })
            .collect();
        assert_eq!(
            merges,
            [
                ("README.md", BOTH, false),
                ("docs/guide.md", BOTH, true),
                ("nuc.toml", BOTH, false)
            ]
        );
        assert!(plan.judgments[1].message.contains(
            "git merge-file -p --object-id HEAD:docs/guide.md \
             refs/template/v0.9.0:docs/guide.md refs/template/v0.10.0:docs/guide.md > \
             docs/guide.md; it exits with the count of conflicts, at most 127"
        ));
    }

    /// Each judgment `both` on a regular file but `nuc.toml` is merged, `HEAD`'s object first and
    /// the old release's as its base; it is left out only where the merge exits 0 with the file as
    /// the plan leaves it.
    /// Verifies: API-upgrade-leaves-clean-merges
    #[test]
    fn a_both_file_is_left_out_only_where_its_clean_merge_changes_nothing() {
        let paths = ["docs/guide.md", "README.md", "nuc.toml"];
        let trees: Vec<Tree> = ["1", "2", "3"]
            .iter()
            .map(|n| tree(&paths.map(|path| (path, file(&format!("{path}{n}"))))))
            .collect();
        let mut plan = plan(&trees[0], &trees[1], &trees[2], R, true);
        let found = merges(&plan, [&trees[0], &trees[1], &trees[2]]);
        let objects = |path: &str| [3, 1, 2].map(|n| format!("{path}{n}"));
        assert_eq!(
            found,
            ["README.md", "docs/guide.md"].map(|path| Merge {
                path: path.to_owned(),
                objects: objects(path),
            })
        );
        leave_clean(&mut plan, "README.md", (1, b"x"), b"x");
        leave_clean(&mut plan, "README.md", (0, b"y"), b"x");
        assert_eq!(plan.judgments.len(), 3);
        leave_clean(&mut plan, "docs/guide.md", (0, b"x"), b"x");
        let left: Vec<&str> = plan.judgments.iter().map(|j| j.file.as_str()).collect();
        assert_eq!(left, ["README.md", "nuc.toml"]);
    }

    #[test]
    fn a_tracked_file_the_plan_replaces_is_no_judgment() {
        let old = tree(&[("AGENTS.md", file("a1"))]);
        let new = tree(&[("AGENTS.md", file("a2"))]);
        let mut plan = plan(&old, &new, &old, R, true);
        let found: BTreeMap<String, Found> = [("AGENTS.md".to_owned(), Found::Regular)].into();
        settle(&mut plan, &old, &work(found.clone(), true)).unwrap();
        assert_eq!(plan.changes.len(), 1);
        assert!(plan.judgments.is_empty());
    }

    #[test]
    fn a_path_refused_on_some_platform_refuses_the_plan() {
        let new = tree(&[("docs/adr/NUC-a.md", file("a"))]);
        let head = tree(&[("Docs/x.md", file("x"))]);
        let plan = plan(&Tree::new(), &new, &head, R, true);
        assert_eq!(refuse_paths(&plan, &head).unwrap_err().reason, "path");
        let plan = super::plan(&Tree::new(), &new, &Tree::new(), R, true);
        assert_eq!(refuse_paths(&plan, &Tree::new()), Ok(()));
    }

    #[test]
    fn every_other_path_is_taken_up_where_the_project_left_it_and_judged_otherwise() {
        let old = tree(&[
            ("same.sh", file("s")),
            ("taken.sh", file("t1")),
            ("both.sh", file("b1")),
            ("lost.sh", file("l1")),
            ("gone.sh", file("g")),
            ("kept.sh", file("k1")),
            ("ahead.sh", file("a1")),
        ]);
        let new = tree(&[
            ("same.sh", file("s")),
            ("taken.sh", file("t2")),
            ("both.sh", file("b2")),
            ("lost.sh", file("l2")),
            ("new.sh", file("n")),
            ("own.sh", file("o")),
            ("ahead.sh", file("a2")),
        ]);
        let head = tree(&[
            ("same.sh", file("edited")),
            ("taken.sh", file("t1")),
            ("both.sh", file("edited")),
            ("own.sh", file("mine")),
            ("gone.sh", file("g")),
            ("kept.sh", file("edited")),
            ("ahead.sh", file("a2")),
            ("project.sh", file("p")),
        ]);
        let plan = plan(&old, &new, &head, R, true);
        let changes: Vec<(&str, &Change)> =
            plan.changes.iter().map(|(p, c)| (p.as_str(), c)).collect();
        assert_eq!(
            changes,
            [
                ("gone.sh", &Change::Delete),
                ("new.sh", &Change::Write(file("n"))),
                ("taken.sh", &Change::Write(file("t2"))),
            ]
        );
        let judged: Vec<(&str, &str)> = plan
            .judgments
            .iter()
            .map(|j| (j.file.as_str(), j.reason))
            .collect();
        assert_eq!(
            judged,
            [
                ("both.sh", BOTH),
                ("kept.sh", KEPT),
                ("lost.sh", DELETED),
                ("own.sh", ADDED)
            ]
        );
        assert!(
            plan.judgments[0]
                .message
                .contains("git diff refs/template/v0.9.0 refs/template/v0.10.0 -- both.sh")
        );
    }

    #[test]
    fn the_template_s_own_plan_and_backlog_are_listed_and_never_written() {
        let link = Entry {
            kind: Kind::Link,
            object: "l".to_owned(),
        };
        let old = tree(&[
            ("docs/plan/old/spec.md", file("o")),
            ("docs/plan/same.md", file("s")),
            ("docs/backlog/changed.md", file("c1")),
            ("docs/backlog/ahead.md", file("a1")),
            ("docs/planned.md", file("p1")),
        ]);
        let new = tree(&[
            ("docs/adr/API-new.md", file("n")),
            ("docs/plan/new/spec.md", file("n")),
            ("docs/plan/same.md", file("s")),
            ("docs/plan/link", link),
            ("docs/backlog/new.md", file("b")),
            ("docs/backlog/changed.md", file("c2")),
            ("docs/backlog/ahead.md", file("a2")),
            ("docs/planned.md", file("p2")),
        ]);
        let head = tree(&[
            ("docs/plan/old/spec.md", file("o")),
            ("docs/plan/same.md", file("edited")),
            ("docs/plan/mine.md", file("m")),
            ("docs/backlog/changed.md", file("c1")),
            ("docs/backlog/ahead.md", file("a2")),
            ("docs/planned.md", file("p1")),
        ]);
        let plan = plan(&old, &new, &head, R, true);
        let changes: Vec<&str> = plan.changes.keys().map(String::as_str).collect();
        assert_eq!(changes, ["docs/adr/API-new.md", "docs/planned.md"]);
        let judged: Vec<(&str, &str)> = plan
            .judgments
            .iter()
            .map(|j| (j.file.as_str(), j.reason))
            .collect();
        assert_eq!(
            judged,
            [
                ("docs/backlog/changed.md", TEMPLATE),
                ("docs/backlog/new.md", TEMPLATE),
                ("docs/plan/link", TEMPLATE),
                ("docs/plan/new/spec.md", TEMPLATE),
                ("docs/plan/old/spec.md", TEMPLATE),
            ]
        );
        let diff = "git diff refs/template/v0.9.0 refs/template/v0.10.0 --";
        for (i, what, how) in [
            (0, "changes", format!("{diff} docs/backlog/changed.md")),
            (
                3,
                "adds",
                "git show refs/template/v0.10.0:docs/plan/new/spec.md".to_owned(),
            ),
            (4, "deletes", format!("{diff} docs/plan/old/spec.md")),
        ] {
            let message = &plan.judgments[i].message;
            assert!(
                message.starts_with(&format!("v0.10.0 {what} it,")),
                "{message}"
            );
            assert!(message.ends_with(&format!(": {how}")), "{message}");
        }
    }

    #[test]
    fn a_path_outside_the_base_takes_the_new_release_s_mode() {
        let exec = Entry {
            kind: Kind::Executable,
            object: "t".to_owned(),
        };
        let old = tree(&[("scripts/t.sh", file("t"))]);
        let new = tree(&[("scripts/t.sh", exec.clone())]);
        let plan = plan(&old, &new, &old, R, true);
        assert_eq!(
            plan.changes.get("scripts/t.sh"),
            Some(&Change::Write(exec.clone()))
        );
        assert!(plan.judgments.is_empty());
        let plan = super::plan(&old, &new, &old, R, false);
        assert_eq!(plan.changes.get("scripts/t.sh"), Some(&Change::Write(exec)));
        assert_eq!(plan.judgments[0].reason, MODE);
    }

    #[test]
    fn a_link_or_a_submodule_in_any_tree_is_never_written() {
        let link = Entry {
            kind: Kind::Link,
            object: "l".to_owned(),
        };
        let module = Entry {
            kind: Kind::Submodule,
            object: "c".to_owned(),
        };
        let cases = [
            (Some(link.clone()), Some(file("2")), Some(link.clone())),
            (Some(file("1")), Some(module.clone()), Some(file("1"))),
            (None, Some(link), None),
            (Some(module.clone()), None, Some(module)),
        ];
        for (was, now, have) in cases {
            let one = |entry: &Option<Entry>| -> Tree {
                entry.iter().map(|e| ("x".to_owned(), e.clone())).collect()
            };
            let plan = plan(&one(&was), &one(&now), &one(&have), R, true);
            assert!(!plan.changes.contains_key("x"), "{was:?} {now:?} {have:?}");
            assert_eq!(plan.judgments.len(), 1, "{was:?} {now:?} {have:?}");
            assert_eq!(plan.judgments[0].reason, LINK);
        }
    }

    #[test]
    fn a_link_outranks_every_other_reason() {
        let link = Entry {
            kind: Kind::Link,
            object: "l".to_owned(),
        };
        let old = tree(&[("x", file("1"))]);
        let new = tree(&[("x", file("2"))]);
        let head = tree(&[("x", link)]);
        let plan = plan(&old, &new, &head, R, true);
        assert_eq!(plan.judgments.len(), 1);
        assert_eq!(plan.judgments[0].reason, LINK);
    }

    #[test]
    fn a_file_and_a_directory_trade_places() {
        // A file that becomes a directory, and a directory that becomes a file.
        let old = tree(&[("a", file("a")), ("b/inner.md", file("i"))]);
        let new = tree(&[("a/inner.md", file("i")), ("b", file("b"))]);
        let mut plan = plan(&old, &new, &old, R, true);
        let found: BTreeMap<String, Found> = [
            ("a".to_owned(), Found::Regular),
            ("b".to_owned(), Found::Dir),
            ("b/inner.md".to_owned(), Found::Regular),
        ]
        .into();
        settle(&mut plan, &old, &work(found.clone(), true)).unwrap();
        assert!(plan.judgments.is_empty(), "{:?}", plan.judgments);
        assert_eq!(plan.changes.len(), 4);
        // A file of the working tree's own in the directory, or an empty directory there, keeps
        // it: the file is a judgment.
        for (entry, kind) in [("b/build.log", Found::Regular), ("b/cache", Found::Dir)] {
            let mut plan = super::plan(&old, &new, &old, R, true);
            let mut work = work(found.clone(), true);
            work.below = [
                ("b/inner.md".to_owned(), Found::Regular),
                (entry.to_owned(), kind),
            ]
            .into();
            settle(&mut plan, &old, &work).unwrap();
            let judged: Vec<(&str, &str)> = plan
                .judgments
                .iter()
                .map(|j| (j.file.as_str(), j.reason))
                .collect();
            assert_eq!(judged, [("b", ADDED)], "{entry}");
        }
    }

    #[test]
    fn a_directory_the_plan_deletes_nothing_in_is_a_judgment() {
        let new = tree(&[("newdir", file("n"))]);
        let mut plan = plan(&Tree::new(), &new, &Tree::new(), R, true);
        let found: BTreeMap<String, Found> = [("newdir".to_owned(), Found::Dir)].into();
        settle(&mut plan, &Tree::new(), &work(found, true)).unwrap();
        let judged: Vec<(&str, &str)> = plan
            .judgments
            .iter()
            .map(|j| (j.file.as_str(), j.reason))
            .collect();
        assert_eq!(judged, [("newdir", ADDED)]);
    }

    #[test]
    fn a_take_up_past_the_next_release_is_a_judgment() {
        let v = |x, y, z| Version(x, y, z);
        for new in [v(0, 11, 2), v(0, 12, 0), v(1, 0, 0)] {
            assert_eq!(skipped(v(0, 11, 1), new), None, "{new}");
        }
        for new in [
            v(0, 11, 3),
            v(0, 12, 1),
            v(0, 13, 0),
            v(1, 0, 1),
            v(2, 0, 0),
        ] {
            let judgment = skipped(v(0, 11, 1), new).expect("skipped");
            assert_eq!(
                (judgment.rule, judgment.reason),
                (NOTES.id, SKIPPED),
                "{new}"
            );
        }
    }

    #[test]
    fn a_line_naming_a_nuc_adr_the_new_release_lacks_is_a_judgment() {
        // Assembled, so that this repository's gate reads them as no reference of its own.
        let (gone, kept) = (cat_id("NUC", "gone-away"), cat_id("NUC", "kept-here"));
        let other = cat_id("NUC", "gone-too");
        let known: BTreeSet<String> = [kept.clone()].into();
        let held: BTreeSet<String> = [gone.clone(), kept.clone(), other.clone()].into();
        let files: BTreeMap<String, Vec<u8>> = [
            (
                "docs/adr/own.md",
                format!(
                    "# Own\n\nAs {gone} §2 and {kept} say, and `{gone}`.\n{gone}, {other}, and \
                     {gone} again.\n"
                ),
            ),
            (
                "src/lib.rs",
                format!("// Verifies: {gone}\n// `{gone}` in code\n"),
            ),
            (
                "notes.txt",
                format!("{}, one word, names no ADR\n", cat_id("NUC", "gone")),
            ),
            ("image.bin", format!("{gone}\0")),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text.into_bytes()))
        .collect();
        let citations = citations(&files, &held, &known, Version(0, 10, 0));
        let found: Vec<(&str, Option<usize>)> = citations
            .iter()
            .map(|f| (f.file.as_str(), f.line))
            .collect();
        // Line 4 names two removed ADRs, the first twice and apart: one finding for each.
        assert_eq!(
            found,
            [
                ("docs/adr/own.md", Some(3)),
                ("docs/adr/own.md", Some(4)),
                ("docs/adr/own.md", Some(4)),
                ("src/lib.rs", Some(1)),
                ("src/lib.rs", Some(2)),
            ]
        );
    }

    /// A file the hooks' blob list pins, the template's record and an inactive ADR are no text
    /// `docs/adr-refs` reads, so a citation there is none; a file the list leaves out still is.
    #[test]
    fn a_citation_where_docs_adr_refs_reads_none_is_no_judgment() {
        let gone = cat_id("NUC", "gone-away");
        let (old_adr, new_adr) = (cat_id("API", "old-one"), cat_id("API", "new-one"));
        let pin = format!(
            "{} pre-commit\n{} pre-push\n",
            "a".repeat(40),
            "b".repeat(64)
        );
        let superseded =
            format!("# {old_adr}: Old\n\n- **Status:** ⚪ superseded by {new_adr}\n\nAs {gone}.\n");
        let cites = format!("# As {gone} §6.\n");
        let files: BTreeMap<String, Vec<u8>> = [
            (".githooks/nuc.blobs", pin.as_str()),
            (".githooks/pre-commit", &cites),
            (".githooks/pre-push", &cites),
            (".githooks/own-hook", &cites),
            ("docs/adr/template.md", &cites),
            (&format!("docs/adr/{old_adr}.md"), &superseded),
            (
                &format!("docs/adr/{new_adr}.md"),
                &format!("# {new_adr}: New\n\n{cites}"),
            ),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
        .collect();
        let held: BTreeSet<String> = [gone.clone()].into();
        let found: Vec<(String, Option<usize>)> = citations(&files, &held, &BTreeSet::new(), R.1)
            .into_iter()
            .map(|f| (f.file, f.line))
            .collect();
        assert_eq!(
            found,
            [
                (".githooks/own-hook".to_owned(), Some(1)),
                (format!("docs/adr/{new_adr}.md"), Some(3)),
            ]
        );
        // Without the blob list, the hooks are text again.
        let mut unpinned = files.clone();
        unpinned.remove(".githooks/nuc.blobs");
        let found: BTreeSet<String> = citations(&unpinned, &held, &BTreeSet::new(), R.1)
            .into_iter()
            .map(|f| f.file)
            .collect();
        assert!(found.contains(".githooks/pre-commit"), "{found:?}");
    }

    /// The judgment on the hooks' blob list says which hooks it pins the plan writes or deletes,
    /// by the old release's list or the new one's, and keeps its key.
    #[test]
    fn a_blob_list_judged_beside_the_hooks_it_pins_names_them() {
        let old_pin = format!("{} pre-commit\n", "a".repeat(40));
        let new_pin = format!(
            "{} pre-commit\n{} pre-push\n",
            "c".repeat(40),
            "d".repeat(40)
        );
        let blobs = judgment(
            crate::pin::LIST,
            BOTH,
            "merge it by hand: git diff x".to_owned(),
        );
        let mut plan = Plan {
            changes: [
                (".githooks/pre-commit".to_owned(), Change::Write(file("h"))),
                (".githooks/pre-push".to_owned(), Change::Delete),
                ("scripts/a.sh".to_owned(), Change::Write(file("s"))),
            ]
            .into(),
            judgments: vec![blobs.clone(), judgment("other.md", BOTH, "m".to_owned())],
        };
        pinned_hooks_judged(
            &mut plan,
            [Some(old_pin.as_bytes()), Some(new_pin.as_bytes())],
        );
        assert_eq!(
            plan.judgments,
            [
                Finding {
                    message: "merge it by hand: git diff x; the plan writes or deletes the hooks \
                              it pins (.githooks/pre-commit, .githooks/pre-push), so take up \
                              their lines too, or hooks/pin fails"
                        .to_owned(),
                    ..blobs.clone()
                },
                judgment("other.md", BOTH, "m".to_owned()),
            ]
        );
        // The old list alone names the hook; a plan that writes the list itself needs no word.
        let mut plan = Plan {
            changes: [(".githooks/pre-commit".to_owned(), Change::Write(file("h")))].into(),
            judgments: vec![blobs.clone()],
        };
        pinned_hooks_judged(&mut plan, [Some(old_pin.as_bytes()), None]);
        assert!(
            plan.judgments[0]
                .message
                .ends_with("; the plan writes the hooks it pins (.githooks/pre-commit), so take up their lines too, or hooks/pin fails"),
            "{}",
            plan.judgments[0].message
        );
        let mut plan = Plan {
            changes: [
                (".githooks/pre-commit".to_owned(), Change::Write(file("h"))),
                (crate::pin::LIST.to_owned(), Change::Write(file("l"))),
            ]
            .into(),
            judgments: vec![Finding {
                reason: MODE,
                ..blobs.clone()
            }],
        };
        let before = plan.clone();
        pinned_hooks_judged(
            &mut plan,
            [Some(old_pin.as_bytes()), Some(new_pin.as_bytes())],
        );
        assert_eq!(plan, before);
        let mut plan = Plan {
            changes: [(".githooks/pre-push".to_owned(), Change::Delete)].into(),
            judgments: vec![blobs.clone()],
        };
        pinned_hooks_judged(&mut plan, [None, Some(new_pin.as_bytes())]);
        assert!(
            plan.judgments[0]
                .message
                .ends_with("; the plan deletes the hooks it pins (.githooks/pre-push), so take up their lines too, or hooks/pin fails"),
            "{}",
            plan.judgments[0].message
        );
        // No hook it pins written or deleted: the message stays.
        let mut plan = Plan {
            changes: [("scripts/a.sh".to_owned(), Change::Delete)].into(),
            judgments: vec![blobs.clone()],
        };
        pinned_hooks_judged(
            &mut plan,
            [Some(old_pin.as_bytes()), Some(new_pin.as_bytes())],
        );
        assert_eq!(plan.judgments, [blobs]);
    }

    #[test]
    fn the_files_read_for_citations_are_the_tree_as_the_plan_leaves_it_outside_the_base() {
        let old = tree(&[
            ("a.md", file("a1")),
            ("gone.md", file("g")),
            ("AGENTS.md", file("x")),
        ]);
        let new = tree(&[("a.md", file("a2")), ("AGENTS.md", file("y"))]);
        let head = tree(&[
            ("a.md", file("a1")),
            ("gone.md", file("g")),
            ("AGENTS.md", file("x")),
            ("own.md", file("o")),
        ]);
        let plan = plan(&old, &new, &head, R, true);
        let kept = kept_files(&plan, &head);
        let kept: Vec<(&str, &str)> = kept.iter().map(|(p, o)| (p.as_str(), o.as_str())).collect();
        assert_eq!(kept, [("a.md", "a2"), ("own.md", "o")]);
        assert_eq!(
            base_identifiers(&tree(&[
                ("docs/adr/NUC-base-is-fixed.md", file("b")),
                ("docs/adr/NUC.blobs", file("l")),
                ("docs/adr/own.md", file("a")),
            ])),
            ["NUC-base-is-fixed".to_owned()].into()
        );
    }

    #[test]
    fn a_path_git_s_verify_path_refuses_is_refused() {
        for path in [
            "/etc/passwd",
            "a\\..\\..\\x",
            "C:x",
            "a//b",
            "./a",
            "a/../../x",
            ".git/config",
            "sub/.GIT/hooks/x",
            ".git. ./x",
            ".git::$INDEX_ALLOCATION/x",
            "GIT~1/config",
            ".g\u{200c}it/config",
            "a/",
            "docs/adr/NUC-a:b.md",
        ] {
            assert!(refused_path(path).is_some(), "{path}");
        }
        for path in [
            "AGENTS.md",
            "docs/adr/NUC-x.md",
            ".github/x.yml",
            ".gitignore",
        ] {
            assert_eq!(refused_path(path), None, "{path}");
        }
    }

    #[test]
    fn paths_that_differ_only_in_case_collide() {
        assert_eq!(
            case_collision(&["Docs/a.md"], &["docs/b.md"]),
            Some(("Docs", "docs"))
        );
        assert_eq!(
            case_collision(&["README.md", "readme.md"], &[]),
            Some(("readme.md", "README.md"))
        );
        assert_eq!(case_collision(&["docs/a.md"], &["docs/b.md"]), None);
        // The project's own pair, which the plan does not write, collides with nothing.
        assert_eq!(case_collision(&["x.md"], &["Readme.md", "README.md"]), None);
    }

    #[test]
    fn the_readme_s_line_moves_in_the_bytes_the_plan_leaves() {
        let releases = (Version(0, 12, 0), Version(0, 12, 1));
        let project = b"# P\n\n- **Template release:** v0.12.0\n".to_vec();
        let blobs: BTreeMap<String, Vec<u8>> = [(
            "b1".to_owned(),
            b"# NUC\n\n- **Template release:** v0.12.0 \xe2\x80\x94 this release.\n".to_vec(),
        )]
        .into();
        let mut plan = Plan {
            changes: BTreeMap::new(),
            judgments: Vec::new(),
        };
        // The plan leaves README.md: the project's line moves.
        assert_eq!(
            readme(&plan, &project, &blobs, releases).unwrap(),
            Some(b"# P\n\n- **Template release:** v0.12.1\n".to_vec())
        );
        // It names the new release already: nothing to write over the plan's README.
        let there = b"- **Template release:** v0.12.1\n".to_vec();
        assert_eq!(readme(&plan, &there, &blobs, releases).unwrap(), None);
        // The plan writes README.md: the line moves in the new release's bytes.
        plan.changes
            .insert("README.md".to_owned(), Change::Write(file("b1")));
        assert_eq!(
            readme(&plan, &project, &blobs, releases).unwrap(),
            Some(b"# NUC\n\n- **Template release:** v0.12.1 \xe2\x80\x94 this release.\n".to_vec())
        );
        // The plan deletes README.md, and with it the line.
        plan.changes.insert("README.md".to_owned(), Change::Delete);
        assert_eq!(
            readme(&plan, &project, &blobs, releases)
                .unwrap_err()
                .reason,
            "release"
        );
        // The line names neither release.
        plan.changes.clear();
        let other = b"- **Template release:** v0.11.0\n".to_vec();
        assert_eq!(
            readme(&plan, &other, &blobs, releases).unwrap_err().reason,
            "release"
        );
    }

    #[test]
    fn a_line_sources_a_path_in_three_forms_and_no_other() {
        let at = |line: &str| sourced::sourced_path(".github/scripts/check.sh", line);
        let root = Some(".agents/lib/bash.sh".to_owned());
        assert_eq!(at("source .agents/lib/bash.sh"), root);
        assert_eq!(at("  . './.agents/lib/bash.sh' || exit 2"), root);
        assert_eq!(
            at("source \"$(dirname \"${BASH_SOURCE[0]}\")/../../.agents/lib/bash.sh\""),
            root
        );
        assert_eq!(at("source \"$ROOT/.agents/lib/bash.sh\""), root);
        assert_eq!(at(". \"${ROOT}/.agents/x/../lib/bash.sh\"; f"), root);
        assert_eq!(at("source $ROOT/.agents/lib/bash.sh"), root);
        // An unquoted word ends at a blank or at `;`, `&`, or `|`.
        let lib = Some("lib/a.sh".to_owned());
        assert_eq!(at("source lib/a.sh; x"), lib);
        assert_eq!(at("source lib/a.sh # c"), lib);
        assert_eq!(at("source lib/a.sh&& x"), lib);
        for other in [
            "source \"$LIB/bash.sh\"",
            "source /etc/profile",
            "source \"$ROOT\"/.agents/lib/bash.sh",
            "source ../../../../x.sh",
            "sourced .agents/lib/bash.sh",
            "./.agents/lib/bash.sh",
            "# source .agents/lib/bash.sh",
            "echo source .agents/lib/bash.sh",
            "source",
        ] {
            assert_eq!(at(other), None, "{other}");
        }
    }

    #[test]
    fn a_file_an_own_script_sources_is_kept_and_each_line_judged() {
        let deleting = |paths: &[&str]| Plan {
            changes: paths
                .iter()
                .map(|path| ((*path).to_owned(), Change::Delete))
                .collect(),
            judgments: Vec::new(),
        };
        let new = tree(&[("scripts/release.sh", file("r"))]);
        let scripts: BTreeMap<String, &[u8]> = [
            ("scripts/own.sh", &b"x\nsource lib/a.sh\n. lib/a.sh\n"[..]),
            ("scripts/release.sh", b"source lib/b.sh\n"),
            ("notes.txt", b"source lib/c.sh\n"),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text))
        .collect();
        let mut plan = deleting(&["lib/a.sh", "lib/b.sh", "lib/c.sh"]);
        keep_sourced(&mut plan, &scripts, &new, Version(0, 17, 0));
        assert_eq!(
            plan.changes.keys().collect::<Vec<_>>(),
            ["lib/b.sh", "lib/c.sh"]
        );
        let at: Vec<(String, Option<usize>, &str)> = plan
            .judgments
            .iter()
            .map(|f| (f.file.clone(), f.line, f.reason))
            .collect();
        assert_eq!(
            at,
            [
                ("scripts/own.sh".to_owned(), Some(2), SOURCED),
                ("scripts/own.sh".to_owned(), Some(3), SOURCED),
            ]
        );
        assert_eq!(
            plan.judgments[0].message,
            "sources lib/a.sh, which v0.17.0 deletes; nuc upgrade keeps it: keep it as the \
             project's own, or change the script"
        );
        // The budget list is deleted by the take-up, not by the release.
        let mut plan = deleting(&[BUDGET_LIST]);
        let scripts: BTreeMap<String, &[u8]> =
            [("own.sh".to_owned(), &b"source docs/budget.txt\n"[..])].into();
        keep_sourced(&mut plan, &scripts, &new, Version(0, 19, 0));
        assert_eq!(
            plan.judgments[0].message,
            "sources docs/budget.txt, which nuc upgrade deletes at the take-up of v0.19.0; nuc \
             upgrade keeps it: keep it as the project's own, or change the script"
        );
        // A base file the new release lacks is deleted whatever an own script sources.
        let mut plan = deleting(&["docs/adr/NUC-gone.md"]);
        let scripts: BTreeMap<String, &[u8]> =
            [("own.sh".to_owned(), &b"source docs/adr/NUC-gone.md\n"[..])].into();
        keep_sourced(&mut plan, &scripts, &new, Version(0, 17, 0));
        assert!(plan.judgments.is_empty());
        assert_eq!(plan.changes.len(), 1);
    }

    #[test]
    fn a_word_glued_to_its_quote_or_with_an_open_quote_sources_nothing() {
        let at = |line: &str| sourced::sourced_path("own.sh", line);
        for other in [
            "source \".agents/lib/bash.sh\".bak",
            "source \".agents/lib/\"bash.sh",
            "source '.agents/lib/bash.sh'.bak",
            "source 'lib/a.sh",
            "source \"lib/a.sh",
        ] {
            assert_eq!(at(other), None, "{other}");
        }
        assert_eq!(at("source 'lib/a b.sh'"), Some("lib/a b.sh".to_owned()));
        assert_eq!(at("source \"lib/a b.sh\" x"), Some("lib/a b.sh".to_owned()));
    }

    #[test]
    fn a_kept_file_that_sources_another_keeps_it_too() {
        let mut plan = Plan {
            changes: ["lib/selftest.sh", "lib/bash.sh", "lib/gone.sh"]
                .iter()
                .map(|path| ((*path).to_owned(), Change::Delete))
                .collect(),
            judgments: Vec::new(),
        };
        let new = tree(&[]);
        let scripts: BTreeMap<String, &[u8]> = [
            ("scripts/test-own.sh", &b"source lib/selftest.sh\n"[..]),
            (
                "lib/selftest.sh",
                b"x\nsource \"$(dirname \"${BASH_SOURCE[0]}\")/bash.sh\"\n",
            ),
            ("lib/bash.sh", b"true\n"),
            ("lib/gone.sh", b"source lib/bash.sh\n"),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text))
        .collect();
        keep_sourced(&mut plan, &scripts, &new, Version(0, 17, 0));
        // Both libraries stay; a deleted script that no kept one sources is still deleted, and
        // its own lines source nothing.
        assert_eq!(plan.changes.keys().collect::<Vec<_>>(), ["lib/gone.sh"]);
        let at: Vec<(String, Option<usize>)> = plan
            .judgments
            .iter()
            .map(|f| (f.file.clone(), f.line))
            .collect();
        assert_eq!(
            at,
            [
                ("scripts/test-own.sh".to_owned(), Some(1)),
                ("lib/selftest.sh".to_owned(), Some(2)),
            ]
        );
    }

    #[test]
    fn each_line_that_sources_a_deleted_file_is_listed_once_kept() {
        let mut plan = Plan {
            changes: ["lib/a.sh", "lib/b.sh"]
                .iter()
                .map(|path| ((*path).to_owned(), Change::Delete))
                .collect(),
            judgments: Vec::new(),
        };
        let scripts: BTreeMap<String, &[u8]> = [
            ("own.sh", &b"source lib/a.sh\n"[..]),
            ("lib/a.sh", b"source lib/b.sh\n"),
            ("lib/b.sh", b"source lib/a.sh\n"),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text))
        .collect();
        keep_sourced(&mut plan, &scripts, &tree(&[]), Version(0, 17, 0));
        // `lib/b.sh` is read once `lib/a.sh` keeps it, and its line sources a file the plan
        // deleted, though an earlier pass kept it: it is listed too.
        assert!(plan.changes.is_empty());
        assert_eq!(
            plan.judgments
                .iter()
                .map(|f| (f.file.as_str(), f.line))
                .collect::<Vec<_>>(),
            [
                ("own.sh", Some(1)),
                ("lib/a.sh", Some(1)),
                ("lib/b.sh", Some(1))
            ]
        );
    }

    #[test]
    fn a_script_judged_for_an_earlier_reason_carries_no_sourced_line() {
        let kept = "v0.17.0 removes it, and the project changed it since v0.16.0; delete it or \
                    keep it: git diff x";
        let mut plan = Plan {
            changes: [("lib/a.sh".to_owned(), Change::Delete)].into(),
            judgments: vec![judgment("scripts/own.sh", KEPT, kept.to_owned())],
        };
        let scripts: BTreeMap<String, &[u8]> = [(
            "scripts/own.sh".to_owned(),
            &b"source lib/a.sh\n. lib/a.sh\n"[..],
        )]
        .into();
        keep_sourced(&mut plan, &scripts, &tree(&[]), Version(0, 17, 0));
        // The file is still kept; the path carries only its first reason, whose message names
        // the file its lines keep, once.
        assert!(plan.changes.is_empty());
        assert_eq!(
            plan.judgments
                .iter()
                .map(|f| (f.file.as_str(), f.reason))
                .collect::<Vec<_>>(),
            [("scripts/own.sh", KEPT)]
        );
        assert_eq!(
            plan.judgments[0].message,
            "v0.17.0 removes it, and the project changed it since v0.16.0; delete it or keep it, \
             and with it lib/a.sh, which it sources and nuc upgrade keeps: git diff x"
        );
    }

    #[test]
    fn the_summary_counts_each_path_once() {
        let mut plan = Plan {
            changes: [
                ("a.sh".to_owned(), Change::Write(file("a1"))),
                ("b.sh".to_owned(), Change::Delete),
            ]
            .into(),
            judgments: vec![
                judgment("c.sh", "both", String::new()),
                Finding {
                    line: Some(3),
                    ..judgment("c.sh", "both", String::new())
                },
                judgment("d.sh", "kept", String::new()),
            ],
        };
        // Two findings at c.sh count once; a README whose line alone moved counts as written.
        let want = |written| Summary {
            written,
            deleted: 1,
            listed: 2,
        };
        assert_eq!(summary(&plan, &[]), want(1));
        assert_eq!(summary(&plan, &["README.md"]), want(2));
        // A README the plan writes counts once, its line moved or not.
        plan.changes
            .insert("README.md".to_owned(), Change::Write(file("r1")));
        assert_eq!(summary(&plan, &["README.md"]), want(2));
        assert_eq!(summary(&plan, &[]), want(2));
    }

    #[test]
    fn the_release_line_moves_and_nothing_else() {
        let (old, new) = (Version(0, 12, 0), Version(0, 12, 1));
        let readme = b"# P\n\ncaf\xe9 v0.12.0 is named here.\n\n- **Template release:** v0.12.0 \
                       \xe2\x80\x94 the release of NUC; see v0.12.0.\n";
        let moved = move_release_line(readme, old, new).unwrap();
        assert_eq!(
            moved,
            b"# P\n\ncaf\xe9 v0.12.0 is named here.\n\n- **Template release:** v0.12.1 \
              \xe2\x80\x94 the release of NUC; see v0.12.0.\n"
        );
        let linked = b"**Template release:** [v0.12.0](https://x.invalid)\n";
        assert_eq!(
            move_release_line(linked, old, new).unwrap(),
            b"**Template release:** [v0.12.1](https://x.invalid)\n"
        );
        let there = b"- **Template release:** v0.12.1\n";
        assert_eq!(move_release_line(there, old, new).unwrap(), there);
        assert_eq!(
            move_release_line(b"- **Template release:** v0.11.0\n", old, new),
            None
        );
        // A first release line that is no UTF-8 is not written, nor a later one in its place.
        assert_eq!(
            move_release_line(
                b"- **Template release:** v0.12.0 \xe9\n\n**Template release:** v0.12.0\n",
                old,
                new
            ),
            None
        );
        assert_eq!(
            move_release_line(b"- **Template release:** v0.12.0 \xe9\n", old, new),
            None
        );
        // A first release line that names no release is not written, nor a later one in its place,
        // and `releases` reads no release from it either.
        let later = "- **Template release:** soon\n\n**Template release:** v0.12.0\n";
        assert_eq!(move_release_line(later.as_bytes(), old, new), None);
        assert_eq!(releases(later, "v0.12.1").unwrap_err().reason, "release");
    }

    #[test]
    fn a_mode_the_working_tree_cannot_carry_is_written_and_listed() {
        let exec = Entry {
            kind: Kind::Executable,
            object: "a1".to_owned(),
        };
        let old = tree(&[("AGENTS.md", file("a1"))]);
        let new = tree(&[("AGENTS.md", exec.clone())]);
        let plan = plan(&old, &new, &old, R, false);
        assert_eq!(plan.changes.get("AGENTS.md"), Some(&Change::Write(exec)));
        assert_eq!(plan.judgments.len(), 1);
        assert_eq!(plan.judgments[0].reason, MODE);
        assert!(plan.judgments[0].message.contains("--chmod=+x AGENTS.md"));
        // Content alone, the bit unchanged, needs no judgment.
        let changed = tree(&[("AGENTS.md", file("a2"))]);
        assert!(
            super::plan(&old, &changed, &old, R, false)
                .judgments
                .is_empty()
        );
    }

    #[test]
    fn a_rename_by_case_alone_is_no_judgment_where_the_file_system_ignores_case() {
        let old = tree(&[("docs/adr/NUC-a.md", file("a"))]);
        let new = tree(&[("docs/adr/NUC-A.md", file("a"))]);
        let mut plan = plan(&old, &new, &old, R, true);
        let found: BTreeMap<String, Found> = [
            ("docs".to_owned(), Found::Dir),
            ("docs/adr".to_owned(), Found::Dir),
            ("docs/adr/NUC-a.md".to_owned(), Found::Regular),
            ("docs/adr/NUC-A.md".to_owned(), Found::Regular),
        ]
        .into();
        let mut sensitive = plan.clone();
        settle(&mut plan, &old, &work(found.clone(), true)).unwrap();
        assert!(plan.judgments.is_empty(), "{:?}", plan.judgments);
        assert_eq!(plan.changes.len(), 2);
        // Where the file system tells case apart, the file found is one of the working tree's own.
        settle(&mut sensitive, &old, &work(found.clone(), false)).unwrap();
        assert_eq!(sensitive.judgments.len(), 1);
        assert_eq!(sensitive.judgments[0].reason, ADDED);
    }

    #[test]
    fn a_deletion_the_working_tree_has_no_file_for_is_dropped() {
        let old = tree(&[("docs/adr/NUC-gone.md", file("g"))]);
        let mut plan = plan(&old, &Tree::new(), &old, R, true);
        settle(&mut plan, &old, &work(BTreeMap::new(), true)).unwrap();
        assert_eq!(plan, Plan::default());
        let mut plan = super::plan(&old, &Tree::new(), &old, R, true);
        let found: BTreeMap<String, Found> =
            [("docs/adr/NUC-gone.md".to_owned(), Found::Dir)].into();
        assert_eq!(
            settle(&mut plan, &old, &work(found.clone(), true))
                .unwrap_err()
                .reason,
            "path"
        );
    }

    /// The trees of the budget list's cases: `old` and `new` hold the list as given.
    fn budget_releases(was: Option<Entry>, now: Option<Entry>) -> (Tree, Tree) {
        let mut old = Tree::new();
        let mut new = Tree::new();
        old.extend(was.map(|entry| (BUDGET_LIST.to_owned(), entry)));
        new.extend(now.map(|entry| (BUDGET_LIST.to_owned(), entry)));
        (old, new)
    }

    // Verifies: API-upgrade-leaves-clean-merges
    // In a tree without TEMPLATE-SETUP.md, a take-up deletes a regular list whatever the releases
    // hold, writes none where the project has none, and judges a link or a submodule alone; it
    // decides before the guard that skips a path whose new entry equals the project's or the old
    // release's.
    #[test]
    fn the_budget_list_leaves_a_derived_tree() {
        let exec = Entry {
            kind: Kind::Executable,
            object: "l1".to_owned(),
        };
        let link = Entry {
            kind: Kind::Link,
            object: "l".to_owned(),
        };
        let module = Entry {
            kind: Kind::Submodule,
            object: "c".to_owned(),
        };
        let (one, two) = (Some(file("l1")), Some(file("l2")));
        let cases = [
            // Both releases hold the same list, and the project kept it.
            (
                "kept",
                one.clone(),
                one.clone(),
                one.clone(),
                Some(Change::Delete),
                None,
            ),
            // The project holds the new release's list.
            (
                "new",
                one.clone(),
                two.clone(),
                two.clone(),
                Some(Change::Delete),
                None,
            ),
            // The new release lacks the list, and the project edited it: no kept.
            (
                "edited",
                one.clone(),
                None,
                two.clone(),
                Some(Change::Delete),
                None,
            ),
            // The project's list has mode 100755.
            (
                "exec",
                one.clone(),
                one.clone(),
                Some(exec),
                Some(Change::Delete),
                None,
            ),
            // The project has no list, and the new release changed it.
            ("none", one.clone(), two.clone(), None, None, None),
            // A link or a submodule at the path, whatever the releases hold.
            (
                "link",
                one.clone(),
                one.clone(),
                Some(link),
                None,
                Some(LINK),
            ),
            ("module", None, None, Some(module), None, Some(LINK)),
        ];
        for (name, was, now, have, change, reason) in cases {
            let (old, new) = budget_releases(was, now);
            let mut head = Tree::new();
            head.extend(have.map(|entry| (BUDGET_LIST.to_owned(), entry)));
            let plan = plan(&old, &new, &head, R, true);
            assert_eq!(plan.changes.get(BUDGET_LIST), change.as_ref(), "{name}");
            let judged: Vec<&str> = plan.judgments.iter().map(|j| j.reason).collect();
            assert_eq!(judged, Vec::from_iter(reason), "{name}");
        }
    }

    // Verifies: API-upgrade-leaves-clean-merges
    // In a tree with TEMPLATE-SETUP.md, the list is decided as every other path.
    #[test]
    fn the_budget_list_is_every_other_path_in_the_setup() {
        let (one, two) = (Some(file("l1")), Some(file("l2")));
        let head = tree(&[(TEMPLATE_SETUP, file("s")), (BUDGET_LIST, file("l1"))]);
        let (old, new) = budget_releases(one.clone(), two.clone());
        let plan = super::plan(&old, &new, &head, R, true);
        assert_eq!(
            plan.changes.get(BUDGET_LIST),
            Some(&Change::Write(file("l2")))
        );
        let (old, new) = budget_releases(one.clone(), one);
        let plan = super::plan(&old, &new, &head, R, true);
        assert_eq!(plan.changes.get(BUDGET_LIST), None);
        assert!(plan.judgments.is_empty(), "{:?}", plan.judgments);
        let (old, new) = budget_releases(two, None);
        let plan = super::plan(&old, &new, &head, R, true);
        assert_eq!(plan.judgments[0].reason, KEPT);
    }
}
