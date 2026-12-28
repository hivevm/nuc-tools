//! `nuc branch ready`: prepares a branch for its pull request into `main`, as the template's
//! `scripts/ready-for-main.sh` does. It fetches `origin`, refuses a branch that carries a fixup or
//! a merge commit `origin/main` lacks, and one whose head is no hand-off commit with a
//! Measures line in form, rebases the branch onto `origin/main` unless it contains it already, and
//! names the push and the step that marks the pull request ready on the host. The core
//! asks and acts through [`Repo`], which the shell answers with git, in the order the script asks
//! (ARCH-branch-cores-act-through-shell).

use super::{Command, ENVIRONMENT, End, FILTER, IDENTITY, Outcome, Refusal, SIGN, SUBMODULE};
use crate::bash;
use crate::config;

/// The form of the Measures line, as the script names it in its refusals.
const FORM: &str =
    "- Measures: checks <n> s | review rounds <n> | repeats <n> | tokens <n> + <n> cached";

/// The label that opens each line the script prints.
const LABEL: &str = "ready-for-main";

/// The reason the subcommand refuses with where a path the rebase merges carries a merge driver it
/// does not run (SEC-branch-merges-through-either-driver).
pub const DRIVER: &str = "driver";

/// The reason the subcommand refuses with where the hand-off at the head lacks one of its five
/// sections, breaks their order, or repeats one (API-ready-judges-base-and-main).
pub const SECTIONS: &str = "sections";

/// The reason the subcommand refuses with where the hand-off names no lane, or one below the lane
/// the paths of the branch call for (API-ready-judges-base-and-main).
pub const LANE: &str = "lane";

/// The reason the subcommand refuses with where the hand-off's Measures line ends in `tokens -`
/// and the harness's transcripts hold a request of the branch (API-branch-handoff-fills-measures
/// §6).
pub const TOKENS: &str = "tokens";

/// The ID `nuc explain` names the subcommand by.
pub const ID: &str = "branch/ready";

/// What `nuc explain branch/ready` says.
pub const EXPLAIN: &str = "a branch goes to its pull request into main rebased onto origin/main \
     and with its hand-off at its head (NUC-main-only-via-pr §8). Where its merge base with \
     origin/main, or origin/main, holds the template's ADR on the hand-off's five sections \
     accepted, the hand-off carries the headings ## Summary, ## Related, ## Tests, ## Doubts, and \
     ## Review, each once and in this order, as .agents/skills/review/handoff.md gives them; one \
     missing, out of order, or repeated is refused before the rebase with the reason sections \
     (API-ready-judges-base-and-main). Where either holds the template's ADR of the lanes accepted, \
     the hand-off names one trailer Lane: routine, normal, or risky, no lower than [lanes] of the \
     nuc.toml at either calls for by the paths of the branch; else the reason is lane \
     (API-ready-judges-base-and-main). A Measures line that ends in tokens - is refused with the \
     reason tokens where the harness's transcripts, as nuc measure reads them, hold a request of \
     the branch, and accepted where they cannot be read (API-branch-handoff-fills-measures §6).";

