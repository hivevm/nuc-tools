# Ticket: The specification's G-2, G-8, Q-7, and Q-12 after template release v0.13

## What to build

A change of `docs/SPECIFICATION.md`, which is the maintainer's
([NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md)). Four of its texts no longer
say what the tests of `nuc` 0.4.0 decide. The spec `nuc-v0-13` left them outside the grant the
maintainer gave it on 2026-12-16 and named them under *Out of scope*. The drafts below are this
revision's; the maintainer words, takes, or drops each.

- **G-2** holds every hook to its bash hook. `hook/push-fixups` refuses where no bash hook does
  (API-hook-refuses-fixups-for-main). A draft of the sentence: "…, which refuses or passes exactly
  as the bash hook of that release does, and as that of v0.11.0 on a tree of an earlier release;
  a `hook/` rule that ports no bash hook refuses only where `nuc.toml` lists it, as its ADR
  decides."
- **G-8** counts the tokens "as the Measures line of the pull request template counts them". The
  template's line has carried no tokens since v0.13.0, and `nuc measure` counts each request toward
  the branch its message names. A draft: "…prints the tokens the harness's sessions on that branch
  read and wrote, each request counted toward the branch its message names, or stops with exit 2
  where it cannot read them."
- **Q-7** names the scripts of the runner's list that `nuc gate` executes. From v0.13.1 the runner
  also runs the scripts its host loop finds under `scripts/host/`
  (API-gate-reads-closed-runner-forms). A draft: "`nuc gate` executes only the scripts of the
  runner's list and of its host loop that it does not run in-process, and the checks `nuc.toml`
  declares, …".
- **Q-12** names `nuc sense review-binding` reading "the one hand-off file its caller names with
  `--hand-off`". From v0.13.1 the sensor reads the hand-off from a commit and takes no file. A
  draft: "…and, on a tree before template release v0.13.1, `nuc sense review-binding` the one
  hand-off file its caller names with `--hand-off`."

The accepted ADRs that cite each criterion, which a change of its wording may move, as the
maintainer judges:

- G-2: ARCH-rules-hooks-plans-with-findings, API-gate-reads-closed-runner-forms,
  API-hook-contract-runs-gate, API-hook-refuses-fixups-for-main, TEST-parity-corpus-from-v0-11,
  TEST-hook-scenarios-on-bash-hooks;
- G-8: none;
- Q-7: fifteen ADRs; of them API-gate-reads-closed-runner-forms and SEC-gate-runs-declared-commands
  state what `nuc gate` executes;
- Q-12: API-reads-outside-without-repo-links, which names the hand-off file, and six others.

## Acceptance criteria

- [ ] Given the maintainer's wording of each criterion, when the change lands in a commit of its
  own, then `scripts/check-traceability.sh` passes, and each test that cites the criterion still
  decides it as worded.
- [ ] Given a criterion the maintainer drops from this ticket, when the hand-off is written, then
  it names the criterion and that it stays as it reads.
- [ ] Given an accepted ADR whose text the new wording contradicts, when the hand-off is written,
  then it names the ADR for a successor or for the ticket
  `docs/plan/revision-2026-12-17/09-the-next-normalization-restates-the-drifted-text.md`.

## Read first

- Touches: `docs/SPECIFICATION.md`
- NUC-documents-are-fixed §2, NUC-decisions-are-proposed-then-accepted §7
- The ADRs named above, by header, *Decision*, and *Enforcement*

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the maintainer's, and this ticket only drafts.
