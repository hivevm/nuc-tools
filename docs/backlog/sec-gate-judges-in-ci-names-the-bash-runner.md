# SEC-gate-judges-in-ci §7 still says this repository's CI runs the bash runner

Observed: on 2026-12-25, in ticket 01 of `take-up-v0-15-0`. A sentence of SEC-gate-judges-in-ci §7
says that clause 1 of the ADR SEC-gates-run-a-released-nuc superseded keeps the bash runner in
this repository's CI. The take-up of v0.15.0 ends that runner; CI runs `nuc gate --ci`.

The fix: the maintainer decided on 2026-12-25 that the ADR gets no successor for it. The next
normalization restates the clause to the state of the tree.

Where: `docs/adr/SEC-gate-judges-in-ci.md`.

Drafted: 2026-12-25
