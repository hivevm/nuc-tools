# Ticket: nuc remaps ADR citations, as normalize/remap.sh does

## What to build

The port the template asks of `nuc` for v0.18.0 (#240, the maintainer's answers of 2026-12-27):
a command of `nuc` that does what `.agents/skills/normalize/remap.sh` does, so that v0.18.0 can
delete the script, its self-test, and `.agents/lib/pin.sh`, which only the script sources. It
keeps the map format and the output of `remap.sh --check`: moves on stdout, refusals and
references left on stderr, exit 1 on a move. The normalize and
propose-adr skills then change only in their command. 0.16.0 waits for it: the maintainer decided
on 2026-12-27 that it is no longer optional.

The ticket first proposes, through `propose-adr`, the ADR of this repository that the template's
accepted text of `NUC-template-bash-moves-into-nuc` needs, and builds only after the human's
acceptance and against that text. API-remap-keeps-the-script-contract names `nuc remap`, the
prefix `remap: ` of its refusals, and the handwork left to the skills, as the maintainer confirmed
on 2026-12-27. Its exit codes, 0, 2, and 1 as the script's, are an exception to clause 7 of the
contract of the command line. API-command-line-remap-and-lanes, the successor of
API-command-line-and-check-keys, names that exception, so the two ADRs agree from their acceptance
on.

## Acceptance criteria

- [ ] Given each case of the self-test `test-remap.sh` of template v0.17.0, when the command runs on
      its fixture tree with its map, then its output on stdout and stderr and its exit code are
      those the self-test asserts.
- [ ] Given a map with a successor that is itself mapped, when the command runs with `--check`,
      then it refuses the map as the script does.
- [ ] Given an ADR identifier or a clause under `docs/adr/`, a pinned file, a file with a NUL
      byte, a symbolic link, or the map file itself, when the command applies a map, then it leaves
      each as it was. A criterion cited under `docs/adr/` moves, as the script moves it.
- [ ] Given an empty map, or a directory outside a git working tree, when the command runs, then it
      refuses with exit 1 and a line that opens with `remap: `.
- [ ] Given an invalid map, when the command runs, then it prints one `remap: ` line per bad line,
      as the script does.
- [ ] Given a map path relative to the working directory and a run below the top of the
      repository, when the command runs, then it reads the map from the working directory.
- [ ] Given a `nuc.toml` that does not read, when the command runs, then it remaps as on any other
      tree: it reads no `nuc.toml`.
- [ ] Given a map that drops an identifier and names its successor, when the command runs with
      `--check`, then it prints `file:line: OLD -> (dropped, its successor is named)` as the script
      does.

## Read first

- Touches: `src/shell/mod.rs`, a module of its own under `src/`, `tests/contract.rs`
- `.agents/skills/normalize/remap.sh` and `test-remap.sh` at template v0.17.0; section 5 of the
  propose-adr skill
- `NUC-template-bash-moves-into-nuc`, as the template accepts it,
  API-remap-keeps-the-script-contract, API-command-line-remap-and-lanes, and
  API-gate-runs-the-carried-list
- The seam: a contract test on fixture trees, as the branch commands have

## Blocked by

- docs/plan/nuc-0-16-0/05-another-host-has-a-green-gate.md

## Mode

with the human: it starts only once the template's maintainer accepts
`NUC-template-bash-moves-into-nuc`, proposed on hivevm/nuc#188 and linked on #240, since the ticket
builds against the accepted text; the user decided so on 2026-12-27. The ADR of this repository is
the human's to accept, as usual, and the session stops after the proposal until the human says
"<ID> ist angenommen". After it: worked on feat/nuc-0-16-0, the stop two red runs of the gate on one
cause. The release of 0.16.0 waits for this ticket; it does not move to 0.17.0. The release notes
name the one difference from the script that API-remap-keeps-the-script-contract names for the
template's take-up: a panic exits 101.
