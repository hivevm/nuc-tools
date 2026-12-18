# The copy of the GitHub adapter's table waits for the take-up that brings the host ADR

Observed: on 2026-12-17, in the work on ticket 16 of `nuc-v0-13`. The ticket asks for a copy of
the template's table `scripts/host/github/fixtures/check-github.txt` under `tests/tables/`, pinned
in `tests/tables.blobs`, which `tests/tables.rs` runs against the rules `github/check-lists`,
`github/template-identity`, and `github/opens-no-issue`. Its criterion "Given the copy of
`check-github.txt`, when `tests/tables.rs` runs, then every case agrees or is listed with its
reason" stays open. So does, for these three rules, the testing decision of the spec
`docs/plan/nuc-v0-13/spec.md`: a copy of the template's table at v0.13.2 for every rule `nuc`
ports.

The copy is byte for byte the table of v0.13.2 (TEST-template-tables-alone §1). Its third line cites
the template's ADR on the host adapter, which arrives with template release v0.13.1, and this
repository's record does not hold it yet. So `docs/adr-refs` reports the citation as unmatched,
and the pre-commit hook refuses the copy. Neither an edited copy nor an exemption of the rule is
taken: the first breaks the pin, the second weakens a ported rule.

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
ADR.

Where: `tests/tables/`, `tests/tables.blobs`, `tests/tables.rs`, `scripts/check-parity.sh`,
`scripts/test-check-parity.sh`.

Drafted: 2026-12-17
