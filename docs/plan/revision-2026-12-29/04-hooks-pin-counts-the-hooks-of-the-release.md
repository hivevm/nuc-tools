# Ticket: hooks/pin counts the hooks the tree's release pins

## What to build

API-own-citations-follow-the-successor names, under *Follow-ups*, "the wording of `hooks/pin`,
which still counts five hooks where the successor counts four", to land with the take-up of
v0.18.0. The take-up did not take it. On `main` at 2095467c, the description of `hooks/pin` and its
`foreign` finding still say "none of the five hooks" (`src/rules/hooks_pin.rs`, lines 29 and 77),
while NUC-hooks-and-index-run-nuc §1 and §2, which a tree of v0.18.0 holds, count four hooks and
no shim of the index's driver (API-index-driver-is-nuc §2).

The finding names the hooks the tree's blob list may pin: five on a tree that carries the shim
`merge-adr-index`, four on one without it, as `hooks/pin` already decides. The key and the subject
of the finding stay (Q-6, CONVENTIONS *A check's cases are a table*).

## Acceptance criteria

- [ ] Given a tree without the shim `merge-adr-index` whose blob list pins a file of its own, when
      `nuc check` runs `hooks/pin`, then the finding `[hooks/pin:foreign]` names four hooks.
- [ ] Given a tree that carries the shim, when the same runs, then it names five, as nuc 0.16.5
      does.
- [ ] Given `nuc explain hooks/pin`, when it runs, then the description of the rule (line 29) and
      the text of the `foreign` finding (line 77) no longer name five hooks for every tree.

## Read first

- Touches: `src/rules/hooks_pin.rs`, `src/pin.rs`, `tests/check.rs`
- ADRs: API-index-driver-is-nuc §2, API-own-citations-follow-the-successor (*Follow-ups*),
  NUC-hooks-and-index-run-nuc §2.
- Order: ticket 01 rewrites the citations of the same messages; take them in either order.

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work.
