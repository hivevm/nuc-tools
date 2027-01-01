//! No command of `nuc` runs repository content, and `nuc check` reaches no network.
//! Verifies: Q-7 Q-11
//!
//! One table names each command of `nuc` with the arguments and the git state that reach its git
//! calls, and each row runs on a bait repository of its own, `support::bait`: content and
//! configuration that would create a canary file if anything ran them, as `docs/CONVENTIONS.md`
//! lists them. A row first asserts the run's exit and answer, then that no canary exists and no
//! maintenance ran and no bundle was fetched (Q-7). A row that spares bait shows what its command
//! does past the refusal the full bait meets. A command, a subcommand, a sensor, or a hook without
//! a row fails the test that lists them, and git alone, run on the bait, shows that it is live. The
//! rows run on threads of their own. `nuc gate` runs the checks Q-7 leaves to it, those `nuc.toml`
//! declares, of which the bait's declares none: its rows reach its git calls through the list it
//! carries. On Windows the rows of `nuc check` alone run.
//!
//! On Linux, `nuc check` run in a network namespace of its own, which holds no device but
//! loopback, reports exactly what it reports with the network (Q-11); CI lifts the restriction the
//! Ubuntu runner puts on making one. macOS and Windows have no such namespace for an unprivileged
//! process, so Q-11 is shown on Linux, x64 and arm64. `nuc hook` is held to Q-7 and Q-11 for every
//! shim in `tests/hooks.rs`. `nuc upgrade` is held to Q-8 against a symbolic link above a path it
//! writes and a template tree with a `.git` entry, to Q-9 against a decoy in the environment, to
//! Q-10 against a canary token, to Q-11 without the network on Linux, and to Q-12 against a
//! README.md or a nuc.toml that links out of the repository.

mod support;

use std::path::Path;

use support::bait::Bait;
use support::{stderr, stdout};

/// The git state a row brings the bait repository into before the bait is set.
type State = fn(&Bait);

/// A row of the table: the command's arguments, the git state that reaches its git calls, the
/// bait it leaves out, the standard input, the exit it ends with, and a part of its answer, on the
/// standard output where it decides and on the standard error where it does not; an empty part
/// where it answers by its exit alone and prints nothing. Besides: the further parts of the
/// answer, a change of the working tree made after the bait is set, which no refresh of the
/// index saw, and whether the environment names drivers of its own.
struct Row {
    args: &'static [&'static str],
    state: State,
    spared: &'static [&'static str],
    input: Input,
    exit: i32,
    answer: &'static str,
    also: &'static [&'static str],
    after: State,
    environment: bool,
}

/// What a row hands `nuc` on its standard input.
#[derive(Clone, Copy)]
enum Input {
    None,
    /// The line git hands `pre-push` for `feat/work` at its head.
    Push,
    /// The line git hands `reference-transaction` for a new `refs/heads/x` at `HEAD`.
    Update,
}

/// The checkout as it is built: on `main`, pushed, on a tree of v0.19.0, where `nuc check` reads
/// the bait and reports on it.
fn on_main(_: &Bait) {}

/// The checkout on `main`, the hooks the tree pins out of every filter, so that `nuc check`, which
/// hashes them, reads the bait and reports on it.
fn hooks_unfiltered(bait: &Bait) {
    let attributes = std::fs::read_to_string(bait.checkout.root().join(".gitattributes"))
        .expect("the attributes read");
    bait.checkout
        .write(
            ".gitattributes",
            &format!("{attributes}.githooks/** -filter\n"),
        )
        .commit("the hooks unfiltered");
}

/// Nothing changed after the bait is set.
fn untouched(_: &Bait) {}

/// `docs/notes.txt` changed after the bait is set, a change the index has not seen, which a command
/// that refreshes the index would hand to a filter.
fn notes_changed(bait: &Bait) {
    bait.checkout
        .write("docs/notes.txt", "changed after the bait\n");
}

/// A commit on top of `HEAD` that carries a signature, as `git commit -S` writes one: a log that
/// shows signatures runs `gpg.program` on it.
fn signed_commit(bait: &Bait) {
    signed_with(bait, "Signed\n");
}

/// A commit on top of `HEAD`, of its tree, with the message given, that carries a signature.
fn signed_with(bait: &Bait, message: &str) {
    let fixture = &bait.checkout;
    let rev = |rev: &str| stdout(&fixture.git(&["rev-parse", rev])).trim().to_owned();
    let (tree, parent) = (rev("HEAD^{tree}"), rev("HEAD"));
    let commit = format!(
        "tree {tree}\nparent {parent}\nauthor Fixture <fixture@example.invalid> 1767225600 +0000\n\
         committer Fixture <fixture@example.invalid> 1767225600 +0000\n\
         gpgsig -----BEGIN PGP SIGNATURE-----\n \n bait\n -----END PGP SIGNATURE-----\n\n\
         {message}"
    );
    let id = stdout(&fixture.git_with_input(
        &["hash-object", "-t", "commit", "-w", "--stdin"],
        commit.as_bytes(),
    ));
    fixture.git(&["update-ref", "HEAD", id.trim()]);
}

/// On `feat/work`, a commit ahead of `main`, the working tree changed beside it.
fn on_branch(bait: &Bait) {
    let fixture = &bait.checkout;
    bait.git(&["switch", "-q", "-c", "feat/work"]);
    fixture
        .write("AGENTS.md", "# Agent Guide\n\n- The human decides.\n")
        .write("src/a.rs", "a\n")
        .write("tests/a_test.rs", "fn a() {}\n")
        .write("docs/backlog/an-entry.md", "# An entry\n")
        .write("docs/notes.txt", "changed\n")
        .commit("work");
    signed_commit(bait);
    fixture.write(
        "AGENTS.md",
        "# Agent Guide\n\n- The human decides.\n- The session should read it.\n",
    );
}

/// `feat/work` pushed, and `origin`'s `main` merging it by a merge commit made in a second clone,
/// as a pull request does: the state `nuc branch drop` acts on.
fn merged(bait: &Bait) {
    let fixture = &bait.checkout;
    bait.git(&["switch", "-q", "-c", "feat/work"]);
    fixture.write("work.md", "work\n").commit("work");
    bait.git(&["push", "-q", "-u", "origin", "feat/work"]);
    let other = bait.remote.root().join("other");
    let other = other.to_str().expect("a UTF-8 path");
    support::git_in(bait.remote.root(), &["clone", "-q", &bait.origin(), other]);
    for args in [
        &["merge", "-q", "--no-ff", "-m", "Merge", "origin/feat/work"][..],
        &["push", "-q", "origin", "main"],
    ] {
        support::git_in(Path::new(other), args);
    }
}

/// `feat/work` adding a row to the ADR index, its head a signed hand-off commit, and `origin`'s
/// `main` adding another meanwhile: the state `nuc branch ready` rebases.
fn diverged(bait: &Bait) {
    let fixture = &bait.checkout;
    let index =
        |row: &str| format!("| ADR |\n|-----|\n| [first](first.md) |\n| [{row}]({row}.md) |\n");
    bait.git(&["switch", "-q", "-c", "feat/work"]);
    fixture
        .write("docs/adr/README.md", &index("work"))
        .commit("an ADR");
    signed_with(bait, HAND_OFF);
    bait.git(&["switch", "-q", "main"]);
    fixture
        .write("docs/adr/README.md", &index("second"))
        .commit("another branch landed");
    bait.git(&["push", "-q", "origin", "main"]);
    bait.git(&["switch", "-q", "feat/work"]);
}

/// [`diverged`], with a draft of a hand-off beside the tree and the head's tree recorded as a run
/// of `nuc gate` that passed: the state `nuc branch handoff` writes its commit in.
fn drafted(bait: &Bait) {
    diverged(bait);
    let tree = stdout(&bait.checkout.git(&["rev-parse", "HEAD^{tree}"]));
    bait.checkout
        .write(
            "draft.md",
            "docs(handoff): feat/work\n\n- Measures: review rounds 1 | repeats 0\n",
        )
        .write(".git/nuc/gate-last", &format!("{} 1\n", tree.trim()));
}

