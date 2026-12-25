# A template release without the bash runner needs more than the gate and the hooks

Observed: on 2026-12-22, when the design revision closed the spec `gate-without-runner`, and
narrowed on 2026-12-24, when the revision closed `release-without-scripts`. That spec gave `nuc`
the list of v0.15.0, and the rules, the sensors, and `nuc upgrade` on a tree without the scripts.
Its Out of scope leaves these, each open after the cut:

- the release of `nuc` 0.12.0, its Feature, and the pin of this repository; the maintainer tags
  v0.15.0 in the template;
- this repository's take-up of v0.15.0, and its own CI, which stays on the bash runner until then
  (SEC-gates-run-a-released-nuc);
- a port of the shell lint, `sensor-repo-settings.sh`, the map script of the normalization,
  `scripts/lib/`, and the sensor of red commits, which API-sensors-ported-to-the-list leaves
  unported;
- a list for any release after v0.15.0.

The fix: each as its own piece of work once the template's next release asks for it; none of this
is work in the template repository.
