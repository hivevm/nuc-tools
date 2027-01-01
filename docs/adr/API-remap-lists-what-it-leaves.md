# API-remap-lists-what-it-leaves: `nuc remap` ports the template's map script with its arguments, map format, output, and exit codes, moves a citation of a `NUC-` ADR the map names in an accepted ADR under `docs/adr/` too, leaves and lists a citation whose new home the tree lacks, lists the sections of a moved ADR, says what it moved, and names each way it differs from the script

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc remap` command, its source in the shell and in the core, the map format it reads, its section lines among them, the files it reads and rewrites under `docs/adr/` and outside it, its output on stdout and on stderr, its closing line among it, and its exit codes, the reading of an ADR's status in `src/adr.rs` that it shares, and the contract tests that hold it to the cases of the template's `test-remap.sh`
- **Supersedes:** [API-remap-moves-accepted-citations](API-remap-moves-accepted-citations.md)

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
restates the old ADR whole. So API-remap-moves-accepted-citations restated
API-remap-moves-base-citations whole, with clauses 4 and 8 changed. `nuc` 0.16.13 carries it.

The take-ups of v0.19.0 in derived projects, with `nuc` 0.16.12, then filed three findings on
`nuc remap`:

- hivevm/nuc#219: outside `docs/adr/`, a map line `NUC-<old>§n OPS-<home>§m` still moved a
  citation to an `OPS-` home the tree lacks. `nuc remap` wrote the broken link and exited 0. Only
  the next `nuc check` failed, on `docs/adr-refs:unmatched` and `docs/links:broken`. Under
  `docs/adr/`, such a line moved nothing, by clause 4.
- hivevm/nuc#216: the map line `NUC-hooks-run-nuc NUC-hooks-and-index-run-nuc` moved a citation
  of the old ADR's *Latitude*. The *Latitude* of the new ADR says the opposite. Only a review
  caught it. The finding asks for a map line that marks such a section, and for a list of the
  citations of a section of an ADR moved whole.
- hivevm/nuc#211, its note of 2026-12-31: a run that moved nothing printed nothing. The session
  read the silence as a run that noticed nothing.

NUC-decisions-are-proposed-then-accepted §6 lets a take-up move a citation only where the cited
clause keeps its meaning. A numbered clause that changes its meaning gets a line of its own in the
map. A section without a number has no form in the map, so the map moves it with its ADR.

The maintainer decided on 2027-01-01, in decisions 5 and 9 of
`docs/plan/take-up-findings-v0-19-0/spec.md`:

- a map line whose new identifier has no file in the tree moves nothing, in any file. It is left
  as a line `-` is left, and the run exits 2;
- a map line may mark a section without a number, with `-` as its successor. Its citations stay;
- each citation of a section of an ADR moved whole is listed, and still moves;
- a closing line says how many citations moved in how many files, or that nothing moved.

This ADR reads the first decision for a map line of a `NUC-` identifier. Only the template's base
moves such an identifier, so only a release's map holds one. The cases of `test-remap.sh` move a
line of another category to an ADR without a file, and the spec keeps each case byte for byte.

The notes of v0.20.0 name the form a project writes by hand for a home outside its tree.
API-adr-refs-reads-qualified-homes decides that form.

This ADR restates API-remap-moves-accepted-citations whole, as
DEV-own-clauses-change-by-supersession §1 asks. It changes clauses 3, 4, 5, 6, and 8. Every clause
keeps its number.

## Decision

We will have `nuc remap [--check] <map file>` port `.agents/skills/normalize/remap.sh` of
v0.17.0, move `NUC-` citations in accepted ADRs too, list what it leaves, and name its differences.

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
   - a section line `<CAT>-<slug>#<section> -` marks a section of an ADR without a number. Its
     `NEW` is `-` alone. Its `<section>` is one of the seven anchors of the headings of
     `docs/adr/template.md`: `context`, `decision`, `latitude`, `alternatives-considered`,
     `sources--prior-art`, `consequences`, and `enforcement`;
   - a section line is refused where no other line of the map moves its ADR whole to one
     identifier. A line `-` and a split move no ADR whole. The refusal reads
     `remap: map line <n>: '<CAT>-<slug>#<section>' marks a section of an ADR no line moves whole`;
   - a section line with another `NEW` is refused with the line
     `remap: map line <n>: '<CAT>-<slug>#<section>' maps a section, which only '-' follows`;
   - a section line with another section is refused with the line
     `remap: map line <n>: '<section>' is no section of an ADR`;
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
   - A map line whose old identifier is of the category `NUC-` moves only where the tree holds the
     file `docs/adr/<ID>.md` of its new identifier. This holds in every file, under `docs/adr/` and
     outside it.
     - A line whose new identifier has no such file is left, as a line `-` is left. It moves
       nothing. Its citations are listed as left only where the line would otherwise move. These
       are the files outside `docs/adr/`, and an accepted project ADR and its row of the index.
     - A split is left already, and a line `-` names no new identifier.
     - A line whose old identifier is of another category moves as before. Its map is the
       project's own, whose new ADRs the project writes.
     - A criterion has no file, so a line of a criterion moves as before.
   - A section line keeps each citation of its section, in every file. Each is listed as left
     where the line that moves its ADR whole would otherwise move it. The other citations of the
     ADR move by that line.
   - A citation of a section is an occurrence of an ADR identifier without a clause after it. Its
     line must hold the name of a section as a word. A link whose target ends in
     `<CAT>-<slug>.md#<section>` is one too. Its identifier in the text and the one in the target
     each stand for that section. So a link keeps its text and its target together, or moves
     both.
     - The names are `Context`, `Decision`, `Latitude`, `Alternatives considered`, `Sources`,
       `Consequences`, and `Enforcement`, in that case.
     - A name read on the line stands for its anchor of clause 3.
     - A citation with a clause after it, such as `<CAT>-<slug> §4`, is no citation of a section.
       It stays all the same where its line names a section the map marks. So every citation of
       an ADR on such a line stays, and a link on one line keeps its text and its target
       together. The rewrite reads line by line, so a link wrapped over two lines may still split.
     - A citation stands for each section named on its line. It stays where any of them is marked.
       It is listed as left once per section named on its line, and under no heading of sections
       to read.
   - Under `docs/adr/`, a map line moves an ADR identifier or clause only where two things hold.
     Its old identifier is of the category `NUC-`. The bullet on the file of its new identifier
     lets it move.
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
   - each reference left, after the line `remap: references left to rewrite by hand:` on stderr.
     A reference whose new home the tree lacks is listed as
     `file:line: OLD -> NEW, whose file the tree lacks`. A citation of a marked section is listed
     as `file:line: OLD#<section> has no successor`;
   - each citation of a section that a line moving its ADR whole moves, after the line
     `remap: citations of a section to read:` on stderr, as `file:line: OLD#<section> -> NEW`.
     With `--check`, it lists the citations that would move. The list changes no exit;
   - without `--check`, a closing line on stderr, after every other line of the run. It reads
     `remap: moved <n> citation<s> in <m> file<s>`, or `remap: nothing to move` where `<n>` is 0.
     `<n>` counts the lines `--check` would print on stdout for the same tree and map. `<m>` counts
     the paths on stdout. `<s>` is `s` where the count is not 1;
   - with `--check`, no closing line, since each move stands on stdout;
   - each refusal as one or more lines starting `remap: ` on stderr, an invalid map one per bad
     line, and nothing on stdout. A refusal prints no closing line;
   - stderr holds its lists in this order: the references left, then the citations of a section to
     read, then the closing line;
   - a run may meet no missing home, no section line, and no citation of a section. Its stdout and
     its references left then keep the bytes of `nuc` 0.16.13. Its stderr differs by the closing
     line alone.
