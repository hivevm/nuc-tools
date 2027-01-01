# Ticket: The gate lints the code for Windows too

## What to build

`nuc gate` runs clippy for the host's target alone. A helper or a constant that only the Unix
tests use is dead code on Windows, and `-D warnings` turns it into an error there. Only the job
`portability` on `windows-latest` sees it, after the push. This happened three times:

- 9d719251 (2026-11-21), the helpers of the Unix-only push tests;
- eec7c53f (2026-12-26), the Unix-only helpers of the tests;
- 97e7f620 (2026-12-31), a headline constant of the Unix tests alone, on `feat/nuc-0-16-10`,
  ticket 05 of template-governance, after its review.

Each cost a push and a run of CI, and the last one a commit that no review read. Clippy for
`x86_64-pc-windows-gnu` finds each of them without a Windows host. clippy only checks and never
links, so no MinGW linker is needed. It took 5 s on 2027-01-01, with the dependencies already
built for that target.

Make the gate run it:

- the Dev Container installs the target `x86_64-pc-windows-gnu` for the pinned toolchain, for
  example by `targets` in `rust-toolchain.toml`;
- `nuc.toml` declares a fifth `cargo` table, the lint for that target, after the lint of the host.

OPS-toolchain-checks-held-as-tables §2 and §5 allow only the four tables of clause 2 to run
`cargo`. So a successor of that ADR decides the fifth table first, under
DEV-own-clauses-change-by-supersession.

## Acceptance criteria

- [ ] Given a test helper under `#[cfg(unix)]` use only, with no `cfg` of its own, when
      `nuc gate` runs on Linux, then the Windows lint fails and names the helper.
- [ ] Given the tree of `main`, when `nuc gate` runs in the Dev Container, then the Windows lint
      passes, and the gate prints its time.
- [ ] Given the change, when it lands, then an accepted successor of
      OPS-toolchain-checks-held-as-tables decides the fifth table, and the README's Lint command
      names it.

## Read first

- Touches: `nuc.toml`, `rust-toolchain.toml`, `.devcontainer/devcontainer.json`, `README.md`
  (*Build, Test & Run*), `.github/workflows/`
- ADRs: OPS-toolchain-checks-held-as-tables §1, §2, §5, §6; DEV-own-clauses-change-by-supersession.
- `docs/CONVENTIONS.md`, the two entries on what only CI's Windows job sees.
- Skill: `propose-adr` for the successor.

## Blocked by

- None (can start immediately)

## Mode

with the human: the fifth table needs a successor ADR, which the human accepts.
