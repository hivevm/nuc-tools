# nuc explain finds no sensor that decides an ADR

Observed: on 2026-12-28, in the hand-off of #271 (3396bca8, *Doubts*), and again in the design
revision of that day. `nuc explain <ADR> [§n]` lists the rules and the sensors whose `decides` names
the ADR (API-command-line-explains-clauses). Every sensor of `sense::ALL` and `sense::OWN` has an
empty `decides`, so an ADR that only sensors decide, as `NUC-design-is-revised`,
`NUC-large-work-is-planned`, or `NUC-decisions-are-proposed-then-accepted`, exits 2 with "no rule
or sensor this nuc knows decides" it, although `nuc sense revision-due` decides its clauses 4 and 5.

The fix: fill the `decides` of each sensor from the *Enforcement* of the ADRs that name it, and let
the contract test that holds each rule a `NUC-` ADR names to that ADR hold the sensors too.
