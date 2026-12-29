# API-reads-outside-measure-alone: `nuc` reads outside the repository in one place alone, read-only: `nuc measure` a harness's transcripts from one directory, through a pure adapter per harness, printing numbers and names only, those of skills among them

- **Status:** 🟢 accepted
- **Date:** 2026-12-21
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc measure` command and its source, the adapter of each harness it reads, the functions of `src/shell/` that read outside the repository for it, the structural test that holds them, and the tests of `nuc measure`

## Context

Q-12 keeps every read of `nuc` inside the repository, but for what an ADR in force names. One such
read is the transcripts of a harness in one directory, which `nuc measure` reads. The hand-off
commands read them too, through the same functions (API-branch-handoff-fills-measures §7). Other
ADRs decide reads of their own, such as the map file of `nuc remap`
(API-remap-names-its-differences §3).

An earlier record let `nuc` read a second thing outside the repository: the hand-off file that
`nuc sense review-binding --hand-off` named. Since template release v0.13.1 a hand-off is a commit.
No tree `nuc` decides has a hand-off file, so #184 removed the function that read one, and
`--hand-off` is a usage error on every tree.

An earlier record had `nuc measure` read of a tool call only its name and the size of its output.
It printed no name of a skill.

Issue #148 asks what fills the context. On one branch of the template, cache reads were 22.6 of 24.6
million tokens, and the breakdown could not say which rule or habit caused them. It asks for three
figures: the tokens by skill, what a tool output costs while it stays in the context, and the
context each session begins with. The last two need only sizes and counts. The first needs the name
of a skill, which stands in the input of a tool call. The decision until then forbade printing that.
The maintainer chose on 2026-12-18 to add all three to `--breakdown`.

The name is text the model wrote, so it might be anything. The path of a file a skill holds names
the skill too, and might name the user or a project besides.

From template release v0.10.0 each hand-off states what the work cost in the line `Measures: tokens
<n> | checks <n> s | review rounds <n>`. The design revision reads it, and so does a template
finding (NUC-design-is-revised, NUC-template-learns-from-projects). Only the harness knows the
tokens, so every hand-off of this repository wrote `tokens -` before `nuc measure`. Issue #81 asked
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
  - ARCH-rules-hooks-plans-with-findings keeps the decisions pure and the effects in one shell.
  - OPS-crates-pass-deny-and-audit allows a crate that widens what `nuc` reads.
- **One harness today.** The template names no harness. A project on another harness gets nothing
  from a reader of Claude Code alone, but a second adapter has no user yet.

The maintainer gave the decisions of the spec `nuc-measure` on 2026-11-16, and those on its
transcripts in the same session. The maintainer chose on 2026-12-21 to restate the decision without
the read of the hand-off file, over leaving the old record in force.

## Decision

We will have `nuc` read outside the repository in one place alone, read-only: `nuc measure` the
transcripts of one directory.

Of the reads outside the repository, this ADR decides that one. The reads another ADR decides stand
beside it, as *Out of scope* names them.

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
  `nuc measure`, one that lists and one that reads. `nuc branch handoff` and `nuc branch ready`
  read the transcripts through the same two functions and the same adapter, as
  API-branch-handoff-fills-measures §7 decides.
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

**Out of scope:**

- the form of the command's output and its exit codes, which API-command-line-explains-clauses
  decides;
- the summary across the projects of a machine, a harness other than Claude Code, and prices;
- any argument of `nuc` that names a file outside the repository;
- the reads outside it that other ADRs decide, such as the lock of `nuc gate` and the map file of
  `nuc remap`;
- when the hand-off commands read the transcripts, which API-branch-handoff-fills-measures
  decides.

## Latitude

None.

## Alternatives considered

- **No name of a skill** — what the decision before this one had, accepted on 2026-12-11 with every
  other clause. The breakdown could then say that a branch was costly, not which skill cost it. So a
  later record replaced that clause.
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
- **A second read outside the repository, the hand-off file of
  `nuc sense review-binding --hand-off`** — what an earlier record decided, for a tree before
  template release v0.13.1. From that release on the hand-off is a commit, and `nuc` decides no
  tree before the floor v0.16.0 (API-floor-at-v0-16-0). The read binds no code.
- **Keep the record before this one in force.** No new record. But it decides a read that no
  code makes, and Q-12 no longer names it.
- **A successor for the hand-off's part alone.** The record of `nuc measure` would stay as it is.
  But a successor supersedes a record whole, and an accepted record is not edited, so the decision
  of `nuc measure` would have to move all the same.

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
- Pull request #184, which removed the read of the hand-off file, and the specification as #187
  left it.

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
  - `nuc` reads outside the repository. The structural test holds those reads of this decision to
    two functions, which `nuc measure` and the hand-off commands call.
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

The structural test `tests/functional_core.rs` names the two functions of `src/shell/` that may
read a path outside the repository for `nuc measure`. It fails where any other function reads one
that no other ADR names.
