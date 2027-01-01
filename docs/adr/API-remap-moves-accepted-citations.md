# API-remap-moves-accepted-citations: `nuc remap` ports the template's map script with its arguments, map format, output, and exit codes, moves a citation of a `NUC-` ADR the map names in an accepted ADR under `docs/adr/` too, and names each way it differs from the script

- **Status:** ⚪ superseded by API-remap-lists-what-it-leaves
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc remap` command, its source in the shell and in the core, the files it reads and rewrites under `docs/adr/` and outside it, its output and its exit codes, the reading of an ADR's status in `src/adr.rs` that it shares, and the contract tests that hold it to the cases of the template's `test-remap.sh`
- **Supersedes:** [API-remap-moves-base-citations](API-remap-moves-base-citations.md)

## Context

The template shipped `.agents/skills/normalize/remap.sh` up to release v0.17.0. It applies a map of
ADR identifiers, clauses, and criteria to every reference in the tree. The normalize skill runs it
for a normalization and a take-up. The propose-adr skill runs it at the acceptance of a superseding
ADR. It is bash, with a self-test of its own, and sources `.agents/lib/bash.sh` and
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
their command. Template release v0.18.0 is the first whose `minimum` names `nuc` 0.16.0, the first
`nuc` that carries the command.

The script's contract stands in its header. Its exit codes differ from those of every other command
of `nuc`:

- 0 when every reference moved;
- 2 when references are left for the hand, such as a split or a successor `-`;
- 1 on anything else: an invalid map, an unknown argument, a second map, and, with `--check`, a
  reference that would move.

API-command-line-explains-clauses §7 has every command exit 2 when it cannot decide, and names
each exception. Clause 2 of `NUC-template-bash-moves-into-nuc` asks for the script's codes. So the
codes of `nuc remap` are an exception there, as those of `nuc hook` and `nuc branch` are.

The review of the port, on 2026-12-27, ran the script of template release v0.17.0 and `nuc remap`
side by side. On 300 random trees and maps they agreed. The hand-written cases and the review found
eight differences beyond `--repo` and the panic's exit. In each, the port does what the rest of
`nuc` does, and the script does what bash does by default. The maintainer decided that day that
`nuc remap` keeps its behaviour, and that the record names each difference. So the take-up can name
them, as clause 2 of `NUC-template-bash-moves-into-nuc` asks. A write failure once printed the
paths already written before it refused. The port writes every file before it prints the first
path, so a refusal leaves nothing on stdout, as clause 5 says.

The claim of a ticket was the first such port: `nuc branch claim`, which
API-command-line-explains-clauses §11 decides. Its contract tests ran the scenarios of the
script's self-test against the command.

API-remap-names-its-differences decided the port on 2026-12-27, with the script's rule that no
ADR identifier or clause moves under `docs/adr/`. A trial take-up of template release v0.19.0 found
on hivevm/nuc#211 what that rule leaves:

- v0.19.0 supersedes `NUC-hooks-run-nuc` by NUC-hooks-and-index-run-nuc, and its notes give the map
  line `NUC-hooks-run-nuc NUC-hooks-and-index-run-nuc`. The notes said that `nuc remap` moves the
  citations.
- With that map, `nuc remap` exited 0 and printed nothing. Two `OPS-` ADRs of the project still
  cited clause 4 of `NUC-hooks-run-nuc`, linked to its file. So `docs/adr-refs:unmatched` and
  `docs/links:broken` failed four times after the take-up deleted the old file.
- The same map moved the same citation in a file under `docs/` outside `docs/adr/`.
- A map line of the notes that carries a comment after its two identifiers was refused as no
  `OLD NEW` (`src/remap.rs`). The notes write such comments.

A take-up may move such a citation. NUC-decisions-are-proposed-then-accepted §6 lets a take-up
move each citation of a `NUC-` clause in a project ADR in force, as the map of the release says.
Section 7 of the normalize skill, step 5, asks for that move "in accepted ADRs too", by hand.

The rule of the script guards the record of a project. A project's own map names its own ADRs:
at a normalization, and at the acceptance of a superseding ADR. Its accepted ADRs keep their
citations of those, since their text changes only by a successor. A `NUC-` identifier stands in a
map only where the template's base moved, by a release or by the template's own normalization.
No project ADR supersedes a `NUC-` ADR (NUC-base-is-fixed §1).

The maintainer decided on 2026-12-31, in the comment on hivevm/nuc#211, on `nuc` 0.16.12. Its
`nuc remap` and the take-up move a citation under `docs/adr/`, or name the files they leave alone.
API-remap-moves-base-citations decided that move for `nuc` 0.16.12. Under `docs/adr/`, it moves
a `NUC-` line in every file but the base.

This repository took up v0.19.0 the same day, with `nuc` 0.16.12 and the map of the notes.
`nuc remap --check` listed 172 lines under `docs/adr/`:

- 103 in accepted ADRs;
- 68 in superseded ADRs;
- 1 in the index, in the row of an accepted ADR, which mirrors that ADR's *Applies to*.

A superseded or rejected ADR binds nothing ([`AGENTS.md` §2](../../AGENTS.md#2-start-here)).
`docs/adr-refs` and `docs/links` read neither, so its old citation fails no check. Its text is
history, and a move makes that history false. A row of the index mirrors the title and the
*Applies to* of its ADR, and `docs/adr-index` holds the two equal. So a row moves with its ADR,
and only then. The clause on immutability lets a take-up move such a citation in an accepted
project ADR. Its text is otherwise fixed (NUC-decisions-are-proposed-then-accepted §6).

The same rule moves a criterion in each file under `docs/adr/`, the base among them. A criterion
in the base would then differ from the release's bytes, which `docs/base-blobs` fails. A map line
of a criterion is the project's own, at a normalization or a change of its specification. A
normalization deletes the superseded and rejected ADRs, so their criteria need no rule of their
own.

The maintainer's rule of 2026-12-27 makes a change of a clause in force a supersession that
restates the old ADR whole. So this ADR restates API-remap-moves-base-citations whole, with
clauses 4 and 8 changed. Every clause keeps its number.

## Decision

We will have the command `nuc remap [--check] <map file>` port
`.agents/skills/normalize/remap.sh` of template release v0.17.0, move `NUC-` citations in
accepted ADRs under `docs/adr/` too, and name each way it differs.

1. **The command.** `nuc remap` is a command of its own at the top of the command line, beside
   `nuc check` and `nuc upgrade`. The name is the script's, so a skill's line changes only from
   `.agents/skills/normalize/remap.sh` to `nuc remap`.
2. **The arguments.** One map file, and `--check`, which may stand before or after it. It also
   takes `--repo <path>`, as every `nuc` command does, which the script does not. Any other option,
   a second map, or a missing map refuses before anything runs.
3. **The map format.** A map is a file of lines `OLD NEW`, as the script's header gives it:
   - blank lines and lines starting with `#` are ignored;
   - a field that starts with `#` ends the map line, and the rest of the line is a comment;
   - an identifier is `<CAT>-<slug>`, a clause `<CAT>-<slug>§n`, a criterion `G-n` or `Q-n`;
   - `NEW` is one identifier for a move, `-` for one with no successor, and several for a split;
   - a map whose successor is itself mapped is refused, and so are an invalid line and a map
     without a line to apply;
   - the map's path is read from the working directory, before the command moves to the top of
     the repository.