/// The subcommand.
pub const COMMAND: Command = Command {
    name: "ready",
    script: "scripts/ready-for-main.sh",
    label: LABEL,
    reasons: &[
        ENVIRONMENT,
        FILTER,
        SUBMODULE,
        DRIVER,
        SECTIONS,
        LANE,
        TOKENS,
        IDENTITY,
        SIGN,
        super::TRANSPORT,
        super::GIT,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// What the subcommand asks of the repository and the steps it takes in it, each as the script asks
/// or takes it; the shell answers and acts. A step returns whether git did it.
pub trait Repo {
    /// Whether a rebase is in progress: `rebase-merge` or `rebase-apply` in the git directory.
    fn rebasing(&mut self) -> Result<bool, Refusal>;
    /// The branch `git symbolic-ref --short -q HEAD` names, none where `HEAD` is detached.
    fn branch(&mut self) -> Result<Option<String>, Refusal>;
    /// Whether `git rev-parse -q --verify MERGE_HEAD` names a commit: a merge in progress.
    fn merging(&mut self) -> Result<bool, Refusal>;
    /// The path of the first submodule checked out, none where none is.
    fn submodule(&mut self) -> Result<Option<String>, Refusal>;
    /// Why the caller's environment names a filter or a diff driver the git of `nuc` does not see,
    /// which the bash's git would run on the status; none where it names none.
    fn environment(&mut self) -> Result<Option<String>, Refusal>;
    /// The first tracked path under a filter git may run on it, by the attributes of the working
    /// tree, for the status that hashes it: a driver counts that the configuration gives a `clean`
    /// or `process` command. None where no path is.
    fn filtered(&mut self) -> Result<Option<String>, Refusal>;
    /// Why git cannot have the rebase read its attributes from one commit, a git before 2.43.0;
    /// none where it can (SEC-branch-merges-through-either-driver).
    fn unpinned(&mut self) -> Result<Option<String>, Refusal>;
    /// The first path the rebase onto `onto` writes or hashes that is under a filter git may run
    /// on it: one of `HEAD` or of `onto`, or one a commit of the branch since `base` changes, by
    /// the attributes of `onto`, which the rebase reads alone. A driver counts that the
    /// configuration gives a `clean`, `smudge`, or `process` command. None where no path is.
    fn rewritten(&mut self, base: &str, onto: &str) -> Result<Option<String>, Refusal>;
    /// Whether `git status --porcelain` prints nothing.
    fn clean(&mut self) -> Result<bool, Refusal>;
    /// Whether `git remote get-url origin` names a remote.
    fn has_origin(&mut self) -> Result<bool, Refusal>;
    /// The object `git rev-parse -q --verify <rev>` names, none where it fails.
    fn commit(&mut self, rev: &str) -> Result<Option<String>, Refusal>;
    /// Whether `git merge-base --is-ancestor <ancestor> <rev>` exits 0.
    fn is_ancestor(&mut self, ancestor: &str, rev: &str) -> Result<bool, Refusal>;
    /// The commit `git merge-base <one> <other>` names.
    fn merge_base(&mut self, one: &str, other: &str) -> Result<String, Refusal>;
    /// The lines of `git log --format='%h %s' <range>`.
    fn subjects(&mut self, range: &str) -> Result<Vec<String>, Refusal>;
    /// The lines of `git log --merges --format='%h %s' <range>`.
    fn merges(&mut self, range: &str) -> Result<Vec<String>, Refusal>;
    /// Why a path the rebase onto `onto` merges would run a merge driver the configuration gives a
    /// command other than the template's ADR-index driver, by the attributes of `onto`, which the
    /// rebase reads alone; none where none would (SEC-branch-merges-through-either-driver). Every
    /// path of `HEAD` and of `onto` counts, and every one a commit of the branch since `base`
    /// changes, a rename's both, so that a merge git pairs by a rename is covered too.
    fn driven(&mut self, base: &str, onto: &str) -> Result<Option<String>, Refusal>;
    /// Whether git knows the committer of a commit the rebase writes, `git var
    /// GIT_COMMITTER_IDENT`, under the environment `nuc` passes.
    fn identified(&mut self) -> Result<bool, Refusal>;
    /// The first key of the repository's own configuration that names the program that signs a
    /// commit, none where none does.
    fn signer(&mut self) -> Result<Option<String>, Refusal>;
    /// The step `git fetch -q origin`. A transport the repository's own configuration directs, or
    /// one nuc does not allow, is a refusal (SEC-git-transport-on-users-route).
    fn fetch(&mut self) -> Result<bool, Refusal>;
    /// Whether `git log -1 --format='%(trailers:key=Reviewed-tree,valueonly)' HEAD` prints more
    /// than line breaks.
    fn reviewed(&mut self) -> Result<bool, Refusal>;
    /// Whether `git diff --quiet HEAD~1 HEAD` exits 0: the head commit changes nothing.
    fn empty_head(&mut self) -> Result<bool, Refusal>;
    /// The message of the head commit, `git log -1 --format=%B HEAD`.
    fn head_message(&mut self) -> Result<Vec<u8>, Refusal>;
    /// Whether the harness's transcripts, as `nuc measure` reads them, hold a request of the
    /// current branch; false where they cannot be read (API-branch-handoff-fills-measures §6).
    fn has_tokens(&mut self) -> Result<bool, Refusal>;
    /// The text of the template's ADR on the hand-off's sections at the commit `base`, the
    /// blob of [`SECTIONS_ADR`] there, none where it has no such file
    /// (API-ready-judges-base-and-main §1, §A1).
    fn sections_adr(&mut self, base: &str) -> Result<Option<Vec<u8>>, Refusal>;
    /// The text of the template's ADR of the lanes at the commit `base`, the blob of
    /// [`LANES_ADR`] there, none where it has no such file
    /// (API-ready-judges-base-and-main §1, §B1).
    fn lanes_adr(&mut self, base: &str) -> Result<Option<Vec<u8>>, Refusal>;
    /// The table `[lanes]` of the `nuc.toml` at the commit `base`, read as for every run, no
    /// paths where it has no such file or table; why `nuc` cannot read that file where it cannot
    /// (API-ready-judges-base-and-main §B4).
    fn base_lanes(&mut self, base: &str) -> Result<Result<config::Lanes, String>, Refusal>;
    /// The values of the head's trailers `Lane:`, as git reads its trailers, in their order.
    fn lanes(&mut self) -> Result<Vec<String>, Refusal>;
    /// The paths `git diff --name-only --no-renames <base> HEAD -- <pathspecs>` lists, every
    /// path the branch changes where `pathspecs` is empty (API-ready-judges-base-and-main §B3).
    fn changed(&mut self, base: &str, pathspecs: &[String]) -> Result<Vec<String>, Refusal>;
    /// The lines the diff of `README.md` from `base` to `HEAD` adds or removes, without their
    /// mark.
    fn readme_lines(&mut self, base: &str) -> Result<Vec<Vec<u8>>, Refusal>;
    /// The step `git rebase -q <onto>`, the template's ADR-index driver run as `nuc` itself, its
    /// attributes read from `onto`, no filter driver run, and no directory rename followed; on
    /// git's merge backend, whatever the clone sets.
    fn rebase(&mut self, onto: &str) -> Result<bool, Refusal>;
}

/// The run, as the script takes it: the lines it prints and how it ends, a refusal of
/// `nuc`'s own before the step it guards among the ends.
pub fn run(repo: &mut impl Repo) -> Outcome {
    let mut lines = Vec::new();
    let end = steps(repo, &mut lines).unwrap_or_else(End::NotDecided);
    Outcome { lines, end }
}

/// Whether a line `<hash> <subject>` names a commit the rework has not folded in: its subject
/// starts with `fixup! `, `squash! `, or `amend! `, as `scripts/ready-for-main.sh` reads it, and
/// as `hook/push-fixups` reads it as well (API-hook-fixups-v0-14-2 §4).
pub fn is_fixup(line: &str) -> bool {
    let subject = line.split_once(' ').map_or("", |(_, subject)| subject);
    ["fixup! ", "squash! ", "amend! "]
        .iter()
        .any(|prefix| subject.starts_with(prefix))
}

/// The message of a refusal that lists commits, each on a line of its own below it, indented.
fn listed(headline: String, commits: &[String]) -> End {
    let mut message = headline;
    for commit in commits {
        message.push_str("\n  ");
        message.push_str(commit);
    }
    End::Refused(message)
}

/// The steps of the run, the lines they print pushed onto `lines`.
fn steps(repo: &mut impl Repo, lines: &mut Vec<String>) -> Result<End, Refusal> {
    let refused = |message: &str| Ok(End::Refused(message.to_owned()));
    // A stopped rebase detaches HEAD, so it is named before the detached HEAD.
    if repo.rebasing()? {
        return refused(
            "a rebase is in progress; continue it with git rebase --continue, or abort it, then run \
             this again",
        );
    }
    let Some(branch) = repo.branch()? else {
        return refused("HEAD is detached; switch to the branch of the pull request into main");
    };
    if branch == "main" {
        return refused(
            "the checkout is on main; run this on the branch of the pull request into main",
        );
    }
    if repo.merging()? {
        return refused(
            "a merge is in progress; conclude it with git commit, or abort it, then run this again",
        );
    }
    // The status would ask a submodule's own git, and hash a file under a filter through its
    // driver: both are refused before it, as before any write.
    if let Some(path) = repo.submodule()? {
        return Err(refusal(
            SUBMODULE,
            format!("{path}: a submodule checked out, whose configuration git would run in it"),
        ));
    }
    // The bash's git would read the status through a driver the environment names, which nuc's
    // git does not see (SEC-repository-commands-neutralized-in-submodules).
    if let Some(why) = repo.environment()? {
        return Err(refusal(ENVIRONMENT, why));
    }
    if let Some(path) = repo.filtered()? {
        return Err(filtered(&path));
    }
    if !repo.clean()? {
        return refused(
            "the working tree has changes or untracked files; commit or stash them first",
        );
    }
    if !repo.has_origin()? {
        return refused(
            "the repository has no remote origin, whose main the pull request merges into",
        );
    }
    if !repo.fetch()? {
        return refused("git fetch origin failed");
    }
    if repo.commit("origin/main^{commit}")?.is_none() {
        return refused("origin has no main");
    }

    // 1. The fixups and the merges, refused before anything else moves.
    if let Some(end) = unfolded(repo)? {
        return Ok(end);
    }

    // 2. The hand-off at the head, and its Measures line in the form the sensor reads.
    if let Some(end) = unhanded(repo)? {
        return Ok(end);
    }

    // The hand-off's five sections and its lane, each where the merge base or origin/main holds
    // its template ADR accepted, the lane by the higher of their tables `[lanes]`, so the branch
    // cannot turn either off nor lower its own lane, by its change nor by the commit it forks from;
    // a refused branch is left as it was (API-ready-judges-base-and-main §1, §2).
    let base = repo.merge_base("HEAD", "origin/main")?;
    let main = repo
        .commit("origin/main^{commit}")?
        .filter(|main| *main != base);
    let records = Records {
        base: &base,
        main: main.as_deref(),
    };
    let message = repo.head_message()?;
    if let Some(message) = unsectioned(repo, &records, &message)? {
        return Err(refusal(SECTIONS, message));
    }
    let named = repo.lanes()?;
    if let Some(message) = unlaned(repo, &records, &named)? {
        return Err(refusal(LANE, message));
    }

    // 3. The remote's main, taken up on the merge backend, which keeps the empty hand-off commit
    // where the apply backend stops at it.
    let mut review = "";
    if repo.is_ancestor("origin/main", "HEAD")? {
        lines.push(format!("{LABEL}: {branch} already contains origin/main."));
    } else {
        guard(repo, &base)?;
        if !repo.rebase("origin/main")? {
            return refused(
                "the rebase onto origin/main stopped; resolve, git add, and git rebase --continue, \
                 or git rebase --abort, then run this again",
            );
        }
        lines.push(format!("{LABEL}: {branch} is rebased onto origin/main."));
        review = "review the rebased branch at its head (CONTRIBUTING.md, Integration branches, step \
                  5), then ";
    }

    let push = match repo.commit("@{upstream}")? {
        Some(upstream) if repo.is_ancestor(&upstream, "HEAD")? => "git push".to_owned(),
        Some(_) => "git push --force-with-lease".to_owned(),
        None => format!("git push -u origin {branch}"),
    };
    // The script's last line names the host's step that marks the pull request ready.
    let mark = "mark the pull request ready for review on the host";
    lines.push(format!(
        "{LABEL}: ready. Next, on instruction: {review}{push}, then {mark}."
    ));
    Ok(End::Done)
}

/// The refusals of `nuc`'s own before the rebase onto `origin/main`, which writes the paths that
/// differ from `HEAD` to it and those the branch changed since it left it, and merges those both
/// sides changed; `base` is the merge base of `HEAD` with `origin/main`.
fn guard(repo: &mut impl Repo, base: &str) -> Result<(), Refusal> {
    if let Some(why) = repo.unpinned()? {
        return Err(refusal(DRIVER, why));
    }
    if let Some(path) = repo.rewritten(base, "origin/main")? {
        return Err(filtered(&path));
    }
    if let Some(why) = repo.driven(base, "origin/main")? {
        return Err(refusal(DRIVER, why));
    }
    if !repo.identified()? {
        return Err(refusal(
            IDENTITY,
            "git knows no committer for the commits the rebase writes; nuc passes no \
             identity of the environment, so set user.name and user.email in the \
             configuration"
                .to_owned(),
        ));
    }
    if let Some(key) = repo.signer()? {
        return Err(refusal(
            SIGN,
            format!(
                "{key}: the repository's own configuration names the program that signs a \
                 commit the rebase writes, which nuc does not run"
            ),
        ));
    }
    Ok(())
}

/// The refusal of a branch that carries a fixup its rework has not folded in, or a merge commit
/// `origin/main` lacks; none where it carries neither.
fn unfolded(repo: &mut impl Repo) -> Result<Option<End>, Refusal> {
    // The fixups, folded in before anything else moves.
    let fixups: Vec<String> = repo
        .subjects("origin/main..HEAD")?
        .into_iter()
        .filter(|line| is_fixup(line))
        .collect();
    if !fixups.is_empty() {
        return Ok(Some(listed(
            format!(
                "the branch carries {} fixup(s) its rework has not folded in (CONTRIBUTING.md, \
                 Integration branches, step 4):",
                fixups.len()
            ),
            &fixups,
        )));
    }
    // A merge on the branch, refused rather than flattened by the rebase below.
    let merges = repo.merges("origin/main..HEAD")?;
    if !merges.is_empty() {
        return Ok(Some(listed(
            format!(
                "the branch carries {} merge commit(s) origin/main lacks; rebuild it linearly, one \
                 commit per topic (NUC-main-only-via-pr §5; CONTRIBUTING.md, Integration \
                 branches, step 7):",
                merges.len()
            ),
            &merges,
        )));
    }
    Ok(None)
}

/// The refusal of a branch whose head is no hand-off commit, a commit with a `Reviewed-tree:`
/// trailer and an empty diff, or whose hand-off does not carry one Measures line in the form of
/// review/handoff.md with fewer repeats than rounds, or none; none where the hand-off is in form.
fn unhanded(repo: &mut impl Repo) -> Result<Option<End>, Refusal> {
    let refused = |message: String| Ok(Some(End::Refused(message)));
    if !repo.reviewed()? || !repo.empty_head()? {
        return refused(
            "the head of the branch is no hand-off commit; append it as review/after-review.md \
             says (NUC-main-only-via-pr §8)"
                .to_owned(),
        );
    }
    let message = repo.head_message()?;
    let measures = measures_lines(&message);
    if measures.len() != 1 {
        return refused(format!(
            "the hand-off carries {} Measures: lines, not one: '{FORM}' (review/handoff.md; \
             NUC-main-only-via-pr §8)",
            measures.len()
        ));
    }
    let line = measures[0];
    let Some((rounds, repeats)) = in_form(line.strip_suffix(b"\r").unwrap_or(line)) else {
        return refused(format!(
            "the hand-off's '{}' breaks the form '{FORM}', or 'tokens -' (review/handoff.md; \
             NUC-main-only-via-pr §8)",
            String::from_utf8_lossy(line)
        ));
    };
    let (n_repeats, n_rounds) = (bash::decimal(repeats), bash::decimal(rounds));
    if n_repeats != 0 && n_repeats >= n_rounds {
        return refused(format!(
            "the hand-off names {} repeats of {} rounds of review; the first round is no repeat \
             (review/after-review.md)",
            String::from_utf8_lossy(repeats),
            String::from_utf8_lossy(rounds)
        ));
    }
    // nuc's own refusal, after the script's (API-branch-handoff-fills-measures §6).
    if line
        .strip_suffix(b"\r")
        .unwrap_or(line)
        .ends_with(b"| tokens -")
        && repo.has_tokens()?
    {
        return Err(refusal(
            TOKENS,
            "the hand-off's Measures line ends in 'tokens -', but the harness's transcripts hold \
             requests of the branch; write the tokens nuc measure counts, or let nuc branch \
             handoff write them (API-branch-handoff-fills-measures §6)"
                .to_owned(),
        ));
    }
    Ok(None)
}

/// The path of the template's ADR on the hand-off's five sections. It is built from its parts,
/// since this repository's record holds no such ADR for a citation of it to name.
pub const SECTIONS_ADR: &str = concat!("docs/adr/", "NUC", "-handoff-has-five-sections.md");

/// The five sections of a hand-off, in their order, as the template's ADR on them names them.
const SECTION_NAMES: [&str; 5] = ["Summary", "Related", "Tests", "Doubts", "Review"];

/// The commits the checks of the hand-off read the record and the table at: the merge base of
/// `HEAD` with `origin/main`, and `origin/main` where it is another commit
/// (API-ready-judges-base-and-main §1, §2).
pub struct Records<'a> {
    pub base: &'a str,
    pub main: Option<&'a str>,
}

impl Records<'_> {
    /// Each commit, the merge base first, with the words a refusal names it by.
    fn each(&self) -> Vec<(&str, String)> {
        let mut each = vec![(self.base, format!("the merge base {}", self.base))];
        if let Some(main) = self.main {
            each.push((main, format!("origin/main {main}")));
        }
        each
    }
}