/// The message of a hand-off commit in the form `nuc branch ready` reads: one Measures line and a
/// `Reviewed-tree:` trailer.
const HAND_OFF: &str = "docs(handoff): feat/work\n\n\
                        - Measures: checks 1 s | review rounds 1 | repeats 0 | tokens 1 + 1 cached\n\n\
                        Reviewed-tree: abc1234\n";

/// [`on_branch`], its changes committed, and its tree recorded green, as a push whose checks
/// passed records it.
fn recorded(bait: &Bait) {
    on_branch(bait);
    bait.checkout.commit("the rest");
    let tree = stdout(&bait.checkout.git(&["rev-parse", "HEAD^{tree}"]));
    bait.checkout
        .write(".git/checks-green-trees", &format!("{}\n", tree.trim()));
}

/// A base of one `NUC-` ADR and `AGENTS.md`, committed, which `nuc blobs` hashes.
fn based(bait: &Bait) {
    let name = support::cat_id("NUC", "a-rule");
    bait.checkout
        .write(&format!("docs/adr/{name}.md"), &format!("# {name}: A\n"))
        .write("AGENTS.md", "# Agents\n")
        .commit("a base");
}

/// `feat/work` with all its changes committed but one untracked file, `notes-new.txt`, which no
/// filter reads: the uncommitted path `pre-push` names.
fn uncommitted(bait: &Bait) {
    on_branch(bait);
    bait.checkout.commit("the rest");
    bait.checkout.write("notes-new.txt", "new\n");
}

/// [`claimable`], and a file `.git/remotes/a/b`, which git does not read for the name `a/b`, a
/// path.
fn claimable_by_path(bait: &Bait) {
    claimable(bait);
    bait.checkout.write(".git/remotes/a/b", "URL: elsewhere\n");
}

/// [`claimable`], and a remote `baz` that only a fetch refspec names, with no url and no file.
fn claimable_by_refspec(bait: &Bait) {
    claimable(bait);
    bait.git(&[
        "config",
        "remote.baz.fetch",
        "+refs/heads/*:refs/remotes/baz/*",
    ]);
}

/// A plan with a ticket on `main`, pushed: the state `nuc branch claim` claims it in.
fn claimable(bait: &Bait) {
    bait.checkout
        .write("docs/plan/s/spec.md", "# Spec\n")
        .write("docs/plan/s/01-first.md", "# Ticket: first\n")
        .commit("plan");
    bait.git(&["push", "-q", "origin", "main"]);
}

/// The checkout with a map of `nuc remap` beside its files, new and untracked, that maps an
/// identifier no file cites: the run lists the tree through git, reads each file it does not skip,
/// and changes none.
fn remappable(bait: &Bait) {
    bait.checkout.write(
        "remap.map",
        &format!("{}-rule-absent {}-rule-other\n", "SEC", "SEC"),
    );
}

/// The files of v0.19.0 of a template taken up on a branch of its own, both tags of the template
/// fetched: the state `nuc upgrade` takes v0.20.0 up in.
fn upgradable(bait: &Bait) {
    use support::upgrade::{fetch_release, two_releases};
    let template = two_releases();
    bait.checkout
        .write(
            "README.md",
            "# Project\n\n- **Template release:** v0.19.0\n",
        )
        .write("AGENTS.md", "# Agents v0.19.0\n")
        .write("docs/adr/NUC.blobs", "blobs v0.19.0\n")
        .write("docs/adr/NUC-kept.md", "# NUC-kept\n")
        .write("docs/adr/NUC-changed.md", "# NUC-changed v0.19.0\n")
        .write("docs/adr/NUC-gone.md", "# NUC-gone\n")
        .write("scripts/check-docs.sh", "echo v0.19.0\n")
        .commit("Take up v0.19.0");
    bait.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&bait.checkout, &template, "v0.19.0");
    fetch_release(&bait.checkout, &template, "v0.20.0");
}

/// A project of v0.19.0 taking up v0.20.0, where both changed `docs/both.md` on lines far apart:
/// the state in which `nuc upgrade` runs `git merge-file` on the three blobs to decide whether it
/// lists the file (API-upgrade-leaves-clean-merges). The tree's `.gitattributes` of the bait names
/// the bait's filter and diff driver for the path, and its merge driver for every `*.md`.
fn upgradable_merging(bait: &Bait) {
    use support::upgrade::{fetch_release, template};
    let (old, new) = ("a\nb\nc\nd\ne\n", "A\nb\nc\nd\ne\n");
    let readme = "# NUC\n\n- **Template release:** v0.19.0 — this release.\n";
    let template = template(&[
        (
            "v0.19.0",
            &[("README.md", Some(readme)), ("docs/both.md", Some(old))],
        ),
        ("v0.20.0", &[("docs/both.md", Some(new))]),
    ]);
    bait.checkout
        .write(
            "README.md",
            "# Project\n\n- **Template release:** v0.19.0\n",
        )
        .write("docs/both.md", "a\nb\nc\nd\nE\n")
        .commit("Take up v0.19.0");
    bait.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&bait.checkout, &template, "v0.19.0");
    fetch_release(&bait.checkout, &template, "v0.20.0");
}

/// [`on_branch`] on a tree of the release given, from which a sensor reports.
fn on_release(bait: &Bait, release: &str) {
    on_branch(bait);
    bait.checkout.write(
        "README.md",
        &format!("# Fixture\n\n- **Template release:** {release}\n"),
    );
}

/// [`on_floor`], set up, with a line of `docs/budget.txt` above the count of `AGENTS.md`: the state
/// `nuc budget --lower` reads the items of and writes the list in; the bait's skill has no line, a
/// rise it names.
fn budget_cut(bait: &Bait) {
    on_floor(bait);
    bait.checkout
        .write("TEMPLATE-SETUP.md", "# Setup\n")
        .write("docs/budget.txt", "# The counts\n\n999 AGENTS.md\n");
}

/// The checkout on `main` in its setup: `TEMPLATE-SETUP.md` exists, so `nuc setup --open` runs
/// the rules on the view without it.
fn in_setup(bait: &Bait) {
    bait.checkout.write("TEMPLATE-SETUP.md", "# Setup\n");
}

/// [`in_setup`], the hooks out of every filter as [`hooks_unfiltered`] puts them, so that the rules
/// of `nuc setup --open` read the bait and report on it.
fn in_setup_unfiltered(bait: &Bait) {
    hooks_unfiltered(bait);
    in_setup(bait);
}

/// The checkout on `main` with the setup file and a backlog entry committed, and a signed commit on
/// top, so that `nuc setup --close` finds the commit of the setup file through a log that meets a
/// signature, lists what it added, and closes the setup.
fn closable(bait: &Bait) {
    bait.checkout
        .write("TEMPLATE-SETUP.md", "# Setup\n")
        .write("docs/backlog/entry.md", "# Entry\n")
        .commit("Template");
    signed_commit(bait);
}

/// [`on_release`] v0.19.0, from which every sensor reports.
fn on_floor(bait: &Bait) {
    on_release(bait, "v0.19.0");
}

/// [`diverged`], and `origin/main` adds a directory `d/` where the branch adds a file `d`: the
/// rebase stops on the conflict, and merge-ort moves a side to a path `d~<commit>` of its own
/// making, which only the attributes of `origin/main` give a filter, `conflict`.
fn conflicted(bait: &Bait) {
    let fixture = &bait.checkout;
    diverged(bait);
    fixture.write("d", "d\n").commit("add d");
    signed_with(bait, HAND_OFF);
    bait.git(&["switch", "-q", "main"]);
    let attributes = std::fs::read_to_string(fixture.root().join(".gitattributes"))
        .expect("the attributes read");
    fixture
        .write(
            ".gitattributes",
            &format!("{attributes}d~* filter=conflict\n"),
        )
        .write("d/x", "x\n")
        .commit("add d/x");
    bait.git(&["push", "-q", "origin", "main"]);
    bait.git(&["switch", "-q", "feat/work"]);
}

