# API-binding-adrs-prints-compact: `nuc sense binding-adrs --compact` prints each binding ADR as its decision and its clause headings, each ADR of prose as its title, and `--adr <ID>` prints an ADR's sections

- **Status:** 🟢 accepted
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

API-sensors-ported-or-own decides that `nuc sense` takes the arguments the bash sensor takes and
writes its report byte for byte as the bash does. The rule-load sensor takes the report of
`--sections` as a value. The template's skills name `--sections`. So the default and `--sections`
stay. That ADR holds no option the bash lacks, and the maintainer ruled on 2026-12-28 that such an
option needs no successor of it: this ADR states the exception for its two options.

The maintainer decided on 2026-12-28 that the short form is an option, `--compact`, with a
repeatable `--adr <ID>` that prints the sections of the ADRs a session picks. He decided that it
shortens both parts of the report: the ADRs that name a path and the list of prose.

## Decision

We will have `nuc sense binding-adrs --compact` print each ADR that names a path as its decision
and its clause headings, and each ADR of prose as its title. `--adr <ID>` prints the sections of an
ADR a session picks.

1. **The option `--compact`.** It takes the paths as `--sections` takes them: each `--path`, or
   the base and the head. With `--sections` it is a usage error, exit 2.
2. **What it keeps.** It prints what `--sections` prints, line for line, and clauses 3 to 5 name
   what differs. What it keeps holds the first line, the list, and the block of the ADRs that drop
   out. It holds the line above the ADRs of prose too.
3. **An ADR of prose.** Its row is one line, `  - <ID>: <title>`, the title being the heading of
   its file after the first colon.
4. **An ADR that names a path.** In place of its sections, the line `=== <ID> ===`, then:
   - one line, its sentence that starts `We will`, joined to one line. It ends at the first `.`
     outside backticks that a blank or the end of a line follows.
   - one line per heading of its Decision, in its order. A heading is the bold words that open a
     line at the margin, `<n>. **<words>**` as `  §<n> <words>`, and `- **<words>**` as
     `  - <words>`, a trailing `.` or `:` dropped.

   An ADR whose Decision has no such line shows its sentence alone.
5. **The last line.** The report ends with a line that names `--adr <ID>` as the way to read an
   ADR's sections.
6. **The option `--adr <ID>`.** It is repeatable and stands alone: with `--path`, a base, a head,
   `--sections`, or `--compact` it is a usage error, exit 2. `<ID>` names the file
   `docs/adr/<ID>.md`, whatever its status. For each ADR named, in the order named, it prints what
   `--sections` prints of an ADR: the line `=== <ID> (<file>): … ===`, its header, its Decision,
   and its Enforcement. An ID with no such file is a usage error, exit 2, and nothing is printed.
7. **What stays.** The default and `--sections` print as before, byte for byte as the bash sensor,
   as API-sensors-ported-or-own decides. The exit codes and the refusals of `--sections` stand for
   `--compact`. The two options are `nuc`'s own, and no bash parity holds them.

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

- Positive: a ticket reads what binds it in about a third of the bytes, and the clauses it needs
  in full. On the measure above, the sections of the six ADRs drop from about 40 KB to about 2 KB,
  and the prose list from about 21 KB to about 16 KB, since titles are long.
- Positive: the bash's forms, and the rule-load sensor that reads one, do not change.
- Negative: a clause whose heading misleads is read by its heading alone until a session asks for
  its ADR.
- Negative: an ADR whose Decision opens no line with bold words shows its sentence alone; 2 of the
  67 accepted ADRs on 2026-12-28.
- Negative: API-sensors-ported-or-own reads as if every output of `nuc sense` were the bash's.
  The next normalization folds the exception in.
- Follow-ups: the template's `work-tickets` and `review` skills naming `--compact`.

## Enforcement

The unit tests of `src/sense/binding_adrs.rs` and `tests/contract.rs` must cite this ADR with
`Verifies: API-binding-adrs-prints-compact`. They check:

- that `--compact` prints an ADR naming the path as its `=== <ID> ===` line and its `We will`
  sentence on one line;
- that it prints one line per numbered clause and per bold bullet of that ADR;
- that it prints an ADR of prose as its title;
- that `--compact` with `--sections`, and `--adr` with `--path` or `--compact`, exit 2;
- that `--adr <ID>` twice prints both ADRs' sections in the order named, and an unknown ID exits 2;
- that `--compact` keeps the first line and the drops of `--sections`;
- that the default and `--sections` print as before.