/// Why the hand-off at the head breaks its five sections, where the merge base or `origin/main`
/// holds the template's ADR on them with a `Status:` line that names it accepted; none where it
/// keeps them or the ADR is in force at neither (API-ready-judges-base-and-main §A1, §A2).
pub fn unsectioned(
    repo: &mut impl Repo,
    records: &Records,
    message: &[u8],
) -> Result<Option<String>, Refusal> {
    let mut on = false;
    for (commit, _) in records.each() {
        on = on || accepted(repo.sections_adr(commit)?);
    }
    if !on {
        return Ok(None);
    }
    let problems = section_problems(&headings(message));
    if problems.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!(
        "the hand-off breaks its five sections, ## Summary, ## Related, ## Tests, ## Doubts, and \
         ## Review in this order: {}; write it in the form of .agents/skills/review/handoff.md",
        problems.join("; ")
    )))
}

/// Whether the ADR is there with a `Status:` line whose first emoji names it accepted.
fn accepted(adr: Option<Vec<u8>>) -> bool {
    adr.is_some_and(|adr| {
        crate::adr::named_header(&adr, None)
            .field("Status")
            .is_some_and(|status| {
                crate::adr::status_emoji(status).0 == Some(crate::adr::STATUS_EMOJI[0])
            })
    })
}

