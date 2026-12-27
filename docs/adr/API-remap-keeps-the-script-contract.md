# API-remap-keeps-the-script-contract: `nuc remap` ports the template's map script and keeps its arguments, its map format, its output, and its exit codes

- **Status:** ⚪ superseded by API-remap-names-its-differences
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc remap` command, its source in the shell and in the core, the files it reads and rewrites, its output and its exit codes, and the contract tests that hold it to the cases of the template's `test-remap.sh`

## Context

The template ships `.agents/skills/normalize/remap.sh`. It applies a map of ADR identifiers,
clauses, and criteria to every reference in the tree. The normalize skill runs it for a
normalization and a take-up. The propose-adr skill runs it at the acceptance of a superseding ADR.
It is bash, with a self-test of its own, and sources `.agents/lib/bash.sh` and
`.agents/lib/pin.sh`. A project on macOS or Windows without a current bash cannot run it.

The template's ADR `NUC-template-bash-moves-into-nuc`, at its main since 2026-12-27, decides the
template's side of every such port:

- clause 1: each script becomes a command of `nuc`, and an ADR of `nuc-tools` decides the command;
- clause 2: the command keeps the arguments, the format of each file the script reads, what it
  prints on stdout and on stderr, and its exit codes;
- clause 3: the template release whose `minimum` first names a `nuc` that carries the command
  deletes the script, its self-test, and their lines in `nuc.toml`.

The template asked for this port on hivevm/nuc-tools#240 on 2026-12-27. Its maintainer chose there
to keep the map format and the output of `remap.sh --check`, so that the skills change only in
their command. Ticket 14 of the plan of `nuc` 0.16.0 builds it, and template release v0.18.0 is
the first whose `minimum` names `nuc` 0.16.0.

The script's contract stands in its header. Its exit codes differ from those of every other command
of `nuc`:

- 0 when every reference moved;
- 2 when references are left for the hand, such as a split or a successor `-`;
- 1 on anything else: an invalid map, an unknown argument, a second map, and, with `--check`, a
  reference that would move.

Clause 7 of API-command-line-and-check-keys has every command exit 2 when it cannot decide.
Clause 2 of `NUC-template-bash-moves-into-nuc` asks for the script's codes. So the codes of
`nuc remap` are an exception to clause 7, as those of `nuc hook` and `nuc branch` are. Clause 7
names each exception. Its successor API-command-line-remap-and-lanes names `nuc remap` among
them in its clause 7.

The claim of a ticket was the first such port: `nuc branch claim`, decided by
API-branch-commands-keep-remote-hooks. Its contract tests ran the scenarios of the script's
self-test against the command.

## Decision

We will add the command `nuc remap [--check] <map file>`, which does what
`.agents/skills/normalize/remap.sh` of template release v0.17.0 does, with the same contract.

1. **The command.** `nuc remap` is a command of its own at the top of the command line, beside
   `nuc check` and `nuc upgrade`. The name is the script's, so a skill's line changes only from
   `.agents/skills/normalize/remap.sh` to `nuc remap`.
2. **The arguments.** One map file, and `--check`, which may stand before or after it. It also
   takes `--repo <path>`, as every `nuc` command does, which the script does not. Any other option,
   a second map, or a missing map refuses before anything runs.
3. **The map format.** A map is a file of lines `OLD NEW`, as the script's header gives it:
   - blank lines and lines starting with `#` are ignored;
   - an identifier is `<CAT>-<slug>`, a clause `<CAT>-<slug>§n`, a criterion `G-n` or `Q-n`;
   - `NEW` is one identifier for a move, `-` for one with no successor, and several for a split;
   - a map whose successor is itself mapped is refused, and so are an invalid line and a map
     without a line to apply;
   - the map's path is read from the working directory, before the command moves to the top of
     the repository.
4. **What it rewrites.** The command reads the repository `--repo` names, else the repository of
   the working directory, from its top.
   Outside a git working tree it refuses. It reads no `nuc.toml`, as the script reads none.
   - The files are the ones git tracks and the new ones it does not ignore, as `git ls-files`
     lists them.
   - An identifier moves wherever it stands as a word, before a clause, and in the name of its
     file. A clause line moves only that clause and the file of a link whose text cites it. A
     criterion moves only in Markdown and on a marker line.
   - On a marker line that already names a successor, the old identifier is dropped.
   - A file is written only when the map changes its text, and then keeps every other byte.
   - It rewrites no ADR identifier or clause in a file under `docs/adr/`, and no criterion in
     `docs/SPECIFICATION.md`. A criterion in a file under `docs/adr/` moves.
   - It skips the map file itself, a symbolic link, and a path that is no regular file. It also
     skips a file with a NUL byte and a file the hooks' blob list pins.
