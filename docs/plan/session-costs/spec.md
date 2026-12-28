# Spec: nuc 0.16.2 — shorter outputs for sessions and a hand-off written by a command

## Problem

The template's maintainer measured what sessions in the ten projects on `nuc.toml` spend, and
filed three findings (#265, #266, #267). Each names a fixed cost that `nuc` causes or could remove:

- `nuc sense binding-adrs --sections`, which every session runs before non-trivial work, prints
  hundreds of lines for a small change. A change of six paths in the template gave 538 lines; two
  paths of this repository give 650. Most of them are the ADRs whose *Applies to* is prose, with
  their sections, the same for every change. Every line is read once fresh and then from the cache
  on every later turn (#265).
- `nuc gate --verbose` and the sensors print what passed as well as what failed. A green tree gave
  120 lines, and the review hands them to a fresh reviewer (#267).
- The hand-off commit is written by hand and checked only afterwards by `nuc branch ready`. Review
  rounds and extra hand-off commits are spent on its trailers and its Measures line. 70 of 143
  hand-offs carry no token count, since `ready` accepts `tokens -` (#266). This repository's own
  hand-offs write `tokens -` too.

The maintainer decided on 2026-12-28 that this work lands in the release of nuc 0.16.2, after the
milestone of nuc-0-16-1 that #264 gathers, and before the tag. Ticket 21 of nuc-0-16-1, the take-up
of 0.16.2 by this repository, then writes its hand-off with the new command.

## Solution

- A session reads a compact report of the binding ADRs: the sections only of the ADRs whose
  *Applies to* names a path of the change, the prose ADRs one line each, and the sections of a
  named ADR on request.
- A reviewer and a session read a findings-only form of `nuc gate`: findings, skipped checks, and
  the one summary line. The sensor lines the gate prints follow it; `nuc sense` is unchanged.
- A maintainer writes the hand-off with one command from a draft. The command fills the trailers
  and the Measures line, checks what `ready` would refuse before the commit exists, and refuses
  `tokens -` where `nuc measure` can read the harness.

## Existing behaviour

- `nuc sense binding-adrs` reports as the template's `sensor-binding-adrs.sh` of the tree's
  release, byte for byte (API-sensors-ported-or-own). That default stays; the compact form is an
  option the bash does not have. The parity harness and `tests/contract.rs` pin the default.
- `nuc gate` prints one line per check, and `--verbose` adds each check's details. Its default and
  its `--verbose` stay as they are (API-gate-runs-lists-per-release); the gate tests of
  `tests/contract.rs` and `src/gate/tests.rs` pin them.
- `nuc branch ready` ports `scripts/ready-for-main.sh` and accepts `tokens -`
  (API-command-line-explains-clauses §11, API-ready-judges-base-and-main). The contract tests of
  `nuc branch` pin its exits.
- No command writes a commit but `nuc branch claim`; writing the hand-off commit is new.

## Goals served

- G-8: the hand-off's Measures line carries the tokens `nuc measure` prints.
- G-9: the sensors stay ported; the compact and the findings-only forms are additions.
- G-10: `nuc branch` gains the hand-off and refuses what `ready` would before the commit.
- G-11: `nuc gate` gains a findings-only form.
- Q-2 stays: no default output changes.

## User stories

1. As a session starting non-trivial work, I want the binding ADRs of my change in a compact form,
   so that I read what binds me and not the same prose list each time.
2. As a session, I want to print the sections of one prose ADR I decide binds me, so that the
   compact form loses nothing I need.
3. As a reviewer, I want the gate's findings alone, so that I read what failed or was skipped.
4. As a maintainer, I want to write the hand-off from a draft with one command, so that its
   trailers and Measures line are right the first time.
5. As a maintainer, I want the command to refuse what `ready` would refuse, before the commit
   exists, so that no review round or second hand-off commit is spent on metadata.
6. As the template's maintainer, I want hand-offs to carry their token counts, so that the
   projects' cost can be steered.

## Implementation decisions

- The maintainer decided on 2026-12-28, and ticket 01 writes each as an ADR before any code:
  - #267: `nuc gate --findings` prints the findings, the skipped checks, and the summary line; the
    sensor lines the gate prints follow it; `nuc sense` is unchanged.
  - #265: `nuc sense binding-adrs --compact` prints the sections only of the ADRs whose *Applies
    to* names a path, the prose ADRs one line each; a repeatable `--adr <ID>` prints a named ADR's
    sections. The default stays the bash's, byte for byte.
  - #266: `nuc branch handoff <draft>` writes the hand-off commit; it checks no budget line, which
    the gate's `budget/size` holds. `nuc branch ready` refuses `tokens -` only where `nuc measure`
    can read the harness's transcripts of the branch.
- Each changes the command line of `nuc` (API-command-line-explains-clauses), and two touch a
  ported sensor or subcommand.
- The compact form and the findings-only form are options; whether either becomes a default is
  the template's to decide once its skills name them, and is out of this milestone.
- The hand-off command reads the draft, the reviewed commit, the target, `nuc measure`, and the
  seconds of the gate's last run, which the gate records for it.
- How `--findings` combines with `--verbose`, `--ci`, and `--only`, and where the gate records
  the seconds of its last run, the ADRs decide.

## Testing decisions

- Contract tests on fixture repositories, as for `nuc sense`, `nuc gate`, and `nuc branch` today;
  the golden path is `tests/contract.rs` for the sensors, the gate, and `nuc branch ready`.
- The default outputs are pinned before any change, where no test pins them yet.
- The isolation table gains a row for each new command or option (`tests/isolation.rs`).

## Out of scope

- The template's session start in its AGENTS.md, its review skill, and its hand-off form: the
  template points them at the new forms once they are released.
- Changing a default output of a ported sensor or of `ready`.
- A hand-off that names the one it replaces (#266, last paragraph): a later milestone.
- A budget-line check in `nuc branch handoff`: none, as decided on 2026-12-28.
- A findings-only form of `nuc sense <name>`.

## ADR impact

Bound: API-sensors-ported-or-own, API-gate-runs-lists-per-release,
API-command-line-explains-clauses, API-ready-judges-base-and-main, and
API-reads-outside-measure-alone; of the template, its ADR on the hand-off's five sections, which
`ready` reads where a tree carries it. Ticket 01 proposes the ADRs of the three
forms; no code before the maintainer accepts them.