/// [`diverged`], and `origin/main` renames a note the branch changes, to a path only its own
/// attributes give the merge driver `renamed`.
fn renamed(bait: &Bait) {
    let fixture = &bait.checkout;
    bait.git(&["switch", "-q", "main"]);
    fixture.write("note.md", "note\n").commit("a note");
    bait.git(&["push", "-q", "origin", "main"]);
    diverged(bait);
    fixture.write("note.md", "branch note\n").commit("note");
    signed_with(bait, HAND_OFF);
    bait.git(&["switch", "-q", "main"]);
    bait.git(&["mv", "note.md", "moved.md"]);
    let attributes = std::fs::read_to_string(fixture.root().join(".gitattributes"))
        .expect("the attributes read");
    fixture
        .write("moved.md", "note\nmoved\n")
        .write(
            ".gitattributes",
            &format!("{attributes}moved.md merge=renamed\n"),
        )
        .commit("rename");
    bait.git(&["push", "-q", "origin", "main"]);
    bait.git(&["switch", "-q", "feat/work"]);
}

/// [`on_floor`], then a fixup on a branch of its own: `nuc gate --ci` judges it in-process, by
/// the git calls that resolve the range and read its subjects, on a commit that carries a
/// signature.
fn fixups_tree(bait: &Bait) {
    on_floor(bait);
    bait.checkout.commit("the rest");
    bait.git(&["switch", "-q", "-c", "fix/x"]);
    // A changed path, for the diff of the range to meet the bait on.
    bait.checkout
        .write("docs/notes.txt", "changed in the range\n")
        .commit("fixup! x");
    signed_commit(bait);
}

/// The ADR index of three sides beside the git directory, as git hands them to a merge driver.
fn index_sides(bait: &Bait) {
    let index = |rows: &str| format!("| ADR |\n|-----|\n| [first](first.md) |\n{rows}");
    bait.checkout
        .write(".git/adr-base", &index(""))
        .write(".git/adr-ours", &index("| [ours](ours.md) |\n"))
        .write(".git/adr-theirs", &index("| [theirs](theirs.md) |\n"));
}

/// The bait every subcommand of `nuc branch` refuses before it fetches: left out by a row that goes
/// past it.
const PAST_THE_TRANSPORT: &[&str] = &["submodule", "transport", "push-elsewhere"];

/// The bait a subcommand that writes the working tree refuses before it asks the transport: what is
/// left is the transport's.
const BEFORE_THE_TRANSPORT: &[&str] = &["submodule", "filter", "smudge-only", "attributes"];

/// [`PAST_THE_TRANSPORT`] and the filters that clean, which a subcommand that writes the working
/// tree refuses next.
const PAST_THE_FILTERS: &[&str] = &["submodule", "transport", "push-elsewhere", "filter"];

/// [`PAST_THE_FILTERS`] and the attributes outside the tree, whose untracked file a subcommand
/// refuses next: the filter that only smudges is the bait it meets.
const TO_THE_SMUDGE: &[&str] = &[
    "submodule",
    "transport",
    "push-elsewhere",
    "filter",
    "attributes",
];

/// [`PAST_THE_TRANSPORT`] and the signers, which `nuc branch claim` refuses before it pushes.
const PAST_THE_SIGNER: &[&str] = &[
    "submodule",
    "transport",
    "push-elsewhere",
    "signer",
    "show-signature",
];

/// Each bait `nuc branch ready` refuses before it rebases: what is left is what it runs through,
/// the template's driver of the ADR index, the bundle, and `submodule.recurse` among it.
const TO_THE_WRITE: &[&str] = &[
    "submodule",
    "transport",
    "push-elsewhere",
    "filter",
    "smudge-only",
    "merge",
    "attributes",
    "signer",
    "show-signature",
];

/// Each bait `nuc branch drop` refuses before it moves `main`: the merge drivers and the signers,
/// which it never refuses, stay.
const DROP_TO_THE_WRITE: &[&str] = &[
    "submodule",
    "transport",
    "push-elsewhere",
    "filter",
    "smudge-only",
    "attributes",
];

/// The bait a sensor refuses on the working tree before its diffs: what is left is what its diffs
/// and its status run through.
const WORKING_TREE: &[&str] = &["submodule", "filter", "smudge-only", "attributes", "diff"];

/// The ticket a claim claims, and the key of a refusal of the transport.
const TICKET: &str = "docs/plan/s/01-first.md";