6. **The exit codes.** As the script's, an exception that
   [API-command-line-explains-clauses §7](API-command-line-explains-clauses.md) names beside those
   of `nuc hook` and `nuc branch`:
   - 0 when every reference moved, or, with `--check`, when none would move and none is left;
   - 2 when references are left for the hand and none would move. A line whose new home the tree
     lacks and a section line leave their references, as a line `-` does;
   - 1 on a refusal, and with `--check` when a reference would move, also beside references left.

   A panic exits 101, as for every command. The script has no such exit. Clause 8 names it, beside
   the other differences.
7. **On instruction.** `nuc remap` changes the repository. It is no check, no sensor, and no entry
   of the list `nuc gate` runs. It runs on the instruction of a human or a skill, as the script did
   (NUC-checks-run-by-nuc §5).
8. **The differences from the script.** Where `nuc remap` and the script differ, `nuc remap` does
   as this clause says. The take-up names each of these sixteen differences, as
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
   - A `NUC-` line whose new identifier has no file in the tree is left, in every file. The run
     exits 2, as clauses 4 and 6 say. The script moves such a citation outside `docs/adr/`.
   - A section line marks a section, as clause 3 says. The script refuses it as no identifier.
   - The citations of a section of an ADR moved whole are listed on stderr, as clause 5 says. The
     script lists none.
   - Without `--check`, a closing line ends stderr, as clause 5 says. The script prints none.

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
- the text of the normalize and propose-adr skills, which the template writes;
- a citation of a home outside the tree, such as `OPS-<slug> §n of hivevm/nuc-tools`, which the
  hand writes. `nuc remap` writes no such citation (decision 5 of the spec);
- a section of an ADR moved by a clause line, or split. Only a line that moves an ADR whole lists
  or keeps its sections.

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
- **A citation of a missing home written as the qualified form** — the other half of
  hivevm/nuc#219, with a home the map line would name. It writes a citation nobody read. The
  maintainer chose the list (decision 5), and the hand writes the form the notes give.
- **A missing home refused with exit 1** — a run that stops. But a map of a release is written
  for every project, and most lines of it move. Exit 2 names the references left, as for `-`.