/// The path of the template's ADR of the lanes, built from its parts as [`SECTIONS_ADR`] is.
pub const LANES_ADR: &str = concat!("docs/adr/", "NUC", "-changes-take-three-lanes.md");

/// The ID of the template's ADR of the lanes, which a refusal names.
const LANES_ID: &str = concat!("NUC", "-changes-take-three-lanes");

/// The lanes, from the lowest to the highest (API-ready-judges-base-and-main §B5).
pub const LANES: [&str; 3] = ["routine", "normal", "risky"];

/// The line of the README a change of which alone is routine, as `nuc` reads the release from it.
const RELEASE_LINE: &[u8] = b"- **Template release:** ";

/// Why the hand-off's lane is refused, where the merge base or `origin/main` holds the template's
/// ADR of the lanes accepted: it names none, two, or no lane of the three, or one below the higher
/// lane its paths call for by the tables `[lanes]` there, or such a table cannot be read; none
/// where it meets it or the ADR is in force at neither (API-ready-judges-base-and-main §B1–§B7).
pub fn unlaned(
    repo: &mut impl Repo,
    records: &Records,
    named: &[String],
) -> Result<Option<String>, Refusal> {
    let mut on = false;
    for (commit, _) in records.each() {
        on = on || accepted(repo.lanes_adr(commit)?);
    }
    if !on {
        return Ok(None);
    }
    let form = format!(
        "name one lane, routine, normal, or risky, in a trailer Lane: of the hand-off ({LANES_ID} \
         §1)"
    );
    let named = match named {
        [one] => one.clone(),
        values => {
            return Ok(Some(format!(
                "the hand-off carries {} Lane: trailers, not one; {form}",
                values.len()
            )));
        }
    };
    let Some(rank) = LANES.iter().position(|lane| *lane == named) else {
        return Ok(Some(format!(
            "the hand-off's trailer Lane: {named} names no lane; {form}"
        )));
    };
    let (called, path) = match lane_called(repo, records)? {
        Ok(called) => called,
        Err(why) => return Ok(Some(why)),
    };
    if rank >= called {
        return Ok(None);
    }
    Ok(Some(format!(
        "the hand-off names the lane {named}, and the path {} calls for {}; no change takes a lane \
         below its paths ({LANES_ID} §2), so name {} or above in its trailer Lane:",
        path.unwrap_or_default(),
        LANES[called],
        LANES[called]
    )))
}