/// Every command of `nuc`, each with the arguments and the git state that reach its git calls. A
/// row that spares bait shows what the command does past the refusal the full bait meets.
const ROWS: &[Row] = &[
    // `nuc check` refuses a hook of the tree under a filter, whatever its command; with the hooks
    // out of the tree's filter and no attributes outside the tree, it reads the bait and reports
    // on it.
    row(
        &["check"],
        on_main,
        &[],
        2,
        ".githooks/merge-adr-index: its attributes name a filter",
    ),
    Row {
        also: &[
            "\n.github/workflows/checks.yml: ",
            "\n.claude/skills/evil: ",
        ],
        after: notes_changed,
        ..row(
            &["check"],
            hooks_unfiltered,
            &["attributes"],
            1,
            "\ndocs/wide.md:",
        )
    },
    // An environment that names a driver, which `nuc`'s git would not see: not decided.
    Row {
        environment: true,
        ..row(
            &["check"],
            on_main,
            &[],
            2,
            "filter.envfilter.clean: configured by GIT_CONFIG_PARAMETERS, XDG_CONFIG_HOME in the \
             environment",
        )
    },
    row(
        &["check", "--format", "json"],
        hooks_unfiltered,
        &["attributes"],
        1,
        "\"docs/wide.md\"",
    ),
    row(&["hook", "pre-commit"], on_branch, &[], 4, ""),
    row(
        &["hook", "pre-merge-commit"],
        on_branch,
        &[],
        1,
        "[hook/merge-on-feat:feat]",
    ),
    // A checked-out submodule leaves the working tree undecided: the checks run, exit 3, with the
    // notice that names it. Spared the submodule, with an untracked file beside the bait's
    // filter, the filter stays unrun while the uncommitted path is read, and the push is refused
    // for it, exit 1
    // (API-pre-push-names-uncommitted-paths).
    Row {
        input: Input::Push,
        also: &["the submodule sub is checked out"],
        ..row(
            &["hook", "pre-push", "origin", "url"],
            on_branch,
            &[],
            3,
            "pre-push: the checks judge the working tree",
        )
    },
    Row {
        input: Input::Push,
        also: &["notes-new.txt"],
        ..row(
            &["hook", "pre-push", "origin", "url"],
            uncommitted,
            &["submodule"],
            1,
            "[hook/push-checks:dirty]",
        )
    },
    // A tree recorded green skips the checks, exit 0, unless the environment names a driver the
    // status would run: then the hook takes the tree as undecided and its checks run, exit 3, with
    // the notice that says why.
    Row {
        input: Input::Push,
        ..row(
            &["hook", "pre-push", "origin", "url"],
            recorded,
            &["submodule", "attributes"],
            0,
            "pre-push: the checks passed on this tree before; not run again.",
        )
    },
    Row {
        input: Input::Push,
        environment: true,
        ..row(
            &["hook", "pre-push", "origin", "url"],
            recorded,
            &["submodule", "attributes"],
            3,
            "pre-push: the checks judge the working tree",
        )
    },
    Row {
        input: Input::Update,
        ..row(
            &["hook", "reference-transaction", "prepared"],
            on_branch,
            &[],
            0,
            "",
        )
    },
    row(
        &[
            "hook",
            "merge-adr-index",
            ".git/adr-base",
            ".git/adr-ours",
            ".git/adr-theirs",
        ],
        index_sides,
        &[],
        0,
        "",
    ),
    row(
        &["measure", "--transcripts", ".git/transcripts"],
        on_branch,
        &[],
        2,
        "no request of the harness on the branch feat/work",
    ),
    row(
        &["sense", "action-refs"],
        on_branch,
        &[],
        0,
        "Action references sensor: 0 on a major tag",
    ),
    row(
        &["sense", "backlog"],
        on_branch,
        &[],
        0,
        "- docs/backlog/an-entry.md — An entry (on feat/work)",
    ),
    row(
        &["sense", "binding-adrs", "main", "feat/work"],
        on_branch,
        &[],
        0,
        "5 path(s) changed",
    ),
    row(
        &["sense", "binding-adrs", "main"],
        on_branch,
        &[],
        2,
        "AGENTS.md: changed in the working tree under a filter",
    ),
    row(
        &["sense", "plain-rules", "main", "feat/work"],
        on_branch,
        &[],
        2,
        "through diff.external — not decided [sense/plain-rules:driver]",
    ),
    row(
        &["sense", "plain-rules", "main", "feat/work"],
        on_branch,
        &["diff"],
        0,
        "no long sentence",
    ),
    row(
        &["sense", "plain-rules", "main"],
        on_branch,
        &["diff"],
        2,
        "[sense/plain-rules:filter]",
    ),
    row(
        &["sense", "binding-adrs", "main"],
        on_branch,
        WORKING_TREE,
        0,
        "..working tree): 5 path(s) changed",
    ),
    row(
        &["sense", "plain-rules", "main"],
        on_branch,
        WORKING_TREE,
        0,
        "..working tree): 1 to read on the lines the change adds",
    ),
    row(
        &["sense", "tests-kept", "main"],
        on_branch,
        WORKING_TREE,
        0,
        "Tests kept sensor",
    ),
    Row {
        environment: true,
        ..row(
            &["sense", "plain-rules", "main", "feat/work"],
            on_branch,
            &["diff"],
            2,
            "[sense/plain-rules:environment]",
        )
    },
    Row {
        environment: true,
        ..row(
            &["sense", "binding-adrs", "main", "feat/work"],
            on_branch,
            &[],
            2,
            "[sense/binding-adrs:environment]",
        )
    },
    row(
        &["sense", "citations"],
        on_branch,
        &[],
        0,
        "Citations sensor: the files whose Verifies: markers cite each of the",
    ),
    row(
        &["sense", "plan-frontier"],
        on_branch,
        &[],
        0,
        "Plan frontier sensor: no open tickets",
    ),
    row(
        &["sense", "release-notes"],
        on_floor,
        &[],
        0,
        "Release notes sensor: no tag v* is reachable",
    ),
    row(
        &["sense", "adr-text", "main", "feat/work"],
        on_branch,
        &[],
        0,
        "ADR text sensor (",
    ),
    row(
        &["sense", "review-binding", "main", "feat/work"],
        on_branch,
        &[],
        0,
        "Review binding sensor: 2 commits since",
    ),
    row(
        &["sense", "revision-due"],
        on_branch,
        &[],
        2,
        "[sense/revision-due:driver]",
    ),
    row(
        &["sense", "revision-due"],
        on_branch,
        &["diff"],
        0,
        "2 of 9 changes outside docs/",
    ),
    // Where the PATH holds a gh, it resolves no repository of the bait, whose remote is no host of
    // GitHub, and the git it asks runs no bait; where it holds none, the row decides nothing of
    // gh (SEC-checks-and-gh-spawned-directly §12).
    row(
        &["sense", "repo-settings"],
        on_branch,
        &[],
        2,
        "[sense/repo-settings:",
    ),
    row(
        &["sense", "rule-load"],
        on_floor,
        &[],
        0,
        "Rule load sensor: a session starts from",
    ),
    row(
        &["sense", "tests-kept", "main", "feat/work"],
        on_branch,
        &[],
        2,
        "[sense/tests-kept:driver]",
    ),
    row(
        &["sense", "tests-kept", "main", "feat/work"],
        on_branch,
        &["diff"],
        0,
        "Tests kept sensor",
    ),
    row(
        &["sense", "tests-kept", "main"],
        on_branch,
        &[],
        2,
        "[sense/tests-kept:driver]",
    ),
    row(
        &["sense", "work-measures"],
        on_floor,
        &[],
        0,
        "Work measures sensor: no merge on main",
    ),
    // `nuc gate` runs the list it carries in-process and the checks `nuc.toml` declares, which
    // Q-7 leaves to it; the bait's `nuc.toml` declares none, so the list reads the bait, fails on
    // its findings, and runs none of it. `--changed` changes nothing, and `--findings` only the
    // lines the report shows (API-gate-findings-shows-sensor-findings).
    row(
        &["gate"],
        on_branch,
        &[],
        1,
        "\nFAILED:\n  - Documentation consistency\n",
    ),
    row(
        &["gate", "--changed"],
        on_branch,
        &[],
        1,
        "\nFAILED:\n  - Documentation consistency\n",
    ),
    row(
        &["gate", "--findings"],
        on_branch,
        &[],
        1,
        "\nFAILED:\n  - Documentation consistency\n",
    ),
    // Without a filter, `nuc gate --ci` judges the range by git calls of its own, on a commit that
    // carries a signature.
    Row {
        also: &["nuc gate judged the pull request into main in-process"],
        ..row(
            &["gate", "--ci", "main", "HEAD~2", "HEAD"],
            fixups_tree,
            &["filter", "smudge-only", "attributes"],
            1,
            "[history/fixups:fixup]",
        )
    },
    row(
        &["branch", "drop"],
        merged,
        &[],
        2,
        "[branch/drop:submodule]",
    ),
    row(
        &["branch", "drop"],
        merged,
        BEFORE_THE_TRANSPORT,
        2,
        "[branch/drop:transport]",
    ),
    row(
        &["branch", "drop"],
        merged,
        PAST_THE_TRANSPORT,
        2,
        "[branch/drop:filter]",
    ),
    row(
        &["branch", "drop"],
        merged,
        PAST_THE_FILTERS,
        1,
        "the working tree has changes or untracked files",
    ),
    row(
        &["branch", "drop"],
        merged,
        TO_THE_SMUDGE,
        2,
        "docs/notes.txt: its attributes name an active filter",
    ),
    row(
        &["branch", "drop"],
        merged,
        DROP_TO_THE_WRITE,
        0,
        "drop-merged-branch: main took up origin/main.",
    ),
    Row {
        environment: true,
        ..row(
            &["branch", "drop"],
            merged,
            DROP_TO_THE_WRITE,
            2,
            "[branch/drop:environment]",
        )
    },
    row(
        &["branch", "handoff", "draft.md"],
        drafted,
        &[],
        0,
        "handoff: ",
    ),
    row(
        &["branch", "ready"],
        diverged,
        &[],
        2,
        "[branch/ready:submodule]",
    ),
    row(
        &["branch", "ready"],
        diverged,
        BEFORE_THE_TRANSPORT,
        2,
        "[branch/ready:transport]",
    ),
    row(
        &["branch", "ready"],
        diverged,
        PAST_THE_TRANSPORT,
        2,
        "[branch/ready:filter]",
    ),
    row(
        &["branch", "ready"],
        diverged,
        TO_THE_SMUDGE,
        2,
        "[branch/ready:filter]",
    ),
    row(
        &["branch", "ready"],
        diverged,
        &[
            "submodule",
            "transport",
            "push-elsewhere",
            "filter",
            "smudge-only",
            "attributes",
        ],
        2,
        "[branch/ready:driver]",
    ),
    row(
        &["branch", "ready"],
        diverged,
        &[
            "submodule",
            "transport",
            "push-elsewhere",
            "filter",
            "smudge-only",
            "attributes",
            "merge",
        ],
        2,
        "[branch/ready:sign]",
    ),
    row(
        &["branch", "ready"],
        diverged,
        TO_THE_WRITE,
        0,
        "ready-for-main: feat/work is rebased onto origin/main.",
    ),
    // An environment whose drivers the status would run, which `nuc`'s git does not see.
    Row {
        environment: true,
        ..row(
            &["branch", "ready"],
            diverged,
            TO_THE_WRITE,
            2,
            "filter.envfilter.clean: configured by GIT_CONFIG_PARAMETERS, XDG_CONFIG_HOME in the \
             environment, which the bash's git reads and nuc's does not — not decided \
             [branch/ready:environment]",
        )
    },
    row(
        &["branch", "ready"],
        conflicted,
        TO_THE_WRITE,
        1,
        "the rebase onto origin/main stopped",
    ),
    row(
        &["branch", "ready"],
        renamed,
        TO_THE_WRITE,
        2,
        "moved.md: its attributes name the merge driver 'renamed'",
    ),
    Row {
        also: &["core.sshcommand: the local configuration names a command"],
        ..row(
            &["branch", "claim", TICKET, "origin"],
            claimable,
            &[],
            2,
            "[branch/claim:transport]",
        )
    },
    Row {
        also: &[".pushinsteadof: the local configuration names a command, a rewrite, or a route"],
        ..row(
            &["branch", "claim", TICKET, "origin"],
            claimable,
            &["submodule", "transport"],
            2,
            "[branch/claim:transport]",
        )
    },
    row(
        &["branch", "claim", TICKET, "origin"],
        claimable,
        PAST_THE_TRANSPORT,
        2,
        "[branch/claim:sign]",
    ),
    row(
        &["branch", "claim", TICKET, "origin"],
        claimable,
        PAST_THE_SIGNER,
        0,
        "ticket/s/01-first",
    ),
    // A remote `.git/remotes/` defines, whose second URL lies elsewhere.
    Row {
        also: &["foo: a remote the file .git/remotes/foo defines, whose URL"],
        ..row(
            &["branch", "claim", TICKET, "foo"],
            claimable,
            PAST_THE_TRANSPORT,
            2,
            "[branch/claim:transport]",
        )
    },
    // A remote `.git/branches/` defines, whose URL lies elsewhere.
    Row {
        also: &["bar: a remote the file .git/branches/bar defines, whose URL"],
        ..row(
            &["branch", "claim", TICKET, "bar"],
            claimable,
            PAST_THE_TRANSPORT,
            2,
            "[branch/claim:transport]",
        )
    },
    // A name with a directory separator is a path to git, which reads no file of the git
    // directory for it: no message names the file `.git/remotes/a/b`.
    row(
        &["branch", "claim", TICKET, "a/b"],
        claimable_by_path,
        PAST_THE_TRANSPORT,
        1,
        "fatal: 'a/b' does not appear to be a git repository",
    ),
    // A remote only a fetch refspec names, which no file defines: no message names a file.
    row(
        &["branch", "claim", TICKET, "baz"],
        claimable_by_refspec,
        PAST_THE_TRANSPORT,
        1,
        "fatal: 'baz' does not appear to be a git repository",
    ),
    row(
        &["upgrade", "v0.20.0"],
        upgradable,
        &[],
        2,
        "[upgrade/run:changed]",
    ),
    row(
        &["upgrade", "v0.20.0"],
        upgradable,
        &["submodule", "attributes"],
        1,
        "5 written, 1 deleted, 1 listed",
    ),
    // A file both sides changed, merged on its blobs: no driver its attributes name runs.
    row(
        &["upgrade", "v0.20.0"],
        upgradable_merging,
        &["submodule", "attributes"],
        1,
        "docs/both.md: upgrade/file:",
    ),
    Row {
        environment: true,
        ..row(
            &["upgrade", "v0.20.0"],
            upgradable,
            &["submodule", "attributes"],
            2,
            "[upgrade/run:changed]",
        )
    },
    // `nuc remap` lists and reads the tree through git and runs nothing of it. Its map moves
    // nothing, which its closing line says (API-remap-lists-what-it-leaves §5).
    row(
        &["remap", "remap.map"],
        remappable,
        &[],
        0,
        "remap: nothing to move",
    ),
    // `nuc blobs` hashes the base through git, refusing a file under the bait's filter, and runs
    // nothing of it (API-blob-lists-pinned-at-floor).
    row(
        &["blobs", "docs/adr/NUC.blobs"],
        based,
        &[],
        2,
        "[blobs/run:hash]",
    ),
    // `nuc budget --lower` reads the README and nuc.toml as `nuc check` does and runs nothing of
    // the tree; the bait has no TEMPLATE-SETUP.md, so it refuses before it reads the list
    // (API-budget-silent-on-derived-trees).
    row(
        &["budget", "--lower"],
        on_main,
        &[],
        2,
        "[budget/run:template]",
    ),
    row(
        &["budget", "--lower"],
        budget_cut,
        &[],
        1,
        "docs/budget.txt written",
    ),
    // `nuc setup --open` runs the rules of `nuc check` on the view without the setup file, and
    // runs nothing of the tree (API-close-always-removes-budget-list).
    row(
        &["setup", "--open"],
        in_setup,
        &[],
        2,
        ".githooks/merge-adr-index: its attributes name a filter",
    ),
    row(
        &["setup", "--open"],
        in_setup_unfiltered,
        &["attributes"],
        0,
        "\n  - docs/wide.md:",
    ),
    // `nuc setup --close` reads the commit of the setup file and what it added through git, and
    // runs nothing of the tree (API-close-always-removes-budget-list).
    row(
        &["setup", "--close"],
        closable,
        &[],
        0,
        "  removed: docs/backlog/entry.md\n",
    ),
    row(
        &["explain", "docs/template-release"],
        on_main,
        &[],
        0,
        "docs/template-release",
    ),
    row(&["--version"], on_main, &[], 0, "nuc "),
];

