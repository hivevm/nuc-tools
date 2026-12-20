# The ported boundary check, and the budget check up to v0.13.3, decide as GNU tools under the C locale, the template's CI otherwise

Observed: on 2026-12-17, in the work on tickets 14 and 15 of `nuc-v0-13`. `nuc` decides
`budget/size` and `boundary/core` as their bash checks do with GNU tools under `LC_ALL=C`, as the
parity harness runs them. The template's `scripts/check-budget.sh` and `scripts/check-boundary.sh`
set no locale. Its CI runs them on the runner image ubuntu-26.04, whose `wc` is that of uutils and
whose locale is `C.UTF-8`, as GitHub documents the image; no session confirmed the locale. There
the bash decides otherwise:

- `check-boundary.sh`, by the locale:
  - glibc's `[[:space:]]` matches a Unicode space such as U+2003 under `C.UTF-8`. So
    `gh<U+2003>api` and `<U+2003>gh api` are calls of `gh` for CI and none for `nuc`, which passes
    what CI fails: fail-open.
  - GNU grep leaves out a matched line with a byte of no UTF-8 there. So `\xffx=gh` fails `nuc`
    and passes CI: fail-closed.
  - Under `en_US.UTF-8`, `[A-Za-z]` takes `é`, so `aé=gh` is a call there.
- `check-budget.sh`, by the `wc` of CI, whatever the locale:
  - uutils' `wc -w` counts `x<U+2003>x` as 2 words even under `C`, where `nuc` counts 1. `nuc`
    passes an item that CI finds over its line: fail-open.
  - It counts `voilàx` as 1 word, where `nuc` counts 2: fail-closed.
  - GNU `wc` differs by locale too, on a contributor's machine: under `C.UTF-8` it counts
    `x<U+2003>x` as 2 and `voilàx` as 1.

After ticket 21 of `nuc-v0-13`, `nuc gate` and the template's CI can disagree on a change that adds
such a byte. Template release v0.14.0 counts the rule text by bytes, without `wc`, and `nuc` counts
a tree of it alike, so the budget check differs on a tree of v0.13.1 to v0.13.3 alone.

The fix: decide with the human for the boundary check: the template's check sets `LC_ALL=C`, which a
template finding asks, or `nuc` refuses a line where the locales decide otherwise.

Where: `src/rules/boundary_core.rs`.

Drafted: 2026-12-17