4. **What it rewrites.** The command reads the repository `--repo` names, else the repository of
   the working directory, from its top. Outside a git working tree it refuses. It reads no
   `nuc.toml`, as the script reads none.
   - The files are the ones git tracks and the new ones it does not ignore, as `git ls-files`
     lists them.
   - An identifier moves wherever it stands as a word, before a clause, and in the name of its
     file. A clause line moves only that clause and the file of a link whose text cites it. A
     criterion moves only in Markdown and on a marker line.
   - On a marker line that already names a successor, the old identifier is dropped.
   - A file is written only when the map changes its text, and then keeps every other byte.
   - Under `docs/adr/`, a map line moves an ADR identifier or clause only where two things hold.
     Its old identifier is of the category `NUC-`. The tree holds the file of each new identifier.
   - Such a line moves only in a project ADR whose status is accepted, and in the row of the
     index that names that ADR.
   - Every other file and row under `docs/adr/` keeps its identifiers and clauses. These are the
     base, a proposed, superseded, or rejected ADR, its row of the index, the rest of the index,
     and `docs/adr/template.md`. The base is each `docs/adr/NUC-*.md` and `docs/adr/NUC.blobs`.
   - A map line whose old identifier is of another category moves no identifier or clause under
     `docs/adr/`.
   - It rewrites no criterion in `docs/SPECIFICATION.md` and none in the base. A criterion in
     another file under `docs/adr/` moves.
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
6. **The exit codes.** As the script's, an exception that
   [API-command-line-explains-clauses §7](API-command-line-explains-clauses.md) names beside those
   of `nuc hook` and `nuc branch`:
   - 0 when every reference moved, or, with `--check`, when none would move and none is left;
   - 2 when references are left for the hand and none would move;
   - 1 on a refusal, and with `--check` when a reference would move, also beside references left.

   A panic exits 101, as for every command. The script has no such exit. Clause 8 names it, beside
   the other differences.
