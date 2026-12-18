# Ticket: One reading of the drivers git may run and of the attributes that name them

## What to build

`src/shell/git.rs` reads which drivers the configuration makes active, and which paths an attribute
puts under them, in several places that each parse git's output on their own:

- `active_filters` and `writing_filters` both run `git config -z --get-regexp ^filter\.` and parse
  it. The first goes through `sense::plain_rules::filter_drivers`, a function of a sensor's core.
  The second parses it inline and counts `smudge` as well.
- `merge_drivers` and `configured` parse the same `<key> LF <value> NUL` form once more, and so
  do `push_refusal` and, without `-z`, `scoped_keys` for the transport of `nuc branch`.
- `filters`, `refuse_filtered_hash`, `first_filtered`, `foreign_driver`, `attributed_driver`, and
  the diff check of `shell::sense` each parse `git check-attr -z` output, each with its own
  handling of the value `set`.

The shell keeps one reading of git's configured drivers, by kind and by the commands that make a
driver count, and one reading of `check-attr -z` output. Each caller names the drivers it counts:
a status or a hash counts `clean` and `process`, and a step that writes counts `smudge` too. No
function of the shell calls into a sensor's core for it. Behaviour does not change, but for the
key a refusal of the transport names: the suite, the parity harness, and the stand-in test of
`tests/git_cli.rs` pass unchanged.

The doc comments of `drop::Repo::filtered` and `ready::Repo::filtered` name which drivers each check
counts. The last review of #135 left them saying "an active filter" for both.

Evidence:

- #135, round 8: an over-refusal of a driver that only smudges, where the step wrote nothing.
- #135, round 9: the doc comments of `Repo::filtered` say "an active filter" for both of its
  checks, which count different drivers.
- #119, ticket 09, reviews A to D, and #134, round 1: each found a path or a driver one reading
  missed and another counted.
- Added by the revision of 2026-12-13: #137 and #138 added two more readings of
  `git config --get-regexp` output, now nine in `src/shell/` with `configured_hooks`,
  `refuse_promisor`, and the diff drivers of `shell::sense`. `push_refusal` reads the `-z` form once
  more; #137, round 4, found that its first reading split a `pushInsteadOf` base that holds a space.
  `scoped_keys` reads `--show-scope --get-regexp` without `-z` and cuts each line at its first
  space. A local `url."a b".insteadOf` is refused by `nuc branch drop` as `url.a: the local
  configuration names a command, a rewrite, or a route of the transport`, the key cut short.

## Acceptance criteria

- [ ] Given the source, when `git config -z --get-regexp` output is parsed into drivers, then one
  function of `src/shell/` does it, and `src/shell/` calls no function of `src/sense/` for it.
- [ ] Given the source, when any `git config --get-regexp` output is read, the scope with it or
  not, then it is read in the `-z` form through one function, and a contract test shows a refusal
  of the transport that names a key whose subsection holds a space in full.
- [ ] Given the source, when `check-attr -z` output is read, then one function of `src/shell/`
  splits it into path, attribute, and value, and the rule for the value `set` stands in one place.
- [ ] Given the suite, the parity harness, and `tests/git_cli.rs` at the parent commit, when they
  run on the change, then they pass with no test removed or weakened. A unit test moves with the
  function it tests, such as that of `sense::plain_rules::filter_drivers`, its cases unchanged.
- [ ] Given `drop::Repo::filtered` and `ready::Repo::filtered`, when a reader reads their doc
  comments, then each names the drivers it counts.

## Read first

- Touches: `src/shell/git.rs`, `src/shell/sense.rs`, `src/shell/branch.rs`, `tests/contract.rs`,
  `src/sense/plain_rules.rs`, `src/branch/drop.rs`, `src/branch/ready.rs`
- SEC-repository-commands-neutralized-in-submodules, SEC-git-transport-on-users-route,
  SEC-branch-merges-through-own-driver, API-sensors-ported-while-git-only
- `docs/CONVENTIONS.md`: "A git command a port adds is tried against the repository's own
  commands"

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where one reading
would change what a check counts, a refusal more or less, the session writes the case here and
hands off.
