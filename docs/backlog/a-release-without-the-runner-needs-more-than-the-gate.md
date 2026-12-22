# A template release without the bash runner needs more than the gate and the hooks

Observed: on 2026-12-22, when the design revision closed the spec `gate-without-runner`. Its
tickets let `nuc gate` run a list it carries and the hooks run their check on a tree without
`scripts/check-all.sh`, and let one CI step `nuc gate --ci` count for every declared check. The
spec left these out of scope, and each stands before a template release drops the runner:

- the list of a real template release without a runner, with its blobs and its trees in the corpus;
  `lists::LISTS` is empty until then;
- `github/check-lists` and the other rules that read the runner or the scripts, on a release that
  moves CI or drops the scripts; the template changes them first;
- the `rule-load` sensor on a release without scripts. It refuses there, since
  API-sensors-at-latest-known-release holds the tree's script to its blob; an ADR in its place comes
  before the list of a real release;
- `nuc upgrade` across the release that drops the scripts;
- this repository's CI, which stays on the bash runner until it takes up a template release that
  moves (SEC-gates-switch-per-check);
- a port of the shell lint, the map script of the normalization, and the two sensors that run on
  instruction and have no port.

The fix: a spec for the release that drops the runner, once the template plans it; none of this is
work in the template repository.
