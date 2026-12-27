# API-remap-names-its-differences: `nuc remap` ports the template's map script and keeps its arguments, its map format, its output, and its exit codes, and names each way it differs from the script

- **Status:** 🟢 accepted
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc remap` command, its source in the shell and in the core, the files it reads and rewrites, its output and its exit codes, and the contract tests that hold it to the cases of the template's `test-remap.sh`
- **Supersedes:** [API-remap-keeps-the-script-contract](API-remap-keeps-the-script-contract.md)

## Context
This ADR carries the decision of API-remap-keeps-the-script-contract over word for word, with two
changes. Clause 8 is added, and the last sentence of clause 6 points to it.

The review of ticket 14 of the plan of `nuc` 0.16.0 ran the script of template release v0.17.0 and
`nuc remap` side by side, on 300 random trees and maps and on hand-written cases. They agreed on
every random tree. The hand-written cases and the review found seven more, beyond the two that
clause 6 named, `--repo` and the panic's exit:

- a listed file it cannot read, and a blob list of the hooks it cannot read, refuse;
- a file it cannot write refuses;
- the output is sorted by bytes, not in the locale;
- a path that leads out of the repository through a directory that is a symbolic link is refused;
- every file with a NUL byte is skipped, not only one with a NUL byte in grep's first buffer;
- a map it cannot read prints its own line;
- what git or the file system cannot decide refuses, where the script goes on.

In each, the port does what the rest of `nuc` does, and the script does what bash does by default.
The maintainer decided on 2026-12-27 that `nuc remap` keeps its behaviour, and that the record names
each difference, so that the take-up can name them, as clause 2 of
`NUC-template-bash-moves-into-nuc` asks. A write failure printed the paths already written before
it refused; the port now writes every file before it prints the first path, so a refusal leaves
nothing on stdout, as clause 5 says.

The rest of this context is that of API-remap-keeps-the-script-contract.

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

   A panic exits 101, as for every command. The script has no such exit. Clause 8 names it, beside
   the other differences.
7. **On instruction.** `nuc remap` changes the repository. It is no check, no sensor, and no entry
   of the list `nuc gate` runs. It runs on the instruction of a human or a skill, as the script did
   (NUC-checks-run-by-nuc §5).
8. **The differences from the script.** Where `nuc remap` and the script differ, `nuc remap` does
   as this clause says. The take-up names each difference, as clause 2 of
   `NUC-template-bash-moves-into-nuc` asks:
   - It takes `--repo <path>`, as clause 2 says.
   - A panic exits 101, as clause 6 says.
   - A listed file it cannot read, and a `.githooks/nuc.blobs` it cannot read, refuse with exit 1
     and the line `remap: <path>: unreadable — <why>`, before any file is written. The script
     skips such a file without a word, and reads such a blob list as pinning nothing.
   - A file it cannot write refuses with exit 1 and the line `remap: <path>: unwritable — <why>`.
     The files written before it stay written. It writes every file before it prints the first
     path, so nothing stands on stdout, as clause 5 says of a refusal. The script prints bash's
     error, prints the path all the same, and goes on.
   - It sorts the files by their bytes, as `LC_ALL=C` sorts them, so the order of what it prints is
     the same under every locale. The script sorts with `sort -u` in the locale it runs in. Under
     a locale other than C, such as `en_US.UTF-8`, the default of macOS, its order differs.
   - A listed path that resolves outside the repository refuses with exit 1 and the line
     `remap: <path>: resolves outside the repository — not decided`. One such path is a file below
     a directory that is now a symbolic link out of the repository. The script rewrites the file
     it leads to, outside the repository.
   - It skips every file with a NUL byte, as clause 4 says. The script's `grep -Iq .` stops at its
     first match. So it reads only grep's first buffer, whose size depends on the grep, and
     rewrites a file whose first NUL byte stands past it.
   - A map it cannot read refuses with exit 1 and the line `remap: <path>: unreadable — <why>`.
     The script prints bash's error and then the line `remap: the map is empty`.
   - What git or the file system cannot decide refuses with exit 1 and a line that names it. One
     such case is a top of the repository git cannot name. Another is a `git ls-files` that
     fails, where the script lists no file and exits 0. A third is a `.githooks/nuc.blobs` that
     resolves outside the repository, which the script reads.
   - The refusals of a read that leads outside the repository exit 1, not 2: exit 2 means
     references left, as clause 5 says. Q-12 of the specification names `nuc remap` as its
     exception for this.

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

- **Skip what the script skips.** A file it cannot read, a blob list it cannot read, and a path
  out of the repository would be passed over, as the script passes them over, and the port would
  have the two differences of clause 6 alone. A run that reports success would then leave a file
  unread and its references unmoved, or write outside the repository, which Q-12 does not allow.
  The maintainer kept the refusals.
- **Sort in the locale.** The order would match the script's on every host. It would depend on
  the environment, and the tests run under a cleared one. The skills read the lines, not their
  order.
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
- The review of ticket 14 of the plan of `nuc` 0.16.0, on 2026-12-27, which found the differences of
  clause 8 by running the script and the port side by side.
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
- Negative: the take-up names nine differences, not two, and a derived project that relied on the
  script's silence over an unreadable file now sees a refusal.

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
- Contract tests assert each difference of clause 8 that a test can build on Linux:
  - an unreadable listed file, an unreadable blob list, and an unreadable map;
  - an unwritable file, with nothing on stdout;
  - a path out of the repository through a directory that is a symbolic link;
  - a file whose first NUL byte stands past 128 KiB, which the script reads and rewrites;
  - the order of bytes.
