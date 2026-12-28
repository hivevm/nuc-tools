//! `nuc branch handoff <draft>`: writes the hand-off commit from a draft, its trailers and its
//! Measures line filled by `nuc`, after it judged the message as `nuc branch ready` judges a
//! hand-off's (API-branch-handoff-fills-measures). It ports no script of the template; it asks
//! and acts only through its [`Repo`], which the shell implements
//! (ARCH-branch-cores-act-through-shell).

use super::{Command, End, GIT, IDENTITY, Outcome, Refusal, ready};

/// The reason the subcommand refuses a draft with (§2).
pub const DRAFT: &str = "draft";

/// The reason the subcommand refuses with where no run of `nuc gate` that passed on the head's
/// tree is recorded (§3).
pub const CHECKS: &str = "checks";

/// The reason the subcommand refuses with where the harness's transcripts cannot be read (§7).
pub const TRANSCRIPTS: &str = "transcripts";

/// The ID `nuc explain` names the subcommand by.
pub const ID: &str = "branch/handoff";

/// What `nuc explain branch/handoff` says.
pub const EXPLAIN: &str = "nuc branch handoff <draft> writes the hand-off commit from a draft that \
     holds the subject, the sections, and one line - Measures: review rounds <n> | repeats <n>, and \
     may end in a trailer Lane: (API-branch-handoff-fills-measures §2). It fills the Measures line \
     with the seconds of the last nuc gate that passed on the head's tree, or refuses with the \
     reason checks, and with the tokens nuc measure counts for the branch, or tokens - where the \
     transcripts hold none (§3); it adds Reviewed-tree:, Reviewed-base:, and Lane: where the lanes \
     are read (§4). It judges the message as nuc branch ready does and refuses with ready's key, \
     writing nothing (§5); a draft it cannot take is refused with the reason draft, transcripts it \
     cannot read with the reason transcripts (§7). Repeats not fewer than the rounds, which ready \
     refuses with no key of its own, are refused with the reason draft; a detached HEAD, or a \
     commit git cannot write, with the reason git.";

/// The subcommand.
pub const COMMAND: Command = Command {
    name: "handoff",
    script: ".agents/skills/review/handoff.md",
    label: "handoff",
    reasons: &[
        DRAFT,
        CHECKS,
        TRANSCRIPTS,
        IDENTITY,
        GIT,
        super::RELEASE,
        super::FLOOR,
    ],
};

/// What the subcommand asks of the repository beyond what `ready` asks, and the one step it takes.
pub trait Repo: ready::Repo {
    /// The tree of the commit `head`.
    fn head_tree(&mut self, head: &str) -> Result<String, Refusal>;
    /// The tree and the seconds of the last run of `nuc gate` the record names, none where there is
    /// none or it is not one.
    fn gate_record(&mut self) -> Result<Option<(String, u64)>, Refusal>;
    /// The tokens of the branch's requests, the fresh and the cached, as `nuc measure` counts them;
    /// none where the transcripts hold none; why where they cannot be read.
    fn tokens(&mut self, branch: &str) -> Result<Result<Option<(u64, u64)>, String>, Refusal>;
    /// Why git knows no author and committer for the commit, `git var` read under the
    /// configuration of the caller; none where it knows them, which the commit then takes
    /// (SEC-branch-driver-and-identity).
    fn unidentified(&mut self) -> Result<Option<String>, Refusal>;
    /// Writes an empty commit on `head` with the message and moves the branch from `head` to it,
    /// returning its identifier; none where git could not, or `HEAD` no longer names `head`.
    fn hand_off(&mut self, message: &str, head: &str) -> Result<Option<String>, Refusal>;
}

/// A draft as the subcommand takes it: its text before the Measures line, the rounds and the
/// repeats it names, its text after that line, and the lane its trailer names.
#[derive(Debug, PartialEq, Eq)]
pub struct Draft {
    pub before: String,
    pub rounds: u64,
    pub repeats: u64,
    pub after: String,
    pub lane: Option<String>,
}

