# Conventions — nuc-tools

> How this project writes code and tests **where no check decides it**: the judgement calls. What
> a module may know, what a test asserts and never does, the shape of an error, how a thing is
> named when the glossary has no word for it. What an entry holds, who adds it when, and where a
> convention belongs instead is [NUC-documents-are-fixed §6](adr/NUC-documents-are-fixed.md).

The why of an entry tells a convention from a habit. What the golden path already shows needs
none. Few entries that hold beat many that are skimmed; which go is
[`AGENTS.md` §5](../AGENTS.md#5-quality-bar--definition-of-done).

- **A commit that restates accepted ADRs carries its map** — a normalization, and a take-up of a
  template release that moves the citations of a `NUC-` clause in accepted ADRs as the release's
  map says, writes in its commit message a line that reads `ADR map:` alone, the map below it.
  `nuc sense adr-text --require` reads that line, and fails any other commit that changes an
  accepted ADR beyond its Status and Date lines; the `normalize` skill asks for the map in the
  body, not for the line. A commit that accepts an ADR and moves the citations of its predecessor
  is neither: it writes its map below a line that reads `Map:`, so that the check reads the commit.
- **A hand-off names what `nuc` prints differently** — besides what a project does, its field *A
  derived project acts on* names each change of what `nuc` prints or decides on a derived project's
  tree, a citation that moved among them, even where the project does nothing. The notes of a
  release are read from that field through `nuc sense release-notes`. The normalization of
  2026-12-29 renamed `API-` ADRs that `nuc`'s messages cite and said "none", and the review of the
  release 0.16.5 found its draft notes silent on it.
- **A quoted former citation carries no link** — an ADR that quotes a citation as history names
  the identifier and its clause, without a link to its file. `docs/links` reads a link inside a
  code span too. A release that deletes the file then breaks the quote, and the take-up's map moves
  it to the successor. The take-up of v0.19.0 moved such a quote in the ADR of `nuc remap` that
  0.16.12 shipped, whose sentence now names the successor where the old ADR stood.
- **A decision made to clear a finding is tried first** — before the human accepts an ADR drafted
  to clear a finding, its session runs the check that reports the finding. It runs it on a copy of
  the tree with the decision in place, with the `nuc` built from the branch where the decision
  changes `nuc`. OPS-template-findings-get-answered superseded its predecessor to clear a finding
  of the trial take-up of v0.19.0. The check reads the fields of a superseded ADR too. So the
  take-up stopped on the same finding after 0.16.11 shipped, and 0.16.12 followed.
- **A clone for a branch is cloned from the host** — a session that works a branch in a clone
  under `/tmp` clones it from the host, not from the local checkout. `nuc branch handoff` names
  the merge base with `origin/main` as `Reviewed-base:`. On 2026-12-31 a clone of the checkout
  named the checkout's stale `main` in the first hand-off of 0.16.12, which was written again.
  The tokens still read `-` in such a clone, since the transcripts stand under the checkout's
  directory; its hand-off names them from `nuc measure` where the human asks.
- **A rule changes everywhere it is stated** — a change to a rule, a step, or a name searches
  the tree for its old wording and corrects it in the same change. A link check sees an anchor,
  and `tests/adr_citations.rs` a citation of a superseded or rejected ADR; neither sees a sentence
  that restates the rule.
- **A rewrite of a citation is tried on each form of a link first** — a session that changes how
  a command moves, keeps, or lists a citation in Markdown tests each of these forms before its
  review:
  - the identifier in the text of a link and in its target;
  - a text that cites a clause while the target names a section, such as `OLD §2` in the text of
    a link to `OLD.md#decision`;
  - words after the citation inside the text;
  - two links on one line;
  - an anchor that holds a hyphen;
  - a link wrapped over two lines.

  Each of the three review rounds of ticket 03 of take-up-findings-v0-19-0 found one more form
  that split a link under `nuc remap`, and the ADR of the command was revised after each.
- **A self-test asserts what it builds** — it takes its fixtures from the tree it copies or writes
  them itself, never from the template's own ADRs, scripts, or numbers, so it holds in a derived
  project and after a normalization.
- **A fixture named for a template release holds what its tag holds** — a fixture that stands for
  a real release, by its tag or by a bound such as v0.14.2, carries only files the tag carries, as
  `git ls-tree -r <tag>` lists them; a file only a later release ships stays out. A fixture that
  holds more lets a decision rest on a release that never was.
- **A test of an absence first shows the run it watches** — a test that asserts that nothing was
  run, printed, or written asserts first what the run did: its exit status, the exact answer it
  expects, the path past an early exit. Otherwise a run that never reached `nuc`, a binary
  missing from the `PATH` or a hook that left before the part under test, passes it. A sensor that
  reports nothing holds first that its input names what it judges, and exits 2 where it names
  none (Q-1). A coverage report written under the physical path of a linked root named no file of
  the root, and the unrun lines sensor reported it clean until its review.
- **A path a test writes into a git configuration file carries no bare backslash** — the test
  writes it with forward slashes, as most tests do, or as a quoted value or subsection with each
  backslash and double quote escaped, as `config_quoted` of `tests/contract.rs` does. git refuses
  the whole file for a backslash it knows no escape of, as a Windows path holds, and only CI's
  Windows job sees it: the tests of `nuc branch claim` on a global URL rewrite were red there
  alone until they quoted their paths.
- **A test's names hold on every file system of Q-4** — a test names no ref, tag, or path that a
  case-insensitive file system folds into another, as a tag `head` folds into `.git/HEAD`, nor one
  of no UTF-8, which APFS refuses, unless it keeps the name where git holds it as data, as in
  `packed-refs`. The suite runs locally on Linux, which holds both, so only CI's Windows job and
  the macOS test in the build of a release and of its test see such a name.
- **Prose names the constant, not its value** — a comment, a doc comment, the overview, or an ADR
  names the constant or the list that holds a figure the next change moves, such as the newest
  release `nuc` knows, the number of sensors, or the kinds of a table, or leaves the figure out.
  The reviews of the spec `nuc-v0-13` found such figures stale in text the change had not touched;
  *A rule changes everywhere it is stated* finds a wording, not a figure.
- **The shell reads, the rules decide** — the shell reads every file a rule needs once, into the
  inputs, before any rule runs, and a rule gets text, never a path. A rule's tests are then cases
  of text without a repository, and a file `nuc` cannot read ends the run before a rule could
  pass on less than it should have seen (Q-1). Where a refusal stands is decided in
  [ARCH-rules-hooks-plans-with-findings](adr/ARCH-rules-hooks-plans-with-findings.md),
  where a read may lead in Q-12, and where in the shell a read may stand in
  `tests/functional_core.rs`.
- **A port copies the bash, quirks included** — a rule reports what its bash check reports on
  inputs the corpus lacks as well, its exemptions and oddities with it: only the first Template
  release line counts, and a missing README is the finding of another rule. The template's own
  cases hold it: those of its fixture tables through `tests/tables.rs`, and those of a self-test
  that keeps them inline through the unit tests `tests/bash_cases.rs` holds. Where the bash result
  depends on more than the input, as grep's on a file with a NUL byte, `nuc` refuses instead of
  guessing. The author of a port, a hook's included, must try it on the bytes the bash reads
  otherwise than Rust, in a file, in what git answers, and in what git hands a hook on its standard
  input and arguments:
  - a byte of no valid UTF-8;
  - the byte 0x1F its awk passes split fields on;
  - a last line without a newline, which `read` drops and awk and `sed` keep;
  - numbers in bash arithmetic: octal after a leading zero, and 64-bit wrap;
  - a path git lists that is no UTF-8, which the bash opens and Rust's strings do not hold;
  - a path git writes in double quotes, as it writes one with a `"`, a `\`, or a control byte,
    which `adr::awk_unescape` reads as awk does;
  - a ref name or a message that is no UTF-8, which the bash reads as bytes.

  The author of a port must make it read only the files and the answers of git its bash reads, so
  that a file the bash never opens cannot refuse a run. The author must try each byte class that
  `nuc` reads as the bash does in the first place that can hold it:
  - a case of the copied tables, where one can write it;
  - else a fixture of `tests/check.rs`, for a hook of `tests/hooks.rs`, for a sensor of
    `tests/contract.rs`;
  - else a unit test, as for a digit that bash's arithmetic lacks the base for.

  The author must pin each byte class that `nuc` refuses by a fixture of `tests/check.rs`, for a
  hook of `tests/hooks.rs`, for a sensor of `tests/contract.rs`, that shows exit 2.
  Which readings of the bash's tools a port takes from `src/bash.rs` is stated in
  `tests/functional_core.rs`.
- **A git command a port adds is tried against the repository's own commands** — the bait
  repository of `tests/support/bait.rs` holds each command a repository can name for git to run,
  and each place git reads attributes from. Each of them writes a canary file. Its list `BAITS`
  names them: filters, a filter that only smudges, diff drivers and `diff.submodule`, merge drivers
  and `merge.default`, the template's ADR-index driver, a checked-out submodule and
  `submodule.recurse`, the hooks of both directories and of `hook.<name>.command`, the signers and
  `log.showSignature` on a signed commit, the transport's commands and routes, a bundle URI and
  `core.askPass`, the places a push goes, an alternate store, `attr.tree`, a maintenance, a filter
  on the path of a conflict, and a driver on a renamed path. A row may also run under an
  environment that names drivers of its own. A review that finds one more bait adds it there, as
  one more entry, so that every command meets it.
  - The table `ROWS` of `tests/isolation.rs` runs every command of `nuc` on that repository. Each
    row names the arguments and the git state that reach the command's git calls. The author of a
    port must add a row for each git call the port adds that no row reaches yet. A command,
    subcommand, sensor, or hook without a row fails `every_command_has_a_row`.
  - A row may spare bait that the command refuses, to reach the git calls past the refusal. The
    row that keeps all of it stays beside the one that spares it.
  - A bait that a command runs is a defect of the command, not a row to adjust.
  - Some keys `nuc` neutralizes show no canary, since a refusal stands before every state that
    would run their command. They are `core.askPass`, which a local transport never asks,
    `diff.submodule` and `submodule.recurse`, which have no submodule to reach in any state a
    command accepts, the `process=` of `git::filters`, behind the refusal of a stat-dirty path,
    and `protocol.allow=never`, which only a partial clone reaches. `tests/git_cli.rs` checks that
    each call carries them, and `tests/contract.rs` holds `diff.submodule`.

  Rounds 1 to 4 of the review of `nuc branch claim` each found one more transport or push bait,
  and each stood in that command's tests alone until the fixture held them.

  For a step that writes the working tree, git reads attributes from more places than a checked
  tree shows. Examples are an ignored or untracked `.gitattributes`, one in a nested repository, and
  a flag of the index. The author must have such a step read its attributes from one commit,
  through `--attr-source`, and have its checks read that commit. For `nuc branch`,
  SEC-branch-driver-and-identity decides so. Rounds 3 to 6 of the review of
  `nuc branch ready` each found one more such place before the step did so.

  The rows must run the command in every form the port calls it, a range of commits and the
  working tree alike. The list of neutralized keys guards only a key whose name is fixed
  (SEC-git-transport-on-users-route). A driver's name changes from repository to repository, so
  only such a run sees a command run under it (Q-7). For a sensor, the stand-in test of
  `tests/git_cli.rs` also checks the flags of every diff, which a refusal before the diff hides from
  a canary. The author of a port must add each form of a sensor the port adds to the runs of that
  test too.
- **A check's cases are a table** — a new or changed case goes into the table before the code
  that meets it. A case expects a key, a rule identifier and a reason word that the message ends
  in, such as `[docs/adr-index:twice]`, and the data of the finding, never its wording, so that
  rewording a message breaks no port. That a check has a table and its self-test reads it is the
  rule `docs/check-tables`.
- **A self-test decides by what it sees, never by the clock** — a case asserts an output, a file,
  or a process, since a case timed in seconds breaks on a loaded runner, as one of the template's
  did ([hivevm/nuc#78](https://github.com/hivevm/nuc/issues/78)). A time bound only fails a run that
  hangs.
- **A harness turns off git's background work for every git it starts** — a script that copies,
  fetches into, or commits in fixtures exports `maintenance.auto=false` and `gc.auto=0` once,
  through `GIT_CONFIG_COUNT`, for each git it runs, those under `env -i` included, not on the
  commands where a race showed. A maintenance git starts after a fetch or a commit rewrites the
  files a copy reads; the parity harness was fixed for its fetches first and then, a second time,
  for the commits of its branch and gate scenarios. A repository in which `nuc` runs git, or that
  git pushes into, holds the setting in its own configuration as well, since `nuc`'s git clears
  those variables and git clears them for a repository it pushes into.