/// Whether the merge base or `origin/main` holds the template's ADR of the lanes accepted, so that
/// a hand-off names its lane (API-ready-judges-base-and-main §B1).
pub fn lanes_on(repo: &mut impl Repo, records: &Records) -> Result<bool, Refusal> {
    let mut on = false;
    for (commit, _) in records.each() {
        on = on || accepted(repo.lanes_adr(commit)?);
    }
    Ok(on)
}

/// The lane the paths of the branch call for, the higher of what the tables `[lanes]` at the merge
/// base and at `origin/main` call for, as its rank in [`LANES`] with a path that calls for it; or
/// why such a table cannot be read (API-ready-judges-base-and-main §B4).
pub fn lane_called(
    repo: &mut impl Repo,
    records: &Records,
) -> Result<Result<(usize, Option<String>), String>, Refusal> {
    let (mut called, mut path) = (0, None);
    for (commit, named_by) in records.each() {
        let lanes = match repo.base_lanes(commit)? {
            Ok(lanes) => lanes,
            Err(why) => {
                return Ok(Err(format!(
                    "the nuc.toml at {named_by} cannot be read, so its table [lanes] names no \
                     lane for the paths of the branch: {why}"
                )));
            }
        };
        let (lane, by) = called_for(repo, records.base, &lanes)?;
        if lane > called {
            (called, path) = (lane, by);
        }
    }
    Ok(Ok((called, path)))
}

