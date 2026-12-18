# Conventions — nuc-tools

> How this project writes code and tests **where no check decides it**: the judgement calls. What
> a module may know, what a test asserts and never does, the shape of an error, how a thing is
> named when the glossary has no word for it. Whoever settles a convention updates this file
> inline, an agent included, in the same change as the review or code that settled it. The
> reviewer always has it ([NUC-documents-are-fixed §6](adr/NUC-documents-are-fixed.md)).

An entry says in a sentence or two what is done and why; the why tells a convention from a habit.
A convention a check can decide is the check, not an entry. One that constrains future choices is
an ADR. What the golden path already shows needs none. Few entries that hold beat many that are
skimmed. The design revision drops what prevented nothing
([`AGENTS.md` §5](../AGENTS.md#5-quality-bar--definition-of-done)).

- **A commit that restates accepted ADRs carries its map** — a normalization, and a take-up of a
  template release that moves the citations of a `NUC-` clause in accepted ADRs as the release's
  map says, writes in its commit message a line that reads `ADR map:` alone, the map below it.
  `scripts/check-adr-text.sh` reads that line, and fails any other commit that changes an accepted
  ADR beyond its Status and Date lines; the `normalize` skill asks for the map in the body, not for
  the line.
- **A rule changes everywhere it is stated** — a change to a rule, a step, or a name searches
  the tree for its old wording and corrects it in the same change. A link check sees an anchor,
  and `tests/adr_citations.rs` a citation of a superseded or rejected ADR; neither sees a sentence
  that restates the rule.
- **A self-test asserts what it builds** — it takes its fixtures from the tree it copies or writes
  them itself, never from the template's own ADRs, scripts, or numbers, so it holds in a derived
  project and after a normalization.
- **A fixture named for a template release holds what its tag holds** — a fixture that stands for
  a real release, by its tag or by a bound such as v0.9.0, carries only files the tag carries, as
  `git ls-tree -r <tag>` lists them; a file only a later release ships, such as `nuc.toml` before
  v0.12.0, stays out. A fixture that holds more lets a decision rest on a release that never was.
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
  `packed-refs`. The suite runs locally on Linux, which holds both, so only CI's macOS and Windows
  jobs see such a name.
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
  - a variant of the parity harness, where a variant can write it and the bash reports it without
    an error of its own;
  - for a hook, a scenario of the hook harness;
  - for a sensor, a scenario of `tests/parity/sensor-scenarios.sh`;
  - else a fixture of `tests/check.rs`, for a hook of `tests/hooks.rs`, for a sensor of
    `tests/contract.rs`;
  - else a unit test, as for a digit that bash's arithmetic lacks the base for.

  The author must pin each byte class that `nuc` refuses by a fixture of `tests/check.rs`, for a
  hook of `tests/hooks.rs`, for a sensor of `tests/contract.rs`, that shows exit 2.
  Which readings of the bash's tools a port takes from `src/bash.rs` is stated in
  `tests/functional_core.rs`.
- **A git command a port adds is tried against the repository's own commands** — the author of a
  port must test each git command the port adds against a repository whose configuration names a
  command git could run, or that makes git look into a submodule:
  - a clean filter and a process filter;
  - a textconv driver;
  - an external diff;
  - `diff.submodule`;
  - a checked-out submodule;
  - a hook the configuration defines by `hook.<name>.command`;
  - for a step that writes the working tree, a filter that only smudges;
  - for a step that merges, a merge driver, `merge.default` included;
  - for a step that writes a commit, a signing program;
  - for a fetch or a push, in the clone's own configuration: `core.askPass`, a credential helper,
    `core.sshCommand`, an upload or receive pack, a URL rewrite, a proxy or a key under `http.`,
    `core.alternateRefsCommand`, `fetch.bundleURI`, and a maintenance task the fetch would start;
  - for a push, each place that says where it goes: a `pushurl`, a second `url`, a
    `pushInsteadOf`, an empty one included, and a remote under `.git/remotes/`.

  Rounds 1 to 4 of the review of `nuc branch claim` each found one more of the last two kinds.

  For a step that writes the working tree, git reads attributes from more places than a checked
  tree shows. Examples are an ignored or untracked `.gitattributes`, one in a nested repository, and
  a flag of the index. The author must have such a step read its attributes from one commit,
  through `--attr-source`, and have its checks read that commit. For `nuc branch`,
  SEC-branch-merges-through-own-driver decides so. Rounds 3 to 6 of the review of
  `nuc branch ready` each found one more such place before the step did so.

  The test must run the command in every form the port calls it, a range of commits and the working
  tree alike. The list of neutralized keys guards only a key whose name is fixed
  (SEC-git-transport-on-users-route). A driver's name changes from repository to repository, so
  only such a test sees a command run under it (Q-7). For a sensor, the stand-in test of
  `tests/git_cli.rs` is that test for everything but a checked-out submodule. The author of a port
  must add each form of a sensor the port adds to the runs of that test.
- **A check's cases are a table** — a new or changed check writes its cases into a table under
  `scripts/fixtures/` before its code, and its self-test reads the table, so a port of the
  checks is held to the same cases. A case expects a key, a rule identifier and a reason word that
  the message ends in, such as `[docs/adr-index:twice]`, and the data of the finding, never its
  wording, so that rewording a message breaks no port.
