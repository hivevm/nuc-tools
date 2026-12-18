# The copy of the GitHub adapter's table waits for the take-up that brings the host ADR

Observed: on 2026-12-17, in the work on ticket 16 of `nuc-v0-13`. The ticket asks for a copy of
the template's table `scripts/host/github/fixtures/check-github.txt` under `tests/tables/`, pinned
in `tests/tables.blobs`, which `tests/tables.rs` runs against the rules `github/check-lists`,
`github/template-identity`, and `github/opens-no-issue`. Its criterion "Given the copy of
`check-github.txt`, when `tests/tables.rs` runs, then every case agrees or is listed with its
reason" stays open. So does, for these three rules, what TEST-template-tables-alone asks and the
spec `nuc-v0-13`, closed on 2026-12-17, planned: a copy of the template's table at v0.13.2 for
every rule `nuc` ports.

The copy's third line cites the template's ADR on the host adapter, which arrives with template
release v0.13.1, and this repository's record does not hold it yet. So `docs/adr-refs` reports the
citation as unmatched, and the pre-commit hook refuses the copy. Neither a marked copy nor an
exemption of the rule is taken:

- The copies of scripts under `tests/gate/` and `tests/runners/` hold a mark of `MARKS` in
  `tests/support/gate.rs` for each such citation, restored before their pin is checked
  (TEST-copies-keep-old-identifiers §5). A table copy may not: TEST-template-tables-alone §1 keeps
  each copy byte for byte the table, and TEST-template-tables-alone §2 fails a copy whose blob
  differs from its line. A marked table copy needs that ADR revised, which is the maintainer's
  call.
- An exemption weakens a ported rule.

All 35 cases of the table agreed with `nuc` in the work on ticket 16, the copy in place. The
take-up lands, and can redo without anything kept from that work:

- the copy, byte for byte, of the template's `scripts/host/github/fixtures/check-github.txt` at
  v0.13.2, blob 299c3a11522d4414b167bc035620c7738963ce0f, the same at v0.13.1;
- its pin in `tests/tables.blobs` by its path under the template's `scripts/`,
  `host/github/fixtures/check-github.txt`, the copy named by its file's name, which the runner's
  test of the pins reads so;
- the runner in `tests/tables.rs`: the table's rule opens each case, as the record table's does;
  the tree is the git repository the table's header describes, built by the steps `text`,
  `write`, `edit`, `rm`, and `setup` of the template's `test-check-github.sh`, with the stand-in
  README, all staged; `nuc check` runs the case's rule;
- the harness's check of such a pin in `scripts/check-parity.sh`, at `scripts/<path>` of the tag,
  a host's path outside its `fixtures/` refused, with cases of its self-test for a pin the tag
  bears out, one it does not, and a refused path;
- the form of the pins widened for `tests/tables.blobs` alone, keyed on that list, so that
  `tests/passes.blobs` keeps its form.

The fix: land them in the change that takes up v0.13.1 or later, once `docs/adr/` holds the host
ADR. The same change empties `MARKS` and restores the copies under `tests/gate/` and
`tests/runners/` verbatim, since the record then holds the ADRs they cite.

Where: `tests/tables/`, `tests/tables.blobs`, `tests/tables.rs`, `scripts/check-parity.sh`,
`scripts/test-check-parity.sh`, `tests/support/gate.rs`, `tests/gate/`, `tests/runners/`.

Drafted: 2026-12-17