/// The lane the paths of the branch since the merge base `base` call for by `lanes`, as its rank
/// in [`LANES`], and one path that calls for it above routine (API-ready-judges-base-and-main §B3,
/// §B4).
fn called_for(
    repo: &mut impl Repo,
    base: &str,
    lanes: &config::Lanes,
) -> Result<(usize, Option<String>), Refusal> {
    let paths = repo.changed(base, &[])?;
    if paths.is_empty() {
        return Ok((0, None));
    }
    // A key without paths matches no path, where git would list every path for none.
    if !lanes.risky.is_empty()
        && let Some(path) = repo.changed(base, &lanes.risky)?.into_iter().next()
    {
        return Ok((2, Some(path)));
    }
    let routine = if lanes.routine.is_empty() {
        Vec::new()
    } else {
        repo.changed(base, &lanes.routine)?
    };
    let Some(other) = paths.iter().find(|path| !routine.contains(path)) else {
        return Ok((0, None));
    };
    if paths == ["README.md"]
        && repo
            .readme_lines(base)?
            .iter()
            .all(|line| line.starts_with(RELEASE_LINE))
    {
        return Ok((0, None));
    }
    Ok((1, Some(other.clone())))
}

/// The headings of the message: each line that starts with `## `, the rest of it with a trailing
/// carriage return and blanks dropped.
fn headings(message: &[u8]) -> Vec<String> {
    crate::bash::awk_lines(message)
        .into_iter()
        .filter_map(|line| line.strip_prefix(b"## "))
        .map(|rest| {
            let rest = rest.strip_suffix(b"\r").unwrap_or(rest);
            let end = rest.len()
                - rest
                    .iter()
                    .rev()
                    .take_while(|&&b| crate::bash::is_space(b))
                    .count();
            String::from_utf8_lossy(&rest[..end]).into_owned()
        })
        .collect()
}

