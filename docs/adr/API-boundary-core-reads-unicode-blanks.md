# API-boundary-core-reads-unicode-blanks: From template release v0.16.0, `boundary/core` reads every Unicode white space character as a blank, and a byte of no UTF-8 as it reads it today

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the rule `boundary/core`, in `src/rules/boundary_core.rs`, what it reads as a blank in its patterns, in its skip of a comment line, and in its cut of a trailing comment, its unit cases of characters outside ASCII, its `nuc explain` text, and the backlog entry `ported-checks-decide-in-the-c-locale.md`

## Context

`boundary/core` ports the template's `scripts/check-boundary.sh`. No code line of a core script may
call `gh`, the host's CLI, or name the adapter's directory `.github/`. `nuc` decides the rule as the
bash decided it with GNU tools under `LC_ALL=C`, as the parity harness ran it. There a blank is one
of the six bytes of the POSIX space class, as `is_space` in `src/bash.rs` reads it.

The template's CI ran the bash under `C.UTF-8`, as the backlog entry
`docs/backlog/ported-checks-decide-in-the-c-locale.md` records. There glibc's `[[:space:]]` matches
a Unicode space such as U+2003. So `gh<U+2003>api` and `<U+2003>gh api` are calls of `gh` for CI and
none for `nuc`. `nuc` passes what CI failed: fail-open. GNU grep there leaves out a matched line
with a byte of no UTF-8. So `\xffx=gh` fails `nuc` and passed CI: fail-closed.

From the floor v0.16.0 on, the template ships no bash. `nuc` alone decides the rule. The spec of
the plan nuc-0-16-1 promises for 0.16.2 a verdict of `boundary/core` that a Unicode space cannot
pass.

DEV-checks-change-here-against-copies §2 has an ADR of this repository decide each change that
makes a check decide otherwise than the last bash. The ADR names the rule ID, the first release it
decides, and each case of the copies it moves. The copy `check-boundary` of `tests/tables/` holds no
byte outside ASCII.

The gap of `budget/size` lies on template releases v0.13.1 to v0.13.3. From v0.14.0 on the template
counts words by bytes, as `nuc` does. That is below the floor, so nothing is left to decide there.

The maintainer decided on 2026-12-28: a blank is every Unicode white space character, and a byte of
no UTF-8 keeps today's reading.

## Decision

We will have `boundary/core` read every Unicode white space character as a blank, and a byte of no
UTF-8 as it reads it today.

1. **The rule and the release.** The rule is `boundary/core`. The change decides every tree from
   the floor v0.16.0 on.
   - The rule stays blind to the release: it decides every release it decides alike.
   - Its row in `tests/releases.tsv` stays, with no release of change.
2. **A blank.** A blank is every character of the Unicode property White_Space, as Rust's
   `char::is_whitespace` decides it. U+2003, U+00A0, U+0085, and the six bytes of the POSIX space
   class are blanks among them.
3. **Where a blank counts.** The rule reads a blank so in each place where it reads one today:
   - in the patterns of a call, the default, and the assignment, the words that may stand before a
     command among them;
   - in the skip of a comment line, whose first character that is no blank is `#`;
   - in the cut of a trailing comment, before the first blank followed by `#`.
4. **What stays.** Every other reading of the rule stays as today.
   - A letter, a digit, and `_` of a name are ASCII only.
   - A line is split at a newline alone.
   - A file with a NUL byte and `gh` or `.github/` is not decided.
   - Each reason and each message stays.
5. **A byte of no UTF-8.** A byte that is no part of a UTF-8 character keeps today's byte reading.
   It is no blank, and it is no letter, digit, or `_`. So `\xffx=gh` stays a call, fail-closed. A
   lone `\xa0` stays no blank.
6. **The copies.** No case of `tests/tables*.cases` moves. The copy `check-boundary` holds no byte
   outside ASCII.
