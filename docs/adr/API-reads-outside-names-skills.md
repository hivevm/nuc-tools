# API-reads-outside-names-skills: `nuc` reads outside the repository in two places alone, read-only: `nuc measure` a harness's transcripts from one directory, through a pure adapter per harness, printing numbers and names only, those of skills among them, and `nuc sense review-binding` the one hand-off its caller names, on a way that passes no link the repository carries

- **Status:** 🟡 proposed
- **Date:** 2026-12-20
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc measure` command and its source, the adapter of each harness it reads, the reading of the hand-off `nuc sense review-binding --hand-off` names, the functions of `src/shell/` that read outside the repository, the structural test that holds them, and the tests of `nuc measure` and of that hand-off
- **Supersedes:** [API-reads-outside-without-repo-links](API-reads-outside-without-repo-links.md)

## Context

[API-reads-outside-without-repo-links](API-reads-outside-without-repo-links.md) decided every clause
below but two. `nuc measure` read of a tool call only its name and the size of its output. It
printed no name of a skill.

Issue #148 asks what fills the context. On one branch of the template, cache reads were 22.6 of 24.6
million tokens, and the breakdown could not say which rule or habit caused them. It asks for three
figures: the tokens by skill, what a tool output costs while it stays in the context, and the
context each session begins with. The last two need only sizes and counts. The first needs the name
of a skill, which stands in the input of a tool call. The decision in force forbids printing that.
The maintainer chose on 2026-12-18 to add all three to `--breakdown`.

The name is text the model wrote, so it might be anything. The path of a file a skill holds names
the skill too, and might name the user or a project besides.

The rest of the context is that of the earlier decisions.

From template release v0.10.0 each hand-off states what the work cost in the line
`Measures: tokens <n> | checks <n> s | review rounds <n>`. The design revision reads it, and so
does a template finding (NUC-design-is-revised, NUC-template-learns-from-projects). Only the
harness knows the tokens, so every hand-off of this repository writes `tokens -`. Issue #81 asks
`nuc` to read them.

The forces:

- **The data lies outside the repository.** Claude Code keeps one transcript per session as JSON
  Lines in its configuration directory, under a directory named for the working tree. It keeps one
  transcript per subagent beside it. Every other command of `nuc` reads only inside the repository
  and its git directory, each path resolved through one function that refuses a path outside.
- **The format is the harness's.** It is undocumented and changes with the harness's releases. One
  request of the model spans several lines, each reporting its usage, which grows while the
  request streams: over the maintainer's projects, 387 of 129,741 requests report more than one
  usage. In this repository's sessions, 3749 lines carry 1858 requests, so a naive sum counts about
  twice.
- **The transcripts are private.** They hold prompts, code, tool inputs, and tool outputs. A figure
  is pasted into a pull request, and a finding goes to another repository
  (NUC-template-learns-from-projects §2).
- **The criteria in force.**
  - Q-1 asks a run that cannot decide to fail closed, not to pass.
  - Q-7 forbids running what `nuc` reads, and Q-8 writing outside the repository.
  - Q-10 forbids disclosing a token, and Q-11 the network in checks and hooks.
  - ARCH-rules-outcome-hooks-answer keeps the decisions pure and the effects in one shell.
  - OPS-crates-pass-deny-and-audit allows a crate that widens what `nuc` reads.
- **One harness today.** The template names no harness. A project on another harness gets nothing
  from a reader of Claude Code alone, but a second adapter has no user yet.

The maintainer gave the decisions of the spec `nuc-measure` on 2026-11-16, and those of the ADR
this one supersedes in the same session.

A second read outside the repository met that ADR's rule that only `nuc measure` reads there
(`docs/backlog/review-binding-hand-off-outside-the-repository.md`):

- **The template's workflow names a hand-off outside.** `.github/workflows/review-binding.yml`
  writes the pull request's description to `$RUNNER_TEMP/hand-off.md` and passes that path to
  `scripts/sensor-review-binding.sh --hand-off`. The bash reads the file wherever it lies.
- **`nuc sense` takes the bash's arguments with their meaning.**
  [API-sensor-cores-ask-the-shell](API-sensor-cores-ask-the-shell.md) decides it. `nuc` refused the
  hand-off with `[sense/review-binding:file]`, so the call as the template makes it exits 2.
- **Q-12 guards against the tree.** Its reads stay inside so that a link or a path the repository
  carries cannot steer `nuc` to a file outside. A path the caller passes is no content of the tree:
  the caller can read the file anyway.

The maintainer chose on 2026-12-11 to let `nuc sense review-binding` read that one file, over a
change of the workflow and over reading the hand-off from the standard input.

That ADR read a path through the tree where its directory resolves inside the repository. Four
rounds of review of the pull request that implemented it found the rule too narrow and its
first repairs wrong:

- **A directory link escapes it.** `linkdir/h.md`, with `linkdir` a link the repository carries
  to a directory outside, has a directory that resolves outside. By that rule it is read where it
  lies, which the ADR's own rejected alternative and Q-12 forbid.
- **The directories above, taken by name, refuse too much.** `../h.md` from the root has the
  root among its directories by name, but leaves the repository; the bash reads it.
- **A link resolved at once hides a link inside.** A link outside that leads to a link the
  repository carries resolves past it in one step.
- **The platforms take `..` differently.** Unix takes it where the step before led, a link
  followed; Win32 takes it by name before it follows any link.

The code that closed them takes the way to the file as the platform takes it, each link one level
at a time. The maintainer chose on 2026-12-11 to record that rule. A path whose way passes a link
the repository carries is read through the tree even where a later `..` leaves the repository,
as the bash would read it: Q-12 goes before Q-1 there.

## Decision

We will have `nuc` read outside the repository in two places alone, read-only: `nuc measure` the
transcripts of one directory, and `nuc sense review-binding` the hand-off its caller names.

`nuc measure` reads a harness's transcripts through a pure adapter per harness. It fails closed on
what it cannot read, and prints numbers and names only.

- **The directory.** By default it is Claude Code's directory for this working tree. Its name is
  the one Claude Code 2.1.325 gives. Each UTF-16 unit of the path but an ASCII letter or digit
  becomes `-`. A name over 200 units is cut there and followed by a hash of the path. It lies
  under the configuration directory `CLAUDE_CONFIG_DIR` names, or under its default in the home
  directory. Where `CLAUDE_CONFIG_DIR` is set, a name `CLAUDE_CODE_PROJECT_DIR_NAME` gives stands
  in place of the path's. It is taken only if it is 1 to 64 ASCII letters, digits, `_`, or `-`, and
  no Windows device's name. A session started in a subdirectory or another worktree has a
  directory of its own. An option names another directory.
- **What is read.** Only regular files are read. They are the transcripts in that directory, and
  under each session's directory those of its subagents with the description of each. A symbolic
  link among the entries of that directory or of a `subagents/` directory stops the command. So
  does a file that is not regular where one is read. Nothing outside that directory is read, and
  nothing is written anywhere. Two functions of the shell read outside the repository for
  `nuc measure`, one that lists and one that reads.
- **The adapter.** For each harness, a pure function of the library turns the bytes of its
  transcripts into requests. A request carries its identifier, its usage, its branch, and its time.
  It also carries its session, its subagent, and its tool calls with the sizes of their outputs.
  The adapter reports where a context was compacted as well, and which skill a line invokes or
  loads a file of, with the file's size.
  - The harness is chosen by an option. Claude Code is the default and the only adapter for now.
  - The counting, the selection, and the output are pure functions of those requests, and know no
    harness.
  - The transcripts are parsed with a JSON crate that passes `cargo deny` and `cargo audit`.
- **The figure.** `tokens <n>` is the sum of the input, cache read, cache written, and output tokens
  of every selected request. A request counts once, at the largest of each count its lines
  report.
- **What fills the context.** The breakdown gives three more figures, each from the order of the
  lines in one transcript.
  - The context of a session or subagent at its first request: the input, cache read, and cache
    written tokens of that request.
  - The bytes carried of a tool output: its bytes times the selected requests that follow it up to
    the next compaction. It is an estimate.
  - The tokens by skill: those of the selected requests after an invocation, up to the next one or
    the transcript's end. A request before any invocation counts under no skill. A subagent's
    transcript starts without a skill, whatever started it.
- **The skill's name.** The adapter reads it from three places and keeps the name alone:
  - the input of the call that invokes a skill, without a leading `/`;
  - the directory the harness names before the skill's text, where it lies under one whose name
    ends in `skills`;
  - the path of a file read under `.agents/skills/` or `.claude/skills/`.

  A name is 1 to 64 lower-case ASCII letters, digits, `-`, `_`, or `:`. Any other text becomes
  `unknown`.
- **The selection.** The requests made on the current branch count. Options add branches and a time
  range. No git history is read to find the branches of another. Other branches alone are measured
  from a branch without sessions or a detached HEAD.
- **Fail closed.**
  - A line that does not parse, or a request without the usage the format gives it, stops the
    command with exit 2. The message names the file and the line.
  - No transcript for the selection stops it too. It never prints `tokens 0` for data it did not
    find.
  - A field the adapter does not read is ignored.
- **Numbers and names only.** The output carries token counts, sizes, session identifiers, subagent
  types and descriptions, the names of tools and skills, and the release of the README. It carries
  no prompt, tool output, path a tool named, or other text of a transcript. Of a tool's input it
  carries the name of a skill alone. A draft of a template finding carries no subagent description,
  branch, session identifier, skill, or path either.
- **Nothing sent.** `nuc measure` uses no network and sends nothing. The human posts the figure and
  any finding (NUC-template-learns-from-projects §4).

- **The hand-off.** `nuc sense review-binding --hand-off <path>` reads the file the path names from
  the directory `nuc` runs in, as the bash's `-f` and `cat` read it.
  - The way to the file is taken step by step as the platform takes it. Each symbolic link on it
    is followed one level at a time. `..` goes back from where the step before led on Unix, and
    by name before any link on Windows.
  - A path is read through the tree, as every other path, where the file lies inside the
    repository. So is one whose way passes a symbolic link the repository carries. Such a
    link that leads outside is refused, `[sense/review-binding:file]`, even where a later `..`
    leaves the repository.
  - Any other path is read where it lies: one regular file, or a symbolic link to one. Nothing else
    outside the repository is read for it; the links on its way are read, no file.
  - The file is tested before the change is resolved, and read only where the report needs it.
  - One function of the shell tests and reads such a file, and only for `nuc sense review-binding`.
  - A path that names no file is refused as the bash refuses it.

**Out of scope:** the form of the command's output and its exit codes, which
API-command-line-with-branch decides. The summary across the projects of a machine, a harness
other than Claude Code, and prices. Any other argument of `nuc` that names a file outside the
repository.

## Latitude

None.

## Alternatives considered

- **No name of a skill** — what the decision before this one had, accepted on 2026-12-11 with every
  other clause. The breakdown could then say that a branch was costly, not which skill cost it. So
  this ADR replaced that clause.
- **Every name as the transcript writes it.** No skill is lost under `unknown`. But the field holds
  what a model wrote, and a path or a sentence there would reach a pull request.
- **Only the skills under `.agents/skills/` of the working tree.** No foreign name at all. But the
  harness's own skills and those of plugins cost context too, and would be missing.
- **The tokens of a subagent under the skill that started it.** It shows what a skill cost with its
  helpers. But the transcript of a subagent names no skill, and the link runs through the text of
  two files. The breakdown lists each subagent beside it.
- **The carried cost from the cache reads of each request.** It would be exact in sum. But a request
  reports one count for its whole context, which no output in it can claim.
- **An option of its own for each figure.** The breakdown would stay short. But the three answer the
  same question as the rest of it, and a reader would need to know each option.

- **A script of this repository beside `sensor-work-measures.sh`.** No change to `nuc` or its
  specification. But it would run only here, and a derived project, whose hand-offs ask for the
  same line, gets nothing.
- **A second binary.** It isolates the read outside the repository from `nuc check` and `nuc hook`.
  But it doubles the release tooling, the attestations, and the Action, for one command.
- **A trait per harness that also finds its files.** It is open to the next harness, but with one
  adapter it is indirection without a second caller. The catalogue's entry on ports and adapters
  says it does not fit a small CLI.
- **Claude Code read directly, with no adapter.** It is the simplest. But the counting would learn
  the harness's field names, and a second harness would be a rewrite.
- **Following symbolic links.** It is kinder to a home directory that links the harness's directory
  elsewhere. But the read would leave the one directory where a link points out of it, and the
  option names the real directory instead.
- **Skipping a line that does not parse.** A figure would still come out when the harness changes
  its format. But it would come out low and silently, against Q-1, and a hand-off cannot tell.
- **A JSON reader of `nuc`'s own.** No crate is added. But a parser of foreign input, written once
  for one command, is more to keep and to harden than a crate that `cargo deny` and `cargo audit`
  hold.
- **Finding a `feat/` branch's tickets in git.** A `feat/` branch integrates its tickets by rebase
  and fast-forward, so no ticket branch's name stays in git. Each ticket is measured at its own
  hand-off, and the `feat/` pull request sums the lines, as its template asks.

- **The template's workflow writes the hand-off inside the working tree.** `nuc` would read nothing
  outside. But the call as every derived project makes it today fails until the template changes,
  and in a linked worktree or a submodule `.git` is a file, so no place under it is sure.
- **The hand-off from the standard input, `--hand-off -`.** Nothing is read outside. But the bash
  knows no such argument, so the workflow must change all the same, and the parity with the bash's
  arguments breaks.
- **Keep the refusal.** Q-12 stays as it reads. But the template's own call stays not decided
  under `nuc`, against API-sensor-cores-ask-the-shell.
- **Every hand-off read where it lies, a link in the tree that leads outside included.** One rule
  for every path. But a link the repository carries would steer the read outside, which Q-12
  guards against.
- **Through the tree where the hand-off's directory resolves inside.** The rule this ADR
  supersedes. But a directory link the repository carries resolves outside, and steers the read
  there.
- **Through the tree where any directory above it resolves inside, by name.** It closes the
  directory link. But it refuses `../h.md` and every path that leaves the repository by `..`,
  which the bash reads.
- **Each step resolved at once, a chain of links followed in one.** Short, and the platform
  does the work. But a link outside that leads to a link the repository carries is passed unseen.
- **Only a link whose way ends outside counts.** `linkdir/../x.md` would be read as the bash reads
  it. But the walk would have to judge where each link's way ends after later steps, more code
  at the boundary Q-12 guards, for a call no workflow makes.

## Sources / Prior art

- Issue #148.
- The transcripts of Claude Code in this repository's sessions, read again on 2026-12-20: 66 calls
  of the tool `Skill` with the skill in its input's `skill`, and 64 lines with `isMeta` and
  `sourceToolUseID` that carry a skill's text after `Base directory for this skill: `. A line of
  type `system` and subtype `compact_boundary` stands at each compaction. No session there invoked a
  skill by hand. Three such lines in other projects of the maintainer have the same form without
  `sourceToolUseID`.

- The transcripts of Claude Code in this repository's sessions, read on 2026-11-16. Each line is a
  JSON object; an assistant line carries `requestId`, `gitBranch`, `timestamp`, `sessionId`, and
  `message.usage` with `input_tokens`, `cache_read_input_tokens`, `cache_creation_input_tokens`,
  and `output_tokens`. Subagents are in `<session>/subagents/agent-*.jsonl` with a `.meta.json`.
- Claude Code 2.1.325, its installed `extension.js` and native binary, read on 2026-11-17: the name
  of a working tree's directory (`mS`, `_S`, and the hash `o3`), and the name
  `CLAUDE_CODE_PROJECT_DIR_NAME` gives under a set `CLAUDE_CONFIG_DIR`.
- Anthropic, *Messages API*, the usage object of a response, whose four token counts the
  transcripts copy.
- JSON Lines — <https://jsonlines.org/>.
- `.github/PULL_REQUEST_TEMPLATE.md`: the Measures line and what its tokens count.
- `.github/workflows/review-binding.yml` and `scripts/sensor-review-binding.sh` of template release
  v0.12.0: where the hand-off is written, and how the bash reads it.
- The four rounds of review of pull request #126, 2026-12-11, and the cases each found.
- The Rust standard library, `std::path::Component`, `fs::read_link`, and `fs::canonicalize`, whose
  Windows paths carry the verbatim prefix `\\?\`; Microsoft, *Naming Files, Paths, and
  Namespaces*, on how Win32 normalizes `..` before it opens a path.

## Consequences

- Positive:
  - A hand-off states its tokens, and the design revision can weigh them.
  - A template finding can name its cost without carrying the project.
  - The counting is tested without a harness, on requests the tests build.
  - The design revision can tell which skill, tool, or habit fills the context.
- Negative / trade-offs:
  - A skill of a private plugin is named in the breakdown. The human sees it before pasting it, and
    the draft of a finding carries none.
  - The bytes carried are no tokens and no bill. They rank the outputs.
  - A skill's file read by a shell command counts in no skill's bytes. Agents often read so, and
    the bytes can be far too low.
  - What a compaction keeps or loads again is not counted, so the bytes carried are too low there.
  - A request two transcripts hold counts in the one read first, under the skill invoked there.
  - A skill the human invoked counts twice where a copy of its line has another `uuid`.
  - A plugin's skill is named without the plugin where the human invoked it.
  - `nuc` reads outside the repository. The structural test holds those reads to three functions
    and two commands.
  - The caller of `nuc sense review-binding` decides which file outside it reads. Its report
    carries the commit the hand-off's `Reviewed at:` line names, and no other text of it.
  - A path that passes a link the repository carries and leaves the repository by `..` after it
    is refused, where the bash reads it.
  - The way on Windows is tested by no run there; the tests of it are Unix only.
  - The format is the harness's and will change. Each change stops `nuc measure` until an adapter
    follows it.
  - A JSON crate joins the supply chain.
  - A `feat/` pull request still sums its tickets' lines by hand.
- Follow-ups:
  - A summary across the projects of a machine.
  - An adapter for another harness, and Claude Code's OpenTelemetry export.

## Enforcement

The tests of `nuc measure` cite this ADR with `Verifies:` and run the command on fixture
transcripts in a directory of the test's own:

- a request over several lines counts once;
- a subagent counts with its session;
- the branch and the time range select;
- a line that does not parse, a request without usage, a symbolic link, and no transcript each
  exit 2 with their cause;
- a canary string in every text field of the fixtures appears in no output;
- a skill is named by its name, and any other text in that field as `unknown`;
- the tokens by skill sum to the total;
- an output is carried up to the next compaction, by the selected requests alone;
- the context of a source is what its first request read.

The tests of the hand-off cite this ADR and run `nuc sense review-binding` with a hand-off outside
the repository:

- A hand-off named by an absolute path, a link outside, or a path that leaves the repository by
  `..` is read. It is reported as the bash reports it.
- One that cannot be read is read only where the report needs it.
- A file link and a directory link the repository carries that lead outside are refused. Each is
  named in the tree, through a link to the repository, and by a link outside to it.
- A path that names no file is refused.

A unit test of `src/shell/tree.rs` takes a path by name as Win32 takes it.

The structural test `tests/functional_core.rs` names three functions of `src/shell/` that may read
a path outside the repository: two for `nuc measure` and one for the hand-off. It fails where any
other function reads one.
