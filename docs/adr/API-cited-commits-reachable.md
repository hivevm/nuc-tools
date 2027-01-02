# API-cited-commits-reachable: A rule `docs/cited-commits`, off until a `nuc.toml` names it, fails a commit that a document under `docs/` cites where `HEAD` does not reach it, and fails it as `shallow` where a shallow clone cannot tell

- **Status:** ⚪ superseded by API-cited-template-commits-pass
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the rule `docs/cited-commits` in `src/rules/`, its two reasons, its `decides`, and its explain text, the answers of git it takes from the shell, its entry in the rules `nuc` carries and in the list of rule keys beside the contract test, and its tests in `tests/check.rs`

## Context

A document cites a commit by its hash, such as a ticket that names the commit of a fix. A rebase
rewrites the commits it moves, and a fixup folded into an earlier commit rewrites every commit
after it. A document that cites one of them then names an object that no branch holds once the
branch is merged. Git drops the object at its next collection. After its merge, an ADR in force
changes only by a successor (NUC-decisions-are-proposed-then-accepted §6).

Issue #332 found two projects that wrote a check for it, each after a rebase:

- mbrigl/imedge: `scripts/check-cited-commits.sh`, with its fixture table. It reads the Markdown
  files git tracks under `docs/`, but the `NUC-` ADRs. It fails a word of 7 to 40 lower-case hex
  digits that names a commit which is no ancestor of `HEAD`. In a shallow clone it passes such a
  word with a note.
- mbrigl/opamp-fleet: `scripts/report-cited-commits.sh`, a sensor over the plan and the backlog
  that fails nothing.

A rule of `nuc` is a function of values (ARCH-rules-hooks-plans-with-findings). Which object a word
names, and whether `HEAD` reaches it, only git can answer. The shell asks git, and the core takes
the answers as values, as `shell/mode` takes the entries of `git ls-files -s`.

Forces:

- Q-1: a check that cannot decide never passes.
- Q-6: a tool update turns no green project red. A new rule ships off.
- DEV-checks-change-here-against-copies §2 asks an ADR of this repository for each change of what
  a check decides.
- `docs/adr-clauses` is the prior art of a rule off by default
  (API-clause-citations-name-held-clauses).

The maintainer decided on 2027-01-01, in `docs/plan/nuc-0-16-15/spec.md`, that the rule fails a
shallow clone with the reason `shallow`.

## Decision

We will have a rule `docs/cited-commits`, off by default, fail each word of a document under
`docs/` that names a commit `HEAD` does not reach.

1. **The rule.** The rule's key is `docs/cited-commits`, with the reasons `unreachable` and
   `shallow`.
   - The rule runs only where the `rules` array of `nuc.toml` names it.
   - No template release names it, so it ships off (Q-6).
   - The rule decides from `nuc` 0.16.15 on. Its `since` is the earliest release `nuc` decides.
2. **The files read.** The rule reads each file git tracks under `docs/` whose name ends in `.md`,
   as the working tree holds it.
   - It skips each `NUC-` ADR, `docs/adr/NUC-*.md`. The template ships it, and a commit it cites is
     the template's (NUC-base-is-fixed §1).
   - It skips a file git does not track, a file outside `docs/`, and a file that is no Markdown.
3. **The words.** A word is a run of letters, digits, and `_`. Any other character ends it, so a
   hyphen before a hash leaves the hash a word of its own.
   - The rule reads each word of 7 to 40 characters that are all lower-case hex digits, `0` to
     `9` and `a` to `f`. A word of decimal digits alone is read too.
   - Upper-case hex is not read.
   - A word in a code span is read as any other.
4. **The objects.** The shell asks git which object each word names, once for all words, as
   `git cat-file --batch-check` answers.
   - In a repository that is not shallow, a word that names no object passes. A word that names
     more than one object passes. So does a word that names a blob, a tree, or a tag.
   - For each word that names a commit, the shell asks git whether that commit is an ancestor of
     `HEAD`, as `git merge-base --is-ancestor <commit> HEAD` answers. It asks once per commit.
   - The shell asks too whether the repository is shallow, as
     `git rev-parse --is-shallow-repository` answers.
5. **The findings.** The core takes the words, the objects, the answers of ancestry, and whether
   the repository is shallow, as values.
   - A commit that is not an ancestor fails as `unreachable`, in a repository that is not shallow.
   - In a shallow repository, such a commit fails as `shallow`. There git cannot tell an ancestor
     beyond the shallow commits from a commit no branch holds (Q-1).
   - In a shallow repository, a word that names no object fails as `shallow` too. A clone by
     `--depth` lacks the objects beyond its end, so a word of no object may name an ancestor
     there (Q-1).
   - Each finding stands at the line of the word, and its message names the word.
   - A commit that another branch holds and `HEAD` does not reach fails too. The branch cites it
     only once it holds it.
   - Where git answers neither yes nor no, the rule cannot decide, and `nuc check` exits 2 as it
     does for an input it cannot read.
