# API-binding-adrs-prints-compact: `nuc sense binding-adrs --compact` prints each binding ADR as its decision and its clause headings, each ADR of prose as its title, and `--adr <ID>` prints an ADR's sections

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the options `--compact` and `--adr` of `nuc sense binding-adrs`, what the sensor prints under them, how they combine with its other arguments, `src/sense/binding_adrs.rs`, and their tests

## Context

Issue #265 measures what the binding ADRs sensor costs a session. A ticket reads the ADRs that bind
its paths through `nuc sense binding-adrs --sections --path <p>`. On this repository on 2026-12-28,
two paths gave 651 lines and 61 KB. Two thirds were the header, the Decision, and the Enforcement
of the six ADRs that name a path. One third was the list of the ADRs whose *Applies to* is prose,
one long line each, read whether the work touches them or not. A session reads all of it once
fresh and then from the cache on every later turn.

API-sensors-ported-by-git decides that `nuc sense` takes the arguments the bash sensor takes and
writes its report byte for byte as the bash does. The rule-load sensor takes the report of
`--sections` as a value. The template's skills name `--sections`. So the default and `--sections`
stay.

The maintainer decided on 2026-12-28 that the short form is an option, `--compact`, with a
repeatable `--adr <ID>` that prints the sections of the ADRs a session picks. He decided that it
shortens both parts of the report: the ADRs that name a path and the list of prose.

## Decision

We will have `nuc sense binding-adrs --compact` print each ADR that names a path as its decision
and its clause headings, and each ADR of prose as its title. `--adr <ID>` prints the sections of an
ADR a session picks.

1. **The option `--compact`.** It takes the paths as the default takes them: each `--path`, or the
   base and the head. With `--sections` it is a usage error, exit 2.
2. **The first line.** It is the default's first line, with its counts.
3. **An ADR that names a path.** Under the first line, each such ADR shows, in the default's order:
   - one line, `  - <ID> — <paths>`, its paths as the default names them;
   - one line, its sentence that starts `We will`, as its Decision writes it, joined to one line;
   - one line per numbered clause of its Decision, `      §<n> <heading>`, the heading being the
     bold words that open the clause.

   An ADR whose Decision has no numbered clause shows the first two lines alone.
4. **The ADRs of prose.** The default's line above them stands. Below it, each ADR of prose shows
   one line, `  - <ID>: <title>`, its title being its heading after the colon.
5. **The last line.** The report ends with a line that names `--adr <ID>` as the way to read an
   ADR's sections.
6. **The option `--adr <ID>`.** It is repeatable and stands alone: with `--path`, a base, a head,
   `--sections`, or `--compact` it is a usage error, exit 2. It prints, for each ADR named in the
   order named, what `--sections` prints for an ADR: the line `=== <ID> (<file>): … ===`, its
   header, its Decision, and its Enforcement. An ID with no file under `docs/adr/` is a usage
   error, exit 2, and nothing is printed.
7. **What stays.** The default and `--sections` print as before, byte for byte as the bash sensor.
   The exit codes and the refusals of the default stand for `--compact`. The two options are
   `nuc`'s own, and API-sensors-ported-by-git holds the default and `--sections` alone to the bash.

**Out of scope:**

- a short form of another sensor;
- a short form of the report the rule-load sensor reads, which stays the one of `--sections`;
- the template's skills, which name the options once they are released.

## Latitude

None.

## Alternatives considered

- **The prose list alone shortened** — the first form of #265. But the sections of the ADRs that
  name a path are two thirds of the report, so it saves a third.
- **The full Decision of each ADR that names a path, without its header and Enforcement** — saves
  half. But a session needs the clauses that bind its change, and the headings name them; it reads
  those in full by `--adr`.
- **A filter of the prose list by the words of the change** — the sensor would guess which ADR of
  prose binds. The bash leaves that match to the session, and so does this.
- **`--compact` as the default** — the template's skills and the rule-load sensor read the default.

## Sources / Prior art

- hivevm/nuc-tools#265, with the measures of hivevm/nuc#192.
- The maintainer's decisions of 2026-12-28.
- `nuc sense binding-adrs --sections --path src/upgrade/toml.rs --path README.md` on this
  repository at commit fb6b715c: 651 lines, of which 72 the list and 578 the sections.

## Consequences

- Positive: a ticket reads what binds it in a few dozen lines, and the clauses it needs in full.
- Positive: the bash's forms, and the rule-load sensor that reads one, do not change.
- Negative: a clause whose heading misleads is read by its heading alone until a session asks for
  its ADR.
- Negative: the form reads the clause headings of an ADR as `<n>. **<heading>**`, and an ADR
  written otherwise shows its decision alone.
- Follow-ups: the template's `work-tickets` and `review` skills naming `--compact`.

## Enforcement

The unit tests of `src/sense/binding_adrs.rs` and `tests/contract.rs` must cite this ADR with
`Verifies: API-binding-adrs-prints-compact`. They check:

- that `--compact` with a path prints an ADR naming the path as its line, its `We will` sentence
  on one line, and one line per clause;
- that it prints an ADR of prose as its title;
- that `--compact` with `--sections`, and `--adr` with `--path` or `--compact`, exit 2;
- that `--adr <ID>` twice prints both ADRs' sections in the order named, and an unknown ID exits 2;
- that the default and `--sections` print as before.
