# `nuc branch claim` outside a repository exits 2, where the script exits 1

Observed: on 2026-12-18, review 1 of ticket 03 of `docs/plan/revision-2026-12-12` ran
`nuc branch claim <ticket>` in a directory outside a git working tree. It printed
`nuc: … is not inside a git working tree: …` and exited 2. The script it ports,
`.agents/skills/work-tickets/claim.sh`, line 40, prints `claim: not inside a git repository` and
exits 1 there.

The claim contract of the `work-tickets` skill reads exit 2 as "another session was first: choose
again". A session that claims outside a repository therefore reads a lost race and chooses another
ticket, where the script tells it that it refused. The command-line contract that ticket proposes
names the divergence as known, in its clause for `nuc branch`. The maintainer kept today's
behaviour in that ticket, which changes no code.

The fix: `nuc branch claim` refuses a directory outside a git working tree with exit 1 and the
script's line, as the script does, or an ADR decides that the divergence stays. The other
refusals before the subcommand runs, of the arguments and of `nuc.toml`, exit 2 for every command.
Each of them is a case to weigh against the script's exit in the same change.

Where: `src/shell/branch.rs` (`git::toplevel` before the core runs), `src/shell/mod.rs` (the exit
of an `Err`), `tests/contract.rs`, and a row of the parity harness for a claim outside a
repository.
