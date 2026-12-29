# OPS-crates-pass-deny-and-audit: `nuc` may depend on a crate from crates.io that widens what it reads or how fast, under MIT or a permissive license compatible with it, where `cargo deny` and `cargo audit` pass

- **Status:** 🟢 accepted
- **Date:** 2026-11-15
- **Deciders:** Markus Brigl
- **Applies to:** the `[dependencies]` of `Cargo.toml`, `Cargo.lock`, `deny.toml`, and `scripts/check-deps.sh`

## Context

`nuc` reads TOML, JSON, SARIF, and the template's patterns. Its writers of JSON and SARIF are
written by hand ([API-output-formats-carry-reason](API-output-formats-carry-reason.md)). Some
checks of the template are sets of extended regular expressions: the five forms of
`docs/opens-no-issue` and the paths an *Applies to* names for `docs/adr-refs`. Written by hand,
each pattern becomes a matcher of its own. A mistake in one goes unseen where no case of the
copied tables reaches it.

The supply chain is a threat the specification names, and Q-3 asks that `cargo deny check` and
`cargo audit` pass on every pull request. `scripts/check-deps.sh` runs both, as a check
`nuc.toml` declares
([OPS-toolchain-checks-held-without-parity](OPS-toolchain-checks-held-without-parity.md)).
It runs `cargo deny` against `deny.toml`, with its licenses, sources, and bans, and `cargo audit`
against `Cargo.lock`. `deny.toml` allows crates.io as the one registry. It bans `git2` and `gix`,
since git is reached only through its CLI
([SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md)). Before this decision,
`deny.toml` allowed the MIT license alone.

## Decision

We will let `nuc` depend on a crate from crates.io that widens what it reads or how fast it reads
it, under MIT where the crate offers a choice and under a permissive license compatible with MIT
otherwise, where `cargo deny` and `cargo audit` pass.

1. **What a crate is for:** performance or flexibility, such as a reader or a writer `nuc` would
   otherwise write by hand, or a faster one. Review refuses a crate that reaches git, the network,
   or a process. `deny.toml` bans `git2` and `gix` by name.
2. **The licenses:** `deny.toml` allows MIT and the permissive licenses compatible with it: MIT-0,
   Apache-2.0, Apache-2.0 with the LLVM exception, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, 0BSD,
   Unlicense, CC0-1.0, BSL-1.0, and Unicode-3.0. A crate that offers MIT among its licenses is
   taken under MIT. A copyleft license, GPL, LGPL, MPL, or EPL among them, is not allowed.
3. **The first crate:** `regex`, with the feature `std` alone. It brings `regex-automata` and
   `regex-syntax`. Its byte API reads the template's patterns with the ASCII classes.
   `Cargo.lock` also holds `aho-corasick`, which only its other features build. `cargo deny` and
   `cargo audit` check it as well. A feature that makes `regex` faster may follow where it pays.

**Out of scope:** the tools of this repository, such as `cargo deny` and `cargo audit` themselves,
and the crates of the release tooling under `release/`.

## Latitude

None.

## Alternatives considered

- **No crate, every pattern written by hand** — no supply chain at all, but each of the template's
  patterns becomes a matcher of its own, and the template adds more with each release.
- **MIT alone** — one license to read, but it leaves out crates under Apache-2.0 or BSD alone, and
  the Unicode data many text crates carry.
- **Every license `cargo deny` can read, copyleft included** — more crates to choose from, but a
  copyleft license binds how `nuc`'s binaries are shipped, which an MIT project does not ask of
  its users.
- **Only the crates a decision names one by one** — each crate weighed, but an ADR per crate for
  what `cargo deny` and `cargo audit` already decide.
- **`regex-lite`** — fewer lines and no dependency of its own, but slower on long inputs. It lacks
  the byte API that reads a line that is no UTF-8 as the bash did.
- **Crates vendored into the repository** — no registry at build time, but every update is a
  change of thousands of lines to review, and `cargo audit` still has to read them.

## Sources / Prior art

- `deny.toml` and `scripts/check-deps.sh` of this repository.
- The `regex` crate's documentation of its features and of `regex::bytes`.

## Consequences

- Positive: the template's patterns are read by one engine, and the ported rules stay short. A
  crate that makes `nuc` faster or reads more can be taken without a decision of its own. Every
  crate passes the same audit, on every pull request.
- Negative / trade-offs: the build fetches crates from crates.io. An advisory against one of them
  fails `scripts/check-deps.sh` until it is updated.
- Follow-ups: none.

## Enforcement

`scripts/check-deps.sh` cites this ADR with `Verifies: OPS-crates-pass-deny-and-audit`. It runs
`cargo deny`, which fails on a license `deny.toml` does not allow, another source, or a banned
crate. It runs `cargo audit`, which fails on an advisory. Review holds what a crate is for and that
it is taken under MIT where it offers MIT.
