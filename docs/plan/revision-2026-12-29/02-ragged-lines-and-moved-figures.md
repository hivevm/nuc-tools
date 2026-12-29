# Ticket: Rewrap the lines the take-up of v0.18.0 left short, and reword two moved figures

## What to build

The take-up of v0.18.0 (#283) split the lines the longer identifier `NUC-hooks-and-index-run-nuc`
pushed past the width with a script that, by the implementer's account, used line numbers from
before its own inserts. It left lines short in the middle of a paragraph or a comment, which neither
`docs/prose-width` nor `comments/width` sees, since both bound only the longest line. In the
project's own files these stand on `main` at 2095467c:

- `README.md` lines 564 ("which"), 640 (`` `nuc gate`. `` alone, then a new sentence on the next
  line), and 657 ("refuses with");
- `CONTRIBUTING.md` line 117 ("the host");
- `tests/hooks.rs` line 1578, a doc comment ended before "point 5)";
- `src/rules/hooks_pin.rs` line 5 ("//! pins the") and `src/rules/hooks_toml.rs` line 4
  ("//! as `nuc`");
- `.github/scripts/check-gates.sh`, the comment "(clause 4;" over three lines near line 34;
- the string continuations in `format!` of `hooks_pin.rs` and `hooks_toml.rs` whose indentation
  no longer matches the line above (the `release` and `absent` findings), and in
  `tests/check.rs` near line 4106.

The lines in accepted ADRs stay for the normalization (ticket 08).

This ticket also takes the backlog entry *Two comments name a state the work moved past*, which
the take-up did not take though it touched `nuc.toml`:

- the comment above the table `Own ShellCheck` of `nuc.toml` says the rest of the shell lint,
  "such as its refusal of 'sed -i'", has no port yet; `nuc` 0.16.1 ports `shell/sed-in-place` and
  this `nuc.toml` turns it on;
- the doc comment of `rules::RELEASES` in `src/rules/mod.rs` calls v0.15.0 the earliest release
  `nuc` decides; the floor is v0.16.0, and the comment of `EARLIEST` names `placement::KNOWN`.

Reword both by the constant, not the value (CONVENTIONS, *Prose names the constant, not its
value*). The doc comments of `tests/contract.rs` `check_decides_a_tree_of_each_release_it_knows`
and of `EIGHTEEN` in `src/gate/lists/tests.rs` name the newest release by its value too; reword
them where the test still holds.

## Acceptance criteria

- [ ] Given the files above, when they are read, then each paragraph and comment is wrapped to the
      width with no line ended before a word that fits it, and `nuc gate` passes.
- [ ] Given `nuc.toml` and `src/rules/mod.rs`, when their comments are read, then neither names
      a port as missing that `nuc` has, nor v0.15.0 as the earliest release `nuc` decides.
- [ ] Given the change, when it lands, then `docs/backlog/comments-name-a-moved-figure.md` is
      gone.

## Read first

- Touches: `README.md`, `CONTRIBUTING.md`, `tests/hooks.rs`, `src/rules/hooks_pin.rs`,
  `src/rules/hooks_toml.rs`, `src/rules/mod.rs`, `.github/scripts/check-gates.sh`, `nuc.toml`,
  `tests/check.rs`, `tests/contract.rs`, `src/gate/lists/tests.rs`,
  `docs/backlog/comments-name-a-moved-figure.md`
- Conventions: *Prose names the constant, not its value*.
- Order: ticket 01, if taken, rewrites the same messages; take this one after it, or leave its
  `format!` lines to it.

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. Text and comments only, no
behaviour; `nuc gate` decides it.
