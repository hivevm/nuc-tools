# Ticket: An ADR is due on `source` that is not the first word of its line

## What to build

`nuc upgrade` keeps a file the release deletes where an own script sources it
(API-upgrade-keeps-sourced-libraries). It reads a `source` or `.` only as the first word of a line:

- after `&&`, `||`, `;`, `then`, or `do`, it reads nothing;
- behind a line continuation, it reads nothing;
- inside a heredoc or a string, it reads the line as a `source`, which errs toward keeping.

A missed line deletes a library the script still needs, and the take-up is red only when that
script runs. The hand-off of #253 (b8412544, *Doubts*) names it "a candidate for a successor in
0.16.1"; its review needed three rounds on the sourced libraries, each finding a form the reader
missed (a glued quote, a kept file that sources another; d8221dd1, 523438df, and the *Review* of
b8412544).

The decision is the human's: a successor of API-upgrade-keeps-sourced-libraries that names the
forms read after a command separator and across a continuation, or keeping
API-upgrade-keeps-sourced-libraries, which reads the first word only, with release notes that say
so. Propose it through `propose-adr`; build after acceptance.

The reader, `sourced_path` and its neighbours in `src/upgrade.rs`, is a bash parser inside the
module of the plan. The successor may decide to move it beside `src/bash.rs`.

## Acceptance criteria

- [ ] Given the human's choice, when the ADR is proposed, then it lists each form read and each
      form left, with a case of each.
- [ ] Given an own script with `cd "$ROOT" && source lib/a.sh`, when the release deletes
      `lib/a.sh`, then `nuc upgrade` keeps it and lists the line, or the ADR names the form as
      left and a test pins that.

## Read first

- Touches: `src/upgrade.rs`, `src/bash.rs`, `tests/contract.rs`, `tests/support/upgrade.rs`
- ADRs: API-upgrade-keeps-sourced-libraries, in full.

## Blocked by

- None (can start immediately)

## Mode

with the human: an ADR is due, and the human accepts it first.