5. **The output.** It prints what the script prints, on the same stream:
   - without `--check`, each file it changed, one path per line on stdout;
   - with `--check`, each reference the map would move as `file:line: OLD -> NEW` on stdout, and
     an old identifier it would drop beside its successor as
     `file:line: OLD -> (dropped, its successor is named)`;
   - each reference left, after the line `remap: references left to rewrite by hand:` on stderr;
   - each refusal as one or more lines starting `remap: ` on stderr, an invalid map one per bad
     line, and nothing on stdout.
6. **The exit codes.** As the script's, an exception that clause 7 of
   [API-command-line-remap-and-lanes](API-command-line-remap-and-lanes.md) names beside those of
   `nuc hook` and `nuc branch`:
   - 0 when every reference moved, or, with `--check`, when none would move and none is left;
   - 2 when references are left for the hand and none would move;
   - 1 on a refusal, and with `--check` when a reference would move, also beside references left.

   A panic exits 101, as for every command. The script has no such exit. It and `--repo` of clause
   2 are the two differences, which the take-up names, as clause 2 of
   `NUC-template-bash-moves-into-nuc` asks.
7. **On instruction.** `nuc remap` changes the repository. It is no check, no sensor, and no entry
   of the list `nuc gate` runs. It runs on the instruction of a human or a skill, as the script did
   (NUC-checks-run-by-nuc §5).

**Out of scope:**

- the steps the skills still do by hand after a remap. One is the split of a line pushed past the
  width. Another is the comparison of the markers. The history sentences that name the old ADR
  beside its successor stay handwork too. A later option may take them up without changing clauses
  2 to 6;
- the merge driver of the ADR index, which ticket 15 and its own ADR decide;
- the deletion of `remap.sh` and its self-test in this repository. The take-up of the template
  release that deletes them does it, as clause 3 of `NUC-template-bash-moves-into-nuc` says.

## Latitude

None.

## Alternatives considered

- **`nuc adr remap`.** A group for commands on the record, room for more. No other command of the
  record is asked for, and a group of one adds a word to every skill line. The template's ADR asks
  that the skill text change only in its command.
- **The exit codes of `nuc`, 2 for a refusal and 1 for a move.** One code table for every command.
  Clause 2 of `NUC-template-bash-moves-into-nuc` keeps the script's codes, and the skills read them:
  the normalize skill says that exit 1 under `--check` is a move or a refusal and tells them apart
  by what was printed.
- **Findings in the line form of `nuc check`.** One form for every command's output. The skills
  read the `file:line: OLD -> NEW` lines and the line `remap: references left to rewrite by hand:`
  as the script prints them.
- **A prefix `nuc remap:` on stderr.** It would name the program that refuses. The skills match
  `remap: `, and clause 2 of the template's ADR keeps what the script prints.
- **Keep the script and call it from `nuc`.** No port. It needs bash, which the port is to remove.
- **The width split and the marker count in the same command now.** Less handwork at each
  acceptance. It is new behaviour the script lacks, so its tests would not come from the
  self-test, and it would delay the port that v0.18.0 waits for.

## Sources / Prior art

- `.agents/skills/normalize/remap.sh` and `test-remap.sh` of template release v0.17.0, its header
  the contract this ADR copies.
- `NUC-template-bash-moves-into-nuc`, the template's side of the ports.
- hivevm/nuc-tools#240: the template's request of 2026-12-27 and its answers on the map format and
  the output of `--check`.
- API-branch-commands-keep-remote-hooks, the port of `claim.sh` to `nuc branch claim`.

## Consequences

- Positive: a project without bash can remap its record. A fix of the map logic reaches a project
  with a release of `nuc`, not with a take-up. Template release v0.18.0 can delete `remap.sh`, its
  self-test, and `.agents/lib/pin.sh`, which only it sources.
- Negative: `nuc` holds a fourth table of exit codes, beside those of `nuc hook`, `nuc branch`, and
  the rest, and the skills keep reading exit 1 under `--check` as two causes.
- Neutral: the contract of the command line names `nuc remap` among the exceptions of its clause 7
  from API-command-line-remap-and-lanes on. The two take effect in one step.
- Neutral: the handwork after a remap stays in the skills.

## Enforcement

- A contract test runs each case of `test-remap.sh` of template release v0.17.0 against
  `nuc remap` on its fixture repository and map. It asserts the files the case asserts, what the
  case asserts of stdout and stderr, and the exit code, and cites this ADR.
- A contract test asserts that `nuc remap` changes no identifier or clause under `docs/adr/`. It
  changes no criterion in `docs/SPECIFICATION.md`, and moves a criterion cited in an ADR. It asserts
  that a pinned file, a symbolic link, and a file with a NUL byte stay.
- A contract test asserts that an empty map and a directory outside a git working tree are refused
  with exit 1. It asserts that a tree whose `nuc.toml` is unreadable is remapped as any other.
- A contract test asserts that `nuc gate` does not run `nuc remap`, by the list it prints.