/// The prefix of a draft's Measures line, and of the line the subcommand writes.
const MEASURES: &str = "- Measures: ";

/// The draft read, or why it is refused (§2).
pub fn draft(text: &[u8]) -> Result<Draft, String> {
    let text = std::str::from_utf8(text)
        .map_err(|_| "the draft is no UTF-8 text".to_owned())?
        .replace("\r\n", "\n");
    let lines: Vec<&str> = text.lines().collect();
    if let Some(line) = lines
        .iter()
        .find(|line| line.starts_with("Reviewed-tree:") || line.starts_with("Reviewed-base:"))
    {
        return Err(format!(
            "the draft carries '{line}'; nuc branch handoff writes the trailers Reviewed-tree: \
             and Reviewed-base: itself"
        ));
    }
    // The Measures lines as `ready` finds them in a hand-off (ready::measures_lines).
    let measures: Vec<usize> = (0..lines.len())
        .filter(|&i| !ready::measures_lines(lines[i].as_bytes()).is_empty())
        .collect();
    let form = "- Measures: review rounds <n> | repeats <n>";
    let [at] = measures.as_slice() else {
        return Err(format!(
            "the draft carries {} Measures: lines, not one in the form '{form}'",
            measures.len()
        ));
    };
    let figures = lines[*at]
        .strip_prefix("- Measures: review rounds ")
        .and_then(|rest| rest.split_once(" | repeats "))
        .and_then(|(rounds, repeats)| Some((number(rounds)?, number(repeats)?)));
    let Some((rounds, repeats)) = figures else {
        return Err(format!(
            "the draft's '{}' is not in the form '{form}'; nuc fills in the checks and the tokens",
            lines[*at]
        ));
    };
    // A trailer Lane: on the last line that is not blank, after a blank line.
    let mut end = lines.len();
    while end > at + 1 && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    let lines = &lines[..end];
    let mut lane = None;
    if let Some(last) = lines.last()
        && let Some(value) = last.strip_prefix("Lane:")
        && end > at + 2
        && lines[end - 2].is_empty()
    {
        lane = Some(value.trim().to_owned());
        end -= 2;
    }
    if lines[at + 1..end]
        .iter()
        .any(|line| line.starts_with("Lane:"))
    {
        return Err(
            "the draft's trailer Lane: stands on its last line, after a blank line, alone"
                .to_owned(),
        );
    }
    Ok(Draft {
        before: lines[..*at].join("\n"),
        rounds,
        repeats,
        after: lines[at + 1..end].join("\n"),
        lane,
    })
}

