# Ticket: The rules are tested against the template's tables of v0.13.2

## What to build

The copies under `tests/tables/` move from v0.12.0 to v0.13.2, the newest release `nuc` will port,
as TEST-template-tables-alone §1 decides. The tables of v0.13.1 and v0.13.2 are the same blobs.

| Table | Blob at v0.13.2 | Note |
|---|---|---|
| `check-docs-record.txt` | 5d96ec0 | a line that is no case stops the run; blank lines are comments |
| `check-traceability.txt` | 2648ec6 | new step `text <file> <lines>`, the split markers |
| `check-shell.txt` | 64eada8 | ten more cases |
| `plain-rules.txt` | 2a909c6 | new step `status <id> <status>`, glossary lines `= <name> \| <line>` |
| `check-devcontainer.txt` | b495409 | unchanged since v0.12.3, newer than the copy of v0.12.0 |
| `check-hooks.txt` | 323c598 | new at v0.13.0, the table of `hooks/pin` and `hooks/toml` |

The runner `tests/tables.rs` learns what the new headers describe:

- the steps `text`, `status`, the glossary lines, and the steps of `check-hooks.txt`: `rm`,
  `append`, `copy`, `unpin`, `unrelease`, `pin`, `write`, `crlf`, and its placeholders of the
  release;
- a blank line as a comment, and a line that is no case as an error naming the line.

`check-hooks.txt` replaces the inline cases of the self-test of v0.12.0 that
`tests/bash_cases.tsv` and `tests/bash_cases/` keep for `hooks/pin` and `hooks/toml`, as
TEST-template-tables-alone §5 allows only where no table exists.

Each case that does not agree yet stands in `tests/tables.cases`:

- as `pending` on the ticket of this plan that ports it, by its path;
- or with the reason of the ADR in force that decides it, as the cases of v0.12.0 do.

## Acceptance criteria

- [ ] Given the copies and `tests/tables.blobs`, when `tests/tables.rs` runs, then each copy's blob
  equals its line at v0.13.2, and `scripts/check-parity.sh` holds each line to the tag.
- [ ] Given a table line that is no case, when `tests/tables.rs` reads it, then it fails and names
  the line; a blank line passes as a comment.
- [ ] Given every case of the six copies, when `tests/tables.rs` runs, then each agrees or stands
  in `tests/tables.cases`, and a pending case names one ticket file of this plan that exists.
- [ ] Given `check-hooks.txt`, when its cases run, then each agrees with `hooks/pin` and
  `hooks/toml` or is listed; the inline copy of v0.12.0 and its rows are gone.
- [ ] Given a pending case whose ticket file is deleted, when `tests/tables.rs` runs, then it fails,
  as it does today.

## Read first

- Touches: `tests/tables/`, `tests/tables.blobs`, `tests/tables.cases`, `tests/tables.rs`,
  `tests/bash_cases.tsv`, `tests/bash_cases/`, `tests/bash_cases.rs`
- `docs/adr/TEST-template-tables-alone.md`: *Decision*, clauses 1 to 5
- The header of each table at v0.13.2, from the template's repository in the parity cache,
  `.scratch/parity/nuc`
- The golden path: the steps `tests/tables.rs` runs for the copies of v0.12.0
- The seam: `tests/tables.rs`

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the new steps
of `check-hooks.txt` do not fit the session after the five other tables, the session keeps the
inline cases of v0.12.0, writes a ticket of its own for the hooks table under this spec, and hands
off.
