# Ticket: `action-refs` takes a form per workflow, owners, and version comments

## What to build

`nuc sense action-refs` takes five options of `nuc`'s own, each opt-in, so that a project holds
its action references without a wrapper script. This is check 5 of #332, decided by the ADR
drafted as `API-action-refs-takes-forms-and-owners`. The working names, which the ADR may change:

- `--files <pattern>`, repeated, reads only the workflows the patterns name, in the syntax of a
  table's `files`. A form per workflow is then two declared checks.
- `--owners <owner>[,<owner>]` fails a reference of another owner.
- `--first-party <owner>[,<owner>]`, with `--require sha`, asks those owners' actions on a major
  tag, and the rest on a SHA.
- `--version-comment`, with `--require sha`, fails a SHA without a comment `# v<version>`.
- `--dependabot`, with `--require sha`, fails a `.github/dependabot.yml` without a
  `github-actions` entry.

Without them, every report keeps its bytes (G-9, Q-6).

## Acceptance criteria

- [ ] Given a release workflow on SHAs and another on major tags, when two runs split them by
      `--files`, each with its own `--require`, then both pass.
- [ ] Given an action of an owner outside `--owners`, when it runs, then it fails, naming the
      reference.
- [ ] Given `--require sha --first-party actions`, when `actions/checkout@v4` and a third-party SHA
      stand, then it passes; with the third party on a tag, it fails.
- [ ] Given `--version-comment` and a SHA without `# v…`, when it runs, then it fails.
- [ ] Given `--dependabot` and no `github-actions` entry, when it runs with `--require sha`, then
      it fails.
- [ ] Given no new option, when each case of the contract test runs, then its report is unchanged.

## Read first

- Touches: `src/sense/action_refs.rs`, `src/sense.rs`, `tests/contract.rs`
- The ADR drafted as `API-action-refs-takes-forms-and-owners`; SEC-action-shas-declared-in-toml.
- `.github/scripts/check-action-refs.sh` of hivevm/brood and mbrigl/opamp-fleet, and
  `.github/scripts/check-dependabot.sh` of hivevm/ocelli, for the forms they hold.
- `src/glob.rs` for the syntax of `files`.

## Blocked by

- docs/plan/nuc-0-16-15/01-the-adrs-of-the-seven-checks.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended ticket.
