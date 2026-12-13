# Ticket: Every command of nuc runs against one bait repository of the commands git may run

## What to build

The convention "A git command a port adds is tried against the repository's own commands" asks
the author of each port to build bait by hand. The reviews since 2026-11-20 show that the author
missed one bait after another:

- #119, ticket 09, reviews A to D: an attributes file of the environment through a macro, an
  untracked `NUC-` file, an environment that takes a filter away.
- #126, rounds 1 to 4: a directory link, a chain of links, a `..` the way to the hand-off took.
- #134, rounds 1 and 2: a filter on a path the fast-forward writes, the clone's upload pack,
  `core.askPass`.
- #135, rounds 1 to 7: hooks of `hook.<name>.command`, `merge.default`, a renamed path, and, in
  rounds 3 to 6, one more place git reads attributes from in each round.

Each bait was added to the tests of the one command whose review found it. No test runs the other
commands against it.

Added by the revision of 2026-12-13:

- #137, rounds 1 to 4: a `pushurl`, a second `url`, a `pushInsteadOf`, an empty one, a base with a
  space, a remote under `.git/remotes/`, `core.alternateRefsCommand`, and `fetch.bundleURI`.
- #138: every key under `http.`, a `remote.<name>.proxy`, and a maintenance task a fetch starts.
- The transport's bait stands in the tests of `drop` and `claim` alone:
  `branch_drop_refuses_a_transport_the_repository_directs` and
  `branch_claim_refuses_a_push_the_repository_directs` each hold a list of their own, and no
  contract test runs `nuc branch ready` against a transport the clone's own configuration directs.

One fixture builds a repository that holds each bait of the convention's list and of the places
git reads attributes from, each driver writing a canary file. One table names each command of
`nuc` with the arguments and the git state that reach its git calls. A test runs every row
against the bait and asserts, after the run's exit and its answer, that no canary exists (Q-7).
`tests/isolation.rs` is the seam; its bait for `nuc check` and `nuc upgrade` moves into the
fixture. A new command or subcommand without a row fails the test, as `tests/overview.rs` fails on
a module the overview does not name.

## Acceptance criteria

- [ ] Given the bait repository, when each command of the table runs on it, then the test first
  asserts its exit and answer, and then that no canary file exists.
- [ ] Given a subcommand of `branch::ALL`, `sense::ALL`, or the hooks, or a top-level command, that
  has no row, when the test runs, then it fails and names it.
- [ ] Given one bait taken out of the neutralization of the shell, as a mutation, when the test
  runs, then it fails for each command that reaches that bait.
- [ ] Given the convention in `docs/CONVENTIONS.md`, when the test lands, then the entry names the
  fixture as the place a new bait goes, and its list moves into the fixture.

## Read first

- Touches: `tests/isolation.rs`, `tests/support/`, `tests/git_cli.rs`, `docs/CONVENTIONS.md`
- SEC-repository-commands-neutralized-in-submodules, SEC-git-transport-on-users-route,
  SEC-branch-merges-through-own-driver, TEST-fixtures-with-own-home
- Q-7 of `docs/SPECIFICATION.md`
- `docs/CONVENTIONS.md`: "A git command a port adds is tried against the repository's own
  commands" and "A test of an absence first shows the run it watches"

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a bait that makes a
command run a driver today is a defect, not a test to adjust; the session records it here and in
the hand-off, and hands off without fixing it in this ticket.