6. **The copies.** A tree of no release names the rule, so no case of the copied tables or of the
   contract fixtures moves. `tests/tables.cases` gains no line. A tree of v0.16.0 or later whose
   `nuc.toml` does not name the rule gets the output of `nuc check` byte for byte as before.
7. **The record of the rule.** The rule's `decides` names this ADR. `nuc explain
   docs/cited-commits` prints its text, which says that the rule ships off and that it needs a
   clone that is not shallow. The key joins the list kept beside the contract test.

**Out of scope:**

- a citation outside `docs/`, such as in a comment of the code;
- the fetch depth of a workflow, which each project sets;
- the turning on of the rule in a template release, which the template's maintainer decides.

## Latitude

None.

## Alternatives considered

- **Pass a shallow clone with a note, as the project's script does** — a CI job that checks out
  one commit stays green. But that passes what the rule could not decide, against Q-1.
- **A sensor over the plan and the backlog, as mbrigl/opamp-fleet's** — fails nothing. But a
  citation in an accepted ADR cannot be corrected after its merge, so it must fail before.
- **Every file under `docs/`, not the Markdown alone** — wider. But the project's fixture table
  passes a file that is no Markdown, and its cases are the rule's.
- **The untracked files read too** — a new document checked before `git add`. But the project's
  script reads the tracked files alone, and a commit stages each file it holds.
- **A word with a letter only, as mbrigl/opamp-fleet reads one** — no number is read. But about
  one abbreviated hash in 27 has no letter, and the project's script reads those too.
- **The core asks git through a trait** — one call per question. But every question is known once
  the words are read, so the core takes the answers as values.

## Sources / Prior art

- Issue #332, check 4, and the survey of 2027-01-01.
- mbrigl/imedge: `scripts/check-cited-commits.sh` and `scripts/fixtures/check-cited-commits.txt`;
  mbrigl/opamp-fleet: `scripts/report-cited-commits.sh`. Both read on 2027-01-01 through `gh api`.
- git, *git-cat-file* `--batch-check`, *git-merge-base* `--is-ancestor`, and *git-rev-parse*
  `--is-shallow-repository`.
- `src/rules/shell_mode.rs`, the prior art of a rule that takes the answers of git as values.
- The plan `docs/plan/nuc-0-16-15/spec.md` and the maintainer's decisions of 2027-01-01.

## Consequences

- Positive: a project that names the rule finds each citation a rebase left dead, before the
  branch is merged.
- Positive: a tree of any release is decided as before, since no release names the rule (Q-6).
- Negative: a CI job that names the rule needs a clone that is not shallow, such as a checkout
  with a fetch depth of 0. A shallow clone fails every cited commit it does not reach, and every
  word the rule reads that names no object there, such as `deadbeefcafe`.
- Negative: a number of 7 digits or more that is the prefix of a commit `HEAD` does not hold
  fails. The chance is about once in 10^5 numbers of 7 digits among 3,000 commits.
- Negative: the rule asks git on each run where it is on, which costs one call for the objects and
  one per cited commit.
- Negative: a `nuc.toml` that names the rule needs `minimum` 0.16.15.
- Negative: a commit of another repository, such as the template's, passes or fails by the refs
  the clone holds. In a clone that is not shallow, it passes where no ref holds its object, and
  fails where a fetched ref or tag holds it.
- Negative: a commit a rebase rewrote is in no fresh clone, so a CI job passes it. The rule finds
  it in the author's repository, before git drops the object.
- Follow-ups: the rule named in a template release.

## Enforcement

`tests/check.rs` must cite this ADR with `Verifies: API-cited-commits-reachable`. It must check
each case of the fixture table of mbrigl/imedge, on fixture repositories whose `nuc.toml` names
the rule. The cases of a shallow clone fail as `shallow`:

- A document that cites an ancestor of `HEAD` passes, by 7 digits and by 40.
- A commit that a rebase rewrote fails as `unreachable` at its line, and so does a commit of a
  branch `HEAD` does not hold.
- A hash after a hyphen, in backticks, and in a file in a subdirectory of `docs/` each fail. Of a
  line that cites an ancestor and another commit, only the other is named.
- Outside a shallow clone, a word that names no object passes, and so do the parts of a UUID. A
  blob, a tree, a tag, and a prefix that two objects share each pass.
- Upper-case hex, a hash inside a longer word, and six digits are not read.
- In a shallow clone, an ancestor beyond its end, a commit `HEAD` does not hold, and a word that
  names no object each fail as `shallow`.
- A `NUC-` ADR, a file outside `docs/`, a file that is no Markdown, and an untracked file are not
  read. A project ADR is read.
- A repository without documents passes.

On the same tree, a `nuc.toml` that does not name the rule gives no finding of it. The table
harness passes with `tests/tables.cases` as it stands. The contract test of rule keys holds the
key, and `nuc explain docs/cited-commits` prints a text that names this ADR.