/// A row without standard input.
const fn row(
    args: &'static [&'static str],
    state: State,
    spared: &'static [&'static str],
    exit: i32,
    answer: &'static str,
) -> Row {
    Row {
        args,
        state,
        spared,
        input: Input::None,
        exit,
        answer,
        also: &[],
        after: untouched,
        environment: false,
    }
}

/// The row run on a bait repository of its own: its exit, its standard output and error, and what
/// the bait left behind.
fn run_row(index: usize, row: &Row) -> (Option<i32>, String, String, Vec<String>) {
    let bait = Bait::new(&format!("bait-{index}"));
    (row.state)(&bait);
    let head = |rev: &str| {
        stdout(&bait.checkout.git(&["rev-parse", rev]))
            .trim()
            .to_owned()
    };
    let zero = "0".repeat(40);
    let input = match row.input {
        Input::None => String::new(),
        Input::Push => format!(
            "refs/heads/feat/work {} refs/heads/feat/work {zero}\n",
            head("HEAD")
        ),
        Input::Update => format!("{zero} {} refs/heads/x\n", head("HEAD")),
    };
    std::fs::create_dir_all(bait.checkout.root().join(".git/transcripts"))
        .expect("the transcripts' directory is created");
    bait.arm(row.spared);
    (row.after)(&bait);
    let mut command = std::process::Command::new(support::NUC);
    support::cleared(&mut command);
    if row.environment {
        command.envs(environment(&bait));
    }
    let mut child = command
        .current_dir(bait.checkout.root())
        .args(row.args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("nuc runs");
    {
        use std::io::Write;
        let mut stdin = child.stdin.take().expect("a standard input");
        // A `nuc` that ends before it reads its input closed the pipe: its exit decides.
        let _ = stdin.write_all(input.as_bytes());
    }
    let output = child.wait_with_output().expect("nuc ends");
    (
        output.status.code(),
        stdout(&output),
        stderr(&output),
        bait.ran(),
    )
}

/// The variables of an environment that names drivers of its own, which `nuc` reads and never
/// passes on: an `XDG_CONFIG_HOME` whose configuration names an attributes file, whose macro gives
/// every path a filter that cleans and smudges, a diff driver, and a merge driver, each of which
/// that configuration gives a command, and a
/// `GIT_CONFIG_PARAMETERS` that takes the repository's filter away.
fn environment(bait: &Bait) -> Vec<(String, String)> {
    let xdg = bait.remote.root().join(".git/xdg");
    let attributes = xdg.join("git/attributes");
    std::fs::create_dir_all(xdg.join("git")).expect("the directory is created");
    std::fs::write(
        &attributes,
        "[attr]envbait filter=envfilter diff=envdiff merge=envmerge\n* envbait\n",
    )
    .expect("the attributes are written");
    std::fs::write(
        xdg.join("git/config"),
        format!(
            "[core]\n\tattributesFile = {}\n[filter \"envfilter\"]\n\tclean = {}\n\tsmudge = {}\n\
             [diff \"envdiff\"]\n\ttextconv = {}\n[merge \"envmerge\"]\n\tdriver = {}\n",
            support::bait::shell_path(&attributes),
            bait.run("envfilter.clean").replace('"', "\\\""),
            bait.run("envfilter.smudge").replace('"', "\\\""),
            bait.run("envdiff.textconv").replace('"', "\\\""),
            bait.run("envmerge.driver").replace('"', "\\\""),
        ),
    )
    .expect("the configuration is written");
    vec![
        (
            "XDG_CONFIG_HOME".to_owned(),
            support::bait::shell_path(&xdg),
        ),
        (
            "GIT_CONFIG_PARAMETERS".to_owned(),
            "'filter.canary.process'=''".to_owned(),
        ),
    ]
}

/// The name of a row's command: the top-level command, with its subcommand, hook, or sensor where
/// it takes one.
fn command_of(args: &[&str]) -> String {
    match args {
        [command @ ("hook" | "sense" | "branch"), name, ..] => format!("{command} {name}"),
        [command, ..] => (*command).to_owned(),
        [] => String::new(),
    }
}

/// Every row of the table on a bait repository of its own: each first ends as the row says, with
/// its answer, and then has left no canary and started no maintenance (Q-7).
/// Verifies: Q-7, SEC-repository-commands-neutralized-in-submodules
/// Verifies: API-pre-push-names-uncommitted-paths
#[cfg(unix)]
#[test]
fn every_command_runs_no_bait_of_the_repository() {
    let failed = in_parallel(ROWS.iter().enumerate().collect());
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// The failures of the rows, each run on a thread of a few, each row on a bait repository of its
/// own, in the order of the table.
fn in_parallel(rows: Vec<(usize, &Row)>) -> Vec<String> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    let mut failed: Vec<(usize, Vec<String>)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut found = Vec::new();
                    loop {
                        let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(index, row)) = rows.get(at) else {
                            return found;
                        };
                        // A fixture that cannot be built fails its row, not the others.
                        let failures = std::panic::catch_unwind(|| failure(index, row))
                            .unwrap_or_else(|_| vec![format!("row {index} panicked")]);
                        found.push((index, failures));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("a row's thread ends"))
            .collect()
    });
    failed.sort_by_key(|(index, _)| *index);
    failed.into_iter().flat_map(|(_, found)| found).collect()
}