- **A missing home left for a line of every category** — the words of decision 5 taken whole. But
  the cases of `test-remap.sh` move a line of another category to an identifier without a file,
  and they must keep their results. A project's own map names ADRs the project writes first.
- **A missing home left only under `docs/adr/`, as before** — no change outside. It is the gap of
  hivevm/nuc#219: a broken link and exit 0.
- **A section line in the form `<CAT>-<slug> <Section> -`, or with the heading's name** — a name
  reads well. But a name holds spaces, such as *Alternatives considered*, and a map line splits
  at blanks. The anchor is one word, and a link already carries it.
- **A section line accepted where no line moves its ADR** — nothing to refuse. But such a line
  marks nothing, since its ADR moves nowhere. A refusal names the slip in the map.
- **A citation of a section read only as a link with a fragment** — the narrowest reading. But
  the citation of hivevm/nuc#216 names the section in prose, and a prose citation has no fragment.
- **A citation of a section read from the words around it, such as `the Latitude of`** — fewer
  lines listed. But prose varies, and a reading a test decides needs one rule. A line with the name
  as a word errs toward a citation the session reads.
- **The sections listed as left, with exit 2** — one list on stderr. But most sections keep their
  meaning, and each such run would read as work left. The list changes no exit.
- **A closing line on stdout** — one stream for what moved. But the skills read stdout as paths,
  one per line.
- **A closing line under `--check` too** — one form for both runs. But `--check` prints each move
  already, and its exit says whether any would move.
- **A closing line that counts files alone** — a shorter line. But hivevm/nuc#211 asks whether the
  run noticed anything, and the count of citations answers that.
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
- hivevm/nuc#219, #216, and #211, the findings of the take-ups of v0.19.0 in derived projects.
- `docs/plan/take-up-findings-v0-19-0/spec.md`, its decisions 5 and 9 of 2027-01-01.
- `docs/adr/template.md`, whose headings give the seven sections and their anchors.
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
- Negative: the take-up names sixteen differences, not two. A derived project that relied on the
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
- Positive: a run never writes a citation of a home the tree lacks (hivevm/nuc#219). A take-up
  sees each such citation listed, and the notes name the form to write by hand.
- Positive: a section whose meaning changed keeps its citations, where the map marks it
  (hivevm/nuc#216). The session reads each other citation of a section of a moved ADR.
- Positive: a run says what it moved, or that nothing moved (hivevm/nuc#211).
- Negative: a map of the notes with a home outside the tree now exits 2 on a derived tree. A skill
  that read exit 0 as done reads the list instead.
- Negative: a line that names a section as a word lists every identifier on it that moves whole,
  such as a word *Decision* in prose. The list only asks for a read.
- Negative: the map format grows a form the script never read. A map with a section line fails on
  the script, which no release from v0.18.0 on ships.
- Follow-ups: the template's normalize skill, whose step 5 of section 7 moves the citations by
  hand. Its propose-adr skill, which says that `nuc remap` reads no file under `docs/adr/`. The
  notes of v0.20.0, which mark the *Latitude* of hivevm/nuc#216 and name the form of a home
  outside the tree.

## Enforcement

Contract tests in `tests/remap.rs` and the unit tests of the map reader in `src/remap.rs` cite
this ADR by its identifier in a `Verifies:` marker.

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
- A contract test asserts that such a line moves nothing outside `docs/adr/` either, as in
  hivevm/nuc#219. The citation is listed as left, and the run exits 2, with `--check` and without.
  A line whose new file the tree holds still moves.
- The cases of `test-remap.sh` map lines of another category to a new identifier without a file.
  They assert that such a line still moves outside `docs/adr/`.
- A contract test asserts that a citation of the *Latitude* of an ADR moved whole moves. It is
  listed under `remap: citations of a section to read:`, as a link with the fragment and in prose.
  The exit stays 0.
- A contract test asserts that a section line `<old>#latitude -` keeps that citation, lists it as
  left, and exits 2. A citation of a clause of the same ADR on another line moves.
- Unit tests of the map reader assert three refusals of a section line. One names an ADR no line
  moves whole, one has another `NEW`, and one names another section.
- A unit test asserts that a link whose target ends in `<old>.md#<section>` keeps its bytes where
  the map marks that section. Its text need not hold the identifier, and it may cite a clause.
  A citation of a clause on a line that names a marked section stays too.
- A contract test asserts the closing line after a run that moves citations in two files, and
  `remap: nothing to move` after a run that moves none. Stdout keeps its paths, and `--check`
  prints no closing line.
- The cases of `test-remap.sh` of template release v0.17.0 keep stdout and their exit. Their
  stderr differs by the closing line alone.
- Two existing tests change, each for its clause:
  - `a_base_line_without_the_new_file_moves_nothing_under_docs_adr` asserts a move outside
    `docs/adr/` to an identifier without a file, exit 0. By clause 4 the line is left there too,
    listed, and the run exits 2;
  - `a_move_rewrites_citations_links_and_markers_and_a_second_run_changes_nothing` asserts that a
    second run prints nothing. By clause 5 it prints `remap: nothing to move` on stderr.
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