7. **The unit cases.** The unit cases of the rule that record the reading under `LC_ALL=C` move:
   - `gh<U+2003>api`, `<U+2003>gh api`, and `<U+0085>gh api` become calls, with the reason `cli`;
   - `gh\xa0api`, `a=\xff gh`, and `\xffx=gh` keep their reasons.
8. **The texts.** The `nuc explain` text of `boundary/core` says that a blank is any Unicode white
   space character. The release notes of the `nuc` that carries the change name this ADR and
   `boundary/core` (DEV-checks-change-here-against-copies §4).
9. **The backlog.** The change deletes the entry `ported-checks-decide-in-the-c-locale.md` of
   `docs/backlog/`.

**Out of scope:**

- `budget/size`, whose gap lies below the floor, and which stays as it is;
- every other rule and function that reads `is_space` of `src/bash.rs`, which stays as it is;
- letters outside ASCII in a name, such as `aé=gh`, which a locale such as `en_US.UTF-8` reads as a
  letter;
- the template's own text, which its maintainer writes.

## Latitude

None.

## Alternatives considered

- **Keep the reading of `LC_ALL=C`** — no case moves. But `gh<U+2003>api` passes, which the
  spec of the plan promises it cannot, and no bash of the template decides otherwise any more.
- **Refuse a line where the locales decide otherwise** — the fix the backlog entry names beside
  this one. But a refusal stops the run on a line that a reading can decide, and the user must
  rewrite a line that may be harmless.
- **Read the whole line as text, and a line of no UTF-8 not at all** — Rust's patterns in Unicode
  mode. But `\xffx=gh` would then pass, which is fail-open where today's reading is fail-closed.
- **Read a blank as glibc's `[[:space:]]` under `C.UTF-8`** — the template's CI as it ran. But
  that set is glibc's, and `nuc` links no C library to read it. Unicode's property is one set on
  every machine.
- **Widen letters to Unicode as well** — a name such as `aé` would read as one. But no shell takes
  `aé=gh` as an assignment, and the wider class would turn calls into none: fail-open.

## Sources / Prior art

- `docs/backlog/ported-checks-decide-in-the-c-locale.md`, drafted on 2026-12-17.
- `src/rules/boundary_core.rs` and `is_space` of `src/bash.rs` as they stand on 2026-12-28.
- The copy `tests/tables/check-boundary.txt`, read for bytes outside ASCII on 2026-12-28.
- The Unicode Character Database, the property White_Space in `PropList.txt` —
  <https://www.unicode.org/Public/UCD/latest/ucd/PropList.txt>.
- Rust's `char::is_whitespace` — <https://doc.rust-lang.org/std/primitive.char.html>.

## Consequences

- Positive: a Unicode space cannot hide a call of `gh` in a core script (Q-1).
- Positive: the rule decides one way on every machine, whatever the locale.
- Negative: `boundary/core` no longer decides as the bash did under `LC_ALL=C`. A core script that
  holds such a space beside `gh` turns red on update. Bash splits words at ASCII blanks alone, so
  for bash such a line may be no call. The rule fails it all the same: it fails closed.
- Negative: the rule reads a blank otherwise than `is_space` of `src/bash.rs`, which the other
  ported rules read.
- Follow-ups: the template's text of the boundary, which may name the reading at its next release.

## Enforcement

The unit tests of `src/rules/boundary_core.rs` must cite this ADR with
`Verifies: API-boundary-core-reads-unicode-blanks`. They check:

- that `gh<U+2003>api`, `<U+2003>gh api`, `gh<U+00A0>api`, and `<U+0085>gh api` are calls;
- that `x=gh<U+2003>y` is an assignment of `gh`, and `A=1<U+2003>gh api` a call after an assignment;
- that a line `<U+2003># gh api` is a comment line, and `git log<U+2003># gh` is cut at the comment;
- that `\xffx=gh` and `a=\xff gh` stay calls, and `gh\xa0api` stays none;
- that every other case of the rule keeps its reasons.

`tests/tables.rs` holds the copy `check-boundary` unchanged, as it holds every copy.