/// What breaks the five sections among the headings: each one missing, each that stands before
/// the one it follows, each counted at its first line, and each that stands more than once.
fn section_problems(headings: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut last: Option<(usize, &str)> = None;
    for name in SECTION_NAMES {
        let at: Vec<usize> = headings
            .iter()
            .enumerate()
            .filter(|(_, heading)| *heading == name)
            .map(|(i, _)| i)
            .collect();
        let Some(&first) = at.first() else {
            problems.push(format!("## {name} is missing"));
            continue;
        };
        if at.len() > 1 {
            problems.push(format!("## {name} stands {} times", at.len()));
        }
        match last {
            Some((before, previous)) if first < before => {
                problems.push(format!("## {name} stands before ## {previous}"));
            }
            _ => last = Some((first, name)),
        }
    }
    problems
}

/// The lines of the message that `grep -E '^[-*+][[:space:]]+Measures:'` prints: a list mark, one
/// blank or more, and `Measures:`.
pub fn measures_lines(message: &[u8]) -> Vec<&[u8]> {
    crate::bash::awk_lines(message)
        .into_iter()
        .filter(|line| {
            let Some((mark, rest)) = line.split_first() else {
                return false;
            };
            let blanks = rest
                .iter()
                .take_while(|&&b| crate::bash::is_space(b))
                .count();
            matches!(mark, b'-' | b'*' | b'+')
                && blanks > 0
                && rest[blanks..].starts_with(b"Measures:")
        })
        .collect()
}