/// `nuc check` on the bait repository on Windows: it reads the bait, and runs none of it (Q-7). The
/// other rows run on Unix alone. Their programs are shell scripts made executable by a Unix mode,
/// and no one has run the rows of `nuc branch` and `nuc hook` under git for Windows, whose
/// neutralized keys differ (`core.hooksPath=NUL`).
/// Verifies: Q-7
#[cfg(not(unix))]
#[test]
fn no_content_of_the_tree_is_run() {
    let failed = in_parallel(
        ROWS.iter()
            .enumerate()
            .filter(|(_, row)| row.args[0] == "check")
            .collect(),
    );
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// What went wrong with the row, run on a bait repository of its own: an exit or an answer other
/// than the row's, and any bait it ran.
fn failure(index: usize, row: &Row) -> Vec<String> {
    let (code, out, err, ran) = run_row(index, row);
    let name = format!("nuc {} (sparing {:?})", row.args.join(" "), row.spared);
    let mut failed = Vec::new();
    let shows = |part: &str| out.contains(part) || err.contains(part);
    let answered = if row.answer.is_empty() {
        out.is_empty() && err.is_empty()
    } else {
        shows(row.answer)
    } && row.also.iter().all(|part| shows(part));
    if code != Some(row.exit) || !answered {
        failed.push(format!(
            "{name}: exit {code:?} where the row expects {}, with {:?} and {:?}:\n{out}{err}",
            row.exit, row.answer, row.also
        ));
    }
    if !ran.is_empty() {
        failed.push(format!("{name} ran bait of the repository: {ran:?}"));
    }
    failed
}

/// Every command `nuc` knows has a row: each top-level command its usage names or its dispatch
/// matches, each subcommand of `nuc branch`, each sensor of `nuc sense`, and each hook of
/// `nuc hook`.
#[test]
fn every_command_has_a_row() {
    let usage = support::cleared(&mut std::process::Command::new(support::NUC))
        .output()
        .expect("nuc runs");
    let usage = stderr(&usage);
    let mut commands: Vec<String> = usage
        .split(" | ")
        .filter_map(|form| form.split("nuc ").nth(1))
        .filter_map(|form| form.split_whitespace().next())
        .filter(|command| !["hook", "sense", "branch"].contains(command))
        .map(str::to_owned)
        .collect();
    assert!(
        commands.contains(&"check".to_owned()) && commands.contains(&"upgrade".to_owned()),
        "the usage names no command: {usage}"
    );
    // A command the dispatch knows, whether or not the usage names it.
    commands.extend(
        dispatched()
            .into_iter()
            .filter(|command| !["hook", "sense", "branch"].contains(&command.as_str())),
    );
    commands.sort();
    commands.dedup();
    commands.extend(
        nuc::branch::ALL
            .iter()
            .map(|command| format!("branch {}", command.name)),
    );
    commands.extend(
        nuc::sense::ALL
            .iter()
            .map(|sensor| format!("sense {}", sensor.name)),
    );
    commands.extend(hooks().into_iter().map(|hook| format!("hook {hook}")));
    let rows: Vec<String> = ROWS.iter().map(|row| command_of(row.args)).collect();
    let missing: Vec<&String> = commands
        .iter()
        .filter(|command| !rows.contains(command))
        .collect();
    assert!(missing.is_empty(), "no row runs nuc {missing:?}");
}

/// The top-level commands the dispatch of `src/shell/mod.rs` matches, each arm of its `run` that
/// opens with a word.
fn dispatched() -> Vec<String> {
    let source = std::fs::read_to_string(support::sources::root().join("src/shell/mod.rs"))
        .expect("src/shell/mod.rs reads");
    let dispatch = source
        .split_once("match args.as_slice() {")
        .and_then(|(_, rest)| {
            let end = rest
                .lines()
                .position(|line| line.trim() == "_ => Err(usage()),")?;
            Some(rest.lines().take(end).collect::<Vec<_>>().join("\n"))
        })
        .expect("src/shell/mod.rs holds the dispatch");
    let commands: Vec<String> = dispatch
        .lines()
        .filter_map(|line| line.trim().strip_prefix("[\""))
        .filter_map(|line| line.split_once('"'))
        .map(|(command, _)| command.to_owned())
        .collect();
    assert!(
        commands.contains(&"--version".to_owned()),
        "no command in the dispatch"
    );
    commands
}

/// The hooks `nuc hook` knows, as the table of `src/shell/hook.rs` names them, the one list its
/// dispatch reads.
fn hooks() -> Vec<String> {
    let source = std::fs::read_to_string(support::sources::root().join("src/shell/hook.rs"))
        .expect("src/shell/hook.rs reads");
    let table = source
        .split_once("const HOOKS: &[(&str, Run)] = &[")
        .and_then(|(_, rest)| rest.split_once("];"))
        .map(|(table, _)| table)
        .expect("src/shell/hook.rs holds the table of the hooks");
    let hooks: Vec<String> = table
        .lines()
        .filter_map(|line| line.trim().strip_prefix("(\""))
        .filter_map(|line| line.split_once('"'))
        .map(|(name, _)| name.to_owned())
        .collect();
    assert!(
        hooks.contains(&"pre-commit".to_owned()),
        "no hook in the table"
    );
    hooks
}

/// The bait is live: git itself, without the keys and the flags `nuc` passes, runs a filter, a diff
/// driver, the monitor, the hooks, and the transport's command of the repository the table's rows
/// run on, so that a row whose `nuc` passed them on would create the canary.
#[cfg(unix)]
#[test]
fn git_alone_runs_the_bait() {
    let bait = Bait::new("bait-live");
    on_branch(&bait);
    bait.arm(&[]);
    let git = |args: &[&str], input: &str| {
        // Run as the user's git runs, whatever it answers.
        use std::io::Write;
        let mut child = support::cleared(&mut std::process::Command::new("git"))
            .arg("-C")
            .arg(bait.checkout.root())
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("git runs");
        let _ = child
            .stdin
            .take()
            .expect("a standard input")
            .write_all(input.as_bytes());
        child.wait_with_output().expect("git ends")
    };
    git(&["status", "--porcelain"], "");
    // Past the process filter, which fails as the bait's script answers no greeting.
    let past = [
        "-c",
        "filter.canary.process=",
        "-c",
        "filter.canary.required=false",
    ];
    git(&[&past[..], &["diff", "main", "feat/work"]].concat(), "");
    git(&["log", "-1", "feat/work"], "");
    git(&["fetch", "-q", "origin"], "");
    git(&["commit", "-q", "--allow-empty", "-m", "signed"], "");
    git(
        &[
            "-c",
            "gpg.format=ssh",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "signed by ssh",
        ],
        "",
    );
    git(
        &[
            "-c",
            "gpg.format=ssh",
            "-c",
            "gpg.ssh.defaultKeyCommand=",
            "-c",
            "user.signingKey=key::ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBait",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "signed by an ssh key",
        ],
        "",
    );
    git(&["checkout", "main", "--", "docs/notes.txt"], "");
    git(
        &["-c", "credential.helper=", "credential", "fill"],
        "protocol=https\nhost=example.invalid\n\n",
    );
    let ran = bait.ran().join("\n");
    let mut labels = vec![
        "core.fsmonitor",
        "filter.canary.",
        "diff.canary.command",
        "gpg.program --keyid-format=long --status-fd=1 --verify",
        "remote.origin.uploadpack",
        "a fetch took up the bundle of fetch.bundleURI",
        "gpg.program --status-fd=2 -bsau",
        "gpg.ssh.defaultKeyCommand",
        "gpg.ssh.program -Y sign",
        "core.askPass",
        ".githooks/pre-commit",
    ];
    // git runs a hook the configuration defines from 2.54.0 on.
    if git_at_least(2, 54) {
        labels.push("hook.bait.command");
    }
    for label in labels {
        assert!(ran.contains(label), "git ran no {label}:\n{ran}");
    }
}

/// Whether the git on the `PATH` is at least `major.minor`.
#[cfg(unix)]
fn git_at_least(major: u64, minor: u64) -> bool {
    let version = support::cleared(&mut std::process::Command::new("git"))
        .arg("--version")
        .output()
        .expect("git runs");
    let version = stdout(&version);
    let mut numbers = version
        .trim()
        .trim_start_matches("git version ")
        .split(['.', ' '])
        .map(|part| part.parse::<u64>().unwrap_or(0));
    let found = (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0));
    found >= (major, minor)
}