7. **On instruction.** `nuc remap` changes the repository. It is no check, no sensor, and no entry
   of the list `nuc gate` runs. It runs on the instruction of a human or a skill, as the script did
   (NUC-checks-run-by-nuc §5).
8. **The differences from the script.** Where `nuc remap` and the script differ, `nuc remap` does
   as this clause says. The take-up names each of these twelve differences, as
   OPS-template-bash-moves-into-nuc §2 asks:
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
     references left, as clause 6 says. Q-12 of the specification names `nuc remap` as its
     exception for this.
   - A map line whose old identifier is a `NUC-` one moves under `docs/adr/` too, in an accepted
     project ADR, as clause 4 says. The script moves no ADR identifier or clause there.
   - A field that starts with `#` ends a map line, as clause 3 says. The script refuses such a
     line as no `OLD NEW`.

**Out of scope:**

- the steps the skills still do by hand after a remap. One is the split of a line pushed past the
  width. Another is the comparison of the markers. The history sentences that name the old ADR
  beside its successor stay handwork too. A later option may take them up without changing clauses
  2 to 6. NUC-decisions-are-proposed-then-accepted §6 counts such a split as no rewrite;
- the merge driver of the ADR index, which its own ADR decides;
- the deletion of `remap.sh` and its self-test in this repository. The take-up of the template
  release that deletes them does it, as OPS-template-bash-moves-into-nuc §3 says;
- a cited clause that changed its meaning, where the project supersedes its ADR instead, as
  NUC-decisions-are-proposed-then-accepted §6 says;
- the text of the normalize and propose-adr skills, which the template writes.

## Latitude

None.

## Alternatives considered

- **Two differences alone, `--repo` and the panic's exit** — what the first form of this decision
  named, on 2026-12-27, before the review ran the script and the port side by side. The eight
  differences it found would have stood in the code and not in the record, so the take-up could
  not name them.
- **Skip what the script skips.** A file it cannot read, a blob list it cannot read, and a path
  out of the repository would be passed over, as the script passes them over. The port would then
  have the two differences of clause 6 alone. A run that reports success would leave a file unread
  and its references unmoved, or write outside the repository, which Q-12 does not allow. The
  maintainer kept the refusals.
- **Sort in the locale.** The order would match the script's on every host. It would depend on
  the environment, and the tests run under a cleared one. The skills read the lines, not their
  order.
- **`nuc adr remap`.** A group for commands on the record, room for more. No other command of the
  record is asked for, and a group of one adds a word to every skill line. The template's ADR asks
  that the skill text change only in its command.
- **The exit codes of `nuc`, 2 for a refusal and 1 for a move.** One code table for every command.
  OPS-template-bash-moves-into-nuc §2 keeps the script's codes, and the skills read them:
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
- **No identifier or clause moved under `docs/adr/`, as the script does** — what
  API-remap-names-its-differences decided. But a take-up then moves each `NUC-` citation of its
  own ADRs by hand. The trial of hivevm/nuc#211 found that the notes of v0.19.0 promised otherwise.
- **Name the files under `docs/adr/` it leaves alone, and move nothing there** — the other half of
  the maintainer's choice. The skills could read the list. But each line is then moved by hand
  all the same, and a line on stderr may read as a reference left, which exits 2.
- **An option, such as `--take-up`, that moves under `docs/adr/`** — the default stays the
  script's. But the notes of each release and the skills would name the option. A map with a
  `NUC-` line is a take-up's or the template's anyway, so the option would mark nothing new.
- **Every category moved under `docs/adr/`** — one rule for every line. But a project's own map
  would rewrite its accepted ADRs at each supersession and normalization. Their text changes only
  by a successor (NUC-decisions-are-proposed-then-accepted §6).
- **The base moved too** — every citation moved. But the base takes the release's bytes, and
  `docs/adr/NUC.blobs` holds it to them (NUC-base-is-fixed §2). A move there fails
  `docs/base-blobs`.
- **Every project file under `docs/adr/` but the base** — what API-remap-moves-base-citations
  decided. It held that `docs/links` fails on each old citation in a superseded ADR. But
  `docs/links` and `docs/adr-refs` read no superseded or rejected ADR. The take-up of v0.19.0 here
  listed 68 such lines of 172, in superseded ADRs. Each would make history false.
- **Accepted and proposed ADRs** — a proposed ADR binds the work that implements it. But its
  text is a draft its author revises by hand before the acceptance. A take-up rarely meets one.
  The clause on immutability names only the ADRs whose text it fixes
  (NUC-decisions-are-proposed-then-accepted §6).