/// The rounds and the repeats of a Measures line in the form the script's pattern matches:
/// `- Measures: checks <n> s | review rounds <n> | repeats <n> | tokens <n> + <n> cached`, or
/// `tokens -`, each `<n>` one digit or more; none where the line breaks it.
fn in_form(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let rest = line.strip_prefix(b"- Measures: checks ")?;
    let rest = rest[number(rest)?..].strip_prefix(b" s | review rounds ")?;
    let (rounds, rest) = rest.split_at(number(rest)?);
    let rest = rest.strip_prefix(b" | repeats ")?;
    let (repeats, rest) = rest.split_at(number(rest)?);
    let rest = rest.strip_prefix(b" | tokens ")?;
    if rest == b"-" {
        return Some((rounds, repeats));
    }
    let rest = rest[number(rest)?..].strip_prefix(b" + ")?;
    (&rest[number(rest)?..] == b" cached").then_some((rounds, repeats))
}

/// The length of the run of ASCII digits the text starts with, none where it starts with none.
fn number(text: &[u8]) -> Option<usize> {
    let n = text.iter().take_while(|b| b.is_ascii_digit()).count();
    (n > 0).then_some(n)
}

/// A refusal of the subcommand for the reason.
fn refusal(reason: &'static str, message: String) -> Refusal {
    Refusal {
        command: COMMAND.name,
        reason,
        message,
    }
}

/// The refusal of a path under an active filter, which git would write through its driver.
fn filtered(path: &str) -> Refusal {
    refusal(
        FILTER,
        format!(
            "{path}: its attributes name an active filter, whose driver git would run to write it"
        ),
    )
}

#[cfg(test)]
mod tests;
