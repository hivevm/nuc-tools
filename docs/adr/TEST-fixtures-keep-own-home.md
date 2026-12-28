# TEST-fixtures-keep-own-home: Tests build their repositories through the real git CLI in fresh temporary directories, under a cleared environment with a `HOME` of the test run's own

- **Status:** 🟢 accepted
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** every test that needs a git repository, the test helpers that build one, the environment the tests run under, and the `HOME` they pass to git and to `nuc`
- **Supersedes:** [TEST-fixtures-with-own-home](TEST-fixtures-with-own-home.md)

## Context

This ADR carries every clause of TEST-fixtures-with-own-home and changes only where its
enforcement finds the rule of the project layout. The project takes up template release v0.15.0,
which drops `scripts/check-docs.sh`. Its rule `docs/project-layout` is a rule of `nuc check`.

The rest of this section is the context of TEST-fixtures-with-own-home, as it stood.

`nuc` reaches git only through its CLI, so that it behaves as git does
([SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md)); a test that mocks git
would test the mock. The template's self-tests showed what an inherited environment does to
fixtures: a `GIT_DIR` leaked from a hook into them, and they acted on the wrong repository. The
tests of this project run from the pre-push hook as well
([NUC-checks-run-by-nuc §3](NUC-checks-run-by-nuc.md)), so they meet the same environment. Q-8 and
Q-9 are decided by tests that observe what `nuc` writes and which repository it acts on, which needs
repositories a test owns entirely, and Q-4 asks the same suite to pass on four platforms.

A cleared environment that passes the parent's `HOME` still hands every git a test runs, and every
git `nuc` runs under it, the global configuration of whoever runs the suite. A developer's global
`merge.conflictStyle` decides whether a merge writes a base section, a global `core.fsmonitor`
starts a monitor in a fixture, and a global `core.attributesFile` with an `eol` attribute changes
the bytes a fixture checks out. A key set in the repository's own configuration closes that key
only, and the next key a test depends on meets the same gap. SEC-git-transport-on-users-route keeps
the system and the global configuration in effect for the git `nuc` runs, so that git behaves as it
does for the user; that governs `nuc`, not the environment a test gives it.

## Decision

We will have each test needing a git repository build it with the real git CLI, in a fresh
temporary directory, under its own `HOME`.

The test's processes run under a cleared environment. Their `HOME` is an empty directory.

- **No committed repositories:** no `.git` directory and no archive of one is checked in; a
  fixture is the sequence of git commands that builds it.
- **No mock of git:** a test that needs git runs git. A stand-in that records its environment and
  arguments is allowed only to test what the shell passes to git.
- **Cleared environment:** the helpers that run git or `nuc` in a test pass the allowlist the shell
  passes, `HOME` excepted. They add a fixed author, committer, and date. So an inherited `GIT_*`
  variable or a user's identity changes nothing.
- **A `HOME` of the test run's own:** in place of the parent's, the helpers pass one empty
  directory per test process to git and to `nuc` alike. It lies under the system's temporary
  directory and outside any repository. A test may hand `nuc` the parent's environment on purpose,
  to show what the shell clears. It sets this `HOME` over the parent's as well. So no global
  configuration reaches a fixture, through git or through the git `nuc` runs. No test writes into
  it; a test that needs a global configuration gives its child a `HOME` of its own.
- **The system configuration stays:** the configuration of the system git is installed with is
  read as before. A fixture sets in its own configuration what the system's may change for it.
  `core.autocrlf` is among them, as git for Windows sets it there.

**Out of scope:**

- the parity harness and its corpus, a decision of its own;
- the test framework and crates;
- the configuration the git `nuc` runs reads outside the tests, which
  SEC-git-transport-on-users-route governs;
- a test that reads this project's own repository rather than a fixture. Its git runs as the
  developer's does, `safe.directory` included.

## Alternatives considered

- **Committed fixture repositories or archives** — opaque in review, and a committed `.git` is
  repository content a fork could shape.
- **A mocked git** — fast, but it tests the mock, not git's behaviour, which the constraints chose
  the CLI to keep.
- **The tests' environment inherited** — the leak of `GIT_DIR` from a hook into the template's
  self-tests is the case this decision closes.
- **The shell's allowlist passed whole, the parent's `HOME` included** — the record's first
  decision on the tests' environment, which held every other clause above. It did not stand: the
  parent's `HOME` handed every fixture the global configuration of whoever ran the suite, and a
  developer's `merge.conflictStyle` or `core.attributesFile` changed what a test saw.
- **The parent's `HOME`, each key set in the fixture's own configuration** — closes a key only
  after a run has met it, on the machine of whoever met it.
- **`GIT_CONFIG_GLOBAL` set to the null device for the tests' git** — closes the global
  configuration for the git a test runs, but the shell clears every `GIT_*` variable, so the git
  `nuc` runs reads the parent's global configuration still.
- **A `HOME` per fixture** — keeps one fixture from seeing what another left in its `HOME`, which
  no test writes; it ties every call of `nuc` or git to a fixture, and a call outside one would
  need a way of its own.
- **The system configuration turned off as well** — `GIT_CONFIG_NOSYSTEM` would reach only the
  tests' git, since the shell clears it for the git `nuc` runs; and a developer changes the system
  configuration only as an administrator, while CI's images are fixed.

## Sources / Prior art

- [git(1), *Environment variables*](https://git-scm.com/docs/git#_environment_variables): the
  variables a hook inherits, `GIT_AUTHOR_DATE`, `GIT_COMMITTER_DATE`, `GIT_CONFIG_GLOBAL`, and
  `GIT_CONFIG_NOSYSTEM`.
- [git-config(1), *Files*](https://git-scm.com/docs/git-config#FILES): the global configuration
  read from `$HOME/.gitconfig` and `$XDG_CONFIG_HOME/git/config`, the latter defaulting under
  `HOME`, and the system configuration read from the installation's own file.
- The template's self-tests under `scripts/`, which build their fixture repositories the same way.
- `tests/support/`, the shared fixture helpers, which build each repository and run git and `nuc`
  under the cleared environment and the `HOME` of the test run.

## Consequences

- Positive: the tests run alike from a shell, from a hook, and in CI, and on every developer's
  machine whatever their global configuration; a fixture reads as the git commands that built it.
- Negative / trade-offs: every repository test spawns git, which is slower than a mock, most on
  Windows. In the tests, the git `nuc` runs reads no global configuration, so a behaviour of `nuc`
  that depends on a user's global configuration, `safe.directory` in a container among it, is
  decided by no test; SEC-git-transport-on-users-route keeps that configuration in effect outside
  them.
- Follow-ups: none.

## Enforcement

A test cited with `Verifies: TEST-fixtures-keep-own-home` runs the fixture helpers with `GIT_DIR`,
`GIT_WORK_TREE`, and `GIT_CONFIG_PARAMETERS` set to a decoy. It checks that the decoy is untouched
and the fixture is built where the helper said. Tests cited the same way run the helpers in a child
whose parent `HOME` holds a global configuration. That configuration sets
`merge.conflictStyle diff3` and a `core.attributesFile` with `* eol=crlf`. One test checks that a
merge through the merge driver's shim and the built `nuc` writes no base section. Another checks
that a file of LF lines checks out as committed. Each fixture sets nothing of its own for the key
under test, no conflict style and no attributes. So each test fails exactly when the global
configuration reaches git or `nuc`. The rule `docs/project-layout` of `nuc check`
holds every tracked top-level entry to the Project Layout of
`CONTRIBUTING.md`. A committed fixture repository would have to be listed there. That a test does
not mock git is review.