- **`nuc upgrade` moves the citations itself** — one command less. But no release ships its map in
  a form `nuc` reads, and an earlier ADR of `nuc upgrade` leaves the citations to the hand. The map
  of the notes reaches `nuc remap` as it stands.

## Sources / Prior art

- `.agents/skills/normalize/remap.sh` and `test-remap.sh` of template release v0.17.0, its header
  the contract this ADR copies.
- `NUC-template-bash-moves-into-nuc`, the template's side of the ports.
- The review of the port, on 2026-12-27, which found the differences of clause 8 by running the
  script and the port side by side.
- hivevm/nuc-tools#240: the template's request of 2026-12-27 and its answers on the map format and
  the output of `--check`.
- The port of `claim.sh` to `nuc branch claim`, API-command-line-explains-clauses §11.
- hivevm/nuc#211: the trial take-up of v0.19.0 with `nuc` 0.16.10, and its finding 2. Its
  maintainer's comment of 2026-12-31 gives the finding to `nuc` 0.16.12.
- The notes of template release v0.19.0, their steps 3 and 4 and their addendum of 2026-12-31.
- Section 7 of the normalize skill, step 5, and section 5 of the propose-adr skill, step 2.
- The hand-off of the take-up of v0.19.0 here, hivevm/nuc-tools#318: the 172 lines under
  `docs/adr/` of `nuc remap --check`, and the lines it left for the next normalization.

## Consequences

- Positive: a project without bash can remap its record. A fix of the map logic reaches a project
  with a release of `nuc`, not with a take-up. Template release v0.18.0 can delete `remap.sh`, its
  self-test, and `.agents/lib/pin.sh`, which only it sources.
- Negative: `nuc` holds a fourth table of exit codes, beside those of `nuc hook`, `nuc branch`, and
  the rest. The skills keep reading exit 1 under `--check` as two causes.
- Neutral: API-command-line-explains-clauses §7 names `nuc remap` among its exceptions.
- Neutral: the handwork after a remap stays in the skills.
- Negative: the take-up names twelve differences, not two. A derived project that relied on the
  script's silence over an unreadable file now sees a refusal.
- Positive: a take-up moves the citations of a `NUC-` ADR in the project's own ADRs with the map
  of the notes (G-4). The notes of v0.19.0 then hold for `nuc` 0.16.12 on.
- Negative: a project's accepted ADR changes at a take-up by a tool, not by a hand that reads it.
  The commit carries the map under `ADR map:`, and the review reads the moved lines.
- Negative: a line that the move pushed past the width still fails `docs/prose-width` until the
  hand rewraps it.
- Negative: a sentence of history in an accepted project ADR that names a `NUC-` ADR on purpose
  is moved too. The hand restores it after the apply, as for every other file.
- Negative: a proposed ADR that cites the old `NUC-` file fails `docs/links` after the take-up,
  until the hand moves its citation.
- Positive: a superseded or rejected ADR and its row of the index keep their bytes at a take-up.
  A criterion of the base keeps the release's bytes.
- Follow-ups: the template's normalize skill, whose step 5 of section 7 moves the citations by
  hand. Its propose-adr skill, which says that `nuc remap` reads no file under `docs/adr/`.

## Enforcement

Contract tests in `tests/remap.rs` cite this ADR by its identifier in a `Verifies:` marker.

- A contract test runs each case of `test-remap.sh` of template release v0.17.0 against
  `nuc remap` on its fixture repository and map. It asserts the files the case asserts, what the
  case asserts of stdout and stderr, and the exit code.
- A contract test asserts that a map line of another category than `NUC-` changes no identifier
  or clause under `docs/adr/`. It changes no criterion in `docs/SPECIFICATION.md`, and moves a
  criterion cited in an ADR.
- A contract test asserts that a map line `NUC-<old> NUC-<new>` moves a citation in an accepted
  project ADR under `docs/adr/`. The file of its link moves too. So does a line of a `NUC-` clause.
  The same test asserts that `docs/adr/NUC-*.md` and `docs/adr/NUC.blobs` stay byte for byte, and
  that `--check` prints the line it would move there.
- A contract test asserts that the same line moves the index row of each accepted ADR it moves.
- A contract test asserts that the same line leaves a proposed, a superseded, and a rejected ADR
  byte for byte. Their rows of the index and `docs/adr/template.md` stay too.
- A contract test asserts that a map line of a criterion leaves a base file byte for byte.
- A contract test asserts that a `NUC-` line whose new file the tree lacks moves nothing under
  `docs/adr/`.
- A contract test asserts that a map line `OLD NEW # why` moves `OLD` to `NEW`, and that a third
  field without `#` is still a split.
- The cases of `test-remap.sh` of template release v0.17.0 map no `NUC-` identifier, so none of
  them moves. It asserts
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