/// `nuc check` in a network namespace of its own, under the cleared environment, with the
/// current user mapped so that git sees the fixture owned by whoever runs it.
#[cfg(target_os = "linux")]
fn offline(fixture: &support::Fixture, args: &[&str]) -> std::process::Output {
    support::cleared(&mut std::process::Command::new("unshare"))
        .args(["--net", "--map-current-user", "--"])
        .arg(support::NUC)
        .args(args)
        .current_dir(fixture.root())
        .output()
        .expect("unshare runs")
}

#[cfg(target_os = "linux")]
#[test]
fn the_network_blocked_changes_nothing() {
    // The namespace holds no device but loopback: what runs in it reaches no network.
    let probe = support::cleared(&mut std::process::Command::new("unshare"))
        .args([
            "--net",
            "--map-current-user",
            "--",
            "cat",
            "/proc/self/net/dev",
        ])
        .output()
        .expect("unshare runs");
    assert!(
        probe.status.success(),
        "no network namespace could be made, so the network cannot be blocked here: {}",
        stderr(&probe)
    );
    let devices: Vec<String> = stdout(&probe)
        .lines()
        .skip(2)
        .filter_map(|line| line.split(':').next())
        .map(|name| name.trim().to_owned())
        .collect();
    assert_eq!(devices, ["lo"], "the namespace has a network device");
    let bait = Bait::new("isolation-offline");
    hooks_unfiltered(&bait);
    bait.arm(&["attributes"]);
    let fixture = &bait.checkout;
    let online = fixture.nuc(&["check"]);
    let blocked = offline(fixture, &["check"]);
    assert_eq!(online.status.code(), Some(1), "{}", stderr(&online));
    assert_eq!(
        blocked.status.code(),
        online.status.code(),
        "{}",
        stderr(&blocked)
    );
    assert_eq!(stdout(&blocked), stdout(&online));
    assert_eq!(stderr(&blocked), stderr(&online));
    assert_eq!(bait.ran(), Vec::<String>::new(), "nuc check ran a bait");
}

/// Verifies: API-upgrade-leaves-clean-merges, Q-8
#[cfg(unix)]
#[test]
fn upgrade_refuses_a_symbolic_link_above_a_path_it_writes() {
    use support::upgrade::{UPGRADE_TOML, fetch_release, two_releases};
    let template = two_releases();
    let outside = support::Fixture::new("upgrade-outside");
    outside.write("adr/keep.md", "outside\n");
    let readme = "# Project\n\n- **Template release:** v0.19.0\n";
    let project = support::Fixture::project("upgrade-link", UPGRADE_TOML, readme);
    project.write(".gitignore", "/docs\n").commit("Ignore docs");
    std::os::unix::fs::symlink(outside.root(), project.root().join("docs")).expect("linked");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.19.0");
    fetch_release(&project, &template, "v0.20.0");
    let before = support::snapshot(outside.root());
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).trim_end().ends_with("[upgrade/run:path]"),
        "{}",
        stderr(&output)
    );
    assert_eq!(support::snapshot(outside.root()), before);
    assert!(!project.root().join("AGENTS.md").exists());
}

/// Verifies: API-upgrade-leaves-clean-merges, Q-8
#[test]
fn upgrade_refuses_a_template_tree_entry_that_names_dot_git_or_leaves_the_tree() {
    use support::upgrade::{derived, fetch_release, two_releases};
    // Trees git would not build from a working tree: v0.20.0 with an entry `<name>/config`, where a
    // file system reads the name as `.git` or a way out of the tree.
    for name in [".git", "GIT~1", "..", "a\\b"] {
        let template = two_releases();
        let blob = support::stdout(&template.git_with_input(
            &["hash-object", "-w", "--stdin"],
            b"[core]\n\thooksPath = /tmp/evil\n",
        ));
        let inner = support::stdout(&template.git_with_input(
            &["mktree"],
            format!("100644 blob {}\tconfig\n", blob.trim()).as_bytes(),
        ));
        let mut listing = support::stdout(&template.git(&["ls-tree", "v0.20.0^{tree}"]));
        listing.push_str(&format!("040000 tree {}\t{name}\n", inner.trim()));
        let tree = support::stdout(&template.git_with_input(&["mktree"], listing.as_bytes()));
        let commit = support::stdout(&template.git(&[
            "commit-tree",
            tree.trim(),
            "-p",
            "v0.20.0^{commit}",
            "-m",
            "v0.20.1",
        ]));
        template.git(&["tag", "-a", "-m", "NUC v0.20.1", "v0.20.1", commit.trim()]);
        let project = derived(&template);
        fetch_release(&project, &template, "v0.20.1");
        let config = std::fs::read(project.root().join(".git/config")).expect("read");
        let status = stdout(&project.git(&["status", "--porcelain"]));
        let output = project.nuc(&["upgrade", "v0.20.1"]);
        assert_eq!(output.status.code(), Some(2), "{name}: {}", stderr(&output));
        assert!(
            stderr(&output).trim_end().ends_with("[upgrade/run:path]"),
            "{name}: {}",
            stderr(&output)
        );
        assert_eq!(
            std::fs::read(project.root().join(".git/config")).expect("read"),
            config
        );
        assert_eq!(stdout(&project.git(&["status", "--porcelain"])), status);
    }
}

