# DEV-fresh-review-but-routine: One agent implements and a fresh session reviews each change but a routine one, one ticket at a time, and the maintainer reviews every change to the protected parts

- **Status:** 🟢 accepted
- **Date:** 2027-01-02
- **Deciders:** Markus Brigl
- **Applies to:** every change made by a coding agent, the `review` skill, the agents and models that work here, the routine paths under `[lanes]` of `nuc.toml`, and the parts of the system listed under Decision as never worked unattended
- **Supersedes:** [DEV-one-agent-one-ticket](DEV-one-agent-one-ticket.md)
- **Role:** harness

## Context

DEV-one-agent-one-ticket has a fresh session review every change, and leaves no latitude. So
`nuc.toml` names no routine path. The one routine change here is the move of the `Template
release` line of the README, which NUC-changes-take-three-lanes §1 makes routine on its own. A bump
of the Dev Container's lock and a move of the gate's pin under `release/gate/` get the same review
and hand-off as a change of code. Across the derived projects, pins, dependency bumps, and release
chores are about one in seven merged pull requests.

Both paths name a release and nothing else. The checks hold each to a release: the lock to the
Feature's published digest, the pin to the checksums of a tag. A reviewer of such a change reads
what the checks already decided. NUC-changes-take-three-lanes lets a project add routine paths,
and keeps its checks on a routine change.

The rest of the old decision stands as it was, restated below. The protected parts stay out of
every routine path, so `Cargo.lock`, the configuration of `cargo deny`, and the workflows keep
their review.

## Decision

We will have one agent implement one ticket at a time, and a fresh session review each change
but a routine one.

- **Sessions:** the maintainer starts each session. The reviewer works through the
  [`review`](../../.agents/skills/review/SKILL.md) skill before the hand-off.

- **Implementer:** Claude Code with the model `claude-opus-5-5`.
- **Reviewer:** a fresh session of the same agent and model through the `review` skill, never
  the session that wrote the change
  ([`AGENTS.md` §5](../../AGENTS.md#5-quality-bar--definition-of-done)).
- **Routine lane:** a change of the routine lane gets no fresh session's review. It is a change
  that touches only the routine paths under `[lanes]` of `nuc.toml`, or only the `Template
  release` line of the README (NUC-changes-take-three-lanes §1). Its checks must pass, and its
  hand-off names the lane. No protected part is a routine path.
- **Unattended work:** none. The maintainer starts every session; there is no command that starts
  one without a human, and no ticket's *Mode* allows unattended work.
- **Cap:** one ticket of agent work open at a time; no parallel sessions, so no worktrees are
  needed to keep sessions apart.
- **Protected parts:** these are never worked unattended. The maintainer reviews each change to
  them as well, however small the ticket. They are:
  - every parser of repository content (ADR files, Markdown, YAML, TOML);
  - the code that spawns git and builds its environment;
  - every path through which `nuc` writes a file, such as the merge driver and `nuc upgrade`;
  - the fail-closed path of hooks and checks;
  - the release and CI workflows, `Cargo.lock`, and the configuration of `cargo deny`.
- **Decisions:** the maintainer alone decides the ADRs and lands changes to the specification,
  as the code owner of both in [`.github/CODEOWNERS`](../../.github/CODEOWNERS).

**Out of scope:**

- the choice of each routine path, which `nuc.toml` records and its comment explains;
- the agent's permission mode and tool configuration. No file of this repository enforces them,
  and no rule rests on them ([NUC-main-only-via-pr §7](NUC-main-only-via-pr.md));
- a second maintainer, and who would decide which part;
- parallel tickets.

## Latitude

None.

## Alternatives considered

- **Keep the review of every change.** A reviewer of a pin or a lock bump reads what the checks
  already decided, at the cost of a session.
- **Make Dependabot's pull requests routine by their author.** The check of the review binding
  already passes them. A lane is chosen by paths, not by author.
- **Make `Cargo.lock` routine too.** It is a protected part, since a dependency runs as code.
- **A reviewer of a different agent or model** — the catalogue suggests one for the parts the
  threats protect; not decided here, see *Follow-ups*.
- **One agent, the human reviews every change** and **parallel tickets under a cap**, as the old
  ADR weighed them. Nothing here changes that weighing.

## Sources / Prior art

- DEV-one-agent-one-ticket and NUC-changes-take-three-lanes.
- The merged pull requests of the derived projects from 2026-12-01 to 2027-01-02, as the GitHub
  API lists them.
- The maintainer's answer of 2027-01-02.

## Consequences

- Positive: a pin or a lock bump costs a run of the checks, not a session's review.
- Positive: the protected parts keep both readers, which carry Q-1 and Q-7 to Q-10.
- Negative / trade-offs: a routine change has no second reader. A wrong digest or checksum rests
  on the checks alone.
- Follow-ups: whether the reviewer of the protected parts should be an agent or model of a
  different kind; the parallel form, once the review keeps up and the frontier holds several
  independent tickets.

## Enforcement

`nuc branch ready` refuses a hand-off whose `Lane:` is below the lane the paths of its branch call
for, by `[lanes]` of `nuc.toml`. The test of the routine paths this repository names cites this
ADR.

**Not mechanically decidable:** which agent and model work here, and who reviews a change, are
facts outside the tree. So is whether a human started a session. No test of this repository can
observe them. The harness relies on three mechanical checks elsewhere. They are the git hooks,
the required checks of the ruleset on `main`, and the review the pull request template asks for.