/// A figure of one ASCII digit or more, none where the text is not one.
fn number(text: &str) -> Option<u64> {
    (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// The message of the hand-off: the draft with its Measures line filled, and the trailers (§3, §4).
pub fn message(
    draft: &Draft,
    seconds: u64,
    tokens: Option<(u64, u64)>,
    lane: Option<&str>,
    tree: &str,
    base: &str,
) -> String {
    let tokens = tokens.map_or_else(
        || "-".to_owned(),
        |(fresh, cached)| format!("{fresh} + {cached} cached"),
    );
    let mut text = draft.before.clone();
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(&format!(
        "{MEASURES}checks {seconds} s | review rounds {} | repeats {} | tokens {tokens}",
        draft.rounds, draft.repeats
    ));
    if !draft.after.is_empty() {
        text.push('\n');
        text.push_str(&draft.after);
    }
    let text = text.trim_end();
    let mut trailers = Vec::new();
    if let Some(lane) = lane {
        trailers.push(format!("Lane: {lane}"));
    }
    trailers.push(format!("Reviewed-tree: {tree}"));
    trailers.push(format!("Reviewed-base: {base}"));
    format!("{text}\n\n{}\n", trailers.join("\n"))
}

/// Runs the subcommand on the draft's bytes.
pub fn run(repo: &mut impl Repo, text: &[u8]) -> Outcome {
    let mut lines = Vec::new();
    let end = steps(repo, text, &mut lines).unwrap_or_else(End::NotDecided);
    Outcome { lines, end }
}

/// A refusal of the subcommand for the reason.
fn refusal(reason: &'static str, message: String) -> Refusal {
    Refusal {
        command: COMMAND.name,
        reason,
        message,
    }
}

/// A refusal with `ready`'s key, as `ready` would refuse the hand-off (§5).
fn as_ready(reason: &'static str, message: String) -> Refusal {
    Refusal {
        command: ready::COMMAND.name,
        reason,
        message,
    }
}

fn steps(repo: &mut impl Repo, text: &[u8], lines: &mut Vec<String>) -> Result<End, Refusal> {
    let Some(branch) = ready::Repo::branch(repo)? else {
        return Err(refusal(
            GIT,
            "HEAD is on no branch; switch to the branch the hand-off ends".to_owned(),
        ));
    };
    let draft = draft(text).map_err(|why| refusal(DRAFT, why))?;
    if draft.repeats != 0 && draft.repeats >= draft.rounds {
        return Err(refusal(
            DRAFT,
            format!(
                "the draft names {} repeats of {} rounds of review; the first round is no repeat \
                 (review/after-review.md)",
                draft.repeats, draft.rounds
            ),
        ));
    }
    let Some(head) = ready::Repo::commit(repo, "HEAD^{commit}")? else {
        return Err(refusal(GIT, "HEAD names no commit".to_owned()));
    };
    let tree = repo.head_tree(&head)?;
    let seconds = match repo.gate_record()? {
        Some((recorded, seconds)) if recorded == tree => seconds,
        _ => {
            return Err(refusal(
                CHECKS,
                "no run of nuc gate that passed on the head's tree, with no change in the working \
                 tree, is recorded; run nuc gate, then this again"
                    .to_owned(),
            ));
        }
    };
    let tokens = repo
        .tokens(&branch)?
        .map_err(|why| refusal(TRANSCRIPTS, why))?;
    if repo.commit("origin/main^{commit}")?.is_none() {
        return Err(refusal(
            GIT,
            "origin/main names no commit, so the hand-off has no base to name; fetch origin"
                .to_owned(),
        ));
    }
    let base = repo.merge_base("HEAD", "origin/main")?;
    let main = repo
        .commit("origin/main^{commit}")?
        .filter(|main| *main != base);
    let records = ready::Records {
        base: &base,
        main: main.as_deref(),
    };
    let lane = if ready::lanes_on(repo, &records)? {
        match &draft.lane {
            Some(lane) => Some(lane.clone()),
            None => match ready::lane_called(repo, &records)? {
                Ok((called, _)) => Some(ready::LANES[called].to_owned()),
                Err(why) => return Err(as_ready(ready::LANE, why)),
            },
        }
    } else {
        draft.lane.clone()
    };
    let message = message(&draft, seconds, tokens, lane.as_deref(), &tree, &base);
    if let Some(why) = ready::unsectioned(repo, &records, message.as_bytes())? {
        return Err(as_ready(ready::SECTIONS, why));
    }
    let named: Vec<String> = lane.into_iter().collect();
    if let Some(why) = ready::unlaned(repo, &records, &named)? {
        return Err(as_ready(ready::LANE, why));
    }
    if let Some(why) = Repo::unidentified(repo)? {
        return Err(refusal(
            IDENTITY,
            format!("git knows no committer for the hand-off; {why}"),
        ));
    }
    let Some(commit) = repo.hand_off(&message, &head)? else {
        return Err(refusal(
            GIT,
            "git could not write the hand-off commit, or HEAD moved meanwhile".to_owned(),
        ));
    };
    lines.push(format!("handoff: {commit}"));
    Ok(End::Done)
}

#[cfg(test)]
mod tests;