/// Verifies: API-upgrade-leaves-clean-merges, Q-8
#[cfg(unix)]
#[test]
fn upgrade_writes_no_byte_through_a_hard_link_to_a_file_outside() {
    use support::upgrade::{derived, two_releases};
    let template = two_releases();
    let project = derived(&template);
    let outside = support::Fixture::new("upgrade-hard-link");
    outside.write("agents.md", "# Agents v0.19.0\n");
    let agents = project.root().join("AGENTS.md");
    std::fs::remove_file(&agents).expect("removed");
    std::fs::hard_link(outside.root().join("agents.md"), &agents).expect("linked");
    let output = project.nuc(&["upgrade", "v0.20.0"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        std::fs::read_to_string(outside.root().join("agents.md")).expect("read"),
        "# Agents v0.19.0\n"
    );
    assert_eq!(
        std::fs::read_to_string(&agents).expect("read"),
        "# Agents v0.20.0\n"
    );
}

/// The deletion of the budget list from a project without `TEMPLATE-SETUP.md` at a take-up
/// removes the entry in the working tree alone: a hard link there
/// to a file outside the repository goes, and the file outside keeps its bytes.
/// Verifies: API-upgrade-leaves-clean-merges, Q-8
#[cfg(unix)]
#[test]
fn upgrade_deletes_the_budget_list_and_nothing_outside() {
    use support::upgrade::{UPGRADE_TOML, fetch_release, template};
    let readme = "# NUC\n\n- **Template release:** v0.21.0 — this release.\n";
    let template = template(&[
        (
            "v0.21.0",
            &[
                ("README.md", Some(readme)),
                ("docs/budget.txt", Some("AGENTS.md 1\n")),
            ],
        ),
        ("v0.22.0", &[("AGENTS.md", Some("# Agents v0.22.0\n"))]),
    ]);
    let outside = support::Fixture::new("upgrade-budget-outside");
    outside.write("budget.txt", "AGENTS.md 1\n");
    let project = support::Fixture::project(
        "upgrade-budget-hard-link",
        UPGRADE_TOML,
        "# Project\n\n- **Template release:** v0.21.0\n",
    );
    std::fs::create_dir_all(project.root().join("docs")).expect("the directory");
    std::fs::hard_link(
        outside.root().join("budget.txt"),
        project.root().join("docs/budget.txt"),
    )
    .expect("linked");
    project.commit("Take up v0.21.0");
    project.git(&["switch", "-q", "-c", "feat/take-up"]);
    fetch_release(&project, &template, "v0.21.0");
    fetch_release(&project, &template, "v0.22.0");
    let before = support::snapshot(outside.root());
    let output = project.nuc(&["upgrade", "v0.22.0"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!project.root().join("docs/budget.txt").exists());
    assert_eq!(support::snapshot(outside.root()), before);
    assert_eq!(
        std::fs::read_to_string(outside.root().join("budget.txt")).expect("read"),
        "AGENTS.md 1\n"
    );
}

/// Verifies: API-upgrade-leaves-clean-merges, Q-9
#[test]
fn upgrade_leaves_a_decoy_in_the_environment_untouched() {
    use support::upgrade::{derived, two_releases};
    // A decoy a leak would take up as well: a derived project on a branch of its own, both tags
    // fetched, so that its snapshot decides and not only a refusal on `main`. A commit of its own
    // sets its HEAD, index, and tree apart from the project's, which the fixtures build alike.
    let decoy_template = two_releases();
    let decoy = derived(&decoy_template);
    decoy.write("decoy.md", "decoy\n").commit("Decoy");
    let git_dir = decoy.root().join(".git");
    let (git_dir, work_tree, index) = (
        git_dir.to_str().expect("a UTF-8 path").to_owned(),
        decoy.root().to_str().expect("a UTF-8 path").to_owned(),
        git_dir
            .join("index")
            .to_str()
            .expect("a UTF-8 path")
            .to_owned(),
    );
    let before = support::snapshot(decoy.root());
    let template = two_releases();
    let project = derived(&template);
    let vars = [
        ("GIT_DIR", git_dir.as_str()),
        ("GIT_WORK_TREE", work_tree.as_str()),
        ("GIT_INDEX_FILE", index.as_str()),
        (
            "GIT_CONFIG_PARAMETERS",
            "'core.hooksPath'='/nonexistent-decoy-hooks'",
        ),
    ];
    let output = project.nuc_with(&vars, &["upgrade", "v0.20.0"]);
    let after = support::snapshot(decoy.root());
    assert!(
        after == before,
        "nuc upgrade changed the decoy: {:?}",
        support::changed(&before, &after)
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        std::fs::read_to_string(project.root().join("AGENTS.md")).expect("read"),
        "# Agents v0.20.0\n"
    );
}

/// Verifies: API-upgrade-leaves-clean-merges, Q-10
#[test]
fn upgrade_shows_a_canary_token_in_no_output_and_no_file() {
    use support::upgrade::{derived, two_releases};
    const TOKEN: &str = "nuc-canary-token-5f3a9c";
    let template = two_releases();
    let project = derived(&template);
    // A file both sides changed, so that the take-up lists a judgment and prints its message.
    project
        .write("scripts/check-docs.sh", "echo the project's\n")
        .commit("Own check");
    project.git(&[
        "config",
        "http.extraHeader",
        &format!("Authorization: Bearer {TOKEN}"),
    ]);
    let before = support::snapshot(project.root());
    let vars = [
        ("GITHUB_TOKEN", TOKEN),
        ("GH_TOKEN", TOKEN),
        ("NUC_TOKEN", TOKEN),
    ];
    let output = project.nuc_with(&vars, &["upgrade", "v0.20.0"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("scripts/check-docs.sh"),
        "{}",
        stdout(&output)
    );
    assert!(
        !stdout(&output).contains(TOKEN) && !stderr(&output).contains(TOKEN),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    let written: Vec<_> = support::snapshot(project.root())
        .into_iter()
        .filter(|entry| !before.contains(entry))
        .collect();
    assert!(!written.is_empty(), "the take-up wrote nothing");
    for (path, contents) in written {
        assert!(
            !String::from_utf8_lossy(&contents).contains(TOKEN),
            "{} holds the token",
            path.display()
        );
    }
}

/// Verifies: API-upgrade-leaves-clean-merges, Q-12
#[cfg(unix)]
#[test]
fn upgrade_reads_no_readme_or_nuc_toml_that_links_out_of_the_repository() {
    use support::upgrade::{derived, two_releases};
    let outside = support::Fixture::new("upgrade-read-outside");
    // Read, either would let the take-up go on: a README naming the release the project carries,
    // a nuc.toml asking for a nuc newer than this one.
    outside
        .write("README.md", "- **Template release:** v0.19.0\n")
        .write("nuc.toml", "minimum = \"99.0.0\"\nrules = []\n");
    for path in ["README.md", "nuc.toml"] {
        let template = two_releases();
        let project = derived(&template);
        std::fs::remove_file(project.root().join(path)).expect("removed");
        std::os::unix::fs::symlink(outside.root().join(path), project.root().join(path))
            .expect("linked");
        project.commit("Link out");
        let status = stdout(&project.git(&["status", "--porcelain"]));
        let output = project.nuc(&["upgrade", "v0.20.0"]);
        assert_eq!(output.status.code(), Some(2), "{path}: {}", stderr(&output));
        assert!(
            stderr(&output).contains(path),
            "{path}: {}",
            stderr(&output)
        );
        assert!(
            !stderr(&output).contains("[config/toml:old]"),
            "{path}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&project.git(&["status", "--porcelain"])), status);
        assert_eq!(
            std::fs::read_to_string(project.root().join("AGENTS.md")).expect("read"),
            "# Agents v0.19.0\n",
            "{path}"
        );
    }
}

/// Verifies: API-upgrade-leaves-clean-merges, Q-11
#[cfg(target_os = "linux")]
#[test]
fn upgrade_without_the_network_writes_and_lists_what_it_does_with_it() {
    use support::upgrade::{derived, two_releases};
    let template = two_releases();
    let (online, blocked) = (derived(&template), derived(&template));
    for project in [&online, &blocked] {
        // A file both sides changed, so that the take-up lists a judgment as well as writing.
        project
            .write("scripts/check-docs.sh", "echo the project's\n")
            .commit("Own check");
    }
    let with = online.nuc(&["upgrade", "v0.20.0"]);
    let without = offline(&blocked, &["upgrade", "v0.20.0"]);
    assert_eq!(with.status.code(), Some(1), "{}", stderr(&with));
    assert_eq!(
        without.status.code(),
        with.status.code(),
        "{}",
        stderr(&without)
    );
    assert_eq!(stdout(&without), stdout(&with));
    assert_eq!(stderr(&without), stderr(&with));
    // The working trees, each file by its path below the root, the git directory left out.
    let tree = |project: &support::Fixture| -> Vec<(std::path::PathBuf, Vec<u8>)> {
        support::snapshot(project.root())
            .into_iter()
            .filter_map(|(path, contents)| {
                let path = path.strip_prefix(project.root()).ok()?.to_path_buf();
                (!path.starts_with(".git")).then_some((path, contents))
            })
            .collect()
    };
    assert_eq!(tree(&blocked), tree(&online));
}
